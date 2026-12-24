//! The return uses the original shipper channel. Only the allocator can
//! pair an acknowledged request with this release. Only committed spot work
//! can then turn the pair into a loaded shipping instruction.
use super::*;
use frr_econ::shipment::instructions::{
    AssignedCar, InstructionBook, LoadingEvidence, ShippingInstructions,
};
use frr_kernel::boarding::{
    BoardingInput, BoardingRow, ReadinessCause, ReadinessOrder, ScheduledReadiness,
};

impl Program {
    pub(in crate::run_freight) fn admit(
        &self,
        carrier: RailroadId,
        opening: &mut Orders,
        later: &mut Orders,
    ) -> Result<(), String> {
        if self.orders.is_empty()
            || self.retry_ms <= self.decision_ms
            || self.loading_ms == 0
            || self.payload_kg == 0
            || self.unloading.site == self.site
            || self.unloading.setout_ms == 0
            || self.unloading.spot_ms == 0
            || self.unloading.unload_ms == 0
        {
            return Err(
                "return requires positive work, a new destination and a later retry".into(),
            );
        }
        physical::key(3, self.car)?;
        physical::key(2, self.train)?;
        let mut requests = BTreeSet::new();
        let mut promises = BTreeSet::new();
        for order in &self.orders {
            let key = (order.shipper, order.request);
            let record = opening
                .remove(&key)
                .ok_or("missing or repeated acknowledged return order")?;
            if !requests.insert(order.request)
                || !promises.insert(order.promise)
                || record.ack.committed_by.origin != physical::key(6, u64::from(carrier.get()))?
                || record.ack.committed_by.t >= self.decision_ms
                || record.order.window.start <= self.decision_ms
                || record.order.count != 1
            {
                return Err("return requires unique, observed single-car orders with a later loading window".into());
            }
            later.insert(key, record);
        }
        Ok(())
    }

    pub(super) fn requests(&self, orders: &Orders) -> Vec<OrderRequest> {
        self.orders
            .iter()
            .map(|row| {
                let record = orders[&(row.shipper, row.request)];
                let lane = record.quote.rfq.lane;
                let order = record.order;
                OrderRequest {
                    id: row.request,
                    priority: row.priority,
                    site: order.site,
                    shipment: order.shipment,
                    promise: ServicePromiseId(row.promise),
                    car_type: order.car_type,
                    count: order.count,
                    loading_yard: YardId::new(lane.origin),
                    destination: YardId::new(lane.destination),
                    window: (order.window.start, order.window.end),
                    loading_ms: DurationMs::new(self.loading_ms),
                    reported_at: record.ack.committed_by.t,
                }
            })
            .collect()
    }
}

impl Booking {
    pub(super) fn instruct(
        &self,
        facility: &UnloadingReplay,
        until: Tick,
    ) -> Result<Shipment, String> {
        let car = self.job.car;
        let placed = facility
            .reload_placement()
            .ok_or("no placement for return instruction")?;
        let recorded_by = facility
            .reload_completion()
            .ok_or("no committed return load")?;
        let actual = facility.car(car).ok_or("return lost its equipment")?;
        if placed.t != self.assignment.loading_start
            || recorded_by.t != self.assignment.loaded_ready
            || actual.load != self.job.payload
        {
            return Err("return loading differs from the checked reservation".into());
        }
        let shipment = self.record.order.shipment;
        let order = self.record.ack.order;
        let sender = self.record.quote.rfq.shipper;
        let mut book = InstructionBook::new(
            self.record,
            &[AssignedCar {
                car,
                planned_supply_ms: self.assignment.loading_start,
            }],
        )
        .map_err(|e| format!("return assignment: {e:?}"))?;
        let evidence = LoadingEvidence {
            shipment,
            order,
            car,
            site: self.job.site,
            origin: self.facts.yard.get(),
            placed_ms: placed.t,
            completed_ms: recorded_by.t,
            load_kg: actual.load.get(),
            recorded_by,
            source: digest((
                self.job.assignment,
                facility.checkpoint().digest(),
                placed,
                recorded_by,
            ))?,
        };
        let instruction = ShippingInstructions {
            shipment,
            order,
            car,
            destination: self.request.destination.get(),
            payer: sender,
            load_kg: self.job.payload.get(),
        };
        let event = EventKey {
            t: recorded_by.t,
            round: recorded_by.round,
            phase: Phase::Decision,
            oseq: self
                .job
                .decision
                .oseq
                .checked_add(1)
                .ok_or("return sequence exhausted")?,
            ..self.job.decision
        };
        let loaded = book
            .instruct(sender, instruction, evidence, event, until)
            .map_err(|e| format!("return shipping instruction: {e:?}"))?;
        let checked = &self.assignment.loaded;
        let release = loaded.released(self.request.promise);
        if release.car != checked.trip.car
            || release.shipment != checked.trip.shipment
            || release.origin != self.movement.from
            || release.destination != self.movement.to
            || release.promise != checked.trip.promise
            || release.ready != self.assignment.loaded_ready
        {
            return Err("loaded instruction does not execute the return reservation".into());
        }
        Ok(Shipment {
            key: (sender, self.request.id),
            loaded,
            assignment: self.job.assignment,
            promise: self.request.promise.0,
            revision: checked.trip.revision,
            itinerary: checked.receipt.itinerary,
            arrival: None,
            detention: None,
        })
    }

    pub(super) fn board(
        &self,
        shipment: &Shipment,
        table: &Timetable,
        until: Tick,
    ) -> Result<BoardingReplay, String> {
        let car = shipment.loaded.car();
        let row = BoardingRow {
            stop: self.movement.board.clone(),
            block: self.movement.block,
            cars: vec![car],
            superseded_at: None,
        };
        let boarding = row.boarding();
        let committed_by = shipment.loaded.instructions_by();
        let input = BoardingInput {
            input: digest((self.job.assignment, shipment.loaded.identity()))?,
            epoch: table.epoch(),
            rows: vec![row],
            readiness: vec![ScheduledReadiness {
                boarding,
                car,
                at: shipment.loaded.released_ms(),
                order: ReadinessOrder::AfterClose,
            }],
        };
        let mut replay = BoardingReplay::with_causes(
            input,
            vec![ReadinessCause {
                boarding,
                car,
                committed_by,
            }],
        )
        .map_err(|e| format!("return boarding input: {e:?}"))?;
        replay
            .run_until(until, u64::MAX)
            .map_err(|e| format!("return boarding: {e:?}"))?;
        Ok(replay)
    }
}
