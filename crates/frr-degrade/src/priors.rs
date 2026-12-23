//! HYPOTHESIS. Synthetic §18.4 default priors, revision 1. Each source
//! declares its own drivers, domain and meaning. Values illustrate failure
//! and renewal in generated worlds. No population or safety calibration.
use super::*;
use frr_core::rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Family {
    RailIntegrity = 1,
    WearAndRcf,
    TiesAndTurnouts,
    TrackGeometry,
    ContinuousWeldedRail,
    Structures,
    Wayside,
    Mechanical,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalibrationRole {
    DefaultEmpiricalPrior,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Coefficient {
    pub axis: DriverAxis,
    pub weight: i64,
    pub maximum: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PriorSource {
    pub family: Family,
    pub revision: u16,
    pub applies: &'static [AssetKind],
    pub form: CardForm,
    pub state: &'static str,
    pub coefficients: &'static [Coefficient],
    pub life_floor: i64,
    pub missing_uncertainty: &'static str,
    pub provenance: &'static str,
    pub role: CalibrationRole,
}

// Local unit register, version 1. Different IDs for distinct dimensions,
// including the count of load cycles versus the count of axles.
const fn unit(index: u16) -> ReportUnit {
    ReportUnit::new(MeasureUnitId::from_registered(0x1800 + index))
}
pub const KILOGRAMS: ReportUnit = unit(1);
pub const SHORT_TONS: ReportUnit = unit(2);
pub const MILLISECONDS: ReportUnit = unit(3);
pub const AXLE_PASSES: ReportUnit = unit(4);
pub const MICROMETRES: ReportUnit = unit(5);
pub const DEGREE_MILLISECONDS: ReportUnit = unit(6);
pub const LOAD_CYCLES: ReportUnit = unit(7);
/// Conditional probability per submitted exposure, in parts per billion.
pub const PPB: ReportUnit = unit(8);
pub const METRIC_TONNES: ReportUnit = unit(9);

pub const PASSED_KG: QuantityId = QuantityId(1);
pub const PASSED_SHORT_TONS: QuantityId = QuantityId(2);
pub const ELAPSED_MS: QuantityId = QuantityId(3);
pub const AXLES: QuantityId = QuantityId(4);
pub const GROWTH_UM: QuantityId = QuantityId(5);
pub const REMOVAL_UM: QuantityId = QuantityId(6);
pub const WET_MS: QuantityId = QuantityId(7);
pub const MARGIN_DEFICIT: QuantityId = QuantityId(8);
pub const HIGH_LOAD_CYCLES: QuantityId = QuantityId(9);
pub const ENGINE_MS: QuantityId = QuantityId(10);

const fn driver(
    quantity: QuantityId,
    unit: ReportUnit,
    basis: DriverBasis,
    weight: i64,
    maximum: i128,
) -> Coefficient {
    Coefficient {
        axis: DriverAxis {
            quantity,
            unit,
            basis,
        },
        weight,
        maximum,
    }
}

use AssetKind::*;
use DriverBasis::*;

const MASS: Coefficient = driver(PASSED_KG, KILOGRAMS, Traffic, 1, 100_000_000_000);
const AGE: Coefficient = driver(ELAPSED_MS, MILLISECONDS, Calendar, 1, 31_622_400_000);
const PASSES: Coefficient = driver(AXLES, AXLE_PASSES, Traffic, 1, 10_000_000);
const ORIGIN: &str = "Section Gang synthetic world v1, case-author HYPOTHESIS";

/// Life is uniform on [floor, 2*floor) damage units with integer
/// interpolation. Adverse worlds use a separately pinned half-life floor.
/// The additive damage integral is monotone within one recurrence. Only a
/// crossing starts another one. Service affects active condition separately.
pub static PRIOR_SOURCES: [PriorSource; 8] = [
    PriorSource {
        family: Family::RailIntegrity,
        revision: 1,
        applies: &[Rail, Weld],
        form: CardForm::DefectInitiationAndGrowth,
        state: "0 clear, 1 initiated, 2 propagated, 3 failed. Search observes, repair removes.",
        coefficients: &[MASS],
        life_floor: 20_000_000_000,
        missing_uncertainty: "steel, flaw size, inspection sensitivity and clustered defects",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::WearAndRcf,
        revision: 1,
        applies: &[Rail],
        form: CardForm::DefectInitiationAndGrowth,
        state: "surface crack depth in micrometres. Axle clock signals a wear review.",
        coefficients: &[
            PASSES,
            driver(GROWTH_UM, MICROMETRES, Traffic, 0, 10_000),
            driver(REMOVAL_UM, MICROMETRES, Traffic, 0, 10_000),
        ],
        life_floor: 1_000_000,
        missing_uncertainty: "curvature, friction and correlated material removal",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::TiesAndTurnouts,
        revision: 1,
        applies: &[TieCohort, Fastening, Turnout, Frog],
        form: CardForm::LifeCurve,
        state: "0 intact, 1 worn, 2 degraded support, 3 renewal. Age plus short tons.",
        coefficients: &[
            AGE,
            driver(PASSED_SHORT_TONS, SHORT_TONS, Traffic, 1_000, 100_000_000),
        ],
        life_floor: 80_000_000_000,
        missing_uncertainty: "material, clustering, treatment and selected removals",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::TrackGeometry,
        revision: 1,
        applies: &[Ballast, Subgrade],
        form: CardForm::ConditionTransition,
        state: "0 stable through 3 severe deviation. Wet time adds settlement. Tamping leaves half rounded up.",
        coefficients: &[
            MASS,
            driver(WET_MS, MILLISECONDS, Environment, 2, 31_622_400_000),
        ],
        life_floor: 12_000_000_000,
        missing_uncertainty: "drainage class, seasonal response and post-tamp consolidation",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::ContinuousWeldedRail,
        revision: 1,
        applies: &[Rail],
        form: CardForm::Margin,
        state: "0 stable through 3 severe. Dose is integrated positive rail-temperature excess over scenario restraint margin.",
        coefficients: &[driver(
            MARGIN_DEFICIT,
            DEGREE_MILLISECONDS,
            Environment,
            1,
            1_000_000_000,
        )],
        life_floor: 120_000_000,
        missing_uncertainty: "neutral temperature, stress history, lateral restraint and alignment",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::Structures,
        revision: 1,
        applies: &[Bridge, Culvert],
        form: CardForm::LifeCurve,
        state: "0 new through 3 deteriorated detail. Each heavy cycle adds seven ordinary axle equivalents.",
        coefficients: &[
            PASSES,
            driver(HIGH_LOAD_CYCLES, LOAD_CYCLES, Traffic, 7, 10_000_000),
        ],
        life_floor: 4_000_000,
        missing_uncertainty: "detail-specific fatigue, inspection and corrosion. No load rating.",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::Wayside,
        revision: 1,
        applies: &[Signal, PtcWayside, GradeCrossing],
        form: CardForm::LifeCurve,
        state: "0 available through 3 unavailable. Renewal exposure is elapsed service time.",
        coefficients: &[AGE],
        life_floor: 6_000_000_000,
        missing_uncertainty: "device class, weather dependence and outage reports",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
    PriorSource {
        family: Family::Mechanical,
        revision: 1,
        applies: &[Locomotive, FreightCar, Wheel, Bearing, Brake],
        form: CardForm::LifeCurve,
        state: "0 installed through 3 shop referral. Accrue operating milliseconds only.",
        coefficients: &[driver(ENGINE_MS, MILLISECONDS, Traffic, 1, 31_622_400_000)],
        life_floor: 3_600_000_000,
        missing_uncertainty: "fleet history, detection delay and duty cycles. No brake readiness.",
        provenance: ORIGIN,
        role: CalibrationRole::DefaultEmpiricalPrior,
    },
];

pub(crate) fn axis_bytes(out: &mut Vec<u8>, axis: DriverAxis) {
    out.extend(axis.quantity.0.to_be_bytes());
    out.extend(axis.unit.id().get().to_be_bytes());
    out.push(axis.basis as u8);
}

impl PriorSource {
    fn source_bytes(&self) -> Vec<u8> {
        let mut out = b"frr.section-gang.default-empirical-prior.v1\0".to_vec();
        out.extend((self.family as u16).to_be_bytes());
        out.extend(self.revision.to_be_bytes());
        out.push(self.form as u8);
        out.extend(self.life_floor.to_be_bytes());
        out.extend((self.applies.len() as u64).to_be_bytes());
        out.extend(self.applies.iter().map(|kind| *kind as u8));
        for text in [self.state, self.missing_uncertainty, self.provenance] {
            out.extend((text.len() as u64).to_be_bytes());
            out.extend(text.as_bytes());
        }
        out.extend((self.coefficients.len() as u64).to_be_bytes());
        for c in self.coefficients {
            axis_bytes(&mut out, c.axis);
            out.extend(c.weight.to_be_bytes());
            out.extend(c.maximum.to_be_bytes());
        }
        out
    }

    /// Compile only the named source roster. Additional calibrated rows
    /// need their own admission path and evidence. The v1 wire domain fixes
    /// zero lower bounds, integer parameters and absent anchors and physics.
    pub fn compile(
        &'static self,
        kind: AssetKind,
        regime: Regime,
    ) -> Result<CompiledPrior, CardRefusal> {
        if !PRIOR_SOURCES.contains(self) || !self.applies.contains(&kind) {
            return Err(outside(OBJECT));
        }
        let floor = match regime {
            Regime::Reference => self.life_floor,
            Regime::Adverse => self.life_floor / 2,
            Regime::Unknown => return Err(outside(REGIME)),
        };
        let mut values = Vec::with_capacity(QUANTILE_KNOTS);
        for knot in 0..QUANTILE_KNOTS {
            let n = floor + (floor * knot as i64) / (QUANTILE_KNOTS - 1) as i64;
            values.push(n);
        }
        let quantizer = QuantizerId::LINEAR_4097_FLOOR;
        let digest =
            IntQuantileTable::content_digest(&values, quantizer).map_err(|_| outside(DAMAGE))?;
        let thresholds = IntQuantileTable::new(values.into_boxed_slice(), quantizer, digest)
            .map_err(|_| outside(DAMAGE))?;
        let drivers: Vec<_> = self.coefficients.iter().map(|c| c.axis).collect();
        let parameters = ParameterSet {
            values: self
                .coefficients
                .iter()
                .map(|c| (c.axis.quantity, c.weight))
                .collect(),
            scale: 0,
        };
        let valid = ValidityDomain {
            regime,
            histories: vec![History::Original, History::Serviced],
            bounds: self
                .coefficients
                .iter()
                .map(|c| (c.axis.quantity, 0, c.maximum))
                .collect(),
        };
        let discrepancy = DiscrepancySpec {
            form: 1,
            scale: floor,
            support: valid.clone(),
        };
        let source = ContentHash::hash(&self.source_bytes());
        let mut reads = b"frr.prior.read-set.v1\0".to_vec();
        reads.extend(source.to_bytes());
        reads.extend(digest.to_bytes());
        let read_set = ReadSetRef(ContentHash::hash(&reads));
        let id = CardId(
            ((self.family as u32) << 16) | (u32::from(kind as u8) << 8) | u32::from(regime as u8),
        );
        let mut artifact = b"frr.degradation-card.v1\0".to_vec();
        artifact.extend(id.0.to_be_bytes());
        artifact.extend(read_set.0.to_bytes());
        artifact.extend(discrepancy.form.to_be_bytes());
        artifact.extend(discrepancy.scale.to_be_bytes());
        artifact.extend(valid.histories.iter().map(|v| *v as u8));
        artifact.push(parameters.scale);
        artifact.extend(observation_model(self.family).reference().0.to_bytes());
        let card = DegradationCard {
            id,
            version: ContentHash::hash(&artifact),
            object: AssetSelector::Kind(kind),
            phenomenon: PhenomenonId(self.family as u16),
            form: self.form,
            drivers,
            parameters,
            valid,
            population_anchor: None,
            discrepancy,
            physics: None,
            evidence: ClaimRef::from_digest(source),
            read_set,
        };
        Ok(CompiledPrior {
            card,
            source: self,
            thresholds,
            kind,
            regime,
        })
    }
}
