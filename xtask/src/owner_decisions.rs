//! Owner decisions (`OD-01`…`OD-11`) and §43.14 external dependencies calendar
//! validator (`BD-0063`; plan §42.1–§42.2, §43.2, §43.14).
//!
//! Invoked via:
//! - `cargo xtask registry-check docs/delivery/owner_decisions.md [--repo <dir>] [--as-of <YYYY-MM-DD>] [--out <json>]`
//! - `cargo xtask registry-check registries` (automatically checks `docs/delivery/owner_decisions.md` when present)
//!
//! Pure deterministic validation: parsing the same file twice always yields the
//! exact same canonical SHA-256 digest and violation ordering.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};

use crate::ledger;
use crate::registry::Violation;

/// Relative path of the committed calendar inside the repository.
pub const CALENDAR_REL: &str = "docs/delivery/owner_decisions.md";

/// Rule ID emitted into `xtask registry-check` reports.
pub const RULE_OWNER_DECISIONS: &str = "registry/owner-decisions";

/// Exact 11 column headers required for the OD-01…OD-11 table (BD-0063 Scope #1).
pub const OD_HEADERS: [&str; 11] = [
    "ID",
    "Owning plan section",
    "Who decides",
    "Commit-by date",
    "Blocks",
    "Default (fail-closed)",
    "Decision rule",
    "If missed",
    "Status",
    "Filing bead",
    "Record reference",
];

/// Exact 5 column headers required for the §43.14 external dependencies table.
pub const EXT_HEADERS: [&str; 5] = [
    "Dependency",
    "Needed by",
    "Commit-by",
    "If missed",
    "Filed by",
];

/// Expected §43.14 commit-by ISO dates for OD-01…OD-11.
/// `before_milestone_start` is true for OD-02 and OD-03, whose filing bead is
/// the exit review of the milestone immediately preceding the commit-by date.
#[derive(Debug, Clone, Copy)]
struct ExpectedOd {
    id: &'static str,
    commit_by_iso: &'static str,
    before_milestone_start: bool,
    required_alias: Option<&'static str>,
}

const EXPECTED_ODS: [ExpectedOd; 11] = [
    ExpectedOd {
        id: "OD-01",
        commit_by_iso: "2027-05-31",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-02",
        commit_by_iso: "2028-12-01",
        before_milestone_start: true,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-03",
        commit_by_iso: "2029-06-01",
        before_milestone_start: true,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-04",
        commit_by_iso: "2028-05-31",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-05",
        commit_by_iso: "2027-11-30",
        before_milestone_start: false,
        required_alias: Some("OPEN-YC-10"),
    },
    ExpectedOd {
        id: "OD-06",
        commit_by_iso: "2027-02-28",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-07",
        commit_by_iso: "2028-05-31",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-08",
        commit_by_iso: "2027-11-30",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-09",
        commit_by_iso: "2028-05-31",
        before_milestone_start: false,
        required_alias: Some("OPEN-NET-2"),
    },
    ExpectedOd {
        id: "OD-10",
        commit_by_iso: "2027-02-28",
        before_milestone_start: false,
        required_alias: None,
    },
    ExpectedOd {
        id: "OD-11",
        commit_by_iso: "2028-05-31",
        before_milestone_start: false,
        required_alias: None,
    },
];

/// Expected §43.14 external dependency entries (match token + expected ISO dates).
struct ExpectedExternal {
    label: &'static str,
    needle: &'static str,
    dates: &'static [&'static str],
}

const EXPECTED_EXTERNALS: [ExpectedExternal; 4] = [
    ExpectedExternal {
        label: "GATE-DEC-2 panel",
        needle: "GATE-DEC-2",
        dates: &["2027-05-31"],
    },
    ExpectedExternal {
        label: "NS-3 reviewers",
        needle: "NS-3",
        dates: &["2027-05-31"],
    },
    ExpectedExternal {
        label: "FD-FA-RAIL-1",
        needle: "FD-FA-RAIL-1",
        dates: &["2027-11-30"],
    },
    ExpectedExternal {
        label: "Schotsman coupon traces",
        needle: "Schotsman",
        dates: &["2027-05-31", "2027-11-30"],
    },
];

