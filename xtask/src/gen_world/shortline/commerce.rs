//! Bind the synthetic tariff and contract at quotation. Detention belongs
//! to D7 and requires the evidence of actual notice, placement and release.
use frr_core::{
    Digest,
    key::{EntityKey, EventKey, Phase},
    money::Currency,
    time::{Tick, TickInterval},
};
use frr_econ::pricing::{CarrierClass, Demurrage, RateBasis, RateCard, price_episode};
use frr_econ::{
    quote::{Lane, QuoteAcceptance, Rfq, Terms},
    shipment::{Book as ShipmentBook, CarRequest, ShipmentRecord},
};
use frr_gen::generated::{
    GeneratedTables,
    shortline::{INSTRUMENT_BOOK, ShortlineSetup},
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Book {
    schema_version: u16,
    currency: Currency,
    tariff: Tariff,
    contract: Contract,
    demurrage: Instrument,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tariff {
    cents_per_ton: u64,
    minimum_tons: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    cents_per_car: u64,
    excludes_fuel: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Instrument {
    id: u32,
    version: u32,
    terms: Demurrage,
}

impl Book {
    pub(super) fn load(setup: &ShortlineSetup) -> Result<Self, String> {
        let book: Self = toml::from_str(INSTRUMENT_BOOK)
            .map_err(|e| format!("invalid Shortline instruments: {e}"))?;
        if Digest::hash(INSTRUMENT_BOOK.as_bytes()) != setup.instrument_book
            || book.schema_version != 1
            || book.currency != setup.currency
            || book.currency != Currency::Usd
            || book.demurrage.id != setup.demurrage.id.get()
            || book.demurrage.version != setup.demurrage.version
            || book.demurrage.terms.serving_class != Some(CarrierClass::ClassIII)
            || book.demurrage.terms.notice_ms.is_some()
            || book.tariff.cents_per_ton == 0
            || book.tariff.minimum_tons == 0
            || book.contract.cents_per_car == 0
            || !book.contract.excludes_fuel
        {
            return Err("unbound Shortline rate or notice asserted by tariff".into());
        }
        Ok(book)
    }

    pub(super) fn options(&self, weight_kg: u32) -> [RateCard; 2] {
        [
            RateBasis::PerTon {
                cents: self.tariff.cents_per_ton,
                weight_kg,
                minimum_tons: self.tariff.minimum_tons,
            },
            RateBasis::PerCar {
                cents: self.contract.cents_per_car,
            },
        ]
        .map(|basis| RateCard {
            linehaul: Some(basis),
            escalator: None,
            fuel: None,
            accessorials: Vec::new(),
            demurrage: Some(self.demurrage.terms),
        })
    }

    pub(super) fn offers(&self, t: &GeneratedTables) -> Result<Vec<[RateCard; 2]>, String> {
        if t.orders.is_empty() || t.orders.len() != t.network.customers.len() {
            return Err("incomplete Shortline demand".into());
        }
        t.orders
            .iter()
            .map(|row| {
                let cards = self.options(row.value.load_kg);
                if row.value.load_kg == 0
                    || cards[0].digest() == cards[1].digest()
                    || cards
                        .iter()
                        .any(|card| price_episode(card, None).total_cents.is_none_or(|c| c == 0))
                {
                    return Err("local shipment missing priced tariff or contract".into());
                }
                Ok(cards)
            })
            .collect()
    }
}

/// Full acknowledged demand retained by the evaluator for named supply,
/// dated trip selection and billing. A quote alone earns no revenue.
pub(super) struct Booking {
    pub site: EntityKey,
    pub car: EntityKey,
    pub kg: u64,
    pub due: Tick,
    pub terms: RateCard,
    pub accepted: QuoteAcceptance,
    pub request: CarRequest,
    pub record: ShipmentRecord,
}

impl Book {
    pub(super) fn intake(
        &self,
        t: &GeneratedTables,
        s: &ShortlineSetup,
    ) -> Result<Vec<Booking>, String> {
        let offers = self.offers(t)?;
        let count = u32::try_from(offers.len()).map_err(|_| "too many shipments")?;
        let intake = &s.intake;
        let decision = intake.slot(0, count).map_err(|e| e.to_string())?;
        let at =
            |part: i64| Tick::new(decision.start.get() + part * (i64::from(intake.slot_ms) / 4));
        let carrier = t
            .legs
            .first()
            .ok_or("no Shortline operating carrier")?
            .spec()
            .operating_carrier;
        let mut book = ShipmentBook::new(carrier);
        let mut seen = BTreeSet::new();
        let mut orders = Vec::new();
        for (row, [tariff, contract]) in t.orders.iter().zip(offers) {
            let order = &row.value;
            let spur = s
                .local
                .spurs
                .iter()
                .find(|spur| spur.site == order.destination && spur.car == order.car)
                .ok_or("unknown Shortline shipment destination")?;
            if order.origin != s.lead.start.target || !seen.insert(spur.customer) {
                return Err("wrong origin or duplicate customer".into());
            }
            let window = intake
                .slot(spur.ordinal, count)
                .map_err(|e| e.to_string())?;
            let origin = s.yard().spec.id.get();
            let lane = Lane {
                site: spur.customer,
                origin,
                destination: origin
                    .checked_add(spur.ordinal)
                    .ok_or("customer endpoint overflow")?,
                car_type: intake.car_type,
            };
            let rfq = Rfq {
                id: spur.rfq,
                shipper: spur.shipper,
                lane,
                cars: 1,
                delivered_ms: decision.start,
                reply_by_ms: decision.end,
            };
            let terms = Terms {
                valid: decision,
                order_window: decision,
                service_window: TickInterval {
                    start: window.start,
                    end: order.due,
                },
            };
            let card = if intake.contract(spur.ordinal) {
                contract
            } else {
                tariff
            };
            let quote = book
                .release_sim(rfq, terms, &card, at(1))
                .map_err(|e| format!("Shortline quote: {e:?}"))?;
            let reserve = t
                .private_reserve_minor
                .iter()
                .find(|p| p.key == spur.site)
                .ok_or("missing private purchase limit")?;
            if quote.per_car_cents != u64::from(order.rate_minor)
                || quote.per_car_cents > u64::from(reserve.value)
                || order.due <= spur.arrival
            {
                return Err("unacceptable Shortline price or service obligation".into());
            }
            let accepted = book
                .accept(quote.id, spur.shipper, at(2), 1)
                .map_err(|e| format!("Shortline quote acceptance: {e:?}"))?;
            let request = CarRequest {
                id: spur.rfq.get(),
                quote: quote.id,
                lane,
                count: 1,
                window,
            };
            let event = EventKey {
                t: at(3),
                phase: Phase::Decision,
                round: 0,
                origin: spur.site,
                target: order.origin,
                oseq: 1,
            };
            let record = book
                .order(spur.shipper, request, event)
                .map_err(|e| format!("Shortline car request: {e:?}"))?;
            if book.remaining(quote.id) != Some(0) || record.quote != quote {
                return Err("incomplete Shortline order debit".into());
            }
            orders.push(Booking {
                site: spur.site,
                car: spur.car,
                kg: u64::from(order.load_kg),
                due: order.due,
                terms: card,
                accepted,
                request,
                record,
            });
        }
        Ok(orders)
    }
}
