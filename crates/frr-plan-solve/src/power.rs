//! Deterministic longest-idle allocation of a finite locomotive pool.
//!
//! Requests keep their supplied departure times and physical endpoints. A
//! shortage holds that duty without spending any units. This policy does not
//! globally optimize starts, reposition locomotives, or establish power ratings.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::key::EntityKey;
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
