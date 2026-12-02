//! Verify the separate no-meet variant without asking the scheduler to build it.
use super::{
    Direction, VerificationError, bind_network, verify_occupation, verify_path, verify_timetable,
};
use crate::movement::corridor::{ServiceTimetable, Train};
use crate::{GeneratedTopology, LinkKind};
use frr_core::quantity::Mm;

/// Check both variants against the same physical network and tail-clearance
/// rules. A sequential claim must use only the main route, and one complete
/// rear clearance must precede the other departure. Equality is a safe release.
pub fn verify_service_timetable(
    topology: &GeneratedTopology,
    east: Train,
    west: Train,
    timetable: &ServiceTimetable,
) -> Result<(), VerificationError> {
    let ServiceTimetable::Sequential(table) = timetable else {
        return verify_timetable(
            topology,
            east,
            west,
            timetable.meet().expect("meet variant"),
        );
    };
    for (direction, train) in [(Direction::East, east), (Direction::West, west)] {
        if train.length == Mm::ZERO || train.speed_mm_per_s == 0 {
            return Err(VerificationError::InvalidTrain { direction });
        }
    }
    let network = bind_network(topology)?;
    for (direction, path) in [
        (Direction::East, &table.east),
        (Direction::West, &table.west),
    ] {
        for (passage, step) in path.iter().enumerate() {
            let link = step.span.link().link;
            if let Some(bound) = network.get(&link)
                && !matches!(
                    bound.kind,
                    LinkKind::Main | LinkKind::YardLead | LinkKind::InterchangeLead
                )
            {
                return Err(VerificationError::NonMainline {
                    direction,
                    passage,
                    link,
                });
            }
        }
    }
    verify_path(
        &network,
        &table.east,
        east,
        Direction::East,
        topology.yard,
        topology.interchange,
        None,
        false,
    )?;
    verify_path(
        &network,
        &table.west,
        west,
        Direction::West,
        topology.interchange,
        topology.yard,
        None,
        false,
    )?;
    verify_occupation(&table.east, &table.west)?;
    // verify_path has established nonempty, correctly timed paths.
    let east_enter = table.east[0].enter;
    let west_enter = table.west[0].enter;
    let east_clear = table.east.last().unwrap().clear;
    let west_clear = table.west.last().unwrap().clear;
    if east_clear > west_enter && west_clear > east_enter {
        return Err(VerificationError::SequentialOverlap {
            east_enter,
            east_clear,
            west_enter,
            west_clear,
        });
    }
    Ok(())
}
