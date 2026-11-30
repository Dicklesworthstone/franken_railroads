//! Multi-response acquisition; every received response remains custody evidence.

use super::{Ctx, EXPORT_TIMEOUT, Got, Outcome, Staged, got};
use crate::fetch::{CLIENT, FileResponse, Response, Streamed};
use crate::inventory::Target;
use crate::manifest::{Disposition, Retrieval, Upstream};
use crate::{observe, store};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// Preserve responses before interpreting their status or body. In particular,
/// a failed final metadata request must not erase an already received export.
#[derive(Default)]
pub(super) struct Evidence {
    responses: Vec<(Response, String)>,
    staged: Vec<Staged>,
    last_status: Option<u16>,
    pub(super) schema: Option<Vec<String>>,
    pub(super) coverage: Option<String>,
}

impl Evidence {
    pub(super) fn get<'a>(
        &'a mut self,
        ctx: &mut Ctx<'_>,
        url: &str,
        fallback_media: &str,
    ) -> Result<&'a Response, String> {
        let response = ctx.get(url).map_err(|error| format!("{url}: {error}"))?;
        self.retain(response, url, fallback_media)
    }

    fn get_timeout<'a>(
        &'a mut self,
        ctx: &mut Ctx<'_>,
        url: &str,
        fallback_media: &str,
    ) -> Result<&'a Response, String> {
        let response = ctx
            .get_timeout(url, Some(EXPORT_TIMEOUT))
            .map_err(|error| format!("{url}: {error}"))?;
        self.retain(response, url, fallback_media)
    }

    fn retain(
        &mut self,
        response: Response,
        url: &str,
        fallback_media: &str,
    ) -> Result<&Response, String> {
        self.last_status = Some(response.status);
        let media = response
            .content_type
            .as_deref()
            .and_then(|header| header.split(';').next())
            .map(str::trim)
            .filter(|media| !media.is_empty() && *media != "application/octet-stream")
            .unwrap_or(fallback_media)
            .to_string();
        self.responses.push((response, media));
        let response = &self.responses.last().expect("response just retained").0;
        if response.status != 200 {
            let location = response
                .location
                .as_deref()
                .map_or(String::new(), |location| {
                    format!(
                        " (Location: {}; not followed)",
                        crate::fetch::recordable_location(location)
                    )
                });
            return Err(format!("HTTP {} at {url}{location}", response.status));
        }
        if let Some(error) = &response.body_error {
            return Err(format!("incomplete response at {url}: {error}"));
        }
        Ok(response)
    }

    pub(super) fn get_file(
        &mut self,
        ctx: &mut Ctx<'_>,
        url: &str,
        destination: &Path,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<FileResponse, String> {
        match ctx.get_to_file(url, destination, EXPORT_TIMEOUT, sink)? {
            Streamed::Status(response) => {
                self.retain(response, url, "application/octet-stream")?;
                Err("streaming transport did not provide a staged file".into())
            }
            Streamed::File(response) => {
                self.last_status = Some(response.status);
                if response.file_created {
                    self.staged.push(Staged {
                        path: destination.to_path_buf(),
                        sha256: response.sha256.clone(),
                        bytes: response.bytes,
                        media: "text/csv".into(),
                    });
                } else {
                    self.responses.push((
                        Response {
                            status: response.status,
                            last_modified: response.last_modified.clone(),
                            etag: response.etag.clone(),
                            content_type: response.content_type.clone(),
                            location: None,
                            body: Vec::new(),
                            body_error: response.body_error.clone(),
                        },
                        "application/octet-stream".into(),
                    ));
                }
                if response.status != 200 {
                    return Err(format!("HTTP {} at {url}", response.status));
                }
                // Reasons land in the committed manifest: name the staging
                // file relative to the archive root, never by host path.
                let staged = destination
                    .strip_prefix(ctx.out)
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|_| {
                        destination
                            .file_name()
                            .map(std::path::PathBuf::from)
                            .unwrap_or_default()
                    });
                if let Some(error) = &response.body_error {
                    let staging = if response.file_created {
                        "staged prefix retained at"
                    } else {
                        "no staging file created at"
                    };
                    return Err(format!(
                        "incomplete response at {url}: {error}; {staging} {}",
                        staged.display()
                    ));
                }
                if !response.file_created || response.storage_error.is_some() {
                    return Err(format!("response staging failed at {}", staged.display()));
                }
                Ok(response)
            }
        }
    }

    pub(super) fn finish(
        self,
        ctx: &Ctx<'_>,
        result: Result<Disposition, String>,
        upstream: Upstream,
    ) -> Outcome {
        let Some(status) = self.last_status else {
            return Outcome::Failed {
                reason: result
                    .err()
                    .unwrap_or_else(|| "no HTTP response received".to_string()),
            };
        };
        got(Got {
            blobs: self
                .responses
                .into_iter()
                .map(|(response, media)| (response.body, media))
                .collect(),
            staged: self.staged,
            retrieval: Retrieval::Automated {
                client: CLIENT.to_string(),
                http_status: status,
            },
            retrieved_at: (ctx.now)(),
            upstream,
            disposition: result.unwrap_or_else(|reason| Disposition::Partial { reason }),
            schema_observed: self.schema,
            observed_coverage: self.coverage,
        })
    }
}

fn json_body(response: &Response, what: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(&response.body)
        .map_err(|error| format!("{what} is not JSON: {error}"))?;
    if value
        .get("error")
        .is_some_and(|error| !error.is_null() && error != &Value::Bool(false))
    {
        return Err(format!("{what} contains an API error: {}", value["error"]));
    }
    Ok(value)
}

/// Strict framing is checked incrementally alongside the upstream observer;
/// neither validation nor coverage rereads the whole staged export in memory.
#[derive(Clone, Copy, Default, PartialEq)]
enum CsvState {
    #[default]
    Start,
    Unquoted,
    Quoted,
    Closed,
}

#[derive(Default)]
struct CsvValidator {
    state: CsvState,
    fields: usize,
    width: Option<usize>,
    rows: u64,
    active: bool,
    carriage_return: bool,
    utf8_left: u8,
    utf8_min: u8,
    utf8_max: u8,
    error: Option<String>,
}

impl CsvValidator {
    fn fail(&mut self, reason: &str) {
        self.error = Some(format!("export CSV {reason}"));
    }

    fn utf8(&mut self, byte: u8) -> bool {
        if self.utf8_left > 0 {
            if !(self.utf8_min..=self.utf8_max).contains(&byte) {
                return false;
            }
            self.utf8_left -= 1;
            self.utf8_min = 0x80;
            self.utf8_max = 0xbf;
            return true;
        }
        let (left, min, max) = match byte {
            0..=0x7f => (0, 0x80, 0xbf),
            0xc2..=0xdf => (1, 0x80, 0xbf),
            0xe0 => (2, 0xa0, 0xbf),
            0xe1..=0xec | 0xee..=0xef => (2, 0x80, 0xbf),
            0xed => (2, 0x80, 0x9f),
            0xf0 => (3, 0x90, 0xbf),
            0xf1..=0xf3 => (3, 0x80, 0xbf),
            0xf4 => (3, 0x80, 0x8f),
            _ => return false,
        };
        self.utf8_left = left;
        self.utf8_min = min;
        self.utf8_max = max;
        true
    }

