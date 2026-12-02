//! Replace a booked suffix after an admitted, delivered missed-boarding report.
//! The caller supplies delivered facts; this module has no truth-world reader.
//! Historical reservations and the original shipment/promise survive replanning.

use std::collections::BTreeMap;

use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{EntityKey, ShipmentId, YardId},
    time::Tick,
};
use frr_plan::{
    check::{
        connections::{Boarding, CarReadiness, ConnectionFault, check_connection},
        itinerary::{CheckInput, ReleasedCar},
    },
    schema::ServicePromiseId,
};

use crate::{
    booking::{
        BookingFault, BookingOutcome, FreightBook, Section, SectionOwnership, book_one, sections,
        trip_sections,
    },
    itinerary::{CheckedTrip, Gap, SearchFault},
};

/// One admitted report about a particular booked boarding. Times are facts
/// delivered to the planner, not a request to inspect the car's hidden state.
/// arrived_at is the actual arrival at location; ready_at may be later.
/// delivered_at pins the first delivery; a redelivery may use a later built_at
/// with the identical payload. Reusing an id with a different payload is an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissReport {
    pub id: Digest,
    pub car: EntityKey,
    pub shipment: ShipmentId,
    pub promise: ServicePromiseId,
    /// Digest of the active itinerary, including its revision.
    pub replaces: Digest,
    pub missed_leg: usize,
    pub location: YardId,
    pub arrived_at: Tick,
    pub ready_at: Tick,
    pub observed_at: Tick,
    pub delivered_at: Tick,
}

#[derive(Clone, Debug)]
pub struct RecoveryDecision {
    pub report: MissReport,
    /// A repeated report returns its original outcome without another replan.
    pub repeated: bool,
    /// Slot holders at the original decision, retained even if a later revision frees space.
    pub blocked_space: Option<SectionOwnership>,
    pub outcome: RecoveryOutcome,
}

