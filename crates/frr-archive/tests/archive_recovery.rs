//! Offline integration regressions for interrupted acquisitions, durable
//! refusals, two-copy custody, real retry execution, and retained chain heads.
//! Transport responses are synthetic; archive files and refusal notes use the
//! production implementation. All fixture files remain available for inspection.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use frr_archive::appj::TargetClass;
use frr_archive::capture::{
    self, EXIT_ENV, EXIT_INTEGRITY, EXIT_IO, EXIT_OK, EXIT_REFUSED, Options, Report,
};
use frr_archive::fetch::{CLIENT, NetError, Response, Transport};
use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::{self, Disposition, Retrieval, Row, Upstream};
use frr_archive::{sha256_hex, store};
use serde_json::{Value, json};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Script {
    replies: RefCell<VecDeque<(String, Response)>>,
    requests: RefCell<Vec<String>>,
}

impl Script {
    fn new(replies: Vec<(String, Response)>) -> Self {
        Self {
            replies: RefCell::new(replies.into()),
            requests: RefCell::new(Vec::new()),
        }
    }

    fn assert_finished(&self, count: usize) {
        assert!(
            self.replies.borrow().is_empty(),
            "scripted requests were skipped"
        );
        assert_eq!(self.requests.borrow().len(), count);
    }
}

impl Transport for Script {
    fn get(&self, url: &str) -> Result<Response, NetError> {
        self.requests.borrow_mut().push(url.to_string());
        let (expected, response) = self
            .replies
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("unexpected automated request: {url}"));
        assert_eq!(url, expected, "capture requested a different endpoint");
        Ok(response)
    }
}

fn response(status: u16, body: &[u8], media: &str) -> Response {
    Response {
        status,
        last_modified: Some("Sun, 29 Nov 2026 12:00:00 GMT".into()),
        etag: Some("\"offline-fixture\"".into()),
        content_type: Some(media.into()),
        location: None,
        body: body.to_vec(),
        body_error: None,
    }
}

fn unique(base: &Path, name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    base.join(format!(
        "archive-recovery-{name}-{stamp}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
    ))
}

#[cfg(unix)]
fn independent_second(primary: &Path, name: &str) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let device = fs::metadata(primary).unwrap().dev();
    let candidates = match std::env::var_os("FRR_TEST_SECOND_COPY_ROOT") {
        Some(path) => vec![PathBuf::from(path)],
        None => vec![PathBuf::from("/dev/shm"), std::env::temp_dir()],
    };
    for candidate in candidates {
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_dir()
            && metadata.dev() != device
        {
            let second = unique(&candidate, name);
            fs::create_dir_all(&second).unwrap();
            assert_ne!(fs::metadata(&second).unwrap().dev(), device);
            return second;
        }
    }
    panic!("set FRR_TEST_SECOND_COPY_ROOT to a filesystem independent of CARGO_TARGET_TMPDIR");
}

#[cfg(not(unix))]
fn independent_second(_primary: &Path, _name: &str) -> PathBuf {
    panic!("independent archive device verification requires a supported Unix platform");
}

fn options(name: &str) -> Options {
    let root = unique(Path::new(env!("CARGO_TARGET_TMPDIR")), name);
    fs::create_dir_all(&root).unwrap();
    Options {
        out: root.join("primary"),
        second_copy: Some(independent_second(&root, name)),
        second_copy_label: "offline-second".into(),
        manifest: root.join("primary/week0_manifest.jsonl"),
        inbox: root.join("inbox/manual"),
        dry_run: false,
        targets: None,
        order: None,
        max_consecutive_failures: 0,
        url: None,
        listed_titles: Default::default(),
        lost_after_ms: 1_798_761_600_000,
        recapture: false,
        delay: Duration::ZERO,
    }
}

