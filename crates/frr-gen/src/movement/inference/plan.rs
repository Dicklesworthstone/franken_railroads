//! Join the schema rows once. Every itinerary is traversed in declared order,
//! while independent trains are ordered by stable key, never by source order.
use super::*;
use frr_net_schema::TrackSlot;

pub(super) struct Run<'a> {
    pub leg: MovementLeg<'a>,
    pub index: u32,
    pub length: Mm,
    pub mass: Kg,
    pub speed: u64,
    pub path: Vec<(AnchorId, AnchorId, SpanRef)>,
}

fn index<T>(rows: &[Row<T>]) -> Result<BTreeMap<EntityKey, &T>, WorldError> {
    let mut map = BTreeMap::new();
    for row in rows {
        if row.schema_version != SCHEMA_VERSION || map.insert(row.key, &row.value).is_some() {
            return Err(invalid("ambiguous or unversioned movement row"));
        }
    }
    Ok(map)
}

struct Network<'a> {
    graph: &'a Graph,
    sites: BTreeMap<EntityKey, &'a Site>,
    speeds: BTreeMap<Digest, u64>,
}

impl<'a> Network<'a> {
    fn new(input: &MovementInputs<'a>) -> Result<Self, WorldError> {
        let graph = input.graph;
        if input.infra.header.schema_version != SCHEMA_VERSION {
            return Err(invalid("movement infrastructure schema"));
        }
        let mut spans = BTreeMap::new();
        for s in graph.spans() {
            spans.insert(Digest::hash(&s.canonical_bytes()), s.length().get());
        }
        let mut speeds = BTreeMap::new();
        for r in index(&input.infra.rows)?.values() {
            if r.speed_mm_per_s == 0 || spans.remove(&r.span) != Some(r.length_mm) {
                return Err(invalid("speed, length or geometry of movement span"));
            }
            speeds.insert(r.span, u64::from(r.speed_mm_per_s));
        }
        if !spans.is_empty() {
            return Err(invalid("missing span infrastructure"));
        }
        Ok(Self {
            graph,
            sites: index(input.sites)?,
            speeds,
        })
    }

    fn anchor(&self, site: EntityKey) -> Result<AnchorId, WorldError> {
        self.sites
            .get(&site)
            .map(|s| AnchorId::from_bytes(s.anchor))
            .ok_or_else(|| invalid("missing movement site"))
    }

    fn run(
        &self,
        leg: MovementLeg<'a>,
        index: usize,
        mass: Kg,
        length: Mm,
    ) -> Result<Run<'a>, WorldError> {
        let mut at = self.anchor(leg.origin)?;
        let mut speed = 4_000;
        let mut path = Vec::with_capacity(leg.route.len());
        for step in leg.route {
            let s = step.span;
            let posted = self
                .speeds
                .get(&Digest::hash(&s.canonical_bytes()))
                .ok_or_else(|| invalid("movement uses an unregistered span"))?;
            speed = speed.min(*posted);
            let i = self
                .graph
                .edges()
                .binary_search_by_key(&s.link().link, |edge| edge.0)
                .map_err(|_| invalid("movement edge absent"))?;
            let (_, a, b) = self.graph.edges()[i];
            let (from, to) = match step.direction {
                TravelDirection::Increasing => (a, b),
                TravelDirection::Decreasing => (b, a),
            };
            if from != at || from == to {
                return Err(invalid("movement route is discontinuous"));
            }
            path.push((from, to, s));
            at = to;
        }
        if path.is_empty() || at != self.anchor(leg.destination)? {
            return Err(invalid("movement route misses destination"));
        }
        for &(link, usable) in leg.sidings {
            let s = self
                .graph
                .spans()
                .iter()
                .find(|s| s.link().link == link)
                .ok_or_else(|| invalid("missing movement siding"))?;
            if !matches!(s.track(), TrackSlot::Siding(_)) || usable > s.length() {
                return Err(invalid("movement siding capacity"));
            }
            speed = speed.min(self.speeds[&Digest::hash(&s.canonical_bytes())]);
        }
        let index = u32::try_from(index).map_err(|_| invalid("movement ordinal overflow"))?;
        Ok(Run {
            leg,
            index,
            length,
            mass,
            speed,
            path,
        })
    }
}

struct Turn {
    start: Tick,
    clear: Tick,
    from: EntityKey,
    to: EntityKey,
}

