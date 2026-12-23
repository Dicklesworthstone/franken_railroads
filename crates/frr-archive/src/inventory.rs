//! The Week-0 target inventory (BD-0007.1): an inventory of *obligations*.
//!
//! GATE-SRC-EP724-ARCHIVE passes only if every target has an expected-file
//! disposition, so the denominator must exist, frozen, before anything is
//! counted. The inventory is committed as TOML at
//! `registries/archive/week0_inventory.toml`: an `[inventory]` header
//! (`schema`, `frozen_at`, `digest`, `supersedes`) and one `[[target]]` table
//! per expected file or series.
//!
//! **Canonical form.** The digest is the sha256 of the rows sorted by
//! `target_id`, each encoded as one line of JSON with fields in declaration
//! order. It depends only on the parsed rows, never on TOML layout, comments
//! or row order in the file (test `freeze_digest_reproducible`).
//!
//! **Re-freeze.** A re-enumeration only appends: [`refreeze`] adds rows under
//! new IDs, refuses a reused `target_id`, and records the previous digest in
//! `supersedes`; [`check_appends_only`] proves that every old row survives
//! unchanged.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::appj::{self, TargetClass};

/// Schema identifier written in every inventory header.
pub const SCHEMA: &str = "frr-week0-inventory/1";

/// What a target is evidence of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    Data,
    LicenceEvidence,
    ListingEvidence,
    Documentation,
}

/// How a target is acquired: BD-0025's `AccessMode` names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum AccessMode {
    HttpFile,
    Portal,
    Soda { dataset: String },
    ArcGisRest { page_size: u32 },
    ManualAcquisition { instructions: String },
}

/// One expected file or series.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// Stable, never reused.
    pub target_id: String,
    pub src: String,
    pub class: TargetClass,
    pub role: Role,
    /// The title as the publisher lists it.
    pub expected_title: String,
    /// The only URL the capture tool may fetch for this target.
    pub endpoint: String,
    pub method: AccessMode,
    /// Reporter, metric, period and coverage the file should carry.
    pub expected_support: String,
    /// The dated listing capture that names this target.
    pub listing_evidence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_gap: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_of: Option<String>,
    /// A publisher note about this file, such as an in-place correction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_note: Option<String>,
    /// A placeholder row whose endpoint or series is not yet resolved.
    #[serde(default, skip_serializing_if = "is_false")]
    pub provisional: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// The `[inventory]` header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub schema: String,
    /// UTC time the inventory was frozen.
    pub frozen_at: String,
    /// `sha256:<hex>` of the canonical body.
    pub digest: String,
    /// The digest this inventory replaces after a re-enumeration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
}

/// A whole inventory file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub inventory: Header,
    #[serde(default)]
    pub target: Vec<Target>,
}

/// Why an inventory operation was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryError {
    /// The TOML does not parse or does not match the schema.
    Parse(String),
    /// An invalid base cannot be re-sealed or used to prove lineage.
    InvalidBase(Vec<Violation>),
    /// A re-freeze tried to add a row under an ID that already exists.
    TargetIdReused(String),
    /// A re-freeze lost or changed an existing row.
    NotAppendOnly(String),
    /// A re-freeze does not name the old digest in `supersedes`.
    WrongSupersedes {
        expected: String,
        found: Option<String>,
    },
    /// More than one current obligation claims the same source endpoint.
    AmbiguousRevision(String),
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "inventory does not parse: {e}"),
            Self::InvalidBase(violations) => {
                write!(f, "base inventory is invalid")?;
                for violation in violations {
                    write!(f, "; {violation}")?;
                }
                Ok(())
            }
            Self::TargetIdReused(id) => {
                write!(f, "target_id {id} already exists and is never reused")
            }
            Self::NotAppendOnly(id) => write!(f, "existing row {id} was removed or changed"),
            Self::WrongSupersedes { expected, found } => {
                write!(f, "supersedes must be {expected}, found {found:?}")
            }
            Self::AmbiguousRevision(id) => {
                write!(f, "target {id} has no unique current revision")
            }
        }
    }
}

impl std::error::Error for InventoryError {}

/// One rule an inventory breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub target_id: Option<String>,
    pub rule: &'static str,
    pub detail: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.target_id {
            Some(id) => write!(f, "[{}] {}: {}", self.rule, id, self.detail),
            None => write!(f, "[{}] {}", self.rule, self.detail),
        }
    }
}

/// Parse an inventory from TOML text.
pub fn parse(text: &str) -> Result<Inventory, InventoryError> {
    toml::from_str(text).map_err(|e| InventoryError::Parse(e.to_string()))
}