fn target(id: &str, endpoint: &str, method: AccessMode) -> Target {
    Target {
        target_id: id.into(),
        src: "SRC-US-041".into(),
        class: TargetClass::Ep724Workbook,
        role: Role::Data,
        expected_title: format!("Offline fixture {id}"),
        endpoint: endpoint.into(),
        method,
        expected_support: "Synthetic acquisition for the recovery regression".into(),
        listing_evidence: "offline fixture".into(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

fn inventory(target: Target) -> Inventory {
    inventory::freeze(vec![target], "2026-11-30T00:00:00Z", None)
}

fn run(inv: &Inventory, opt: &Options, script: &Script) -> Report {
    let clock = AtomicI64::new(1_796_000_000_000);
    let report = capture::run(inv, opt, script, &|| {
        clock.fetch_add(1000, Ordering::SeqCst)
    });
    eprintln!(
        "capture report: {}",
        serde_json::to_string(&report).unwrap()
    );
    report
}

fn run_without_requests(inv: &Inventory, opt: &Options) -> Report {
    let script = Script::new(Vec::new());
    let report = run(inv, opt, &script);
    script.assert_finished(0);
    assert_eq!(report.http_requests, 0);
    report
}

fn rows(opt: &Options) -> Vec<Row> {
    manifest::read_rows(&opt.manifest).unwrap()
}

fn assert_both_copies(opt: &Options, row: &Row, expected: &[&[u8]]) {
    assert_eq!(row.blobs.len(), expected.len());
    assert_eq!(row.second_copy.len(), expected.len());
    for (blob, bytes) in row.blobs.iter().zip(expected) {
        assert_eq!(blob.sha256, sha256_hex(bytes));
        assert_eq!(blob.bytes, bytes.len() as u64);
        for root in [&opt.out, opt.second_copy.as_ref().unwrap()] {
            assert_eq!(
                fs::read(store::blob_path(root, &blob.sha256)).unwrap(),
                *bytes
            );
            assert!(store::rehash_sized(root, &blob.sha256, blob.bytes).unwrap());
        }
    }
}

fn interrupted_http_prefix_reaches_both_stores() {
    let opt = options("http-prefix");
    let url = "https://fixtures.invalid/interrupted.csv";
    let inv = inventory(target("interrupted", url, AccessMode::HttpFile));
    let prefix = b"week,value\n2026-11-";
    let mut reply = response(200, prefix, "text/csv");
    reply.body_error = Some("fixture body ended before Content-Length".into());
    let script = Script::new(vec![(url.into(), reply)]);
    let report = run(&inv, &opt, &script);
    script.assert_finished(1);
    assert_eq!(report.exit, EXIT_ENV);
    assert_eq!(
        (report.rows_written, report.partial, report.captured),
        (1, 1, 0)
    );
    assert_eq!(report.network_errors, 1);
    let saved = rows(&opt);
    assert!(matches!(
        &saved[0].disposition,
        Disposition::Partial { reason } if reason.contains("Content-Length")
    ));
    assert!(matches!(
        &saved[0].retrieval,
        Some(Retrieval::Automated { client, http_status: 200 }) if client == CLIENT
    ));
    assert_both_copies(&opt, &saved[0], &[prefix.as_slice()]);
    let verified = capture::verify(&opt.manifest, Some(&opt.out), opt.second_copy.as_deref());
    assert_eq!(
        (
            verified.exit,
            verified.blobs_rehash_ok,
            verified.second_copy_ok
        ),
        (EXIT_OK, 1, 1)
    );
    eprintln!(
        "verified an interrupted HTTP prefix is Partial and survives in two independent stores"
    );
}

fn corrupt_second_copy_is_preserved_without_a_successful_row() {
    let opt = options("corrupt-second");
    let url = "https://fixtures.invalid/corrupt-second.csv";
    let inv = inventory(target("corrupt-second", url, AccessMode::HttpFile));
    let body = b"week,value\n2026-11-29,1\n";
    let digest = sha256_hex(body);
    let corrupt = store::blob_path(opt.second_copy.as_ref().unwrap(), &digest);
    fs::create_dir_all(corrupt.parent().unwrap()).unwrap();
    fs::write(&corrupt, b"pre-existing damaged backup evidence").unwrap();
    let script = Script::new(vec![(url.into(), response(200, body, "text/csv"))]);
    let report = run(&inv, &opt, &script);
    script.assert_finished(1);
    assert_eq!(report.exit, EXIT_INTEGRITY);
    assert_eq!(
        (report.rows_written, report.captured, report.partial),
        (0, 0, 0)
    );
    assert!(!report.integrity_failures.is_empty());
    assert!(rows(&opt).is_empty());
    assert_eq!(
        fs::read(&corrupt).unwrap(),
        b"pre-existing damaged backup evidence"
    );
    assert_eq!(fs::read(store::blob_path(&opt.out, &digest)).unwrap(), body);
    eprintln!(
        "verified corrupt secondary evidence is unchanged, primary bytes survive, and no success row is appended"
    );
}

fn refusal_survives_runs_dry_run_and_alias_then_accepts_attested_manual_bytes() {
    let mut opt = options("durable-403");
    let url = "https://fixtures.invalid/blocked.csv";
    let original = target("blocked", url, AccessMode::HttpFile);
    let inv = inventory(original.clone());
    let script = Script::new(vec![(
        url.into(),
        response(403, b"fixture denied", "text/plain"),
    )]);
    let report = run(&inv, &opt, &script);
    script.assert_finished(1);
    assert_eq!(report.exit, EXIT_OK);
    assert_eq!(report.awaiting_manual.len(), 1);
    assert_eq!(report.rows_written, 0);
    let note = opt.inbox.join("SRC-US-041/REQUEST-blocked.json");
    let note_bytes = fs::read(&note).unwrap();
    let request: Value = serde_json::from_slice(&note_bytes).unwrap();
    assert_eq!(request["endpoint"], url);
    assert!(request["reason"].as_str().unwrap().starts_with("HTTP 403"));

    let restarted = run_without_requests(&inv, &opt);
    assert_eq!(restarted.exit, EXIT_OK);
    assert_eq!(restarted.awaiting_manual.len(), 1);
    assert_eq!(restarted.rows_written, 0);
    assert_eq!(fs::read(&note).unwrap(), note_bytes);

    opt.dry_run = true;
    let dry = run_without_requests(&inv, &opt);
    assert_eq!((dry.exit, dry.planned, dry.rows_written), (EXIT_OK, 1, 1));
    assert_eq!(fs::read(&note).unwrap(), note_bytes);
    opt.dry_run = false;
    let alias = inventory(target("blocked-alias", url, AccessMode::HttpFile));
    let alias_report = run_without_requests(&alias, &opt);
    assert_eq!(alias_report.exit, EXIT_OK);
    assert_eq!(alias_report.awaiting_manual.len(), 1);
    assert_eq!(alias_report.awaiting_manual[0].target_id, "blocked-alias");
    assert_eq!(alias_report.rows_written, 0);
    assert_eq!(
        rows(&opt).len(),
        1,
        "only the dry-run Planned row may exist"
    );

    let drop = capture::drop_dir(&opt.inbox, &original);
    fs::create_dir_all(&drop).unwrap();
    let body = b"week,value\n2026-11-29,7\n";
    fs::write(drop.join("manual.csv"), body).unwrap();
    let attestation = json!({
        "operator_role": "offline fixture operator",
        "attestation": "Synthetic fixture created offline; no publisher download is claimed.",
        "retrieved_at": "2026-11-29T12:00:00Z"
    });
    fs::write(
        drop.join("attestation.json"),
        serde_json::to_vec(&attestation).unwrap(),
    )
    .unwrap();
    let manual = run_without_requests(&inv, &opt);
    assert_eq!(
        (manual.exit, manual.captured, manual.rows_written),
        (EXIT_OK, 1, 1)
    );
    let saved = rows(&opt);
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[1].retrieved_at, Some(1_795_953_600_000));
    assert_eq!(
        saved[1].retrieval,
        Some(Retrieval::Manual {
            operator_role: "offline fixture operator".into(),
            attestation: "Synthetic fixture created offline; no publisher download is claimed."
                .into(),
        })
    );
    assert!(matches!(saved[1].disposition, Disposition::Captured { .. }));
    assert_both_copies(&opt, &saved[1], &[body.as_slice()]);
    assert_eq!(fs::read(&note).unwrap(), note_bytes);
    eprintln!(
        "verified one HTTP 403 survives fresh runs, dry-run, and alias IDs; manual bytes keep their original custody time"
    );
}

fn an_old_request_note_survives_a_new_endpoint_refusal() {
    let opt = options("changed-endpoint");
    let old_url = "https://fixtures.invalid/previous-endpoint.csv";
    let new_url = "https://fixtures.invalid/current-endpoint.csv";
    let inv = inventory(target("moved-endpoint", new_url, AccessMode::HttpFile));
    let note = opt.inbox.join("SRC-US-041/REQUEST-moved-endpoint.json");
    fs::create_dir_all(note.parent().unwrap()).unwrap();
    let old = format!(
        "{}\n",
        json!({
            "target_id": "moved-endpoint",
            "endpoint": old_url,
            "reason": format!("HTTP 403 at {old_url}"),
            "requested_at": "2026-11-28T12:00:00Z"
        })
    );
    fs::write(&note, old.as_bytes()).unwrap();
    let script = Script::new(vec![(
        new_url.into(),
        response(403, b"fixture denied", "text/plain"),
    )]);
    let report = run(&inv, &opt, &script);
    script.assert_finished(1);
    assert_eq!(report.exit, EXIT_OK);
    assert_eq!(report.awaiting_manual.len(), 1);
    assert_eq!(fs::read(&note).unwrap(), old.as_bytes());
    let notes: Vec<Value> = fs::read_dir(note.parent().unwrap())
        .unwrap()
        .map(|entry| serde_json::from_slice(&fs::read(entry.unwrap().path()).unwrap()).unwrap())
        .collect();
    assert_eq!(notes.len(), 2, "both endpoint refusals must remain durable");
    assert!(notes.iter().any(|note| note["endpoint"] == new_url
        && note["reason"].as_str().unwrap().starts_with("HTTP 403")));
    let restarted = run_without_requests(&inv, &opt);
    assert_eq!(restarted.exit, EXIT_OK);
    assert_eq!(restarted.awaiting_manual.len(), 1);
    assert_eq!(restarted.rows_written, 0);
    assert_eq!(fs::read(&note).unwrap(), old.as_bytes());
    eprintln!(
        "verified an old endpoint note is preserved and a changed endpoint's 403 survives restart"
    );
}

fn soda_retry_preserves_both_attempts_and_a_retained_head_detects_suffix_loss() {
    let opt = options("soda-retry");
    let host = "https://fixtures.invalid";
    let dataset = "abcd-1234";
    let inv = inventory(target(
        "soda-retry",
        host,
        AccessMode::Soda {
            dataset: dataset.into(),
        },
    ));
    let metadata_url = format!("{host}/api/views/{dataset}.json");
    let count_url = format!("{host}/resource/{dataset}.json?$select=count(*)");
    let export_url = format!("{host}/api/v3/views/{dataset}/export.csv");
    let before = br#"{"id":"abcd-1234","rowsUpdatedAt":10}"#;
    let after = br#"{"id":"abcd-1234","rowsUpdatedAt":20}"#;
    let count = br#"[{"count":"1"}]"#;
    let moving_csv = b"week,value\n2026-11-28,1\n";
    let stable_csv = b"week,value\n2026-11-29,2\n";
    let mut replies = Vec::new();
    for (metadata_before, metadata_after, csv) in [
        (before.as_slice(), after.as_slice(), moving_csv.as_slice()),
        (after.as_slice(), after.as_slice(), stable_csv.as_slice()),
    ] {
        replies.extend([
            (
                metadata_url.clone(),
                response(200, metadata_before, "application/json"),
            ),
            (count_url.clone(), response(200, count, "application/json")),
            (export_url.clone(), response(200, csv, "text/csv")),
            (count_url.clone(), response(200, count, "application/json")),
            (
                metadata_url.clone(),
                response(200, metadata_after, "application/json"),
            ),
        ]);
    }
    let script = Script::new(replies);
    let report = run(&inv, &opt, &script);
    script.assert_finished(10);
    assert_eq!(report.exit, EXIT_OK);
    assert_eq!(
        (report.rows_written, report.partial, report.captured),
        (2, 1, 1)
    );
    assert_eq!(report.retries_attempted, 1);
    assert_eq!(report.retry_scheduled, ["soda-retry"]);
    assert_eq!(report.retries_recovered, ["soda-retry"]);
    let saved = rows(&opt);
    assert_eq!(saved.len(), 2);
    assert!(
        matches!(&saved[0].disposition, Disposition::Partial { reason } if reason.contains("updated during export"))
    );
    assert_eq!(
        saved[1].disposition,
        Disposition::Captured {
            pinned_cut: Some("rowsUpdatedAt=20".into())
        }
    );
    assert_eq!(
        saved[0].upstream,
        Upstream::Socrata {
            rows_updated_at_before: Some(10),
            rows_updated_at_after: Some(20),
            metadata_rows: Some(1),
            observed_rows: 1,
        }
    );
    assert_eq!(
        saved[1].upstream,
        Upstream::Socrata {
            rows_updated_at_before: Some(20),
            rows_updated_at_after: Some(20),
            metadata_rows: Some(1),
            observed_rows: 1,
        }
    );
    assert_both_copies(
        &opt,
        &saved[0],
        &[
            before.as_slice(),
            count.as_slice(),
            count.as_slice(),
            after.as_slice(),
            moving_csv.as_slice(),
        ],
    );
    assert_both_copies(
        &opt,
        &saved[1],
        &[
            after.as_slice(),
            count.as_slice(),
            count.as_slice(),
            after.as_slice(),
            stable_csv.as_slice(),
        ],
    );
    let verified = capture::verify(&opt.manifest, Some(&opt.out), opt.second_copy.as_deref());
    assert_eq!(
        (verified.exit, verified.rows, verified.blobs_total),
        (EXIT_OK, 2, 10)
    );
    assert_eq!(
        (verified.blobs_rehash_ok, verified.second_copy_ok),
        (10, 10)
    );
    assert!(verified.chain_ok);
    assert!(verified.failures.is_empty());
    eprintln!(
        "verified the moving Soda export is retained, one real retry succeeds, and all ten evidence references rehash in both stores"
    );

    let retained_head = report.manifest_head.as_deref().unwrap();
    assert_eq!(retained_head, verified.head);
    let original = fs::read(&opt.manifest).unwrap();
    fs::write(
        opt.manifest
            .with_file_name("full-manifest-before-truncation.jsonl"),
        &original,
    )
    .unwrap();
    let prefix = format!("{}\n", manifest::canonical(&saved[0]));
    assert!(original.starts_with(prefix.as_bytes()));
    fs::write(&opt.manifest, prefix.as_bytes()).unwrap();
    let unanchored = capture::verify(&opt.manifest, Some(&opt.out), opt.second_copy.as_deref());
    assert_eq!(
        (unanchored.exit, unanchored.rows, unanchored.chain_ok),
        (EXIT_OK, 1, true)
    );
    let anchored = capture::verify_with_head(
        &opt.manifest,
        Some(&opt.out),
        opt.second_copy.as_deref(),
        Some(retained_head),
    );
    assert_eq!(
        (anchored.exit, anchored.rows, anchored.chain_ok),
        (EXIT_INTEGRITY, 1, true)
    );
    assert!(
        anchored
            .failures
            .iter()
            .any(|failure| failure.contains("retained head"))
    );
    assert_eq!(fs::read(&opt.manifest).unwrap(), prefix.as_bytes());
    eprintln!(
        "verified a separately retained head rejects a valid but truncated manifest without mutating its prefix"
    );
}

#[test]
fn archive_recovery_preserves_evidence_and_respects_durable_refusals() {
    interrupted_http_prefix_reaches_both_stores();
    corrupt_second_copy_is_preserved_without_a_successful_row();
    refusal_survives_runs_dry_run_and_alias_then_accepts_attested_manual_bytes();
    an_old_request_note_survives_a_new_endpoint_refusal();
    soda_retry_preserves_both_attempts_and_a_retained_head_detects_suffix_loss();
}

struct ResponseHook<F> {
    script: Script,
    after_response: F,
}

impl<F: Fn(usize, &Response)> Transport for ResponseHook<F> {
    fn get(&self, url: &str) -> Result<Response, NetError> {
        let response = self.script.get(url)?;
        (self.after_response)(self.script.requests.borrow().len(), &response);
        Ok(response)
    }
}

fn run_with_hook(inv: &Inventory, opt: &Options, transport: &dyn Transport) -> Report {
    let clock = AtomicI64::new(1_796_000_000_000);
    let report = capture::run(inv, opt, transport, &|| {
        clock.fetch_add(1000, Ordering::SeqCst)
    });
    eprintln!(
        "capture report: {}",
        serde_json::to_string(&report).unwrap()
    );
    report
}

#[test]
fn refusal_note_failure_preserves_bulk_evidence_and_manifest_blocks_restart() {
    let mut opt = options("note-publication-failure");
    let host = "https://fixtures.invalid";
    let dataset = "abcd-1234";
    let first = target(
        "a-soda-note-failure",
        host,
        AccessMode::Soda {
            dataset: dataset.into(),
        },
    );
    let next_url = "https://fixtures.invalid/must-not-follow-note-failure.csv";
    let inv = inventory::freeze(
        vec![
            first.clone(),
            target("z-next", next_url, AccessMode::HttpFile),
        ],
        "2026-11-30T00:00:00Z",
        None,
    );
    let metadata_url = format!("{host}/api/views/{dataset}.json");
    let count_url = format!("{host}/resource/{dataset}.json?$select=count(*)");
    let export_url = format!("{host}/api/v3/views/{dataset}/export.csv");
    let metadata = br#"{"id":"abcd-1234","rowsUpdatedAt":20}"#;
    let count = br#"[{"count":"1"}]"#;
    let csv = b"week,value\n2026-11-29,1\n";
    let denied = b"fixture denied the post-export count";
    let blocker = opt.inbox.join("SRC-US-041");
    let blocker_bytes = b"retained fixture blocking refusal-note publication";
    let transport = ResponseHook {
        script: Script::new(vec![
            (metadata_url, response(200, metadata, "application/json")),
            (count_url.clone(), response(200, count, "application/json")),
            (export_url, response(200, csv, "text/csv")),
            (count_url, response(403, denied, "text/plain")),
        ]),
        after_response: |request: usize, reply: &Response| {
            if reply.status == 403 {
                assert_eq!(request, 4);
                // The first inbox read already succeeded. Change its shape only
                // after the upstream refusal, before publication of its note.
                fs::create_dir_all(blocker.parent().unwrap()).unwrap();
                assert!(!blocker.exists());
                fs::write(&blocker, blocker_bytes).unwrap();
            }
        },
    };
    let report = run_with_hook(&inv, &opt, &transport);
    transport.script.assert_finished(4);
    assert_eq!(report.exit, EXIT_IO);
    assert_eq!(report.selected, 2);
    assert_eq!(report.http_requests, 4);
    assert_eq!(
        (report.rows_written, report.partial, report.captured),
        (1, 1, 0)
    );
    assert_eq!(report.retries_attempted, 0);
    assert!(
        report
            .io_errors
            .iter()
            .any(|error| error.contains("manual request note"))
    );
    let saved = rows(&opt);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].target_id, first.target_id);
    assert!(
        matches!(&saved[0].disposition, Disposition::Partial { reason } if reason.contains("403"))
    );
    assert!(matches!(
        saved[0].retrieval,
        Some(Retrieval::Automated {
            http_status: 403,
            ..
        })
    ));
    assert_both_copies(
        &opt,
        &saved[0],
        &[
            metadata.as_slice(),
            count.as_slice(),
            denied.as_slice(),
            csv.as_slice(),
        ],
    );
    let verified = capture::verify(&opt.manifest, Some(&opt.out), opt.second_copy.as_deref());
    assert_eq!(
        (
            verified.exit,
            verified.blobs_rehash_ok,
            verified.second_copy_ok
        ),
        (EXIT_OK, 4, 4)
    );
    let manifest_before = fs::read(&opt.manifest).unwrap();

    let retained_blocker = opt.inbox.join("SRC-US-041.note-blocker-retained");
    assert!(!retained_blocker.exists());
    fs::rename(&blocker, &retained_blocker).unwrap();
    assert_eq!(fs::read(&retained_blocker).unwrap(), blocker_bytes);
    opt.targets = Some([first.target_id.clone()].into_iter().collect());
    let restarted = run_without_requests(&inv, &opt);
    assert_eq!(restarted.exit, EXIT_OK);
    assert_eq!(restarted.awaiting_manual.len(), 1);
    assert_eq!(restarted.awaiting_manual[0].target_id, first.target_id);
    assert_eq!(restarted.rows_written, 0);
    let note: Value = serde_json::from_slice(
        &fs::read(blocker.join(format!("REQUEST-{}.json", first.target_id))).unwrap(),
    )
    .unwrap();
    assert_eq!(note["endpoint"], host);
    assert_eq!(note["dataset"], dataset);
    assert!(note["reason"].as_str().unwrap().starts_with("HTTP 403"));
    assert_eq!(fs::read(&opt.manifest).unwrap(), manifest_before);
    eprintln!(
        "verified refusal-note I/O failure retains all bulk evidence, stops before the next target, and the durable 403 row prevents another request after restart"
    );
}