#[derive(Clone, Debug)]
pub enum RecoveryOutcome {
    Replaced {
        previous: Digest,
        trip: Box<CheckedTrip>,
        /// Frozen transfer row admitting the first new boarding after an
        /// earlier inbound leg. The itinerary itself contains the suffix.
        opening_transfer: Option<usize>,
    },
    Unchanged {
        active: Digest,
        reason: BookingOutcome,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryFault {
    ReportIdConflict(Digest),
    UnknownCar(EntityKey),
    WrongShipment,
    WrongPromise,
    StaleItinerary { expected: Digest, supplied: Digest },
    MissingLeg(usize),
    WrongLocation { expected: YardId, supplied: YardId },
    InvalidChronology,
    MissBeforeCutoff { cutoff: Tick, observed: Tick },
    Undelivered { delivered: Tick, built_at: Tick },
    ConflictingArrival { previous: Tick, supplied: Tick },
    RevisionOverflow,
    Booking(BookingFault),
    Search(SearchFault),
    OpeningWitness,
    ReservationInvariant(Section),
}

/// The inbound movement remains the carrier/connection anchor even if a
/// replacement's first boarding is subsequently missed at the same yard.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArrivalAnchor {
    movement: usize,
    arrived_at: Tick,
}

impl FreightBook {
    /// Replan from the report's location no earlier than report delivery.
    /// No route leaves the active itinerary, history and reservations intact.
    /// Valid no-route decisions are retained for idempotent retry; malformed
    /// reports are refused without recording an attempt or advancing the clock.
    pub fn recover(
        &mut self,
        report: MissReport,
        built_at: Tick,
    ) -> Result<RecoveryDecision, RecoveryFault> {
        if let Some(previous) = self.reports.get(&report.id)
            && previous.report != report
        {
            return Err(RecoveryFault::ReportIdConflict(report.id));
        }
        self.check_clock(built_at).map_err(RecoveryFault::Booking)?;
        if let Some(previous) = self.reports.get(&report.id) {
            let mut repeated = previous.clone();
            repeated.repeated = true;
            self.last_built_at = Some(built_at);
            return Ok(repeated);
        }
        let booking = self
            .cars
            .get(&report.car)
            .ok_or(RecoveryFault::UnknownCar(report.car))?;
        if report.shipment != booking.original.release.shipment {
            return Err(RecoveryFault::WrongShipment);
        }
        if report.promise != booking.original.release.promise {
            return Err(RecoveryFault::WrongPromise);
        }
        let current = &booking.current;
        let previous = current.receipt.itinerary;
        if report.replaces != previous {
            return Err(RecoveryFault::StaleItinerary {
                expected: previous,
                supplied: report.replaces,
            });
        }
        let missed = current
            .trip
            .legs
            .get(report.missed_leg)
            .ok_or(RecoveryFault::MissingLeg(report.missed_leg))?;
        if report.location != missed.yard {
            return Err(RecoveryFault::WrongLocation {
                expected: missed.yard,
                supplied: report.location,
            });
        }
        if report.arrived_at > report.ready_at
            || report.ready_at > report.observed_at
            || report.observed_at > report.delivered_at
        {
            return Err(RecoveryFault::InvalidChronology);
        }
        if report.observed_at < missed.cutoff {
            return Err(RecoveryFault::MissBeforeCutoff {
                cutoff: missed.cutoff,
                observed: report.observed_at,
            });
        }
        if built_at < report.delivered_at {
            return Err(RecoveryFault::Undelivered {
                delivered: report.delivered_at,
                built_at,
            });
        }
        let revision = current
            .trip
            .revision
            .checked_add(1)
            .ok_or(RecoveryFault::RevisionOverflow)?;
        let anchor = if report.missed_leg > 0 {
            let inbound = report.missed_leg - 1;
            if report.arrived_at < current.trip.legs[inbound].planned_depart {
                return Err(RecoveryFault::InvalidChronology);
            }
            Some(ArrivalAnchor {
                movement: current.witnesses[inbound].movement,
                arrived_at: report.arrived_at,
            })
        } else {
            if let Some(anchor) = booking.anchor
                && report.arrived_at != anchor.arrived_at
            {
                // A new miss at the same yard cannot silently revise the
                // delivered inbound-arrival fact used by the previous issue.
                return Err(RecoveryFault::ConflictingArrival {
                    previous: anchor.arrived_at,
                    supplied: report.arrived_at,
                });
            }
            booking.anchor
        };

        let mut retained = booking.retained.clone();
        for witness in &current.witnesses[..report.missed_leg] {
            retained.extend(sections(&self.movements[witness.movement]));
        }
        let mut old_sections = trip_sections(&self.movements, current);
        old_sections.extend(booking.retained.iter().copied());
        let mut utilization = self.utilization.clone();
        for section in old_sections.difference(&retained) {
            let usage = utilization
                .get_mut(section)
                .ok_or(RecoveryFault::ReservationInvariant(*section))?;
            usage.booked = usage
                .booked
                .checked_sub(1)
                .ok_or(RecoveryFault::ReservationInvariant(*section))?;
        }

        let release = ReleasedCar {
            origin: report.location,
            ready: report.ready_at,
            ..booking.original.release
        };
        let (starts, opening_gap) = self.opening_routes(anchor, &report, built_at);
        let input = CheckInput {
            cut: recovery_cut(self.cut, &report, built_at),
            plan: self.plan,
            release,
            movements: &self.movements,
            transfers: &self.transfers,
            carried: &[],
            ready_orders: &[],
            local: None,
        };
        let outcome = book_one(&input, built_at, revision, &mut utilization, |index| {
            anchor.is_none() || starts.contains_key(&index)
        })
        .map_err(RecoveryFault::Search)?;

        let outcome = match outcome {
            BookingOutcome::Booked(trip) => {
                let first = trip
                    .witnesses
                    .first()
                    .ok_or(RecoveryFault::OpeningWitness)?
                    .movement;
                let opening_transfer = match anchor {
                    Some(anchor) => {
                        let transfer = *starts.get(&first).ok_or(RecoveryFault::OpeningWitness)?;
                        // Recheck the selected opening edge against the
                        // independent dated-boarding predicate before commit.
                        if !self.opening_admitted(anchor, transfer, &report, built_at) {
                            return Err(RecoveryFault::OpeningWitness);
                        }
                        Some(transfer)
                    }
                    None => None,
                };
                let replacement_sections = trip_sections(&self.movements, &trip);
                if let Some(section) = replacement_sections.intersection(&retained).next() {
                    return Err(RecoveryFault::ReservationInvariant(*section));
                }
                let booking = self
                    .cars
                    .get_mut(&report.car)
                    .expect("validated active car");
                booking.history.push(booking.current.clone());
                booking.current = (*trip).clone();
                booking.retained = retained;
                booking.anchor = anchor;
                self.utilization = utilization;
                RecoveryOutcome::Replaced {
                    previous,
                    trip,
                    opening_transfer,
                }
            }
            BookingOutcome::NoItinerary {
                first_gap,
                reachable_movements,
            } => {
                let first_gap = if reachable_movements == 0 {
                    opening_gap.unwrap_or(first_gap)
                } else {
                    first_gap
                };
                RecoveryOutcome::Unchanged {
                    active: previous,
                    reason: BookingOutcome::NoItinerary {
                        first_gap,
                        reachable_movements,
                    },
                }
            }
            reason => RecoveryOutcome::Unchanged {
                active: previous,
                reason,
            },
        };
        let blocked_space = match &outcome {
            RecoveryOutcome::Unchanged {
                reason: BookingOutcome::Capacity { section },
                ..
            } => Some(
                self.section_ownership(*section)
                    .map_err(RecoveryFault::Booking)?,
            ),
            _ => None,
        };
        let decision = RecoveryDecision {
            report,
            repeated: false,
            blocked_space,
            outcome,
        };
        self.reports.insert(report.id, decision.clone());
        self.last_built_at = Some(built_at);
        Ok(decision)
    }