    fn record(&mut self) {
        if self.active {
            let fields = self.fields + 1;
            if self.width.is_some_and(|width| width != fields) {
                self.error = Some(format!(
                    "export CSV record {} has {fields} fields; header has {}",
                    self.rows + 1,
                    self.width.expect("checked")
                ));
                return;
            }
            self.width = Some(fields);
            self.rows += 1;
        }
        self.fields = 0;
        self.state = CsvState::Start;
        self.active = false;
    }

    fn feed(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.error.is_some() {
                return;
            }
            if !self.utf8(byte) {
                self.fail("is not UTF-8");
                return;
            }
            if self.carriage_return {
                self.carriage_return = false;
                if byte != b'\n' {
                    self.fail("has a bare carriage return outside quotes");
                    return;
                }
                self.record();
                continue;
            }
            if self.state == CsvState::Quoted {
                if byte == b'"' {
                    self.state = CsvState::Closed;
                }
                continue;
            }
            match byte {
                b'"' if self.state == CsvState::Start || self.state == CsvState::Closed => {
                    self.state = CsvState::Quoted;
                    self.active = true;
                }
                b'"' => self.fail("has a quote inside an unquoted field"),
                b',' => {
                    self.fields += 1;
                    self.state = CsvState::Start;
                    self.active = true;
                }
                b'\r' => self.carriage_return = true,
                b'\n' => self.record(),
                _ if self.state == CsvState::Closed => {
                    self.fail("has content after a closing quote")
                }
                _ => {
                    self.state = CsvState::Unquoted;
                    self.active = true;
                }
            }
        }
    }

    fn finish(mut self) -> Result<u64, String> {
        if self.error.is_none() {
            if self.state == CsvState::Quoted {
                self.fail("ends inside a quoted field");
            } else if self.utf8_left != 0 {
                self.fail("ends inside a UTF-8 character");
            } else if self.carriage_return {
                self.fail("ends with a bare carriage return");
            } else {
                self.record();
            }
        }
        if let Some(error) = self.error {
            return Err(error);
        }
        if self.rows == 0 {
            return Err("export CSV has no header".into());
        }
        Ok(self.rows - 1)
    }
}

#[derive(Default)]
pub(super) struct CsvInput {
    prefix: Vec<u8>,
    started: bool,
    validator: CsvValidator,
    observer: observe::CsvObserver,
}

impl CsvInput {
    fn data(&mut self, bytes: &[u8]) {
        self.validator.feed(bytes);
        if self.validator.error.is_none() {
            self.observer.feed(bytes);
        }
    }

    pub(super) fn feed(&mut self, mut bytes: &[u8]) {
        if !self.started {
            let count = (3 - self.prefix.len()).min(bytes.len());
            self.prefix.extend_from_slice(&bytes[..count]);
            bytes = &bytes[count..];
            if self.prefix.len() < 3 {
                return;
            }
            self.started = true;
            let prefix = std::mem::take(&mut self.prefix);
            if prefix != [0xef, 0xbb, 0xbf] {
                self.data(&prefix);
            }
        }
        self.data(bytes);
    }

    pub(super) fn finish(mut self) -> Result<observe::CsvObservation, String> {
        if !self.started {
            let prefix = std::mem::take(&mut self.prefix);
            self.data(&prefix);
        }
        let count = self.validator.finish()?;
        let observation = self.observer.finish();
        if observation.records != count {
            return Err("CSV framing and observed record counts disagree".into());
        }
        Ok(observation)
    }
}

fn soda_version(metadata: &Value, dataset: &str) -> Result<i64, String> {
    if metadata.get("id").and_then(Value::as_str) != Some(dataset) {
        return Err("Socrata metadata does not identify the inventoried dataset".into());
    }
    metadata
        .get("rowsUpdatedAt")
        .and_then(Value::as_i64)
        .filter(|value| *value >= 0)
        .ok_or_else(|| "Socrata metadata has no valid rowsUpdatedAt".into())
}

fn soda_count(value: &Value) -> Result<u64, String> {
    let rows = value
        .as_array()
        .filter(|rows| rows.len() == 1)
        .ok_or_else(|| "Socrata count response must contain exactly one row".to_string())?;
    let fields = rows[0]
        .as_object()
        .filter(|fields| fields.len() == 1)
        .ok_or_else(|| "Socrata count response must contain only the count field".to_string())?;
    let count = fields
        .get("count")
        .ok_or_else(|| "Socrata count response has no count".to_string())?;
    count
        .as_u64()
        .or_else(|| count.as_str().and_then(|count| count.parse().ok()))
        .ok_or_else(|| "Socrata count is not a nonnegative integer".into())
}

#[derive(Default)]
struct SodaProgress {
    before: Option<i64>,
    after: Option<i64>,
    metadata_rows: Option<u64>,
    observed_rows: Option<u64>,
}

pub(super) fn soda(ctx: &mut Ctx<'_>, target: &Target, dataset: &str) -> Outcome {
    let mut evidence = Evidence::default();
    let mut progress = SodaProgress::default();
    let result = soda_read(ctx, target, dataset, &mut evidence, &mut progress);
    let upstream = match progress.observed_rows {
        Some(observed_rows) => Upstream::Socrata {
            rows_updated_at_before: progress.before,
            rows_updated_at_after: progress.after,
            metadata_rows: progress.metadata_rows,
            observed_rows,
        },
        None => Upstream::Absent,
    };
    evidence.finish(ctx, result, upstream)
}

