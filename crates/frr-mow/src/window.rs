//! The simulation kernel supplies one clearance observation at its grant
//! frontier. A request reserves no physical resource on its own.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GangRequirement {
    pub crafts: Vec<(u16, u8)>,
    pub equipment: Vec<u16>,
    pub qualification: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkPrerequisite {
    Window(WindowId),
    Material { row: MaterialRowId, qty: Qty },
    Inspection(InspectionId),
    Approval(EvidenceRef),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkWindow {
    pub id: WindowId,
    pub scope: WorkScopeRef,
    pub network_version: TwinVersionRef,
    pub affected_spans: Vec<SpanRef>,
    pub requested: TickInterval,
    pub minimum_work_ms: i64,
    pub setup_ms: i64,
    pub release_ms: i64,
    pub gang: GangRequirement,
    pub prerequisites: Vec<WorkPrerequisite>,
    pub diversion: Option<ServiceScenarioRef>,
}

fn distinct<T: PartialEq>(items: &[T]) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(i, v)| !items[..i].contains(v))
}

impl WorkWindow {
    pub fn validate(&self) -> Result<()> {
        use MowRefusal::InvalidSchedule;
        validate_spans(&self.affected_spans)?;
        let gang = &self.gang;
        if self.minimum_work_ms <= 0
            || self.setup_ms < 0
            || self.release_ms < 0
            || !self.fits(self.requested.start, self.setup_ms)
            || gang.crafts.is_empty()
            || gang
                .crafts
                .iter()
                .enumerate()
                .any(|(i, &(code, n))| n == 0 || gang.crafts[..i].iter().any(|x| x.0 == code))
            || !distinct(&gang.equipment)
            || !distinct(&gang.qualification)
            || !distinct(&self.prerequisites)
            || self.prerequisites.iter().any(|p| match p {
                WorkPrerequisite::Window(w) => *w == self.id || !w.valid(),
                WorkPrerequisite::Material { qty, .. } => qty.amount <= 0,
                _ => false,
            })
            || !self.id.valid()
        {
            return Err(InvalidSchedule);
        }
        Ok(())
    }

