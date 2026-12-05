//! Deterministic longest-idle allocation of a finite locomotive pool.
//!
//! Requests keep their supplied departure times and physical endpoints. A
//! shortage holds that duty without spending any units. This policy does not
//! globally optimize starts, reposition locomotives, or establish power ratings.
//! `PowerScheduler` additionally finds complete complements in the actual gaps
//! between fixed duties, allowing a caller to reconcile power and traffic holds.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{key::EntityKey, time::Tick};
use frr_plan::power::{
    PowerAssignment, PowerDuty, PowerFault, PowerPlan, PowerUnit, PowerUse, check_power,
    validate_power_inputs,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerShortfall {
    pub train: EntityKey,
    pub required: u32,
    pub eligible: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PowerDispatch {
    /// Successful assignments, ordered by requested start and then train ID.
    pub assignments: Vec<PowerAssignment>,
    /// Unfilled duties in the same chronological order. They reserve no units.
    pub shortfalls: Vec<PowerShortfall>,
}

/// Pick serviceable units available to this carrier at this departure anchor.
/// Longest idle means the earliest available-at tick; equal ticks use the
/// locomotive ID. Isolated units still occupy positions in the ordered result.
/// The first requested number of selected units are powered.
///
/// Every duty is validated before selection. A malformed input or a failed
/// independent check returns no partial dispatch, and inputs are immutable.
pub fn assign_fifo(fleet: &[PowerUnit], duties: &[PowerDuty]) -> Result<PowerDispatch, PowerFault> {
    validate_power_inputs(fleet, duties)?;
    let mut units: BTreeMap<_, _> = fleet.iter().map(|u| (u.locomotive, *u)).collect();
    let mut order: Vec<_> = duties.iter().collect();
    order.sort_unstable_by_key(|d| (d.occupied.start, d.train));
    let mut result = PowerDispatch::default();
    for duty in order {
        let mut candidates: Vec<_> = units
            .values()
            .filter(|u| {
                u.serviceable
                    && u.carrier == duty.carrier
                    && u.at == duty.from
                    && u.available_at <= duty.occupied.start
            })
            .collect();
        candidates.sort_unstable_by_key(|u| (u.available_at, u.locomotive));
        if candidates.len() < duty.locomotives as usize {
            result.shortfalls.push(PowerShortfall {
                train: duty.train,
                required: duty.locomotives,
                eligible: candidates.len(),
            });
            continue;
        }
        let selected: Vec<_> = candidates
            .into_iter()
            .take(duty.locomotives as usize)
            .enumerate()
            .map(|(index, u)| PowerUse {
                locomotive: u.locomotive,
                powered: index < duty.powered as usize,
            })
            .collect();
        let available_at = duty
            .occupied
            .end
            .checked_add(duty.turnaround)
            .map_err(|_| PowerFault::TimeOverflow(duty.train))?;
        // Update only after the complete complement has been selected.
        for used in &selected {
            let unit = units.get_mut(&used.locomotive).expect("selected pool unit");
            unit.at = duty.to;
            unit.available_at = available_at;
        }
        result.assignments.push(PowerAssignment {
            train: duty.train,
            units: selected,
        });
    }

    // The independent checker receives the original fleet, never the pool
    // states changed by the producer. Shortages have no executable assignment.
    let accepted: BTreeSet<_> = result.assignments.iter().map(|a| a.train).collect();
    check_power(&PowerPlan {
        fleet: fleet.to_vec(),
        duties: duties
            .iter()
            .filter(|d| accepted.contains(&d.train))
            .copied()
            .collect(),
        assignments: result.assignments.clone(),
    })?;
    Ok(result)
}

/// A finite reservation calendar, including fixed jobs that have not started.
/// Waiting can make a unit available at a predecessor's destination, but never
/// moves it to another yard or displaces an already reserved successor duty.
#[derive(Clone, Debug)]
pub struct PowerScheduler {
    plan: PowerPlan,
    chains: BTreeMap<EntityKey, Vec<PowerDuty>>,
}

/// Inclusive range of departure ticks for which this unit can cover the whole
/// candidate duty and turnaround. `idle_since` is the preceding availability,
/// not the requested departure, so FIFO remains meaningful after a traffic hold.
#[derive(Clone, Copy, Debug)]
struct PowerWindow {
    locomotive: EntityKey,
    first: Tick,
    last: Tick,
    idle_since: Tick,
}

impl PowerScheduler {
    /// Validate and retain all existing duties and their exact assignments.
    /// Input table order has no effect on scheduling or the returned plan.
    pub fn new(plan: PowerPlan) -> Result<Self, PowerFault> {
        let checked = check_power(&plan)?;
        let plan = checked.plan().clone();
        let duties: BTreeMap<_, _> = plan.duties.iter().map(|d| (d.train, *d)).collect();
        let mut chains: BTreeMap<_, Vec<_>> = plan
            .fleet
            .iter()
            .map(|u| (u.locomotive, Vec::new()))
            .collect();
        for assignment in &plan.assignments {
            for used in &assignment.units {
                chains
                    .get_mut(&used.locomotive)
                    .expect("checked assignment names a fleet unit")
                    .push(duties[&assignment.train]);
            }
        }
        for chain in chains.values_mut() {
            chain.sort_unstable_by_key(|d| (d.occupied.start, d.train));
        }
        Ok(Self { plan, chains })
    }

    pub fn plan(&self) -> &PowerPlan {
        &self.plan
    }

    /// Earliest departure at or after the request, preserving occupied duration
    /// and turnaround. This query reserves nothing. Explicit assignments keep
    /// their ordered identities and powered flags; automatic selection uses
    /// longest preceding idle time and then locomotive identity.
    ///
    /// `None` means no complete complement fits the remaining representable
    /// timeline. Invalid requests, including an overflowing requested release,
    /// are errors. A later traffic delay requires a fresh query or `reserve`.
    pub fn earliest(
        &self,
        duty: &PowerDuty,
        assignment: Option<&PowerAssignment>,
    ) -> Result<Option<Tick>, PowerFault> {
        self.validate_request(duty, assignment)?;
        let mut windows = self.windows(duty, assignment);
        windows.sort_unstable_by_key(|w| (w.first, w.locomotive));
        let mut active = BTreeMap::new();
        let mut endings = BTreeSet::new();
        let mut index = 0;
        while index < windows.len() {
            let at = windows[index].first;
            while let Some(&(last, locomotive)) = endings.first() {
                if last >= at {
                    break;
                }
                endings.remove(&(last, locomotive));
                active.remove(&locomotive);
            }
            while index < windows.len() && windows[index].first == at {
                let window = windows[index];
                active.insert(window.locomotive, window);
                endings.insert((window.last, window.locomotive));
                index += 1;
            }
            if active.len() >= duty.locomotives as usize {
                let chosen = Self::select(duty, assignment, active.values().copied())?;
                let mut shifted = *duty;
                let end = i128::from(at.get()) + i128::from(duty.occupied.end.get())
                    - i128::from(duty.occupied.start.get());
                shifted.occupied.start = at;
                shifted.occupied.end = Tick::new(
                    i64::try_from(end).map_err(|_| PowerFault::TimeOverflow(duty.train))?,
                );
                // The producer does not certify its own window calculation.
                check_power(&self.extended(shifted, chosen))?;
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// Reserve a complete complement at these exact final times. No partial
    /// assignment survives a shortage or a failed independent full-plan check.
    /// Automatic shortage is reported as `Count` with the feasible unit count.
    pub fn reserve(
        &mut self,
        duty: PowerDuty,
        assignment: Option<&PowerAssignment>,
    ) -> Result<PowerAssignment, PowerFault> {
        self.validate_request(&duty, assignment)?;
        let chosen = match assignment {
            Some(assignment) => assignment.clone(),
            None => Self::select(
                &duty,
                None,
                self.windows(&duty, None)
                    .into_iter()
                    .filter(|w| w.first == duty.occupied.start),
            )?,
        };
        let admitted = Self::new(self.extended(duty, chosen.clone()))?;
        *self = admitted;
        Ok(chosen)
    }

    fn extended(&self, duty: PowerDuty, assignment: PowerAssignment) -> PowerPlan {
        let mut plan = self.plan.clone();
        plan.duties.push(duty);
        plan.assignments.push(assignment);
        plan
    }

    fn validate_request(
        &self,
        duty: &PowerDuty,
        assignment: Option<&PowerAssignment>,
    ) -> Result<(), PowerFault> {
        validate_power_inputs(&[], &[*duty])?;
        if self
            .plan
            .duties
            .binary_search_by_key(&duty.train, |d| d.train)
            .is_ok()
        {
            return Err(PowerFault::DuplicateDuty(duty.train));
        }
        let Some(assignment) = assignment else {
            return Ok(());
        };
        if assignment.train != duty.train {
            return Err(PowerFault::UnknownDuty(assignment.train));
        }
        if assignment.units.len() != duty.locomotives as usize {
            return Err(PowerFault::Count {
                train: duty.train,
                required: duty.locomotives,
                assigned: assignment.units.len(),
            });
        }
        let powered = assignment.units.iter().filter(|u| u.powered).count() as u32;
        if powered != duty.powered {
            return Err(PowerFault::PoweredCount {
                train: duty.train,
                required: duty.powered,
                assigned: powered,
            });
        }
        let mut seen = BTreeSet::new();
        for used in &assignment.units {
            let locomotive = used.locomotive;
            let index = self
                .plan
                .fleet
                .binary_search_by_key(&locomotive, |u| u.locomotive)
                .map_err(|_| PowerFault::UnknownUnit {
                    train: duty.train,
                    locomotive,
                })?;
            if !seen.insert(locomotive) {
                return Err(PowerFault::DuplicateUse {
                    train: duty.train,
                    locomotive,
                });
            }
            let unit = &self.plan.fleet[index];
            if !unit.serviceable {
                return Err(PowerFault::Unserviceable {
                    train: duty.train,
                    locomotive,
                });
            }
            if unit.carrier != duty.carrier {
                return Err(PowerFault::WrongCarrier {
                    train: duty.train,
                    locomotive,
                    expected: duty.carrier,
                    actual: unit.carrier,
                });
            }
        }
        Ok(())
    }

    fn windows(&self, duty: &PowerDuty, assignment: Option<&PowerAssignment>) -> Vec<PowerWindow> {
        let named: Option<BTreeSet<_>> =
            assignment.map(|a| a.units.iter().map(|u| u.locomotive).collect());
        let duration = i128::from(duty.occupied.end.get()) - i128::from(duty.occupied.start.get())
            + i128::from(duty.turnaround.get());
        let mut windows = Vec::new();
        for unit in &self.plan.fleet {
            if !unit.serviceable
                || unit.carrier != duty.carrier
                || named
                    .as_ref()
                    .is_some_and(|ids| !ids.contains(&unit.locomotive))
            {
                continue;
            }
            let mut at = unit.at;
            let mut available = unit.available_at;
            let chain = &self.chains[&unit.locomotive];
            for next in chain.iter().map(Some).chain(std::iter::once(None)) {
                if at == duty.from && next.is_none_or(|next| next.from == duty.to) {
                    let first = available.max(duty.occupied.start);
                    let last = i128::from(next.map_or(i64::MAX, |next| next.occupied.start.get()))
                        - duration;
                    if i128::from(first.get()) <= last {
                        windows.push(PowerWindow {
                            locomotive: unit.locomotive,
                            first,
                            // `first` is representable and <= last; subtracting
                            // a positive duration also bounds last above.
                            last: Tick::new(last as i64),
                            idle_since: available,
                        });
                    }
                }
                if let Some(next) = next {
                    at = next.to;
                    available = next
                        .occupied
                        .end
                        .checked_add(next.turnaround)
                        .expect("existing duty release was independently checked");
                }
            }
        }
        windows
    }

    fn select(
        duty: &PowerDuty,
        assignment: Option<&PowerAssignment>,
        windows: impl Iterator<Item = PowerWindow>,
    ) -> Result<PowerAssignment, PowerFault> {
        let mut candidates: Vec<_> = windows.collect();
        if candidates.len() < duty.locomotives as usize {
            return Err(PowerFault::Count {
                train: duty.train,
                required: duty.locomotives,
                assigned: candidates.len(),
            });
        }
        if let Some(assignment) = assignment {
            return Ok(assignment.clone());
        }
        candidates.sort_unstable_by_key(|w| (w.idle_since, w.locomotive));
        Ok(PowerAssignment {
            train: duty.train,
            units: candidates
                .into_iter()
                .take(duty.locomotives as usize)
                .enumerate()
                .map(|(index, w)| PowerUse {
                    locomotive: w.locomotive,
                    powered: index < duty.powered as usize,
                })
                .collect(),
        })
    }
}