fn soda_read(
    ctx: &mut Ctx<'_>,
    target: &Target,
    dataset: &str,
    evidence: &mut Evidence,
    progress: &mut SodaProgress,
) -> Result<Disposition, String> {
    // Derived URLs must remain under the inventoried dataset; response URLs
    // and Location headers are never used as request destinations.
    if dataset.is_empty()
        || !dataset
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err("Socrata dataset is not a safe path component".into());
    }
    let host = target.endpoint.trim_end_matches('/');
    let metadata_url = format!("{host}/api/views/{dataset}.json");
    let count_url = format!("{host}/resource/{dataset}.json?$select=count(*)");
    // Full public SODA3 exports require no credentials.
    // https://support.socrata.com/hc/en-us/articles/43491231777047-Using-the-SODA3-API
    let export_url = format!("{host}/api/v3/views/{dataset}/export.csv");
    let before = json_body(
        evidence.get(ctx, &metadata_url, "application/json")?,
        "Socrata metadata before",
    )?;
    progress.before = Some(soda_version(&before, dataset)?);
    let count = json_body(
        evidence.get_timeout(ctx, &count_url, "application/json")?,
        "Socrata count before",
    )?;
    progress.metadata_rows = Some(soda_count(&count)?);
    let staging = store::staging_path(ctx.out, &target.target_id).map_err(|error| {
        let message = format!("staging the export: {error}");
        ctx.report.storage_full |= error.kind() == std::io::ErrorKind::StorageFull;
        ctx.report.io_errors.push(message.clone());
        message
    })?;
    let mut csv = CsvInput::default();
    let export = evidence.get_file(ctx, &export_url, &staging, &mut |chunk| csv.feed(chunk))?;
    if export
        .content_type
        .as_deref()
        .and_then(|header| header.split(';').next())
        .is_some_and(|media| {
            !matches!(
                media.trim(),
                "text/csv" | "application/csv" | "text/plain" | "application/octet-stream"
            )
        })
    {
        return Err("Socrata export did not return a CSV media type".into());
    }
    let csv = csv.finish()?;
    let observed_rows = csv.records;
    progress.observed_rows = Some(observed_rows);
    evidence.schema = Some(csv.header);
    evidence.coverage = csv.coverage;
    let count_after = json_body(
        evidence.get_timeout(ctx, &count_url, "application/json")?,
        "Socrata count after",
    )?;
    let count_after = soda_count(&count_after)?;
    let after = json_body(
        evidence.get(ctx, &metadata_url, "application/json")?,
        "Socrata metadata after",
    )?;
    progress.after = Some(soda_version(&after, dataset)?);
    let problem = if progress.before != progress.after {
        Some("dataset updated during export".to_string())
    } else if progress.metadata_rows != Some(observed_rows) || count_after != observed_rows {
        Some(format!(
            "observed {} rows, metadata reports {} before and {count_after} after",
            observed_rows,
            progress.metadata_rows.expect("count validated")
        ))
    } else {
        None
    };
    if let Some(reason) = problem {
        if !ctx.report.retry_scheduled.contains(&target.target_id) {
            ctx.report.retry_scheduled.push(target.target_id.clone());
        }
        return Err(reason);
    }
    Ok(Disposition::Captured {
        pinned_cut: progress
            .before
            .map(|version| format!("rowsUpdatedAt={version}")),
    })
}

struct ArcMetadata {
    max: u64,
    historic: bool,
    edited: i64,
    oid: String,
}

fn arcgis_meta(metadata: &Value) -> Result<ArcMetadata, String> {
    let max = metadata
        .get("maxRecordCount")
        .and_then(Value::as_u64)
        .filter(|max| *max > 0)
        .ok_or_else(|| "layer metadata has no positive maxRecordCount".to_string())?;
    let historic = metadata
        .pointer("/archivingInfo/supportsQueryWithHistoricMoment")
        .or_else(|| metadata.get("supportsQueryWithHistoricMoment"))
        .or_else(|| {
            metadata
                .get("advancedQueryCapabilities")
                .and_then(|value| value.get("supportsQueryWithHistoricMoment"))
        })
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| "historic-moment capability is not a boolean".to_string())
        })
        .transpose()?
        .unwrap_or(false);
    let edited = metadata
        .get("editingInfo")
        .and_then(|value| value.get("dataLastEditDate"))
        .and_then(Value::as_i64)
        .filter(|edit| *edit >= 0)
        .ok_or_else(|| "layer metadata has no valid dataLastEditDate".to_string())?;
    let oid = metadata
        .get("objectIdField")
        .and_then(Value::as_str)
        .filter(|oid| !oid.is_empty())
        .ok_or_else(|| "layer metadata has no objectIdField".to_string())?
        .to_string();
    // This observed name becomes a SQL identifier and query parameter.
    // Restrict it to unreserved ASCII identifier bytes before interpolation.
    if !oid
        .bytes()
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        || !oid
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err("layer objectIdField is not a safe ASCII identifier".into());
    }
    Ok(ArcMetadata {
        max,
        historic,
        edited,
        oid,
    })
}

fn transfer_complete(value: &Value, what: &str) -> Result<(), String> {
    match value.get("exceededTransferLimit") {
        None | Some(Value::Bool(false)) => Ok(()),
        Some(Value::Bool(true)) => Err(format!("{what} exceeded the transfer limit")),
        Some(_) => Err(format!("{what} has an invalid exceededTransferLimit flag")),
    }
}

fn object_id(value: &Value) -> Result<i64, String> {
    value
        .as_i64()
        .filter(|id| *id >= 0)
        .ok_or_else(|| "object ID is not a nonnegative integer".into())
}

#[derive(Default)]
struct ArcProgress {
    before: Option<i64>,
    after: Option<i64>,
    historic: bool,
    ids: Option<u64>,
}

pub(super) fn arcgis(ctx: &mut Ctx<'_>, target: &Target, page_size: u32) -> Outcome {
    let mut evidence = Evidence::default();
    let mut progress = ArcProgress::default();
    let result = arcgis_read(ctx, target, page_size, &mut evidence, &mut progress);
    // A mixed-release read is not admitted, and the layer is read again.
    if matches!((progress.before, progress.after), (Some(b), Some(a)) if b != a)
        && !ctx.report.retry_scheduled.contains(&target.target_id)
    {
        ctx.report.retry_scheduled.push(target.target_id.clone());
    }
    let upstream = match progress.ids {
        Some(object_ids) => Upstream::ArcGis {
            data_last_edit_before: progress.before,
            data_last_edit_after: progress.after,
            supports_historic_moment: progress.historic,
            object_ids,
        },
        None => Upstream::Absent,
    };
    evidence.finish(ctx, result, upstream)
}

