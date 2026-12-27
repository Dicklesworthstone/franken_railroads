//! Dated plan checks. The same expanded stops feed search and admission.
//! The frozen calendar digest alone cannot resolve a local time or identify
//! the plan that actually issued a service.
mod execution;
mod graph;
pub use execution::*;
pub mod rights;
pub use graph::*;

use super::connections::{
    self, DatedChange, ExpansionFault, RunCalendar, RunOccurrence, WeeklyService,
};
use crate::schema::{
    AmbiguityRule, Contingency, OperatingPlanBody, PlanVersionRef, ServiceDate, ServiceKind,
    ServiceRun, ServiceSymbol, TrainService,
};
use frr_core::time::TickInterval;
use std::collections::{BTreeMap, BTreeSet};

/// A section may override the default rule or carry dated release conditions.
/// A service with explicit sections has no additional implicit section.
#[derive(Debug, Clone)]
pub struct Section {
    pub service: ServiceSymbol,
    pub section: u8,
    pub rule: AmbiguityRule,
    pub contingencies: Option<BTreeMap<ServiceDate, Contingency>>,
}

pub struct CalendarPin<'a> {
    pub calendar: RunCalendar<'a>,
    pub default_rule: AmbiguityRule,
    pub sections: &'a [Section],
    pub changes: &'a [DatedChange],
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ScheduleFault {
    DuplicateService(ServiceSymbol),
    DuplicateSection(ServiceSymbol, u8),
    UnknownService(ServiceSymbol),
    MissingReleases(ServiceSymbol),
    Expansion(ExpansionFault),
}

impl From<ExpansionFault> for ScheduleFault {
    fn from(e: ExpansionFault) -> Self {
        Self::Expansion(e)
    }
}

/// Construction is private. A solver cannot substitute hand-filled cutoff
/// rows, switch the plan digest, or add an unannounced train.
pub struct DatedRuns<'a> {
    body: &'a OperatingPlanBody,
    plan: PlanVersionRef,
    clock: &'a CalendarPin<'a>,
    horizon: TickInterval,
    services: BTreeMap<ServiceSymbol, &'a TrainService>,
    rows: Vec<RunOccurrence>,
    by_run: BTreeMap<ServiceRun, usize>,
}

impl DatedRuns<'_> {
    pub fn occurrences(&self) -> &[RunOccurrence] {
        &self.rows
    }
    pub fn plan(&self) -> PlanVersionRef {
        self.plan
    }
    pub fn occurrence(&self, run: ServiceRun) -> Option<&RunOccurrence> {
        self.by_run.get(&run).and_then(|&i| self.rows.get(i))
    }
}

fn weekly(
    s: &TrainService,
    section: u8,
    rule: AmbiguityRule,
    releases: Option<BTreeMap<ServiceDate, Contingency>>,
) -> Result<WeeklyService, ScheduleFault> {
    if matches!(s.kind, ServiceKind::Tonnage { .. }) && releases.is_none() {
        return Err(ScheduleFault::MissingReleases(s.symbol));
    }
    Ok(WeeklyService::from_schema(s, section, rule, releases)?)
}

/// Expand the exact published plan, preserving civil ambiguity, operating
/// date, an extra's section and every pickup's authored template week.
pub fn expand_runs<'a>(
    body: &'a OperatingPlanBody,
    horizon: TickInterval,
    pin: &'a CalendarPin<'a>,
) -> Result<DatedRuns<'a>, ScheduleFault> {
    let mut services = BTreeMap::new();
    for s in &body.services {
        if services.insert(s.symbol, s).is_some() {
            return Err(ScheduleFault::DuplicateService(s.symbol));
        }
        // Validate even on annulled or out-of-horizon days. A bad template
        // must not turn into a plausible empty schedule.
        for (index, row) in s.stops.iter().enumerate() {
            let stop = u16::try_from(index).map_err(|_| ExpansionFault::TooManyStops)?;
            row.validate().map_err(|f| {
                use crate::schema::StopFault;
                match f {
                    StopFault::MissingCutoff(block) => {
                        ExpansionFault::MissingCutoff { stop, block }
                    }
                    StopFault::DuplicateCutoff(block) => {
                        ExpansionFault::DuplicateCutoff { stop, block }
                    }
                    StopFault::UnexpectedCutoff(block) => {
                        ExpansionFault::UnexpectedCutoff { stop, block }
                    }
                    StopFault::DuplicatePickup(block) => {
                        ExpansionFault::DuplicatePickup { stop, block }
                    }
                }
            })?;
        }
    }
    let mut sections = BTreeSet::new();
    let mut scheduled = BTreeSet::new();
    let mut selected = Vec::new();
    for row in pin.sections {
        let s = services
            .get(&row.service)
            .ok_or(ScheduleFault::UnknownService(row.service))?;
        if !sections.insert((row.service, row.section)) {
            return Err(ScheduleFault::DuplicateSection(row.service, row.section));
        }
        scheduled.insert(row.service);
        selected.push(weekly(s, row.section, row.rule, row.contingencies.clone())?);
    }
    for s in services.values().filter(|s| !scheduled.contains(&s.symbol)) {
        selected.push(weekly(s, 0, pin.default_rule, None)?);
    }
    let plan = body.reference();
    let rows = if pin.changes.is_empty() {
        connections::expand_runs(&selected, plan, horizon, &pin.calendar)?
    } else {
        connections::expand_changed_runs(&selected, pin.changes, plan, horizon, &pin.calendar)?
    };
    let by_run = rows.iter().enumerate().map(|(i, r)| (r.run, i)).collect();
    Ok(DatedRuns {
        body,
        plan,
        clock: pin,
        horizon,
        services,
        rows,
        by_run,
    })
}
