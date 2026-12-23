//! BD-0011: the GATE-SRC-EP724-ARCHIVE gate record (CV-1).
//!
//! [`build`] writes the record from the frozen inventory, the manifest and
//! BD-0010's `week0_archive_verify` run; the verdict is derived from that
//! evidence, never typed in. [`check`] judges a filed record against the
//! same evidence (BD-0011 tests 2-7): counts by class equal the run's
//! summary, every `Lost` row is listed with its four fields, the date is on
//! or before the deadline, the path is the CV-1 path, the verdict is in the
//! vocabulary and agrees with the evidence, and every evidence link
//! resolves. The ledger rules (declared key, index row, immutability) are
//! BD-0005.1's `xtask registry-check`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use toml::{Table, Value as Toml};

use crate::inventory::Inventory;
use crate::manifest::{Disposition, Row};
use crate::time::format_utc;

pub const GATE: &str = "GATE-SRC-EP724-ARCHIVE";
pub const KEY: &str = "archive";
pub const FILER: &str = "BD-0011";
pub const OWNER_ROW: &str = "§11.12 GATE-SRC-EP724-ARCHIVE";
pub const DEADLINE: &str = "2026-12-31";
pub const WHEN: &str = "Week 0; deadline 2026-12-31.";
/// The owner row's pass criterion, verbatim (§11.12).
pub const CRITERION: &str = "Freeze the enumerated §11.5 inventory, and capture each listed artifact with sha256, retrieval and observed coverage. Re-enumerate through the cutoff and retain revisions. Every target has an expected-file disposition. A complete pass requires every target snapshot, the listing evidence and a verified restore from the second copy. Report complete and lost counts by target class.";
/// The owner row's fail branch, verbatim (§11.12).
pub const ON_FAIL: &str = "Record and surface `Lost{…}` with reason, last attempt and expected support. Admitted captured history stays usable at its recorded support, and gaps propagate to every affected EP 724 product.";
/// The four fields every listed `Lost` file carries.
pub const LOST_FIELDS: [&str; 4] = [
    "expected_title",
    "reason",
    "last_attempt",
    "expected_support",
];

/// The owner row as the `spec` digest covers it.
pub fn owner_row_text() -> String {
    format!("When: {WHEN}\nPass criterion: {CRITERION}\nOn fail: {ON_FAIL}\n")
}

/// `spec`: the digest of the owner row.
pub fn spec_digest() -> String {
    format!("sha256:{}", crate::sha256_hex(owner_row_text().as_bytes()))
}

/// The record's CV-1 path for a filing date.
pub fn record_path(date: &str) -> String {
    format!("docs/delivery/gates/{GATE}/{date}-{KEY}.md")
}

/// The CV-1 event a missed deadline files beside a `NotRun` record.
pub fn notrun_event_path(date: &str) -> String {
    format!("docs/delivery/events/{date}-week0-archive-notrun.md")
}

/// The latest custody row per target (dry-run `Planned` rows never count).
pub fn latest(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let mut m = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r.disposition != Disposition::Planned)
    {
        m.insert(r.target_id.as_str(), r);
    }
    m
}

pub fn disposition_name(d: &Disposition) -> &'static str {
    match d {
        Disposition::Planned => "Planned",
        Disposition::Captured { .. } => "Captured",
        Disposition::CapturedUnpinned => "CapturedUnpinned",
        Disposition::Partial { .. } => "Partial",
        Disposition::Lost { .. } => "Lost",
        Disposition::Superseded { .. } => "Superseded",
    }
}

fn class_name(t: &crate::inventory::Target) -> String {
    serde_json::to_value(t.class)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| format!("{:?}", t.class))
}

/// Inventory targets by class and latest disposition; a target with no
/// custody row counts as `None`.
pub fn counts(inv: &Inventory, rows: &[Row]) -> BTreeMap<String, BTreeMap<String, u64>> {
    let l = latest(rows);
    let mut m: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for t in &inv.target {
        let d = l
            .get(t.target_id.as_str())
            .map_or("None", |r| disposition_name(&r.disposition));
        *m.entry(class_name(t))
            .or_default()
            .entry(d.to_string())
            .or_default() += 1;
    }
    m
}

/// BD-0010's run, as read from its `log.jsonl` or its CV-7 receipt.
#[derive(Debug, Clone)]
pub struct Run {
    pub run_id: String,
    pub runner: String,
    pub script: String,
    pub summary: Value,
}

