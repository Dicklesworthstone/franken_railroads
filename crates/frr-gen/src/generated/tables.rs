//! Evaluator-side input tables. Scenario keys bind related records without
//! naming an arena slot. The public world handle contains none of these rows.
use super::{Digest, EntityKey, WorldError, invalid, root};
use crate::{GeneratedTopology, world::*};
use frr_core::{
    key::FirmId,
    money::Money,
    time::{ScenarioEpoch, Tick, TickInterval},
};
use frr_net_schema::{Interchange, Party, rights::OperatingLeg};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Row<T> {
    pub schema_version: u16,
    pub key: EntityKey,
    pub value: T,
}

impl<T> Row<T> {
    /// Create a scenario row under the active table version.
    pub const fn new(key: EntityKey, value: T) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            key,
            value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum InfraProvenance {
    SyntheticCard { card: Digest },
    FieldbookEnsemble { ensemble: Digest, rules_use: Digest },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct InfraTableHeader {
    pub schema_version: u16,
    pub provenance: InfraProvenance,
}

impl InfraTableHeader {
    /// Check the released parameter card and schema, independently of the
    /// operating setup or the caller's infrastructure rows.
    pub fn matches_topology_card(self, name: &str) -> bool {
        crate::card::Card::resolve(name).is_some_and(|card| self == Self::synthetic(card.digest()))
    }

    pub const fn synthetic(card: Digest) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            provenance: InfraProvenance::SyntheticCard { card },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Infra {
    /// Digest of the exact SpanRef, including geometry version and track slot.
    pub span: Digest,
    pub kind: &'static str,
    pub length_mm: u64,
    pub grade_ppm: i32,
    pub speed_mm_per_s: u32,
    pub class: u8,
    pub control: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InfraTable {
    pub header: InfraTableHeader,
    pub profile: Digest,
    pub rows: Vec<Row<Infra>>,
}

impl InfraTable {
    /// The generated writer never upgrades an absent or inherited basis.
    pub fn for_generated(
        card: Digest,
        header: Option<InfraTableHeader>,
        profile: Digest,
        rows: Vec<Row<Infra>>,
    ) -> Result<Self, WorldError> {
        let header = header.ok_or_else(|| invalid("missing infrastructure header"))?;
        if header != InfraTableHeader::synthetic(card) {
            return Err(invalid("wrong infrastructure basis or version"));
        }
        validate(&rows)?;
        Ok(Self {
            header,
            profile,
            rows,
        })
    }

    pub fn digest(&self) -> Result<Digest, WorldError> {
        root("frr.gen.infra/v1", self)
    }
}

#[derive(Serialize)]
pub struct Resource {
    pub span: Digest,
    pub capacity: u32,
    pub occupied_by: Option<EntityKey>,
}

#[derive(Serialize)]
pub struct Vehicle {
    pub locomotive: bool,
    pub length_mm: u64,
    pub initial_resource: EntityKey,
}

#[derive(Clone, Serialize)]
pub struct Schedule {
    pub symbol: String,
    pub vehicles: Vec<EntityKey>,
    pub initial_resource: EntityKey,
    pub crew: EntityKey,
    pub ready: Tick,
    /// Keys of the authorized service legs, in traversal order.
    pub legs: Vec<EntityKey>,
}

#[derive(Serialize)]
pub struct Service {
    pub origin: EntityKey,
    pub destination: EntityKey,
    pub train: EntityKey,
    pub window: TickInterval,
    pub operating_leg: Digest,
}

#[derive(Serialize)]
pub struct Site {
    pub name: String,
    pub anchor: [u8; 16],
    pub role: &'static str,
}

#[derive(Serialize)]
pub struct Order {
    pub origin: EntityKey,
    pub destination: EntityKey,
    pub car: EntityKey,
    pub load_kg: u32,
    pub due: Tick,
    pub rate_minor: u32,
}

#[derive(Serialize)]
pub struct Draw {
    pub ordinal: u64,
    pub word: u32,
}

#[derive(Serialize)]
pub struct Asset {
    pub resource: EntityKey,
    pub length_mm: u64,
}

#[derive(Serialize)]
pub struct Employee {
    pub board: EntityKey,
    pub available_at: Tick,
}

#[derive(Serialize)]
pub struct FirmType {
    pub id: FirmId,
    pub name: String,
    pub kind: &'static str,
}

/// These realized inputs are available only through the store's scorer grant.
/// Public evidence rights remain separate from scenario operating permissions.
pub struct GeneratedTables {
    pub network: GeneratedTopology,
    pub yard: Digest,
    pub fx: crate::card::FxPathCard,
    pub(super) shortline: Option<super::shortline::ShortlineSetup>,
    pub(super) hump: Option<super::hump::HumpSetup>,
    pub(super) mini: Option<super::mini::MiniCard>,
    pub(super) mini_local: Option<super::shortline::local::LocalSetup>,
    pub(super) mini_spares: Option<Row<super::shortline::TrackResource>>,
    pub infra: InfraTable,
    pub resources: Vec<Row<Resource>>,
    pub vehicles: Vec<Row<Vehicle>>,
    pub schedules: Vec<Row<Schedule>>,
    pub services: Vec<Row<Service>>,
    pub legs: Vec<OperatingLeg>,
    pub parties: Vec<Party>,
    pub orders: Vec<Row<Order>>,
    pub demand: Vec<Row<Draw>>,
    pub disruptions: Vec<Row<Draw>>,
    pub sites: Vec<Row<Site>>,
    pub private_reserve_minor: Vec<Row<u32>>,
    pub assets: Vec<Row<Asset>>,
    pub condition_ppm: Vec<Row<u32>>,
    pub boards: Vec<Row<Vec<EntityKey>>>,
    pub employees: Vec<Row<Employee>>,
    pub firms: Vec<Row<FirmType>>,
}

pub(crate) struct Written {
    pub tables: GeneratedTables,
    pub digests: BTreeMap<&'static str, Digest>,
}

fn validate<T>(rows: &[Row<T>]) -> Result<(), WorldError> {
    let mut seen = BTreeSet::new();
    if rows.is_empty()
        || rows
            .iter()
            .any(|r| r.schema_version != SCHEMA_VERSION || !seen.insert(r.key))
    {
        return Err(invalid("empty, unversioned or duplicate generated row"));
    }
    Ok(())
}

pub(crate) fn table<T: Serialize>(name: &str, rows: &[Row<T>]) -> Result<Digest, WorldError> {
    validate(rows)?;
    root(name, (SCHEMA_VERSION, rows))
}

impl GeneratedTables {
    /// Release only the resource mapping committed with this operating setup.
    pub fn shortline_setup(
        &self,
        operating: &OperatingSetup,
    ) -> Result<&super::shortline::ShortlineSetup, WorldError> {
        let setup = self
            .shortline
            .as_ref()
            .ok_or_else(|| invalid("no full Shortline local in this world"))?;
        let base = table("frr.gen.resources/v1", &self.resources)?;
        if setup.resources(base, self.yard, operating.epoch)? != operating.resources {
            return Err(invalid("Shortline resource commitment mismatch"));
        }
        Ok(setup)
    }

    /// Verify the terminal rows against this world's operating table before
    /// exposing the snapshot or allowing a scorer to start the yard.
    pub fn hump_setup(
        &self,
        operating: &OperatingSetup,
    ) -> Result<&super::hump::HumpSetup, WorldError> {
        let setup = self
            .hump
            .as_ref()
            .ok_or_else(|| invalid("no hump in this world"))?;
        let base = table("frr.gen.resources/v1", &self.resources)?;
        if setup.resources(base, self.yard, operating.epoch, |_, h| h)? != operating.resources {
            return Err(invalid("terminal resource commitment mismatch"));
        }
        Ok(setup)
    }

    pub(super) fn write(
        self,
        streams: &WorldStreams,
        epoch: ScenarioEpoch,
        interchange: Interchange,
        opening_cash: Vec<(FirmId, Money)>,
    ) -> Result<TruthWorld, WorldError> {
        use crate::movement::inference::{MovementInputs, MovementLeg};
        validate(&self.vehicles)?;
        validate(&self.schedules)?;
        if self.services.len() != self.legs.len() {
            return Err(invalid("service and operating witness differ"));
        }
        // Use only routes and windows checked against the actual grants.
        // A local grant permits no siding diversion.
        let mut routes = Vec::with_capacity(self.legs.len());
        for (row, leg) in self.services.iter().zip(&self.legs) {
            let service = &row.value;
            if service.operating_leg != leg.digest() {
                return Err(invalid("service and operating witness differ"));
            }
            if service.window != leg.spec().window {
                return Err(invalid("service and operating timing differ"));
            }
            routes.push(MovementLeg {
                key: row.key,
                train: service.train,
                origin: service.origin,
                destination: service.destination,
                window: service.window,
                route: &leg.spec().route,
                sidings: &[],
            });
        }
        let inputs = MovementInputs {
            graph: &self.network.graph,
            infra: &self.infra,
            vehicles: &self.vehicles,
            schedules: &self.schedules,
            legs: &routes,
            sites: &self.sites,
            orders: &self.orders,
            demand: &self.demand,
        };
        let r = inputs.roots(epoch)?;
        let disruptions = table("frr.gen.disruptions/v1", &self.disruptions)?;
        let mut digests = BTreeMap::from([
            ("layout", self.network.digest()),
            ("yard", self.yard),
            ("services", table("frr.gen.services/v1", &self.services)?),
            ("disruptions", disruptions),
        ]);
        let mut record = |name, hash| {
            digests.insert(name, hash);
            hash
        };
        let permissions: Vec<_> = self.legs.iter().map(|l| l.permission().digest()).collect();
        let parties: Vec<_> = self
            .parties
            .iter()
            .map(|p| Digest::hash(&p.canonical_bytes()))
            .collect();
        let exchange = Digest::hash(&interchange.canonical_bytes());
        let rights = (SCHEMA_VERSION, permissions, parties, exchange);
        record("rights", root("frr.gen.rights/v1", rights)?);
        let balances: Vec<_> = opening_cash
            .iter()
            .map(|(firm, m)| (firm, m.to_bytes()))
            .collect();
        let cash = root("frr.gen.cash/v1", (SCHEMA_VERSION, balances))?;
        record("initial_cash", cash);
        let base = table("frr.gen.resources/v1", &self.resources)?;
        let resources = match (&self.hump, &self.shortline) {
            (Some(setup), None) => setup.resources(base, self.yard, epoch, &mut record)?,
            (None, Some(setup)) => setup.resources(base, self.yard, epoch)?,
            (None, None) => self.mini_resources(base, epoch)?,
            (Some(_), Some(_)) => return Err(invalid("two terminal setups in one world")),
        };
        let private = table("frr.gen.private/v1", &self.private_reserve_minor)?;
        let condition = table("frr.gen.condition/v1", &self.condition_ppm)?;
        let boards = table("frr.gen.boards/v1", &self.boards)?;
        let firms = table("frr.gen.firms/v1", &self.firms)?;
        let data = Realization {
            topology: NetworkRealization {
                graph: record("graph", r.graph),
                inherited: None,
                infra: record("infra", r.infra),
            },
            rights: RightsRealization {
                interchanges: vec![interchange],
                ..RightsRealization::default()
            },
            operating: OperatingSetup {
                resources: record("resources", resources),
                consists_and_schedule: record("consists_and_schedule", r.consists_and_schedule),
                epoch,
            },
            traffic: TrafficScenario {
                orders: record("orders", r.orders),
                demand_draw: record("demand_draw", r.demand_draw),
            },
            shippers: ShipperPopulation {
                sites: record("sites", r.sites),
                private: record("private", private),
            },
            assets: AssetAndConditionState {
                assets: record("assets", table("frr.gen.assets/v1", &self.assets)?),
                hidden_condition: record("hidden_condition", condition),
            },
            crews: CrewScenario {
                boards: record("boards", self.crew_board_digest(boards)?),
                employees: record("employees", table("frr.gen.employees/v1", &self.employees)?),
            },
            firms: SealedFirmTypes::from_root(record("firm_types", firms)),
            initial_cash: InitialCashState { opening_cash },
        };
        let mut truth = TruthWorld::from_draw(streams, data).with_movements(streams, &inputs)?;
        truth.generated = Some(Box::new(Written {
            tables: self,
            digests,
        }));
        Ok(truth)
    }
}