/// Serialize an inventory as TOML, rows sorted by `target_id`.
pub fn to_toml(inv: &Inventory) -> String {
    let mut sorted = inv.clone();
    sorted.target.sort_by(|a, b| a.target_id.cmp(&b.target_id));
    let body = toml::to_string(&sorted).expect("an inventory always serializes");
    format!(
        "# Week-0 target inventory (BD-0007.1). Generated by `frr-archive inventory build`;\n\
         # never edit rows by hand. The digest covers the rows only (see inventory.rs).\n\n{body}"
    )
}

/// One row's canonical encoding: compact JSON, fields in declaration order.
pub fn canonical_row(t: &Target) -> String {
    serde_json::to_string(t).expect("a target always serializes")
}

/// The canonical body: rows sorted by `target_id`, one JSON line each.
pub fn canonical_body(targets: &[Target]) -> Vec<u8> {
    let mut rows: Vec<&Target> = targets.iter().collect();
    rows.sort_by(|a, b| a.target_id.cmp(&b.target_id));
    let mut out = Vec::new();
    for t in rows {
        out.extend_from_slice(canonical_row(t).as_bytes());
        out.push(b'\n');
    }
    out
}

/// `sha256:<hex>` of the canonical body.
pub fn digest(targets: &[Target]) -> String {
    format!("sha256:{}", crate::sha256_hex(&canonical_body(targets)))
}

/// Freeze `targets` into an inventory.
pub fn freeze(targets: Vec<Target>, frozen_at: &str, supersedes: Option<String>) -> Inventory {
    let mut target = targets;
    target.sort_by(|a, b| a.target_id.cmp(&b.target_id));
    Inventory {
        inventory: Header {
            schema: SCHEMA.to_string(),
            frozen_at: frozen_at.to_string(),
            digest: digest(&target),
            supersedes,
        },
        target,
    }
}

/// Append `additions` to `old` and re-freeze under a new digest. Refuses an
/// addition whose `target_id` already exists: IDs are never reused, and an
/// existing row is never replaced.
pub fn refreeze(
    old: &Inventory,
    additions: Vec<Target>,
    frozen_at: &str,
) -> Result<Inventory, InventoryError> {
    validate_base(old)?;
    let mut ids: BTreeSet<&str> = old.target.iter().map(|t| t.target_id.as_str()).collect();
    for a in &additions {
        if !ids.insert(a.target_id.as_str()) {
            return Err(InventoryError::TargetIdReused(a.target_id.clone()));
        }
    }
    let mut rows = old.target.clone();
    rows.extend(additions);
    Ok(freeze(rows, frozen_at, Some(old.inventory.digest.clone())))
}

fn target_key(t: &Target) -> (String, Role, String, String) {
    (
        t.src.clone(),
        t.role,
        t.endpoint.clone(),
        method_key(&t.method),
    )
}

/// Whether the row is the ancestor or revises it through explicit lineage.
/// A cycle or missing parent is never accepted as evidence of ancestry.
fn descends_from(row: &Target, ancestor: &str, by_id: &BTreeMap<&str, &Target>) -> bool {
    let mut current = row;
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(current.target_id.as_str()) {
            return false;
        }
        if current.target_id == ancestor {
            return true;
        }
        let Some(parent) = current.revision_of.as_deref().and_then(|id| by_id.get(id)) else {
            return false;
        };
        current = parent;
    }
}

/// Turn a new publisher enumeration into append-only obligations.
///
/// A changed title, correction note, gap, or support at the same endpoint is
/// a new target linked to its latest revision. A new listing capture alone
/// is not a revision. This also handles a publisher reverting to an older
/// title: the current obligation, rather than any historical match, decides
/// whether a revision is needed. Validate the old inventory before calling.
pub fn reenumeration_additions(
    old: &Inventory,
    observed: Vec<Target>,
) -> Result<Vec<Target>, InventoryError> {
    let by_id: BTreeMap<&str, &Target> = old
        .target
        .iter()
        .map(|t| (t.target_id.as_str(), t))
        .collect();
    let mut groups = BTreeMap::<_, Vec<&Target>>::new();
    for row in &old.target {
        groups.entry(target_key(row)).or_default().push(row);
    }
    let mut latest = BTreeMap::new();
    for (key, rows) in groups {
        let candidates: Vec<_> = rows
            .iter()
            .copied()
            .filter(|row| {
                rows.iter()
                    .all(|other| descends_from(row, &other.target_id, &by_id))
            })
            .collect();
        if candidates.len() != 1 {
            return Err(InventoryError::AmbiguousRevision(rows[0].target_id.clone()));
        }
        latest.insert(key, candidates[0]);
    }
    let mut additions = Vec::new();
    for mut row in observed {
        let Some(previous) = latest.get(&target_key(&row)) else {
            additions.push(row);
            continue;
        };
        let mut comparable = row.clone();
        comparable.target_id = previous.target_id.clone();
        comparable.listing_evidence = previous.listing_evidence.clone();
        comparable.revision_of = previous.revision_of.clone();
        // BDX-0129 changed the wording of the period basis. Keep the frozen
        // obligation when only that wording changed. A real change to the
        // title, notice or other fields still appends the complete new row.
        if crate::listing::corrected_service_description(previous, &comparable) {
            comparable
                .expected_support
                .clone_from(&previous.expected_support);
        }
        if comparable == **previous {
            continue;
        }
        // Include the parent and full observation: IDs remain distinct if a
        // publisher later restores an older title or correction notice.
        let revision_bytes = serde_json::to_vec(&(&previous.target_id, &row))
            .expect("a revision observation always serializes");
        row.target_id = format!(
            "{}-rev-{}",
            row.target_id,
            crate::sha256_hex(&revision_bytes)
        );
        row.revision_of = Some(previous.target_id.clone());
        additions.push(row);
    }
    Ok(additions)
}