    fn fits(&self, at: Tick, setup: i64) -> bool {
        at >= self.requested.start
            && i128::from(at.get())
                + i128::from(setup)
                + i128::from(self.minimum_work_ms)
                + i128::from(self.release_ms)
                <= i128::from(self.requested.end.get())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkDisposition {
    Completed(Vec<CompletedWorkId>),
    Partial(Vec<CompletedWorkId>),
    ZeroScope,
    Abandoned { cause: WorkCause },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkCause {
    PossessionRevoked,
    Overrun,
    Weather,
    EquipmentFailure,
    MaterialShort,
    Other(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowState {
    Proposed,
    Granted { possession: SimPossessionRef },
    Working { possession: SimPossessionRef },
    Released { disposition: WorkDisposition },
    Infeasible { witness: ScheduleConflictRef },
}

impl WindowState {
    pub fn protection(&self) -> Option<SimPossessionRef> {
        match self {
            Self::Granted { possession } | Self::Working { possession } => Some(*possession),
            _ => None,
        }
    }

    pub fn permits(&self, next: &Self) -> bool {
        use WindowState::*;
        match (self, next) {
            (Proposed, Granted { .. } | Infeasible { .. })
            | (Granted { .. }, Proposed | Infeasible { .. })
            | (Working { .. }, Released { .. }) => true,
            (Granted { possession: a }, Working { possession: b }) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaintenanceProgram {
    pub id: MaintenanceProgramRef,
    pub jobs: Vec<WorkScopeRef>,
    pub windows: Vec<WindowId>,
    /// Predecessor first.
    pub dependencies: Vec<(WindowId, WindowId)>,
    pub basis: ProgramBasis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramBasis {
    Planner { level: u8 },
    Obligation(ObligationRef),
    Renewal(RenewalNeedId),
}

impl MaintenanceProgram {
    /// Pin the program's edges in the proposed windows themselves. A later
    /// attempt to grant one window cannot discard a program dependency.
    pub fn validate(&self, proposals: &[WorkWindow]) -> Result<()> {
        let invalid = MowRefusal::InvalidSchedule;
        if self.windows.is_empty()
            || self.jobs.is_empty()
            || !distinct(&self.windows)
            || !distinct(&self.jobs)
            || !distinct(&self.dependencies)
            || self.windows.len() != proposals.len()
            || matches!(self.basis,ProgramBasis::Planner{level} if !(1..=4).contains(&level))
        {
            return Err(invalid);
        }
        let mut jobs = BTreeSet::new();
        let mut edges = BTreeSet::new();
        for (w, &id) in proposals.iter().zip(&self.windows) {
            w.validate()?;
            if id != w.id {
                return Err(invalid);
            }
            jobs.insert(w.scope);
            for req in &w.prerequisites {
                if let WorkPrerequisite::Window(p) = req {
                    if !self.windows.contains(p) {
                        return Err(invalid);
                    }
                    edges.insert((*p, w.id));
                }
            }
        }
        if jobs != self.jobs.iter().copied().collect()
            || edges != self.dependencies.iter().copied().collect()
        {
            return Err(invalid);
        }
        let mut remaining = self.windows.iter().copied().collect::<BTreeSet<_>>();
        while !remaining.is_empty() {
            let mut available = remaining.clone();
            for &(_, target) in &edges {
                available.remove(&target);
            }
            if available.is_empty() {
                return Err(invalid);
            }
            remaining.retain(|v| !available.contains(v));
            edges.retain(|(source, _)| !available.contains(source));
        }
        Ok(())
    }
}

/// Train Sheet must supply actual observations for this exact proposal and
/// grant event. These are simulation facts, never a desk command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantObservation {
    pub possession: SimPossessionRef,
    pub at: EventKey,
    pub proposal: ContentHash,
    pub protection: EvidenceRef,
    pub occupants: Vec<EntityKey>,
    pub approach_locks: Vec<EntityKey>,
    /// Availability verified at the frontier, including craft qualifications.
    pub assigned: GangRequirement,
    pub met: Vec<WorkPrerequisite>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Grant(GrantObservation),
    Infeasible(ScheduleConflictRef),
    Revoke {
        possession: SimPossessionRef,
        conflict: Option<ScheduleConflictRef>,
    },
    Start(SimPossessionRef),
    Release {
        possession: SimPossessionRef,
        disposition: WorkDisposition,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowTransition {
    pub window: WindowId,
    pub at: EventKey,
    pub state: WindowState,
    pub grant: Option<GrantObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    pub window: WorkWindow,
    pub state: WindowState,
    pub since: Tick,
    pub last_work: Option<Tick>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Possessions {
    pub(crate) frontier: Option<EventKey>,
    pub(crate) records: BTreeMap<WindowId, Record>,
    used: BTreeSet<SimPossessionRef>,
    log: Vec<WindowTransition>,
    pub(crate) facts: WorkLedger,
}

impl Possessions {
    pub fn transitions(&self) -> &[WindowTransition] {
        &self.log
    }
    pub fn state(&self, id: WindowId) -> Option<&WindowState> {
        self.records.get(&id).map(|r| &r.state)
    }
    pub fn window(&self, id: WindowId) -> Option<&WorkWindow> {
        self.records.get(&id).map(|r| &r.window)
    }
    pub fn ledger(&self) -> &WorkLedger {
        &self.facts
    }

    pub(crate) fn forward(&self, at: EventKey) -> Result<()> {
        if self.frontier.is_some_and(|p| p >= at) {
            return Err(MowRefusal::NonForward);
        }
        Ok(())
    }

    pub fn propose(&mut self, at: EventKey, window: WorkWindow) -> Result<()> {
        self.forward(at)?;
        window.validate()?;
        let id = window.id;
        if self.records.contains_key(&id) {
            return Err(MowRefusal::DuplicateIdentity);
        }
        if at.t > window.requested.start {
            return Err(MowRefusal::InvalidSchedule);
        }
        self.log.push(WindowTransition {
            window: id,
            at,
            state: WindowState::Proposed,
            grant: None,
        });
        self.records.insert(
            id,
            Record {
                window,
                state: WindowState::Proposed,
                since: at.t,
                last_work: None,
            },
        );
        self.frontier = Some(at);
        Ok(())
    }

    fn can_grant(&self, w: &WorkWindow, at: EventKey, g: &GrantObservation) -> Result<()> {
        use MowRefusal::*;
        if self.used.contains(&g.possession) {
            return Err(DuplicateIdentity);
        }
        if g.at != at
            || g.proposal != w.digest()
            || !g.occupants.is_empty()
            || !g.approach_locks.is_empty()
        {
            return Err(NoClearance);
        }
        if !w.fits(at.t, w.setup_ms) {
            return Err(InvalidSchedule);
        }
        if g.assigned != w.gang
            || g.met != w.prerequisites
            || g.met.iter().any(|p| match p {
                WorkPrerequisite::Window(predecessor) => !matches!(
                    self.state(*predecessor),
                    Some(WindowState::Released {
                        disposition: WorkDisposition::Completed(_)
                    })
                ),
                _ => false,
            })
        {
            return Err(MissingPrerequisite);
        }
        for record in self
            .records
            .values()
            .filter(|r| r.state.protection().is_some())
        {
            if record.window.network_version != w.network_version {
                return Err(WrongMapping);
            }
            for &held in &record.window.affected_spans {
                for &requested in &w.affected_spans {
                    if protected_overlap(held, requested)? {
                        return Err(OverlappingPossession);
                    }
                }
            }
        }
        Ok(())
    }

    /// No scheduled-end timer revokes a working possession. Even if an
    /// overrun makes the next proposal infeasible, only release can lift it.
    pub fn commit(&mut self, id: WindowId, at: EventKey, change: Change) -> Result<()> {
        use MowRefusal::*;
        self.forward(at)?;
        let old = self.records.get(&id).ok_or(UnknownWindow)?;
        let owns = |p| {
            if old.state.protection() == Some(p) {
                Ok(())
            } else {
                Err(NoPossession { window: id })
            }
        };
        let mut grant = None;
        let state = match change {
            Change::Grant(observation) => {
                self.can_grant(&old.window, at, &observation)?;
                let possession = observation.possession;
                grant = Some(observation);
                WindowState::Granted { possession }
            }
            Change::Infeasible(witness) => {
                if !matches!(old.state, WindowState::Proposed) {
                    return Err(InvalidTransition);
                }
                WindowState::Infeasible { witness }
            }
            Change::Revoke {
                possession,
                conflict,
            } => {
                owns(possession)?;
                conflict.map_or(WindowState::Proposed, |witness| WindowState::Infeasible {
                    witness,
                })
            }
            Change::Start(possession) => {
                owns(possession)?;
                if i128::from(at.t.get()) - i128::from(old.since.get())
                    < i128::from(old.window.setup_ms)
                    || !old.window.fits(at.t, 0)
                {
                    return Err(InvalidSchedule);
                }
                WindowState::Working { possession }
            }
            Change::Release {
                possession,
                disposition,
            } => {
                owns(possession)?;
                if !matches!(old.state, WindowState::Working { .. }) {
                    return Err(InvalidTransition);
                }
                if i128::from(at.t.get()) - i128::from(old.last_work.unwrap_or(old.since).get())
                    < i128::from(old.window.release_ms)
                {
                    return Err(InvalidSchedule);
                }
                self.facts.check_disposition(&old.window, &disposition)?;
                WindowState::Released { disposition }
            }
        };
        if !old.state.permits(&state) {
            return Err(InvalidTransition);
        }
        if let Some(obs) = &grant {
            self.used.insert(obs.possession);
        }
        let record = self.records.get_mut(&id).expect("same window");
        record.state = state.clone();
        record.since = at.t;
        self.log.push(WindowTransition {
            window: id,
            at,
            state,
            grant,
        });
        self.frontier = Some(at);
        Ok(())
    }

    pub(crate) fn working(
        &self,
        window: WindowId,
        proof: SimPossessionRef,
        at: EventKey,
    ) -> Result<&Record> {
        let current = self
            .records
            .get(&window)
            .filter(|r| {
                if cfg!(feature = "mut-po-mow-3") && matches!(r.state, WindowState::Proposed) {
                    eprintln!("MUTANT_ACTIVATED: mut-po-mow-3 (allow work on a mere proposal)");
                    return true;
                }
                matches!(r.state,WindowState::Working{possession} if possession==proof)
            })
            .ok_or(MowRefusal::NoPossession { window })?;
        self.forward(at)?;
        Ok(current)
    }
}
