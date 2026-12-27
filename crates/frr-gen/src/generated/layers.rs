use super::{Family, permissions, tables::*};
use crate::{
    GeneratedTopology, LinkKind, profile::ShortlineProfile, routes::PhysicalRoutes, world::*,
};
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry},
    money::{Currency, Money},
    time::{Tick, TickInterval},
};
use frr_net_schema::AnchorId;
use std::collections::BTreeMap;

// Slots are bookkeeping for Entities. Only role and stable serial contribute
// to the lifecycle (neither vector position nor allocation order does).
pub(super) struct Keys {
    entities: Entities,
    kinds: &'static EntityKindRegistry,
    slot: u32,
}

impl Keys {
    pub(super) fn mint(
        &mut self,
        kind: u8,
        role: &str,
        serial: u128,
    ) -> Result<EntityKey, WorldError> {
        self.slot += 1;
        let kind = self
            .kinds
            .kind(kind)
            .map_err(|_| invalid("unknown generated entity kind"))?;
        self.entities.mint(
            self.slot,
            kind,
            root("frr.gen.lifecycle/v1", (role, serial.to_be_bytes()))?,
        )
    }
}

struct Plant {
    infrastructure: Vec<Row<Infra>>,
    resources: Vec<Row<Resource>>,
    assets: Vec<Row<Asset>>,
    condition: Vec<Row<u32>>,
    lead: EntityKey,
}

fn plant(
    net: &GeneratedTopology,
    streams: &WorldStreams,
    keys: &mut Keys,
    train: EntityKey,
    distances: &PhysicalRoutes,
    profile: &ShortlineProfile,
) -> Result<Plant, WorldError> {
    let damage = streams.draws(Process::Degradation)?;
    let placement = streams.draws(Process::Placement)?;
    let mut infrastructure = Vec::new();
    let mut resources = Vec::new();
    let mut assets = Vec::new();
    let mut condition = Vec::new();
    let mut lead = None;
    let approach = net
        .links
        .iter()
        .find(|l| l.kind == LinkKind::YardLead)
        .ok_or_else(|| invalid("missing yard lead"))?
        .length
        .get();
    for link in &net.links {
        let span = permissions::span(net, link.id)?;
        if span.track() != link.track || span.length() != link.length {
            return Err(invalid("track slot or span length changed"));
        }
        let digest = Digest::hash(&span.canonical_bytes());
        let resource = keys.mint(1, "resource", link.id.get())?;
        let installation = keys.mint(10, "installation", link.id.get())?;
        let main = link.kind == LinkKind::Main;
        let grade_ppm = if main {
            let at = distances
                .path_to(link.from)
                .ok_or_else(|| invalid(permissions::UNROUTABLE))?;
            let station = u64::try_from(at.distance_mm)
                .ok()
                .and_then(|m| m.checked_sub(approach))
                .ok_or_else(|| invalid("main span outside profile"))?;
            profile
                .sample(station)
                .map_err(|_| invalid("uncovered rail profile"))?
                .grade_ppm
        } else {
            0
        };
        // HYPOTHESIS: class and control are scenario inputs, never registry
        // claims about an actual piece of track.
        let class = if main {
            2 + (placement.word(resource, 0)? & 1) as u8
        } else {
            1
        };
        let speed_mm_per_s = match class {
            3 => 17_000,
            2 => 11_000,
            _ => 4_000,
        };
        infrastructure.push(Row::new(
            resource,
            Infra {
                span: digest,
                kind: link.kind.as_str(),
                length_mm: link.length.get(),
                grade_ppm,
                speed_mm_per_s,
                class,
                control: if main { "track warrant" } else { "restricted" },
            },
        ));
        let occupied = link.kind == LinkKind::YardLead;
        if occupied && lead.replace(resource).is_some() {
            return Err(invalid("ambiguous yard origin"));
        }
        resources.push(Row::new(
            resource,
            Resource {
                span: digest,
                capacity: 1,
                occupied_by: occupied.then_some(train),
            },
        ));
        assets.push(Row::new(
            installation,
            Asset {
                resource,
                length_mm: link.length.get(),
            },
        ));
        condition.push(Row::new(
            installation,
            750_000 + damage.word(installation, 0)? % 250_001,
        ));
    }
    Ok(Plant {
        infrastructure,
        resources,
        assets,
        condition,
        lead: lead.ok_or_else(|| invalid("no occupied lead"))?,
    })
}

