//! The seven-day child shares the topology writer, yard, terms and family
//! draw with Shortline-1. All rows still enter the nine BD-0328 tables.
use super::{
    Card, DAY, Digest, EntityKey, GeneratedTables, Order, Row, ShortlineCards, WorldError, invalid,
    root,
};
use crate::card::FxPathCard;
use frr_core::{ContentHash, money::Currency, time::Tick};
use serde::{Deserialize, Serialize};

pub const ID: &str = "gen:shortline-mini/v1";
pub const DAYS: u8 = 7;
pub(super) const CAR_MM: u64 = 18_000;
const SOURCE: &str = include_str!("../../cards/shortline-mini-v1.toml");

/// DESIGN. Each RFQ covers the three existing customers. The demand rows
/// are conditional orders, never authority to dispatch before acceptance.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MiniCard {
    id: String,
    parameters: ContentHash,
    parent: String,
    pub yard_digest: Digest,
    pub currency: Currency,
    pub days: u8,
    pub locomotives: u8,
    pub cars: u8,
    pub spare_track: u32,
    pub rfq_days: Vec<u8>,
    pub hazmat: bool,
    pub off_turn: [u8; 7],
    pub call_lead_ms: i64,
    pub fx: FxPathCard,
}

impl MiniCard {
    pub(super) fn load(card: Card, yard: Digest) -> Result<Self, WorldError> {
        let input: Self = toml::from_str(SOURCE).map_err(|_| invalid("invalid mini card"))?;
        if input.id != ID
            || card.id != ID
            || input.parameters != card.digest()
            || card.spine_miles > 20
            || card.customers != 3
            || input.parent != "gen:shortline/v1"
            || input.yard_digest != yard
            || input.currency != Currency::Usd
            || !input.fx.series.is_empty()
            || input.days != DAYS
            || input.locomotives != 2
            || input.cars != 30
            || input.rfq_days != [1, 4]
            || input.hazmat
            || input.off_turn.iter().any(|&i| i >= 4)
            || !(1..=3_600_000).contains(&input.call_lead_ms)
        {
            return Err(WorldError::CardBindingMismatch { card: ID });
        }
        #[cfg(feature = "mut-mini-third-rfq")]
        let input = {
            let mut changed = input;
            changed.rfq_days.push(6);
            eprintln!("MUTANT_ACTIVATED: mut-mini-third-rfq (additional day-six quote)");
            changed
        };
        Ok(input)
    }

    pub(super) fn bind(&self, base: Digest) -> Result<Digest, WorldError> {
        let parent = ShortlineCards::load()?;
        if parent.fx() != &self.fx {
            return Err(invalid("different parent FX path"));
        }
        root(
            "frr.gen.shortline-mini/v1",
            (base, self, parent.operating.digest),
        )
    }

    /// First two complete pairs. One turn is marked off each day, leaving
    /// either two engineers and one conductor or the reverse. The first-out
    /// comparator chooses between these pairs using the actual prior calls.
    pub fn pairs(
        &self,
        board: &[EntityKey],
        day: usize,
    ) -> Result<[[EntityKey; 2]; 2], WorldError> {
        let Some(&off) = self.off_turn.get(day) else {
            return Err(invalid("invalid crew day"));
        };
        let [a, b, c, d] = board else {
            return Err(invalid("expected four board members"));
        };
        if board
            .iter()
            .enumerate()
            .any(|(i, id)| board[..i].contains(id))
        {
            return Err(invalid("duplicate mini crew member"));
        }
        match off {
            0 => Ok([[*b, *c], [*b, *d]]),
            1 => Ok([[*a, *c], [*a, *d]]),
            2 => Ok([[*a, *d], [*b, *d]]),
            3 => Ok([[*a, *c], [*b, *c]]),
            _ => Err(invalid("unknown relief turn")),
        }
    }
}

impl GeneratedTables {
    /// An unopened RFQ cannot release demand. A quote
    /// wins only the customers whose sealed reservation price it meets.
    pub fn released_orders(
        &self,
        as_of: Tick,
        quotes: [Option<u32>; 2],
    ) -> Result<Vec<&Row<Order>>, WorldError> {
        let card = self.mini_card()?;
        if card.rfq_days.len() != 2 || self.orders.len() != 6 {
            return Err(invalid("unbound mini RFQ book"));
        }
        let mut out = Vec::new();
        for (&day, quote) in card.rfq_days.iter().zip(quotes) {
            let Some(price) = quote else {
                continue;
            };
            if price == 0 || as_of.get() < i64::from(day - 1) * DAY {
                return Err(invalid("zero or premature mini quote"));
            }
            for order in self
                .orders
                .iter()
                .filter(|o| o.value.due.get() == i64::from(day) * DAY)
            {
                let reserve = self
                    .private_reserve_minor
                    .iter()
                    .find(|r| r.key == order.value.destination)
                    .ok_or_else(|| invalid("no mini reserve for customer"))?;
                if price <= reserve.value {
                    out.push(order);
                }
            }
        }
        Ok(out)
    }

