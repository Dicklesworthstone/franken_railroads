use super::*;

pub const BLOCKED: &str = "series_continuity_until_crosswalk";

/// The distinct codes in `field`.
pub fn codes(rows: &[Row], field: &str) -> BTreeSet<String> {
    rows.iter().filter_map(|r| r.get(field).cloned()).collect()
}

pub fn check(
    candidate: &BTreeSet<String>,
    last: Option<&Admitted<BTreeSet<String>>>,
) -> DriftCheck {
    let Some(last) = last else {
        return no_reference();
    };
    let changed = candidate.symmetric_difference(&last.view).count();
    let s = stat(count(changed), DriftValue::Count(0), Some(last.admission));
    if changed == 0 {
        DriftCheck::Clear { stat: s }
    } else {
        DriftCheck::Notice {
            stat: s,
            blocked_uses: uses(&[BLOCKED]),
        }
    }
}
