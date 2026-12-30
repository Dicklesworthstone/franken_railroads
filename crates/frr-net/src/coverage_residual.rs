//! BD-0040's unavailable-coverage input. Respondent assignment is a separate
//! piece of evidence. Never turn the first RROWNER candidate into an owner.

use std::collections::BTreeMap;

use frr_core::quantity::Mm;
use frr_net_schema::{Jurisdiction, NativeKey, SourceKey, SourceMeasureRange};

use super::{CoverageFault, Rows, add};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RespondentState {
    pub respondent: String,
    pub state: String,
}

/// A supported allocation on this NARN release in source coordinates.
/// An interval known to be unavailable remains unavailable even when a
/// physical footprint is present. This is independent of dated traversal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    pub to: RespondentState,
    pub key: SourceKey,
    pub range: SourceMeasureRange,
    pub unavailable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Residual {
    pub unavailable_mm: u64,
    pub intervals: Vec<(SourceKey, SourceMeasureRange)>,
}

pub(super) fn tabulate(
    rows: &Rows,
    assignments: &[Attribution],
    lookup: impl Fn(u32) -> Option<(Jurisdiction, Mm)>,
) -> Result<BTreeMap<RespondentState, Residual>, CoverageFault> {
    let mut residuals = BTreeMap::<RespondentState, Residual>::new();
    for a in assignments {
        let NativeKey::FraArc(k) = a.key.key else {
            return Err(CoverageFault::InvalidAttribution);
        };
        let (c, len) = lookup(k).ok_or(CoverageFault::InvalidAttribution)?;
        let row = &rows[&c];
        if a.key.release != row.lines
            || a.range.to > len
            || a.range.from >= a.range.to
            || a.to.respondent.trim().is_empty()
            || a.to.state.trim().is_empty()
        {
            return Err(CoverageFault::InvalidAttribution);
        }
        let entries = &mut residuals.entry(a.to.clone()).or_default().intervals;
        if a.unavailable {
            entries.push((a.key.clone(), a.range));
            continue;
        }
        let gaps = &row.coverage.uncovered;
        let start = gaps.partition_point(|(source, _)| source < &a.key);
        for (_, range) in gaps[start..].iter().take_while(|(s, _)| s == &a.key) {
            let from = a.range.from.max(range.from);
            let to = a.range.to.min(range.to);
            if from < to {
                entries.push((a.key.clone(), SourceMeasureRange { from, to }));
            }
        }
    }
    for residual in residuals.values_mut() {
        let mut spans = std::mem::take(&mut residual.intervals);
        spans.sort();
        for (source, range) in spans {
            if let Some((last, tail)) = residual.intervals.last_mut()
                && *last == source
                && range.from <= tail.to
            {
                tail.to = tail.to.max(range.to);
            } else {
                residual.intervals.push((source, range));
            }
        }
        for (_, span) in &residual.intervals {
            add(&mut residual.unavailable_mm, span.length().get())?;
        }
    }
    Ok(residuals)
}
