//! Identity-bearing locomotive allocation over a frozen physical timetable.
//!
//! A unit must be serviceable, in the operating carrier's pool, and present at
//! the departure anchor after its previous rear clearance and turnaround.
//! No positioning movement, fuel sufficiency, tonnage rating or crew eligibility
//! is inferred here. Those remain independent admission inputs.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{DurationMs, Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_net_schema::AnchorId;

/// The supplied initial state of one physical locomotive. Carrier identifies
/// its operating pool, not ownership. Availability includes any initial work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerUnit {
    pub locomotive: EntityKey,
    pub carrier: RailroadId,
    pub at: AnchorId,
    pub available_at: Tick,
    pub serviceable: bool,
    pub mass: Kg,
    pub length: Mm,
}

/// One fixed train duty, including the entire occupied time of its power.
/// The final rear clearance ends occupation; turnaround then delays reuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerDuty {
    pub train: EntityKey,
    pub carrier: RailroadId,
    pub from: AnchorId,
    pub to: AnchorId,
    pub occupied: TickInterval,
    pub locomotives: u32,
    pub powered: u32,
    pub turnaround: DurationMs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerUse {
    pub locomotive: EntityKey,
    /// An isolated unit still occupies space and contributes mass.
    pub powered: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerAssignment {
    pub train: EntityKey,
    /// Physical order of the leading locomotive complement. Unlike the outer
    /// input tables, reordering this list changes the allocation's identity.
    pub units: Vec<PowerUse>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PowerPlan {
    pub fleet: Vec<PowerUnit>,
    pub duties: Vec<PowerDuty>,
    pub assignments: Vec<PowerAssignment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerTotals {
    pub locomotives: u32,
    pub powered: u32,
    pub mass: Kg,
    pub length: Mm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerEntityKind {
    Train,
    Locomotive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowerFault {
    Registry,
    WrongKind {
        entity: EntityKey,
        expected: PowerEntityKind,
    },
    DuplicateUnit(EntityKey),
    InvalidUnit(EntityKey),
    DuplicateDuty(EntityKey),
    InvalidDuty(EntityKey),
    TimeOverflow(EntityKey),
    DuplicateAssignment(EntityKey),
    UnknownDuty(EntityKey),
    MissingAssignment(EntityKey),
    UnknownUnit {
        train: EntityKey,
        locomotive: EntityKey,
    },
    DuplicateUse {
        train: EntityKey,
        locomotive: EntityKey,
    },
    Count {
        train: EntityKey,
        required: u32,
        assigned: usize,
    },
    PoweredCount {
        train: EntityKey,
        required: u32,
        assigned: u32,
    },
    Unserviceable {
        train: EntityKey,
        locomotive: EntityKey,
    },
    WrongCarrier {
        train: EntityKey,
        locomotive: EntityKey,
        expected: RailroadId,
        actual: RailroadId,
    },
    WrongLocation {
        train: EntityKey,
        locomotive: EntityKey,
        expected: AnchorId,
        actual: AnchorId,
        previous: Option<EntityKey>,
    },
    Unavailable {
        train: EntityKey,
        locomotive: EntityKey,
        available_at: Tick,
        requested_at: Tick,
        previous: Option<EntityKey>,
    },
    TotalsOverflow(EntityKey),
}

impl std::fmt::Display for PowerFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "locomotive allocation: {self:?}")
    }
}
impl std::error::Error for PowerFault {}

/// Retains the exact admitted fleet and duties for replay entry checks.
/// Outer tables are canonicalized; the locomotive order within a train is kept.
#[derive(Clone, Debug)]
pub struct CheckedPower {
    plan: PowerPlan,
    digest: ContentHash,
    units: BTreeMap<EntityKey, usize>,
    duties: BTreeMap<EntityKey, usize>,
    assignments: BTreeMap<EntityKey, usize>,
    totals: BTreeMap<EntityKey, PowerTotals>,
    predecessors: BTreeMap<(EntityKey, EntityKey), EntityKey>,
}

impl CheckedPower {
    pub fn digest(&self) -> ContentHash {
        self.digest
    }

    pub fn plan(&self) -> &PowerPlan {
        &self.plan
    }

    pub fn fleet(&self) -> impl ExactSizeIterator<Item = &PowerUnit> {
        self.plan.fleet.iter()
    }

    pub fn unit(&self, locomotive: EntityKey) -> Option<&PowerUnit> {
        self.units.get(&locomotive).map(|&i| &self.plan.fleet[i])
    }

    pub fn duty(&self, train: EntityKey) -> Option<&PowerDuty> {
        self.duties.get(&train).map(|&i| &self.plan.duties[i])
    }

    pub fn assignment(&self, train: EntityKey) -> Option<&PowerAssignment> {
        self.assignments
            .get(&train)
            .map(|&i| &self.plan.assignments[i])
    }

    pub fn totals(&self, train: EntityKey) -> Option<PowerTotals> {
        self.totals.get(&train).copied()
    }

    /// The preceding admitted duty of this same unit, if it has one.
    /// Actual replay must still verify that preceding duty has released it.
    pub fn predecessor(&self, train: EntityKey, locomotive: EntityKey) -> Option<EntityKey> {
        self.predecessors.get(&(train, locomotive)).copied()
    }
}

fn require_kind(
    registry: &EntityKindRegistry,
    entity: EntityKey,
    expected: PowerEntityKind,
) -> Result<(), PowerFault> {
    let name = match expected {
        PowerEntityKind::Train => "Train",
        PowerEntityKind::Locomotive => "Locomotive",
    };
    if registry
        .record(entity.kind().code())
        .is_some_and(|r| r.name == name)
    {
        Ok(())
    } else {
        Err(PowerFault::WrongKind { entity, expected })
    }
}

/// Validate the frozen fleet and duty requests without making an allocation.
/// A producer uses this before choosing units; unfilled duties remain explicit.
pub fn validate_power_inputs(fleet: &[PowerUnit], duties: &[PowerDuty]) -> Result<(), PowerFault> {
    let registry = EntityKindRegistry::built_in().map_err(|_| PowerFault::Registry)?;
    let mut fleet: Vec<_> = fleet.iter().collect();
    fleet.sort_unstable_by_key(|u| u.locomotive);
    if let Some(pair) = fleet
        .windows(2)
        .find(|p| p[0].locomotive == p[1].locomotive)
    {
        return Err(PowerFault::DuplicateUnit(pair[0].locomotive));
    }
    for unit in fleet {
        require_kind(registry, unit.locomotive, PowerEntityKind::Locomotive)?;
        if unit.mass == Kg::ZERO || unit.length == Mm::ZERO {
            return Err(PowerFault::InvalidUnit(unit.locomotive));
        }
    }
    let mut duties: Vec<_> = duties.iter().collect();
    duties.sort_unstable_by_key(|d| d.train);
    if let Some(pair) = duties.windows(2).find(|p| p[0].train == p[1].train) {
        return Err(PowerFault::DuplicateDuty(pair[0].train));
    }
    for duty in duties {
        require_kind(registry, duty.train, PowerEntityKind::Train)?;
        if duty.occupied.start >= duty.occupied.end
            || duty.locomotives == 0
            || duty.powered == 0
            || duty.powered > duty.locomotives
        {
            return Err(PowerFault::InvalidDuty(duty.train));
        }
        duty.occupied
            .end
            .checked_add(duty.turnaround)
            .map_err(|_| PowerFault::TimeOverflow(duty.train))?;
    }
    Ok(())
}

/// Independently check the entire allocation, including initial availability
/// and the union of all duties. Missing moves between anchors never teleport
/// a unit; a later duty at the same anchor may start exactly at availability.
pub fn check_power(input: &PowerPlan) -> Result<CheckedPower, PowerFault> {
    validate_power_inputs(&input.fleet, &input.duties)?;
    let mut plan = input.clone();
    plan.fleet.sort_unstable_by_key(|u| u.locomotive);
    plan.duties.sort_unstable_by_key(|d| d.train);
    plan.assignments.sort_unstable_by_key(|a| a.train);
    let units: BTreeMap<_, _> = plan
        .fleet
        .iter()
        .enumerate()
        .map(|(i, u)| (u.locomotive, i))
        .collect();
    let duties: BTreeMap<_, _> = plan
        .duties
        .iter()
        .enumerate()
        .map(|(i, d)| (d.train, i))
        .collect();
    let mut assignments = BTreeMap::new();
    for (index, assignment) in plan.assignments.iter().enumerate() {
        if assignments.insert(assignment.train, index).is_some() {
            return Err(PowerFault::DuplicateAssignment(assignment.train));
        }
        if !duties.contains_key(&assignment.train) {
            return Err(PowerFault::UnknownDuty(assignment.train));
        }
    }
    for duty in &plan.duties {
        if !assignments.contains_key(&duty.train) {
            return Err(PowerFault::MissingAssignment(duty.train));
        }
    }

    // State is local to this check. A failure cannot partly reserve a caller's
    // fleet. Chronological order catches both overlap and impossible reuse.
    let mut locations: BTreeMap<_, _> = plan
        .fleet
        .iter()
        .map(|u| (u.locomotive, (u.at, u.available_at, None)))
        .collect();
    let mut order: Vec<_> = plan.duties.iter().collect();
    order.sort_unstable_by_key(|d| (d.occupied.start, d.train));
    let mut totals = BTreeMap::new();
    let mut predecessors = BTreeMap::new();
    for duty in order {
        let assignment = &plan.assignments[assignments[&duty.train]];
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
        let mut assigned = BTreeSet::new();
        let mut mass = Kg::ZERO;
        let mut length = Mm::ZERO;
        for used in &assignment.units {
            let locomotive = used.locomotive;
            let Some(&index) = units.get(&locomotive) else {
                return Err(PowerFault::UnknownUnit {
                    train: duty.train,
                    locomotive,
                });
            };
            if !assigned.insert(locomotive) {
                return Err(PowerFault::DuplicateUse {
                    train: duty.train,
                    locomotive,
                });
            }
            let unit = &plan.fleet[index];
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
            let (at, available_at, previous) = locations[&locomotive];
            // Time wins over location for a still-occupied unit: the location
            // names its eventual release anchor, not a premature physical move.
            if available_at > duty.occupied.start {
                return Err(PowerFault::Unavailable {
                    train: duty.train,
                    locomotive,
                    available_at,
                    requested_at: duty.occupied.start,
                    previous,
                });
            }
            if at != duty.from {
                return Err(PowerFault::WrongLocation {
                    train: duty.train,
                    locomotive,
                    expected: duty.from,
                    actual: at,
                    previous,
                });
            }
            if let Some(previous) = previous {
                predecessors.insert((duty.train, locomotive), previous);
            }
            mass = mass
                .checked_add(unit.mass)
                .map_err(|_| PowerFault::TotalsOverflow(duty.train))?;
            length = length
                .checked_add(unit.length)
                .map_err(|_| PowerFault::TotalsOverflow(duty.train))?;
        }
        let next = duty
            .occupied
            .end
            .checked_add(duty.turnaround)
            .map_err(|_| PowerFault::TimeOverflow(duty.train))?;
        for used in &assignment.units {
            locations.insert(used.locomotive, (duty.to, next, Some(duty.train)));
        }
        totals.insert(
            duty.train,
            PowerTotals {
                locomotives: duty.locomotives,
                powered,
                mass,
                length,
            },
        );
    }
    let digest = digest(&plan);
    Ok(CheckedPower {
        plan,
        digest,
        units,
        duties,
        assignments,
        totals,
        predecessors,
    })
}

fn digest(plan: &PowerPlan) -> ContentHash {
    let mut bytes = b"frr-plan/power-allocation/v1\0".to_vec();
    bytes.extend((plan.fleet.len() as u64).to_be_bytes());
    for unit in &plan.fleet {
        bytes.extend(unit.locomotive.to_bytes());
        bytes.extend(unit.carrier.to_bytes());
        bytes.extend(unit.at.to_bytes());
        bytes.extend(unit.available_at.to_bytes());
        bytes.push(u8::from(unit.serviceable));
        bytes.extend(unit.mass.get().to_be_bytes());
        bytes.extend(unit.length.get().to_be_bytes());
    }
    bytes.extend((plan.duties.len() as u64).to_be_bytes());
    for duty in &plan.duties {
        bytes.extend(duty.train.to_bytes());
        bytes.extend(duty.carrier.to_bytes());
        bytes.extend(duty.from.to_bytes());
        bytes.extend(duty.to.to_bytes());
        bytes.extend(duty.occupied.start.to_bytes());
        bytes.extend(duty.occupied.end.to_bytes());
        bytes.extend(duty.locomotives.to_be_bytes());
        bytes.extend(duty.powered.to_be_bytes());
        bytes.extend(duty.turnaround.get().to_be_bytes());
    }
    bytes.extend((plan.assignments.len() as u64).to_be_bytes());
    for assignment in &plan.assignments {
        bytes.extend(assignment.train.to_bytes());
        bytes.extend((assignment.units.len() as u64).to_be_bytes());
        for unit in &assignment.units {
            bytes.extend(unit.locomotive.to_bytes());
            bytes.push(u8::from(unit.powered));
        }
    }
    ContentHash::hash(&bytes)
}
