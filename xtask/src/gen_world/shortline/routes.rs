//! Admit every scheduled consist over its own ordered track intervals.
//! Proposal mass comes from the loading queue. Rebuild the entry facts from
//! actual placements, the released car and the sealed vehicle and order rows.
use super::{GeneratedTables, ShortlineSetup, qualification::Dispatch, supply::Supply};
use crate::run_physical::equipment::{VehicleProfile, consist_revision};
use frr_core::{
    Digest,
    key::{ConsistRevision, EntityKey},
};
use frr_gen::generated::shortline::{
    SPEED_MM_PER_S,
    local::{Classified, DeliveryRun, ExchangeReceipt},
    routes::{Dimensions, Visit},
};
use frr_gen::{
    card::Card,
    generated::{InfraTable, InfraTableHeader, SCHEMA_VERSION},
};
use frr_net_schema::{ClearanceProfile, SpanRef, rights::TravelDirection};
use frr_plan::check::equipment::{
    Clearance, Curve, DatedRestriction, EquipmentFault, EquipmentKind, EquipmentRatingRow,
    EquipmentRouteCompatibility, EquipmentSpan, Evidence, MovementCondition, Point, RatingForm,
    Restriction, StructureRating, VehicleBasis, check_equipment_route,
};
use std::collections::BTreeSet;

#[cfg(test)]
mod tests;

pub(super) type Receipt = EquipmentRouteCompatibility<'static>;

fn points(profile: &ClearanceProfile) -> Vec<Point> {
    profile
        .outline
        .iter()
        .map(|&(x_mm, z_mm)| Point { x_mm, z_mm })
        .collect()
}

fn row(d: &Dimensions, kind: EquipmentKind) -> Result<EquipmentRatingRow, String> {
    Ok(EquipmentRatingRow {
        kind,
        length_mm: d.length_mm
            ..d.length_mm
                .checked_add(1)
                .ok_or("invalid equipment range")?,
        normal_gross_kg: d.normal_gross_kg.into(),
        maximum_gross_kg: None,
        max_axle_kg: Some(d.max_axle_kg),
    })
}

// Shortline v1 issues a single immutable set of line speeds. This revision
// belongs to that set, independently of the row serialization format.
const LINE_SPEED_REVISION: u32 = 1;

fn line_speed(infra: &InfraTable, full: &SpanRef) -> Result<u32, String> {
    let card = Card::resolve("gen:shortline/v1").ok_or("missing Shortline topology card")?;
    if infra.header != InfraTableHeader::synthetic(card.digest()) {
        return Err("wrong Shortline infrastructure basis".into());
    }
    let hash = Digest::hash(&full.canonical_bytes());
    let mut limits = infra.rows.iter().filter(|r| r.value.span == hash);
    let limit = limits.next().ok_or("missing Shortline speed restriction")?;
    if limits.next().is_some() {
        return Err("ambiguous Shortline speed restriction".into());
    }
    if limit.schema_version != SCHEMA_VERSION
        || limit.value.length_mm != full.length().get()
        || limit.value.speed_mm_per_s == 0
    {
        return Err("invalid Shortline speed restriction".into());
    }
    Ok(limit.value.speed_mm_per_s)
}

fn interval(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    visit: &Visit<'_>,
) -> Result<EquipmentSpan, String> {
    let b = &s.routes;
    let profile = &visit.section.clearance;
    let span = visit.section.span;
    if !profile.supports_route(span, s.card) {
        return Err("wrong route side, revision or scenario".into());
    }
    let curve = match profile.curve {
        None => Curve::Tangent,
        Some(c) => {
            let radius = i64::try_from(c.radius_mm).map_err(|_| "unsupported Shortline radius")?;
            let cant =
                i32::try_from(c.superelevation_mm).map_err(|_| "unsupported superelevation")?;
            let reversed = visit.direction == TravelDirection::Decreasing;
            Curve::Arc {
                signed_radius_mm: if reversed { -radius } else { radius },
                cant_mm: if reversed { -cant } else { cant },
                rail_centres_mm: c.rail_centres_mm,
            }
        }
    };
    let full = t
        .network
        .graph
        .spans()
        .iter()
        .find(|p| p.link() == span.link() && p.track() == span.track())
        .ok_or("missing Shortline track")?;
    let maximum = line_speed(&t.infra, full)?;
    let evidence = Evidence::ScenarioEnvelope(s.card);
    let occupied = visit.occupied;
    let rating = if span == b.bridge.carried().map_err(|e| e.to_string())? {
        let resolved = s.resolve_bridge(occupied).map_err(|e| e.to_string())?;
        if resolved.network().root != t.network.digest() {
            return Err("stale bridge mapping".into());
        }
        StructureRating::from_asset(resolved).map_err(|e| format!("Shortline bridge: {e:?}"))?
    } else {
        // Ordinary track still needs the declared equipment limits. An
        // industry track cannot inherit a bridge's admission or vice versa.
        StructureRating {
            revision: 1,
            evidence,
            valid: occupied,
            form: RatingForm::IndividualEquipmentTable(vec![
                row(&b.terms.locomotive, EquipmentKind::Locomotive)?,
                row(&b.terms.car, EquipmentKind::Car)?,
            ]),
            above_normal: Vec::new(),
            always: Vec::new(),
        }
    };
    Ok(EquipmentSpan {
        span,
        occupied,
        restriction_revision: LINE_SPEED_REVISION,
        restrictions_valid: occupied,
        restrictions: vec![DatedRestriction {
            valid: occupied,
            limit: Restriction::Condition(MovementCondition::MaximumSpeedMmS(maximum)),
        }],
        rating,
        clearance: Some(Clearance {
            evidence,
            outline: points(profile),
            tolerance_mm: b.terms.tolerance_mm,
            curve,
        }),
    })
}