    pub fn mini_card(&self) -> Result<&MiniCard, WorldError> {
        self.mini
            .as_ref()
            .ok_or_else(|| invalid("not an enrolled mini layout"))
    }

    pub(super) fn mini_resources(
        &self,
        base: Digest,
        epoch: frr_core::time::ScenarioEpoch,
    ) -> Result<Digest, WorldError> {
        let spares = self
            .mini_spares
            .as_ref()
            .ok_or_else(|| invalid("missing mini receiving track"))?;
        root(
            "frr.gen.mini-resources/v1",
            (
                base,
                epoch,
                self.yard,
                self.mini_card()?,
                spares,
                self.mini_local
                    .as_ref()
                    .ok_or_else(|| invalid("missing mini switching setup"))?,
            ),
        )
    }

    /// The reference local's six loads stand with the two engines. The
    /// remaining empties wait on a separate clear track in the same yard.
    pub fn mini_spares(
        &self,
        operating: &crate::world::OperatingSetup,
    ) -> Result<&Row<super::shortline::TrackResource>, WorldError> {
        let base = super::table("frr.gen.resources/v1", &self.resources)?;
        if self.mini_resources(base, operating.epoch)? != operating.resources {
            return Err(invalid("foreign mini operating setup"));
        }
        self.mini_spares
            .as_ref()
            .ok_or_else(|| invalid("missing mini spare cut"))
    }

    pub fn mini_local(
        &self,
        operating: &crate::world::OperatingSetup,
    ) -> Result<&super::shortline::local::LocalSetup, WorldError> {
        self.mini_spares(operating)?;
        self.mini_local
            .as_ref()
            .ok_or_else(|| invalid("no mini switching setup"))
    }

    pub(super) fn crew_board_digest(&self, base: Digest) -> Result<Digest, WorldError> {
        let Some(card) = &self.mini else {
            return Ok(base);
        };
        let [board] = self.boards.as_slice() else {
            return Err(invalid("expected one mini board"));
        };
        let calls = (0..usize::from(card.days))
            .map(|day| card.pairs(&board.value, day))
            .collect::<Result<Vec<_>, _>>()?;
        root(
            "frr.gen.boards/complete-pairs/v1",
            (base, card.call_lead_ms, calls),
        )
    }
}

