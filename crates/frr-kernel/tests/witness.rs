//! BD-0108.2. These are synthetic physical and rule inputs for the
//! simulation. No live authority, corridor or legal finding is asserted.
#[path = "witness/fixtures.rs"]
mod fixtures;
#[path = "witness/securement.rs"]
mod securement;
#[path = "witness/separation.rs"]
mod separation;
#[path = "../../frr-micro/tests/support/shortline.rs"]
mod shortline;
#[path = "legal/fixtures.rs"]
pub mod yard;

use frr_core::{
    key::SegId,
    time::UtcMillis,
    timing::{
        AdhesionClass, BoundUse, EntryState, ExitState, RestrictionProfileId, TableKey,
        TrainClassId,
    },
};
use frr_kernel::{authority::*, legal::*};
use serde::Deserialize;
use yard::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    grant_ms: i64,
    head_entry_ms: i64,
    tail_clear_ms: Option<i64>,
    as_of_ms: i64,
    deadline_ms: i64,
    release_ms: Option<i64>,
}

fn occupancy() -> TableKey {
    TableKey {
        seg: SegId::new_checked(1),
        class: TrainClassId(1),
        entry: EntryState::Stopped,
        exit: ExitState::Pass,
        restriction: RestrictionProfileId::NONE,
        adhesion: AdhesionClass::DRY,
    }
}

fn timed_world(row: TimingRow) -> (AuthorityWorld, AuthorityRequest) {
    use frr_claim::{TimeBound, ValidWindow};
    let mut tracks = (1..=12).map(track).collect::<Vec<_>>();
    let unit = &mut tracks[9].unit;
    unit.timing_segment = occupancy().seg;
    let valid = ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(-1)),
        TimeBound::Exact(UtcMillis::new(250_000)),
    )
    .unwrap();
    let c = &mut unit.control;
    c.authority.valid = valid;
    c.protection.valid = valid;
    c.signals.valid = valid;
    c.interlocking.valid = valid;
    c.enforcement.valid = valid;
    let mut w = AuthorityWorld::new(rules(tracks));
    let train = train(1);
    let m = movement_until(&[10], t(240_000));
    let limit = EnforcementLimit {
        through: 1,
        expires: m.clear_by,
    };
    w.issue(at(0), train, m, Some(limit), None).unwrap();
    let mut event = at(0);
    event.oseq = 2;
    w.bind_occupancy(event, train, u(10), row).unwrap();
    let req = AuthorityRequest {
        train,
        units: vec![u(10)],
        purpose: Purpose::Run,
    };
    (w, req)
}