/// Milestone calendar windows (§43.2; month 0 = December 2026).
fn milestone_window(ms: &str) -> Option<(&'static str, &'static str)> {
    match ms {
        "W0" | "Week 0" => Some(("2026-11-27", "2026-12-31")),
        "M0" => Some(("2026-12-01", "2027-02-28")),
        "M1" => Some(("2027-03-01", "2027-05-31")),
        "M2" => Some(("2027-06-01", "2027-11-30")),
        "M3" => Some(("2027-12-01", "2028-05-31")),
        "M4" => Some(("2028-06-01", "2028-11-30")),
        "M5" => Some(("2028-12-01", "2029-05-31")),
        "M6" => Some(("2029-06-01", "2029-11-30")),
        _ => None,
    }
}

/// Immediately preceding day check for `before <YYYY-MM-DD>` milestone-start cutoffs:
/// M4 ends `2028-11-30` (1 day before `2028-12-01`), M5 ends `2029-05-31` (1 day before `2029-06-01`).
fn milestone_ends_immediately_before(ms_end: &str, cutoff_iso: &str) -> bool {
    matches!(
        (ms_end, cutoff_iso),
        ("2028-11-30", "2028-12-01") | ("2029-05-31", "2029-06-01")
    )
}

/// Fallback milestone lookup for the nine filing beads when a synthetic test
/// repository omits `.beads/issues.jsonl`. Whenever `.beads/issues.jsonl` is
/// present, live bead records override this fallback completely.
fn fallback_bead_milestones() -> BTreeMap<String, String> {
    [
        ("BD-0068", "M0"),
        ("BD-0176", "M1"),
        ("BD-0224", "M2"),
        ("BD-0275", "M2"),
        ("BDX-0005", "M2"),
        ("BD-0242", "M3"),
        ("BD-0292", "M3"),
        ("BD-0249", "M4"),
        ("BD-0256", "M5"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

/// Load `BD-xxxx` / `BDX-xxxx` -> milestone (`M0`..`M6`) map from
/// `.beads/issues.jsonl` when present in `repo`.
fn load_bead_milestones(repo: &Path) -> BTreeMap<String, String> {
    let path = repo.join(".beads/issues.jsonl");
    let Ok(text) = fs::read_to_string(&path) else {
        return fallback_bead_milestones();
    };
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Json>(trimmed) else {
            continue;
        };
        let Some(ext) = v.get("external_ref").and_then(Json::as_str) else {
            continue;
        };
        let Some(bd_key) = ext.strip_prefix("frr:") else {
            continue;
        };
        let ms = v
            .get("labels")
            .and_then(Json::as_array)
            .and_then(|arr| {
                arr.iter()
                    .filter_map(Json::as_str)
                    .find_map(|lbl| lbl.strip_prefix("ms:"))
            })
            .unwrap_or("");
        if !ms.is_empty() {
            map.insert(bd_key.to_string(), ms.to_string());
        }
    }
    if map.is_empty() {
        fallback_bead_milestones()
    } else {
        map
    }
}

/// Parsed OD row from Table 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OdRow {
    pub id_cell: String,
    pub od_id: String,
    pub section: String,
    pub owner: String,
    pub commit_by: String,
    pub blocks: String,
    pub default_policy: String,
    pub decision_rule: String,
    pub if_missed: String,
    pub status: String,
    pub filing_bead: String,
    pub record_ref: String,
}

/// Parsed §43.14 external dependency row from Table 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalRow {
    pub dependency: String,
    pub needed_by: String,
    pub commit_by: String,
    pub if_missed: String,
    pub filed_by: String,
}

/// Parsed calendar and canonical SHA-256 digest.
#[derive(Debug, Clone)]
pub struct CalendarReport {
    pub path: String,
    pub canonical_digest: String,
    pub od_rows: Vec<OdRow>,
    pub external_rows: Vec<ExternalRow>,
    pub violations: Vec<Violation>,
}