fn arcgis_read(
    ctx: &mut Ctx<'_>,
    target: &Target,
    page_size: u32,
    evidence: &mut Evidence,
    progress: &mut ArcProgress,
) -> Result<Disposition, String> {
    if page_size == 0 {
        return Err("ArcGIS page size must be positive".into());
    }
    let layer = target.endpoint.trim_end_matches('/');
    let metadata_url = format!("{layer}?f=json");
    let cut = (ctx.now)();
    let metadata = json_body(
        evidence.get(ctx, &metadata_url, "application/json")?,
        "layer metadata before",
    )?;
    transfer_complete(&metadata, "layer metadata before")?;
    let before = arcgis_meta(&metadata)?;
    progress.before = Some(before.edited);
    progress.historic = before.historic;
    if before.historic && (cut < 0 || cut < before.edited) {
        return Err("local historicMoment is earlier than the observed layer edit; a trustworthy cut is unavailable".into());
    }
    // The enumeration and every chunk must use exactly the same pinned cut.
    let moment = if before.historic {
        format!("&historicMoment={cut}")
    } else {
        String::new()
    };
    let ids_json = json_body(
        evidence.get(
            ctx,
            &format!("{layer}/query?where=1%3D1&returnIdsOnly=true&f=json{moment}"),
            "application/json",
        )?,
        "object ID enumeration",
    )?;
    transfer_complete(&ids_json, "object ID enumeration")?;
    // Some publishers omit this redundant name, including empty layers.
    // The independently validated metadata still supplies the field. If the
    // enumeration does name it, require an exact, well-formed match.
    if let Some(oid) = ids_json.get("objectIdFieldName")
        && oid.as_str() != Some(before.oid.as_str())
    {
        return Err("object ID field changed between metadata and enumeration".into());
    }
    let values = ids_json
        .get("objectIds")
        .and_then(Value::as_array)
        .ok_or_else(|| "object ID enumeration has no objectIds array".to_string())?;
    let ids: BTreeSet<i64> = values.iter().map(object_id).collect::<Result<_, _>>()?;
    if ids.len() != values.len() {
        return Err("duplicate object IDs in the ID list".into());
    }
    progress.ids = Some(ids.len() as u64);
    let ids: Vec<i64> = ids.into_iter().collect();
    // Bound the expected feature count even when a service advertises more.
    let chunk =
        usize::try_from(before.max.min(u64::from(page_size)).min(2000)).expect("at most 2000");
    for part in ids.chunks(chunk) {
        let lo = part[0];
        let hi = part[part.len() - 1];
        let oid = &before.oid;
        let body = json_body(
            evidence.get(
                ctx,
                &format!("{layer}/query?where={oid}%3E%3D{lo}%20AND%20{oid}%3C%3D{hi}&outFields=*&orderByFields={oid}&f=json{moment}"),
                "application/json",
            )?,
            "feature chunk",
        )?;
        transfer_complete(&body, "feature chunk")?;
        let features = body
            .get("features")
            .and_then(Value::as_array)
            .ok_or_else(|| "feature chunk has no features array".to_string())?;
        let mut received = BTreeSet::new();
        for feature in features {
            let id = feature
                .get("attributes")
                .and_then(|attrs| attrs.get(&before.oid))
                .ok_or_else(|| {
                    format!(
                        "chunk starting at ID {}: feature has no {}",
                        part[0], before.oid
                    )
                })?;
            received.insert(
                object_id(id)
                    .map_err(|error| format!("chunk starting at ID {}: {error}", part[0]))?,
            );
        }
        let expected: BTreeSet<i64> = part.iter().copied().collect();
        if features.len() != part.len() || received != expected {
            return Err(format!(
                "chunk starting at ID {}: {} missing, {} unexpected, {} duplicated",
                part[0],
                expected.difference(&received).count(),
                received.difference(&expected).count(),
                features.len() - received.len()
            ));
        }
    }
    let metadata = json_body(
        evidence.get(ctx, &metadata_url, "application/json")?,
        "layer metadata after",
    )?;
    transfer_complete(&metadata, "layer metadata after")?;
    let after = arcgis_meta(&metadata)?;
    progress.after = Some(after.edited);
    if before.oid != after.oid || before.historic != after.historic {
        return Err("layer query capabilities or object ID field changed during the read".into());
    }
    if before.edited != after.edited {
        return Err("layer edited during the read (dataLastEditDate moved)".into());
    }
    if before.historic {
        Ok(Disposition::Captured {
            pinned_cut: Some(format!("historicMoment={cut}")),
        })
    } else {
        Ok(Disposition::CapturedUnpinned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appj::TargetClass;
    use crate::capture::Report;
    use crate::fetch::{NetError, Transport};
    use crate::inventory::{AccessMode, Role};
    use serde_json::json;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::time::Duration;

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
                .expect("unexpected extra request")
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

    fn run(
        method: AccessMode,
        responses: Vec<Result<Response, NetError>>,
    ) -> (Box<Got>, Vec<String>, Report, Option<String>) {
        let transport = Scripted {
            responses: RefCell::new(responses.into()),
            requests: RefCell::new(Vec::new()),
        };
        let target = Target {
            target_id: "fixture".into(),
            src: "SRC-US-043".into(),
            class: TargetClass::AgTransportEp724Mirror,
            role: Role::Data,
            expected_title: "fixture".into(),
            endpoint: "https://fixture.invalid".into(),
            method,
            expected_support: "fixture".into(),
            listing_evidence: "fixture".into(),
            known_gap: None,
            revision_of: None,
            publisher_note: None,
            provisional: false,
        };
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let out = std::env::temp_dir().join(format!(
            "frr-acquisition-unit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut report = Report::default();
        let now = || 1000;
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
            let outcome = match &target.method {
                AccessMode::Soda { dataset } => soda(&mut ctx, &target, dataset),
                AccessMode::ArcGisRest { page_size } => arcgis(&mut ctx, &target, *page_size),
                _ => unreachable!(),
            };
            (outcome, ctx.manual_refusal)
        };
        let Outcome::Got(got) = outcome else {
            panic!("received responses must survive as custody evidence")
        };
        (got, transport.requests.into_inner(), report, refusal)
    }

    fn soda_fixture() -> Vec<Result<Response, NetError>> {
        [
            r#"{"id":"ds1","rowsUpdatedAt":10}"#,
            r#"[{"count":"1"}]"#,
            "week,note\n2026-11-30,\"quoted\nline with \"\"quotes\"\"\"\n",
            r#"[{"count":"1"}]"#,
            r#"{"id":"ds1","rowsUpdatedAt":10}"#,
        ]
        .iter()
        .map(|body| Ok(response(body)))
        .collect()
    }

    fn soda_method() -> AccessMode {
        AccessMode::Soda {
            dataset: "ds1".into(),
        }
    }

    fn arcgis_fixture(historic: bool) -> Vec<Result<Response, NetError>> {
        let metadata = format!(
            r#"{{"maxRecordCount":2,"objectIdField":"OID","supportsQueryWithHistoricMoment":{historic},"editingInfo":{{"dataLastEditDate":10}}}}"#
        );
        vec![
            Ok(response(&metadata)),
            Ok(response(r#"{"objectIdFieldName":"OID","objectIds":[1,2]}"#)),
            Ok(response(
                r#"{"features":[{"attributes":{"OID":1}},{"attributes":{"OID":2}}]}"#,
            )),
            Ok(response(&metadata)),
        ]
    }

    fn arcgis_method() -> AccessMode {
        AccessMode::ArcGisRest { page_size: 2000 }
    }

    fn partial(got: &Got) -> &str {
        match &got.disposition {
            Disposition::Partial { reason } => reason,
            other => panic!("incomplete acquisition was certified: {other:?}"),
        }
    }

    #[test]
    fn streaming_csv_validation_is_independent_of_chunk_boundaries() {
        let text = "\u{feff}week,note\r\n2026-11-30,\"é — line\nwith \"\"quotes\"\"\"\r\n";
        for chunk_size in 1..=text.len() {
            let mut input = CsvInput::default();
            for chunk in text.as_bytes().chunks(chunk_size) {
                input.feed(chunk);
            }
            let observed = input
                .finish()
                .expect("valid quoting and UTF-8 across chunks");
            assert_eq!(observed.records, 1, "chunk size {chunk_size}");
            assert_eq!(observed.header, ["week", "note"]);
            assert_eq!(
                observed.coverage.as_deref(),
                Some("2026-11-30..2026-11-30 (week)")
            );
        }
        for bytes in [
            b"a,b\n1,\xe2".as_slice(),
            b"a,b\n1,\xed\xa0\x80\n",
            b"a,b\n1,\"unclosed",
        ] {
            for chunk_size in 1..=bytes.len() {
                let mut input = CsvInput::default();
                for chunk in bytes.chunks(chunk_size) {
                    input.feed(chunk);
                }
                assert!(
                    input.finish().is_err(),
                    "invalid stream must not be certified for chunk size {chunk_size}"
                );
            }
        }
    }

    #[test]
    fn soda_complete_brackets_export_with_counts_and_versions_and_keeps_every_response() {
        let (got, requests, report, _) = run(soda_method(), soda_fixture());
        assert_eq!(
            got.blobs.len() + got.staged.len(),
            5,
            "both counts and both metadata observations remain evidence"
        );
        assert!(
            matches!(got.disposition, Disposition::Captured { pinned_cut: Some(ref pin) } if pin == "rowsUpdatedAt=10")
        );
        assert_eq!(
            requests[1], requests[3],
            "the post-export row count is actually requested"
        );
        assert_eq!(
            requests[0], requests[4],
            "metadata brackets all data requests"
        );
        assert_eq!(
            got.observed_coverage.as_deref(),
            Some("2026-11-30..2026-11-30 (week)")
        );
        assert!(matches!(
            got.upstream,
            Upstream::Socrata {
                observed_rows: 1,
                metadata_rows: Some(1),
                ..
            }
        ));
        assert!(report.retry_scheduled.is_empty());
        assert_eq!(
            got.staged.len(),
            1,
            "the full export stays out of in-memory response blobs"
        );
        assert_eq!(got.blobs.len(), 4);
        let export = std::fs::read(&got.staged[0].path).unwrap();
        assert_eq!(got.staged[0].bytes, export.len() as u64);
        assert_eq!(got.staged[0].sha256, crate::sha256_hex(&export));
    }

    #[test]
    fn soda_changed_count_or_version_cannot_complete_and_schedules_retry() {
        for (index, replacement, expected) in [
            (3, r#"[{"count":"2"}]"#, "2 after"),
            (
                4,
                r#"{"id":"ds1","rowsUpdatedAt":11}"#,
                "updated during export",
            ),
        ] {
            let mut responses = soda_fixture();
            responses[index] = Ok(response(replacement));
            let (got, _, report, _) = run(soda_method(), responses);
            assert!(partial(&got).contains(expected));
            assert_eq!(got.blobs.len() + got.staged.len(), 5);
            assert_eq!(report.retry_scheduled, ["fixture"]);
        }
    }

    #[test]
    fn soda_malformed_csv_and_missing_version_are_partial_with_raw_bytes() {
        for csv in [
            "a,b\n1,\"unfinished",
            "a,b\n1\n",
            "a,b\n1,x\"bad\n",
            "a,b\n1,\"x\"tail\n",
        ] {
            let mut responses = soda_fixture();
            responses[2] = Ok(response(csv));
            let (got, requests, _, _) = run(soda_method(), responses);
            assert!(partial(&got).contains("CSV"), "{csv:?}");
            assert_eq!(requests.len(), 3);
            assert_eq!(std::fs::read(&got.staged[0].path).unwrap(), csv.as_bytes());
        }
        let mut responses = soda_fixture();
        responses[0] = Ok(response(r#"{"id":"ds1"}"#));
        let (got, requests, _, _) = run(soda_method(), responses);
        assert!(partial(&got).contains("rowsUpdatedAt"));
        assert_eq!(
            got.upstream,
            Upstream::Absent,
            "an export that was never observed has no observed zero count"
        );
        assert_eq!(
            requests.len(),
            1,
            "missing before-version never becomes a pinned snapshot"
        );
    }

    #[test]
    fn soda_export_survives_a_later_transport_or_metadata_failure() {
        for failure in [
            Err(NetError("connection closed before response".into())),
            Ok(Response {
                status: 404,
                ..response("metadata removed")
            }),
            Ok(response("not JSON")),
        ] {
            let mut responses = soda_fixture();
            responses[4] = failure;
            let (got, requests, _, _) = run(soda_method(), responses);
            partial(&got);
            assert_eq!(requests.len(), 5);
            assert!(
                std::fs::read(&got.staged[0].path)
                    .unwrap()
                    .starts_with(b"week,note\n"),
                "export bytes must survive the failed after-check"
            );
            assert!(
                got.schema_observed.is_some(),
                "already observed schema is retained"
            );
            assert!(got.blobs.len() + got.staged.len() >= 4);
        }
    }

    #[test]
    fn interrupted_403_stops_bulk_requests_and_preserves_manual_refusal_and_prefix() {
        let mut responses = soda_fixture();
        responses[3] = Ok(Response {
            status: 403,
            body_error: Some("connection reset".into()),
            ..response("access denied prefix")
        });
        let (got, requests, report, refusal) = run(soda_method(), responses);
        assert!(partial(&got).contains("403"));
        assert_eq!(
            requests.len(),
            4,
            "no metadata request or retry is made after 403"
        );
        assert_eq!(got.blobs.len() + got.staged.len(), 4);
        assert_eq!(got.blobs.last().unwrap().0, b"access denied prefix");
        assert!(matches!(
            got.retrieval,
            Retrieval::Automated {
                http_status: 403,
                ..
            }
        ));
        assert!(refusal.is_some());
        assert!(report.retry_scheduled.is_empty());
    }

    #[test]
    fn interrupted_200_export_is_retained_but_never_counted_complete() {
        let mut responses = soda_fixture();
        responses[2] = Ok(Response {
            body_error: Some("short Content-Length".into()),
            ..response("week,note\n2026-11-")
        });
        let (got, requests, _, refusal) = run(soda_method(), responses);
        assert!(partial(&got).contains("incomplete response"));
        assert_eq!(requests.len(), 3);
        assert_eq!(
            std::fs::read(&got.staged[0].path).unwrap(),
            b"week,note\n2026-11-"
        );
        assert!(got.schema_observed.is_none());
        assert!(refusal.is_none());
    }

    #[test]
    fn arcgis_unsafe_object_id_field_refuses_before_any_query() {
        for field in [
            "OID OR 1=1--",
            "OID&f=geojson",
            "OID/x",
            "\"OID\"",
            "1OID",
            "ÓID",
        ] {
            let mut responses = arcgis_fixture(false);
            let metadata = serde_json::json!({
                "maxRecordCount": 2, "objectIdField": field,
                "supportsQueryWithHistoricMoment": false,
                "editingInfo": { "dataLastEditDate": 10 }
            });
            responses[0] = Ok(response(&metadata.to_string()));
            let (got, requests, _, _) = run(arcgis_method(), responses);
            assert!(partial(&got).contains("safe ASCII identifier"), "{field}");
            assert_eq!(
                requests.len(),
                1,
                "unsafe metadata must never become URL or SQL input"
            );
            assert_eq!(got.upstream, Upstream::Absent);
            assert_eq!(
                got.blobs.len(),
                1,
                "refused metadata remains custody evidence"
            );
        }
    }

    #[test]
    fn arcgis_id_enumeration_rejects_missing_malformed_duplicate_and_truncated_ids() {
        for body in [
            r#"{"error":{"code":400}}"#,
            r#"{}"#,
            r#"{"objectIdFieldName":"OID","objectIds":[1,"2"]}"#,
            r#"{"objectIdFieldName":"OID","objectIds":[1,1]}"#,
            r#"{"objectIdFieldName":"OTHER","objectIds":[1,2]}"#,
            r#"{"objectIdFieldName":"OID","objectIds":[1,2],"exceededTransferLimit":true}"#,
        ] {
            let mut responses = arcgis_fixture(false);
            responses[1] = Ok(response(body));
            let (got, requests, _, _) = run(arcgis_method(), responses);
            partial(&got);
            assert_eq!(
                requests.len(),
                2,
                "bad enumeration must stop before feature requests: {body}"
            );
            assert_eq!(got.blobs[1].0, body.as_bytes());
            assert_eq!(
                got.upstream,
                Upstream::Absent,
                "invalid enumeration is not an observed empty ID set"
            );
        }
    }

    #[test]
    fn arcgis_every_feature_must_have_one_requested_id_and_no_transfer_limit() {
        for body in [
            r#"{"features":[{"attributes":{"OID":1}},{"attributes":{"OID":2}},{"attributes":{}}]}"#,
            r#"{"features":[{"attributes":{"OID":1}}]}"#,
            r#"{"features":[{"attributes":{"OID":1}},{"attributes":{"OID":1}}]}"#,
            r#"{"features":[{"attributes":{"OID":1}},{"attributes":{"OID":3}}]}"#,
            r#"{"features":[{"attributes":{"OID":1}},{"attributes":{"OID":2}}],"exceededTransferLimit":true}"#,
        ] {
            let mut responses = arcgis_fixture(false);
            responses[2] = Ok(response(body));
            let (got, requests, _, _) = run(arcgis_method(), responses);
            partial(&got);
            assert_eq!(requests.len(), 3);
            assert_eq!(
                got.blobs[2].0,
                body.as_bytes(),
                "even malformed feature rows are custody evidence"
            );
        }
    }

    #[test]
    fn arcgis_historic_moment_pins_enumeration_and_chunks_and_retains_final_metadata() {
        for historic in [false, true] {
            let (got, requests, _, _) = run(arcgis_method(), arcgis_fixture(historic));
            assert_eq!(
                got.blobs.len() + got.staged.len(),
                4,
                "final metadata is needed to substantiate the edit-date comparison"
            );
            for request in &requests[1..3] {
                assert_eq!(
                    request.contains("historicMoment=1000"),
                    historic,
                    "enumeration and chunks must use the same cut: {request}"
                );
            }
            assert!(
                requests[2]
                    .contains("where=OID%3E%3D1%20AND%20OID%3C%3D2&outFields=*&orderByFields=OID"),
                "bounded range queries avoid publisher URL-length failures: {}",
                requests[2]
            );
            assert!(!requests[2].contains("objectIds="));
            if historic {
                assert!(
                    matches!(got.disposition, Disposition::Captured { pinned_cut: Some(ref cut) } if cut == "historicMoment=1000")
                );
            } else {
                assert_eq!(got.disposition, Disposition::CapturedUnpinned);
            }
        }
    }

    #[test]
    fn arcgis_failed_after_check_keeps_features_and_cannot_certify_missing_edit_metadata() {
        for failure in [
            Err(NetError("final metadata unavailable".into())),
            Ok(response(r#"{"error":{"code":500}}"#)),
            Ok(response(r#"{"maxRecordCount":2,"objectIdField":"OID"}"#)),
        ] {
            let mut responses = arcgis_fixture(false);
            responses[3] = failure;
            let (got, requests, _, _) = run(arcgis_method(), responses);
            partial(&got);
            assert_eq!(requests.len(), 4);
            assert!(got.blobs[2].0.starts_with(b"{\"features\":"));
            assert!(matches!(
                got.upstream,
                Upstream::ArcGis {
                    data_last_edit_before: Some(10),
                    data_last_edit_after: None,
                    ..
                }
            ));
        }
    }

    #[test]
    fn redirect_is_preserved_without_following_response_supplied_url() {
        let response = Response {
            status: 302,
            location: Some("https://other.invalid/export?Expires=1&Signature=s3cr3t".into()),
            ..response("redirect")
        };
        let (got, requests, _, _) = run(soda_method(), vec![Ok(response)]);
        assert!(partial(&got).contains("not followed"));
        assert!(
            partial(&got).contains("https://other.invalid/export (query omitted)")
                && !partial(&got).contains("s3cr3t"),
            "a signed redirect's credential is never recorded: {}",
            partial(&got)
        );
        assert_eq!(requests.len(), 1);
        assert!(requests[0].starts_with("https://fixture.invalid/"));
        assert_eq!(got.blobs[0].0, b"redirect");
    }

    // Preserve the adapter-integrity assertions added concurrently on main,
    // exercising the shared transport/custody implementation instead of a
    // second set of production-only fetch closures.
    fn migrated_metadata(historic: bool) -> Value {
        json!({
            "maxRecordCount": 2, "objectIdField": "OBJECTID",
            "archivingInfo": {"supportsQueryWithHistoricMoment": historic},
            "editingInfo": {"dataLastEditDate": 100}
        })
    }

    fn migrated_features(ids: &[i64]) -> Value {
        json!({"features": ids.iter()
            .map(|id| json!({"attributes": {"OBJECTID": id}}))
            .collect::<Vec<_>>()})
    }

    fn migrated_arcgis_case(
        before: Value,
        ids: Value,
        chunks: Vec<Value>,
        after: Value,
    ) -> (Box<Got>, Vec<String>) {
        let mut responses = vec![
            Ok(response(&before.to_string())),
            Ok(response(&ids.to_string())),
        ];
        responses.extend(
            chunks
                .into_iter()
                .map(|chunk| Ok(response(&chunk.to_string()))),
        );
        responses.push(Ok(response(&after.to_string())));
        let (got, requests, _, _) = run(AccessMode::ArcGisRest { page_size: 2 }, responses);
        (got, requests)
    }

    fn migrated_assert_partial(disposition: &Disposition, context: &str) {
        assert!(
            matches!(disposition, Disposition::Partial { .. }),
            "{context} must not claim complete capture: {disposition:?}"
        );
    }

    fn migrated_chunk_problem(body: &Value, part: &[i64], oid_field: &str) -> Option<String> {
        let mut metadata = migrated_metadata(false);
        metadata["objectIdField"] = json!(oid_field);
        let (got, _) = migrated_arcgis_case(
            metadata.clone(),
            json!({"objectIds": part}),
            vec![body.clone()],
            metadata,
        );
        match got.disposition {
            Disposition::Partial { reason } => Some(reason),
            _ => None,
        }
    }

    #[test]
    fn arcgis_historic_enumeration_and_chunks_share_documented_cut() {
        for historic in [false, true] {
            let (got, requests) = migrated_arcgis_case(
                migrated_metadata(historic),
                json!({"objectIdFieldName": "OBJECTID", "objectIds": [1, 2, 3]}),
                vec![migrated_features(&[1, 2]), migrated_features(&[3])],
                migrated_metadata(historic),
            );
            assert_eq!(
                got.blobs.len(),
                5,
                "both metadata snapshots, IDs and two chunks are retained"
            );
            assert_eq!(
                serde_json::from_slice::<Value>(&got.blobs.last().unwrap().0).unwrap(),
                migrated_metadata(historic),
                "the post-acquisition metadata must survive as raw provenance"
            );
            let queries: Vec<_> = requests
                .iter()
                .filter(|url| url.contains("/query?"))
                .collect();
            assert_eq!(queries.len(), 3, "one enumeration and two bounded chunks");
            assert!(queries[0].contains("returnIdsOnly=true"));
            for url in queries {
                assert_eq!(
                    url.ends_with("&historicMoment=1000"),
                    historic,
                    "every query must share the declared cut: {url}"
                );
            }
            if historic {
                assert_eq!(
                    got.disposition,
                    Disposition::Captured {
                        pinned_cut: Some("historicMoment=1000".to_string()),
                    }
                );
            } else {
                assert_eq!(got.disposition, Disposition::CapturedUnpinned);
            }
        }
        eprintln!(
            "checked documented archivingInfo and identical cut on ID enumeration and every chunk"
        );
    }

    #[test]
    fn arcgis_rejects_missing_invalid_and_duplicate_object_ids() {
        for ids in [
            json!({}),
            json!({"objectIds": null}),
            json!({"objectIds": "1,2"}),
            json!({"objectIds": [1, "2"]}),
            json!({"objectIds": [1, 2.5]}),
            json!({"objectIds": [1, 1]}),
        ] {
            let (got, requests) = migrated_arcgis_case(
                migrated_metadata(false),
                ids.clone(),
                Vec::new(),
                migrated_metadata(false),
            );
            migrated_assert_partial(&got.disposition, &format!("ID payload {ids}"));
            assert_eq!(
                requests.len(),
                2,
                "invalid ID universe stops before feature queries or an unnecessary after-check"
            );
        }
        let (empty, _) = migrated_arcgis_case(
            migrated_metadata(false),
            json!({"objectIds": []}),
            Vec::new(),
            migrated_metadata(false),
        );
        assert_eq!(
            empty.disposition,
            Disposition::CapturedUnpinned,
            "an explicitly empty valid layer differs from an absent ID list"
        );
        eprintln!(
            "missing, malformed, fractional and duplicate IDs refused; explicit empty layer accepted"
        );
    }

    #[test]
    fn arcgis_service_errors_and_transfer_limits_are_partial() {
        for ids in [
            json!({"error": {"code": 400, "message": "query failed"}}),
            json!({"objectIds": [], "exceededTransferLimit": true}),
            json!({"objectIds": [], "exceededTransferLimit": "true"}),
        ] {
            let (got, _) = migrated_arcgis_case(
                migrated_metadata(false),
                ids.clone(),
                Vec::new(),
                migrated_metadata(false),
            );
            migrated_assert_partial(&got.disposition, &format!("ID response {ids}"));
        }
        for chunk in [
            json!({"error": {"code": 400, "message": "query failed"}}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}], "exceededTransferLimit": true}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}], "exceededTransferLimit": "true"}),
        ] {
            let (got, _) = migrated_arcgis_case(
                migrated_metadata(false),
                json!({"objectIds": [1]}),
                vec![chunk.clone()],
                migrated_metadata(false),
            );
            migrated_assert_partial(&got.disposition, &format!("chunk response {chunk}"));
        }
        eprintln!(
            "HTTP-200 service errors and transfer-limit flags never count as complete layers"
        );
    }

    #[test]
    fn arcgis_requires_edit_times_before_and_after_even_for_historic_queries() {
        for historic in [false, true] {
            for missing in [0, 1, 2] {
                let mut before = migrated_metadata(historic);
                let mut after = migrated_metadata(historic);
                if missing != 1 {
                    before["editingInfo"] = json!({});
                }
                if missing != 0 {
                    after["editingInfo"] = json!({});
                }
                let (got, _) = migrated_arcgis_case(
                    before,
                    json!({"objectIds": [1]}),
                    vec![migrated_features(&[1])],
                    after,
                );
                migrated_assert_partial(&got.disposition, "missing dataLastEditDate");
            }
        }
        for invalid in [json!("100"), json!(-1), json!(1.5)] {
            let mut meta = migrated_metadata(false);
            meta["editingInfo"]["dataLastEditDate"] = invalid;
            let (got, _) =
                migrated_arcgis_case(meta.clone(), json!({"objectIds": []}), Vec::new(), meta);
            migrated_assert_partial(&got.disposition, "invalid dataLastEditDate");
        }
        eprintln!(
            "both actual nonnegative millisecond edit times required; missing equals missing cannot pass"
        );
    }

    #[test]
    fn arcgis_feature_identity_check_does_not_filter_malformed_features() {
        for body in [
            json!({}),
            json!({"features": null}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}, {}]}),
            json!({"features": [{"attributes": {"OBJECTID": "1"}}]}),
            migrated_features(&[1, 1]),
            migrated_features(&[1, 2]),
            migrated_features(&[]),
        ] {
            let problem = migrated_chunk_problem(&body, &[1], "OBJECTID");
            assert!(
                problem.is_some(),
                "malformed or non-exact feature set must fail: {body}"
            );
        }
        assert!(migrated_chunk_problem(&migrated_features(&[1]), &[1], "OBJECTID").is_none());
        eprintln!("checked all features, including malformed extras, duplicates and missing IDs");
    }

    #[test]
    fn arcgis_requires_a_declared_positive_record_limit() {
        for limit in [
            None,
            Some(json!(null)),
            Some(json!(0)),
            Some(json!(-1)),
            Some(json!("2")),
        ] {
            let mut before = migrated_metadata(false);
            if let Some(limit) = limit {
                before["maxRecordCount"] = limit;
            } else {
                before.as_object_mut().unwrap().remove("maxRecordCount");
            }
            let (got, _) = migrated_arcgis_case(
                before,
                json!({"objectIds": [1]}),
                vec![migrated_features(&[1])],
                migrated_metadata(false),
            );
            migrated_assert_partial(
                &got.disposition,
                "missing or invalid publisher record limit",
            );
        }
        eprintln!(
            "missing, zero, negative and nonnumeric publisher record limits cannot certify bounded capture"
        );
    }

    fn soda_integrity_case(
        before: Value,
        before_count: Value,
        bytes: &[u8],
        after_count: Value,
        after: Value,
    ) -> (Disposition, observe::CsvObservation) {
        let responses = vec![
            Ok(response(&before.to_string())),
            Ok(response(&before_count.to_string())),
            Ok(Response {
                body: bytes.to_vec(),
                ..response("")
            }),
            Ok(response(&after_count.to_string())),
            Ok(response(&after.to_string())),
        ];
        let (got, _, _, _) = run(soda_method(), responses);
        let observed = observe::CsvObservation {
            records: match &got.upstream {
                Upstream::Socrata { observed_rows, .. } => *observed_rows,
                _ => 0,
            },
            header: got.schema_observed.clone().unwrap_or_default(),
            coverage: got.observed_coverage.clone(),
        };
        (got.disposition, observed)
    }

    #[test]
    fn soda_requires_real_version_metadata_and_dataset_identity() {
        let valid = json!({"id": "ds1", "rowsUpdatedAt": 100});
        for invalid in [
            json!({"id": "ds1"}),
            json!({"id": "ds1", "rowsUpdatedAt": null}),
            json!({"id": "ds1", "rowsUpdatedAt": "100"}),
            json!({"id": "ds1", "rowsUpdatedAt": -1}),
            json!({"id": "wrong", "rowsUpdatedAt": 100}),
            json!({"rowsUpdatedAt": 100}),
        ] {
            for (before, after) in [
                (invalid.clone(), valid.clone()),
                (valid.clone(), invalid.clone()),
                (invalid.clone(), invalid.clone()),
            ] {
                let (disposition, _) = soda_integrity_case(
                    before,
                    json!([{"count": "1"}]),
                    b"week\n2026-11-30\n",
                    json!([{"count": "1"}]),
                    after,
                );
                migrated_assert_partial(
                    &disposition,
                    "missing/invalid version or dataset metadata",
                );
            }
        }
        eprintln!(
            "Socrata cannot call missing, malformed or wrong-dataset version metadata a stable cut"
        );
    }

    #[test]
    fn soda_checks_counts_on_both_sides_of_the_export() {
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        for (before, after) in [(1, 2), (2, 1), (2, 2)] {
            let (disposition, _) = soda_integrity_case(
                metadata.clone(),
                json!([{"count": before}]),
                b"week\n2026-11-30\n",
                json!([{"count": after}]),
                metadata.clone(),
            );
            migrated_assert_partial(
                &disposition,
                "changed census or census mismatch with streamed rows",
            );
        }
        let (valid, _) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "1"}]),
            b"week\n2026-11-30\n",
            json!([{"count": "1"}]),
            metadata,
        );
        assert!(matches!(valid, Disposition::Captured { .. }));
        eprintln!(
            "both census snapshots must agree with the streaming row count at a stable version"
        );
    }

    #[test]
    fn soda_rejects_missing_or_ambiguous_counts_and_headerless_exports() {
        for invalid in [
            json!([]),
            json!([{}]),
            json!([{"unexpected": "0"}]),
            json!([{"count": "0"}, {"count": "0"}]),
            json!([{"count": "0", "unexpected": "1"}]),
            json!([{"count": -1}]),
            json!([{"count": 1.5}]),
        ] {
            assert!(soda_count(&invalid).is_err(), "invalid census: {invalid}");
            let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
            let (disposition, _) = soda_integrity_case(
                metadata.clone(),
                json!([{"count": "0"}]),
                b"week\n",
                invalid,
                metadata,
            );
            migrated_assert_partial(&disposition, "invalid post-export census");
        }
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        let (disposition, _) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "0"}]),
            b"",
            json!([{"count": "0"}]),
            metadata,
        );
        migrated_assert_partial(&disposition, "headerless export");
        eprintln!(
            "invalid/ambiguous census responses and an empty body cannot pass as zero-row exports"
        );
    }

    #[test]
    fn soda_valid_cut_retains_observations_and_mutation_is_partial() {
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        let (valid, observed) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "1"}]),
            b"week,comment\n2026-11-30,\"line one\nline two\"\n",
            json!([{"count": 1}]),
            metadata.clone(),
        );
        assert_eq!(
            valid,
            Disposition::Captured {
                pinned_cut: Some("rowsUpdatedAt=100".to_string()),
            }
        );
        assert_eq!(
            observed.header,
            vec!["week".to_string(), "comment".to_string()]
        );
        assert_eq!(
            observed.coverage.as_deref(),
            Some("2026-11-30..2026-11-30 (week)")
        );
        let (moving, _) = soda_integrity_case(
            metadata,
            json!([{"count": "1"}]),
            b"week\n2026-11-30\n",
            json!([{"count": "1"}]),
            json!({"id": "ds1", "rowsUpdatedAt": 101}),
        );
        assert_eq!(
            moving,
            Disposition::Partial {
                reason: "dataset updated during export".to_string(),
            }
        );
        eprintln!(
            "stable chunk-fed multiline CSV preserves schema/coverage; moved version remains Partial"
        );
    }

    #[test]
    fn soda_public_export_url_and_403_manual_disposition() {
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        let responses = vec![
            Ok(response(&metadata.to_string())),
            Ok(response(r#"[{"count":"1"}]"#)),
            Ok(Response {
                status: 403,
                ..response("forbidden")
            }),
        ];
        let (got, requests, report, refusal) = run(soda_method(), responses);
        assert_eq!(
            requests,
            [
                "https://fixture.invalid/api/views/ds1.json",
                "https://fixture.invalid/resource/ds1.json?$select=count(*)",
                "https://fixture.invalid/api/v3/views/ds1/export.csv",
            ]
        );
        migrated_assert_partial(&got.disposition, "export access refusal");
        assert!(
            refusal
                .as_deref()
                .is_some_and(|reason| reason.starts_with("HTTP 403"))
        );
        assert!(
            report.retry_scheduled.is_empty(),
            "403 never schedules another request"
        );
        assert_eq!(
            got.blobs.len(),
            3,
            "metadata, census and refusal body all survive"
        );
        assert_eq!(got.blobs[2].0, b"forbidden");
        eprintln!("SODA3 public export path and terminal manual refusal checked without network");
    }
}
