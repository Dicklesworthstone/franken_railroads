//! Pure §8.3 support-and-arithmetic reducers (`reduce_extensive`,
//! `reduce_ratio`) and the Gauge-owned reporting-population [`RecipeBody`]
//! (§10.2, BD-0019.4).
//!
//! Refusal classification (BDX-0010, CX-x3-03, BDX-0020):
//! - Mixed unit or mixed measure → `RC-150` ("Incompatible quantity basis").
//! - Unproved overlap, mixed period/support, withheld/zero/negative pooled
//!   denominator, or unique cargo inferred from equal units → `RC-151`
//!   ("Invalid support operation").
//! - Proven overlap (duplicate `counted_key`, duplicate `ClaimId`, or a
//!   recipe-declared [`Containment`]) → `RC-152` ("Double count").
//! - Ratio whose numerator and denominator populations differ → `RC-153`
//!   ("Mean without a like-population denominator").

use std::collections::BTreeSet;

use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{ClaimId, UnitRef};
use frr_core::quantity::Rational;
use frr_core::refusal::Refusal;
use serde::{Deserialize, Serialize};

use crate::claim::{
    ROW_DOUBLE_COUNT, ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_INVALID_SUPPORT_OPERATION,
    ROW_MEAN_WITHOUT_LIKE_POPULATION, registered_refusal_by_name,
};
use crate::encode::{put_option, put_slice, put_u8, put_u32};
use crate::scope::{
    ComponentRef, DedupKeyRef, EligibilityRuleRef, EventRuleRef, ExclusionRuleRef, MeasureRef,
    PeriodRef, PopulationRef, Support, WitnessRef,
};

/// Domain-separation prefix for canonical [`RecipeBody`] hashing (`OPEN-EPI-3`).
const RECIPE_BODY_DOMAIN_V1: &[u8] = b"frr.claim.recipe_body.v1\0";

/// The event or object counted by a reporting-population recipe (§10.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "object_kind", content = "payload", rename_all = "snake_case")]
pub enum CountedObject {
    Shipment,
    Carload,
    CarVisit,
    TrainRun,
    TonKilometre,
    TonMile,
    Tonne,
    TrainMile,
    TrainHour,
    Custom(u32),
}

impl CountedObject {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Shipment => put_u8(out, 0),
            Self::Carload => put_u8(out, 1),
            Self::CarVisit => put_u8(out, 2),
            Self::TrainRun => put_u8(out, 3),
            Self::TonKilometre => put_u8(out, 4),
            Self::TonMile => put_u8(out, 5),
            Self::Tonne => put_u8(out, 6),
            Self::TrainMile => put_u8(out, 7),
            Self::TrainHour => put_u8(out, 8),
            Self::Custom(code) => {
                put_u8(out, 9);
                put_u32(out, *code);
            }
        }
    }
}

/// Publisher-declared inclusion: `component` is already counted inside total
/// `within` (e.g., StatCan COFC/TOFC included in traffic received from US
/// connections; §10.2, BD-0019.4 test 19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Containment {
    pub component: ComponentRef,
    pub within: ComponentRef,
}

impl Containment {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.component.encode_canonical(out);
        self.within.encode_canonical(out);
    }
}

/// Gauge-owned reporting-population recipe body (§10.2, BD-0019.4).
///
/// Waybill pins each version by its canonical content digest via
/// [`recipe_digest`]. Start and end events are **sets** (disjunctive: any
/// listed event opens/closes a visit; empty = not applicable).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeBody {
    pub reporter_perimeter: PopulationRef,
    pub eligible: EligibilityRuleRef,
    pub start_events: BTreeSet<EventRuleRef>,
    pub end_events: BTreeSet<EventRuleRef>,
    pub exclusions: Vec<ExclusionRuleRef>,
    pub containments: Vec<Containment>,
    pub numerator: Option<MeasureRef>,
    pub denominator: Option<MeasureRef>,
    pub calendar: PeriodRef,
    pub counted: CountedObject,
    pub dedup_key: Option<DedupKeyRef>,
}