/// Read BD-0010's run from its `log.jsonl` (the last record must be its
/// summary) or from its committed CV-7 e2e receipt, whose `summary` carries
/// the same counts and `inventory_denominator` and whose `run_dir_digest`
/// is that log's sha256.
pub fn read_run(log: &str) -> Result<Run, String> {
    if let Ok(r) = serde_json::from_str::<Value>(log)
        && r["kind"] == "e2e"
    {
        let mut s = r["summary"].clone();
        let script = r["artifacts"][0]["path"]
            .as_str()
            .and_then(|p| p.strip_prefix("target/e2e/"))
            .and_then(|p| p.split('/').next())
            .ok_or("receipt artifacts do not name a target/e2e/<script>/ run directory")?;
        let obj = s.as_object_mut().ok_or("receipt has no summary object")?;
        obj.insert("tag".into(), "summary".into());
        obj.insert("runner".into(), r["runner"].clone());
        obj.insert("script".into(), script.into());
        return read_run(&s.to_string());
    }
    let last = log
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .ok_or("empty run log")?;
    let s: Value = serde_json::from_str(last).map_err(|e| format!("run log summary: {e}"))?;
    if s["tag"] != "summary" {
        return Err("the run log's last record is not its summary".into());
    }
    let field = |k: &str| {
        s[k].as_str()
            .map(str::to_string)
            .ok_or(format!("run summary has no {k}"))
    };
    if s["inventory_denominator"].as_object().is_none() {
        return Err("run summary has no inventory_denominator".into());
    }
    Ok(Run {
        run_id: field("run_id")?,
        runner: field("runner")?,
        script: field("script")?,
        summary: s,
    })
}

fn n(v: &Value, k: &str) -> u64 {
    v[k].as_u64().unwrap_or(0)
}

/// Whether the run covers exactly these inputs: its summary must name the
/// inventory's digest and the manifest file's sha256 (BD-0010's CV-7
/// receipt carries both). A re-enumeration or capture after the run leaves
/// it unbound until BD-0010 runs again.
pub fn run_binding(run: &Run, inv: &Inventory, manifest_sha256: &str) -> Vec<String> {
    let mut p = Vec::new();
    for (k, want) in [
        ("inventory_digest", inv.inventory.digest.as_str()),
        ("manifest_sha256", manifest_sha256),
    ] {
        match run.summary[k].as_str() {
            Some(got) if got == want => {}
            Some(got) => p.push(format!("the run's {k} is {got}, the input's is {want}")),
            None => p.push(format!("the run summary names no {k}")),
        }
    }
    p
}

/// The verdict the evidence supports, with the reasons for a `Fail`. A pass
/// needs a clean run over the whole inventory and no `Lost`, `Partial` or
/// missing target ("a complete pass requires every target snapshot").
pub fn verdict(inv: &Inventory, rows: &[Row], run: &Run) -> (&'static str, Vec<String>) {
    let s = &run.summary;
    let mut why = Vec::new();
    for k in ["failed", "faults", "skipped", "unexecuted"] {
        if n(s, k) > 0 {
            why.push(format!("the verification run has {k} = {}", n(s, k)));
        }
    }
    let run_targets: u64 = s["inventory_denominator"]
        .as_object()
        .map(|m| {
            m.values()
                .filter_map(Value::as_object)
                .flat_map(|d| d.values().filter_map(Value::as_u64))
                .sum()
        })
        .unwrap_or(0);
    if run_targets != inv.target.len() as u64 {
        why.push(format!(
            "the verification run covers {run_targets} targets; the inventory has {}",
            inv.target.len()
        ));
    }
    let (mut lost, mut partial, mut missing) = (0, 0, 0);
    let l = latest(rows);
    for t in &inv.target {
        match l.get(t.target_id.as_str()).map(|r| &r.disposition) {
            None => missing += 1,
            Some(Disposition::Lost { .. }) => lost += 1,
            Some(Disposition::Partial { .. }) => partial += 1,
            Some(_) => {}
        }
    }
    if lost > 0 {
        why.push(format!(
            "{lost} target(s) are Lost, so not every target has a snapshot"
        ));
    }
    if partial > 0 {
        why.push(format!(
            "{partial} target(s) are Partial, so their snapshot is incomplete"
        ));
    }
    if missing > 0 {
        why.push(format!("{missing} target(s) have no disposition"));
    }
    (if why.is_empty() { "Pass" } else { "Fail" }, why)
}

/// What [`build`] files.
pub struct Build<'a> {
    pub inventory: &'a Inventory,
    pub inventory_path: &'a str,
    pub rows: &'a [Row],
    pub manifest_path: &'a str,
    pub run: &'a Run,
    /// BD-0010's CV-7 receipt for the run, and its sha256.
    pub run_receipt: (&'a str, &'a str),
    /// Further evidence links (receipts, the re-enumeration log, ...).
    pub links: &'a [String],
    /// `registries/archive/week0_reenumeration.jsonl`, verbatim.
    pub reenumeration: &'a str,
    pub commit: &'a str,
    pub date: &'a str,
    pub measured_by: &'a str,
    pub reviewer: &'a str,
}

