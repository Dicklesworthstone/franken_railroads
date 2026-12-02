//! Independent checks for the two-train, constant-speed corridor timetable.
//!
//! The checker binds passages to the supplied physical network and reconstructs
//! each rear clearance from the recorded head trajectory. It accepts endpoint
//! waits and off-corridor terminal staging. It does not run the meet scheduler.

use super::corridor::{Passage, Timetable, Train};
use crate::{GeneratedTopology, LinkKind};
use frr_core::{quantity::Mm, time::Tick};
use frr_net_schema::{AnchorId, LinkId, Measure, SpanRef, TrackSlot};
use std::collections::{BTreeMap, BTreeSet};

mod services;
pub use services::verify_service_timetable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    East,
    West,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerificationError {
    InvalidTrain {
        direction: Direction,
    },
    InvalidNetwork {
        link: Option<LinkId>,
        field: &'static str,
    },
    InvalidSiding {
        link: LinkId,
    },
    SidingCapacity {
        direction: Direction,
        train: Mm,
        available: Mm,
    },
    EmptyPath {
        direction: Direction,
    },
    WrongEndpoints {
        direction: Direction,
    },
    UnknownLink {
        direction: Direction,
        passage: usize,
        link: LinkId,
    },
    SpanMismatch {
        direction: Direction,
        passage: usize,
    },
    DirectionMismatch {
        direction: Direction,
        passage: usize,
    },
    DisconnectedPath {
        direction: Direction,
        passage: usize,
    },
    RepeatedAnchor {
        direction: Direction,
        passage: usize,
        anchor: AnchorId,
    },
    SidingAssignment {
        direction: Direction,
    },
    BeforeReady {
        direction: Direction,
    },
    TimeOrder {
        direction: Direction,
        passage: usize,
    },
    TravelTime {
        direction: Direction,
        passage: usize,
        expected_ms: i128,
        actual_ms: i128,
    },
    RearClearance {
        direction: Direction,
        passage: usize,
        expected: Tick,
        actual: Tick,
    },
    TrackConflict {
        link: LinkId,
        east: usize,
        west: usize,
    },
    TurnoutConflict {
        anchor: AnchorId,
        east: usize,
        west: usize,
    },
    NonMainline {
        direction: Direction,
        passage: usize,
        link: LinkId,
    },
    SequentialOverlap {
        east_enter: Tick,
        east_clear: Tick,
        west_enter: Tick,
        west_clear: Tick,
    },
    Overflow,
}

impl std::fmt::Display for VerificationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "timetable verification: {self:?}")
    }
}
impl std::error::Error for VerificationError {}

struct BoundLink {
    from: AnchorId,
    to: AnchorId,
    span: SpanRef,
    kind: LinkKind,
}

/// Validate a generated corridor timetable against its own network and trains.
///
/// Each generated link must be represented by one complete linear track span.
/// Moving times use the card's integer millisecond rounding at every link.
/// Waits occur between passages. Rear occupancy includes any later wait reached
/// before the tail clears. Both the selected siding and the terminal-to-terminal
/// paths are checked before mutual exclusion is evaluated. This establishes
/// physical feasibility for this model; it does not choose a preferred meet.
pub fn verify_timetable(
    topology: &GeneratedTopology,
    east: Train,
    west: Train,
    timetable: &Timetable,
) -> Result<(), VerificationError> {
    for (direction, train) in [(Direction::East, east), (Direction::West, west)] {
        if train.length == Mm::ZERO || train.speed_mm_per_s == 0 {
            return Err(VerificationError::InvalidTrain { direction });
        }
    }
    let network = bind_network(topology)?;
    let siding = network
        .get(&timetable.siding)
        .filter(|link| link.kind == LinkKind::PassingSiding)
        .ok_or(VerificationError::InvalidSiding {
            link: timetable.siding,
        })?;
    let (direction, parked) = if timetable.east_uses_siding {
        (Direction::East, east)
    } else {
        (Direction::West, west)
    };
    if parked.length > siding.span.length() {
        return Err(VerificationError::SidingCapacity {
            direction,
            train: parked.length,
            available: siding.span.length(),
        });
    }
    verify_path(
        &network,
        &timetable.east,
        east,
        Direction::East,
        topology.yard,
        topology.interchange,
        Some(timetable.siding),
        timetable.east_uses_siding,
    )?;
    verify_path(
        &network,
        &timetable.west,
        west,
        Direction::West,
        topology.interchange,
        topology.yard,
        Some(timetable.siding),
        !timetable.east_uses_siding,
    )?;
    verify_occupation(&timetable.east, &timetable.west)
}

