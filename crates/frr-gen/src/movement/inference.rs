//! Inference truth over schema rows. Exogenous timing is independent of the
//! kernel. The family supplies a directed route for each service, never a
//! parser or a source-specific network object.
mod meet;
mod plan;
mod table;

use super::corridor::{MEET_RULE, Passage};
use crate::{
    generated::{Draw, InfraTable, Order, Row, SCHEMA_VERSION, Schedule, Site, Vehicle},
    performance::{ShortlinePerformance, VehicleClass},
    world::{Process, WorldError, WorldStreams, invalid, root},
};
use frr_core::{
    Digest,
    key::EntityKey,
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, Graph, LinkId, SpanRef,
    rights::{DirectedSpan, TravelDirection},
};
use std::collections::{BTreeMap, BTreeSet};
pub use table::{FailedGeneration, Movement, MovementTable};

/// A family's delivered, directed service. A fixed operating grant must
/// supply no diversions. An exogenous meeting section names the usable
/// length between fouling limits of each permitted passing siding.
#[derive(Clone, Copy)]
pub struct MovementLeg<'a> {
    pub key: EntityKey,
    pub train: EntityKey,
    pub origin: EntityKey,
    pub destination: EntityKey,
    pub window: TickInterval,
    pub route: &'a [DirectedSpan],
    pub sidings: &'a [(LinkId, Mm)],
}

pub struct MovementInputs<'a> {
    pub graph: &'a Graph,
    pub infra: &'a InfraTable,
    pub vehicles: &'a [Row<Vehicle>],
    pub schedules: &'a [Row<Schedule>],
    pub legs: &'a [MovementLeg<'a>],
    pub sites: &'a [Row<Site>],
    pub orders: &'a [Row<Order>],
    pub demand: &'a [Row<Draw>],
}

/// Preimages of the sealed input references. The same joins are checked
/// for locally generated inputs and graphs delivered by another family.
pub struct MovementRoots {
    pub graph: Digest,
    pub infra: Digest,
    pub consists_and_schedule: Digest,
    pub sites: Digest,
    pub orders: Digest,
    pub demand_draw: Digest,
}

/// Both known-answer families use ordinal zero of each loaded car's own
/// stream. The planner checks these words independently during admission.
pub(crate) fn draw_demand(
    streams: &WorldStreams,
    orders: &[Row<Order>],
) -> Result<Vec<Row<Draw>>, WorldError> {
    let draws = streams.draws(Process::Demand)?;
    let mut demand = Vec::with_capacity(orders.len());
    for order in orders {
        let car = order.value.car;
        let word = draws.word(car, 0)?;
        demand.push(Row::new(car, Draw { ordinal: 0, word }));
    }
    Ok(demand)
}

impl MovementInputs<'_> {
    pub fn roots(&self, epoch: ScenarioEpoch) -> Result<MovementRoots, WorldError> {
        use crate::generated::table;
        Ok(MovementRoots {
            graph: self.graph.digest(),
            infra: self.infra.digest()?,
            consists_and_schedule: root(
                "frr.gen.schedule/v1",
                (SCHEMA_VERSION, epoch, self.vehicles, self.schedules),
            )?,
            sites: table("frr.gen.sites/v1", self.sites)?,
            orders: table("frr.gen.orders/v1", self.orders)?,
            demand_draw: table("frr.gen.demand/v1", self.demand)?,
        })
    }

    /// HYPOTHESIS. Use the pinned Davis empty-car tare and locomotive
    /// weight, plus the realized load. A setout removes the entire car.
    /// A train may leave at any millisecond of slack before its clearance
    /// deadline. The registered draw addresses never use a global cursor.
    pub fn generate(&self, streams: &WorldStreams) -> Result<MovementTable, WorldError> {
        let model = ShortlinePerformance::load().map_err(|_| invalid("movement mass card"))?;
        let algorithm = root(
            "frr.movement/v1",
            (
                model.card_digests(),
                Digest::hash(MEET_RULE),
                meet::RULE,
                meet::LIMIT,
                "tare+load;setout-car;min(4000,posted);cumulative-ceil-ms;entry-window",
            ),
        )?;
        let runs = plan::prepare(self, streams, &model)?;
        let draws = streams.draws(Process::TrainPlans)?;
        let mut result = MovementTable::new(algorithm, self.graph);
        meet::schedule(self.graph, runs, &draws, &mut result)?;
        result.finish()?;
        Ok(result)
    }
}
