#![cfg(test)]

//! §20 factual schema and pinned rule regression cases.
mod round_trip;
mod schema;

use super::*;
use frr_core::{
    Digest,
    key::{EntityKindRegistry, Phase},
    rng::{QUANTILE_KNOTS, QuantizerId},
    service::{AssignmentId, EvidenceId, PlanId, ServiceDate, ServiceSymbol},
    time::CivilDate,
};
use serde::de::DeserializeOwned;
use serde_json::json;
use std::fmt::Debug;

fn round<T: HosValue + DeserializeOwned + Eq + Debug>(value: T) -> T {
    let bytes = value.canonical_bytes().unwrap();
    let other = T::from_canonical_bytes(&bytes).unwrap();
    assert_eq!(value, other);
    assert_eq!(other.canonical_bytes().unwrap(), bytes);
    other
}

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn employee() -> EmployeeRef {
    key(8, 7)
}
fn root() -> Digest {
    Digest::hash(b"synthetic fixture 20")
}
fn board_id() -> BoardId {
    BoardId(key(1, 4))
}

fn event(t: i64, oseq: u64) -> EventKey {
    EventKey {
        t: Tick::new(t),
        round: 0,
        phase: Phase::Crew,
        target: employee(),
        origin: key(1, 1),
        oseq,
    }
}

fn evidence() -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(41),
        version: 3,
    }
}

fn activity() -> ActivityRecord {
    ActivityRecord {
        employee: employee(),
        activity: ActivityKind::Operating { train: key(2, 1) },
        from: Tick::new(-2),
        to: Tick::new(42),
        carrier: RailroadId::new_checked(3),
        tour: TourId(9),
        job: Some(JobId(17)),
        jurisdiction: Jurisdiction::Us,
        location: LocRef::Terminal(TerminalId(8)),
        release: None,
        cause: Some(CauseRef(root())),
    }
}

fn planned(date: i32, section: u8) -> PlannedCrewAssignment {
    PlannedCrewAssignment {
        assignment: AssignmentRef {
            id: AssignmentId::new(5),
            version: 2,
        },
        district: CrewDistrictId(2),
        crafts: CraftSet(3),
        service: ServiceRun {
            plan: PlanId::new(2),
            version: 3,
            service: ServiceSymbol::new(11),
            date: ServiceDate::new(date),
            section,
        },
        planned: vec![activity()],
        history: vec![(
            employee(),
            DutyHistory::DeclaredSynthetic {
                state: CrewPlanRef(root()),
                scenario: ScenarioVariantRef(root()),
            },
        )],
    }
}

fn district() -> CrewDistrict {
    CrewDistrict {
        id: CrewDistrictId(2),
        railroad: RailroadId::new_checked(3),
        home: TerminalId(8),
        away: vec![TerminalId(10)],
        territory: vec![SegId::new_checked(12)],
        boards: vec![board_id()],
        regimes: vec![
            (Jurisdiction::Us, RegimeId("us-shaped".into())),
            (Jurisdiction::Ca, RegimeId("ca-shaped".into())),
        ],
        agreement: AgreementId(6),
        basis: CrewDataBasis::Synthetic,
        colour: EvidenceColour::Estimated,
    }
}

#[test]
fn round_trip_all_types() {
    round_trip::facts();
    round_trip::rules();
    round_trip::people();
    eprintln!(
        "HOS schema: records, every rule shape, history, assignments, boards, employees and civil references round-tripped"
    );
}

#[test]
fn hos_is_schema_only() {
    schema::pure_data();
}

#[test]
fn duty_history_missing_names_clause() {
    assert_eq!(
        DutyHistory::missing(vec![], None),
        Err(HistoryError::NoMissingClauses)
    );
    assert!(
        DutyHistory::Missing {
            clauses: vec![],
            since: None
        }
        .canonical_bytes()
        .is_err()
    );
    assert!(
        serde_json::from_value::<DutyHistory>(json!({"Missing":{"clauses":[],"since":null}}))
            .is_err()
    );
    let missing = round(DutyHistory::missing(vec![ClauseId(2)], Some(Tick::new(-1))).unwrap());
    assert!(matches!(missing, DutyHistory::Missing { .. }));
    eprintln!("missing != fresh: empty clause sets refused by constructor, encode and decode");
}

