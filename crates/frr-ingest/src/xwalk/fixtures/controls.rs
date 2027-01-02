//! Faults in five private copies of the interpreted dwell table. The
//! original CSV and registration are immutable. Only diagnostics escape,
//! never an altered receipt that could be used for substitution.
use std::collections::BTreeMap;

use frr_core::{
    Digest,
    time::{CivilDate, UtcMillis},
};
use serde::Serialize;

use super::{Fault, Mirror, Trial, hash};
use crate::{
    agtransport, carrier,
    ep724::ValueState,
    xwalk::{Counts, Reason, Status, identity, snapshot},
};

#[derive(Debug, Serialize)]
pub struct Control {
    pub table: Digest,
    pub counts: Counts,
    pub independent: usize,
    pub lost_equal: usize,
    pub witness: Status,
    pub reason: Option<Reason>,
}

impl Trial {
    pub fn seeded(&self) -> Result<BTreeMap<&'static str, Control>, Fault> {
        let source = Mirror::new("SRC-US-043")?;
        let clean = self.run(source)?;
        let before = clean.report();
        let target = before
            .rows
            .iter()
            .find(|r| {
                r.slot.series.label == "DENVER, CO"
                    && r.slot.filing == CivilDate::new(2026, 10, 28).expect("fixture date")
                    && r.status == Status::Equal
            })
            .ok_or(Fault::Source)?;
        let mut outcomes = BTreeMap::new();
        for case in [
            "cell",
            "unit_x1000",
            "identity_rename",
            "missing_series",
            "carrier_method",
        ] {
            let mut copy = snapshot::mirror(
                &self.store,
                source,
                before.observed.snapshot,
                &self.frame.plan.portal_calendar,
            )?;
            for (mut slot, mut r) in std::mem::take(&mut copy.readings) {
                match case {
                    "cell" if slot == target.slot => r.value = ValueState::Value("27.2".into()),
                    "unit_x1000" => {
                        let ValueState::Value(n) = &r.value else {
                            return Err(Fault::Quantity);
                        };
                        r.value = ValueState::Value(format!("{n}e3"));
                    }
                    "identity_rename" if slot.series == target.slot.series => {
                        slot.series.label = "RENAMED, CO".into();
                        r.key.series[1] = slot.series.label.clone();
                    }
                    "missing_series" if slot.series == target.slot.series => continue,
                    "carrier_method" => {
                        r.key.segment = 2;
                        slot.series.segment = 2;
                    }
                    _ => {}
                }
                if copy.readings.insert(slot, r).is_some() {
                    return Err(Fault::Ambiguous);
                }
            }
            copy.stamp.table = hash(
                "frr.ep724.seeded/v1",
                copy.readings.iter().collect::<Vec<_>>(),
            )?;
            let altered = self.frame.evaluate(source, copy)?;
            let after = altered.report();
            let witness = after
                .rows
                .iter()
                .find(|r| r.id == target.id)
                .ok_or(Fault::Source)?;
            let mut lost_equal = 0;
            if before.rows.len() != after.rows.len() {
                return Err(Fault::Frame);
            }
            for (a, b) in before.rows.iter().zip(&after.rows) {
                if a.id != b.id {
                    return Err(Fault::Frame);
                }
                if a.status == Status::Equal && b.status != Status::Equal {
                    lost_equal += 1;
                }
            }
            outcomes.insert(
                case,
                Control {
                    table: after.observed.table,
                    counts: after.overall.counts,
                    independent: after.independent.len(),
                    lost_equal,
                    witness: witness.status,
                    reason: witness.reason,
                },
            );
        }
        Ok(outcomes)
    }
}

#[derive(Debug, Serialize)]
pub struct Transition {
    pub inputs: [Digest; 3],
    pub windows: identity::WindowComparison,
    pub yards: identity::Change,
}

/// The integrated and originally filed week 19 workbooks have a common
/// filing label and distinct actual windows. Keep both original keys.
pub fn transition() -> Result<Transition, Fault> {
    let first = include_bytes!("../../../../../fixtures/ingest/SRC-US-041/2.0/input.xlsx");
    let second =
        include_bytes!("../../../../../fixtures/ingest/SRC-US-041/2.0/cp-2025-05-14/input.xlsx");
    let csv = include_bytes!("../../../../../fixtures/ingest/ep724/cpkc.csv");
    let key = |bytes: &[u8]| {
        carrier::carrier(bytes)
            .map_err(|_| Fault::Interpretation)?
            .table
            .rows
            .into_iter()
            .find(|r| r.key.item == 2 && r.key.series[1] == "BENSENVILLE")
            .map(|r| r.key)
            .ok_or(Fault::Source)
    };
    let input = agtransport::mirror(
        agtransport::dataset("SRC-US-043").ok_or(Fault::Source)?,
        csv,
        Some(UtcMillis::new(1_795_098_168_000)),
    )
    .map_err(|_| Fault::Interpretation)?;
    Ok(Transition {
        inputs: [Digest::hash(first), Digest::hash(second), Digest::hash(csv)],
        windows: identity::windows(
            CivilDate::new(2025, 5, 14).expect("fixture date"),
            &key(first)?,
            &key(second)?,
        ),
        yards: identity::cpkc(&input)?,
    })
}
