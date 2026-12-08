//! Explicit synthetic interchange agreements and actual custody readiness.
//!
//! Timetable eligibility is a planning constraint. Only a committed qualifying
//! handoff event makes a car available to its receiving carrier.
use super::*;
use frr_core::{
    key::{EventKey, HandoffAttemptId, HandoffLineageId, InterchangeId, RailroadId, YardId},
    service::{CustodyOn, EvidenceId, EvidenceRef, HandoffState},
};
use frr_kernel::{
    movement::{
        MovementReplay, ReplayOptions,
        connection::YardAnchorBinding,
        interchange::{
            HandoffAttempt, HandoffDocument, HandoffEventKind, HandoffMember, compile_handoffs,
        },
    },
    terminal::{TerminalJob, TerminalReplay},
};
use frr_plan::{check::itinerary::Handoff, schema::CustodyTrigger};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Agreement {
    attempt: u64,
    interchange: u32,
    rule_version: u32,
    custody_on: Trigger,
    from_carrier: u32,
    to_carrier: u32,
    yard: u32,
    offered_ms: i64,
    acknowledged_ms: i64,
    cutoff_ms: i64,
    capacity_cars: u32,
    members: Vec<Member>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Trigger {
    PhysicalDelivery,
    ConfirmedReceipt,
    DeliveryWithDocumentation,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    car: u64,
    inbound_train: u64,
    lineage: u64,
    #[serde(default)]
    required_documents: Vec<Evidence>,
    #[serde(default)]
    documentation: Vec<Document>,
    received_ms: Option<i64>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    id: u32,
    version: u32,
}

impl Evidence {
    fn bind(self) -> EvidenceRef {
        EvidenceRef {
            id: EvidenceId::new(self.id),
            version: self.version,
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    at_ms: i64,
    evidence: Evidence,
}

pub(super) fn bind(
    rows: &[Agreement],
    source: &crate::run_physical::source::Source,
    onward: &[super::onward::Service],
    yards: &[YardAnchorBinding],
    jobs: &[TerminalJob],
    deferred_jobs: &[TerminalJob],
) -> Result<Vec<HandoffAttempt>, String> {
    let trains = source
        .script
        .runs
        .iter()
        .map(|run| Ok(run.train))
        .chain(onward.iter().map(super::onward::Service::train))
        .collect::<Result<BTreeSet<_>, String>>()?;
    let mut attempts = BTreeSet::new();
    let mut lineages = BTreeSet::new();
    let mut result = Vec::new();
    for row in rows {
        let attempt = HandoffAttemptId::new_checked(row.attempt);
        if !attempts.insert(attempt) {
            return Err("duplicate declared interchange attempt".into());
        }
        if !yards.iter().any(|yard| yard.yard.get() == row.yard) {
            return Err("declared interchange has no physical yard".into());
        }
        if row.from_carrier == row.to_carrier {
            return Err("an interchange must change the declared custodian".into());
        }
        if row.members.is_empty()
            || row
                .members
                .iter()
                .any(|member| member.inbound_train != row.members[0].inbound_train)
        {
            return Err(
                "a terminal interchange attempt requires a nonempty cut from one inbound train"
                    .into(),
            );
        }
        let mut members = Vec::new();
        for member in &row.members {
            let car = physical::key(3, member.car)?;
            let inbound = physical::key(2, member.inbound_train)?;
            if source.script.roster.car(car).is_none() || !trains.contains(&inbound) {
                return Err(
                    "declared interchange member has no physical car or inbound train".into(),
                );
            }
            if !jobs
                .iter()
                .chain(deferred_jobs)
                .any(|job| job.car == car && job.train == inbound && job.yard.get() == row.yard)
            {
                return Err(
                    "declared interchange member has no terminal job at its inbound yard".into(),
                );
            }
            let lineage = HandoffLineageId::new_checked(member.lineage);
            if !lineages.insert((car, lineage)) {
                return Err(
                    "duplicate car and lineage across declared interchange attempts".into(),
                );
            }
            members.push(HandoffMember {
                car,
                inbound,
                lineage,
                required_documents: member
                    .required_documents
                    .iter()
                    .map(|row| row.bind())
                    .collect(),
                documentation: member
                    .documentation
                    .iter()
                    .map(|row| HandoffDocument {
                        at: Tick::new(row.at_ms),
                        evidence: row.evidence.bind(),
                    })
                    .collect(),
                received_at: member.received_ms.map(Tick::new),
            });
        }
        result.push(HandoffAttempt {
            attempt,
            trigger: CustodyTrigger {
                interchange: InterchangeId::new_checked(row.interchange),
                rule_version: row.rule_version,
                on: match row.custody_on {
                    Trigger::PhysicalDelivery => CustodyOn::PhysicalDelivery,
                    Trigger::ConfirmedReceipt => CustodyOn::ConfirmedReceipt,
                    Trigger::DeliveryWithDocumentation => CustodyOn::DeliveryWithDocumentation,
                },
            },
            from: RailroadId::new_checked(row.from_carrier),
            to: RailroadId::new_checked(row.to_carrier),
            yard: YardId::new(row.yard),
            offered_at: Tick::new(row.offered_ms),
            acknowledged_at: Tick::new(row.acknowledged_ms),
            cutoff: Tick::new(row.cutoff_ms),
            capacity_cars: row.capacity_cars,
            members,
        });
    }
    Ok(result)
}

/// Compile an attempt only from actual completed visits. Later-stage members
/// are admitted after their real inbound carriage and handling become known.
/// All proposed writes are validated before extending the caller's options.
pub(super) fn admit(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &[YardAnchorBinding],
    attempts: &[HandoffAttempt],
    admitted: &mut BTreeSet<HandoffAttemptId>,
    options: &mut ReplayOptions,
) -> Result<bool, String> {
    let ready = attempts
        .iter()
        .filter(|attempt| {
            !admitted.contains(&attempt.attempt)
                && attempt
                    .members
                    .iter()
                    .all(|member| work.completion(member.car, member.inbound).is_some())
        })
        .cloned()
        .collect::<Vec<_>>();
    if ready.is_empty() {
        return Ok(false);
    }
    let plan = compile_handoffs(source, work, yards, &ready)
        .map_err(|error| format!("physical interchange admission: {error}"))?;
    options.switches.extend_from_slice(plan.switches());
    options.handoffs.extend_from_slice(plan.handoffs());
    admitted.extend(ready.iter().map(|attempt| attempt.attempt));
    Ok(true)
}

/// A missing receipt means the car remains held. It supplies no readiness
/// timestamp and cannot produce a report claiming that the car was available.
pub(super) fn readiness(
    source: &MovementReplay,
    car: EntityKey,
    inbound: EntityKey,
    target: RailroadId,
    handoff: Option<Handoff>,
    available: Tick,
    completed_by: EventKey,
) -> Result<Option<(Tick, EventKey)>, String> {
    let Some(handoff) = handoff else {
        // A later itinerary may use a same-carrier opening transfer relative
        // to a historical inbound train. That does not return custody after
        // an already-committed transfer to another carrier.
        match source.roster().location(car) {
            Some(frr_kernel::entity::CarLocation::External(custodian)) if custodian != target => {
                return Ok(None);
            }
            Some(frr_kernel::entity::CarLocation::Train(train)) if train != inbound => {
                return Ok(None);
            }
            None => return Err("interchange readiness names an absent physical car".into()),
            _ => {}
        }
        return Ok(Some((available, completed_by)));
    };
    if handoff.to != target {
        return Err("checked interchange does not serve the target carrier".into());
    }
    let Some(transfer) = source
        .handoff_transfer(car, inbound, handoff)
        .map_err(|error| format!("physical interchange readiness: {error}"))?
    else {
        return Ok(None);
    };
    let cause = transfer.committed_by.max(completed_by);
    Ok(Some((available.max(cause.t), cause)))
}

/// The observer sees only committed workflow events and custody boundaries.
/// Declared future documentation, confirmations, and attempts are not facts.
pub(super) fn report(source: &MovementReplay) -> Value {
    let events = source
        .handoff_events()
        .map(|event| {
            let mut row = json!({
                "committed_by": event.committed_by,
                "attempt": event.attempt.get().to_string(),
                "interchange": event.interchange.get(),
                "applied": event.applied,
                "state": match &event.state {
                    HandoffState::Offered { .. } => "offered",
                    HandoffState::Acknowledged { .. } => "acknowledged",
                    HandoffState::Delivered { .. } => "delivered",
                    HandoffState::Received { .. } => "received",
                    HandoffState::Refused { .. } => "refused",
                    HandoffState::Expired { .. } => "expired",
                },
            });
            let kind = match &event.kind {
                HandoffEventKind::Offered => "offered",
                HandoffEventKind::Acknowledged => "acknowledged",
                HandoffEventKind::Refused(cause) => {
                    row["cause"] = json!(format!("{cause:?}"));
                    "refused"
                }
                HandoffEventKind::Delivered { car, lineage } => {
                    row["car"] = json!(car.serial().to_string());
                    row["lineage"] = json!(lineage.get().to_string());
                    "delivered"
                }
                HandoffEventKind::Documentation {
                    car,
                    lineage,
                    evidence,
                } => {
                    row["car"] = json!(car.serial().to_string());
                    row["lineage"] = json!(lineage.get().to_string());
                    row["evidence"] = json!({"id":evidence.id.get(),"version":evidence.version});
                    "documentation"
                }
                HandoffEventKind::Received { car, lineage } => {
                    row["car"] = json!(car.serial().to_string());
                    row["lineage"] = json!(lineage.get().to_string());
                    "received"
                }
                HandoffEventKind::Expired => "expired",
            };
            row["kind"] = json!(kind);
            row
        })
        .collect::<Vec<_>>();
    let transfers = source
        .custody_transfers()
        .map(|transfer| {
            json!({
                "car": transfer.car.serial().to_string(),
                "inbound_train": transfer.arrival.train.serial().to_string(),
                "from_carrier": transfer.from.get(), "to_carrier": transfer.to.get(),
                "interchange": transfer.interchange.get(),
                "attempt": transfer.attempt.get().to_string(),
                "lineage": transfer.lineage.get().to_string(),
                "yard": transfer.yard.get(),
                "terminal_anchor": format!("{:032x}", transfer.at.get()),
                "arrived_by": transfer.arrival.committed_by,
                "set_out_by": transfer.set_out_by, "delivered_by": transfer.delivered_by,
                "committed_by": transfer.committed_by,
                "rule_version": transfer.trigger.rule_version,
                "custody_on": match transfer.trigger.on {
                    CustodyOn::PhysicalDelivery => "physical_delivery",
                    CustodyOn::ConfirmedReceipt => "confirmed_receipt",
                    CustodyOn::DeliveryWithDocumentation => "delivery_with_documentation",
                },
            })
        })
        .collect::<Vec<_>>();
    json!({"model":"declared_terminal_receiving_slots", "events":events, "custody_transfers":transfers})
}
