#![cfg(test)]
use super::*;
use crate::fixture::test_support::*;
use frr_core::service::{EvidenceId, PlanId, ServiceDate, ServiceSymbol};

#[test]
fn yard_event_has_25_variants() {
    use YardEvent::*;
    const GOLDEN: [&str; 25] = [
        "InboundOffered",
        "ReceivingAssigned",
        "ReceivingFull",
        "InspectDone",
        "SortStart",
        "SortDone",
        "SubcutDone",
        "TrackFull",
        "Overflow",
        "PullStart",
        "AssembleDone",
        "BoardingClosed",
        "AirTestDone",
        "TrainReady",
        "LocalDepart",
        "Spot",
        "Pull",
        "PlacementNoticeIssued",
        "InterchangeOffered",
        "InterchangeAcknowledged",
        "InterchangeRefused",
        "InterchangeExpired",
        "InterchangeDelivered",
        "InterchangeReceived",
        "InterchangeDocumentation",
    ];
    let train = train(17);
    let track = track(7);
    let car = car(3);
    let job = JobId(24);
    let done = JobToken {
        job,
        revision: 7,
        step: 0,
    };
    let kind = frr_core::key::EntityKindRegistry::built_in()
        .unwrap()
        .kind(5)
        .unwrap();
    let cut = CutId(EntityKey::new_checked(kind, 8).unwrap());
    let outbound = ServiceRun {
        plan: PlanId::new(2),
        version: 1,
        service: ServiceSymbol::new(8),
        date: ServiceDate::new(0),
        section: 1,
    };
    let tested = ConsistRevision {
        train,
        rev: 6,
        digest: Blake3::hash(b"consist"),
    };
    let customer = ShipperSiteId::new_checked(2);
    let to = RailroadId::new_checked(3);
    let attempt = HandoffAttemptId::new_checked(6);
    let lineage = HandoffLineageId::new_checked(7);
    let evidence = EvidenceRef {
        id: EvidenceId::new(12),
        version: 1,
    };
    let events = [
        InboundOffered { train },
        ReceivingAssigned { train, track },
        ReceivingFull { train },
        InspectDone { train, done },
        SortStart { cut },
        SortDone {
            cut,
            done,
            placed: smallvec::smallvec![(car, track)],
        },
        SubcutDone {
            cut,
            done,
            placed: smallvec::smallvec![(car, track)],
        },
        TrackFull { track },
        Overflow {
            car,
            to: track,
            rule: OverflowRule::Hold,
        },
        PullStart {
            from: SmallVec::new(),
            to: track,
            enter: TrackEnd::B,
        },
        AssembleDone { outbound, done },
        BoardingClosed {
            outbound,
            stop: 4,
            block: BlockId::new_checked(2),
        },
        AirTestDone {
            outbound,
            done,
            tested,
            result: BrakeTestId(8),
        },
        TrainReady {
            outbound,
            checked: tested,
            release: BrakeReadinessId(7),
        },
        LocalDepart {
            job,
            plan: LocalWorkPlanId(3),
        },
        Spot {
            car,
            customer,
            done,
            step: 2,
        },
        Pull {
            car,
            customer,
            done,
            step: 4,
        },
        PlacementNoticeIssued {
            notice: PlacementNoticeId::new(13),
        },
        InterchangeOffered {
            cut,
            to,
            attempt,
            lineages: smallvec::smallvec![lineage],
        },
        InterchangeAcknowledged {
            attempt,
            reservation: Some(grant(1)),
            cutoff: Tick::new(894),
        },
        InterchangeRefused {
            attempt,
            cause: HandoffRefusal::Embargo,
        },
        InterchangeExpired { attempt },
        InterchangeDelivered { cut, to, attempt },
        InterchangeReceived {
            cut,
            from: to,
            attempt,
        },
        InterchangeDocumentation {
            attempt,
            car,
            lineage,
            evidence,
        },
    ];
    assert_eq!(YardEventKind::ALL.len(), GOLDEN.len());
    assert_eq!(events.len(), GOLDEN.len());
    for (index, event) in events.iter().enumerate() {
        assert_eq!(event.kind(), YardEventKind::ALL[index]);
        assert_eq!(event.kind().name(), GOLDEN[index]);
        assert_eq!(usize::from(event.canonical_index()), index);
    }
    assert_eq!(u8::from(Phase::Yard), 5);
    eprintln!("all 25 events have distinct payload tags 0..=24, in §17.4 order, phase 5");
}