pub(super) fn prepare<'a>(
    input: &MovementInputs<'a>,
    streams: &WorldStreams,
    model: &ShortlinePerformance,
) -> Result<Vec<Run<'a>>, WorldError> {
    let net = Network::new(input)?;
    let vehicles = index(input.vehicles)?;
    // Cars have a single placement in this projection. A locomotive can work
    // another service after its preceding itinerary physically releases it.
    let mut cars = BTreeSet::new();
    let mut turns = BTreeMap::<EntityKey, Vec<Turn>>::new();
    let mut legs = BTreeMap::new();
    for &leg in input.legs {
        if leg.window.is_empty() || legs.insert(leg.key, leg).is_some() {
            return Err(invalid("empty or duplicate movement service"));
        }
    }
    let draws = index(input.demand)?;
    let demand = streams.draws(Process::Demand)?;
    let mut cargo = BTreeMap::new();
    for order in index(input.orders)?.values() {
        let car = order.car;
        let draw = draws
            .get(&car)
            .ok_or_else(|| invalid("missing demand draw"))?;
        if demand.word(car, draw.ordinal)? != draw.word || cargo.insert(car, *order).is_some() {
            return Err(invalid("foreign demand draw or duplicate load"));
        }
    }
    let mut runs = Vec::new();
    for (train, schedule) in index(input.schedules)? {
        let mut consist = Vec::new();
        let mut power = BTreeSet::new();
        for key in &schedule.vehicles {
            let v = vehicles
                .get(key)
                .ok_or_else(|| invalid("missing scheduled vehicle"))?;
            let fresh = if v.locomotive {
                power.insert(*key)
            } else {
                cars.insert(*key)
            };
            if !fresh || v.initial_resource != schedule.initial_resource || v.length_mm == 0 {
                return Err(invalid("duplicate, misplaced or empty vehicle"));
            }
            let load = cargo.remove(key);
            if v.locomotive && load.is_some() {
                return Err(invalid("shipment assigned to power"));
            }
            let class = if v.locomotive {
                VehicleClass::Locomotive
            } else {
                VehicleClass::EmptyCar
            };
            let mass = model
                .vehicle_mass_kg(class)
                .checked_add(Kg::new(load.map_or(0, |o| u64::from(o.load_kg))))
                .map_err(|_| invalid("car mass overflow"))?;
            consist.push((load, mass, Mm::new(v.length_mm)));
        }
        if power.is_empty() || schedule.legs.is_empty() {
            return Err(invalid("movement lacks power or itinerary"));
        }
        let mut origin = None;
        let mut previous = None;
        let mut ready = schedule.ready;
        for (n, key) in schedule.legs.iter().enumerate() {
            let leg = legs
                .remove(key)
                .ok_or_else(|| invalid("missing or reused service"))?;
            origin.get_or_insert(leg.origin);
            if leg.train != train
                || leg.window.start < ready
                || previous.is_some_and(|site| site != leg.origin)
            {
                return Err(invalid("inconsistent service order or readiness"));
            }
            let mut mass = Kg::ZERO;
            let mut length = Mm::ZERO;
            for &(order, kg, mm) in &consist {
                if n == 0 && order.is_some_and(|o| o.origin != leg.origin) {
                    return Err(invalid("car not loaded at origin"));
                }
                mass = mass
                    .checked_add(kg)
                    .map_err(|_| invalid("train mass overflow"))?;
                length = length
                    .checked_add(mm)
                    .map_err(|_| invalid("train length overflow"))?;
            }
            runs.push(net.run(leg, n, mass, length)?);
            consist.retain(|(order, _, _)| order.is_none_or(|o| o.destination != leg.destination));
            ready = leg.window.end;
            previous = Some(leg.destination);
        }
        if consist.iter().any(|(order, _, _)| order.is_some()) {
            return Err(invalid("undelivered movement order"));
        }
        let (Some(from), Some(to)) = (origin, previous) else {
            return Err(invalid("empty power itinerary"));
        };
        for key in power {
            turns.entry(key).or_default().push(Turn {
                start: schedule.ready,
                clear: ready,
                from,
                to,
            });
        }
    }
    // Input order is stable train identity, not chronological use of power.
    for duty in turns.values_mut() {
        duty.sort_unstable_by_key(|r| r.start);
        if duty
            .windows(2)
            .any(|w| w[0].clear > w[1].start || w[0].to != w[1].from)
        {
            return Err(invalid("overlapping or disconnected locomotive turns"));
        }
    }
    if runs.is_empty() || !legs.is_empty() || !cargo.is_empty() {
        return Err(invalid("missing movements or unscheduled service or order"));
    }
    Ok(runs)
}