fn verify_occupation(east: &[Passage], west: &[Passage]) -> Result<(), VerificationError> {
    let east_tracks: BTreeMap<_, _> = east
        .iter()
        .enumerate()
        .map(|(i, passage)| {
            (
                (passage.span.link().link, passage.span.track()),
                (i, passage),
            )
        })
        .collect();
    for (west, passage) in west.iter().enumerate() {
        let track = (passage.span.link().link, passage.span.track());
        if let Some(&(east, other)) = east_tracks.get(&track)
            && other.enter < passage.clear
            && passage.enter < other.clear
        {
            return Err(VerificationError::TrackConflict {
                link: track.0,
                east,
                west,
            });
        }
    }

    // On these generated single-track corridors, an internal anchor is one
    // turnout/track boundary. A stopped train remains behind its outgoing
    // switch until the next head entry, then occupies it until its rear clears.
    let east_turnouts: BTreeMap<_, _> = east
        .windows(2)
        .enumerate()
        .map(|(i, pair)| (pair[0].to, (i, pair[1].enter, pair[0].clear)))
        .collect();
    for (west, pair) in west.windows(2).enumerate() {
        if let Some(&(east, enter, clear)) = east_turnouts.get(&pair[0].to)
            && enter < pair[0].clear
            && pair[1].enter < clear
        {
            return Err(VerificationError::TurnoutConflict {
                anchor: pair[0].to,
                east,
                west,
            });
        }
    }
    Ok(())
}

fn bind_network(
    topology: &GeneratedTopology,
) -> Result<BTreeMap<LinkId, BoundLink>, VerificationError> {
    let invalid = |link, field| VerificationError::InvalidNetwork { link, field };
    if topology.yard == topology.interchange
        || topology
            .graph
            .anchors()
            .binary_search(&topology.yard)
            .is_err()
        || topology
            .graph
            .anchors()
            .binary_search(&topology.interchange)
            .is_err()
    {
        return Err(invalid(None, "terminal anchors"));
    }
    if topology.graph.edges().len() != topology.links.len()
        || topology.graph.spans().len() != topology.links.len()
    {
        return Err(invalid(None, "link, edge and span cardinality"));
    }
    let mut spans = BTreeMap::new();
    for &span in topology.graph.spans() {
        let id = span.link().link;
        if spans.insert(id, span).is_some()
            || !matches!(span.start(), Measure::Linear { s } if s == Mm::ZERO)
            || !matches!(span.end(), Measure::Linear { .. })
        {
            return Err(invalid(
                Some(id),
                "one complete linear span per generated link",
            ));
        }
    }
    let mut network = BTreeMap::new();
    for link in &topology.links {
        let span = *spans
            .get(&link.id)
            .ok_or_else(|| invalid(Some(link.id), "missing span"))?;
        let edge_index = topology
            .graph
            .edges()
            .binary_search_by_key(&link.id, |edge| edge.0)
            .map_err(|_| invalid(Some(link.id), "missing edge"))?;
        let (_, from, to) = topology.graph.edges()[edge_index];
        let track_kind = matches!(
            (link.kind, link.track),
            (LinkKind::Main, TrackSlot::Main(_))
                | (LinkKind::PassingSiding, TrackSlot::Siding(_))
                | (LinkKind::CustomerSpur, TrackSlot::Industry(_))
                | (LinkKind::YardLead, TrackSlot::Yard(_))
                | (LinkKind::InterchangeLead, TrackSlot::Corridor)
        );
        if (from, to) != (link.from, link.to)
            || from == to
            || span.length() != link.length
            || span.track() != link.track
            || !track_kind
        {
            return Err(invalid(Some(link.id), "link metadata differs from graph"));
        }
        if network
            .insert(
                link.id,
                BoundLink {
                    from,
                    to,
                    span,
                    kind: link.kind,
                },
            )
            .is_some()
        {
            return Err(invalid(Some(link.id), "duplicate generated link"));
        }
    }
    Ok(network)
}

