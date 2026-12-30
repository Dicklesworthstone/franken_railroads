use super::*;
use crate::types::SchemaContract;

/// The columns the parsed rows carry.
pub fn columns(rows: &[Row]) -> BTreeSet<String> {
    rows.iter().flat_map(|r| r.keys().cloned()).collect()
}

/// A retyped column surfaces as a refused parse before this check, not here (HYPOTHESIS: the
/// parser enforces `ColumnSpec.ty`).
pub fn check(
    contract: &SchemaContract,
    observed: &BTreeSet<String>,
    reference: Option<ContentHash>,
) -> DriftCheck {
    let declared: BTreeSet<String> = contract.columns.iter().map(|c| c.name.clone()).collect();
    let missing: Vec<&String> = declared.difference(observed).collect();
    let unexpected: Vec<&String> = observed.difference(&declared).collect();
    let s = stat(
        count(missing.len() + unexpected.len()),
        DriftValue::Count(0),
        reference,
    );
    if missing.is_empty() && unexpected.is_empty() {
        DriftCheck::Clear { stat: s }
    } else {
        DriftCheck::Quarantine {
            stat: s,
            reason: format!(
                "schema drift: missing columns {missing:?}, unexpected columns {unexpected:?}"
            ),
        }
    }
}
