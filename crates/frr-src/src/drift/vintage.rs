use super::*;
use frr_core::time::CivilDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VintageView {
    /// The source's metadata "last updated" date.
    pub updated: CivilDate,
    /// The last reference period the data covers.
    pub period_end: CivilDate,
}

pub fn check(candidate: &VintageView, last: Option<&Admitted<VintageView>>) -> DriftCheck {
    let Some(last) = last else {
        return no_reference();
    };
    if candidate.updated > last.view.updated && candidate.period_end <= last.view.period_end {
        return DriftCheck::Frozen {
            since: candidate.period_end,
        };
    }
    let advanced = candidate.period_end.days_since_unix_epoch()
        - last.view.period_end.days_since_unix_epoch();
    DriftCheck::Clear {
        stat: stat(
            DriftValue::Count(u64::try_from(advanced).unwrap_or(0)),
            DriftValue::Count(0),
            Some(last.admission),
        ),
    }
}
