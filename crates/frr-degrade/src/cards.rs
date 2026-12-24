//! Admission of immutable, synthetic condition cards. A refusal and a
//! fallback both retain the identity and first failing axis of the request.
use super::*;
use frr_core::rng::IntQuantileTable;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct QuantityId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CardId(pub u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhenomenonId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReadSetRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdmittedSurfaceRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InterventionEffectRef(pub ContentHash);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DriverBasis {
    Calendar,
    Traffic,
    Environment,
    InterventionHistory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DriverAxis {
    pub quantity: QuantityId,
    pub unit: ReportUnit,
    pub basis: DriverBasis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum CardForm {
    LifeCurve,
    WeibullRenewal,
    CoxHazard,
    PowerLawNhpp,
    ConditionTransition,
    DefectInitiationAndGrowth,
    Margin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssetSelector {
    Kind(AssetKind),
    Assets(Vec<AssetId>),
    Cohort { kind: AssetKind, basis: ClaimRef },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParameterSet {
    pub values: Vec<(QuantityId, i64)>,
    pub scale: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscrepancySpec {
    pub form: u16,
    pub scale: i64,
    pub support: ValidityDomain,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Regime {
    Reference,
    Adverse,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum History {
    Original,
    Serviced,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidityDomain {
    pub regime: Regime,
    pub histories: Vec<History>,
    /// Closed intervals, one per required driver, in that driver's unit.
    pub bounds: Vec<(QuantityId, i128, i128)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DegradationCard {
    pub id: CardId,
    pub version: ContentHash,
    pub object: AssetSelector,
    pub phenomenon: PhenomenonId,
    pub form: CardForm,
    pub drivers: Vec<DriverAxis>,
    pub parameters: ParameterSet,
    pub valid: ValidityDomain,
    pub population_anchor: Option<EvidenceRef>,
    pub discrepancy: DiscrepancySpec,
    pub physics: Option<AdmittedSurfaceRef>,
    pub evidence: ClaimRef,
    pub read_set: ReadSetRef,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardRefusal {
    OutsideValidity { axis: QuantityId },
    MissingDriver(QuantityId),
    UnitMismatch,
    Unadmitted(ContentHash),
}

impl std::fmt::Display for CardRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "condition card: {self:?}")
    }
}
impl std::error::Error for CardRefusal {}

pub(crate) fn outside(axis: QuantityId) -> CardRefusal {
    CardRefusal::OutsideValidity { axis }
}

// Categorical and protocol axes are disjoint from all measured axes.
pub const OBJECT: QuantityId = QuantityId(0xff01);
pub const REGIME: QuantityId = QuantityId(0xff02);
pub const HISTORY: QuantityId = QuantityId(0xff03);
pub const TIME: QuantityId = QuantityId(0xff04);
pub const DAMAGE: QuantityId = QuantityId(0xff05);
pub const ADDRESS: QuantityId = QuantityId(0xff06);
pub const CONDITION: QuantityId = QuantityId(0xff07);
pub const WEIGHTS: QuantityId = QuantityId(0xff08);

/// A timing assumption must be explicit. An atomic load needs a resolved
/// witness (see coalesce). A uniform history is a scenario input, never
/// guessed from a consist total.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Timing {
    AtomicAtEnd,
    Uniform,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardQuery {
    pub version: ContentHash,
    pub asset: AssetId,
    pub kind: AssetKind,
    pub installation: InstallationId,
    pub scope: WorkScopeRef,
    pub world: u64,
    pub regime: Regime,
    pub history: History,
    pub timing: Timing,
    pub drivers: Vec<(DriverAxis, i128)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoadReceipt {
    pub requested: ContentHash,
    pub selected: ContentHash,
    pub fallback_reason: Option<CardRefusal>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RefusedLoad {
    pub requested: ContentHash,
    pub reason: CardRefusal,
    pub fallback: Option<(ContentHash, CardRefusal)>,
}

/// Runtime artifact compiled only from a versioned prior row. The immutable
/// quantile law is checked against both the card and the resolved stream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompiledPrior {
    pub card: DegradationCard,
    pub(crate) source: &'static PriorSource,
    pub(crate) thresholds: IntQuantileTable,
    pub(crate) kind: AssetKind,
    pub(crate) regime: Regime,
}

impl CompiledPrior {
    pub fn kind(&self) -> AssetKind {
        self.kind
    }

    pub fn source(&self) -> &'static PriorSource {
        self.source
    }
    pub fn quantiles(&self) -> &IntQuantileTable {
        &self.thresholds
    }

    fn check(&self, query: &CardQuery, pin: ContentHash) -> Result<(), CardRefusal> {
        let card = &self.card;
        if let Some(surface) = card.physics {
            return Err(CardRefusal::Unadmitted(surface.0));
        }
        if card.version != pin || *self != self.source.compile(self.kind, self.regime)? {
            return Err(CardRefusal::Unadmitted(pin));
        }
        if query.kind != self.kind {
            return Err(outside(OBJECT));
        }
        if query.regime != card.valid.regime {
            return Err(outside(REGIME));
        }
        if !card.valid.histories.contains(&query.history) {
            return Err(outside(HISTORY));
        }
        self.checked_axes(&query.drivers)?;
        draw_key(self, query, 0)?;
        Ok(())
    }

    /// A fallback is a separate, explicitly pinned variant of the same
    /// phenomenon. No fallback on a corrupt pin, unknown unit or absent input.
    pub fn load<'a>(
        &'a self,
        query: &CardQuery,
        fallback: Option<(&'a CompiledPrior, ContentHash)>,
    ) -> Result<LoadedLaw<'a>, Box<RefusedLoad>> {
        let requested = query.version;
        let load = |selected: &'a CompiledPrior, fallback_reason| {
            let receipt = LoadReceipt {
                requested,
                selected: selected.card.version,
                fallback_reason,
            };
            LoadedLaw::new(selected, query, receipt)
        };
        // A refusal can contain two full pins and causes. Allocate that
        // diagnostic only if no card loads.
        let rejected = |reason, fallback| {
            Box::new(RefusedLoad {
                requested,
                reason,
                fallback,
            })
        };
        match self.check(query, requested) {
            Ok(()) => load(self, None).map_err(|reason| rejected(reason, None)),
            Err(reason @ CardRefusal::OutsideValidity { .. }) => {
                let Some((other, pin)) = fallback else {
                    return Err(rejected(reason, None));
                };
                let failed = |cause| rejected(reason, Some((pin, cause)));
                if other.source.family != self.source.family || other.kind != self.kind {
                    return Err(failed(outside(OBJECT)));
                }
                other.check(query, pin).map_err(failed)?;
                load(other, Some(reason)).map_err(failed)
            }
            Err(reason) => Err(rejected(reason, None)),
        }
    }

    pub(crate) fn checked_axes(
        &self,
        values: &[(DriverAxis, i128)],
    ) -> Result<Vec<(QuantityId, i128)>, CardRefusal> {
        for (axis, _) in values {
            let expected = self
                .card
                .drivers
                .iter()
                .find(|d| d.quantity == axis.quantity)
                .ok_or_else(|| outside(axis.quantity))?;
            if expected != axis {
                return Err(CardRefusal::UnitMismatch);
            }
        }
        let axes: Vec<_> = values
            .iter()
            .map(|(axis, value)| (axis.quantity, *value))
            .collect();
        self.damage(&axes)?;
        Ok(axes)
    }

    pub(crate) fn damage(&self, axes: &[(QuantityId, i128)]) -> Result<i128, CardRefusal> {
        let mut increment = 0_i128;
        for &(id, min, max) in &self.card.valid.bounds {
            let value = amount(axes, id)?;
            if !(min..=max).contains(&value) {
                return Err(outside(id));
            }
            if id == HIGH_LOAD_CYCLES && value > amount(axes, AXLES)? {
                return Err(outside(id));
            }
            let weight = self
                .card
                .parameters
                .values
                .iter()
                .find(|v| v.0 == id)
                .ok_or(CardRefusal::MissingDriver(id))?
                .1;
            increment = value
                .checked_mul(i128::from(weight))
                .and_then(|n| increment.checked_add(n))
                .ok_or_else(|| outside(id))?;
        }
        if let Some(&(id, _)) = axes
            .iter()
            .find(|(q, _)| !self.card.drivers.iter().any(|d| d.quantity == *q))
        {
            return Err(outside(id));
        }
        // Never let one input imply an unbounded series of unresolved
        // outcomes. Larger loads need a finer witness.
        if increment >= 2 * self.life_floor() {
            return Err(outside(DAMAGE));
        }
        Ok(increment)
    }

    pub(crate) fn life_floor(&self) -> i128 {
        i128::from(self.thresholds.values()[0])
    }
}

pub(crate) fn amount(axes: &[(QuantityId, i128)], id: QuantityId) -> Result<i128, CardRefusal> {
    let mut matches = axes.iter().filter(|v| v.0 == id);
    let value = matches.next().ok_or(CardRefusal::MissingDriver(id))?.1;
    if matches.next().is_some() {
        return Err(outside(id));
    }
    Ok(value)
}
