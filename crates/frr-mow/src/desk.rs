//! Level-one policy for synthetic segments. Inputs are a delivered
//! condition report, a declared driver scenario and a candidate resource
//! slot. No latent state, operator result or authority handle is accepted.
use super::*;
use frr_assets::AssetKind;
use frr_degrade::{
    ActionSpec, CardQuery, CardRefusal, ConditionBelief, ConditionCellId, ConditionGrid,
    DegradationLaw, DriverScenario, Family, History, PRIOR_SOURCES, Regime, Timing,
    observation_model,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Candidate {
    InspectionOnly,
    SpotRepair,
    FullRenewal,
    Reschedule,
    Inaction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentReport {
    pub asset: AssetId,
    pub installation: InstallationId,
    pub kind: AssetKind,
    pub family: Family,
    pub network: TwinVersionRef,
    pub coverage: Vec<SpanRef>,
    pub recorded: RecordTime,
    pub acquired_at: Tick,
    pub delivered_at: Tick,
    /// Last reported band at the start of this single exposure epoch.
    pub opening: ConditionCellId,
    /// None includes an unsearched or invalid observation. It cannot
    /// condition the forecast as a negative search.
    pub observed: Option<bool>,
    pub epoch: DriverScenario,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alternative {
    pub candidate: Candidate,
    pub earliest: Option<Tick>,
    pub feasible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    pub policy: ContentHash,
    pub prior: ContentHash,
    pub report: RecordTime,
    pub forecast: ConditionBelief,
    pub alternatives: [Alternative; 5],
    pub preferred: Candidate,
    pub choice: Candidate,
    pub proposal: Option<WorkWindow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyError {
    NotDelivered,
    WrongScope,
    NonAgentEffect,
    InvalidWindow,
    Unsupported,
    Card(CardRefusal),
}
impl From<CardRefusal> for PolicyError {
    fn from(value: CardRefusal) -> Self {
        Self::Card(value)
    }
}

/// Typed boundary for submitted commands. Results and restriction changes
/// enter through the simulation's committed-event interface only.
#[derive(Debug, Clone, Copy)]
pub enum DeskAction<'a> {
    Propose(&'a WorkWindow),
    Clear(Revision),
    Report(&'a inspection::InspectionEvent),
}
impl<'a> DeskAction<'a> {
    pub fn proposal(self) -> std::result::Result<&'a WorkWindow, PolicyError> {
        match self {
            Self::Propose(w) => w
                .validate()
                .map(|_| w)
                .map_err(|_| PolicyError::InvalidWindow),
            Self::Clear(_) | Self::Report(_) => Err(PolicyError::NonAgentEffect),
        }
    }
}

/// HYPOTHESIS for the M1 synthetic policy. Select the highest severity
/// whose tail weight reaches the registered fraction. A failure band at
/// 1/4 favors renewal, propagation at 1/2 spot repair, initiation at 1/4
/// inspection. Rescheduling retains the unfulfilled recommendation.
const THRESHOLDS: [(u32, u64, Candidate); 3] = [
    (3, 4, Candidate::FullRenewal),
    (2, 2, Candidate::SpotRepair),
    (1, 4, Candidate::InspectionOnly),
];

pub fn policy_digest() -> ContentHash {
    let mut b = b"frr.mow.threshold.v1\0".to_vec();
    for (band, denom, action) in THRESHOLDS {
        b.extend(band.to_be_bytes());
        b.extend(denom.to_be_bytes());
        b.push(action as u8);
    }
    ContentHash::hash(&b)
}

fn belief(
    report: &SegmentReport,
    scope: WorkScopeRef,
) -> std::result::Result<(ContentHash, ConditionBelief), PolicyError> {
    let source = PRIOR_SOURCES
        .iter()
        .find(|p| p.family == report.family)
        .ok_or(PolicyError::Unsupported)?;
    let prior = source.compile(report.kind, Regime::Reference)?;
    // Neither the world seed nor a draw is read by the analytic kernel.
    let q = CardQuery {
        version: prior.card.version,
        asset: report.asset,
        kind: report.kind,
        installation: report.installation,
        world: 0,
        scope,
        regime: Regime::Reference,
        history: History::Original,
        timing: Timing::Uniform,
        drivers: report.epoch.axes.clone(),
    };
    let law = prior.load(&q, None).map_err(|err| err.reason)?;
    let grid = ConditionGrid {
        cells: (0..=3).map(ConditionCellId).collect(),
        axes: prior.card.drivers.clone(),
    };
    let action = ActionSpec {
        kind: MowCategory::Inspection,
        scope,
        reset: None,
    };
    let kernel = law.kernel(&grid, &report.epoch, &action)?;
    let belief = kernel.belief(
        &grid,
        report.opening,
        observation_model(report.family),
        report.observed,
    )?;
    Ok((kernel.card, belief))
}

/// Survey a single segment at one decision epoch. The proposed window is
/// a request for the earliest feasible slot. It does not reserve that slot.
pub fn propose(
    now: Tick,
    report: &SegmentReport,
    slot: &WorkWindow,
    available: bool,
) -> std::result::Result<Recommendation, PolicyError> {
    use Candidate::*;
    if report.delivered_at > now || report.acquired_at > report.delivered_at {
        return Err(PolicyError::NotDelivered);
    }
    if slot.network_version != report.network
        || validate_spans(&report.coverage).is_err()
        || !subset(&slot.affected_spans, &report.coverage)
    {
        return Err(PolicyError::WrongScope);
    }
    DeskAction::Propose(slot).proposal()?;
    let (prior, forecast) = belief(report, slot.scope)?;
    let preferred = THRESHOLDS
        .into_iter()
        .find_map(|(band, denom, candidate)| {
            let tail: u128 = forecast
                .weights
                .iter()
                .filter(|c| c.next.0 >= band)
                .map(|c| u128::from(c.weight))
                .sum();
            (tail * u128::from(denom) >= u128::from(forecast.denominator)).then_some(candidate)
        })
        .unwrap_or(Inaction);
    let mut window = slot.clone();
    window.requested.start = window.requested.start.max(now);
    let can_start = available && window.validate().is_ok();
    let choice = if preferred != Inaction && !can_start {
        Reschedule
    } else {
        preferred
    };
    let alternatives = [
        InspectionOnly,
        SpotRepair,
        FullRenewal,
        Reschedule,
        Inaction,
    ]
    .map(|candidate| {
        let (earliest, feasible) = match candidate {
            Inaction => (Some(now), true),
            Reschedule => (None, true),
            _ => (can_start.then_some(window.requested.start), can_start),
        };
        Alternative {
            candidate,
            earliest,
            feasible,
        }
    });
    Ok(Recommendation {
        policy: policy_digest(),
        prior,
        report: report.recorded,
        forecast,
        alternatives,
        preferred,
        choice,
        proposal: (!matches!(choice, Reschedule | Inaction)).then_some(window),
    })
}
