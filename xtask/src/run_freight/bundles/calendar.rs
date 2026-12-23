//! Build one synthetic absolute clock, without changing the allocator's
//! published offsets. Every duty draws on a disjoint, finite roster.
use super::*;
use frr_gen::{GeneratedTopology, generate_topology, movement::admission::RouteCalendar};
use frr_kernel::movement::{TrackResource, connection::YardAnchorBinding};
use frr_net_schema::AnchorId;
use frr_plan::check::itinerary::CarryingLeg;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Customer {
    pub order: u64,
    pub shipment: u64,
    pub promise: u64,
    pub site: u64,
    pub customer: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Duty {
    pub service: String,
    pub train: u64,
    pub yard: u32,
    pub locomotive: u64,
    pub engineer: u64,
    pub conductor: u64,
    pub car_limit: u32,
    pub tank_ml: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FollowOn {
    pub car: u64,
    pub site: u64,
    pub may_serve_on_release: Vec<u64>,
    pub decision_ms: Tick,
    pub order_reported_ms: Tick,
    pub window_start_ms: Tick,
    pub window_end_ms: Tick,
    pub loading_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TerminalCard {
    pub loading_spots: u16,
    pub delivery_spots: u16,
    pub setout_ms: u64,
    pub spot_ms: u64,
    pub unload_ms: u64,
    pub report_ms: u64,
    pub destination_site: u64,
    pub return_destination_site: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct World {
    pub id: String,
    pub source_sha256: String,
    pub card: String,
    pub seed: u64,
    pub prepare_ms: Tick,
    pub opening_ms: Tick,
    pub horizon_ms: Tick,
    pub yard_customers: [usize; 2],
    pub timetable_carrier: u32,
    pub physical_owner: u32,
    pub fleet: Vec<Duty>,
    pub preposition: Value,
    pub return_service: Value,
    pub accounts: Vec<Customer>,
    pub follow_on: FollowOn,
    pub terminal: TerminalCard,
    pub crew_terms: Value,
    pub crew_regime: Value,
    pub fuel_rates: Value,
    pub prices_usd_cents: ledger::Prices,
}

impl World {
    pub fn at(&self, relative: i64) -> Result<Tick, String> {
        self.opening_ms
            .get()
            .checked_add(relative)
            .map(Tick::new)
            .ok_or_else(|| "operating clock overflow".into())
    }

    pub fn owner(&self) -> RailroadId {
        RailroadId::new_checked(self.physical_owner)
    }

    pub fn account(&self, order: u64) -> Result<&Customer, String> {
        self.accounts
            .iter()
            .find(|a| a.order == order)
            .ok_or_else(|| "unmapped order".into())
    }

    pub fn validate(&self) -> Result<(), String> {
        let expected: Value = serde_json::from_str(FIXTURE).map_err(|e| e.to_string())?;
        let original: Vec<Customer> = serde_json::from_value(expected["world"]["accounts"].clone())
            .map_err(|e| e.to_string())?;
        // This is a contract on all five identifiers, including the two
        // different accounts at the mill. There is no site-only fallback.
        if original != self.accounts {
            return Err("customer relationship differs from the authored crosswalk".into());
        }
        let mut employees = BTreeSet::new();
        let mut units = BTreeSet::new();
        let mut trains = BTreeSet::new();
        let mut services = BTreeSet::new();
        for d in &self.fleet {
            if !employees.insert(d.engineer)
                || !employees.insert(d.conductor)
                || !units.insert(d.locomotive)
                || !trains.insert(d.train)
                || !services.insert(&d.service)
            {
                return Err("duplicate named duty or equipment".into());
            }
        }
        if json!(self) != expected["world"]
            || crate::ledger::sha256_hex(SOURCE.as_bytes()) != self.source_sha256
        {
            return Err("changed synthetic operating day or source".into());
        }
        Ok(())
    }

    pub fn duty(&self, service: &str) -> Result<&Duty, String> {
        self.fleet
            .iter()
            .find(|d| d.service == service)
            .ok_or_else(|| format!("no duty for {service}"))
    }
}

pub(super) struct Calendar {
    pub table: Timetable,
    pub dated: DatedGraph,
    pub topology: GeneratedTopology,
    pub yards: Vec<YardAnchorBinding>,
    pub resources: Vec<TrackResource>,
    pub traffic: RouteCalendar,
}

impl Calendar {
    pub fn new(world: &World, baseline: &Value) -> Result<Self, String> {
        let mut source = baseline["timetable"].clone();
        let rows = source["services"]
            .as_array_mut()
            .ok_or("missing published services")?;
        for row in rows.iter_mut() {
            for field in ["cutoff_ms", "depart_ms", "arrive_ms"] {
                let relative = row[field].as_i64().ok_or("bad service clock")?;
                row[field] = json!(world.at(relative)?);
            }
        }
        rows.push(world.preposition.clone());
        rows.push(world.return_service.clone());
        let table: Timetable = serde_json::from_value(source).map_err(|e| e.to_string())?;
        let (_, dated) = table.expand()?;
        for (label, leg) in dated.labels.iter().zip(&dated.movements) {
            let duty = world.duty(label)?;
            if leg.carrier.get() != world.timetable_carrier || leg.from.get() != duty.yard {
                return Err("unmapped timetable carrier or misplaced duty".into());
            }
        }
        let topology = generate_topology(&world.card, world.seed).map_err(|e| e.to_string())?;
        let mut yards = vec![YardAnchorBinding {
            yard: YardId::new(1),
            anchor: topology.yard,
        }];
        for (id, customer) in [2, 3].into_iter().zip(world.yard_customers) {
            let anchor = *topology
                .customers
                .get(customer.checked_sub(1).ok_or("invalid customer")?)
                .ok_or("customer spur missing from generated world")?;
            yards.push(YardAnchorBinding {
                yard: YardId::new(id),
                anchor,
            });
        }
        let resources = source::track_resources(&topology)?;
        let traffic = maintenance::calendar(&resources, &[])?;
        Ok(Self {
            table,
            dated,
            topology,
            yards,
            resources,
            traffic,
        })
    }

    pub fn anchor(&self, yard: YardId) -> Result<AnchorId, String> {
        self.yards
            .iter()
            .find(|a| a.yard == yard)
            .map(|a| a.anchor)
            .ok_or_else(|| "missing operating anchor".into())
    }

    pub fn service(&self, name: &str) -> Result<(usize, &CarryingLeg), String> {
        let mut rows = self
            .dated
            .labels
            .iter()
            .enumerate()
            .filter(|(_, n)| n.as_str() == name);
        let (index, _) = rows.next().ok_or("missing dated service")?;
        if rows.next().is_some() {
            return Err("ambiguous dated service".into());
        }
        Ok((index, &self.dated.movements[index]))
    }
}
