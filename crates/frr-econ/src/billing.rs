//! Earn a through charge on a completed synthetic terminal delivery.
//! The final arrival proves carriage. Other services require separate facts.
pub mod book;

use crate::{
    identity,
    pricing::{ChargeCode, ChargeLine, GapReason, PricingGap, RateCard, Service, price_episode},
    shipment::ShipmentRecord,
};
use frr_core::{
    Digest,
    key::{ChargeId, EventKey, PartyId, QuoteRef, ShipmentId},
    time::Tick,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletedWork {
    pub kind: Service,
    pub units: u32,
    pub at_ms: Tick,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detention {
    pub placed_ms: Tick,
    pub released_ms: Tick,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Delivery {
    pub shipment: ShipmentId,
    pub car: u64,
    pub revision: u16,
    pub itinerary: Digest,
    pub arrival: EventKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommercialTrigger {
    pub charge: ChargeId,
    pub shipment: ShipmentId,
    pub quote: QuoteRef,
    pub car: u64,
    pub payer: PartyId,
    pub leg: String,
    pub itinerary: Digest,
    pub revision: u16,
    pub arrival: EventKey,
    pub earned_ms: Tick,
    pub line: ChargeLine,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Invoice {
    pub charges: Vec<CommercialTrigger>,
    pub gaps: Vec<PricingGap>,
}

pub(super) fn charge_id(
    shipment: ShipmentId,
    quote: QuoteRef,
    car: u64,
    code: ChargeCode,
) -> ChargeId {
    let hash = identity("frr-econ/charge/v1", (shipment, quote, car, code));
    ChargeId::new_checked(crate::short_id(hash))
}

/// Stable open-item reference for a quoted service. Naming the leg does
/// not establish that the service was performed or a charge was earned.
pub fn charge_leg(record: &ShipmentRecord, car: u64, code: ChargeCode) -> String {
    format!(
        "{}:{}:{}:{}:{}",
        record.quote.carrier.get(),
        record.quote.rfq.shipper.get(),
        record.ack.request,
        car,
        code.as_str()
    )
}

/// Price one car on the active itinerary. Work and release evidence beyond
/// the horizon must have no effect on this invoice. Repricing a longer
/// prefix retains the charge identity of every previously earned component.
pub fn invoice(
    record: &ShipmentRecord,
    card: &RateCard,
    delivery: Delivery,
    work: &[CompletedWork],
    detention: Option<Detention>,
    horizon: Tick,
) -> Result<Invoice, String> {
    let q = record.quote;
    if record.order.shipment != delivery.shipment || card.digest() != q.instrument {
        return Err("shipment or instrument differs from the committed order".into());
    }
    if delivery.arrival.t > horizon || delivery.arrival.t < record.ack.committed_by.t {
        return Err("arrival outside the observed shipment history".into());
    }
    let mut handled = BTreeMap::new();
    for row in work.iter().filter(|row| row.at_ms <= horizon) {
        if row.at_ms < record.ack.committed_by.t
            || !card.accessorials.iter().any(|term| term.kind == row.kind)
            || handled.insert(ChargeCode::from(row.kind), row).is_some()
        {
            return Err("unbound, premature or duplicate handling evidence".into());
        }
    }
    let detention = detention.filter(|d| d.released_ms <= horizon);
    if let Some(d) = detention {
        if d.placed_ms < delivery.arrival.t
            || d.released_ms < d.placed_ms
            || card.demurrage.is_none()
        {
            return Err(
                "detention needs a quoted term and ordered arrival, placement and release".into(),
            );
        }
    }
    let priced = price_episode(
        card,
        detention.map(|d| (d.placed_ms.get(), d.released_ms.get())),
    );
    let mut invoice = Invoice {
        charges: Vec::new(),
        gaps: priced.gaps,
    };
    for line in priced.lines {
        let earned_ms = match line.code {
            ChargeCode::Linehaul | ChargeCode::Fuel => delivery.arrival.t,
            ChargeCode::Demurrage => {
                detention
                    .expect("priced only for a resolved pair")
                    .released_ms
            }
            code => {
                let Some(row) = handled.get(&code) else {
                    invoice.gaps.push(PricingGap {
                        code,
                        reason: GapReason::MissingHandlingUnits,
                    });
                    continue;
                };
                if line.basis != (crate::pricing::BilledBasis::Handling { units: row.units }) {
                    return Err("handling quantity differs from the agreed service".into());
                }
                row.at_ms.max(delivery.arrival.t)
            }
        };
        // One obligation per shipment, car and code. Neither a reroute nor a
        // delay creates another liability for the same service.
        let charge = charge_id(delivery.shipment, q.id, delivery.car, line.code);
        let leg = charge_leg(record, delivery.car, line.code);
        invoice.charges.push(CommercialTrigger {
            charge,
            shipment: delivery.shipment,
            quote: q.id,
            car: delivery.car,
            payer: q.rfq.shipper,
            leg,
            itinerary: delivery.itinerary,
            revision: delivery.revision,
            arrival: delivery.arrival,
            earned_ms,
            line,
        });
    }
    Ok(invoice)
}
