//! Constructive local service at cut granularity (§17.6).
//!
//! A witness describes the work requested. The rule view supplies the actual
//! arriving order, layout, authorities and work rates independently. Positions
//! in a formation are head to tail. On a standing track they are A to B.
//! Steps are zero based. Uncouple's `after` counts vehicles before the split.
use super::*;
use frr_core::{refusal::RefusalCode, service::ServiceSymbol};
use std::collections::{BTreeMap, BTreeSet};

mod steps;
#[cfg(test)]
mod tests;

/// Switch numbers are scoped to the current yard layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SwitchRef(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalWorkPlan {
    pub id: LocalWorkPlanId,
    pub job: JobId,
    pub service: ServiceSymbol,
    pub witness: ManeuverWitness,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManeuverWitness {
    pub start: Formation,
    pub steps: Vec<ManeuverStep>,
    pub end: Formation,
    pub reservations: Vec<(TrackId, Tick, Tick)>,
    pub work: ManeuverWork,
    pub cut: EventKey,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formation {
    pub order: Vec<EntityKey>,
    pub on: TrackId,
    pub head_toward: TrackEnd,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManeuverStep {
    Move {
        path: Vec<PathElem>,
        mode: MoveMode,
        enter: TrackEnd,
        clear: ClearPoint,
    },
    Couple {
        target: CutId,
        at: TrackEnd,
    },
    Uncouple {
        after: u16,
        leave_on: TrackId,
    },
    Runaround {
        via: TrackId,
        cut_mm: u64,
    },
    Spot {
        cars: Vec<EntityKey>,
        track: TrackId,
    },
    Pull {
        cars: Vec<EntityKey>,
        track: TrackId,
    },
    Secure {
        cut: CutId,
    },
    Release {
        cut: CutId,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathElem {
    Track(TrackId),
    Lead(LeadId),
    Switch(SwitchRef),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveMode {
    Pull,
    Shove { protection: u16 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearPoint {
    pub track: TrackId,
    pub foul_mm: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManeuverWork {
    pub moves: u16,
    pub engine_ms: Tick,
    pub crew_ms: Vec<(u16, Tick)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManeuverRefusal {
    LocomotiveWrongSide { step: u16 },
    RunaroundTooShort { step: u16, short_mm: u64 },
    NoEscape { step: u16 },
    Unreserved { step: u16, track: TrackId },
    Fouls { step: u16 },
}

impl ManeuverRefusal {
    pub const fn step(self) -> u16 {
        match self {
            Self::LocomotiveWrongSide { step }
            | Self::RunaroundTooShort { step, .. }
            | Self::NoEscape { step }
            | Self::Unreserved { step, .. }
            | Self::Fouls { step } => step,
        }
    }
}

/// The proposal validator owns actor disclosure. A truth failure is private.
pub fn proposal_refusal() -> RefusalCode {
    RefusalCode::from_registered(413).expect("registered local work proposal refusal")
}
/// For the truth adapter only. No actuation code reaches the actor.
pub fn actuation_refusal() -> RefusalCode {
    RefusalCode::from_registered(734).expect("registered local work actuation refusal")
}

/// Physical extensions for industrial sidings outside the yard's own spec.
/// Only the listed ends have an exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Siding {
    pub clear_mm: u64,
    pub access: Vec<(TrackEnd, LeadId)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub foul_mm: u64,
    /// Actual and required tangent, in millimetres, if a carrier rule applies.
    pub tangent: Option<(u64, u64)>,
    pub coupling_prohibited: bool,
}

/// A directed alignment. The path includes both endpoint tracks and the
/// exact ordered switches and leads connecting them. No inferred reverse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alignment {
    pub path: Vec<PathElem>,
    pub exit: TrackEnd,
    pub enter: TrackEnd,
}

/// A certified parallel connection joining both ends of a standing cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bypass {
    pub lead: LeadId,
    pub switches: Vec<SwitchRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Authority {
    pub from: Tick,
    pub to: Tick,
    pub grant: Option<GrantId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operation {
    Move,
    Couple,
    Uncouple,
    Runaround,
    Spot,
    Pull,
    Secure,
    Release,
}

/// Independently supplied service rates. Spot and pull rows are per car,
/// the others per cut. Each listed craft works the full interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRate {
    pub duration: Tick,
    pub moves: u16,
    pub powered: bool,
    pub crafts: Vec<u16>,
}

/// Inputs come from the scenario and dated operating view, never the proposal.
/// A plan may request less than the view authorizes. It cannot add authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManeuverRules {
    pub cut: EventKey,
    pub depart: Tick,
    pub arriving: Formation,
    pub engines_mm: BTreeMap<EntityKey, u64>,
    pub sidings: BTreeMap<TrackId, Siding>,
    pub limits: BTreeMap<TrackId, Limits>,
    pub routes: Vec<Alignment>,
    pub runarounds: BTreeMap<(TrackId, TrackId), Bypass>,
    pub protections: BTreeSet<u16>,
    /// Exact standing cuts, in physical A-to-B order, including planned set-outs.
    pub cuts: BTreeMap<CutId, Vec<EntityKey>>,
    pub secured: BTreeSet<CutId>,
    pub authorities: BTreeMap<TrackId, Vec<Authority>>,
    pub rates: BTreeMap<Operation, WorkRate>,
    pub unavailable: BTreeSet<TrackId>,
    pub switches_out: BTreeSet<SwitchRef>,
}

impl ManeuverStep {
    fn units(&self) -> (Operation, usize) {
        match self {
            Self::Move { .. } => (Operation::Move, 1),
            Self::Couple { .. } => (Operation::Couple, 1),
            Self::Uncouple { .. } => (Operation::Uncouple, 1),
            Self::Runaround { .. } => (Operation::Runaround, 1),
            Self::Spot { cars, .. } => (Operation::Spot, cars.len()),
            Self::Pull { cars, .. } => (Operation::Pull, cars.len()),
            Self::Secure { .. } => (Operation::Secure, 1),
            Self::Release { .. } => (Operation::Release, 1),
        }
    }
}

impl ManeuverWork {
    fn charge(&mut self, rate: &WorkRate, units: usize, t: Tick) -> Option<Tick> {
        let count = u16::try_from(units).ok()?;
        let ms = rate.duration.get().checked_mul(i64::from(count))?;
        if ms <= 0 || rate.crafts.is_empty() {
            return None;
        }
        self.moves = self.moves.checked_add(rate.moves.checked_mul(count)?)?;
        if rate.powered {
            self.engine_ms = Tick::new(self.engine_ms.get().checked_add(ms)?);
        }
        let mut seen = BTreeSet::new();
        for &craft in &rate.crafts {
            if !seen.insert(craft) {
                return None;
            }
            match self.crew_ms.binary_search_by_key(&craft, |&(id, _)| id) {
                Ok(index) => {
                    let total = &mut self.crew_ms[index].1;
                    *total = Tick::new(total.get().checked_add(ms)?);
                }
                Err(index) => self.crew_ms.insert(index, (craft, Tick::new(ms))),
            }
        }
        Some(Tick::new(t.get().checked_add(ms)?))
    }
}

#[derive(Clone, Debug)]
struct Transfer {
    kind: Operation,
    track: TrackId,
    cars: Vec<EntityKey>,
}

#[derive(Clone, Debug)]
struct Progress {
    formation: Formation,
    /// When cars share the track with us, only this end is accessible.
    exit: Option<TrackEnd>,
    transfer: Option<Transfer>,
    work: ManeuverWork,
    time: Tick,
    index: usize,
    arrived: bool,
}

struct Change {
    progress: Progress,
    standing: Option<(TrackId, Vec<EntityKey>)>,
    secure: Option<(CutId, bool)>,
}

/// A cut-level cursor for both views. The operating adapter can refresh the
/// observed formation, standing order, switch status and authority before
/// each check. A failed check consumes no work and changes no inventory.
pub struct StepFacts<'a> {
    witness: &'a ManeuverWitness,
    yard: &'a YardState,
    rules: &'a ManeuverRules,
    roads: BTreeMap<TrackId, Siding>,
    grants: BTreeMap<TrackId, Option<GrantId>>,
    requested: BTreeMap<TrackId, Vec<(Tick, Tick)>>,
    standing: BTreeMap<TrackId, Vec<EntityKey>>,
    secured: BTreeSet<CutId>,
    progress: Progress,
    observed: Option<(Tick, Formation)>,
    switches_out: BTreeSet<SwitchRef>,
    unavailable: BTreeSet<TrackId>,
}

fn other(end: TrackEnd) -> TrackEnd {
    match end {
        TrackEnd::A => TrackEnd::B,
        TrackEnd::B => TrackEnd::A,
    }
}

impl<'a> StepFacts<'a> {
    pub fn new(
        witness: &'a ManeuverWitness,
        yard: &'a YardState,
        spec: &YardSpec,
        rules: &'a ManeuverRules,
    ) -> Result<Self, ManeuverRefusal> {
        let invalid = ManeuverRefusal::NoEscape { step: 0 };
        let start = &witness.start;
        if spec != yard.layout()
            || spec.id != yard.spec
            || witness.cut != rules.cut
            || rules.depart < rules.cut.t
            || start != &rules.arriving
            || rules
                .engines_mm
                .iter()
                .any(|(engine, &mm)| engine.kind().code() != 7 || mm == 0)
            || witness.steps.is_empty()
            || witness.steps.len() > usize::from(u16::MAX)
            || start.order.is_empty()
            || start.order.len() > usize::from(u16::MAX)
        {
            return Err(invalid);
        }
        let mut roads = rules.sidings.clone();
        for t in spec.tracks() {
            if roads
                .insert(
                    t.id,
                    Siding {
                        clear_mm: t.clear_mm,
                        access: t.access.clone(),
                    },
                )
                .is_some()
            {
                return Err(invalid);
            }
        }
        if !roads.contains_key(&start.on)
            || roads.values().any(|road| {
                road.clear_mm == 0
                    || road.access.is_empty()
                    || road
                        .access
                        .iter()
                        .any(|&(_, lead)| yard.lead_spec(lead).is_err())
            })
        {
            return Err(invalid);
        }

        // The actor can request only time covered by an independent grant.
        // Index the intervals once. A half-open interval may end at completion.
        let mut requested = BTreeMap::<_, Vec<_>>::new();
        for &(track, from, to) in &witness.reservations {
            if from >= to || !roads.contains_key(&track) {
                return Err(ManeuverRefusal::Unreserved { step: 0, track });
            }
            requested.entry(track).or_default().push((from, to));
        }
        for rows in requested.values_mut() {
            rows.sort_unstable();
        }

        let mut grants = BTreeMap::new();
        let mut standing = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for slot in &yard.tracks {
            if grants.insert(slot.track, slot.reserved_by).is_some() {
                return Err(invalid);
            }
            if !roads.contains_key(&slot.track) {
                // Other customers can have inventory outside this service.
                continue;
            }
            let mm = slot.cars.iter().try_fold(0_u64, |sum, car| {
                let length = *yard.admitted_mm.get(car)?;
                (car.kind().code() == 3 && length > 0 && seen.insert(*car)).then_some(())?;
                sum.checked_add(length)
            });
            if mm != Some(slot.used_mm) || slot.used_mm > roads[&slot.track].clear_mm {
                return Err(ManeuverRefusal::Fouls { step: 0 });
            }
            standing.insert(slot.track, slot.cars.clone());
        }
        if spec.tracks().any(|track| !standing.contains_key(&track.id)) {
            return Err(invalid);
        }
        for &track in rules.sidings.keys() {
            standing.entry(track).or_default();
            grants.entry(track).or_default();
        }
        let mut cars = Vec::new();
        let mut engines = BTreeSet::new();
        for &key in &start.order {
            match key.kind().code() {
                3 => cars.push(key),
                7 if engines.insert(key) && rules.engines_mm.get(&key).is_some_and(|&n| n > 0) => {
                    ()
                }
                _ => return Err(invalid),
            }
        }
        if engines.is_empty() {
            return Err(ManeuverRefusal::LocomotiveWrongSide { step: 0 });
        }
        if start.head_toward == TrackEnd::B {
            cars.reverse();
        }
        if standing.get(&start.on) != Some(&cars) {
            return Err(invalid);
        }
        standing.insert(start.on, Vec::new());
        let facts = Self {
            witness,
            yard,
            rules,
            roads,
            grants,
            requested,
            standing,
            secured: rules.secured.clone(),
            observed: None,
            unavailable: rules.unavailable.clone(),
            switches_out: rules.switches_out.clone(),
            progress: Progress {
                formation: start.clone(),
                exit: None,
                transfer: None,
                work: ManeuverWork {
                    moves: 0,
                    engine_ms: Tick::ZERO,
                    crew_ms: vec![],
                },
                time: rules.depart,
                index: 0,
                arrived: false,
            },
        };
        for cut in &facts.secured {
            let keys = rules.cuts.get(cut).ok_or(invalid)?;
            if keys.is_empty()
                || !facts
                    .standing
                    .values()
                    .any(|row| row.windows(keys.len()).any(|w| w == keys))
            {
                return Err(invalid);
            }
        }
        facts.fit(start.on, &start.order, facts.limits(start.on).foul_mm, 0)?;
        Ok(facts)
    }

    pub fn time(&self) -> Tick {
        self.progress.time
    }
    pub fn formation(&self) -> &Formation {
        &self.progress.formation
    }
    pub fn work(&self) -> &ManeuverWork {
        &self.progress.work
    }
    pub fn standing(&self, track: TrackId) -> Option<&[EntityKey]> {
        self.standing.get(&track).map(Vec::as_slice)
    }

    /// Install the truth-side observation for the next step only.
    pub fn observe(&mut self, at: Tick, formation: Formation) {
        self.observed = Some((at, formation));
    }
    pub fn close_track(&mut self, track: TrackId) {
        self.unavailable.insert(track);
    }
    pub fn disable_switch(&mut self, switch: SwitchRef) {
        self.switches_out.insert(switch);
    }
    pub fn revoke(&mut self, track: TrackId) {
        self.requested.remove(&track);
    }

    /// A changed standing order, occupation or grant invalidates the predicted
    /// use of that track. Compare standing cars only, excluding the active cut.
    pub fn observe_track(&mut self, slot: &TrackState) {
        if self.standing(slot.track) != Some(slot.cars.as_slice())
            || self.grants.get(&slot.track) != Some(&slot.reserved_by)
            || self.length(&slot.cars) != Some(slot.used_mm)
        {
            self.close_track(slot.track);
        }
    }

    /// Advance only a valid prefix. A refusal leaves the cursor retryable.
    pub fn advance(&mut self) -> Result<(), ManeuverRefusal> {
        let i = u16::try_from(self.progress.index)
            .map_err(|_| ManeuverRefusal::NoEscape { step: u16::MAX })?;
        let change = self.evaluate(i)?;
        if let Some((track, cars)) = change.standing {
            self.standing.insert(track, cars);
        }
        if let Some((id, set)) = change.secure {
            if set {
                self.secured.insert(id);
            } else {
                self.secured.remove(&id);
            }
        }
        self.progress = change.progress;
        self.observed = None;
        Ok(())
    }
}

/// Read-only recheck at the current cursor. A different witness cannot
/// inherit a prefix validated for another sequence.
pub fn check_step(
    witness: &ManeuverWitness,
    i: u16,
    truth: &StepFacts<'_>,
) -> Result<(), ManeuverRefusal> {
    if !std::ptr::eq(witness, truth.witness) && witness != truth.witness {
        return Err(ManeuverRefusal::NoEscape { step: i });
    }
    truth.evaluate(i).map(|_| ())
}

pub(super) fn replay<'a>(
    plan: &'a LocalWorkPlan,
    yard: &'a YardState,
    spec: &YardSpec,
    rules: &'a ManeuverRules,
    mut visit: impl FnMut(u16, Tick, &StepFacts<'a>) -> Result<(), ManeuverRefusal>,
) -> Result<StepFacts<'a>, ManeuverRefusal> {
    let mut cursor = StepFacts::new(&plan.witness, yard, spec, rules)?;
    for i in 0..plan.witness.steps.len() {
        let start = cursor.time();
        cursor.advance()?;
        visit(i as u16, start, &cursor)?;
    }
    Ok(cursor)
}

pub fn check(
    plan: &LocalWorkPlan,
    yard: &YardState,
    spec: &YardSpec,
    rules: &ManeuverRules,
) -> Result<ManeuverWork, ManeuverRefusal> {
    Ok(replay(plan, yard, spec, rules, |_, _, _| Ok(()))?
        .progress
        .work)
}
