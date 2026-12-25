//! The v1 registry surface shared by the compiler, doctor and registry-check.
//! Raw cells are inspected here. Executable authority always goes through
//! [`crate::PolicyMatrix::decide`].
use std::collections::{BTreeMap, BTreeSet};

use frr_core::refusal::RefusalCode;
use serde::{Deserialize, Serialize};

/// One finding against a registry file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct SeedViolation {
    pub rule: &'static str,
    /// The row (1-based) the finding names, if any.
    pub row: Option<usize>,
    pub detail: String,
}

fn v(rule: &'static str, row: Option<usize>, detail: impl Into<String>) -> SeedViolation {
    SeedViolation {
        rule,
        row,
        detail: detail.into(),
    }
}

/// A field names a typed value or a pinned input in the recipient's cut.
/// The gym resolves references. No embedded commands or free text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FieldKind {
    Ref,
    OptionalRef,
    Refs,
    NonemptyRefs,
    Integer,
    Flag,
}

pub type PayloadForm = BTreeMap<String, FieldKind>;

/// Seed v1 has one row per operation. No wildcard schema or connector call.
/// A field is one of the schema's declared input positions, never an operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationSeed {
    pub id: u32,
    pub schema: String,
    pub desk: String,
    pub slot: String,
    pub release: String,
    pub allowed_fields: Vec<PayloadForm>,
    pub destination_class: String,
    pub connector_op: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<String>,
    pub roster: Vec<u16>,
}

pub const MODES: [&str; 5] = ["sim", "replay", "shadow", "recommend", "delegated"];
pub const RUNGS: [&str; 6] = ["R0", "R1", "R2", "R3", "R4", "R5"];
pub const SLOTS: [&str; 8] = [
    "EC-0",
    "EC-1",
    "EC-2",
    "EC-3",
    "EC-4s",
    "EC-4 other",
    "EC-5 slot",
    "EC-6",
];
/// SimApply, Advice, ShadowLog, Draft, HumanApproval, Standing.
pub const RELEASES: [&str; 6] = ["S", "A", "L", "D", "H", "T"];
pub const CELLS: usize = MODES.len() * RUNGS.len() * SLOTS.len() * RELEASES.len();

/// One cell's decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedDecision {
    /// Admitted, with its requirement note ("" when none).
    Admit(String),
    Refuse(u16),
}

pub(crate) fn parse_decision(s: &str) -> Option<SeedDecision> {
    if s == "admit" {
        return Some(SeedDecision::Admit(String::new()));
    }
    if let Some(req) = s.strip_prefix("admit:") {
        return Some(SeedDecision::Admit(req.to_owned()));
    }
    let code: u16 = s.strip_prefix("refuse:RC-")?.parse().ok()?;
    RefusalCode::from_registered(code).map(|_| SeedDecision::Refuse(code))
}

/// One (mode, rung, slot) row with its six release-type cells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellRow {
    pub mode: String,
    pub rung: String,
    pub slot: String,
    #[serde(rename = "S", default, skip_serializing_if = "Option::is_none")]
    pub s: Option<String>,
    #[serde(rename = "A", default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    #[serde(rename = "L", default, skip_serializing_if = "Option::is_none")]
    pub l: Option<String>,
    #[serde(rename = "D", default, skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    #[serde(rename = "H", default, skip_serializing_if = "Option::is_none")]
    pub h: Option<String>,
    #[serde(rename = "T", default, skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
}

