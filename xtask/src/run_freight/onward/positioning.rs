//! Explicit locomotive-only services share physical dispatch and finite fleet
//! custody with freight. Their dated sections offer no freight places.
use super::*;

pub(super) fn check_capacity(
    service: &Service,
    dated: &DatedGraph,
    capacities: &CapacityTable<'_>,
) -> Result<(), String> {
    if !service.is_positioning() {
        return Ok(());
    }
    let movement = service.movement(dated)?;
    for from_stop in movement.board.stop()..movement.set_out.stop() {
        let section = Section {
            run: movement.board.run(),
            from_stop,
        };
        if !capacities
            .issued
            .iter()
            .any(|row| row.section == section && row.capacity == 0)
        {
            return Err(format!(
                "locomotive positioning train {} must offer zero freight capacity on every dated section",
                service.train,
            ));
        }
    }
    Ok(())
}

pub(super) fn report(prepared: &Prepared, movement: &MovementReplay, until: Tick) -> Vec<Value> {
    prepared
        .departure_timings
        .iter()
        .filter(|row| row.kind == ServiceKind::LocomotivePositioning && row.requested <= until)
        .map(|row| {
            let run = prepared
                .script
                .runs
                .iter()
                .find(|run| run.train == row.train)
                .expect("admitted positioning run");
            let departure = movement.observations().find_map(|(event, observation)| {
                (observation.train == row.train
                    && observation.step == 0
                    && observation.stage == MovementStage::Enter)
                    .then_some(event)
            });
            let arrival = movement.observations().find_map(|(event, observation)| {
                (observation.train == row.train
                    && observation.step as usize + 1 == run.steps.len()
                    && observation.stage == MovementStage::RearClear)
                    .then_some(event)
            });
            json!({
                "train": row.train.serial().to_string(),
                "run": occurrence(row.run),
                "status": if arrival.is_some() { "arrived" }
                    else if departure.is_some() { "departed" }
                    else { row.hold_status(until) },
                "origin_anchor": format!("{:032x}", run.steps[0].from.get()),
                "destination_anchor": format!("{:032x}", run.steps.last().expect("nonempty route").to.get()),
                "departure_event": departure,
                "arrival_event": arrival,
            })
        })
        .collect()
}
