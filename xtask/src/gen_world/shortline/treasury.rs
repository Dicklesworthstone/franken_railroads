//! Freight is earned at the witnessed customer spot. The partner fee is due
//! at confirmed receipt and wages accrue at release. Only the two scripted
//! transfers move cash. Application is a later, independently dated event.
use super::{commerce::Booking, itinerary::Trips, local::Labour, supply::Supply};
use frr_core::{Digest, ids::EvidenceCutId, time::Tick};
use frr_econ::{
    billing::{
        book::{Book, DeliveryEvidence},
        charge_leg,
    },
    pricing::ChargeCode,
};
use frr_gen::{
    generated::shortline::{
        ShortlineSetup,
        local::{Classified, DeliveryRun, ExchangeReceipt},
    },
    world::AnswerKey,
};
use frr_ledger::{Management, Recognition, Settlement, Statement, project};
use std::collections::BTreeSet;

pub(super) struct Freight {
    charges: Vec<Recognition>,
    collecting: usize,
}

impl Freight {
    pub(super) fn len(&self) -> usize {
        self.charges.len()
    }
}

pub(super) fn invoice(
    s: &ShortlineSetup,
    resources: Digest,
    bookings: &[Booking],
    supply: &Supply,
    plans: &Trips,
    yard: &Classified<'_>,
    run: &DeliveryRun,
) -> Result<Freight, String> {
    let n = bookings.len();
    if n == 0
        || [
            s.local.spurs.len(),
            supply.loaded.len(),
            plans.plans.len(),
            run.trips.len(),
        ]
        .iter()
        .any(|&count| count != n)
        || !plans.missed.is_empty()
    {
        return Err("incomplete commercial delivery set".into());
    }
    let mut seen = BTreeSet::new();
    let mut charges = Vec::new();
    let mut collecting = None;
    for work in &run.trips {
        let (key, call) = yard
            .placement(work)
            .map_err(|_| "unverified commercial placement")?;
        let car = call.car;
        let b = bookings
            .iter()
            .find(|b| b.car == car)
            .ok_or("no booking for placed car")?;
        let spur = s
            .local
            .spurs
            .iter()
            .find(|r| r.car == car && r.site == b.site && r.customer == call.customer)
            .ok_or("delivery to another customer")?;
        let shipment = b.record.order.shipment;
        let loaded = supply
            .loaded
            .get(&car)
            .ok_or("no loading for delivered car")?;
        let trip = plans
            .plans
            .get(&car)
            .ok_or("no checked trip for delivered car")?;
        if !seen.insert(car)
            || loaded.car() != car
            || loaded.shipment() != shipment
            || loaded.destination() != b.request.lane.destination
            || loaded.payer() != spur.shipper
            || loaded.load_kg() != b.kg
            || trip.trip.car != car
            || trip.trip.shipment != shipment
            || trip.receipt.input != EvidenceCutId::from_digest(resources)
            || trip.trip.digest() != trip.receipt.itinerary
            || trip.trip.planned_delivery != work.departed.t
            || key.t >= b.due
        {
            return Err("duplicate, late or mismatched delivery".into());
        }
        let source = Digest::hash(
            &serde_json::to_vec(&(
                "frr.gen.shortline.placed/v1",
                resources,
                loaded.identity(),
                trip.receipt.checked_path,
                shipment,
                car,
                call.customer,
                call.track,
                key,
            ))
            .map_err(|e| e.to_string())?,
        );
        let evidence = DeliveryEvidence {
            shipment,
            car,
            destination: loaded.destination(),
            occurred_ms: key.t,
            recorded_by: key,
            source,
        };
        let mut book = Book::new(b.record, &b.terms, &[car])
            .map_err(|e| format!("Shortline billing scope: {e:?}"))?;
        let bill = book
            .earn(evidence, Tick::new(s.settlement.closes_ms[0]))
            .map_err(|e| format!("Shortline billing: {e:?}"))?;
        // Both Shortline instruments quote a single linehaul. No detention
        // charge can be inferred from a spot or a promised release.
        let [charge] = bill.charges.as_slice() else {
            return Err("unexpected Shortline freight component".into());
        };
        if charge.line.code != ChargeCode::Linehaul
            || charge.payer != spur.shipper
            || charge.line.amount_cents != b.record.quote.per_car_cents
            || book.active_total_cents() != u128::from(bill.total_cents)
        {
            return Err("freight differs from accepted obligation".into());
        }
        if spur.ordinal == s.settlement.collecting_site
            && collecting.replace(charges.len()).is_some()
        {
            return Err("duplicate customer remittance".into());
        }
        charges.push(Recognition {
            leg: charge_leg(&b.record, car.serial(), charge.line.code),
            party: format!("shipper:{}", charge.payer.get()),
            family: "linehaul".into(),
            at_ms: key.t.get(),
            cents: i64::try_from(bill.total_cents).map_err(|_| "freight overflow")?,
        });
    }
    Ok(Freight {
        charges,
        collecting: collecting.ok_or("no billed shipper for settlement")?,
    })
}