struct Stops {
    sites: Vec<Row<Site>>,
    keys: BTreeMap<AnchorId, EntityKey>,
    itinerary: Vec<AnchorId>,
}

fn stops(
    net: &GeneratedTopology,
    keys: &mut Keys,
    distances: &PhysicalRoutes,
    prefix: &str,
) -> Result<Stops, WorldError> {
    let mut sites = Vec::new();
    let mut ids = BTreeMap::new();
    let mut outbound = Vec::new();
    for (i, &anchor) in net.customers.iter().enumerate() {
        let key = keys.mint(1, "customer", i as u128)?;
        ids.insert(anchor, key);
        sites.push(Row::new(
            key,
            Site {
                name: format!("{prefix}-C{}", i + 1),
                anchor: anchor.to_bytes(),
                role: "customer",
            },
        ));
        let path = distances
            .path_to(anchor)
            .ok_or_else(|| invalid(permissions::UNROUTABLE))?;
        outbound.push((path.distance_mm, anchor));
    }
    outbound.sort_unstable();
    for (role, anchor) in [("yard", net.yard), ("interchange", net.interchange)] {
        let key = keys.mint(1, role, 0)?;
        sites.push(Row::new(
            key,
            Site {
                name: format!("{prefix}-{role}"),
                anchor: anchor.to_bytes(),
                role,
            },
        ));
        ids.insert(anchor, key);
    }
    let mut itinerary: Vec<_> = outbound.into_iter().map(|(_, a)| a).collect();
    itinerary.push(net.interchange);
    Ok(Stops {
        sites,
        keys: ids,
        itinerary,
    })
}

pub(super) fn incident_ms(word: u32) -> u32 {
    word % 36_000_001
}