impl RecipeBody {
    /// Deterministic, listing-order-independent canonical byte encoding.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256);
        out.extend_from_slice(RECIPE_BODY_DOMAIN_V1);
        self.reporter_perimeter.encode_canonical(&mut out);
        self.eligible.encode_canonical(&mut out);

        // BTreeSet iteration is already canonically sorted and deduplicated.
        let starts: Vec<EventRuleRef> = self.start_events.iter().copied().collect();
        put_slice(&mut out, &starts, |o, e| e.encode_canonical(o));

        let ends: Vec<EventRuleRef> = self.end_events.iter().copied().collect();
        put_slice(&mut out, &ends, |o, e| e.encode_canonical(o));

        let mut exclusions = self.exclusions.clone();
        exclusions.sort_unstable();
        exclusions.dedup();
        put_slice(&mut out, &exclusions, |o, ex| ex.encode_canonical(o));

        let mut containments = self.containments.clone();
        containments.sort_unstable();
        containments.dedup();
        put_slice(&mut out, &containments, |o, c| c.encode_canonical(o));

        put_option(&mut out, self.numerator.as_ref(), |o, m| {
            m.encode_canonical(o);
        });
        put_option(&mut out, self.denominator.as_ref(), |o, m| {
            m.encode_canonical(o);
        });
        self.calendar.encode_canonical(&mut out);
        self.counted.encode_canonical(&mut out);
        put_option(&mut out, self.dedup_key.as_ref(), |o, k| {
            k.encode_canonical(o);
        });
        out
    }

    /// Count completed visits in `events` under this recipe's disjunctive
    /// `start_events` and `end_events` sets (§10.2, BD-0019.4 test 18).
    ///
    /// A visit opens at the first eligible start event and closes at the first
    /// eligible end event after it. Empty start or end sets mean "not
    /// applicable" and yield 0.
    pub fn count_disjunctive_visits(&self, events: &[EventRuleRef]) -> u64 {
        if self.start_events.is_empty() || self.end_events.is_empty() {
            return 0;
        }
        let mut in_visit = false;
        let mut visits = 0u64;
        for ev in events {
            if !in_visit {
                if self.start_events.contains(ev) {
                    in_visit = true;
                }
            } else if self.end_events.contains(ev) {
                visits += 1;
                in_visit = false;
            }
        }
        visits
    }

    /// Check whether `present` components include both a `component` and its
    /// transitive enclosing total `within` per `self.containments`.
    fn has_declared_containment(&self, present: &BTreeSet<ComponentRef>) -> bool {
        if self.containments.is_empty() || present.len() < 2 {
            return false;
        }
        for &comp in present {
            let mut visited = BTreeSet::new();
            let mut stack = vec![comp];
            while let Some(cur) = stack.pop() {
                for edge in &self.containments {
                    if edge.component == cur && visited.insert(edge.within) {
                        if present.contains(&edge.within) && edge.within != comp {
                            return true;
                        }
                        stack.push(edge.within);
                    }
                }
            }
        }
        false
    }
}

/// Content-addressed digest of a [`RecipeBody`], ISA-stable and independent of
/// event listing order (§10.2, BD-0019.4 tests 17–18).
pub fn recipe_digest(body: &RecipeBody) -> ContentHash {
    Blake3::hash(&body.canonical_bytes())
}

/// Exact rational quantity tagged with its registered [`UnitRef`] and
/// [`MeasureRef`] so incompatible bases refuse with `RC-150`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quantity {
    pub value: Rational,
    pub unit: UnitRef,
    pub measure: MeasureRef,
}

impl Quantity {
    pub const fn new(value: Rational, unit: UnitRef, measure: MeasureRef) -> Self {
        Self {
            value,
            unit,
            measure,
        }
    }
}

/// Content-addressed deduplication key identifying a counted object or event
/// (`RC-152` if duplicated across contributions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CountedKey(pub ContentHash);

