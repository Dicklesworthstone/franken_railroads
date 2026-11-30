//! Opendatasoft portal exports with both metadata observations and the
//! streamed CSV retained as custody evidence.

use super::acquisition::{CsvInput, Evidence};
use super::{Ctx, Outcome};
use crate::fetch::Response;
use crate::inventory::Target;
use crate::manifest::{Disposition, Upstream};
use crate::store;
use serde_json::Value;

#[derive(Default)]
struct Progress {
    before: Option<String>,
    after: Option<String>,
    metadata_rows: Option<u64>,
    observed_rows: Option<u64>,
}

struct Metadata {
    processed: Option<String>,
    rows: Option<u64>,
}

fn metadata(response: &Response, observation: &str) -> Result<Metadata, String> {
    let value: Value = serde_json::from_slice(&response.body)
        .map_err(|error| format!("portal metadata {observation} is not JSON: {error}"))?;
    let default = value
        .get("metas")
        .and_then(|metas| metas.get("default"))
        .and_then(Value::as_object)
        .ok_or_else(|| format!("portal metadata {observation} has no metas.default object"))?;
    Ok(Metadata {
        processed: default
            .get("data_processed")
            .and_then(Value::as_str)
            .filter(|stamp| !stamp.trim().is_empty())
            .map(str::to_string),
        rows: default.get("records_count").and_then(Value::as_u64),
    })
}

/// The registered portal endpoint is a dataset metadata URL. Its export uses
/// the same comma delimiter as the streaming CSV validator and observer.
pub(super) fn portal_ods(ctx: &mut Ctx<'_>, target: &Target) -> Outcome {
    let mut evidence = Evidence::default();
    let mut progress = Progress::default();
    let result = read_portal(ctx, target, &mut evidence, &mut progress);
    let upstream = match progress.observed_rows {
        Some(observed_rows) => Upstream::Opendatasoft {
            data_processed_before: progress.before,
            data_processed_after: progress.after,
            metadata_rows: progress.metadata_rows,
            observed_rows,
        },
        None => Upstream::Absent,
    };
    evidence.finish(ctx, result, upstream)
}

