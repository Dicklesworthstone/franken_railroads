//! Shortline's registered public hyperprior. Only the evaluator calls the
//! draw. The five anchor magnitudes are HYPOTHESIS scenario inputs. A change
//! of evidence basis requires a new recipe and admission at that cut.
mod sample;

use super::{Digest, WorldError, invalid, root};
use crate::world::{
    Coef, CovariateBinning, ExposureUnit, HazardCard, HazardDirection, HazardDomain,
    HazardHyperpriorId, HazardLaw, HazardSourceKind, HazardTerm, LatentCondition,
};
use frr_core::{
    ids::EvidenceCutId,
    key::{CovariateId, ExposureKindId, TruthFamilyId, VariantId},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prior {
    basis: String,
    derailments_per_trillion_train_miles: u64,
    conflicts_per_trillion_switching_moves: u64,
    fatigue_errors_per_trillion_duty_minutes: u64,
    collisions_per_trillion_crossings: u64,
    releases_per_trillion_hazmat_car_miles: u64,
}

// Stable row IDs double as independent random addresses. The caller
// supplies deviations from the public standardization in thousandths.
const AXES: [(u16, &str); 6] = [
    (1, "overspeed"),
    (2, "open_defects"),
    (3, "time_on_duty"),
    (4, "hos_margin_shortfall"),
    (5, "single_track_meets"),
    (6, "restriction_excess"),
];

impl Prior {
    fn sources(&self) -> [(HazardSourceKind, ExposureUnit, u64); 5] {
        use ExposureUnit::{Distance, Duration, Occurrence};
        use HazardSourceKind::*;
        [
            (
                Derailment,
                Distance {
                    unit: "train-mile".into(),
                },
                self.derailments_per_trillion_train_miles,
            ),
            (
                ConflictExposure,
                Occurrence {
                    unit: "switching move".into(),
                },
                self.conflicts_per_trillion_switching_moves,
            ),
            (
                FatigueError,
                Duration {
                    unit: "on-duty minute".into(),
                },
                self.fatigue_errors_per_trillion_duty_minutes,
            ),
            (
                CrossingExposure,
                Occurrence {
                    unit: "crossing passage".into(),
                },
                self.collisions_per_trillion_crossings,
            ),
            (
                HazmatReleaseGivenDerailment,
                Distance {
                    unit: "hazmat car-mile".into(),
                },
                self.releases_per_trillion_hazmat_car_miles,
            ),
        ]
    }

    pub(super) fn validate(&self) -> Result<(), WorldError> {
        if self.basis != "HYPOTHESIS" || self.sources().iter().any(|s| s.2 == 0) {
            return Err(invalid(
                "Shortline needs five positive synthetic hazard anchors",
            ));
        }
        Ok(())
    }
}

pub(crate) fn draw_hazard(
    rotation: u64,
    material: &[u8; 32],
) -> Result<(TruthFamilyId, HazardCard), WorldError> {
    let family = super::super::identities("gen:shortline/v1")?.family;
    let prior = crate::generated::ShortlineCards::load()?
        .operating
        .card
        .hazard;
    let cut = EvidenceCutId::from_digest(Digest::hash(super::super::registry::REGISTRY.as_bytes()));
    let id = root(
        "frr.gen.shortline.hyperprior/v1",
        (
            &prior,
            AXES,
            cut,
            Digest::hash(include_bytes!("hazard.rs")),
            Digest::hash(include_bytes!("hazard/sample.rs")),
        ),
    )?;
    // Neither the world seed nor the comparison horizon enters this salt.
    let salt = root("frr.gen.shortline.rotation/v1", (&family, id, rotation))?;
    let draw = Digest::from_bytes(*blake3::keyed_hash(material, salt.as_bytes()).as_bytes());
    let rng = sample::Draw::new(draw, id)?;
    let latent = rng.parameter(0, 1)?.latent_source()?;
    let mut laws = Vec::new();
    for (source, (kind, unit, anchor)) in (1_u16..).zip(prior.sources()) {
        let lambda0 = rng.parameter(source, 0)?.baseline(anchor)?;
        let mut terms = Vec::new();
        let mut edges = Vec::new();
        for (axis, _) in AXES {
            let covariate = CovariateId::new_checked(axis);
            let milli = rng.parameter(source, axis)?.coefficient()?;
            terms.push(HazardTerm {
                covariate,
                coefficient: Coef::new(milli),
                domain: HazardDomain {
                    direction: HazardDirection::Increasing,
                    minimum: -4000,
                    maximum: 4000,
                    representatives: vec![-250, 250],
                },
            });
            edges.push((covariate, vec![0]));
        }
        laws.push(HazardLaw {
            kind,
            exposure: ExposureKindId::new_checked(source),
            unit,
            lambda0,
            terms,
            bins: CovariateBinning::new(edges, 1000)?,
            // A hidden susceptibility raises one source by its drawn
            // baseline. The six measured axes cannot reveal the affected
            // source, and the increment preserves monotonicity in all bins.
            latent: LatentCondition {
                increment: lambda0,
                present: vec![source - 1 == latent; 1 << AXES.len()],
            },
        });
    }
    let card = HazardCard::compile(
        family.clone(),
        HazardHyperpriorId::from_digest(id),
        rotation,
        draw,
        laws,
        [1, 2, 3].into_iter().map(VariantId::new_checked).collect(),
    )?;
    Ok((family, card))
}