/// Single extensive or ratio-component contribution entering a §8.3 reducer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contribution {
    pub claim: ClaimId,
    pub value: Quantity,
    pub support: Support,
    pub counted_key: Option<CountedKey>,
    pub component: Option<ComponentRef>,
}

/// Disjointness evidence supplied to [`reduce_extensive`] (§8.3, §10.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisjointnessWitness {
    /// No disjointness witness (unproved overlap → `RC-151`, unless a
    /// duplicate `counted_key` or recipe-declared containment proves `RC-152`).
    Unproved { recipe: Option<RecipeBody> },
    /// Explicit disjointness certificate covering `disjoint_claims`; an
    /// optional `recipe` still enforces declared containments (`RC-152`).
    Certified {
        witness: WitnessRef,
        disjoint_claims: BTreeSet<ClaimId>,
        recipe: Option<RecipeBody>,
    },
    /// Planted invalid attempt to infer unique cargo from equal numeric units
    /// without an admitted linkage witness (always refused `RC-151`).
    InferredFromEqualUnits,
}

fn check_basis_and_double_counts(
    parts: &[Contribution],
    expected_measure: Option<MeasureRef>,
    recipe: Option<&RecipeBody>,
) -> Result<(UnitRef, MeasureRef, bool), Box<Refusal>> {
    let first = parts.first().ok_or_else(|| {
        registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "reduction requires at least one contribution",
            "frr-claim::reduce::empty",
        )
    })?;
    let unit = first.value.unit;
    let measure = first.value.measure;

    if let Some(exp_m) = expected_measure
        && measure != exp_m
    {
        return Err(registered_refusal_by_name(
            ROW_INCOMPATIBLE_QUANTITY_BASIS,
            "contribution measure disagrees with recipe measure",
            "frr-claim::reduce::recipe_measure",
        ));
    }

    let mut seen_claims = BTreeSet::new();
    let mut seen_keys = BTreeSet::new();
    let mut present_components = BTreeSet::new();

    for part in parts {
        if part.value.unit != unit || part.value.measure != measure {
            return Err(registered_refusal_by_name(
                ROW_INCOMPATIBLE_QUANTITY_BASIS,
                "cannot combine contributions with differing unit or measure",
                "frr-claim::reduce::mixed_basis",
            ));
        }
        if !seen_claims.insert(part.claim) {
            return Err(registered_refusal_by_name(
                ROW_DOUBLE_COUNT,
                "same ClaimId appears more than once in reduction",
                "frr-claim::reduce::duplicate_claim",
            ));
        }
        if let Some(key) = part.counted_key
            && !seen_keys.insert(key)
        {
            return Err(registered_refusal_by_name(
                ROW_DOUBLE_COUNT,
                "duplicate counted_key proves double count",
                "frr-claim::reduce::duplicate_counted_key",
            ));
        }
        if let Some(comp) = part.component {
            present_components.insert(comp);
        }
    }

    let containment_detected = if let Some(body) = recipe
        && body.has_declared_containment(&present_components)
    {
        #[cfg(not(feature = "mut-reduce-ignore-containment"))]
        return Err(registered_refusal_by_name(
            ROW_DOUBLE_COUNT,
            "recipe declares one summed component is already contained inside another",
            "frr-claim::reduce::containment",
        ));
        #[cfg(feature = "mut-reduce-ignore-containment")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-reduce-ignore-containment (ignoring recipe containment and summing contained components)"
            );
            true
        }
    } else {
        false
    };

    Ok((unit, measure, containment_detected))
}

