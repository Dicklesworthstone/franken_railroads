//! Equipment-table and clearance checks on a dated, declared synthetic route (§16.6).
//! Each span covers the same geometry/profile throughout its occupation. Callers
//! split at changes of geometry or structure. Inputs include yard and industry tracks.
use std::{borrow::Cow, collections::BTreeSet};

use frr_assets::brake::{BrakeEquipmentCondition, BrakeError, BrakeStore};
use frr_core::{
    Digest,
    key::{ConsistRevision, EntityKey, EntityKindRegistry, EventKey},
    time::{Tick, TickInterval},
};
use frr_net_schema::SpanRef;

mod clearance;
mod identity;
mod ratings;
pub use clearance::{Clearance, Curve, Point};
pub use identity::equipment_basis_digest;
pub use ratings::{DatedTable, EvidenceGap, SpanVerdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentKind {
    Car,
    Locomotive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxleLoad {
    pub offset_mm: u32,
    pub mass_kg: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VehicleBasis {
    pub entity: EntityKey,
    pub lading_revision: u32,
    pub kind: EquipmentKind,
    pub length_mm: u32,
    pub truck_centres_mm: u32,
    /// Ordered from the leading end. Gross mass is the sum of actual axle loads.
    pub axles: Vec<AxleLoad>,
    /// Loaded kinematic envelope, including allowances, counter-clockwise, in mm.
    pub loaded_outline: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    ScenarioEnvelope(Digest),
    Estimated,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquipmentRatingRow {
    pub kind: EquipmentKind,
    /// Half-open interval of length over strikers.
    pub length_mm: std::ops::Range<u32>,
    pub normal_gross_kg: u64,
    pub maximum_gross_kg: Option<u64>,
    pub max_axle_kg: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingForm {
    /// Each admitted vehicle must match exactly one length row for its kind.
    IndividualEquipmentTable(Vec<EquipmentRatingRow>),
    CombinationTable,
    StandardLoadSystem,
    InfluenceEnvelope,
    /// A named asset revision selected for this exact crossing.
    Dated(Box<DatedTable>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MovementCondition {
    MaximumSpeedMmS(u32),
    SpecialMovement(u32),
    HeavyCarSpacing { above_kg: u64, minimum_gap_mm: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructureRating {
    pub revision: u32,
    pub evidence: Evidence,
    pub valid: TickInterval,
    pub form: RatingForm,
    /// A nonempty prescription is required for every above-normal admission.
    pub above_normal: Vec<MovementCondition>,
    pub always: Vec<MovementCondition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restriction {
    Closed,
    MaximumGrossKg(u64),
    MaximumAxleKg(u32),
    Condition(MovementCondition),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatedRestriction {
    pub valid: TickInterval,
    pub limit: Restriction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquipmentSpan {
    pub span: SpanRef,
    pub occupied: TickInterval,
    pub restriction_revision: u32,
    /// Period for which the supplied restrictions are known and complete.
    pub restrictions_valid: TickInterval,
    pub restrictions: Vec<DatedRestriction>,
    pub rating: StructureRating,
    /// Free-space profile over the full span, including any structure envelope.
    pub clearance: Option<Clearance>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EquipmentIssue {
    EmptyRoute,
    InvalidRouteOrder,
    InvalidConsist,
    EmptyConsist,
    DuplicateVehicle,
    InvalidVehicleBasis,
    EvidenceMissing,
    OutsideSupport,
    RatingExpired,
    StructureRefused,
    Insufficient(EvidenceGap),
    RestrictionsUnknown,
    InvalidTable,
    NoMatchingLength,
    ConditionsMissing,
    Closed,
    GrossMass {
        actual_kg: u64,
        maximum_kg: u64,
    },
    AxleLoad {
        axle: usize,
        actual_kg: u32,
        maximum_kg: u32,
    },
    ClearanceUnknown,
    ClearanceExceeded {
        edge: usize,
    },
    Spacing {
        previous: usize,
        actual_gap_mm: u64,
        minimum_gap_mm: u32,
    },
    StaleBasis,
    RequestedSpeed {
        requested_mm_s: u32,
        maximum_mm_s: u32,
    },
    MissingSpecialMovement(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquipmentFault {
    pub span: Option<Box<SpanRef>>,
    pub position: Option<usize>,
    pub issue: EquipmentIssue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanAdmission {
    pub span: SpanRef,
    pub rating_revision: u32,
    pub conditions: BTreeSet<MovementCondition>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EquipmentRouteCompatibility<'a> {
    admissions: Vec<SpanAdmission>,
    consist: ConsistRevision,
    vehicles: Cow<'a, [VehicleBasis]>,
    route: Cow<'a, [EquipmentSpan]>,
    scenario: Digest,
}

fn covers(valid: TickInterval, occupied: TickInterval) -> bool {
    !occupied.is_empty() && valid.start <= occupied.start && occupied.end <= valid.end
}
fn evidence(source: Evidence, scenario: Digest) -> Result<(), EquipmentIssue> {
    match source {
        Evidence::ScenarioEnvelope(card) if card == scenario => Ok(()),
        Evidence::Missing => Err(EquipmentIssue::EvidenceMissing),
        _ => Err(EquipmentIssue::OutsideSupport),
    }
}

fn gross_mass(vehicle: &VehicleBasis) -> Result<u64, EquipmentIssue> {
    if vehicle.length_mm == 0
        || vehicle.truck_centres_mm == 0
        || vehicle.truck_centres_mm > vehicle.length_mm
        || vehicle.axles.is_empty()
        || vehicle
            .axles
            .iter()
            .any(|a| a.mass_kg == 0 || a.offset_mm > vehicle.length_mm)
        || vehicle
            .axles
            .windows(2)
            .any(|p| p[0].offset_mm >= p[1].offset_mm)
        || !clearance::valid_outline(&vehicle.loaded_outline)
    {
        return Err(EquipmentIssue::InvalidVehicleBasis);
    }
    vehicle.axles.iter().try_fold(0u64, |sum, axle| {
        sum.checked_add(u64::from(axle.mass_kg))
            .ok_or(EquipmentIssue::OutsideSupport)
    })
}

fn check_gross(actual: u64, maximum: u64) -> Result<(), EquipmentIssue> {
    if actual > maximum {
        return Err(EquipmentIssue::GrossMass {
            actual_kg: actual,
            maximum_kg: maximum,
        });
    }
    Ok(())
}

fn check_axles(vehicle: &VehicleBasis, maximum: u32) -> Result<(), EquipmentIssue> {
    if let Some((axle, load)) = vehicle
        .axles
        .iter()
        .enumerate()
        .find(|(_, a)| a.mass_kg > maximum)
    {
        return Err(EquipmentIssue::AxleLoad {
            axle,
            actual_kg: load.mass_kg,
            maximum_kg: maximum,
        });
    }
    Ok(())
}

fn check_span(
    span: &EquipmentSpan,
    vehicles: &[VehicleBasis],
    masses: &[u64],
    scenario: Digest,
) -> Result<SpanAdmission, EquipmentFault> {
    let fault = |position, issue| EquipmentFault {
        span: Some(Box::new(span.span)),
        position,
        issue,
    };
    let rating = &span.rating;
    evidence(rating.evidence, scenario).map_err(|e| fault(None, e))?;
    if !covers(rating.valid, span.occupied) {
        return Err(fault(None, EquipmentIssue::RatingExpired));
    }
    if !covers(span.restrictions_valid, span.occupied)
        || span.restrictions.iter().any(|r| r.valid.is_empty())
    {
        return Err(fault(None, EquipmentIssue::RestrictionsUnknown));
    }
    let mut conditions: BTreeSet<_> = rating.always.iter().copied().collect();
    let rows = match &rating.form {
        RatingForm::IndividualEquipmentTable(rows) => {
            if rows.iter().any(|r| {
                r.length_mm.is_empty() || r.maximum_gross_kg.is_some_and(|m| m < r.normal_gross_kg)
            }) {
                return Err(fault(None, EquipmentIssue::InvalidTable));
            }
            Some(rows)
        }
        RatingForm::Dated(table) => {
            conditions.extend(
                table
                    .check(span, vehicles, masses, scenario)
                    .map_err(|(position, issue)| fault(position, issue))?,
            );
            None
        }
        _ => return Err(fault(None, EquipmentIssue::OutsideSupport)),
    };
    let profile = span
        .clearance
        .as_ref()
        .ok_or_else(|| fault(None, EquipmentIssue::ClearanceUnknown))?;
    evidence(profile.evidence, scenario)
        .map_err(|_| fault(None, EquipmentIssue::ClearanceUnknown))?;
    let envelope = clearance::FreeSpace::new(profile).map_err(|e| fault(None, e))?;
    let mut gross_limit: Option<u64> = None;
    let mut axle_limit: Option<u32> = None;
    for r in span
        .restrictions
        .iter()
        .filter(|r| r.valid.start < span.occupied.end && span.occupied.start < r.valid.end)
    {
        match r.limit {
            Restriction::Closed => return Err(fault(None, EquipmentIssue::Closed)),
            Restriction::MaximumGrossKg(n) => {
                gross_limit = Some(gross_limit.map_or(n, |x| x.min(n)))
            }
            Restriction::MaximumAxleKg(n) => axle_limit = Some(axle_limit.map_or(n, |x| x.min(n))),
            Restriction::Condition(c) => {
                conditions.insert(c);
            }
        }
    }
    for (position, (vehicle, &gross)) in vehicles.iter().zip(masses).enumerate() {
        let fail = |e| fault(Some(position), e);
        let row = if let Some(rows) = rows {
            let mut matching = rows
                .iter()
                .filter(|r| r.kind == vehicle.kind && r.length_mm.contains(&vehicle.length_mm));
            let found = matching
                .next()
                .ok_or_else(|| fail(EquipmentIssue::NoMatchingLength))?;
            if matching.next().is_some() {
                return Err(fail(EquipmentIssue::InvalidTable));
            }
            Some(found)
        } else {
            None
        };
        let maximum = row.map(|r| r.maximum_gross_kg.unwrap_or(r.normal_gross_kg));
        if let Some(limit) = maximum.into_iter().chain(gross_limit).min() {
            check_gross(gross, limit).map_err(fail)?;
        }
        let peak = row.and_then(|r| r.max_axle_kg);
        if let Some(limit) = peak.into_iter().chain(axle_limit).min() {
            check_axles(vehicle, limit).map_err(fail)?;
        }
        if row.is_some_and(|r| gross > r.normal_gross_kg) {
            if rating.above_normal.is_empty() {
                return Err(fail(EquipmentIssue::ConditionsMissing));
            }
            conditions.extend(rating.above_normal.iter().copied());
        }
        envelope.check(vehicle).map_err(fail)?;
    }
    for &condition in &conditions {
        match condition {
            MovementCondition::HeavyCarSpacing {
                above_kg,
                minimum_gap_mm,
            } => {
                let mut last = None;
                let mut gap = 0u64;
                for (position, (v, &mass)) in vehicles.iter().zip(masses).enumerate() {
                    if mass > above_kg {
                        if let Some(previous) = last
                            && gap < u64::from(minimum_gap_mm)
                        {
                            return Err(fault(
                                Some(position),
                                EquipmentIssue::Spacing {
                                    previous,
                                    actual_gap_mm: gap,
                                    minimum_gap_mm,
                                },
                            ));
                        }
                        last = Some(position);
                        gap = 0;
                    } else {
                        gap = gap.saturating_add(u64::from(v.length_mm));
                    }
                }
            }
            MovementCondition::MaximumSpeedMmS(0) => {
                return Err(fault(None, EquipmentIssue::Closed));
            }
            _ => {}
        }
    }
    Ok(SpanAdmission {
        span: span.span,
        rating_revision: rating.revision,
        conditions,
    })
}

/// Checks every supplied span and retains the inputs of a successful receipt.
/// Speed/special conditions remain obligations of the proposed movement.
pub fn check_equipment_route<'a>(
    consist: ConsistRevision,
    vehicles: &'a [VehicleBasis],
    route: &'a [EquipmentSpan],
    scenario: Digest,
) -> Result<EquipmentRouteCompatibility<'a>, EquipmentFault> {
    let fault = |position, issue| EquipmentFault {
        span: None,
        position,
        issue,
    };
    if vehicles.is_empty() {
        return Err(fault(None, EquipmentIssue::EmptyConsist));
    }
    if route.is_empty() {
        return Err(fault(None, EquipmentIssue::EmptyRoute));
    }
    // Validate runtime identities against the same registry that minted them.
    // In particular, a car cannot select a more permissive locomotive row.
    let registry =
        EntityKindRegistry::built_in().map_err(|_| fault(None, EquipmentIssue::OutsideSupport))?;
    let kind_name = |key: EntityKey| {
        registry
            .record(key.kind().code())
            .map(|row| row.name.as_str())
    };
    if kind_name(consist.train) != Some("Train") {
        return Err(fault(None, EquipmentIssue::InvalidConsist));
    }
    // A long consist may occupy two spans simultaneously. For an ordered
    // forward passage, both head entry and rear release are monotone.
    for visits in route.windows(2) {
        if visits[1].occupied.start < visits[0].occupied.start
            || visits[1].occupied.end < visits[0].occupied.end
        {
            return Err(EquipmentFault {
                span: Some(Box::new(visits[1].span)),
                position: None,
                issue: EquipmentIssue::InvalidRouteOrder,
            });
        }
    }
    let mut ids = BTreeSet::new();
    let mut masses = Vec::with_capacity(vehicles.len());
    for (i, v) in vehicles.iter().enumerate() {
        let expected = match v.kind {
            EquipmentKind::Car => "Car",
            EquipmentKind::Locomotive => "Locomotive",
        };
        if kind_name(v.entity) != Some(expected) {
            return Err(fault(Some(i), EquipmentIssue::InvalidVehicleBasis));
        }
        if !ids.insert(v.entity) {
            return Err(fault(Some(i), EquipmentIssue::DuplicateVehicle));
        }
        masses.push(gross_mass(v).map_err(|e| fault(Some(i), e))?);
    }
    let admissions = route
        .iter()
        .map(|s| check_span(s, vehicles, &masses, scenario))
        .collect::<Result<_, _>>()?;
    Ok(EquipmentRouteCompatibility {
        admissions,
        consist,
        vehicles: Cow::Borrowed(vehicles),
        route: Cow::Borrowed(route),
        scenario,
    })
}

impl EquipmentRouteCompatibility<'_> {
    /// Retain a checked proposal independently of its caller for repeated entry
    /// checks; polygon and structure admission need not rerun at each event.
    pub fn into_owned(self) -> EquipmentRouteCompatibility<'static> {
        EquipmentRouteCompatibility {
            admissions: self.admissions,
            consist: self.consist,
            vehicles: Cow::Owned(self.vehicles.into_owned()),
            route: Cow::Owned(self.route.into_owned()),
            scenario: self.scenario,
        }
    }

    pub fn admissions(&self) -> &[SpanAdmission] {
        &self.admissions
    }

    /// Resolve the exact admitted vehicles in physical order at the caller's
    /// event. Unknown fields stay explicit for the relevant D5 check. A route
    /// admission is never evidence of brake operability.
    pub fn brake_equipment_at(
        &self,
        store: &BrakeStore<'_>,
        at: EventKey,
    ) -> Result<Vec<BrakeEquipmentCondition>, BrakeError> {
        self.vehicles
            .iter()
            .map(|v| store.for_entity_at(v.entity, at).copied())
            .collect()
    }

    /// Evaluate the proposed operating conditions against the binding span.
    pub fn check_conditions(
        &self,
        position: usize,
        speed_mm_s: u32,
        granted: &BTreeSet<u32>,
    ) -> Result<(), EquipmentFault> {
        let admission = self.admissions.get(position).ok_or(EquipmentFault {
            span: None,
            position: None,
            issue: EquipmentIssue::StaleBasis,
        })?;
        for &condition in &admission.conditions {
            let issue = match condition {
                MovementCondition::MaximumSpeedMmS(maximum_mm_s) if speed_mm_s > maximum_mm_s => {
                    EquipmentIssue::RequestedSpeed {
                        requested_mm_s: speed_mm_s,
                        maximum_mm_s,
                    }
                }
                MovementCondition::SpecialMovement(id) if !granted.contains(&id) => {
                    EquipmentIssue::MissingSpecialMovement(id)
                }
                _ => continue,
            };
            return Err(EquipmentFault {
                span: Some(Box::new(admission.span)),
                position: None,
                issue,
            });
        }
        Ok(())
    }

    /// Recheck the exact evidence of one entry, including any new restriction
    /// or re-rating. A changed view needs a separately evaluated replacement.
    #[expect(
        clippy::too_many_arguments,
        reason = "the recheck compares each piece of entry evidence (time, consist, vehicles, span, scenario, speed, grants) with the stored admission"
    )]
    pub fn recheck_at_entry(
        &self,
        position: usize,
        at: Tick,
        consist: ConsistRevision,
        vehicles: &[VehicleBasis],
        span: &EquipmentSpan,
        scenario: Digest,
        speed_mm_s: u32,
        granted: &BTreeSet<u32>,
    ) -> Result<(), EquipmentFault> {
        if scenario != self.scenario
            || self.consist != consist
            || self.vehicles.as_ref() != vehicles
            || self.route.get(position) != Some(span)
            || span.occupied.start != at
        {
            return Err(EquipmentFault {
                span: Some(Box::new(span.span)),
                position: None,
                issue: EquipmentIssue::StaleBasis,
            });
        }
        self.check_conditions(position, speed_mm_s, granted)
    }
}
