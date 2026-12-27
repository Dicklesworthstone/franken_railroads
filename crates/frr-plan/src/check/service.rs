//! Static restrictions on service declarations and the supplied consist.
//! Dated traversal rights, T2a ratings and HOS remain separate checks.
use super::{
    CheckInput, Duty, Position, RepairHint, ServiceFacts, TrackUse, admission::Findings,
    registry::Unit,
};
use crate::schema::{LocoCycle, NodeRef, OperatingPlanBody, ResourceRef, TrainService, WeekTime};
use frr_core::{key::EntityKey, time::TickInterval};
use std::collections::{BTreeMap, BTreeSet};

fn services<'a>(
    body: &'a OperatingPlanBody,
    input: &'a CheckInput,
) -> impl Iterator<Item = (&'a TrainService, &'a ServiceFacts)> {
    body.services.iter().filter_map(|s| {
        input
            .services
            .iter()
            .find(|f| f.symbol == s.symbol)
            .map(|f| (s, f))
    })
}

pub(super) fn rights(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let mut required = BTreeSet::new();
    for s in &body.services {
        if !required.insert(s.symbol) || s.days == 0 || s.days > 127 || s.route.is_empty() {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for facts in &input.services {
        if !required.remove(&facts.symbol) {
            out.reassign(facts.train);
        }
    }
    if !required.is_empty() {
        out.add(&[], required.len() as i128, Unit::Count, None);
    }
    for (s, facts) in services(body, input) {
        if facts.route.iter().any(|r| r.length_mm == 0)
            || !s
                .route
                .iter()
                .copied()
                .eq(facts.route.iter().map(|r| r.segment))
            || s.route.iter().any(|seg| !facts.authorized.contains(seg))
        {
            out.reassign(facts.train);
        }
    }
}

pub(super) fn length(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for (s, facts) in services(body, input) {
        let actual: i128 = facts.consist.iter().map(|v| i128::from(v.length_mm)).sum();
        let limit = i128::from(s.max_length_mm);
        if actual > limit {
            out.add(
                &[facts.train],
                actual - limit,
                Unit::Mm,
                Some(RepairHint::Reassign),
            );
        }
        if s.stops.len() < 2 || facts.consist.iter().any(|v| v.length_mm == 0) {
            out.reassign(facts.train);
        }
        // Terminal evidence is mandatory even for a service with no meets.
        for (stop, departure) in [(s.stops.first(), true), (s.stops.last(), false)] {
            if let Some(NodeRef::Yard(yard)) = stop.map(|t| t.at)
                && !facts.clearances.iter().any(|c| match c.role {
                    TrackUse::Departure(y) => departure && y == yard,
                    TrackUse::Receiving(y) => !departure && y == yard,
                    TrackUse::Meet => false,
                })
            {
                out.reassign(facts.train);
            }
        }
        for track in &facts.clearances {
            if s.max_length_mm > track.clear_mm {
                out.add(
                    &[facts.train, track.resource],
                    limit - i128::from(track.clear_mm),
                    Unit::Mm,
                    Some(RepairHint::AddCapacity {
                        resource: ResourceRef::Track(track.track),
                    }),
                );
            }
        }
    }
}

pub(super) fn mass(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for (s, facts) in services(body, input) {
        let gross: i128 = facts.consist.iter().map(|v| i128::from(v.gross_kg)).sum();
        let excess = gross - i128::from(s.max_gross_kg);
        if excess > 0 {
            out.add(&[facts.train], excess, Unit::Kg, Some(RepairHint::Reassign));
        }
    }
}

pub(super) fn standards(body: &OperatingPlanBody, _: &CheckInput, out: &mut Findings<'_>) {
    for standard in &body.standards {
        if standard.min_ms.get() < 0 {
            out.add(&[], -i128::from(standard.min_ms.get()), Unit::Ms, None);
        }
    }
}

pub(super) fn districts(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    for (s, facts) in services(body, input) {
        if !s.crew_districts.is_empty()
            && (body.crew.is_none()
                || s.crew_districts
                    .iter()
                    .any(|d| !facts.covered_districts.contains(&d.0)))
        {
            out.reassign(facts.train);
        }
    }
}

/// Weekly intervals may cross the Sunday/Monday boundary. Adjacent
/// half-open windows do not overlap. Zero width means no scheduled time.
pub(super) fn offset(from: WeekTime, to: WeekTime) -> u32 {
    const WEEK: u32 = 604_800_000;
    (to.get() + WEEK - from.get()) % WEEK
}

fn overlaps(a: TickInterval, b: TickInterval) -> bool {
    a.start < b.end && b.start < a.end
}

fn power_class(facts: &ServiceFacts, cycle: &LocoCycle) -> bool {
    let mut required = BTreeMap::<u16, u64>::new();
    for &(class, qty) in &cycle.consist.mix {
        if qty == 0 {
            return false;
        }
        *required.entry(class).or_default() += u64::from(qty);
    }
    let mut present = BTreeMap::<u16, u64>::new();
    for v in &facts.consist {
        if let Position::Locomotive { class } = v.position {
            *present.entry(class).or_default() += 1;
        }
    }
    cycle.sets > 0
        && !present.is_empty()
        && present == required
        && facts.route.iter().all(|segment| {
            (!cycle.consist.dp || segment.distributed_power)
                && present.keys().all(|c| segment.classes.contains(c))
        })
}

fn longest_gap(body: &OperatingPlanBody, facts: &ServiceFacts) -> Option<i128> {
    let mut pads = BTreeSet::new();
    for stop in body
        .power
        .fueling
        .iter()
        .filter(|s| s.service == facts.symbol)
    {
        if stop.min_ml_after < 0 || !pads.insert(stop.at) {
            return None;
        }
    }
    let (mut longest, mut distance) = (0, 0);
    for segment in &facts.route {
        distance += i128::from(segment.length_mm);
        longest = longest.max(distance);
        if let Some(pad) = segment.pad_after
            && pads.remove(&pad)
        {
            distance = 0;
        }
    }
    pads.is_empty().then_some(longest)
}

fn availability(facts: &ServiceFacts, duty: &Duty, gap: i128, out: &mut Findings<'_>) {
    let id = duty.locomotive;
    if duty.window.start >= duty.window.end
        || duty
            .shop
            .iter()
            .any(|w| w.start >= w.end || overlaps(*w, duty.window))
    {
        out.reassign(id);
    }
    if duty.inspection_due < duty.window.end {
        out.add(
            &[id],
            i128::from(duty.window.end.get()) - i128::from(duty.inspection_due.get()),
            Unit::Ms,
            Some(RepairHint::Reassign),
        );
    }
    let excess = gap - i128::from(duty.fuel_range_mm);
    if excess > 0 {
        out.add(
            &[id, facts.train],
            excess,
            Unit::Mm,
            Some(RepairHint::Reassign),
        );
    }
}

fn engines(facts: &ServiceFacts) -> BTreeSet<EntityKey> {
    facts
        .consist
        .iter()
        .filter_map(|v| matches!(v.position, Position::Locomotive { .. }).then_some(v.key))
        .collect()
}

fn check_shops(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let mut reserved = BTreeMap::<EntityKey, Vec<TickInterval>>::new();
    for window in &body.power.shop {
        if window.sets == 0
            || window.from == window.to
            || !input.shop_bookings.iter().any(|b| b.declaration == *window)
        {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for booking in &input.shop_bookings {
        let interval = booking.interval;
        if interval.start >= interval.end
            || !body.power.shop.contains(&booking.declaration)
            || booking.sets.len() != usize::from(booking.declaration.sets)
            || booking.sets.iter().any(Vec::is_empty)
        {
            out.add(&[], 1, Unit::Count, None);
            continue;
        }
        for &engine in booking.sets.iter().flatten() {
            let prior = reserved.entry(engine).or_default();
            if prior.iter().any(|p| overlaps(*p, interval)) {
                out.reassign(engine);
            }
            prior.push(interval);
        }
    }
    for duty in input.services.iter().flat_map(|s| &s.duties) {
        if reserved
            .get(&duty.locomotive)
            .is_some_and(|windows| windows.iter().any(|w| overlaps(*w, duty.window)))
        {
            out.reassign(duty.locomotive);
        }
    }
}

pub(super) fn locomotives(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    check_shops(body, input, out);
    for stop in &body.power.fueling {
        if !body.services.iter().any(|s| s.symbol == stop.service) {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for cycle in &body.power.cycles {
        if cycle.legs.is_empty() {
            out.add(&[], 1, Unit::Count, None);
        }
        for &(symbol, day) in &cycle.legs {
            if day.0 >= 7
                || !body
                    .services
                    .iter()
                    .any(|s| s.symbol == symbol && s.days & (1 << day.0) != 0)
            {
                out.add(&[], 1, Unit::Count, None);
            }
        }
    }
    for (s, facts) in services(body, input) {
        let Some(gap) = longest_gap(body, facts) else {
            out.reassign(facts.train);
            continue;
        };
        let engines = engines(facts);
        if engines.is_empty()
            || facts
                .consist
                .iter()
                .map(|c| c.key)
                .collect::<BTreeSet<_>>()
                .len()
                != facts.consist.len()
        {
            out.reassign(facts.train);
        }
        let mut assigned = BTreeSet::new();
        for cycle in &body.power.cycles {
            for &(symbol, day) in &cycle.legs {
                if symbol != s.symbol {
                    continue;
                }
                if !assigned.insert(day) || !power_class(facts, cycle) {
                    out.reassign(facts.train);
                }
                let mut missing = engines.clone();
                for duty in facts.duties.iter().filter(|d| d.day == day) {
                    if !missing.remove(&duty.locomotive) {
                        out.reassign(duty.locomotive);
                    }
                    availability(facts, duty, gap, out);
                }
                for id in missing {
                    out.reassign(id);
                }
            }
        }
        if (0..7).any(|day| {
            s.days & (1 << day) != 0 && !assigned.contains(&crate::schema::DayIndex(day))
        }) || facts.duties.iter().any(|d| !assigned.contains(&d.day))
        {
            out.reassign(facts.train);
        }
    }
}
