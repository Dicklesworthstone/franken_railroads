//! Valid-time derivation and its lint, A3 (BD-0036; plan §12.6 A3, §12.5,
//! PO-NET-7).
//!
//! A change first seen in release k+1 takes its onset from the strongest
//! evidence available. Here `a` is the start of the old-state observation
//! window and `b` the end of the new-state one:
//! - an operative, applicable instrument gives the bound Gauge resolved for it;
//! - two dated witnesses of one persistent transition under an enclosing lag
//!   limit `L` give `Between(a − L, b)`;
//! - a dated new-state witness alone gives `NotAfter(b)`;
//! - anything else leaves the onset `Open`.
//!
//! Catalog, publication, edit and retrieval stamps are never observation
//! dates, so NARN rows alone leave validity `Open`.
//!
//! The lint checks each endpoint of a [`ValidSpan`] against its own basis. A
//! publication bracket fits no basis, so it is rejected anywhere in `valid`;
//! its only home is `FirstKnown`.

use std::collections::BTreeMap;

use frr_core::time::{
    CalendarFault, CivilDate, LocalTime, OperatingCalendar, PinnedZoneRules, UtcMillis,
};
use frr_net_schema::{
    InstrumentRef, LagAssurance, LagBound, LagBoundId, ObsWitness, TimeBound, ValidBasis,
    ValidSpan, ValidWindow,
};

const DAY_MS: i64 = 86_400_000;

/// What Gauge resolved for an instrument that a basis names (§6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstrumentEvidence {
    /// Operative, and applicable to the claim's subject.
    pub operative: bool,
    /// The bound the instrument establishes for each endpoint, or `None` where it
    /// says nothing. That is `Exact` for a stated instant, the calendar-resolved
    /// `Between` for a date-only instrument, or `Unbounded` with its in-scope
    /// witness.
    pub start: Option<TimeBound>,
    pub end: Option<TimeBound>,
}

/// The evidence that basis references resolve against.
#[derive(Clone, Copy, Debug)]
pub struct Evidence<'a> {
    pub instruments: &'a BTreeMap<InstrumentRef, InstrumentEvidence>,
    pub lags: &'a BTreeMap<LagBoundId, LagBound>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endpoint {
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidFault {
    /// Even individually supported endpoints must form a storable window.
    InvalidWindow,
    /// The instrument is unknown, or is not operative and applicable.
    Instrument(Endpoint),
    /// The bound is not the one the instrument establishes for this endpoint.
    InstrumentBound(Endpoint),
    /// The lag bound is unknown.
    UnknownLag(Endpoint),
    /// The lag bound is a statistical estimate, which supplies no enclosing
    /// endpoint.
    NotEnclosing(Endpoint),
    /// The bound is not `Between(a − L, b)` of its witnesses and lag.
    LagBound(Endpoint),
    /// An `AssertedCurrent` endpoint other than `NotAfter(b)`.
    Asserted(Endpoint),
    /// An `Unknown` basis on a bound other than `Open`.
    Unknown(Endpoint),
}

fn enclosing(lag: &LagBound) -> bool {
    matches!(lag.assurance, LagAssurance::Enclosing { .. })
}

/// A date-only instrument bounds the instant by successive civil midnights.
/// Preserve the pinned rules and ambiguity policy, even for a railroad
/// whose operating day starts at a different hour.
pub fn instrument_day(
    day: CivilDate,
    rules: &PinnedZoneRules,
    calendar: &OperatingCalendar,
) -> Result<TimeBound, CalendarFault> {
    let civil = OperatingCalendar::new(
        calendar.zone_rules().clone(),
        calendar.rule_revision(),
        LocalTime::new(0, 0, 0, 0).expect("midnight"),
        calendar.boundary_resolution(),
    );
    let (not_before, not_after) = rules.operating_interval(day, &civil)?;
    Ok(TimeBound::Between {
        not_before,
        not_after,
    })
}

fn dated(witness: &ObsWitness) -> bool {
    witness.window.start <= witness.window.end
}