struct Inputs {
    consist: ConsistRevision,
    vehicles: Vec<VehicleBasis>,
    route: Vec<EquipmentSpan>,
    card: Digest,
}

enum Source<'a> {
    Plan(&'a Supply),
    Service(&'a [EntityKey]),
}

fn inputs(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    index: usize,
    dispatch: &Dispatch,
    source: Source<'_>,
) -> Result<Inputs, String> {
    let path = s.service_path(t, index).map_err(|e| e.to_string())?;
    let mut vehicles = Vec::new();
    if let Source::Service(standing) = &source
        && &path.vehicles[1..] != *standing
    {
        return Err("observed Shortline car order differs from the admitted cut".into());
    }
    for (i, &entity) in path.vehicles.iter().enumerate() {
        let engine = i == 0;
        let v = t
            .vehicles
            .iter()
            .find(|r| r.key == entity && r.value.locomotive == engine)
            .ok_or("unavailable vehicle")?;
        let d = s.routes.terms.dimensions(engine);
        if u64::from(d.length_mm) != v.value.length_mm {
            return Err("unmatched equipment length".into());
        }
        let (kind, mass) = if engine {
            if dispatch.engine.locomotive != entity
                || dispatch.power.train != path.train
                || dispatch.engine.length.get() != v.value.length_mm
            {
                return Err("foreign power complement".into());
            }
            (EquipmentKind::Locomotive, dispatch.engine.mass.get())
        } else {
            let load = match &source {
                Source::Plan(supply) => supply
                    .loaded
                    .get(&entity)
                    .ok_or("missing loading receipt")?
                    .load_kg(),
                Source::Service(_) => u64::from(
                    t.orders
                        .iter()
                        .find(|o| o.value.car == entity)
                        .ok_or("missing actual load")?
                        .value
                        .load_kg,
                ),
            };
            (
                EquipmentKind::Car,
                s.local
                    .switching
                    .tare_kg
                    .checked_add(load)
                    .ok_or("car gross overflow")?,
            )
        };
        let envelope = s
            .routes
            .loaded(entity, 1, engine)
            .map_err(|e| e.to_string())?;
        if !envelope.supports_load(entity, 1, s.card) {
            return Err("missing loaded outline".into());
        }
        let geometry = VehicleProfile::symmetric(
            d.length_mm,
            d.truck_centres_mm,
            &d.axles_mm,
            &envelope.outline,
        )?;
        vehicles.push(geometry.vehicle(entity, kind, 1, mass, v.value.length_mm)?);
    }
    let revision = u32::try_from(index + 1).map_err(|_| "Shortline consist revision overflow")?;
    let consist = consist_revision(path.train, revision, s.card, &vehicles);
    let route = path
        .intervals
        .iter()
        .map(|v| interval(t, s, v))
        .collect::<Result<_, _>>()?;
    Ok(Inputs {
        consist,
        vehicles,
        route,
        card: s.card,
    })
}

fn speed() -> Result<u32, String> {
    u32::try_from(SPEED_MM_PER_S).map_err(|_| "unsupported Shortline speed".into())
}

fn fault(error: EquipmentFault) -> String {
    format!("Shortline equipment: {error:?}")
}

impl Inputs {
    fn issue(&self) -> Result<Receipt, String> {
        let receipt = check_equipment_route(self.consist, &self.vehicles, &self.route, self.card)
            .map_err(fault)?;
        for i in 0..self.route.len() {
            receipt
                .check_conditions(i, speed()?, &BTreeSet::new())
                .map_err(fault)?;
        }
        Ok(receipt.into_owned())
    }

    fn recheck(&self, receipt: &Receipt) -> Result<(), String> {
        if self.route.len() != receipt.admissions().len() || self.route.is_empty() {
            return Err("missing Shortline entry".into());
        }
        for (i, span) in self.route.iter().enumerate() {
            receipt
                .recheck_at_entry(
                    i,
                    span.occupied.start,
                    self.consist,
                    &self.vehicles,
                    span,
                    self.card,
                    speed()?,
                    &BTreeSet::new(),
                )
                .map_err(fault)?;
        }
        Ok(())
    }
}

pub(super) fn plan(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    supply: &Supply,
    dispatch: &Dispatch,
) -> Result<Vec<Receipt>, String> {
    (0..t.services.len())
        .map(|i| inputs(t, s, i, dispatch, Source::Plan(supply))?.issue())
        .collect()
}

pub(super) fn replay(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    plan: &super::desk::Manifest,
    yard: &Classified<'_>,
    deliveries: &DeliveryRun,
    exchange: &ExchangeReceipt,
) -> Result<(), String> {
    if plan.routes.len() != t.services.len() || deliveries.trips.len() + 1 != plan.routes.len() {
        return Err("uncovered Shortline service".into());
    }
    let mut placed = Vec::new();
    for (i, trip) in deliveries.trips.iter().enumerate() {
        let (_, call) = yard
            .placement(trip)
            .map_err(|e| format!("Shortline placement: {e:?}"))?;
        if trip.departed.t != t.services[i].value.window.end
            || trip.returned.t > t.services[i + 1].value.window.start
        {
            return Err("local work overlaps the next service".into());
        }
        placed.push(call.car);
    }
    for (i, receipt) in plan.routes.iter().enumerate() {
        let cars = if i < placed.len() {
            &placed[i..]
        } else {
            std::slice::from_ref(&exchange.car)
        };
        inputs(t, s, i, &plan.dispatch, Source::Service(cars))?.recheck(receipt)?;
    }
    Ok(())
}
