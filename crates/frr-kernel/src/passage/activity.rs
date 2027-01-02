//! The duty adapter partitions factual operating time. No jurisdictional
//! classifier, inference of rest, release or exception authority lives here.

use super::{Crossing, Visit};
use crate::{EntityKey, EventKey, KernelFault, Tick};
use frr_crew::hos::{ActivityKind, ActivityRecord, EmployeeRef, OpenActivity};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A replacement must cite the original **movement** event. An employee
/// change, by itself, is never evidence that the train crossed a border.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Relief {
    pub physical: EventKey,
    pub incoming: ActivityRecord,
}

/// One open train duty in a committed journal view. The supplied end is
/// the observation horizon. It is not a release instruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Duty {
    /// Completed activity before each employee's first assignment on
    /// this train. A relief employee may still be working at train start.
    pub prior: Vec<ActivityRecord>,
    pub open: OpenActivity,
    pub reliefs: Vec<Relief>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub prior: Vec<ActivityRecord>,
    pub closed: Vec<ActivityRecord>,
    pub open: OpenActivity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partition {
    pub closed: ActivityRecord,
    pub opened: OpenActivity,
}

type Occupations = BTreeMap<EmployeeRef, Vec<(Tick, Tick)>>;

fn occupy(slots: &mut Occupations, facts: ActivityRecord) -> Result<(), KernelFault> {
    if facts.employee.kind().code() != 8
        || facts.from >= facts.to
        || facts.to.checked_sub(facts.from).is_err()
    {
        return Err(KernelFault::InvalidInput("employee or activity interval"));
    }
    slots
        .entry(facts.employee)
        .or_default()
        .push((facts.from, facts.to));
    Ok(())
}

pub(super) fn duties(
    rows: Vec<Duty>,
    trains: &BTreeSet<EntityKey>,
    visits: &BTreeMap<(EntityKey, Tick), Visit>,
) -> Result<BTreeMap<EntityKey, Duty>, KernelFault> {
    let mut by_train = BTreeMap::new();
    let mut slots = Occupations::new();
    for mut row in rows {
        let mut current = row.open.facts;
        let ActivityKind::Operating { train } = current.activity else {
            return Err(KernelFault::InvalidInput(
                "border duty requires operating activity",
            ));
        };
        if !trains.contains(&train)
            || row.open.opened_by.t != current.from
            || current.from >= current.to
            || current.to.checked_sub(current.from).is_err()
            || current.release.is_some()
            || by_train.contains_key(&train)
        {
            return Err(KernelFault::InvalidInput("ambiguous open train duty"));
        }
        row.reliefs.sort_by_key(|r| r.physical);
        let mut replacements = row.reliefs.iter().peekable();
        let mut starts = BTreeMap::from([(current.employee, current.from)]);
        // Only a committed arrival at a registered, directed facility can
        // consume an incoming employee. Validate every link before enqueue.
        for (_, visit) in visits.range((train, current.from)..(train, current.to)) {
            let crossing = visit.route;
            if current.jurisdiction != crossing.leaving || current.from >= visit.physical.t {
                return Err(KernelFault::InvalidInput(
                    "crossing jurisdiction or duration",
                ));
            }
            occupy(
                &mut slots,
                ActivityRecord {
                    to: visit.physical.t,
                    ..current
                },
            )?;
            if let Some(r) = replacements.next_if(|r| r.physical == visit.physical) {
                let incoming = r.incoming;
                if incoming.employee == current.employee
                    || incoming.from != visit.physical.t
                    || incoming.to != current.to
                    || incoming.activity != current.activity
                    || incoming.jurisdiction != crossing.entering
                    || incoming.release.is_some()
                {
                    return Err(KernelFault::InvalidInput("relief at wrong passage"));
                }
                // A returning employee cannot backfill a second history
                // over the duty already recorded on this train.
                starts.entry(incoming.employee).or_insert(incoming.from);
                current = incoming;
            } else {
                current.from = visit.physical.t;
                current.jurisdiction = crossing.entering;
            }
        }
        if replacements.next().is_some() {
            return Err(KernelFault::InvalidInput(
                "relief without committed passage",
            ));
        }
        occupy(&mut slots, current)?;
        row.prior.sort_by_key(|r| (r.employee, r.from, r.to));
        for old in &row.prior {
            if starts
                .get(&old.employee)
                .is_none_or(|&first| old.to > first)
            {
                return Err(KernelFault::InvalidInput(
                    "unrelated or future duty history",
                ));
            }
            occupy(&mut slots, *old)?;
        }
        by_train.insert(train, row);
    }
    for times in slots.values_mut() {
        times.sort_unstable();
        if times.windows(2).any(|w| w[0].1 > w[1].0) {
            return Err(KernelFault::InvalidInput("overlapping employee activity"));
        }
    }
    Ok(by_train)
}

impl Duty {
    pub(super) fn initial(&self) -> Journal {
        let mut open = self.open;
        open.facts.to = open.facts.from;
        Journal {
            prior: self
                .prior
                .iter()
                .copied()
                .filter(|r| r.to <= open.facts.from)
                .collect(),
            closed: Vec::new(),
            open,
        }
    }

    pub(super) fn split(
        &self,
        journal: &mut Journal,
        key: EventKey,
        visit: Visit,
    ) -> Result<Option<Partition>, KernelFault> {
        let span = self.open.facts.from..self.open.facts.to;
        if !span.contains(&key.t) {
            return Ok(None);
        }
        let Crossing {
            leaving, entering, ..
        } = visit.route;
        let mut closed = journal.open.facts;
        if closed.jurisdiction != leaving || key.t <= closed.from || key.t != visit.physical.t {
            return Err(KernelFault::InvalidInput("noncontiguous border activity"));
        }
        closed.to = key.t;
        let mut facts = match self
            .reliefs
            .binary_search_by_key(&visit.physical, |r| r.physical)
        {
            Ok(i) => {
                let incoming = self.reliefs[i].incoming;
                // Admit later history only in the transaction that takes
                // over duty. Keep the manifest order on retries and re-entry.
                if !journal
                    .closed
                    .iter()
                    .any(|r| r.employee == incoming.employee)
                {
                    journal.prior.extend(self.prior.iter().filter(|r| {
                        r.employee == incoming.employee && r.to > self.open.facts.from
                    }));
                    journal.prior.sort_by_key(|r| (r.employee, r.from, r.to));
                }
                incoming
            }
            Err(_) => ActivityRecord {
                from: key.t,
                jurisdiction: entering,
                ..closed
            },
        };
        // The continuation has no earned duration at the instant it opens.
        facts.to = key.t;
        let opened = OpenActivity {
            facts,
            opened_by: key,
        };
        journal.closed.push(closed);
        journal.open = opened;
        Ok(Some(Partition { closed, opened }))
    }
}