// The dated movements use the all-accepted reference path. The released
// subset for any quote pair comes from released_orders, not the timetable.
pub(super) fn complete_week(
    t: &mut GeneratedTables,
    family: &super::Family,
    epoch: frr_core::time::ScenarioEpoch,
    keys: &mut super::layers::Keys,
    streams: &crate::world::WorldStreams,
    stops: &[frr_net_schema::AnchorId],
) -> Result<(), WorldError> {
    use super::{Draw, Employee, Schedule, Service, Vehicle, permissions::Local};
    use crate::world::Process;
    use frr_core::time::TickInterval;

    let card = t.mini_card()?.clone();
    let [opening] = t.schedules.as_slice() else {
        return Err(invalid("expected opening local"));
    };
    let start = opening.value.initial_resource;
    let first = opening.value.ready;
    let symbol = opening.value.symbol.clone();
    let engine = *opening
        .value
        .vehicles
        .first()
        .ok_or_else(|| invalid("no opening locomotive"))?;
    let other = keys.mint(7, "power", 1)?;
    t.vehicles.push(Row::new(
        other,
        Vehicle {
            locomotive: true,
            length_mm: 22_000,
            initial_resource: start,
        },
    ));
    let demand = streams.draws(Process::Demand)?;
    let customers = t.network.customers.len();
    if customers != 3 || t.orders.len() != customers || t.services.len() != stops.len() {
        return Err(invalid("incomplete opening mini tour"));
    }
    let parent = ShortlineCards::load()?;
    let track = parent
        .operating
        .fixture
        .spec
        .receiving
        .iter()
        .find(|r| r.id.get() == card.spare_track)
        .ok_or_else(|| invalid("missing mini spare track"))?;
    let storage = keys.mint(1, "flat track", u128::from(card.spare_track))?;
    let mut spares = super::shortline::TrackResource {
        track: track.id,
        unit: track.unit,
        clear_mm: track.clear_mm,
        cars: Vec::new(),
        lengths_mm: Vec::new(),
    };
    for i in customers..usize::from(card.cars) {
        let car = keys.mint(3, "car", i as u128)?;
        let initial_resource = if i < customers * 2 {
            start
        } else {
            spares.cars.push(car);
            spares.lengths_mm.push(CAR_MM);
            storage
        };
        t.vehicles.push(Row::new(
            car,
            Vehicle {
                locomotive: false,
                length_mm: CAR_MM,
                initial_resource,
            },
        ));
        if i < customers * 2 {
            let word = demand.word(car, 0)?;
            let destination = t.orders[i - customers].value.destination;
            let origin = t.orders[i - customers].value.origin;
            t.demand.push(Row::new(car, Draw { ordinal: 0, word }));
            t.orders.push(Row::new(
                keys.mint(1, "order", i as u128)?,
                Order {
                    origin,
                    destination,
                    car,
                    load_kg: 30_000 + word % 50_001,
                    due: Tick::new(i64::from(card.rfq_days[1]) * DAY),
                    rate_minor: 100_000 + demand.word(car, 2)? % 30_001,
                },
            ));
        }
    }
    let standing: u64 = t
        .vehicles
        .iter()
        .filter(|v| v.value.initial_resource == start)
        .map(|v| v.value.length_mm)
        .sum();
    if spares.lengths_mm.iter().sum::<u64>() > track.clear_mm
        || !t
            .infra
            .rows
            .iter()
            .any(|r| r.key == start && r.value.length_mm >= standing)
    {
        return Err(invalid("mini opening inventory exceeds its tracks"));
    }
    t.mini_spares = Some(Row::new(storage, spares));
    t.mini_local = Some(parent.operating.mini_local(t, keys)?);
    let [board] = t.boards.as_mut_slice() else {
        return Err(invalid("expected one mini board"));
    };
    let availability = streams.draws(Process::CrewAvailability)?;
    for turn in 1..4 {
        let member = keys.mint(8, "employee", turn)?;
        board.value.push(member);
        t.employees.push(Row::new(
            member,
            Employee {
                board: board.key,
                available_at: Tick::new(i64::from(availability.word(member, 0)? % 900_001)),
            },
        ));
    }

    // All qualified members have the same release tick. Earlier returns go
    // first, then initial turn. The on-duty pair always returns to the yard.
    let mut last = std::collections::BTreeMap::new();
    for day in 0..card.days {
        let pair = card
            .pairs(&board.value, usize::from(day))?
            .into_iter()
            .min_by_key(|pair| {
                pair.map(|employee| {
                    (
                        last.get(&employee).copied(),
                        board.value.iter().position(|&id| id == employee),
                    )
                })
            })
            .ok_or_else(|| invalid("no complete crew"))?;
        for member in pair {
            last.insert(member, day);
        }
        if day == 0 {
            if t.schedules[0].value.crew != pair[0] {
                return Err(invalid("wrong opening crew turn"));
            }
            continue;
        }
        let offset = i64::from(day) * DAY;
        let train = keys.mint(2, "local", u128::from(day))?;
        let ready = Tick::new(first.get() + offset);
        let mut vehicles = vec![if day % 2 == 0 { engine } else { other }];
        vehicles.extend(
            t.orders
                .iter()
                .filter(|r| r.value.due.get() == offset + DAY)
                .map(|o| o.value.car),
        );
        let valid = TickInterval {
            start: Tick::new(offset),
            end: Tick::new(
                offset
                    .checked_add(family.grant_end.get())
                    .ok_or_else(|| invalid("mini daily grant overflow"))?,
            ),
        };
        let loaded = vehicles.len() > 1;
        let mut local = Local {
            net: &t.network,
            ids: &family.ids,
            epoch,
            valid,
            train_mm: t
                .vehicles
                .iter()
                .filter(|v| vehicles.contains(&v.key))
                .map(|v| v.value.length_mm)
                .sum(),
        };
        let (mut from, mut at) = (t.network.yard, ready);
        let mut services = Vec::new();
        for (i, &to) in stops.iter().enumerate() {
            let leg = if loaded {
                if t.network.customers.contains(&from) {
                    local.train_mm = local
                        .train_mm
                        .checked_sub(CAR_MM)
                        .ok_or_else(|| invalid("invalid mini setout"))?;
                }
                local.leg(from, to, at)?
            } else {
                local.authorize(
                    from,
                    to,
                    at,
                    frr_net_schema::rights::OperatingAction::Transit,
                )?
            };
            let window = leg.spec().window;
            let key = keys.mint(1, "service", t.services.len() as u128)?;
            let template = &t.services[i].value;
            let row = Service {
                origin: template.origin,
                destination: template.destination,
                train,
                window,
                operating_leg: leg.digest(),
            };
            t.services.push(Row::new(key, row));
            services.push(key);
            t.legs.push(leg);
            at = Tick::new(window.end.get() + 300_000);
            from = to;
        }
        t.schedules.push(Row::new(
            train,
            Schedule {
                vehicles,
                initial_resource: start,
                symbol: format!("{symbol}-D{}", day + 1),
                crew: pair[0],
                ready,
                legs: services,
            },
        ));
    }
    Ok(())
}