    fn opening_routes(
        &self,
        anchor: Option<ArrivalAnchor>,
        report: &MissReport,
        built_at: Tick,
    ) -> (BTreeMap<usize, usize>, Option<Gap>) {
        let Some(anchor) = anchor else {
            return (BTreeMap::new(), None);
        };
        let inbound = &self.movements[anchor.movement];
        let mut candidates: Vec<_> = self
            .transfers
            .iter()
            .enumerate()
            .filter(|(_, t)| t.inbound == anchor.movement)
            .filter(|(_, t)| {
                self.movements
                    .get(t.outbound)
                    .is_some_and(|out| out.from == report.location)
            })
            .map(|(i, _)| i)
            .collect();
        candidates.sort_by_key(|&i| {
            let transfer = self.transfers[i];
            let out = &self.movements[transfer.outbound];
            (
                out.board.run(),
                out.board.stop(),
                out.block,
                out.set_out.stop(),
                transfer
                    .handoff
                    .map(|h| (h.interchange, h.from, h.to, h.eligible_at)),
                transfer.standard,
            )
        });
        let mut starts = BTreeMap::new();
        let mut gap = None;
        for i in candidates {
            let transfer = self.transfers[i];
            let out = &self.movements[transfer.outbound];
            let Some(cutoff) = out.board.cutoff(out.block) else {
                continue;
            };
            let handoff = match transfer.handoff {
                None if inbound.carrier == out.carrier => Ok(None),
                Some(h)
                    if inbound.carrier != out.carrier
                        && h.from == inbound.carrier
                        && h.to == out.carrier =>
                {
                    Ok(Some(h.eligible_at))
                }
                _ => Err(()),
            };
            let ready = report.ready_at.max(built_at);
            let later = handoff
                .as_ref()
                .ok()
                .copied()
                .flatten()
                .map_or(ready, |at| at.max(ready));
            let check = check_connection(
                &out.board,
                Boarding {
                    run: out.board.run(),
                    stop: out.board.stop(),
                    block: out.block,
                },
                report.car,
                cutoff,
                CarReadiness::Transfer {
                    arrival: anchor.arrived_at,
                    standard: transfer.standard,
                },
                Some(later),
                None,
            );
            if let Err(ConnectionFault::Missed { .. } | ConnectionFault::UnprovenOrder) = check {
                if gap.is_none()
                    || matches!(gap, Some(Gap::MissedBoarding { cutoff: previous, .. }) if previous < cutoff)
                {
                    gap = Some(Gap::MissedBoarding {
                        run: out.board.run(),
                        stop: out.board.stop(),
                        block: out.block,
                        cutoff,
                    });
                }
            } else if check.is_ok() {
                if handoff.is_ok() {
                    starts.entry(transfer.outbound).or_insert(i);
                } else if !matches!(gap, Some(Gap::MissingHandoff { .. })) {
                    gap = Some(Gap::MissingHandoff {
                        inbound: inbound.board.run(),
                        outbound: out.board.run(),
                    });
                }
            }
        }
        (
            starts,
            gap.or(Some(Gap::MissingConnection {
                yard: report.location,
                after: Some(inbound.board.run()),
            })),
        )
    }

    fn opening_admitted(
        &self,
        anchor: ArrivalAnchor,
        index: usize,
        report: &MissReport,
        built_at: Tick,
    ) -> bool {
        let Some(transfer) = self.transfers.get(index) else {
            return false;
        };
        if transfer.inbound != anchor.movement {
            return false;
        }
        let Some(inbound) = self.movements.get(transfer.inbound) else {
            return false;
        };
        let Some(out) = self.movements.get(transfer.outbound) else {
            return false;
        };
        if inbound.to != report.location || out.from != report.location {
            return false;
        }
        let Some(cutoff) = out.board.cutoff(out.block) else {
            return false;
        };
        let mut ready = report.ready_at.max(built_at);
        match transfer.handoff {
            None if inbound.carrier == out.carrier => {}
            Some(h)
                if inbound.carrier != out.carrier
                    && h.from == inbound.carrier
                    && h.to == out.carrier =>
            {
                ready = ready.max(h.eligible_at);
            }
            _ => return false,
        }
        check_connection(
            &out.board,
            Boarding {
                run: out.board.run(),
                stop: out.board.stop(),
                block: out.block,
            },
            report.car,
            cutoff,
            CarReadiness::Transfer {
                arrival: anchor.arrived_at,
                standard: transfer.standard,
            },
            Some(ready),
            None,
        )
        .is_ok()
    }
}

fn recovery_cut(base: EvidenceCutId, report: &MissReport, built_at: Tick) -> EvidenceCutId {
    let mut bytes = b"frr-plan/recovery-cut/v1\0".to_vec();
    bytes.extend(base.to_bytes());
    bytes.extend(report.id.to_bytes());
    bytes.extend(report.car.to_bytes());
    bytes.extend(report.shipment.to_bytes());
    bytes.extend(report.promise.0.to_be_bytes());
    bytes.extend(report.replaces.to_bytes());
    bytes.extend((report.missed_leg as u64).to_be_bytes());
    bytes.extend(report.location.to_bytes());
    for at in [
        report.arrived_at,
        report.ready_at,
        report.observed_at,
        report.delivered_at,
        built_at,
    ] {
        bytes.extend(at.to_bytes());
    }
    EvidenceCutId::from_digest(Digest::hash(&bytes))
}
