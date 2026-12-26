use super::*;
use crate::{
    generated::{Draw, Infra, InfraTable, InfraTableHeader, Order, Row, Schedule, Site, Vehicle},
    movement::inference::MovementLeg,
};
use frr_core::key::{EntityKey, EntityKindRegistry};
use frr_net_schema::rights::{DirectedSpan, TravelDirection};

/// Two distinct locals on the same carrier. The two adjacent segments
/// have one kilometre each. All loads are conditioned on the trial card.
pub(super) struct Inputs {
    pub(super) infra: InfraTable,
    pub(super) vehicles: Vec<Row<Vehicle>>,
    pub(super) schedules: Vec<Row<Schedule>>,
    pub(super) sites: Vec<Row<Site>>,
    pub(super) orders: Vec<Row<Order>>,
    pub(super) demand: Vec<Row<Draw>>,
    pub(super) paths: Vec<Vec<DirectedSpan>>,
}

impl Inputs {
    pub(super) fn new(f: &Family, streams: &WorldStreams) -> Result<Self, WorldError> {
        let graph = &f.graph;
        let kinds = EntityKindRegistry::built_in().map_err(|_| invalid("T-YC-5 entity kinds"))?;
        let mut entities = Entities::new(graph.digest());
        let mut slot = 0;
        let mut mint = |kind, role: &str, serial: usize| -> Result<EntityKey, WorldError> {
            slot += 1;
            entities.mint(
                slot,
                kinds
                    .kind(kind)
                    .map_err(|_| invalid("T-YC-5 entity kind"))?,
                root("frr.tyc5.entity/v1", (role, serial))?,
            )
        };
        let mut sites = Vec::new();
        for (n, span) in f.spans.iter().enumerate() {
            let &(_, a, b) = graph
                .edges()
                .iter()
                .find(|e| e.0 == span.link().link)
                .ok_or_else(|| invalid("T-YC-5 segment"))?;
            if n == 0 {
                sites.push(Row::new(
                    mint(1, "site", 0)?,
                    Site {
                        name: "West".into(),
                        anchor: a.to_bytes(),
                        role: "terminal",
                    },
                ));
            }
            sites.push(Row::new(
                mint(1, "site", n + 1)?,
                Site {
                    name: ["Center", "East"][n].into(),
                    anchor: b.to_bytes(),
                    role: "terminal",
                },
            ));
        }
        let mut vehicles = Vec::new();
        let mut schedules = Vec::new();
        let mut orders = Vec::new();
        let mut demand = Vec::new();
        let mut paths = Vec::new();
        let mut infra = Vec::new();
        let draws = streams.draws(Process::Demand)?;
        for (n, &span) in f.spans.iter().enumerate() {
            let resource = mint(1, "track", n)?;
            infra.push(Row::new(
                resource,
                Infra {
                    span: Digest::hash(&span.canonical_bytes()),
                    kind: "main",
                    length_mm: span.length().get(),
                    grade_ppm: 0,
                    speed_mm_per_s: 4_000,
                    class: 1,
                    control: "restricted",
                },
            ));
            let power = mint(7, "power", n)?;
            let car = mint(3, "car", n)?;
            for (key, locomotive, length_mm) in [(power, true, 22_000), (car, false, 18_000)] {
                vehicles.push(Row::new(
                    key,
                    Vehicle {
                        locomotive,
                        length_mm,
                        initial_resource: resource,
                    },
                ));
            }
            let train = mint(2, "local", n)?;
            schedules.push(Row::new(
                train,
                Schedule {
                    symbol: format!("YC{}", n + 1),
                    vehicles: vec![power, car],
                    initial_resource: resource,
                    crew: mint(8, "crew", n)?,
                    ready: Tick::new([900_000, 1_800_000][n]),
                    legs: vec![mint(1, "service", n)?],
                },
            ));
            orders.push(Row::new(
                mint(1, "order", n)?,
                Order {
                    origin: sites[n].key,
                    destination: sites[n + 1].key,
                    car,
                    load_kg: f.card.load_kg[n],
                    due: Tick::new(HOUR),
                    rate_minor: 0,
                },
            ));
            demand.push(Row::new(
                car,
                Draw {
                    ordinal: 0,
                    word: draws.word(car, 0)?,
                },
            ));
            paths.push(vec![DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            }]);
        }
        let skeleton = graph.digest();
        let infra = InfraTable::for_generated(
            skeleton,
            Some(InfraTableHeader::synthetic(skeleton)),
            skeleton,
            infra,
        )?;
        Ok(Self {
            infra,
            vehicles,
            schedules,
            sites,
            orders,
            demand,
            paths,
        })
    }

    pub(super) fn legs(&self) -> Vec<MovementLeg<'_>> {
        self.schedules
            .iter()
            .enumerate()
            .map(|(n, s)| {
                let start = s.value.ready;
                MovementLeg {
                    key: s.value.legs[0],
                    train: s.key,
                    origin: self.orders[n].value.origin,
                    destination: self.orders[n].value.destination,
                    window: TickInterval {
                        start,
                        end: Tick::new(start.get() + 260_000),
                    },
                    route: &self.paths[n],
                    sidings: &[],
                }
            })
            .collect()
    }

    pub(super) fn bind<'a>(
        &'a self,
        graph: &'a Graph,
        legs: &'a [MovementLeg<'a>],
    ) -> MovementInputs<'a> {
        MovementInputs {
            graph,
            infra: &self.infra,
            vehicles: &self.vehicles,
            schedules: &self.schedules,
            legs,
            sites: &self.sites,
            orders: &self.orders,
            demand: &self.demand,
        }
    }

    pub(super) fn realization(
        &self,
        inputs: &MovementInputs<'_>,
        spec: &WorldSpec,
    ) -> Result<Realization, WorldError> {
        let r = inputs.roots(spec.epoch)?;
        let empty = root("frr.tyc5.empty/v1", ())?;
        let roster: Vec<_> = self.schedules.iter().map(|r| r.value.crew).collect();
        let resources: Vec<_> = self
            .infra
            .rows
            .iter()
            .map(|r| (r.key, r.value.span))
            .collect();
        let resources = root("frr.tyc5.resources/v1", resources)?;
        Ok(Realization {
            topology: NetworkRealization {
                graph: r.graph,
                infra: r.infra,
                inherited: None,
            },
            rights: RightsRealization::default(),
            operating: OperatingSetup {
                resources,
                consists_and_schedule: r.consists_and_schedule,
                epoch: spec.epoch,
            },
            traffic: TrafficScenario {
                orders: r.orders,
                demand_draw: r.demand_draw,
            },
            shippers: ShipperPopulation {
                sites: r.sites,
                private: empty,
            },
            assets: AssetAndConditionState {
                assets: resources,
                hidden_condition: empty,
            },
            crews: CrewScenario {
                boards: empty,
                employees: root("frr.tyc5.crews/v1", roster)?,
            },
            firms: SealedFirmTypes::from_root(empty),
            initial_cash: InitialCashState {
                opening_cash: Vec::new(),
            },
        })
    }
}
