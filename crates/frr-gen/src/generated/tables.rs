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
    pub(crate) const fn new(key: EntityKey, value: T) -> Self {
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
        validate(&self.services)?;
        validate(&self.vehicles)?;
        validate(&self.schedules)?;
        if self.services.len() != self.legs.len()
            || self
                .services
                .iter()
                .zip(&self.legs)
                .any(|(service, leg)| service.value.operating_leg != leg.digest())
        {
            return Err(invalid("service and operating witness differ"));
        }
        let mut digests = BTreeMap::new();
        let mut record = |name, hash| {
            digests.insert(name, hash);
            hash
        };
        let graph = record("graph", self.network.graph.digest());
        record("layout", self.network.digest());
        record("yard", self.yard);
        let infra = record("infra", self.infra.digest()?);
        let permissions: Vec<_> = self.legs.iter().map(|l| l.permission().digest()).collect();
        let parties: Vec<_> = self
            .parties
            .iter()
            .map(|p| Digest::hash(&p.canonical_bytes()))
            .collect();
        record(
            "rights",
            root(
                "frr.gen.rights/v1",
                (
                    SCHEMA_VERSION,
                    permissions,
                    parties,
                    Digest::hash(&interchange.canonical_bytes()),
                ),
            )?,
        );
        record("services", table("frr.gen.services/v1", &self.services)?);
        record(
            "disruptions",
            table("frr.gen.disruptions/v1", &self.disruptions)?,
        );
        let balances: Vec<_> = opening_cash
            .iter()
            .map(|(firm, m)| (firm, m.to_bytes()))
            .collect();
        record(
            "initial_cash",
            root("frr.gen.cash/v1", (SCHEMA_VERSION, balances))?,
        );
        let base = table("frr.gen.resources/v1", &self.resources)?;
        let resources = match (&self.hump, &self.shortline) {
            (Some(setup), None) => setup.resources(base, self.yard, epoch, &mut record)?,
            (None, Some(setup)) => setup.resources(base, self.yard, epoch)?,
            (None, None) => self.mini_resources(base, epoch)?,
            (Some(_), Some(_)) => return Err(invalid("two terminal setups in one world")),
        };
        let data = Realization {
            topology: NetworkRealization {
                graph,
                inherited: None,
                infra,
            },
            rights: RightsRealization {
                interchanges: vec![interchange],
                ..RightsRealization::default()
            },
            operating: OperatingSetup {
                resources: record("resources", resources),
                consists_and_schedule: record(
                    "consists_and_schedule",
                    root(
                        "frr.gen.schedule/v1",
                        (SCHEMA_VERSION, epoch, &self.vehicles, &self.schedules),
                    )?,
                ),
                epoch,
            },
            traffic: TrafficScenario {
                orders: record("orders", table("frr.gen.orders/v1", &self.orders)?),
                demand_draw: record("demand_draw", table("frr.gen.demand/v1", &self.demand)?),
            },
            shippers: ShipperPopulation {
                sites: record("sites", table("frr.gen.sites/v1", &self.sites)?),
                private: record(
                    "private",
                    table("frr.gen.private/v1", &self.private_reserve_minor)?,
                ),
            },
            assets: AssetAndConditionState {
                assets: record("assets", table("frr.gen.assets/v1", &self.assets)?),
                hidden_condition: record(
                    "hidden_condition",
                    table("frr.gen.condition/v1", &self.condition_ppm)?,
                ),
            },
            crews: CrewScenario {
                boards: record(
                    "boards",
                    self.crew_board_digest(table("frr.gen.boards/v1", &self.boards)?)?,
                ),
                employees: record("employees", table("frr.gen.employees/v1", &self.employees)?),
            },
            firms: SealedFirmTypes::from_root(record(
                "firm_types",
                table("frr.gen.firms/v1", &self.firms)?,
            )),
            initial_cash: InitialCashState { opening_cash },
        };
        // Only the route and window of an actual authorized service can
        // enter movement truth. A local grant permits no siding diversion.
        use crate::movement::inference::{MovementInputs, MovementLeg};
        let routes = self
            .services
            .iter()
            .zip(&self.legs)
            .map(|(row, leg)| {
                let service = &row.value;
                if leg.spec().window != service.window {
                    return Err(invalid("service and operating timing differ"));
                }
                Ok(MovementLeg {
                    key: row.key,
                    train: service.train,
                    origin: service.origin,
                    destination: service.destination,
                    window: service.window,
                    route: &leg.spec().route,
                    sidings: &[],
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut truth = TruthWorld::from_draw(streams, data).with_movements(
            streams,
            &MovementInputs {
                graph: &self.network.graph,
                infra: &self.infra,
                vehicles: &self.vehicles,
                schedules: &self.schedules,
                legs: &routes,
                sites: &self.sites,
                orders: &self.orders,
                demand: &self.demand,
            },
        )?;
        truth.generated = Some(Box::new(Written {
            tables: self,
            digests,
        }));
        Ok(truth)
    }
}
