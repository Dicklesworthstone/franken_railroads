//! Public-use waybills, annual mileage/equipment/fuel and dated rate sheets.
//! Sampling fractions, band sizes and rounding here are discovery rules.
//! Private columns are discarded during decoding, before grouping.
use super::*;
use serde::de::IgnoredAny;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Shipment {
    waybill: u64,
    origin_county: u32,
    destination_county: u32,
    stcc: u32,
    cars: u32,
    revenue_cents: u64,
    #[serde(rename = "route")]
    _route: Option<IgnoredAny>,
    #[serde(rename = "shipper")]
    _shipper: Option<IgnoredAny>,
    #[serde(rename = "private_rate")]
    _private_rate: Option<IgnoredAny>,
}

pub(super) fn puws(input: Vec<Shipment>) -> ResultOf<Rows> {
    let mut bills = BTreeMap::new();
    for s in input {
        valid(
            s.cars > 0
                && s.waybill != 0
                && (1..10_000_000).contains(&s.stcc)
                && [s.origin_county, s.destination_county]
                    .into_iter()
                    .all(|n| (1000..=99999).contains(&n)),
        )?;
        let key = (s.origin_county, s.destination_county, s.stcc);
        let (identity, cars, revenue) = bills.entry(s.waybill).or_insert((key, 0, 0));
        valid(*identity == key)?;
        add(cars, u64::from(s.cars))?;
        add(revenue, s.revenue_cents)?;
    }
    // A systematic draw in stable bill order within each car-count stratum.
    // The inverse inclusion probability applies to the whole bill.
    let mut positions = [0_usize; 2];
    let mut out = vec![];
    for ((from, to, stcc), cars, cents) in bills.into_values() {
        let bin = usize::from(cars >= 5);
        let every = [2, 1][bin];
        let take = positions[bin].is_multiple_of(every);
        positions[bin] += 1;
        if take {
            out.push(json!({"cars":cars,"expansion":every,"origin_state":from/1000,
                "destination_state":to/1000,"commodity":stcc/100_000,"revenue_band_usd_1000":cents/100_000}));
        }
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Track {
    Road,
    SecondMain,
    OtherMain,
    Passing,
    Crossover,
    Turnout,
    WaySwitching,
    YardSwitching,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Annual {
    Track {
        reporter: u32,
        operator: u32,
        state: u8,
        class: u8,
        joint: bool,
        track: Track,
        mm: u64,
    },
    Equipment {
        reporter: u32,
        held_by: u32,
        category: u16,
        count: u32,
    },
    Fuel {
        reporter: u32,
        consumed_by: u32,
        freight: bool,
        gallons: u64,
    },
}

pub(super) fn road(input: Vec<Annual>) -> ResultOf<Rows> {
    let mut system = BTreeMap::<_, [u64; 6]>::new();
    let mut states = BTreeMap::new();
    let mut equipment = BTreeMap::new();
    let mut fuel = BTreeMap::new();
    for row in input {
        match row {
            Annual::Track {
                reporter,
                operator,
                state,
                class,
                joint,
                track,
                mm,
            } => {
                valid((1..=5).contains(&class) && mm > 0 && state > 0)?;
                if reporter != operator {
                    continue;
                }
                let column = match track {
                    Track::Road => {
                        add(
                            states.entry((reporter, state, class, joint)).or_default(),
                            mm,
                        )?;
                        0
                    }
                    Track::SecondMain => 1,
                    Track::OtherMain => 2,
                    Track::Passing | Track::Crossover | Track::Turnout => 3,
                    Track::WaySwitching => 4,
                    Track::YardSwitching => 5,
                };
                add(
                    &mut system.entry((reporter, class, joint)).or_default()[column],
                    mm,
                )?;
            }
            Annual::Equipment {
                reporter,
                held_by,
                category,
                count,
            } if reporter == held_by => {
                add(
                    equipment.entry((reporter, category)).or_default(),
                    u64::from(count),
                )?;
            }
            Annual::Fuel {
                reporter,
                consumed_by,
                freight: true,
                gallons,
            } if reporter == consumed_by => {
                add(fuel.entry(reporter).or_default(), gallons)?;
            }
            _ => {}
        }
    }
    let mut out = vec![];
    for ((reporter, class, joint), totals) in system {
        let miles = totals
            .into_iter()
            .map(miles_thousandths)
            .collect::<ResultOf<Vec<_>>>()?;
        out.push(json!({"schedule":700,"reporter":reporter,"class":class,"joint":joint,"miles_x1000":miles}));
    }
    for ((reporter, state, class, joint), mm) in states {
        out.push(
            json!({"schedule":702,"reporter":reporter,"class":class,"joint":joint,
            "state":state,"road_miles_x1000":miles_thousandths(mm)?}),
        );
    }
    for ((reporter, category), count) in equipment {
        out.push(json!({"schedule":710,"reporter":reporter,"category":category,"count":count}));
    }
    for (reporter, gallons) in fuel {
        out.push(json!({"schedule":750,"reporter":reporter,"freight_gallons":gallons}));
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Term {
    Public {
        carrier: u32,
        tariff: u32,
        from_ms: i64,
        until_ms: i64,
        cents: u64,
        surcharge_cents: u64,
    },
    Negotiated {
        #[serde(rename = "contract")]
        _contract: IgnoredAny,
    },
    Fcs {
        carrier: u32,
        period: u32,
        commodity: u16,
        tons: u64,
        receipts_cents: u64,
    },
}

pub(super) fn tariffs(input: Vec<Term>, w: &ReportWindow) -> ResultOf<Rows> {
    let mut terms = BTreeMap::new();
    let mut statistics = BTreeMap::new();
    for row in input {
        match row {
            Term::Public {
                carrier,
                tariff,
                from_ms,
                until_ms,
                cents,
                surcharge_cents,
            } => {
                valid(from_ms < until_ms)?;
                if (from_ms..until_ms).contains(&w.release_cut_ms) {
                    let old = terms.insert(
                        (carrier, tariff),
                        (from_ms, until_ms, cents, surcharge_cents),
                    );
                    valid(old.is_none())?;
                }
            }
            Term::Negotiated { .. } => {}
            Term::Fcs {
                carrier,
                period,
                commodity,
                tons,
                receipts_cents,
            } => {
                let (mass, revenue) = statistics
                    .entry((carrier, period, commodity))
                    .or_insert((0, 0));
                add(mass, tons)?;
                add(revenue, receipts_cents)?;
            }
        }
    }
    let mut out = vec![];
    for ((carrier, tariff), (from_ms, until_ms, cents, surcharge_cents)) in terms {
        out.push(
            json!({"carrier":carrier,"tariff":tariff,"from_ms":from_ms,"until_ms":until_ms,
            "cents":cents,"surcharge_cents":surcharge_cents}),
        );
    }
    for ((carrier, period, commodity), (tons, cents)) in statistics {
        out.push(json!({"carrier":carrier,"period":period,"commodity":commodity,"tons":tons,"receipts_cents":cents}));
    }
    Ok(out)
}