impl CalendarReport {
    pub fn to_json(&self) -> Json {
        json!({
            "check": "owner-decisions",
            "path": self.path,
            "canonical_digest": self.canonical_digest,
            "od_rows": self.od_rows.len(),
            "external_rows": self.external_rows.len(),
            "rules": {
                RULE_OWNER_DECISIONS: self.violations.len(),
            },
            "violations": self.violations.iter().map(|v| {
                json!({
                    "rule": v.rule,
                    "path": v.path,
                    "detail": v.detail,
                })
            }).collect::<Vec<_>>(),
            "exit": if self.violations.is_empty() { 0 } else { 3 },
        })
    }
}

/// Split a Markdown pipe-delimited table row into trimmed cells.
fn split_md_row(line: &str) -> Option<Vec<String>> {
    let t = line.trim();
    if !t.starts_with('|') || !t.ends_with('|') {
        return None;
    }
    let inner = &t[1..t.len() - 1];
    Some(inner.split('|').map(|c| c.trim().to_string()).collect())
}

fn is_separator_row(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

#[derive(Debug)]
struct MdTable {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// Extract all Markdown tables in document order (skipping fenced code blocks).
fn parse_markdown_tables(text: &str) -> Vec<MdTable> {
    let mut tables = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    let mut in_fence = false;
    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            i += 1;
            continue;
        }
        if in_fence {
            i += 1;
            continue;
        }
        if let Some(headers) = split_md_row(lines[i])
            && i + 1 < lines.len()
            && let Some(sep) = split_md_row(lines[i + 1])
            && sep.len() == headers.len()
            && is_separator_row(&sep)
        {
            let mut rows = Vec::new();
            i += 2;
            while i < lines.len() {
                if let Some(cells) = split_md_row(lines[i]) {
                    rows.push(cells);
                    i += 1;
                } else {
                    break;
                }
            }
            tables.push(MdTable { headers, rows });
            continue;
        }
        i += 1;
    }
    tables
}

/// Extract every valid ISO date (`YYYY-MM-DD`) in left-to-right order.
fn extract_iso_dates(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    if bytes.len() < 10 {
        return out;
    }
    let mut i = 0;
    while i + 10 <= bytes.len() {
        let cand = &s[i..i + 10];
        let left_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        let right_ok = i + 10 == bytes.len() || !bytes[i + 10].is_ascii_alphanumeric();
        if left_ok && right_ok && ledger::is_date(cand) {
            out.push(cand.to_string());
            i += 10;
        } else {
            i += 1;
        }
    }
    out
}