#[expect(
    clippy::too_many_arguments,
    reason = "the path check verifies the path against the network, train, direction, both endpoints and the siding choice"
)]
fn verify_path(
    network: &BTreeMap<LinkId, BoundLink>,
    path: &[Passage],
    train: Train,
    direction: Direction,
    origin: AnchorId,
    destination: AnchorId,
    siding: Option<LinkId>,
    uses_siding: bool,
) -> Result<(), VerificationError> {
    let first = path
        .first()
        .ok_or(VerificationError::EmptyPath { direction })?;
    let last = path.last().expect("path is nonempty");
    if first.from != origin || last.to != destination {
        return Err(VerificationError::WrongEndpoints { direction });
    }
    if first.enter < train.ready {
        return Err(VerificationError::BeforeReady { direction });
    }
    let mut visited = BTreeSet::from([origin]);
    let mut distance = Vec::with_capacity(path.len() + 1);
    distance.push(0_u128);
    let mut siding_count = 0;
    for (i, passage) in path.iter().enumerate() {
        let id = passage.span.link().link;
        let link = network.get(&id).ok_or(VerificationError::UnknownLink {
            direction,
            passage: i,
            link: id,
        })?;
        if passage.span != link.span {
            return Err(VerificationError::SpanMismatch {
                direction,
                passage: i,
            });
        }
        if (passage.from, passage.to) != (link.from, link.to)
            && (passage.from, passage.to) != (link.to, link.from)
        {
            return Err(VerificationError::DirectionMismatch {
                direction,
                passage: i,
            });
        }
        if i > 0 && path[i - 1].to != passage.from {
            return Err(VerificationError::DisconnectedPath {
                direction,
                passage: i,
            });
        }
        if !visited.insert(passage.to) {
            return Err(VerificationError::RepeatedAnchor {
                direction,
                passage: i,
                anchor: passage.to,
            });
        }
        if link.kind == LinkKind::PassingSiding {
            if Some(id) != siding || !uses_siding {
                return Err(VerificationError::SidingAssignment { direction });
            }
            siding_count += 1;
        }
        if i > 0 && path[i - 1].exit > passage.enter {
            return Err(VerificationError::TimeOrder {
                direction,
                passage: i,
            });
        }
        let expected_ms = travel_ms(
            u128::from(passage.span.length().get()),
            train.speed_mm_per_s,
        )?;
        let actual_ms = i128::from(passage.exit.get()) - i128::from(passage.enter.get());
        if actual_ms != expected_ms {
            return Err(VerificationError::TravelTime {
                direction,
                passage: i,
                expected_ms,
                actual_ms,
            });
        }
        distance.push(
            distance[i]
                .checked_add(u128::from(passage.span.length().get()))
                .ok_or(VerificationError::Overflow)?,
        );
    }
    if siding_count != usize::from(uses_siding) {
        return Err(VerificationError::SidingAssignment { direction });
    }

    // Advance a separate head cursor to the distance at which each trailing
    // end clears a passage. This reads recorded head entries and exits,
    // including all intervening holds, without regenerating the schedule.
    let mut head_segment = 0;
    for (i, passage) in path.iter().enumerate() {
        let head_position = distance[i + 1]
            .checked_add(u128::from(train.length.get()))
            .ok_or(VerificationError::Overflow)?;
        while head_segment < path.len() && distance[head_segment + 1] < head_position {
            head_segment += 1;
        }
        let (start, remaining) = if head_segment == path.len() {
            (last.exit, head_position - distance[path.len()])
        } else {
            (
                path[head_segment].enter,
                head_position - distance[head_segment],
            )
        };
        let clear = i128::from(start.get())
            .checked_add(travel_ms(remaining, train.speed_mm_per_s)?)
            .ok_or(VerificationError::Overflow)?;
        let expected = Tick::new(i64::try_from(clear).map_err(|_| VerificationError::Overflow)?);
        if passage.clear != expected {
            return Err(VerificationError::RearClearance {
                direction,
                passage: i,
                expected,
                actual: passage.clear,
            });
        }
    }
    Ok(())
}

fn travel_ms(distance: u128, speed: u64) -> Result<i128, VerificationError> {
    let numerator = distance
        .checked_mul(1000)
        .ok_or(VerificationError::Overflow)?;
    let divisor = u128::from(speed);
    let milliseconds = numerator / divisor + u128::from(numerator % divisor != 0);
    i128::try_from(milliseconds).map_err(|_| VerificationError::Overflow)
}