fn s(v: &str) -> Toml {
    Toml::String(v.to_string())
}

fn cell(v: &str) -> String {
    v.replace('|', "\\|").replace('\n', " ")
}

/// Original rendering for pre-BDX-0129 records and byte-for-byte replay.
pub fn build(b: &Build<'_>) -> Result<String, String> {
    render(b, None)
}

/// Render new records with the same gates and the same six table columns.
/// Only the service coverage cells gain a read-only interpretation.
pub fn build_with_store(b: &Build<'_>, root: &Path) -> Result<String, String> {
    let view = crate::service::project(b.inventory, b.rows, root)?;
    render(b, Some(&view))
}

fn render(b: &Build<'_>, view: Option<&crate::service::View>) -> Result<String, String> {
    if !is_date(b.date) {
        return Err(format!("date {:?} is not YYYY-MM-DD", b.date));
    }
    let (v, why) = verdict(b.inventory, b.rows, b.run);
    let head = crate::manifest::head(b.rows);
    let mut links = vec![b.run_receipt.0.to_string()];
    for l in b.links {
        if !links.contains(l) {
            links.push(l.clone());
        }
    }
    let mut t = Table::new();
    t.insert("gate".into(), s(GATE));
    t.insert("spec".into(), s(&spec_digest()));
    t.insert("check".into(), s(KEY));
    t.insert("kind".into(), s("Integrity"));
    t.insert("commit".into(), s(b.commit));
    t.insert(
        "inputs".into(),
        Toml::Array(vec![s(&b.inventory.inventory.digest), s(&head)]),
    );
    t.insert("measured_by".into(), s(b.measured_by));
    t.insert("date".into(), s(b.date));
    t.insert("verdict".into(), s(v));
    t.insert("filer".into(), s(FILER));
    t.insert("reviewer".into(), s(b.reviewer));
    t.insert("owner_row".into(), s(OWNER_ROW));
    t.insert(
        "evidence_links".into(),
        Toml::Array(links.iter().map(|l| s(l)).collect()),
    );
    t.insert("supersedes".into(), s(""));
    let mut scope = Table::new();
    scope.insert(
        "Support".into(),
        s(&format!(
            "{}@{}",
            b.inventory_path, b.inventory.inventory.digest
        )),
    );
    scope.insert(
        "Vintage".into(),
        s(&format!(
            "captures through {}; manifest head {head}",
            b.date
        )),
    );
    t.insert("scope".into(), Toml::Table(scope));
    let mut exec = Table::new();
    exec.insert("tool".into(), s(&format!("e2e/{}.sh", b.run.script)));
    exec.insert("config".into(), s(""));
    exec.insert("fixture".into(), s(""));
    exec.insert(
        "result".into(),
        s(&format!(
            "passed {} of {}, failed {}, faults {}",
            n(&b.run.summary, "passed"),
            n(&b.run.summary, "denominator"),
            n(&b.run.summary, "failed"),
            n(&b.run.summary, "faults")
        )),
    );
    exec.insert("runner".into(), s(&b.run.runner));
    exec.insert("run_id".into(), s(&b.run.run_id));
    t.insert("execution".into(), Toml::Table(exec));
    let mut ev = Table::new();
    ev.insert("path".into(), s(b.run_receipt.0));
    ev.insert("sha256".into(), s(b.run_receipt.1));
    t.insert("evidence".into(), Toml::Table(ev));
    let mut den = Table::new();
    den.insert("unit".into(), s("targets"));
    den.insert(
        "count".into(),
        Toml::Integer(b.inventory.target.len() as i64),
    );
    den.insert("dependence_unit".into(), s("target"));
    t.insert("denominator".into(), Toml::Table(den));
    let by_class = counts(b.inventory, b.rows);
    let mut measured = Vec::new();
    for (class, ds) in &by_class {
        for (d, c) in ds {
            let mut m = Table::new();
            m.insert("name".into(), s(&format!("{class}/{d}")));
            m.insert("value".into(), s(&c.to_string()));
            m.insert("interval".into(), s(""));
            m.insert("threshold".into(), s(""));
            m.insert("comparator".into(), s(""));
            measured.push(Toml::Table(m));
        }
    }
    t.insert("measured".into(), Toml::Array(measured));
    let l = latest(b.rows);
    let mut lost = Vec::new();
    for tg in &b.inventory.target {
        if let Some(r) = l.get(tg.target_id.as_str())
            && let Disposition::Lost {
                expected_title,
                reason,
                last_attempt,
                expected_support,
            } = &r.disposition
        {
            let mut m = Table::new();
            m.insert("target_id".into(), s(&tg.target_id));
            m.insert("class".into(), s(&class_name(tg)));
            m.insert("expected_title".into(), s(expected_title));
            m.insert("reason".into(), s(reason));
            m.insert("last_attempt".into(), s(&format_utc(*last_attempt)));
            m.insert("expected_support".into(), s(expected_support));
            lost.push(Toml::Table(m));
        }
    }
    let lost_n = lost.len();
    t.insert("lost".into(), Toml::Array(lost.clone()));
    let fm = toml::to_string(&t).map_err(|e| format!("front matter: {e}"))?;

    let mut o = String::new();
    o.push_str("+++\n");
    o.push_str(&fm);
    o.push_str("+++\n\n");
    o.push_str(&format!("# {GATE} — {KEY}, {}\n\n", b.date));
    o.push_str(&format!(
        "Verdict **{v}** against the owner row {OWNER_ROW}, derived by `frr-archive gate-record build` from the evidence linked above."
    ));
    if why.is_empty() {
        o.push_str(" Every target has a snapshot and the verification run passed every step.\n\n");
    } else {
        o.push_str(" Reasons:\n\n");
        for w in &why {
            o.push_str(&format!("- {w}.\n"));
        }
        o.push('\n');
    }
    o.push_str("## Owner row\n\n");
    o.push_str(&format!(
        "- **When:** {WHEN}\n- **Pass criterion:** {CRITERION}\n- **On fail:** {ON_FAIL}\n\n"
    ));
    o.push_str("## Frozen inventory\n\n");
    o.push_str(&format!(
        "`{}`, digest `{}`, {} targets (frozen at {}). Manifest `{}`, head `{head}`, {} rows.\n\n",
        b.inventory_path,
        b.inventory.inventory.digest,
        b.inventory.target.len(),
        b.inventory.inventory.frozen_at,
        b.manifest_path,
        b.rows.len()
    ));
    o.push_str("Re-enumeration history (`registries/archive/week0_reenumeration.jsonl`):\n\n");
    o.push_str("| frozen_at | kind | digest | rows added | rows total |\n|---|---|---|---|---|\n");
    for line in b.reenumeration.lines().filter(|l| !l.trim().is_empty()) {
        let r: Value =
            serde_json::from_str(line).map_err(|e| format!("re-enumeration log: {e}"))?;
        let added = match &r["rows_added"] {
            Value::Array(a) => a.len().to_string(),
            Value::Number(x) => x.to_string(),
            _ => "".into(),
        };
        let digest = r["new_digest"]
            .as_str()
            .or_else(|| r["digest"].as_str())
            .unwrap_or("");
        o.push_str(&format!(
            "| {} | {} | `{}` | {} | {} |\n",
            cell(r["frozen_at"].as_str().unwrap_or("")),
            cell(r["kind"].as_str().unwrap_or("freeze")),
            cell(digest),
            added,
            r["rows_total"]
        ));
    }
    o.push_str("\n## Counts by target class\n\n| class | disposition | targets |\n|---|---|---|\n");
    for (class, ds) in &by_class {
        for (d, c) in ds {
            o.push_str(&format!("| {class} | {d} | {c} |\n"));
        }
    }
    o.push_str(&format!("\n## Lost files ({lost_n})\n\n"));
    if lost_n > 0 {
        o.push_str("| target | expected_title | reason | last_attempt | expected_support |\n|---|---|---|---|---|\n");
        for x in &lost {
            let x = x.as_table().expect("built as a table");
            let g = |k: &str| cell(x[k].as_str().unwrap_or(""));
            o.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                g("target_id"),
                g("expected_title"),
                g("reason"),
                g("last_attempt"),
                g("expected_support")
            ));
        }
    }
    capture_table(&mut o, b.inventory, &l, view);
    Ok(o)
}

