//! The 2025 reporting boundary is not an equivalence between railroads.
//! Record observed spellings and explicit candidates without using that
//! mapping as authorization to splice or re-key a single historical value.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Digest, time::CivilDate};
use frr_src::check::DriftKind;
use serde::Serialize;

use super::Fault;
use crate::{
    agtransport::{self, MirrorInterpreted},
    ep724::Revision,
};

/// Two actual, separately filed measurements with a common display week.
/// Never use a year/week code to construct either period or to authorize a
/// replacement. A matching window alone also cannot establish parity.
#[derive(Debug, Serialize)]
pub struct WindowComparison {
    pub filing: CivilDate,
    pub left: crate::ep724::CellKey,
    pub right: crate::ep724::CellKey,
    pub same_perimeter: bool,
    pub same_period: bool,
}

pub fn windows(
    filing: CivilDate,
    left: &crate::ep724::CellKey,
    right: &crate::ep724::CellKey,
) -> WindowComparison {
    WindowComparison {
        filing,
        same_perimeter: left.reporter == right.reporter,
        same_period: left.period == right.period && left.kind == right.kind,
        left: left.clone(),
        right: right.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Yard {
    pub reporter: String,
    pub label: String,
    pub last_observed: CivilDate,
    /// Same-label terminal candidate only. The system average has a
    /// different perimeter and never receives a successor.
    pub successor_candidate: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub drift: DriftKind,
    pub input: Digest,
    pub predecessors: Vec<Yard>,
    pub successors: BTreeSet<String>,
    pub continuity: &'static str,
}

fn candidate(reporter: &str, yard: &str) -> Option<&'static str> {
    Some(match (reporter, yard) {
        ("CP", "BENSENVILLE" | "Bensenville") => "Bensenville",
        ("CP", "HARVEY" | "Harvey") => "Harvey",
        ("CP", "NAHANT" | "Nahant") => "Nahant",
        ("CP", "ST PAUL" | "St Paul") => "St Paul",
        ("KCS", "Jackson") => "Jackson",
        ("KCS", "Kansas City") => "Kansas City",
        ("KCS", "Meridian") => "Meridian",
        ("KCS", "Shreveport") => "Shreveport",
        _ => return None,
    })
}

/// Check the end of both predecessor perimeters and the start of
/// the successor against the dated dwell inventory. The two Wednesday
/// publication events are not the end of either reporting week.
pub fn cpkc(input: &MirrorInterpreted) -> Result<Change, Fault> {
    if Some(&input.receipt.dataset) != agtransport::dataset("SRC-US-043")
        || !input.table.verify()
        || input.receipt.rows_updated_at.is_none()
    {
        return Err(Fault::Source);
    }
    from_keys(
        input.table.digest.0,
        input.table.rows.iter().map(|r| &r.key),
    )
}

/// Use only the terminal dwell acquisition bound to this frozen frame.
/// Include mirror-only rows, including history before the first primary
/// filing. No separate identity feed or second parse is necessary.
pub fn from_dwell_receipt(frame: &super::Frame, receipt: &super::Receipt) -> Result<Change, Fault> {
    let report = receipt.report();
    if report.source.source() != "SRC-US-043" {
        return Err(Fault::Source);
    }
    if report.frame != frame.id()
        || frame.mirrors().get(&report.source) != Some(&report.observed.snapshot)
    {
        return Err(Fault::Frame);
    }
    from_keys(
        report.observed.table,
        receipt.observations().map(|r| &r.key),
    )
}

fn from_keys<'a>(
    input: Digest,
    keys: impl Iterator<Item = &'a crate::ep724::CellKey>,
) -> Result<Change, Fault> {
    let mut before = BTreeMap::<(&str, &str), CivilDate>::new();
    let mut after = BTreeSet::new();
    let mut first = None;
    for key in keys {
        if key.item != 2 || !matches!(key.revision, Revision::Mirror { .. }) {
            return Err(Fault::Source);
        }
        let end = key
            .period
            .days
            .end
            .checked_add_days(-1)
            .map_err(|_| Fault::Source)?;
        let name = key.series[1].as_str();
        match key.reporter.as_str() {
            old @ ("CP" | "KCS") => {
                let last = before.entry((old, name)).or_insert(end);
                *last = (*last).max(end);
            }
            "CPKC" => {
                after.insert(name.to_owned());
                first = Some(first.map_or(end, |d: CivilDate| d.min(end)));
            }
            _ => {}
        }
    }
    let may = |d| CivilDate::new(2025, 5, d).expect("transition dates");
    if first != Some(may(9))
        || ["CP", "KCS"].iter().any(|&name| {
            before
                .iter()
                .filter_map(|(&(r, _), &d)| (r == name).then_some(d))
                .max()
                != Some(may(2))
        })
    {
        return Err(Fault::Frame);
    }
    let predecessors = before
        .into_iter()
        .map(|((reporter, label), last_observed)| Yard {
            reporter: reporter.into(),
            label: label.into(),
            last_observed,
            successor_candidate: candidate(reporter, label)
                .filter(|s| after.contains(*s))
                .map(str::to_owned),
        })
        .collect();
    Ok(Change {
        drift: DriftKind::Identity,
        input,
        predecessors,
        successors: after,
        continuity: frr_src::drift::identity::BLOCKED,
    })
}