#[test]
fn delayed_entry_vectors_match_micro_reference() {
    let table = shortline::filed_table();
    let file: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../frr-micro/tests/fixtures/delayed_entry.json"
    ))
    .unwrap();
    assert_eq!(file["table_digest"], table.digest.to_string());
    assert_eq!(
        file["key"],
        serde_json::json!({"segment":1,"class":1,"entry":"Stopped","exit":"Pass","adhesion":"Dry","restriction":"None"})
    );
    assert_eq!(file["bound_use"], "Occupancy");
    assert_eq!(file["from"], "HeadEntry(This)");
    assert_eq!(file["to"], "TailClear(This)");
    let key = occupancy();
    let rows = TimingRows::read(&table, shortline::PIN.parse().unwrap()).unwrap();
    let row = rows.lookup(key, BoundUse::Occupancy).unwrap();
    let max = table
        .bound(key, BoundUse::Occupancy)
        .unwrap()
        .parts()
        .2
        .get();
    let expected = table.row(key).unwrap().expected_run.0.get();
    assert_eq!(file["expected_run_ms"], expected);
    assert_eq!(file["max_ms"], max);
    let mut kills = [false; 3];
    let mut deadlines = std::collections::BTreeMap::new();
    let cases = serde_json::from_value::<Vec<Case>>(file["vectors"].clone()).unwrap();
    for v in cases {
        let (mut w, r) = timed_world(row);
        let train = r.train;
        let mut grant = at(v.grant_ms);
        grant.oseq = 3;
        let g = w.reserve(grant, &r).unwrap().id;
        assert_eq!(w.occupancy_clock(g, u(10)).unwrap().deadline(), None);
        let mut head = at(v.head_entry_ms);
        head.oseq = 4;
        w.enter(head, train, g, u(10)).unwrap();
        let clock = *w.occupancy_clock(g, u(10)).unwrap();
        let deadline = clock.deadline().unwrap().get();
        assert_eq!(
            deadline, v.deadline_ms,
            "{} origin must be the observed head",
            v.name
        );
        assert_eq!(clock.release(), None);
        assert_eq!(clock.row(), row);
        assert_eq!(w.physical().claim_state(g, u(10)), Ok(ClaimState::Occupied));
        let tail = v.tail_clear_ms.filter(|&n| n <= v.as_of_ms);
        if let Some(ms) = tail {
            w.release(at(ms), train, g, Release::Tail(u(10))).unwrap();
            assert!(w.occupancy_clock(g, u(10)).is_none());
            assert_eq!(w.physical().holders(u(10)).count(), 0);
        } else {
            assert!(clock.overdue(t(v.as_of_ms)));
            assert_eq!(w.physical().holders(u(10)).collect::<Vec<_>>(), [g]);
        }
        let final_clock = w.last_clearance(train, u(10)).unwrap_or(&clock);
        let release = final_clock.release().map(|k| k.t.get());
        assert_eq!(
            release, v.release_ms,
            "{} requires the realized tail",
            v.name
        );
        assert_eq!(
            final_clock.overdue(t(v.as_of_ms)),
            v.as_of_ms > deadline && tail.is_none_or(|ms| ms > deadline)
        );
        let prediction = v.head_entry_ms + expected;
        let wrong_release = if prediction <= v.as_of_ms {
            Some(tail.map_or(prediction, |ms| ms.min(prediction)))
        } else {
            tail
        };
        kills[0] |= deadline != prediction;
        kills[1] |= deadline != v.grant_ms + max;
        kills[2] |= release != wrong_release;
        eprintln!(
            "{} observed head={} deadline={} release={release:?}",
            v.name, v.head_entry_ms, deadline
        );
        assert!(deadlines.insert(v.name, deadline).is_none());
    }
    assert_eq!(deadlines["delayed"] - deadlines["immediate"], 30_000);
    assert!(
        deadlines.contains_key("late_tail")
            && deadlines.contains_key("still_occupied")
            && deadlines.contains_key("on_boundary")
    );
    assert_eq!(
        kills, [true; 3],
        "estimate, grant and prediction must all be distinguishable"
    )
}

#[test]
fn clock_rejects_stale_pin_wrong_key_and_out_of_order_events() {
    let mut table = shortline::filed_table();
    let pin = table.digest;
    let rows = TimingRows::read(&table, pin).unwrap();
    let key = occupancy();
    let bad = TableKey {
        class: TrainClassId(u32::MAX),
        ..key
    };
    assert_eq!(
        rows.lookup(bad, BoundUse::Occupancy),
        Err(TimingShortfall::UnsupportedRow)
    );
    let mut c = rows
        .lookup(key, BoundUse::Occupancy)
        .unwrap()
        .grant(at(2))
        .unwrap();
    let before = c;
    assert_eq!(c.head_entry(at(1)), Err(TimingShortfall::EventOrder));
    assert_eq!(c.head_entry(at(i64::MAX)), Err(TimingShortfall::Overflow));
    assert_eq!(c.tail_clear(at(3)), Err(TimingShortfall::EventOrder));
    assert_eq!(before, c);
    assert_eq!(
        stop_plan().row.grant(at(2)),
        Err(TimingShortfall::InvalidOrigin)
    );
    table.rows[0].1.fuel_ml += 1;
    assert!(matches!(
        TimingRows::read(&table, pin),
        Err(TimingShortfall::InvalidPin)
    ));
    eprintln!(
        "rejected stale content address, overrun, premature release and wrong timing identity"
    )
}