/// Prove that `new` re-freezes `old` append-only: every old row is present
/// and canonically equal, and `supersedes` names the old digest.
pub fn check_appends_only(old: &Inventory, new: &Inventory) -> Result<(), InventoryError> {
    validate_base(old)?;
    if new.inventory.supersedes.as_deref() != Some(old.inventory.digest.as_str()) {
        return Err(InventoryError::WrongSupersedes {
            expected: old.inventory.digest.clone(),
            found: new.inventory.supersedes.clone(),
        });
    }
    let new_rows: BTreeMap<&str, &Target> = new
        .target
        .iter()
        .map(|t| (t.target_id.as_str(), t))
        .collect();
    for o in &old.target {
        match new_rows.get(o.target_id.as_str()) {
            Some(n) if canonical_row(n) == canonical_row(o) => {}
            _ => return Err(InventoryError::NotAppendOnly(o.target_id.clone())),
        }
    }
    Ok(())
}

fn validate_base(old: &Inventory) -> Result<(), InventoryError> {
    let violations = validate(old);
    if violations.is_empty() {
        Ok(())
    } else {
        Err(InventoryError::InvalidBase(violations))
    }
}

/// The EP 724 overlap selector BD-0033 reads: the data rows of SRC-US-043 …
/// SRC-US-049, and nothing else.
pub fn ep724_overlap(targets: &[Target]) -> Vec<&Target> {
    targets
        .iter()
        .filter(|t| t.class == TargetClass::AgTransportEp724Mirror && t.role == Role::Data)
        .collect()
}