impl CellRow {
    /// The cell for one release type (`None`: the cell is missing from the row).
    pub fn release(&self, r: &str) -> Option<&str> {
        match r {
            "S" => self.s.as_deref(),
            "A" => self.a.as_deref(),
            "L" => self.l.as_deref(),
            "D" => self.d.as_deref(),
            "H" => self.h.as_deref(),
            "T" => self.t.as_deref(),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeskCeiling {
    pub desk: String,
    pub classes: String,
    pub rung: String,
    pub release: String,
    pub raise: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Od03Policy {
    pub adr_ref: String,
    pub bounded_exposure_model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixSeed {
    pub schema_version: u32,
    pub envelope_real: String,
    /// The OD-02 ADR that justifies an `envelope_real` other than R3.
    #[serde(default)]
    pub envelope_adr_ref: Option<String>,
    #[serde(default)]
    pub od03: Option<Od03Policy>,
    pub ec4_subset: Vec<String>,
    /// Operation-manifest rows; empty-but-closed at M0 (BD-0122 adds them).
    #[serde(default)]
    pub operations: Vec<OperationSeed>,
    #[serde(default)]
    pub desk: Vec<DeskCeiling>,
    #[serde(default)]
    pub cell: Vec<CellRow>,
}

pub fn parse_matrix(text: &str) -> Result<MatrixSeed, SeedViolation> {
    toml::from_str(text).map_err(|e| v("policy_matrix_schema", None, e.to_string()))
}

/// The seed's rules: every one of the 1,440 cells exactly once with a legal decision; the envelope and
/// OD-03 conditions.
pub fn validate_matrix(m: &MatrixSeed) -> Vec<SeedViolation> {
    let mut out = validate_syntax(m);
    if out.is_empty()
        && let Err(detail) = crate::matrix::validate_manifest(m)
    {
        out.push(v("policy_matrix_schema", None, detail));
    }
    out
}

pub(crate) fn validate_syntax(m: &MatrixSeed) -> Vec<SeedViolation> {
    let mut out = Vec::new();
    if m.schema_version != 1 {
        out.push(v(
            "policy_matrix_schema",
            None,
            format!("schema_version {} (expected 1)", m.schema_version),
        ));
    }
    let mut cells = BTreeSet::new();
    for (i, r) in m.cell.iter().enumerate() {
        let n = Some(i + 1);
        if !MODES.contains(&r.mode.as_str())
            || !RUNGS.contains(&r.rung.as_str())
            || !SLOTS.contains(&r.slot.as_str())
        {
            out.push(v(
                "policy_matrix_schema",
                n,
                format!("unknown coordinate ({}, {}, {})", r.mode, r.rung, r.slot),
            ));
            continue;
        }
        for rel in RELEASES {
            let Some(cell) = r.release(rel) else { continue };
            if parse_decision(cell).is_none() {
                out.push(v(
                    "policy_matrix_decision",
                    n,
                    format!("{rel} = {cell:?} is neither admit nor a registered refusal"),
                ));
            }
            if !cells.insert((r.mode.clone(), r.rung.clone(), r.slot.clone(), rel)) {
                out.push(v(
                    "policy_matrix_cell_count",
                    n,
                    format!("duplicate cell ({}, {}, {}, {rel})", r.mode, r.rung, r.slot),
                ));
            }
        }
    }
    if cells.len() != CELLS {
        out.push(v(
            "policy_matrix_cell_count",
            None,
            format!("{} cells (expected {CELLS})", cells.len()),
        ));
    }
    if !RUNGS.contains(&m.envelope_real.as_str()) {
        out.push(v(
            "policy_matrix_envelope",
            None,
            format!("envelope_real {:?} is not a rung", m.envelope_real),
        ));
    } else if m.envelope_real != "R3"
        && !m
            .envelope_adr_ref
            .as_deref()
            .is_some_and(|a| a.contains("OD-02"))
    {
        out.push(v(
            "policy_matrix_envelope",
            None,
            format!(
                "envelope_real {} differs from R3 without an OD-02 adr_ref",
                m.envelope_real
            ),
        ));
    }
    if let Some(od) = &m.od03
        && (!od.adr_ref.contains("OD-03") || od.bounded_exposure_model.trim().is_empty())
    {
        out.push(v(
            "policy_matrix_od03",
            None,
            "od03 needs an OD-03 adr_ref and a BoundedExposureModel reference",
        ));
    }
    out
}

/// The decision of one cell (`None` when the coordinate is unknown or missing).
pub fn decision(
    m: &MatrixSeed,
    mode: &str,
    rung: &str,
    slot: &str,
    release: &str,
) -> Option<SeedDecision> {
    m.cell
        .iter()
        .find(|r| r.mode == mode && r.rung == rung && r.slot == slot)
        .and_then(|r| r.release(release))
        .and_then(parse_decision)
}
