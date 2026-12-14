//! Authored freight-car strings, span profiles and proposed passages.
use frr_core::{
    Digest,
    key::{ConsistRevision, EntityKey, EntityKindRegistry, Sha256, SnapshotId},
    quantity::Mm,
    time::{Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::check::equipment as model;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scenario {
    pub train: u64,
    pub consist_revision: u32,
    pub cars: Vec<Car>,
    pub origin: u64,
    pub destination: u64,
    pub spans: Vec<Span>,
    pub routes: Vec<Route>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Car {
    pub id: u64,
    pub lading_revision: u32,
    length_mm: u32,
    truck_centres_mm: u32,
    axles: Vec<Axle>,
    loaded_outline_mm: Vec<[i32; 2]>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Axle {
    offset_mm: u32,
    mass_kg: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Span {
    pub id: u64,
    pub name: String,
    pub from: u64,
    pub to: u64,
    length_mm: u64,
    #[serde(flatten)]
    support: SpanSupport,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpanSupport {
    rating: Rating,
    clearance: Option<Profile>,
    restriction_revision: u32,
    restrictions_valid_ms: [i64; 2],
    restrictions: Vec<Rule>,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Evidence {
    Scenario,
    Estimated,
    Missing,
}
impl Evidence {
    fn for_scenario(self, input: Digest) -> model::Evidence {
        match self {
            Self::Scenario => model::Evidence::ScenarioEnvelope(input),
            Self::Estimated => model::Evidence::Estimated,
            Self::Missing => model::Evidence::Missing,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rating {
    revision: u32,
    evidence: Evidence,
    valid_ms: [i64; 2],
    car_rows: Vec<TableRow>,
    #[serde(default)]
    locomotive_rows: Vec<TableRow>,
    #[serde(default)]
    above_normal: Vec<Condition>,
    #[serde(default)]
    always: Vec<Condition>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TableRow {
    length_mm: [u32; 2],
    normal_gross_kg: u64,
    maximum_gross_kg: Option<u64>,
    max_axle_kg: Option<u32>,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Condition {
    SpeedLimitMmS(u32),
    SpecialMovement(u32),
    HeavyCarSpacing { above_kg: u64, minimum_gap_mm: u32 },
}
impl From<Condition> for model::MovementCondition {
    fn from(value: Condition) -> Self {
        match value {
            Condition::SpeedLimitMmS(speed) => Self::MaximumSpeedMmS(speed),
            Condition::SpecialMovement(condition) => Self::SpecialMovement(condition),
            Condition::HeavyCarSpacing {
                above_kg,
                minimum_gap_mm,
            } => Self::HeavyCarSpacing {
                above_kg,
                minimum_gap_mm,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    valid_ms: [i64; 2],
    limit: Limit,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Limit {
    Closed,
    MaximumGrossKg(u64),
    MaximumAxleKg(u32),
    Condition(Condition),
}
impl From<Limit> for model::Restriction {
    fn from(value: Limit) -> Self {
        match value {
            Limit::Closed => Self::Closed,
            Limit::MaximumGrossKg(maximum) => Self::MaximumGrossKg(maximum),
            Limit::MaximumAxleKg(maximum) => Self::MaximumAxleKg(maximum),
            Limit::Condition(condition) => Self::Condition(condition.into()),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    evidence: Evidence,
    free_outline_mm: Vec<[i32; 2]>,
    tolerance_mm: u32,
    curve: Curve,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Curve {
    Tangent,
    Arc {
        signed_radius_mm: i64,
        cant_mm: i32,
        rail_centres_mm: u32,
    },
}
impl From<Curve> for model::Curve {
    fn from(value: Curve) -> Self {
        match value {
            Curve::Tangent => Self::Tangent,
            Curve::Arc {
                signed_radius_mm,
                cant_mm,
                rail_centres_mm,
            } => Self::Arc {
                signed_radius_mm,
                cant_mm,
                rail_centres_mm,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Route {
    pub name: String,
    pub passages: Vec<Passage>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Passage {
    pub span: u64,
    pub occupied_ms: [i64; 2],
    pub speed_mm_s: u32,
    #[serde(default)]
    pub granted_special_movements: BTreeSet<u32>,
}

fn interval([start, end]: [i64; 2]) -> Result<TickInterval, String> {
    if start >= end {
        return Err(format!("empty or reversed interval [{start}, {end})"));
    }
    TickInterval::new(Tick::new(start), Tick::new(end)).map_err(|e| e.to_string())
}

fn points(coordinates: &[[i32; 2]]) -> Vec<model::Point> {
    coordinates
        .iter()
        .map(|&[x_mm, z_mm]| model::Point { x_mm, z_mm })
        .collect()
}

impl Scenario {
    pub fn consist(&self) -> Result<(ConsistRevision, Vec<model::VehicleBasis>), String> {
        let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
        let train_kind = registry.kind(2).map_err(|e| e.to_string())?;
        let car_kind = registry.kind(3).map_err(|e| e.to_string())?;
        let revision = ConsistRevision {
            train: EntityKey::new_checked(train_kind, self.train).map_err(|e| e.to_string())?,
            rev: self.consist_revision,
            digest: Digest::hash(&serde_json::to_vec(&self.cars).map_err(|e| e.to_string())?),
        };
        let vehicles = self
            .cars
            .iter()
            .map(|car| {
                Ok(model::VehicleBasis {
                    entity: EntityKey::new_checked(car_kind, car.id).map_err(|e| e.to_string())?,
                    kind: model::EquipmentKind::Car,
                    lading_revision: car.lading_revision,
                    length_mm: car.length_mm,
                    truck_centres_mm: car.truck_centres_mm,
                    axles: car
                        .axles
                        .iter()
                        .map(|a| model::AxleLoad {
                            offset_mm: a.offset_mm,
                            mass_kg: a.mass_kg,
                        })
                        .collect(),
                    loaded_outline: points(&car.loaded_outline_mm),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok((revision, vehicles))
    }

    pub fn network(&self) -> Result<BTreeMap<u64, (&Span, SpanRef)>, String> {
        let mut geometry = BTreeMap::new();
        for span in &self.spans {
            if span.name.trim().is_empty() {
                return Err(format!("span {} has no name", span.id));
            }
            if geometry
                .insert(span.id, (span.from, span.to, span.length_mm))
                .is_some()
            {
                return Err(format!("duplicate span {}", span.id));
            }
        }
        let bytes = serde_json::to_vec(&geometry).map_err(|e| e.to_string())?;
        let release = SnapshotId(Sha256(sha2::Sha256::digest(&bytes).into()));
        let version = GeometryVersionId::new(Digest::hash(&bytes));
        let mut identifiers = LinkIdRegistry::default();
        let mut network = BTreeMap::new();
        for span in &self.spans {
            let length = Mm::new(span.length_mm);
            let birth = LinkBirthKey::generated(
                release,
                AnchorId::new(u128::from(span.from)),
                AnchorId::new(u128::from(span.to)),
                span.id,
                Mm::ZERO,
                length,
            )
            .map_err(|e| e.to_string())?;
            let link = identifiers.mint(&birth).map_err(|e| e.to_string())?;
            let reference = SpanRef::linear(
                LinkVersionRef {
                    link,
                    geometry_version: version,
                },
                Mm::ZERO,
                length,
                TrackSlot::Corridor,
            )
            .map_err(|e| e.to_string())?;
            network.insert(span.id, (span, reference));
        }
        Ok(network)
    }
}

impl Span {
    pub fn at(
        &self,
        reference: SpanRef,
        occupied_ms: [i64; 2],
        input: Digest,
    ) -> Result<model::EquipmentSpan, String> {
        self.support.at(reference, occupied_ms, input)
    }
}

impl SpanSupport {
    /// Validate authored evidence without inventing a passage for an unused train.
    pub(crate) fn validate_intervals(&self) -> Result<(), String> {
        interval(self.rating.valid_ms)?;
        interval(self.restrictions_valid_ms)?;
        for restriction in &self.restrictions {
            interval(restriction.valid_ms)?;
        }
        Ok(())
    }

    pub(crate) fn at(
        &self,
        reference: SpanRef,
        occupied_ms: [i64; 2],
        input: Digest,
    ) -> Result<model::EquipmentSpan, String> {
        let rows = self
            .rating
            .car_rows
            .iter()
            .map(|row| (model::EquipmentKind::Car, row))
            .chain(
                self.rating
                    .locomotive_rows
                    .iter()
                    .map(|row| (model::EquipmentKind::Locomotive, row)),
            )
            .map(|(kind, r)| model::EquipmentRatingRow {
                kind,
                length_mm: r.length_mm[0]..r.length_mm[1],
                normal_gross_kg: r.normal_gross_kg,
                maximum_gross_kg: r.maximum_gross_kg,
                max_axle_kg: r.max_axle_kg,
            })
            .collect();
        let rating = model::StructureRating {
            revision: self.rating.revision,
            evidence: self.rating.evidence.for_scenario(input),
            valid: interval(self.rating.valid_ms)?,
            form: model::RatingForm::IndividualEquipmentTable(rows),
            above_normal: self
                .rating
                .above_normal
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
            always: self.rating.always.iter().copied().map(Into::into).collect(),
        };
        let clearance = self.clearance.as_ref().map(|c| model::Clearance {
            evidence: c.evidence.for_scenario(input),
            outline: points(&c.free_outline_mm),
            tolerance_mm: c.tolerance_mm,
            curve: c.curve.into(),
        });
        let restrictions = self
            .restrictions
            .iter()
            .map(|r| {
                Ok(model::DatedRestriction {
                    valid: interval(r.valid_ms)?,
                    limit: r.limit.into(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(model::EquipmentSpan {
            span: reference,
            occupied: interval(occupied_ms)?,
            restriction_revision: self.restriction_revision,
            restrictions_valid: interval(self.restrictions_valid_ms)?,
            restrictions,
            rating,
            clearance,
        })
    }
}
