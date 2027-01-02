use super::*;
use crate::{
    generated::{Draw, Infra, InfraTable, InfraTableHeader, Order, Row, Schedule, Site, Vehicle},
    movement::inference::{MovementLeg, draw_demand},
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
        let skeleton = graph.digest();
        let mut entities = Entities::new(skeleton);
        let mut slot = 0;
        let mut mint = |kind, role: &str, serial: usize| -> Result<EntityKey, WorldError> {
            slot += 1;
            let kind = kinds
                .kind(kind)
                .map_err(|_| invalid("T-YC-5 entity kind"))?;
            entities.mint(slot, kind, root("frr.tyc5.entity/v1", (role, serial))?)
        };
        let mut sites = Vec::new();
        for (name, anchor) in ["West", "Center", "East"].into_iter().zip(f.anchors) {
            let id = mint(1, "site", sites.len())?;
            let site = Site {
                name: name.into(),
                anchor: anchor.to_bytes(),
                role: "terminal",
            };
            sites.push(Row::new(id, site));
        }
        let mut vehicles = Vec::new();
        let mut schedules = Vec::new();
        let mut orders = Vec::new();
        let mut paths = Vec::new();
        let mut infra = Vec::new();
        for (n, &span) in f.spans.iter().enumerate() {
            let resource = mint(1, "track", n)?;
            let track = Infra {
                span: Digest::hash(&span.canonical_bytes()),
                kind: "main",
                length_mm: span.length().get(),
                grade_ppm: 0,
                speed_mm_per_s: 4_000,
                class: 1,
                control: "restricted",
            };
            infra.push(Row::new(resource, track));
            let power = mint(7, "power", n)?;
            let car = mint(3, "car", n)?;
            for (key, locomotive, length_mm) in [(power, true, 22_000), (car, false, 18_000)] {
                let vehicle = Vehicle {
                    locomotive,
                    length_mm,
                    initial_resource: resource,
                };
                vehicles.push(Row::new(key, vehicle));
            }
            let train = mint(2, "local", n)?;
            let schedule = Schedule {
                symbol: format!("YC{}", n + 1),
                vehicles: vec![power, car],
                initial_resource: resource,
                crew: mint(8, "crew", n)?,
                ready: Tick::new([900_000, 1_800_000][n]),
                legs: vec![mint(1, "service", n)?],
            };
            schedules.push(Row::new(train, schedule));
            let order = Order {
                origin: sites[n].key,
                destination: sites[n + 1].key,
                car,
                load_kg: f.card.load_kg[n],
                due: Tick::new(HOUR),
                rate_minor: 0,
            };
            orders.push(Row::new(mint(1, "order", n)?, order));
            paths.push(vec![DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            }]);
        }
        let header = InfraTableHeader::synthetic(skeleton);
        let infra = InfraTable::for_generated(skeleton, Some(header), skeleton, infra)?;
        Ok(Self {
            infra,
            vehicles,
            schedules,
            sites,
            demand: draw_demand(streams, &orders)?,
            orders,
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
}