/// Sum extensive contributions over a certified disjoint support (§8.3, §10.2,
/// BD-0019.4 tests 14, 15, 19).
pub fn reduce_extensive(
    parts: &[Contribution],
    disjointness: &DisjointnessWitness,
) -> Result<Quantity, Box<Refusal>> {
    let recipe = match disjointness {
        DisjointnessWitness::Unproved { recipe }
        | DisjointnessWitness::Certified { recipe, .. } => recipe.as_ref(),
        DisjointnessWitness::InferredFromEqualUnits => None,
    };

    let (unit, measure, containment_bypassed) = check_basis_and_double_counts(parts, None, recipe)?;

    // Check disjointness proof (unless bypassed by the planted containment mutant).
    match disjointness {
        DisjointnessWitness::InferredFromEqualUnits => {
            return Err(registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "cannot infer unique cargo from equal units without an admitted linkage witness",
                "frr-claim::reduce::inferred_equal_units",
            ));
        }
        DisjointnessWitness::Unproved { .. } => {
            if parts.len() > 1 && !containment_bypassed {
                return Err(registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "unproved overlap among summed contributions (neither disjointness witness nor containment)",
                    "frr-claim::reduce::unproved_overlap",
                ));
            }
        }
        DisjointnessWitness::Certified {
            disjoint_claims, ..
        } => {
            if parts.len() > 1 {
                for part in parts {
                    if !disjoint_claims.contains(&part.claim) {
                        return Err(registered_refusal_by_name(
                            ROW_INVALID_SUPPORT_OPERATION,
                            "contribution ClaimId is not covered by the DisjointnessWitness",
                            "frr-claim::reduce::uncovered_claim",
                        ));
                    }
                }
            }
        }
    }

    // All summed contributions must share the same target reporting period and population.
    let target_period = parts[0].support.target_period();
    let target_pop = parts[0].support.population();
    if parts
        .iter()
        .any(|p| p.support.target_period() != target_period)
    {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "cannot sum contributions across incompatible target periods",
            "frr-claim::reduce::mixed_period",
        ));
    }
    if parts.iter().any(|p| p.support.population() != target_pop) {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "cannot sum contributions across incompatible reporting populations",
            "frr-claim::reduce::mixed_population",
        ));
    }

    let mut total = Rational::ZERO;
    for part in parts {
        total = total.checked_add(part.value.value).map_err(|_| {
            registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "exact rational addition overflowed during extensive reduction",
                "frr-claim::reduce::overflow",
            )
        })?;
    }

    Ok(Quantity::new(total, unit, measure))
}

