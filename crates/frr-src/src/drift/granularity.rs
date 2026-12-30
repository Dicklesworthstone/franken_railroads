use super::*;
use crate::check::GranularityContract;

pub const BLOCKED: &str = "spatial";

/// For each reporter, the distinct values of the contract's granular field.
pub fn support(
    rows: &[Row],
    reporter: &str,
    contract: &GranularityContract,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in rows {
        if let (Some(who), Some(unit)) = (r.get(reporter), r.get(&contract.field)) {
            out.entry(who.clone()).or_default().insert(unit.clone());
        }
    }
    out
}

/// `spans` is how many units of the granular field each reporter's network covers (HYPOTHESIS:
/// read from the registered network extent).
pub fn check(
    observed: &BTreeMap<String, BTreeSet<String>>,
    spans: &BTreeMap<String, u64>,
    reference: Option<ContentHash>,
) -> DriftCheck {
    let collapsed = observed
        .iter()
        .filter(|(who, units)| units.len() == 1 && spans.get(*who).is_some_and(|n| *n >= 2))
        .count();
    let s = stat(count(collapsed), DriftValue::Count(0), reference);
    if collapsed == 0 {
        DriftCheck::Clear { stat: s }
    } else {
        DriftCheck::Notice {
            stat: s,
            blocked_uses: uses(&[BLOCKED]),
        }
    }
}