#[test]
fn secondary_path_failure_preserves_every_primary_response_and_stops_the_run() {
    let opt = options("secondary-path-failure");
    let host = "https://fixtures.invalid";
    let dataset = "abcd-1234";
    let inv = inventory::freeze(
        vec![
            target(
                "a-soda-storage-failure",
                host,
                AccessMode::Soda {
                    dataset: dataset.into(),
                },
            ),
            target(
                "z-next",
                "https://fixtures.invalid/must-not-follow-storage-failure.csv",
                AccessMode::HttpFile,
            ),
        ],
        "2026-11-30T00:00:00Z",
        None,
    );
    let metadata_url = format!("{host}/api/views/{dataset}.json");
    let count_url = format!("{host}/resource/{dataset}.json?$select=count(*)");
    let export_url = format!("{host}/api/v3/views/{dataset}/export.csv");
    // Equal versions and counts substantiate a complete acquisition. Distinct
    // bodies make loss of any of the five received responses observable.
    let metadata_before = br#"{"id":"abcd-1234","rowsUpdatedAt":20,"observation":"before"}"#;
    let metadata_after = br#"{"id":"abcd-1234","rowsUpdatedAt":20,"observation":"after"}"#;
    let count_before = br#"[{"count":"1"}]"#;
    let count_after = br#"[ { "count": "1" } ]"#;
    let csv = b"week,value\n2026-11-29,1\n";
    let second_raw = opt.second_copy.as_ref().unwrap().join("store/open/raw");
    let retained_directory = second_raw.with_file_name("raw-before-fixture-block");
    let blocker_bytes = b"retained fixture blocking the secondary raw directory";
    let transport = ResponseHook {
        script: Script::new(vec![
            (
                metadata_url.clone(),
                response(200, metadata_before, "application/json"),
            ),
            (
                count_url.clone(),
                response(200, count_before, "application/json"),
            ),
            (export_url, response(200, csv, "text/csv")),
            (count_url, response(200, count_after, "application/json")),
            (
                metadata_url,
                response(200, metadata_after, "application/json"),
            ),
        ]),
        after_response: |request: usize, reply: &Response| {
            if request == 5 {
                assert_eq!(reply.status, 200);
                assert!(
                    second_raw.is_dir(),
                    "independent roots were already prepared"
                );
                assert!(!retained_directory.exists());
                // Retain the prepared directory instead of deleting anything.
                fs::rename(&second_raw, &retained_directory).unwrap();
                fs::write(&second_raw, blocker_bytes).unwrap();
            }
        },
    };
    let report = run_with_hook(&inv, &opt, &transport);
    transport.script.assert_finished(5);
    assert_eq!(
        report.exit, EXIT_REFUSED,
        "a non-directory store component is InvalidInput"
    );
    assert_eq!(report.selected, 2);
    assert_eq!(report.http_requests, 5);
    assert_eq!(
        (report.rows_written, report.partial, report.captured),
        (0, 0, 0)
    );
    assert!(
        report
            .refused
            .iter()
            .any(|note| note.target_id == "a-soda-storage-failure"
                && note.reason.contains("second copy"))
    );
    assert!(
        rows(&opt).is_empty(),
        "a missing second copy cannot produce a successful row"
    );
    let expected = [
        metadata_before.as_slice(),
        count_before.as_slice(),
        csv.as_slice(),
        count_after.as_slice(),
        metadata_after.as_slice(),
    ];
    let unique_hashes: std::collections::BTreeSet<_> =
        expected.iter().map(|bytes| sha256_hex(bytes)).collect();
    assert_eq!(
        unique_hashes.len(),
        5,
        "each retained response must be independently observable"
    );
    for bytes in expected {
        let digest = sha256_hex(bytes);
        assert_eq!(
            fs::read(store::blob_path(&opt.out, &digest)).unwrap(),
            bytes
        );
        assert!(store::rehash_sized(&opt.out, &digest, bytes.len() as u64).unwrap());
    }
    assert_eq!(fs::read(&second_raw).unwrap(), blocker_bytes);
    assert!(retained_directory.is_dir());
    eprintln!(
        "verified all five primary responses survive a secondary path failure, no manifest row is recorded, and the next target is never requested"
    );
}