/// `Between(a − L, b)` of two witnesses under a lag bound of `L` days.
fn lagged(old: &ObsWitness, new: &ObsWitness, lag: &LagBound) -> Option<TimeBound> {
    // A lag limits reporting delay. It cannot turn one repeated assertion
    // or a strictly reversed observation pair into a witnessed transition.
    if !dated(old) || !dated(new) || old.claim == new.claim || old.window.start > new.window.end {
        return None;
    }
    let l = i64::from(lag.bound_days).checked_mul(DAY_MS)?;
    let not_before = UtcMillis::new(old.window.start.get().checked_sub(l)?);
    let not_after = new.window.end;
    (not_before <= not_after).then_some(TimeBound::Between {
        not_before,
        not_after,
    })
}

/// A3: the onset bound and its basis, taken from the strongest evidence given.
/// - `instrument` is an operative, applicable instrument, with the bound Gauge
///   resolved for it.
/// - `transition` is the dated old- and new-state witnesses of one persistent
///   transition, with the lag bound for its source and change kind.
/// - `new_state` is a dated new-state witness on its own.
///
/// A transition whose lag is not enclosing still dates onset by its new-state
/// witness.
pub fn onset(
    instrument: Option<(InstrumentRef, TimeBound)>,
    transition: Option<(ObsWitness, ObsWitness, &LagBound)>,
    new_state: Option<ObsWitness>,
) -> (TimeBound, ValidBasis) {
    if let Some((iref, bound)) = instrument {
        return (bound, ValidBasis::Instrument(iref));
    }
    if let Some((old, new, lag)) = transition
        && enclosing(lag)
        && let Some(bound) = lagged(&old, &new, lag)
    {
        let basis = ValidBasis::LagBounded {
            old,
            new,
            lag: lag.id,
        };
        return (bound, basis);
    }
    match transition
        .map(|(_, new, _)| new)
        .filter(dated)
        .or_else(|| new_state.filter(dated))
    {
        Some(new) => (
            TimeBound::NotAfter(new.window.end),
            ValidBasis::AssertedCurrent { new },
        ),
        None => (TimeBound::Open, ValidBasis::Unknown),
    }
}

fn endpoint(
    at: Endpoint,
    bound: TimeBound,
    basis: &ValidBasis,
    evidence: Evidence<'_>,
) -> Result<(), ValidFault> {
    let holds = |ok: bool, fault: ValidFault| if ok { Ok(()) } else { Err(fault) };
    match basis {
        ValidBasis::Instrument(iref) => {
            let found = evidence
                .instruments
                .get(iref)
                .filter(|i| i.operative)
                .ok_or(ValidFault::Instrument(at))?;
            let established = match at {
                Endpoint::Start => found.start,
                Endpoint::End => found.end,
            };
            let kind = matches!(
                bound,
                TimeBound::Exact(_) | TimeBound::Between { .. } | TimeBound::Unbounded { .. }
            );
            holds(
                kind && established == Some(bound),
                ValidFault::InstrumentBound(at),
            )
        }
        ValidBasis::LagBounded { old, new, lag } => {
            let found = evidence
                .lags
                .get(lag)
                .filter(|l| l.id == *lag)
                .ok_or(ValidFault::UnknownLag(at))?;
            holds(enclosing(found), ValidFault::NotEnclosing(at))?;
            holds(
                lagged(old, new, found) == Some(bound),
                ValidFault::LagBound(at),
            )
        }
        ValidBasis::AssertedCurrent { new } => holds(
            dated(new) && bound == TimeBound::NotAfter(new.window.end),
            ValidFault::Asserted(at),
        ),
        ValidBasis::Unknown => holds(bound == TimeBound::Open, ValidFault::Unknown(at)),
    }
}

/// The PO-NET-7 lint of one span: each endpoint against its own basis.
pub fn lint(span: &ValidSpan, evidence: Evidence<'_>) -> Result<(), ValidFault> {
    // Gauge can represent contradictory bounds for a conflict query.
    // Reject them here before committing bytes the schema cannot reload.
    ValidWindow::new(span.window.start(), span.window.end())
        .map_err(|_| ValidFault::InvalidWindow)?;
    endpoint(
        Endpoint::Start,
        span.window.start(),
        &span.start_basis,
        evidence,
    )?;
    endpoint(Endpoint::End, span.window.end(), &span.end_basis, evidence)
}