/// Pool a ratio by summing compatible numerator and denominator contributions
/// and dividing **once** (`Σ num / Σ den`), returning exact [`Rational`]
/// (§8.3, §10.2, BD-0019.4 tests 13, 16, 20).
///
/// Refuses:
/// - withheld numerator or denominator (`RC-151`);
/// - mixed unit or measure within numerator/denominator or against `recipe` (`RC-150`);
/// - proven double counts inside numerator or denominator (`RC-152`);
/// - unlike populations between numerator and denominator (`RC-153`);
/// - incompatible target periods (`RC-151`);
/// - zero or negative pooled denominator (`RC-151`).
pub fn reduce_ratio(
    num: &[Contribution],
    den: &[Contribution],
    recipe: &RecipeBody,
) -> Result<Rational, Box<Refusal>> {
    if num.is_empty() || den.is_empty() {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "ratio pooling requires non-empty numerator and denominator contributions (withheld component leaves an evidence gap)",
            "frr-claim::reduce::withheld_component",
        ));
    }

    let _ = check_basis_and_double_counts(num, recipe.numerator, Some(recipe))?;
    let _ = check_basis_and_double_counts(den, recipe.denominator, Some(recipe))?;

    // Check like-population numerator vs denominator (RC-153, test 20).
    let num_pops: BTreeSet<PopulationRef> = num.iter().map(|c| c.support.population()).collect();
    let den_pops: BTreeSet<PopulationRef> = den.iter().map(|c| c.support.population()).collect();
    if num_pops != den_pops {
        return Err(registered_refusal_by_name(
            ROW_MEAN_WITHOUT_LIKE_POPULATION,
            "numerator and denominator populations differ",
            "frr-claim::reduce::unlike_population",
        ));
    }

    // Check compatible target periods and spatial supports across numerator and denominator.
    let num_periods: BTreeSet<PeriodRef> = num.iter().map(|c| c.support.target_period()).collect();
    let den_periods: BTreeSet<PeriodRef> = den.iter().map(|c| c.support.target_period()).collect();
    if num_periods != den_periods {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "numerator and denominator cover different target periods",
            "frr-claim::reduce::mixed_period",
        ));
    }
    let num_spaces: BTreeSet<_> = num.iter().map(|c| *c.support.space()).collect();
    let den_spaces: BTreeSet<_> = den.iter().map(|c| *c.support.space()).collect();
    if num_spaces != den_spaces {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "numerator and denominator cover different spatial supports",
            "frr-claim::reduce::mixed_space",
        ));
    }

    let mut sum_num = Rational::ZERO;
    for c in num {
        sum_num = sum_num.checked_add(c.value.value).map_err(|_| {
            registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "numerator sum overflowed",
                "frr-claim::reduce::overflow",
            )
        })?;
    }

    let mut sum_den = Rational::ZERO;
    for c in den {
        sum_den = sum_den.checked_add(c.value.value).map_err(|_| {
            registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "denominator sum overflowed",
                "frr-claim::reduce::overflow",
            )
        })?;
    }

    if sum_den <= Rational::ZERO {
        return Err(registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "pooled ratio denominator must be strictly positive",
            "frr-claim::reduce::nonpositive_denominator",
        ));
    }

    #[cfg(feature = "mut-reduce-mean-of-ratios")]
    if num.len() == den.len() && num.len() > 1 && den.iter().all(|d| d.value.value > Rational::ZERO)
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-reduce-mean-of-ratios (computing arithmetic mean of {} individual ratios instead of sum(num)/sum(den))",
            num.len()
        );
        let mut sum_ratios = Rational::ZERO;
        for (n, d) in num.iter().zip(den.iter()) {
            let r = n.value.value.checked_div(d.value.value).map_err(|_| {
                registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "division fault",
                    "frr-claim::reduce::mutant",
                )
            })?;
            sum_ratios = sum_ratios.checked_add(r).map_err(|_| {
                registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "overflow",
                    "frr-claim::reduce::mutant",
                )
            })?;
        }
        let n_rat = Rational::from_integer(num.len() as i128);
        return sum_ratios.checked_div(n_rat).map_err(|_| {
            registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "division fault",
                "frr-claim::reduce::mutant",
            )
        });
    }

    #[cfg(feature = "mut-reduce-time-weighted-harmonic")]
    if num.len() == den.len()
        && num.len() > 1
        && num.iter().all(|n| n.value.value > Rational::ZERO)
        && den.iter().all(|d| d.value.value > Rational::ZERO)
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-reduce-time-weighted-harmonic (computing time-weighted harmonic mean instead of sum(num)/sum(den))"
        );
        // sum(den_i) / sum(den_i^2 / num_i)
        let mut harmonic_den = Rational::ZERO;
        for (n, d) in num.iter().zip(den.iter()) {
            let d_sq = d.value.value.checked_mul(d.value.value).map_err(|_| {
                registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "overflow",
                    "frr-claim::reduce::mutant",
                )
            })?;
            let term = d_sq.checked_div(n.value.value).map_err(|_| {
                registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "division fault",
                    "frr-claim::reduce::mutant",
                )
            })?;
            harmonic_den = harmonic_den.checked_add(term).map_err(|_| {
                registered_refusal_by_name(
                    ROW_INVALID_SUPPORT_OPERATION,
                    "overflow",
                    "frr-claim::reduce::mutant",
                )
            })?;
        }
        return sum_den.checked_div(harmonic_den).map_err(|_| {
            registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "division fault",
                "frr-claim::reduce::mutant",
            )
        });
    }

    sum_num.checked_div(sum_den).map_err(|_| {
        registered_refusal_by_name(
            ROW_INVALID_SUPPORT_OPERATION,
            "exact rational division failed during ratio pooling",
            "frr-claim::reduce::division_fault",
        )
    })
}