/// Preview the actual capture table without creating or filing a gate record.
pub fn preview_table(
    inv: &Inventory,
    rows: &[Row],
    root: &Path,
) -> Result<(String, crate::service::View), String> {
    let view = crate::service::project(inv, rows, root)?;
    let mut out = String::new();
    capture_table(&mut out, inv, &latest(rows), Some(&view));
    Ok((out, view))
}

fn capture_table(
    o: &mut String,
    inv: &Inventory,
    l: &BTreeMap<&str, &Row>,
    view: Option<&crate::service::View>,
) {
    o.push_str("\n## Capture outcome per target\n\n| target | class | disposition | retrieved_at | observed coverage | sha256 |\n|---|---|---|---|---|---|\n");
    for tg in &inv.target {
        let r = l.get(tg.target_id.as_str());
        let d = r.map_or("None", |r| disposition_name(&r.disposition));
        let at = r
            .and_then(|r| r.retrieved_at)
            .map(format_utc)
            .unwrap_or_default();
        let cov = view
            .and_then(|v| v.targets.get(&tg.target_id))
            .map(crate::service::TargetView::cell)
            .or_else(|| r.and_then(|r| r.observed_coverage.clone()))
            .unwrap_or_default();
        let shas = r
            .map(|r| {
                r.blobs
                    .iter()
                    .map(|b| b.sha256.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        o.push_str(&format!(
            "| {} | {} | {d} | {at} | {} | {} |\n",
            cell(&tg.target_id),
            class_name(tg),
            cell(&cov),
            shas
        ));
    }
}

/// `YYYY-MM-DD` with month 01-12 and day 01-31.
pub fn is_date(d: &str) -> bool {
    let b = d.as_bytes();
    let num = |r: std::ops::Range<usize>| d.get(r).and_then(|x| x.parse::<u32>().ok());
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        && num(5..7).is_some_and(|m| (1..=12).contains(&m))
        && num(8..10).is_some_and(|x| (1..=31).contains(&x))
}

/// The record's TOML front matter.
pub fn front_matter(text: &str) -> Result<Table, String> {
    split_front_matter(text).map(|(t, _)| t)
}

/// The front matter and the text after its closing `+++` line.
pub fn split_front_matter(text: &str) -> Result<(Table, &str), String> {
    let mut lines = text.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("+++") {
        return Err("no +++ front matter".into());
    }
    let mut toml_text = String::new();
    let mut at = text.find('\n').map_or(text.len(), |i| i + 1);
    for line in lines {
        at += line.len();
        if line.trim_end() == "+++" {
            let t = toml_text
                .parse::<Table>()
                .map_err(|e| format!("front matter: {e}"))?;
            return Ok((t, &text[at..]));
        }
        toml_text.push_str(line);
    }
    Err("unterminated +++ front matter".into())
}

/// Template fields (BD-0005's `docs/delivery/_template/gate-record.md`)
/// missing from a record, or present with another TOML type (test 1).
pub fn template_problems(record: &Table, template: &Table) -> Vec<String> {
    let mut p = Vec::new();
    for (k, tv) in template {
        match record.get(k) {
            None => p.push(format!("missing field {k}")),
            Some(rv) if rv.type_str() != tv.type_str() => p.push(format!(
                "{k} is a {}, the template's is a {}",
                rv.type_str(),
                tv.type_str()
            )),
            Some(_) => {}
        }
    }
    p
}

/// The record checks (BD-0011 tests 2-7) for one filed record.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CheckReport {
    pub record: String,
    pub verdict: String,
    pub path_ok: bool,
    pub date_ok: bool,
    pub verdict_ok: bool,
    pub verdict_matches_evidence: bool,
    pub inventory_digest_in_inputs: bool,
    /// [`run_binding`] problems: the run is not over these inputs.
    pub run_binding: Vec<String>,
    pub count_mismatches: Vec<String>,
    pub lost_unlisted: Vec<String>,
    /// `[[lost]]` entries that name no Lost target, or repeat one.
    pub lost_extra: Vec<String>,
    pub unresolved_links: Vec<String>,
    /// Whether the key file was judged ([`apply_keys`]), and its problems.
    pub key_checked: bool,
    pub key_problems: Vec<String>,
    pub problems: Vec<String>,
}

impl CheckReport {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// A non-empty relative path with no `..`: it names a file inside the repository.
pub fn repo_relative(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty()
        && p.is_relative()
        && !p
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
}

fn link_resolves(repo: &Path, index: &str, link: &str) -> bool {
    if let Some(hex) = link.strip_prefix("sha256:") {
        return hex.len() == 64
            && hex.bytes().all(|c| c.is_ascii_hexdigit())
            && index.contains(link);
    }
    repo_relative(link) && repo.join(link).is_file()
}

/// Judge a filed record (`rel` is its path under `repo`) against the
/// inventory, the manifest (its rows and file sha256) and BD-0010's run.
pub fn check(
    rel: &str,
    text: &str,
    inv: &Inventory,
    (rows, manifest_sha256): (&[Row], &str),
    run: &Run,
    repo: &Path,
) -> CheckReport {
    let mut r = CheckReport {
        record: rel.to_string(),
        ..CheckReport::default()
    };
    let t = match front_matter(text) {
        Ok(t) => t,
        Err(e) => {
            r.problems.push(e);
            return r;
        }
    };
    let get = |k: &str| t.get(k).and_then(Toml::as_str).unwrap_or("");
    let date = get("date");
    // Test 5: the CV-1 path.
    r.path_ok = is_date(date) && rel == record_path(date);
    if !r.path_ok {
        r.problems.push(format!(
            "path {rel} is not the CV-1 path for date {date:?} ({})",
            record_path(date)
        ));
    }
    // Test 4: filed by the deadline.
    r.date_ok = is_date(date) && date <= DEADLINE;
    if !r.date_ok {
        r.problems
            .push(format!("date {date:?} is not on or before {DEADLINE}"));
    }
    // Test 6: the verdict vocabulary; a NotRun needs a cause and its event.
    let (want, _) = verdict(inv, rows, run);
    match t.get("verdict") {
        Some(Toml::String(v)) if v == "Pass" || v == "Fail" => {
            r.verdict = v.clone();
            r.verdict_ok = true;
            r.verdict_matches_evidence = v == want;
            if !r.verdict_matches_evidence {
                r.problems.push(format!(
                    "verdict {v} disagrees with the evidence, which supports {want}"
                ));
            }
        }
        Some(Toml::Table(nr)) if nr.len() == 1 && nr.contains_key("NotRun") => {
            r.verdict = "NotRun".into();
            let cause = nr["NotRun"]
                .get("cause")
                .and_then(Toml::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let event = notrun_event_path(date);
            r.verdict_ok = !cause.is_empty() && repo.join(&event).is_file();
            r.verdict_matches_evidence = r.verdict_ok;
            if !r.verdict_ok {
                r.problems
                    .push(format!("NotRun needs a cause and the event file {event}"));
            }
        }
        other => {
            r.verdict = other.map(ToString::to_string).unwrap_or_default();
            r.problems.push(format!(
                "verdict {} is not Pass, Fail or NotRun{{cause}}",
                r.verdict
            ));
        }
    }
    // Inputs name the frozen inventory.
    r.inventory_digest_in_inputs = t
        .get("inputs")
        .and_then(Toml::as_array)
        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(&inv.inventory.digest)));
    if !r.inventory_digest_in_inputs {
        r.problems.push(format!(
            "inputs do not name the inventory digest {}",
            inv.inventory.digest
        ));
    }
    r.run_binding = run_binding(run, inv, manifest_sha256);
    r.problems.extend(r.run_binding.iter().cloned());
    // Test 2: counts by class equal the run's summary.
    let mut recorded: BTreeMap<String, u64> = BTreeMap::new();
    for m in t
        .get("measured")
        .and_then(Toml::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let name = m.get("name").and_then(Toml::as_str).unwrap_or("");
        let value = m.get("value").and_then(Toml::as_str).unwrap_or("");
        match value.parse::<u64>() {
            Ok(v) if name.contains('/') => {
                recorded.insert(name.to_string(), v);
            }
            _ => r.count_mismatches.push(format!(
                "measured {name:?} = {value:?} is not a class count"
            )),
        }
    }
    let mut summary: BTreeMap<String, u64> = BTreeMap::new();
    if let Some(m) = run.summary["inventory_denominator"].as_object() {
        for (class, ds) in m {
            for (d, c) in ds.as_object().into_iter().flatten() {
                summary.insert(format!("{class}/{d}"), c.as_u64().unwrap_or(u64::MAX));
            }
        }
    }
    let names: BTreeSet<&String> = recorded.keys().chain(summary.keys()).collect();
    for k in names {
        let (a, b) = (recorded.get(k), summary.get(k));
        if a != b {
            r.count_mismatches.push(format!(
                "{k}: record {} vs run summary {}",
                a.map_or("absent".into(), u64::to_string),
                b.map_or("absent".into(), u64::to_string)
            ));
        }
    }
    if !r.count_mismatches.is_empty() {
        r.problems.push(format!(
            "{} count(s) differ from the run summary",
            r.count_mismatches.len()
        ));
    }
    // Test 3: every Lost row listed with its four fields.
    let listed: BTreeMap<&str, &Table> = t
        .get("lost")
        .and_then(Toml::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(Toml::as_table)
        .filter_map(|x| x.get("target_id").and_then(Toml::as_str).map(|id| (id, x)))
        .collect();
    let l = latest(rows);
    for tg in &inv.target {
        let Some(Disposition::Lost {
            expected_title,
            reason,
            last_attempt,
            expected_support,
        }) = l.get(tg.target_id.as_str()).map(|r| &r.disposition)
        else {
            continue;
        };
        let want = [
            expected_title.clone(),
            reason.clone(),
            format_utc(*last_attempt),
            expected_support.clone(),
        ];
        let ok = listed.get(tg.target_id.as_str()).is_some_and(|x| {
            LOST_FIELDS
                .iter()
                .zip(&want)
                .all(|(f, w)| x.get(*f).and_then(Toml::as_str) == Some(w.as_str()))
        });
        if !ok {
            r.lost_unlisted.push(tg.target_id.clone());
        }
    }
    if !r.lost_unlisted.is_empty() {
        r.problems.push(format!(
            "{} Lost target(s) not listed with all four fields",
            r.lost_unlisted.len()
        ));
    }
    let mut seen = BTreeSet::new();
    for x in t
        .get("lost")
        .and_then(Toml::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let id = x.get("target_id").and_then(Toml::as_str).unwrap_or("");
        let is_lost = matches!(
            l.get(id).map(|r| &r.disposition),
            Some(Disposition::Lost { .. })
        ) && inv.target.iter().any(|tg| tg.target_id == id);
        if !is_lost || !seen.insert(id) {
            r.lost_extra.push(id.to_string());
        }
    }
    if !r.lost_extra.is_empty() {
        r.problems.push(format!(
            "{} [[lost]] entries name no Lost target or repeat one",
            r.lost_extra.len()
        ));
    }
    // Test 7: evidence links resolve (a repository file or an indexed digest).
    let index =
        std::fs::read_to_string(repo.join("docs/delivery/_index.jsonl")).unwrap_or_default();
    let links: Vec<&str> = t
        .get("evidence_links")
        .and_then(Toml::as_array)
        .map(|a| a.iter().filter_map(Toml::as_str).collect())
        .unwrap_or_default();
    if links.is_empty() {
        r.problems.push("evidence_links is empty".into());
    }
    for link in links {
        if !link_resolves(repo, &index, link) {
            r.unresolved_links.push(link.to_string());
        }
    }
    if let Some(ev) = t.get("evidence").and_then(Toml::as_table) {
        let path = ev.get("path").and_then(Toml::as_str).unwrap_or("");
        let want = ev.get("sha256").and_then(Toml::as_str).unwrap_or("");
        let got = repo_relative(path)
            .then(|| std::fs::read(repo.join(path)).ok())
            .flatten()
            .map(|b| format!("sha256:{}", crate::sha256_hex(&b)));
        if got.as_deref() != Some(want) {
            r.unresolved_links
                .push(format!("evidence {path} (sha256 {want})"));
        }
    } else {
        r.unresolved_links.push("[evidence] table".into());
    }
    if !r.unresolved_links.is_empty() {
        r.problems.push(format!(
            "{} evidence link(s) do not resolve",
            r.unresolved_links.len()
        ));
    }
    r
}

/// Problems of `registries/gate_keys/GATE-SRC-EP724-ARCHIVE.toml` for this
/// record (e2e step 1): exactly one non-retired table, `[keys.archive]`,
/// filed by BD-0011 with kind Integrity and the owner-row criterion, and the
/// record's `filer` equal to it. The full schema is BD-0005.1's ledger check.
pub fn key_problems(keys: &str, record: &Table) -> Vec<String> {
    let t = match keys.parse::<Table>() {
        Ok(t) => t,
        Err(e) => return vec![format!("key file is not TOML: {e}")],
    };
    let mut p = Vec::new();
    if t.get("gate").and_then(Toml::as_str) != Some(GATE) {
        p.push(format!("key file gate is not {GATE}"));
    }
    if t.get("owner_row").and_then(Toml::as_str) != Some(OWNER_ROW) {
        p.push(format!("key file owner_row is not {OWNER_ROW}"));
    }
    let Some(keys) = t.get("keys").and_then(Toml::as_table) else {
        p.push("key file has no [keys] tables".into());
        return p;
    };
    let live: Vec<&String> = keys
        .iter()
        .filter(|(_, v)| v.get("retired").is_none())
        .map(|(k, _)| k)
        .collect();
    if live != [KEY] {
        p.push(format!("non-retired keys are {live:?}, not [\"{KEY}\"]"));
    }
    if let Some(k) = keys.get(KEY).and_then(Toml::as_table) {
        for (f, want) in [
            ("filer", FILER),
            ("kind", "Integrity"),
            ("criterion", CRITERION),
        ] {
            if k.get(f).and_then(Toml::as_str) != Some(want) {
                p.push(format!("[keys.{KEY}] {f} is not {want:?}"));
            }
        }
        if !k.get("since").and_then(Toml::as_str).is_some_and(is_date) {
            p.push(format!("[keys.{KEY}] since is not YYYY-MM-DD"));
        }
    }
    if record.get("filer").and_then(Toml::as_str) != Some(FILER) {
        p.push(format!("the record's filer is not the key's filer {FILER}"));
    }
    p
}

/// Judge the key file into a check report (e2e step 1).
pub fn apply_keys(r: &mut CheckReport, keys: &str, record_text: &str) {
    let record = front_matter(record_text).unwrap_or_default();
    r.key_checked = true;
    r.key_problems = key_problems(keys, &record);
    if !r.key_problems.is_empty() {
        r.problems
            .push(format!("{} key-file problem(s)", r.key_problems.len()));
    }
}

/// BD-0005.1's ledger report narrowed to this gate (e2e steps 4-6).
#[derive(Debug, Clone, Default, Serialize)]
pub struct LedgerScope {
    /// sha256 of the ledger check's `report.json` this was read from.
    pub report_sha256: String,
    pub violations_total: u64,
    pub undeclared_keys: u64,
    /// `rule path: detail` of each violation under this gate's record
    /// folder, its key file or a uses file of this gate.
    pub gate_violations: Vec<String>,
    /// Paths of the `ledger/undeclared-key` violations, in report order.
    pub undeclared_key_paths: Vec<String>,
    pub undeclared_key_first: String,
    /// The record has a row in `docs/delivery/_index.jsonl`.
    pub record_indexed: bool,
    pub uses: Vec<String>,
    /// Uses files that do not cite the record by path and sha256 under `archive`.
    pub bad_uses: Vec<String>,
}

fn in_gate_scope(path: &str) -> bool {
    path.starts_with(&format!("docs/delivery/gates/{GATE}/"))
        || path == format!("registries/gate_keys/{GATE}.toml")
        || (path.starts_with("docs/delivery/uses/") && path.ends_with(&format!("/{GATE}.md")))
}

/// Narrow a ledger report (`report` and its sha256) to this gate; `index`
/// is `docs/delivery/_index.jsonl`, `uses` the uses files as (path, text),
/// and `record` the record's path and sha256.
pub fn ledger_scope(
    report: &Value,
    report_sha256: &str,
    index: &str,
    record: (&str, &str),
    uses: &[(String, String)],
) -> LedgerScope {
    let mut s = LedgerScope {
        report_sha256: report_sha256.to_string(),
        violations_total: report["violations"].as_u64().unwrap_or(u64::MAX),
        undeclared_keys: report["undeclared_keys"].as_u64().unwrap_or(u64::MAX),
        ..LedgerScope::default()
    };
    for d in report["details"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let (rule, path) = (
            d["rule"].as_str().unwrap_or(""),
            d["path"].as_str().unwrap_or(""),
        );
        if rule == "ledger/undeclared-key" {
            s.undeclared_key_paths.push(path.to_string());
        }
        if in_gate_scope(path) {
            s.gate_violations.push(format!(
                "{rule} {path}: {}",
                d["detail"].as_str().unwrap_or("")
            ));
        }
    }
    s.undeclared_key_first = s.undeclared_key_paths.first().cloned().unwrap_or_default();
    s.record_indexed = index.lines().any(|l| {
        serde_json::from_str::<Value>(l)
            .is_ok_and(|v| v["path"] == record.0 && v["sha256"] == record.1)
    });
    for (path, text) in uses {
        s.uses.push(path.clone());
        let at = path.starts_with("docs/delivery/uses/")
            && path.ends_with(&format!("/{GATE}.md"))
            && path.matches('/').count() == 4;
        if !(at && use_cites(text, record)) {
            s.bad_uses.push(path.clone());
        }
    }
    s
}

/// A uses file cites the record under `archive`: its registration is for
/// this gate and requires the key, a `[[decision]]` selects the record's
/// path, and the file states the record's sha256.
fn use_cites(text: &str, record: (&str, &str)) -> bool {
    let Ok(t) = front_matter(text) else {
        return false;
    };
    let strs = |v: Option<&Toml>| -> Vec<String> {
        v.and_then(Toml::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Toml::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    t.get("gate").and_then(Toml::as_str) == Some(GATE)
        && strs(t.get("required_keys")).iter().any(|k| k == KEY)
        && t.get("decision")
            .and_then(Toml::as_array)
            .is_some_and(|ds| {
                ds.iter()
                    .any(|d| strs(d.get("selected")).iter().any(|p| p == record.0))
            })
        && text.contains(record.1)
}

/// The planted negative of `E2E_PLANT=lost_unlisted`: the record with its
/// first `[[lost]]` entry removed. Refuses a record that lists none.
pub fn plant_lost_unlisted(text: &str) -> Result<String, String> {
    let (mut t, body) = split_front_matter(text)?;
    let lost = t
        .get_mut("lost")
        .and_then(Toml::as_array_mut)
        .filter(|a| !a.is_empty())
        .ok_or("the record lists no Lost file to remove")?;
    lost.remove(0);
    let fm = toml::to_string(&t).map_err(|e| format!("front matter: {e}"))?;
    Ok(format!("+++\n{fm}+++\n{body}"))
}