pub(super) fn draw(
    family: &Family,
    spec: &WorldSpec,
    net: GeneratedTopology,
    streams: &WorldStreams,
) -> Result<TruthWorld, WorldError> {
    let registration = &family.registered;
    let mut keys = Keys {
        entities: Entities::new(root("frr.gen.scene/v1", (spec.digest()?, net.seed))?),
        kinds: EntityKindRegistry::built_in().map_err(|_| invalid("entity kind registry"))?,
        slot: 0,
    };
    let train = keys.mint(2, "local", 0)?;
    let distances = PhysicalRoutes::from_topology(&net, net.yard)
        .ok_or_else(|| invalid(permissions::UNROUTABLE))?;
    let mut plant = plant(
        &net,
        streams,
        &mut keys,
        train,
        &distances,
        &registration.rail,
    )?;
    if let Some(ppm) = family.first_condition_ppm {
        plant
            .condition
            .first_mut()
            .ok_or_else(|| invalid("missing paired installation"))?
            .value = ppm;
    }
    let prefix = format!("GEN-{:016X}", net.seed);
    let mut stops = stops(&net, &mut keys, &distances, &prefix)?;
    if registration.mini.is_some() {
        stops.itinerary.push(net.yard);
    }
    let mut firms = Vec::new();
    for (serial, &id) in family.ids.firms.iter().enumerate() {
        let key = keys.mint(1, "firm", serial as u128)?;
        firms.push(Row::new(
            key,
            FirmType {
                id,
                name: format!("{prefix}-F{serial}"),
                kind: if serial == 0 {
                    "shortline"
                } else {
                    "scripted partner"
                },
            },
        ));
    }
    let symbol = format!("{prefix}-L1");
    let names = stops
        .sites
        .iter()
        .map(|r| &r.value.name)
        .chain(firms.iter().map(|r| &r.value.name))
        .chain([&symbol]);
    registration.exclusions.screen(&net, names, &[], &[])?;
    let start = plant.lead;
    let power = keys.mint(7, "power", 0)?;
    let mut vehicles = vec![Row::new(
        power,
        Vehicle {
            locomotive: true,
            length_mm: 22_000,
            initial_resource: start,
        },
    )];
    let demand = streams.draws(Process::Demand)?;
    let mut orders = Vec::new();
    let mut draws = Vec::new();
    let mut private = Vec::new();
    let mut pool = (0..net.customers.len())
        .map(|i| keys.mint(3, "car", i as u128))
        .collect::<Result<Vec<_>, _>>()?;
    if registration.shortline.is_some() {
        // The one exchangeable pool dispatches the lowest available key
        // to each successive appointment. The planner checks this opening
        // independently from its own named flow, before sorting by route.
        pool.sort_unstable();
    }
    for (serial, (customer, car)) in net.customers.iter().zip(pool).enumerate() {
        let site = stops.keys[customer];
        let word = demand.word(car, 0)?;
        draws.push(Row::new(car, Draw { ordinal: 0, word }));
        vehicles.push(Row::new(
            car,
            Vehicle {
                locomotive: false,
                length_mm: 18_000,
                initial_resource: start,
            },
        ));
        private.push(Row::new(site, 140_000 + demand.word(car, 1)? % 40_001));
        orders.push(Row::new(
            keys.mint(1, "order", serial as u128)?,
            Order {
                origin: stops.keys[&net.yard],
                destination: site,
                car,
                load_kg: 30_000 + word % 50_001,
                due: Tick::new(
                    registration
                        .mini
                        .as_ref()
                        .map_or(spec.horizon_ms, |m| i64::from(m.rfq_days[0]) * super::DAY),
                ),
                rate_minor: if let Some(bound) = &registration.shortline {
                    bound.card.intake.booked_cents((serial + 1) as u32)
                } else {
                    100_000 + demand.word(car, 2)? % 30_001
                },
            },
        ));
    }
    if registration.shortline.is_some() {
        // Inbound cars enter each bowl at A. Sort reverses a cut, exposing
        // the next delivery at that same end in service order.
        let rank: BTreeMap<_, _> = stops
            .itinerary
            .iter()
            .enumerate()
            .map(|(i, anchor)| (stops.keys[anchor], i))
            .collect();
        let sequence: BTreeMap<_, _> = orders
            .iter()
            .map(|o| (o.value.car, rank[&o.value.destination]))
            .collect();
        vehicles[1..].sort_by_key(|car| sequence[&car.key]);
        for cut in vehicles[1..].chunks_mut(orders.len() / 2) {
            cut.reverse();
        }
    }
    let crew = keys.mint(8, "employee", 0)?;
    let board = keys.mint(1, "board", 0)?;
    let available = streams.draws(Process::CrewAvailability)?.word(crew, 0)? % 900_001;
    let planned = streams.draws(Process::TrainPlans)?.word(train, 0)? % 1_800_001;
    let incident = keys.mint(1, "disruption", 0)?;
    let disruption = streams.draws(Process::Disruptions)?.word(incident, 0)?;
    // HYPOTHESIS: disruptions delay the local by up to ten hours, including
    // draws that miss the carrier's operating window and require a new build.
    let mut ready = Tick::new(i64::from(planned.max(available) + incident_ms(disruption)));
    if let Some(mini) = &registration.mini {
        // Allow every opening turn its full availability window before call.
        ready = Tick::new(ready.get().max(900_000) + mini.call_lead_ms);
    }
    let mut local = permissions::Local {
        net: &net,
        ids: &family.ids,
        epoch: spec.epoch,
        valid: TickInterval {
            start: Tick::ZERO,
            end: family.grant_end,
        },
        train_mm: vehicles.iter().map(|v| v.value.length_mm).sum(),
    };
    if !net
        .links
        .iter()
        .any(|l| l.kind == LinkKind::YardLead && l.length.get() >= local.train_mm)
    {
        return Err(invalid("initial consist exceeds lead length"));
    }
    let recovery = if let Some(bound) = &registration.shortline {
        let first = *stops
            .itinerary
            .first()
            .ok_or_else(|| invalid("empty local schedule"))?;
        Some(bound.recover(
            &mut keys,
            &local,
            first,
            incident,
            Tick::new(planned.into()),
            ready,
        )?)
    } else {
        None
    };
    let ready = recovery.as_ref().map_or(ready, |r| r.departure);
    let mut services = Vec::new();
    let mut legs = Vec::new();
    let (mut from, mut begin) = (net.yard, ready);
    for (serial, &to) in stops.itinerary.iter().enumerate() {
        if registration.shortline.is_some() && serial > 0 && to != net.interchange {
            // The previous stop took its own car. At the final customer,
            // delivery and the booked pull restore a one-car consist.
            let order = orders
                .iter()
                .find(|r| r.value.destination == stops.keys[&from])
                .ok_or_else(|| invalid("missing previous Shortline order"))?;
            let car = vehicles
                .iter()
                .find(|r| r.key == order.value.car && !r.value.locomotive)
                .ok_or_else(|| invalid("missing previous Shortline car"))?;
            local.train_mm = local
                .train_mm
                .checked_sub(car.value.length_mm)
                .ok_or_else(|| invalid("invalid Shortline setout"))?;
        }
        if registration.mini.is_some() && net.customers.contains(&from) {
            local.train_mm = local
                .train_mm
                .checked_sub(super::mini::CAR_MM)
                .ok_or_else(|| invalid("invalid mini setout"))?;
        }
        let leg = local.leg(from, to, begin)?;
        let window = leg.spec().window;
        let key = keys.mint(1, "service", serial as u128)?;
        services.push(Row::new(
            key,
            Service {
                origin: stops.keys[&from],
                destination: stops.keys[&to],
                train,
                window,
                operating_leg: leg.digest(),
            },
        ));
        legs.push(leg);
        begin = Tick::new(window.end.get() + 300_000);
        from = to;
    }
    let schedule = Schedule {
        vehicles: vehicles.iter().map(|v| v.key).collect(),
        initial_resource: start,
        symbol,
        crew,
        ready,
        legs: services.iter().map(|s| s.key).collect(),
    };
    let card = registration.card.digest();
    let infra = InfraTable::for_generated(
        card,
        Some(InfraTableHeader::synthetic(card)),
        registration.profile,
        plant.infrastructure,
    )?;
    let interchange = permissions::handoff(&net, &family.ids)?;
    let opening = family
        .ids
        .firms
        .into_iter()
        .map(|f| (f, Money::new(25_000_000, Currency::Usd)))
        .collect();
    let mut tables = GeneratedTables {
        shortline: None,
        mini: registration.mini.clone(),
        fx: registration.fx.clone(),
        hump: family
            .hump
            .as_ref()
            .map(|recipe| recipe.rows(&mut keys, net.seed, spec.epoch))
            .transpose()?,
        network: net,
        yard: registration.yard,
        mini_spares: None,
        mini_local: None,
        infra,
        resources: plant.resources,
        vehicles,
        schedules: vec![Row::new(train, schedule)],
        services,
        legs,
        parties: permissions::parties(&family.ids),
        orders,
        demand: draws,
        disruptions: vec![Row::new(
            incident,
            Draw {
                ordinal: 0,
                word: disruption,
            },
        )],
        sites: stops.sites,
        private_reserve_minor: private,
        assets: plant.assets,
        condition_ppm: plant.condition,
        boards: vec![Row::new(board, vec![crew])],
        employees: vec![Row::new(
            crew,
            Employee {
                board,
                available_at: Tick::new(available.into()),
            },
        )],
        firms,
    };
    if let Some(bound) = &registration.shortline {
        tables.shortline = Some(bound.rows(
            &mut keys,
            &tables,
            spec.epoch,
            recovery.ok_or_else(|| invalid("missing Shortline dispatch"))?,
            &registration.rail,
        )?);
    }
    if tables.mini.is_some() {
        super::mini::complete_week(
            &mut tables,
            family,
            spec.epoch,
            &mut keys,
            streams,
            &stops.itinerary,
        )?;
    }
    tables.write(streams, spec.epoch, interchange, opening)
}
