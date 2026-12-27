//! Commodity, consist position and service-window checks.
use super::{
    CheckInput, Position, RepairHint, admission::Findings, registry::Unit, service::offset,
};
use crate::schema::{OperatingPlanBody, ResourceRef, WeekTime};
use frr_core::time::Tick;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn cars(_: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let mut booked = BTreeSet::new();
    let mut orders = BTreeMap::new();
    for a in &input.assignments {
        let (order, count) = orders.entry(a.order.id.0).or_insert((a.order, 0_u64));
        *count += 1;
        // A named conditioning rule needs its own witness. It must never
        // fall back to M1's commodity table just because the type matches.
        if !booked.insert(a.car)
            || *order != a.order
            || *count > u64::from(order.count)
            || order.suitability.is_some()
            || order.car_type != a.car_type
            || !input.suitability.contains(&(a.car_type, a.commodity))
        {
            out.reassign(a.car);
        }
    }
}

/// DESIGN rule:hazmat-placement-synthetic/v1. A protected vehicle resets
/// the distance even if it is in the middle of a distributed-power consist.
pub(super) fn hazmat(_: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for facts in &input.services {
        let mut protected = None;
        for (index, car) in facts.consist.iter().enumerate() {
            match car.position {
                Position::Locomotive { .. } | Position::Occupied => protected = Some(index),
                Position::H1 => {
                    let too_close = protected.is_none_or(|prior| index - prior <= 5);
                    let incompatible = [index.checked_sub(1), index.checked_add(1)]
                        .into_iter()
                        .flatten()
                        .filter_map(|i| facts.consist.get(i))
                        .any(|c| c.position == Position::H2);
                    if too_close || incompatible {
                        out.add(
                            &[car.key, facts.train],
                            1,
                            Unit::Count,
                            Some(RepairHint::Reassign),
                        );
                    }
                }
                Position::Ordinary | Position::H2 => {}
            }
        }
    }
}

pub(super) fn interchange(_: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for delivery in &input.handoffs {
        let id = delivery.train;
        let span = delivery.window;
        if span.start >= span.end {
            out.reassign(id);
        } else if !span.contains(delivery.at) {
            let last = span.end.get() - 1;
            let nearest = delivery.at.get().clamp(span.start.get(), last);
            let by = i128::from(nearest) - i128::from(delivery.at.get());
            let repair = i64::try_from(by)
                .ok()
                .map(|ms| RepairHint::Shift { by: Tick::new(ms) });
            out.add(&[id], by.abs(), Unit::Ms, repair);
        }
        let excess = i128::from(delivery.length_mm) + i128::from(delivery.occupied_mm)
            - i128::from(delivery.clear_mm);
        if excess > 0 {
            out.add(
                &[id],
                excess,
                Unit::Mm,
                Some(RepairHint::AddCapacity {
                    resource: ResourceRef::Track(delivery.track),
                }),
            );
        }
    }
}

fn within(service: (WeekTime, WeekTime), promised: (WeekTime, WeekTime)) -> bool {
    let duration = offset(service.0, service.1);
    duration > 0 && offset(promised.0, service.0) + duration <= offset(promised.0, promised.1)
}

pub(super) fn customers(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for commitment in &input.commitments {
        let mut days = 0_u8;
        let mut outside = false;
        for local in body
            .locals
            .iter()
            .filter(|l| l.symbol == commitment.service)
        {
            for stop in local.stops.iter().filter(|s| s.customer == commitment.site) {
                if within(stop.window, commitment.window) {
                    days |= local.days.get();
                } else {
                    outside = true;
                }
            }
        }
        let shortage = i128::from(commitment.days_per_week) - i128::from(days.count_ones());
        if outside || shortage > 0 {
            out.add(
                &[commitment.customer],
                shortage.max(1),
                Unit::Count,
                Some(RepairHint::Reassign),
            );
        }
    }
}