/// Every rule the inventory breaks; empty means valid.
pub fn validate(inv: &Inventory) -> Vec<Violation> {
    let mut v = Vec::new();
    let mut push = |id: Option<&str>, rule: &'static str, detail: String| {
        v.push(Violation {
            target_id: id.map(str::to_string),
            rule,
            detail,
        });
    };
    if inv.inventory.schema != SCHEMA {
        push(
            None,
            "schema",
            format!("schema is {:?}, want {SCHEMA:?}", inv.inventory.schema),
        );
    }
    let want = digest(&inv.target);
    if inv.inventory.digest != want {
        push(
            None,
            "digest",
            format!(
                "header digest {} != recomputed {want}",
                inv.inventory.digest
            ),
        );
    }
    if inv.inventory.frozen_at.trim().is_empty() {
        push(None, "frozen_at", "frozen_at is empty".to_string());
    }

    let mut seen_ids = BTreeSet::new();
    let mut key_groups = BTreeMap::<_, Vec<&Target>>::new();
    let by_id: BTreeMap<&str, &Target> = inv
        .target
        .iter()
        .map(|t| (t.target_id.as_str(), t))
        .collect();
    for t in &inv.target {
        let id = Some(t.target_id.as_str());
        if !seen_ids.insert(t.target_id.as_str()) {
            push(id, "target_id_unique", "duplicate target_id".to_string());
        }
        key_groups.entry(target_key(t)).or_default().push(t);
        for (field, value) in [
            ("target_id", &t.target_id),
            ("expected_title", &t.expected_title),
            ("endpoint", &t.endpoint),
            ("expected_support", &t.expected_support),
            ("listing_evidence", &t.listing_evidence),
        ] {
            if value.trim().is_empty() {
                push(id, "field_present", format!("{field} is empty"));
            }
        }
        let Some(source) = appj::source(&t.src) else {
            push(
                id,
                "src_known",
                format!("{} is not an App. J Week-0 source", t.src),
            );
            continue;
        };
        if t.class != source.class {
            push(
                id,
                "class_matches_src",
                format!(
                    "{} has class {:?}, App. J says {:?}",
                    t.src, t.class, source.class
                ),
            );
        }
        if !appj::endpoint_permitted(source, &t.endpoint) {
            push(
                id,
                "endpoint_app_j",
                format!("{} is not an App. J endpoint of {}", t.endpoint, t.src),
            );
        }
        if appj::needs_listing_capture(source, &t.endpoint)
            && !t.listing_evidence.contains("#sha256:")
        {
            push(
                id,
                "listing_capture",
                "a listed file must cite the listing capture's sha256".to_string(),
            );
        }
        match &t.method {
            AccessMode::Soda { dataset } if !source.datasets.contains(&dataset.as_str()) => push(
                id,
                "dataset_app_j",
                format!("dataset {dataset} is not an App. J dataset of {}", t.src),
            ),
            AccessMode::Soda { .. } if source.datasets.is_empty() => {
                push(
                    id,
                    "method_matches_src",
                    format!("{} has no Socrata dataset", t.src),
                );
            }
            AccessMode::ArcGisRest { page_size: 0 } => {
                push(
                    id,
                    "method_valid",
                    "ArcGisRest page_size must be positive".to_string(),
                );
            }
            AccessMode::ManualAcquisition { instructions } if instructions.trim().is_empty() => {
                push(
                    id,
                    "method_valid",
                    "ManualAcquisition needs instructions".to_string(),
                );
            }
            _ => {}
        }
        if let Some(r) = &t.revision_of {
            match by_id.get(r.as_str()) {
                None => push(id, "revision_of", format!("revision_of {r} names no row")),
                Some(parent) if parent.src != t.src || parent.role != t.role => push(
                    id,
                    "revision_of",
                    "a revision must retain its source and evidence role".to_string(),
                ),
                Some(parent) if descends_from(parent, &t.target_id, &by_id) => push(
                    id,
                    "revision_of",
                    "revision lineage contains a cycle".to_string(),
                ),
                Some(_) => {}
            }
        }
    }

    for rows in key_groups.values().filter(|rows| rows.len() > 1) {
        let leaves = rows
            .iter()
            .filter(|row| {
                rows.iter()
                    .all(|other| descends_from(row, &other.target_id, &by_id))
            })
            .count();
        if leaves != 1 {
            push(
                Some(&rows[0].target_id),
                "target_unique",
                "repeated src, role, endpoint and method need one explicit revision chain"
                    .to_string(),
            );
        }
    }

    for s in appj::SOURCES {
        let rows: Vec<&Target> = inv.target.iter().filter(|t| t.src == s.src).collect();
        if rows.is_empty() {
            push(None, "src_covered", format!("{} has no row", s.src));
        }
        if !rows.iter().any(|t| t.role == Role::LicenceEvidence) {
            push(
                None,
                "licence_evidence",
                format!("{} has no LicenceEvidence row", s.src),
            );
        }
        if !rows.iter().any(|t| t.role == Role::Data) {
            push(None, "data_row", format!("{} has no Data row", s.src));
        }
    }
    v
}

fn method_key(m: &AccessMode) -> String {
    serde_json::to_string(m).expect("a method always serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str) -> Target {
        Target {
            target_id: id.to_string(),
            src: "SRC-US-043".to_string(),
            class: TargetClass::AgTransportEp724Mirror,
            role: Role::Data,
            expected_title: "Terminal dwell".to_string(),
            endpoint: "https://agtransport.usda.gov".to_string(),
            method: AccessMode::Soda {
                dataset: "9z94-b4fw".to_string(),
            },
            expected_support: "weekly dwell".to_string(),
            listing_evidence: "App. J".to_string(),
            known_gap: None,
            revision_of: None,
            publisher_note: None,
            provisional: false,
        }
    }

    #[test]
    fn toml_round_trip_keeps_every_field() {
        let mut a = row("a");
        a.known_gap = Some("gap".to_string());
        a.provisional = true;
        a.method = AccessMode::ManualAcquisition {
            instructions: "drop into inbox/manual/SRC-US-043/".to_string(),
        };
        let inv = freeze(vec![a, row("b")], "2026-11-30T03:04:31Z", None);
        let text = to_toml(&inv);
        eprintln!("{text}");
        assert_eq!(parse(&text).unwrap(), inv);
    }

    #[test]
    fn unknown_method_kind_is_a_parse_error() {
        let inv = freeze(vec![row("a")], "t", None);
        let text = to_toml(&inv).replace("kind = \"Soda\"", "kind = \"Ftp\"");
        let err = parse(&text).unwrap_err();
        eprintln!("{err}");
        assert!(matches!(err, InventoryError::Parse(_)));
    }

    #[test]
    fn unknown_field_is_a_parse_error() {
        let inv = freeze(vec![row("a")], "t", None);
        let text = to_toml(&inv).replace("target_id = \"a\"", "target_id = \"a\"\nextra = 1");
        assert!(matches!(parse(&text), Err(InventoryError::Parse(_))));
    }
}