/// Extract every `BD-xxxx` / `BDX-xxxx` key (preserving order, deduplicated by first occurrence).
fn extract_bd_keys(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let prefix_len = if s[i..].starts_with("BDX-") {
            4
        } else if s[i..].starts_with("BD-") {
            3
        } else {
            i += 1;
            continue;
        };
        let left_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if !left_ok {
            i += 1;
            continue;
        }
        let mut j = i + prefix_len;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > i + prefix_len {
            // Also include optional child suffix `.N` if present.
            if j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1].is_ascii_digit() {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
            }
            let right_ok = j == bytes.len() || !bytes[j].is_ascii_alphanumeric();
            if right_ok {
                let tok = s[i..j].to_string();
                if !out.contains(&tok) {
                    out.push(tok);
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Extract canonical `OD-NN` prefix from an ID cell.
fn extract_od_id(cell: &str) -> Option<String> {
    let trimmed = cell.trim();
    if trimmed.len() >= 5 && trimmed.starts_with("OD-") {
        let digits = &trimmed[3..5];
        if digits.bytes().all(|b| b.is_ascii_digit()) {
            let after_ok = trimmed.len() == 5 || !trimmed.as_bytes()[5].is_ascii_alphanumeric();
            if after_ok {
                return Some(trimmed[..5].to_string());
            }
        }
    }
    None
}

fn is_empty_or_dash(s: &str) -> bool {
    let t = s.trim();
    t.is_empty()
        || matches!(
            t,
            "—" | "--" | "-" | "n/a" | "N/A" | "none" | "None" | "NONE"
        )
}

fn is_placeholder_default(s: &str) -> bool {
    let lower = s.trim().to_ascii_lowercase();
    lower.is_empty()
        || matches!(
            lower.as_str(),
            "pending" | "tbd" | "todo" | "none" | "n/a" | "—" | "-" | "--" | "unknown"
        )
}

fn compute_canonical_digest(od_rows: &[OdRow], ext_rows: &[ExternalRow]) -> String {
    let mut h = Sha256::new();
    h.update(b"frr.owner_decisions.v1\0");
    for r in od_rows {
        for field in [
            &r.od_id,
            &r.id_cell,
            &r.section,
            &r.owner,
            &r.commit_by,
            &r.blocks,
            &r.default_policy,
            &r.decision_rule,
            &r.if_missed,
            &r.status,
            &r.filing_bead,
            &r.record_ref,
        ] {
            let bytes = field.as_bytes();
            h.update((bytes.len() as u64).to_be_bytes());
            h.update(bytes);
        }
    }
    h.update(b"\x1eEXT\0");
    for r in ext_rows {
        for field in [
            &r.dependency,
            &r.needed_by,
            &r.commit_by,
            &r.if_missed,
            &r.filed_by,
        ] {
            let bytes = field.as_bytes();
            h.update((bytes.len() as u64).to_be_bytes());
            h.update(bytes);
        }
    }
    let digest = h.finalize();
    let mut hex = String::with_capacity(64 + 7);
    hex.push_str("sha256:");
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn has_adr_reference(s: &str) -> bool {
    let mut rest = s;
    while let Some(idx) = rest.find("ADR-") {
        let after = &rest[idx + 4..];
        if after
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        {
            return true;
        }
        rest = after;
    }
    false
}

/// Extract the text strictly preceding the first Markdown table (for head-of-file rules).
fn head_before_first_table(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut in_fence = false;
    let mut head = Vec::new();
    for (i, &line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            head.push(line);
            continue;
        }
        if !in_fence
            && let Some(headers) = split_md_row(line)
            && i + 1 < lines.len()
            && let Some(sep) = split_md_row(lines[i + 1])
            && sep.len() == headers.len()
            && is_separator_row(&sep)
        {
            break;
        }
        head.push(line);
    }
    head.join("\n")
}

/// Validate a Markdown calendar string against `repo`'s bead registry and an
/// optional `as_of` ISO date (`YYYY-MM-DD`).
pub fn check_text(repo: &Path, rel_path: &str, text: &str, as_of: Option<&str>) -> CalendarReport {
    let mut violations = Vec::new();
    let mut push = |detail: String| {
        violations.push(Violation {
            rule: RULE_OWNER_DECISIONS,
            path: rel_path.to_string(),
            detail,
        });
    };

    if let Some(d) = as_of
        && !ledger::is_date(d)
    {
        push(format!("invalid --as-of date `{d}` (expected YYYY-MM-DD)"));
    }

    // 1. Check required §42.1 decision rule, five closing conditions, and
    //    missed-date gate event rule appear at the HEAD of the file (before Table 1).
    let head = head_before_first_table(text);
    let lower_head = head.to_ascii_lowercase();
    if !lower_head.contains("nothing is decided by silence") {
        push("head of file missing §42.1 decision rule (`nothing is decided by silence`)".into());
    }
    if !lower_head.contains("a missed date is a gate event")
        || !head.contains("docs/delivery/events/<YYYY-MM-DD>-<slug>.md")
    {
        push(
            "head of file missing `a missed date is a gate event` rule citing `docs/delivery/events/<YYYY-MM-DD>-<slug>.md` (CV-1)".into(),
        );
    }
    let closing_markers = ["1. ", "2. ", "3. ", "4. ", "5. "];
    let has_five_conditions = closing_markers
        .iter()
        .all(|m| head.lines().any(|l| l.trim_start().starts_with(m)));
    if !has_five_conditions || !lower_head.contains("closing an item") {
        push("head of file missing the five §42.1 closing conditions (numbered 1..5)".into());
    }

    let tables = parse_markdown_tables(text);
    if tables.len() < 2 {
        push(format!(
            "expected at least 2 Markdown tables (OD-01..OD-11 and §43.14 external dependencies), found {}",
            tables.len()
        ));
    }

    let bead_ms = load_bead_milestones(repo);
    let mut od_rows = Vec::new();
    let mut ext_rows = Vec::new();

    // 2. Validate Table 1: OD-01..OD-11.
    if let Some(od_table) = tables.first() {
        let expected_hdrs: Vec<String> = OD_HEADERS.iter().map(|s| (*s).to_string()).collect();
        if od_table.headers != expected_hdrs {
            push(format!(
                "OD table headers mismatch: expected {:?}, found {:?}",
                OD_HEADERS, od_table.headers
            ));
        }

        let mut seen_ods: BTreeMap<String, usize> = BTreeMap::new();
        for (idx, cells) in od_table.rows.iter().enumerate() {
            if cells.len() != OD_HEADERS.len() {
                push(format!(
                    "OD table row {} has {} column(s), expected {}",
                    idx + 1,
                    cells.len(),
                    OD_HEADERS.len()
                ));
                continue;
            }
            let Some(od_id) = extract_od_id(&cells[0]) else {
                push(format!(
                    "OD table row {} ID cell `{}` does not start with an OD-NN key",
                    idx + 1,
                    cells[0]
                ));
                continue;
            };
            *seen_ods.entry(od_id.clone()).or_insert(0) += 1;
            let row = OdRow {
                id_cell: cells[0].clone(),
                od_id: od_id.clone(),
                section: cells[1].clone(),
                owner: cells[2].clone(),
                commit_by: cells[3].clone(),
                blocks: cells[4].clone(),
                default_policy: cells[5].clone(),
                decision_rule: cells[6].clone(),
                if_missed: cells[7].clone(),
                status: cells[8].clone(),
                filing_bead: cells[9].clone(),
                record_ref: cells[10].clone(),
            };

            // Required non-empty cells.
            for (col_name, val) in [
                ("Owning plan section", &row.section),
                ("Who decides", &row.owner),
                ("Commit-by date", &row.commit_by),
                ("Blocks", &row.blocks),
                ("Decision rule", &row.decision_rule),
                ("If missed", &row.if_missed),
                ("Filing bead", &row.filing_bead),
            ] {
                if is_empty_or_dash(val) {
                    push(format!("{od_id}: missing required `{col_name}` cell"));
                }
            }
            if is_placeholder_default(&row.default_policy) {
                push(format!(
                    "{od_id}: invalid fail-closed default `{}` (must state a concrete default, never pending/empty)",
                    row.default_policy
                ));
            }

            // Status & ADR rule.
            let st = row.status.trim();
            if st == "Default governing" || st == "Escalated" {
                // Valid.
            } else if st.starts_with("Decided") {
                if !has_adr_reference(st) {
                    push(format!(
                        "{od_id}: status `{st}` is Decided without a concrete `ADR-<id>` reference"
                    ));
                }
            } else {
                push(format!(
                    "{od_id}: invalid status `{st}` (expected `Default governing`, `Decided (ADR-…)`, or `Escalated`)"
                ));
            }

            // Exact §43.14 commit-by date, alias, and filing-bead milestone check.
            let dates = extract_iso_dates(&row.commit_by);
            if !is_empty_or_dash(&row.commit_by) && dates.is_empty() {
                push(format!(
                    "{od_id}: commit-by cell `{}` contains no ISO date (YYYY-MM-DD)",
                    row.commit_by
                ));
            }

            if let Some(exp) = EXPECTED_ODS.iter().find(|e| e.id == od_id) {
                if !dates.is_empty() && !dates.iter().any(|d| d == exp.commit_by_iso) {
                    push(format!(
                        "{od_id}: commit-by date `{}` disagrees with §43.14 date `{}`",
                        row.commit_by, exp.commit_by_iso
                    ));
                }
                if let Some(alias) = exp.required_alias
                    && !row.id_cell.contains(alias)
                {
                    push(format!(
                        "{od_id}: ID cell `{}` missing required exact alias `{alias}`",
                        row.id_cell
                    ));
                }

                // Filing-bead resolution and milestone window check.
                let bds = extract_bd_keys(&row.filing_bead);
                if bds.is_empty() {
                    if !is_empty_or_dash(&row.filing_bead) {
                        push(format!(
                            "{od_id}: filing bead cell `{}` names no BD/BDX bead key",
                            row.filing_bead
                        ));
                    }
                } else {
                    for bd in &bds {
                        if !bead_ms.contains_key(bd) {
                            push(format!("{od_id}: filing bead `{bd}` does not resolve"));
                        }
                    }
                    let primary = &bds[0];
                    if let Some(ms) = bead_ms.get(primary) {
                        match milestone_window(ms) {
                            Some((win_start, win_end)) => {
                                if exp.before_milestone_start {
                                    if !milestone_ends_immediately_before(
                                        win_end,
                                        exp.commit_by_iso,
                                    ) {
                                        push(format!(
                                            "{od_id}: primary filing bead `{primary}` ({ms}: {win_start}..={win_end}) must end immediately before commit-by `{}`",
                                            exp.commit_by_iso
                                        ));
                                    }
                                } else if exp.commit_by_iso < win_start
                                    || exp.commit_by_iso > win_end
                                {
                                    push(format!(
                                        "{od_id}: primary filing bead `{primary}` ({ms}: {win_start}..={win_end}) does not contain commit-by `{}`",
                                        exp.commit_by_iso
                                    ));
                                }
                            }
                            None => push(format!(
                                "{od_id}: primary filing bead `{primary}` has unknown milestone `{ms}`"
                            )),
                        }
                    }
                }

                // Overdue as-of check: past commit-by date requires a record reference.
                let effective_due = dates
                    .iter()
                    .min()
                    .map(String::as_str)
                    .unwrap_or(exp.commit_by_iso);
                if let Some(today) = as_of
                    && ledger::is_date(today)
                    && effective_due < today
                    && is_empty_or_dash(&row.record_ref)
                {
                    push(format!(
                        "{od_id}: overdue as of `{today}` (commit-by `{effective_due}`) with no record reference"
                    ));
                }
            } else {
                push(format!("{od_id}: unexpected OD key outside OD-01..OD-11"));
            }

            od_rows.push(row);
        }

        // Completeness and duplicate detection across OD-01..OD-11.
        for exp in EXPECTED_ODS {
            match seen_ods.get(exp.id).copied().unwrap_or(0) {
                0 => push(format!("missing required row `{}`", exp.id)),
                1 => {}
                n => push(format!("duplicate row `{}` ({n} occurrences)", exp.id)),
            }
        }
    }

    // 3. Validate Table 2: §43.14 External dependencies.
    if let Some(ext_table) = tables.get(1) {
        let expected_ext_hdrs: Vec<String> = EXT_HEADERS.iter().map(|s| (*s).to_string()).collect();
        if ext_table.headers != expected_ext_hdrs {
            push(format!(
                "external dependencies table headers mismatch: expected {:?}, found {:?}",
                EXT_HEADERS, ext_table.headers
            ));
        }

        let mut matched_externals: BTreeMap<&'static str, usize> = BTreeMap::new();
        for (idx, cells) in ext_table.rows.iter().enumerate() {
            if cells.len() != EXT_HEADERS.len() {
                push(format!(
                    "external row {} has {} column(s), expected {}",
                    idx + 1,
                    cells.len(),
                    EXT_HEADERS.len()
                ));
                continue;
            }
            let row = ExternalRow {
                dependency: cells[0].clone(),
                needed_by: cells[1].clone(),
                commit_by: cells[2].clone(),
                if_missed: cells[3].clone(),
                filed_by: cells[4].clone(),
            };
            for (col_name, val) in [
                ("Dependency", &row.dependency),
                ("Needed by", &row.needed_by),
                ("Commit-by", &row.commit_by),
                ("If missed", &row.if_missed),
                ("Filed by", &row.filed_by),
            ] {
                if is_empty_or_dash(val) {
                    push(format!(
                        "external row {} (`{}`): missing required `{col_name}` cell",
                        idx + 1,
                        row.dependency
                    ));
                }
            }
            let dates = extract_iso_dates(&row.commit_by);
            if !is_empty_or_dash(&row.commit_by) && dates.is_empty() {
                push(format!(
                    "external row {} (`{}`): commit-by `{}` has no ISO date",
                    idx + 1,
                    row.dependency,
                    row.commit_by
                ));
            }
            let bds = extract_bd_keys(&row.filed_by);
            if bds.is_empty() {
                if !is_empty_or_dash(&row.filed_by) {
                    push(format!(
                        "external row {} (`{}`): filed-by `{}` names no BD/BDX filing bead",
                        idx + 1,
                        row.dependency,
                        row.filed_by
                    ));
                }
            } else {
                let mut windows = Vec::new();
                for bd in &bds {
                    if let Some(ms) = bead_ms.get(bd) {
                        if let Some(w) = milestone_window(ms) {
                            windows.push(w);
                        } else {
                            push(format!(
                                "external row {} (`{}`): filing bead `{bd}` has unknown milestone `{ms}`",
                                idx + 1,
                                row.dependency
                            ));
                        }
                    } else {
                        push(format!(
                            "external row {} (`{}`): filing bead `{bd}` does not resolve",
                            idx + 1,
                            row.dependency
                        ));
                    }
                }
                for d in &dates {
                    if !windows.is_empty()
                        && !windows
                            .iter()
                            .any(|(start, end)| d.as_str() >= *start && d.as_str() <= *end)
                    {
                        push(format!(
                            "external row {} (`{}`): no filing bead covers commit-by date `{d}`",
                            idx + 1,
                            row.dependency
                        ));
                    }
                }
            }

            for exp in &EXPECTED_EXTERNALS {
                if row.dependency.contains(exp.needle) {
                    *matched_externals.entry(exp.label).or_insert(0) += 1;
                    for req_date in exp.dates {
                        if !dates.is_empty() && !dates.iter().any(|d| d == req_date) {
                            push(format!(
                                "external row `{}`: missing §43.14 commit-by date `{req_date}`",
                                exp.label
                            ));
                        }
                    }
                }
            }

            ext_rows.push(row);
        }

        for exp in &EXPECTED_EXTERNALS {
            match matched_externals.get(exp.label).copied().unwrap_or(0) {
                0 => push(format!(
                    "missing required §43.14 external dependency row `{}`",
                    exp.label
                )),
                1 => {}
                n => push(format!(
                    "duplicate §43.14 external dependency row `{}` ({n} occurrences)",
                    exp.label
                )),
            }
        }
    }

    violations.sort();
    violations.dedup();
    let canonical_digest = compute_canonical_digest(&od_rows, &ext_rows);
    CalendarReport {
        path: rel_path.to_string(),
        canonical_digest,
        od_rows,
        external_rows: ext_rows,
        violations,
    }
}

/// Read and validate `repo/docs/delivery/owner_decisions.md` (or a custom relative path).
pub fn check_file(
    repo: &Path,
    rel_path: &str,
    as_of: Option<&str>,
) -> Result<CalendarReport, String> {
    let full = repo.join(rel_path);
    let text = fs::read_to_string(&full).map_err(|e| format!("{}: {e}", full.display()))?;
    Ok(check_text(repo, rel_path, &text, as_of))
}