#[test]
fn evidenced_bounds_non_negative() {
    let prefix = CrewPlanRef(root());
    let bounds = vec![(ClauseId(2), Tick::ZERO), (ClauseId(4), Tick::new(-1))];
    assert_eq!(
        DutyHistory::evidenced(prefix, Tick::ZERO, bounds.clone()),
        Err(HistoryError::NegativeBound(ClauseId(4)))
    );
    assert!(
        DutyHistory::Evidenced {
            prefix,
            through: Tick::ZERO,
            bounds
        }
        .canonical_bytes()
        .is_err()
    );
    let negative = json!({"Evidenced":{"prefix":prefix,"through":0,"bounds":[[2,0],[4,-1]]}});
    assert!(serde_json::from_value::<DutyHistory>(negative).is_err());
    round(DutyHistory::evidenced(prefix, Tick::new(-50), vec![(ClauseId(2), Tick::ZERO)]).unwrap());
    eprintln!("evidence: negative cumulative bound refused, zero bound and pre-epoch cut retained");
}

#[test]
fn calendar_zone_never_defaults_utc() {
    let mut payload = json!({"id":"demo", "scope":{"Synthetic":{"shaped_on":"Us","variant":root()}},
        "version":4, "clauses":[]});
    for supplied in [false, true] {
        if supplied {
            payload["calendar"] = json!({});
        }
        let value = round(serde_json::from_value::<HosRegime>(payload.clone()).unwrap());
        assert_eq!(
            value.calendar.zone,
            CalendarZone::Unresolved(OpenRef("OPEN-CREW-1".into()))
        );
    }
    payload["calendar"]["zone"] = json!("DutyStart");
    assert_eq!(
        serde_json::from_value::<HosRegime>(payload)
            .unwrap()
            .calendar
            .zone,
        CalendarZone::DutyStart
    );
    eprintln!("missing calendar or zone → OPEN-CREW-1, explicit DutyStart preserved");
}

#[test]
fn district_basis_and_colour_separate() {
    let d = round(district());
    assert_eq!(d.basis, CrewDataBasis::Synthetic);
    assert_eq!(d.colour, EvidenceColour::Estimated);
    for field in ["basis", "colour"] {
        let mut payload = json!(d);
        payload.as_object_mut().unwrap().remove(field).unwrap();
        let err = serde_json::from_value::<CrewDistrict>(payload).unwrap_err();
        assert!(err.to_string().contains(field), "{err}");
    }
    assert_eq!(
        round(CrewDistrict {
            basis: CrewDataBasis::Partner,
            ..d
        })
        .colour,
        EvidenceColour::Estimated
    );
    eprintln!(
        "both fields independently required, identical colour can accompany distinct origins"
    );
}

#[test]
fn assignment_ref_is_core_reexport() {
    fn identity(a: frr_core::service::AssignmentRef) -> crate::AssignmentRef {
        a
    }
    let a = planned(5, 1);
    assert_eq!(identity(a.assignment), a.assignment);
    let mut wrong = json!(a);
    wrong["assignment"].as_array_mut().unwrap().push(json!(0));
    assert!(serde_json::from_value::<PlannedCrewAssignment>(wrong).is_err());
    eprintln!("shared AssignmentRef identity and core codec reject alternate byte length");
}

#[test]
fn planned_assignment_orders_by_service_run() {
    let mut rows = [
        round(planned(2, 1)),
        round(planned(1, 2)),
        round(planned(1, 1)),
    ];
    rows.sort_by_key(|a| a.service);
    assert_eq!(
        rows.map(|a| (a.service.date, a.service.section)),
        [
            (ServiceDate::new(1), 1),
            (ServiceDate::new(1), 2),
            (ServiceDate::new(2), 1)
        ]
    );
    eprintln!("same plan, version and symbol: service date precedes section");
}

#[test]
fn no_std_time_reachable() {
    schema::no_clock();
}