fn cash(
    transfer: &str,
    leg: &Recognition,
    at_ms: i64,
    cents: i64,
    applied_ms: i64,
) -> Result<[Settlement; 2], String> {
    let amount = cents.checked_abs().ok_or("invalid transfer magnitude")?;
    if cents.signum() != leg.cents.signum()
        || amount == 0
        || cents.unsigned_abs() >= leg.cents.unsigned_abs()
        || at_ms <= leg.at_ms
        || applied_ms <= at_ms
    {
        return Err("expected a dated partial settlement against this item".into());
    }
    Ok([
        Settlement::CashMoved {
            transfer: transfer.into(),
            party: leg.party.clone(),
            at_ms,
            cents,
        },
        Settlement::CashApplied {
            id: format!("apply:{transfer}"),
            transfer: transfer.into(),
            leg: leg.leg.clone(),
            at_ms: applied_ms,
            cents: amount,
        },
    ])
}

pub(super) fn close(
    s: &ShortlineSetup,
    answer: &AnswerKey<'_>,
    yard: &Classified<'_>,
    handoff: &ExchangeReceipt,
    labour: &Labour,
    freight: Freight,
) -> Result<Statement, String> {
    let terms = s.settlement;
    let [first, end] = terms.closes_ms;
    let binding = answer
        .carriers
        .resolve(handoff.from, s.lead.start.t)
        .ok_or("missing operating firm at opening")?;
    let mut balances = answer
        .initial_cash
        .opening_cash
        .iter()
        .filter(|(firm, _)| *firm == binding.firm);
    let &(_, opening) = balances
        .next()
        .ok_or("no opening cash for local railroad")?;
    if balances.next().is_some()
        || opening.currency() != s.currency
        || handoff.attempt != s.exchange.attempt
        || handoff.lineage != s.exchange.lineage
        || handoff.to != s.exchange.receiver
        || handoff.confirmed.t > handoff.cutoff
        || yard.yard().custody_due(handoff.car, handoff.lineage)
            != Some((handoff.attempt, handoff.confirmed))
    {
        return Err("unverified opening cash or custody event".into());
    }
    let partner = Recognition {
        leg: format!(
            "receipt:{}:{}",
            handoff.attempt.get(),
            handoff.lineage.get()
        ),
        party: format!("partner:{}", handoff.to.get()),
        family: "interchange".into(),
        at_ms: handoff.confirmed.t.get(),
        cents: -i64::try_from(s.exchange.receipt_cents).map_err(|_| "partner fee overflow")?,
    };
    let mut events = freight.charges;
    let collected = cash(
        "customer",
        &events[freight.collecting],
        terms.received_ms,
        terms.received_cents,
        terms.applied_ms,
    )?;
    let paid = cash(
        "partner",
        &partner,
        terms.paid_ms,
        terms.paid_cents.checked_neg().ok_or("payment overflow")?,
        terms.applied_ms,
    )?;
    events.push(partner);
    if !labour.pricing.gaps.is_empty()
        || !labour.pricing.pending.is_empty()
        || labour.pricing.charges.is_empty()
    {
        return Err("unknown accrued wages".into());
    }
    for row in &labour.pricing.charges {
        if row.duty.train != s.lead.train || row.earned_at <= handoff.confirmed.t || row.cents <= 0
        {
            return Err("unreleased or foreign duty".into());
        }
        events.push(Recognition {
            leg: row.leg.clone(),
            party: format!("employee:{}", row.duty.employee.serial()),
            family: "crew".into(),
            at_ms: row.earned_at.get(),
            cents: -row.cents,
        });
    }
    let opening_cash_cents =
        i64::try_from(opening.minor()).map_err(|_| "opening balance overflow")?;
    let management = Management {
        opening_cash_cents,
        close_ms: terms.closes_ms.to_vec(),
        settlements: collected.into_iter().chain(paid).collect(),
    };
    let statement = project(&management, &events, end)?;
    let [earned, settled] = statement.periods.as_slice() else {
        return Err("incomplete management closes".into());
    };
    let before = project(&management, &events, first)?;
    let cash = i128::from(opening_cash_cents) + i128::from(terms.received_cents)
        - i128::from(terms.paid_cents);
    if before.periods.as_slice() != std::slice::from_ref(earned)
        || earned.open_items.len() != events.len()
        || !earned.settlements.is_empty()
        || earned.closing_cash_cents != opening_cash_cents
        || settled.opening_cash_cents != opening_cash_cents
        || settled.receipts_cents != terms.received_cents
        || settled.payments_cents != terms.paid_cents
        || cash != i128::from(settled.closing_cash_cents)
        || !settled.unapplied.is_empty()
        || settled.open_items.len() != events.len()
        || settled.open_items.iter().any(|r| {
            r.closing_cents == 0
                || r.recognized_cents != 0
                || r.written_off_cents != 0
                || i128::from(r.opening_cents) - i128::from(r.cash_applied_cents)
                    != i128::from(r.closing_cents)
        })
    {
        return Err("Shortline cash or outstanding settlement disagreement".into());
    }
    Ok(statement)
}