fn read_portal(
    ctx: &mut Ctx<'_>,
    target: &Target,
    evidence: &mut Evidence,
    progress: &mut Progress,
) -> Result<Disposition, String> {
    let metadata_url = target.endpoint.trim_end_matches('/');
    let export_url = format!("{metadata_url}/exports/csv?delimiter=%2C&with_bom=false");

    let before = metadata(
        evidence.get(ctx, metadata_url, "application/json")?,
        "before export",
    )?;
    progress.before = before.processed;
    progress.metadata_rows = before.rows;

    let staged = store::staging_path(ctx.out, &target.target_id).map_err(|error| {
        let reason = format!("staging the portal export: {error}");
        ctx.report.storage_full |= error.kind() == std::io::ErrorKind::StorageFull;
        ctx.report.io_errors.push(reason.clone());
        reason
    })?;
    let mut csv = CsvInput::default();
    let export = evidence.get_file(ctx, &export_url, &staged, &mut |chunk| csv.feed(chunk))?;
    if let Some(media) = export
        .content_type
        .as_deref()
        .and_then(|header| header.split(';').next())
    {
        match media.trim().to_ascii_lowercase().as_str() {
            "text/csv" | "application/csv" | "application/octet-stream" | "text/plain" => {}
            _ => {
                return Err(format!(
                    "portal export did not return a CSV media type: {media}"
                ));
            }
        }
    }
    let csv = csv.finish()?;
    let observed_rows = csv.records;
    progress.observed_rows = Some(observed_rows);
    evidence.schema = Some(csv.header);
    evidence.coverage = csv.coverage;

    let after = metadata(
        evidence.get(ctx, metadata_url, "application/json")?,
        "after export",
    )?;
    progress.after = after.processed;

    // Missing metadata is not evidence of a stable snapshot. We still retain
    // a readable export when either observation lacks the version or count.
    let mut problems = Vec::new();
    if progress.before.is_none() {
        problems.push("portal metadata before export has no usable data_processed".to_string());
    }
    if progress.after.is_none() {
        problems.push("portal metadata after export has no usable data_processed".to_string());
    }
    if progress.metadata_rows.is_none() {
        problems.push("portal metadata before export has no valid records_count".to_string());
    }
    if after.rows.is_none() {
        problems.push("portal metadata after export has no valid records_count".to_string());
    }
    let version_changed = matches!(
        (&progress.before, &progress.after),
        (Some(before), Some(after)) if before != after
    );
    if version_changed {
        problems.push("portal dataset updated during export (data_processed changed)".to_string());
    }
    let count_mismatch = progress
        .metadata_rows
        .is_some_and(|count| count != observed_rows)
        || after.rows.is_some_and(|count| count != observed_rows);
    if count_mismatch {
        problems.push(format!(
            "observed {} rows, portal metadata reports {:?} before and {:?} after",
            observed_rows, progress.metadata_rows, after.rows
        ));
    }
    if version_changed || count_mismatch {
        // The capture runner performs the one bounded retry. A second partial
        // attempt must not add another scheduling entry.
        if !ctx.report.retry_scheduled.contains(&target.target_id) {
            ctx.report.retry_scheduled.push(target.target_id.clone());
        }
    }
    if !problems.is_empty() {
        return Err(problems.join("; "));
    }
    Ok(Disposition::Captured {
        pinned_cut: progress
            .before
            .as_ref()
            .map(|stamp| format!("data_processed={stamp}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appj::TargetClass;
    use crate::capture::{Got, Report};
    use crate::fetch::{NetError, Transport};
    use crate::inventory::{AccessMode, Role};
    use crate::manifest::Retrieval;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    const URL: &str = "https://fixture.invalid/api/explore/v2.1/catalog/datasets/rail-metrics";
    const CSV: &str = "week,note\n2026-11-30,\"quoted\nline with \"\"quotes\"\"\"\n";
    const STAMP: &str = "2026-11-30T03:04:31Z";
    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Scripted {
        responses: RefCell<VecDeque<Result<Response, NetError>>>,
        requests: RefCell<Vec<String>>,
    }

    impl Transport for Scripted {
        fn get(&self, url: &str) -> Result<Response, NetError> {
            self.requests.borrow_mut().push(url.to_string());
            self.responses
                .borrow_mut()
                .pop_front()
                .expect("unexpected portal request")
        }
    }

    fn response(body: &str) -> Response {
        Response {
            status: 200,
            last_modified: None,
            etag: None,
            content_type: None,
            location: None,
            body: body.as_bytes().to_vec(),
            body_error: None,
        }
    }

    fn meta(stamp: Option<&str>, rows: Option<u64>) -> String {
        serde_json::json!({
            "dataset_id": "rail-metrics",
            "metas": { "default": { "data_processed": stamp, "records_count": rows } }
        })
        .to_string()
    }

    fn fixture() -> Vec<Result<Response, NetError>> {
        vec![
            Ok(response(&meta(Some(STAMP), Some(1)))),
            Ok(Response {
                content_type: Some("text/csv; charset=utf-8".into()),
                ..response(CSV)
            }),
            Ok(response(&meta(Some(STAMP), Some(1)))),
        ]
    }

    fn run_with_report(
        responses: Vec<Result<Response, NetError>>,
        mut report: Report,
    ) -> (Outcome, Vec<String>, Report, Option<String>) {
        let transport = Scripted {
            responses: RefCell::new(responses.into()),
            requests: RefCell::new(Vec::new()),
        };
        let target = Target {
            target_id: "portal-fixture".into(),
            src: "SRC-US-041".into(),
            class: TargetClass::Ep724Workbook,
            role: Role::Data,
            expected_title: "portal dataset".into(),
            endpoint: URL.into(),
            method: AccessMode::Portal,
            expected_support: "fixture".into(),
            listing_evidence: "fixture".into(),
            known_gap: None,
            revision_of: None,
            publisher_note: None,
            provisional: false,
        };
        let out = std::env::temp_dir().join(format!(
            "archive-portal-fixture-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let now = || 1_796_000_000_000;
        let (outcome, refusal) = {
            let mut ctx = Ctx {
                out: &out,
                http: &transport,
                report: &mut report,
                now: &now,
                manual_refusal: None,
                delay: Duration::ZERO,
                last_request: None,
            };
            let outcome = portal_ods(&mut ctx, &target);
            (outcome, ctx.manual_refusal)
        };
        (outcome, transport.requests.into_inner(), report, refusal)
    }

    fn run(
        responses: Vec<Result<Response, NetError>>,
    ) -> (Outcome, Vec<String>, Report, Option<String>) {
        run_with_report(responses, Report::default())
    }

    fn received(outcome: Outcome) -> Box<Got> {
        let Outcome::Got(got) = outcome else {
            panic!("received portal evidence must survive acquisition failure");
        };
        got
    }

    fn partial(got: &Got) -> &str {
        match &got.disposition {
            Disposition::Partial { reason } => reason,
            other => panic!("incomplete portal export was certified: {other:?}"),
        }
    }

    fn staged_bytes(got: &Got) -> Vec<u8> {
        assert_eq!(got.staged.len(), 1);
        let staged = &got.staged[0];
        let bytes = fs::read(&staged.path).unwrap();
        assert_eq!(staged.bytes, bytes.len() as u64);
        assert_eq!(staged.sha256, crate::sha256_hex(&bytes));
        bytes
    }

    #[test]
    fn complete_portal_export_keeps_both_metadata_observations_and_streamed_csv() {
        let (outcome, requests, report, refusal) = run(fixture());
        let got = received(outcome);
        assert_eq!(
            requests,
            [
                URL.to_string(),
                format!("{URL}/exports/csv?delimiter=%2C&with_bom=false"),
                URL.to_string()
            ]
        );
        assert_eq!(
            got.blobs.len(),
            2,
            "both metadata observations are custody evidence"
        );
        assert_eq!(staged_bytes(&got), CSV.as_bytes());
        assert_eq!(
            got.disposition,
            Disposition::Captured {
                pinned_cut: Some(format!("data_processed={STAMP}"))
            }
        );
        assert_eq!(
            got.upstream,
            Upstream::Opendatasoft {
                data_processed_before: Some(STAMP.into()),
                data_processed_after: Some(STAMP.into()),
                metadata_rows: Some(1),
                observed_rows: 1,
            }
        );
        assert_eq!(got.schema_observed.as_ref().unwrap(), &["week", "note"]);
        assert_eq!(
            got.observed_coverage.as_deref(),
            Some("2026-11-30..2026-11-30 (week)")
        );
        assert_eq!(report.http_requests, 3);
        assert!(report.retry_scheduled.is_empty());
        assert!(refusal.is_none());
        eprintln!(
            "verified streamed portal export, both metadata snapshots, counts, version, schema, and coverage"
        );
    }

    #[test]
    fn changed_after_count_before_count_or_version_is_partial_and_schedules_one_retry() {
        for (index, stamp, count) in [(2, STAMP, 2), (0, STAMP, 2), (2, "2026-11-30T03:05:00Z", 1)]
        {
            let mut responses = fixture();
            responses[index] = Ok(response(&meta(Some(stamp), Some(count))));
            let (outcome, requests, report, _) = run(responses.clone());
            let got = received(outcome);
            partial(&got);
            assert_eq!(requests.len(), 3);
            assert_eq!(got.blobs.len(), 2);
            assert_eq!(staged_bytes(&got), CSV.as_bytes());
            assert_eq!(report.retry_scheduled, ["portal-fixture"]);

            let (outcome, _, report, _) = run_with_report(
                responses,
                Report {
                    retry_scheduled: vec!["portal-fixture".into()],
                    ..Report::default()
                },
            );
            partial(&received(outcome));
            assert_eq!(
                report.retry_scheduled,
                ["portal-fixture"],
                "an unsuccessful retry cannot schedule another"
            );
        }
    }

    #[test]
    fn stable_metadata_counts_must_still_match_the_streamed_rows() {
        let mut responses = fixture();
        responses[0] = Ok(response(&meta(Some(STAMP), Some(2))));
        responses[2] = Ok(response(&meta(Some(STAMP), Some(2))));
        let (outcome, requests, report, _) = run(responses);
        let got = received(outcome);
        assert!(partial(&got).contains("observed 1 rows"));
        assert_eq!(requests.len(), 3);
        assert_eq!(staged_bytes(&got), CSV.as_bytes());
        assert_eq!(report.retry_scheduled, ["portal-fixture"]);
    }

    #[test]
    fn missing_or_blank_versions_and_missing_counts_never_claim_a_pinned_capture() {
        for (before_stamp, after_stamp, before_count, after_count) in [
            (None, None, Some(1), Some(1)),
            (Some(STAMP), None, Some(1), Some(1)),
            (None, Some(STAMP), Some(1), Some(1)),
            (Some(""), Some(""), Some(1), Some(1)),
            (Some("  "), Some("  "), Some(1), Some(1)),
            (Some(STAMP), Some(STAMP), None, Some(1)),
            (Some(STAMP), Some(STAMP), Some(1), None),
        ] {
            let mut responses = fixture();
            responses[0] = Ok(response(&meta(before_stamp, before_count)));
            responses[2] = Ok(response(&meta(after_stamp, after_count)));
            let (outcome, requests, report, _) = run(responses);
            let got = received(outcome);
            assert!(partial(&got).contains("no "));
            assert_eq!(
                requests.len(),
                3,
                "readable bytes remain useful even without complete metadata"
            );
            assert_eq!(staged_bytes(&got), CSV.as_bytes());
            assert!(
                report.retry_scheduled.is_empty(),
                "missing metadata alone does not create a retry loop"
            );
        }
    }

    #[test]
    fn later_http_parse_and_transport_failures_preserve_the_completed_export() {
        for failure in [
            Err(NetError("after-metadata connection failed".into())),
            Ok(Response {
                status: 404,
                ..response("metadata removed")
            }),
            Ok(response("invalid JSON")),
            Ok(Response {
                status: 403,
                body_error: Some("body interrupted".into()),
                ..response("denied prefix")
            }),
        ] {
            let mut responses = fixture();
            responses[2] = failure;
            let (outcome, requests, report, refusal) = run(responses);
            let got = received(outcome);
            partial(&got);
            assert_eq!(requests.len(), 3);
            assert_eq!(staged_bytes(&got), CSV.as_bytes());
            assert!(got.schema_observed.is_some());
            assert!(matches!(
                got.upstream,
                Upstream::Opendatasoft {
                    data_processed_after: None,
                    ..
                }
            ));
            if matches!(
                got.retrieval,
                Retrieval::Automated {
                    http_status: 403,
                    ..
                }
            ) {
                assert!(
                    refusal
                        .as_deref()
                        .is_some_and(|reason| reason.starts_with("HTTP 403"))
                );
                assert_eq!(got.blobs.last().unwrap().0, b"denied prefix");
            }
            assert!(report.retry_scheduled.is_empty());
        }
    }

    #[test]
    fn malformed_or_interrupted_csv_is_retained_without_an_after_request() {
        let mut cases: Vec<Response> = [
            "week,note\n2026-11-30,\"unfinished",
            "week,note\n2026-11-30\n",
            "week,note\n2026-11-30,\"closed\"tail\n",
        ]
        .iter()
        .map(|body| response(body))
        .collect();
        cases.push(Response {
            body_error: Some("short Content-Length".into()),
            ..response("week,note\n2026-11-")
        });
        cases.push(Response {
            body: vec![0xff],
            ..response("")
        });
        for export in cases {
            let bytes = export.body.clone();
            let mut responses = fixture();
            responses[1] = Ok(export);
            let (outcome, requests, report, _) = run(responses);
            let got = received(outcome);
            partial(&got);
            assert_eq!(requests.len(), 2);
            assert_eq!(staged_bytes(&got), bytes);
            assert_eq!(got.blobs.len(), 1);
            assert_eq!(
                got.upstream,
                Upstream::Absent,
                "unvalidated bytes do not prove an observed count"
            );
            assert!(report.retry_scheduled.is_empty());
        }
    }

    #[test]
    fn denied_export_retains_response_and_stops_before_final_metadata() {
        let mut responses = fixture();
        responses[1] = Ok(Response {
            status: 403,
            body_error: Some("denied body interrupted".into()),
            ..response("denied prefix")
        });
        let (outcome, requests, report, refusal) = run(responses);
        let got = received(outcome);
        assert!(partial(&got).contains("403"));
        assert_eq!(requests.len(), 2);
        assert!(got.staged.is_empty());
        assert_eq!(got.upstream, Upstream::Absent);
        assert_eq!(got.blobs.len(), 2);
        assert_eq!(got.blobs[1].0, b"denied prefix");
        assert!(refusal.is_some());
        assert!(report.retry_scheduled.is_empty());
    }

    #[test]
    fn non_csv_media_is_partial_and_keeps_the_streamed_body() {
        let mut responses = fixture();
        responses[1] = Ok(Response {
            content_type: Some("text/html".into()),
            ..response("<html>not an export</html>")
        });
        let (outcome, requests, _, _) = run(responses);
        let got = received(outcome);
        assert!(partial(&got).contains("CSV media type"));
        assert_eq!(requests.len(), 2);
        assert_eq!(staged_bytes(&got), b"<html>not an export</html>");
        assert_eq!(got.upstream, Upstream::Absent);
    }

    #[test]
    fn zero_row_export_needs_a_header_and_valid_metadata_on_both_sides() {
        let responses = vec![
            Ok(response(&meta(Some(STAMP), Some(0)))),
            Ok(response("week,note\n")),
            Ok(response(&meta(Some(STAMP), Some(0)))),
        ];
        let (outcome, requests, _, _) = run(responses);
        let got = received(outcome);
        assert!(matches!(
            got.disposition,
            Disposition::Captured {
                pinned_cut: Some(_)
            }
        ));
        assert!(matches!(
            got.upstream,
            Upstream::Opendatasoft {
                metadata_rows: Some(0),
                observed_rows: 0,
                ..
            }
        ));
        assert_eq!(requests.len(), 3);

        let (outcome, requests, _, _) = run(vec![Err(NetError("no HTTP response".into()))]);
        assert!(matches!(outcome, Outcome::Failed { .. }));
        assert_eq!(
            requests.len(),
            1,
            "no response is not fabricated as a captured empty dataset"
        );
    }
}
