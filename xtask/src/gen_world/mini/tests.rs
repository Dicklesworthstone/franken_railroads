//! Independent consumers of the sealed crew and switching menus.
use super::*;
use frr_core::time::TickInterval;
use frr_gen::{
    generated::{GeneratedTables, mini::ID},
    world::OperatingSetup,
};

pub(super) fn visit(test: impl FnOnce(&GeneratedTables, &OperatingSetup, Digest)) {
    let mut store = Evaluator::default();
    let w = generate_world(&mut store, ID, 42).unwrap();
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(7),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"mini desk test"),
        },
        Role::Scorer,
    );
    let key = store.open(&scorer, &w.sealed).unwrap();
    test(
        key.generated.unwrap(),
        key.operating,
        w.report.world_card_digest,
    );
}

#[test]
fn all_mini_histories_preserve_firstout_and_two_complete_rosters() {
    visit(|t, _, card| {
        let build = || crew::Week::build(t, card).unwrap();
        let week = build();
        assert_eq!(week.prove().unwrap(), 128);
        let duty = &week.calls[0].duty.suffix;
        let report = duty[0].from;
        let release = duty.last().unwrap().to;
        let short = Tick::new(release.get() - 1);
        let mut exact = build();
        exact.employees[0].certificates[0].valid.end = release;
        exact.employees[0].territories[0].valid.end = release;
        assert_eq!(exact.prove().unwrap(), 128, "valid through securement");
        let mut expired = build();
        expired.employees[0].certificates[0].valid.end = short;
        assert!(expired.prove().unwrap_err().contains("before release"));
        let mut stranded = build();
        stranded.employees[0].territories[0].valid.end = short;
        assert!(stranded.prove().is_err());
        let mut blocked = build();
        blocked.employees[1].mark_off.push(TickInterval {
            start: short,
            end: release,
        });
        assert!(
            blocked.prove().is_err(),
            "second choice unavailable at securement"
        );
        let mut late = build();
        late.calls[0].lead_ms += 1;
        assert!(late.prove().is_err(), "insufficient lead");
        let mut role = build();
        role.employees[2].certificates[0].role = frr_crew::roster::Role::Engineer;
        assert!(role.prove().is_err(), "missing conductor");
        let mut gap = build();
        gap.employees[1].rest_windows[0].start = Tick::new(1);
        assert!(gap.prove().is_err(), "undelivered millisecond of rest");
        let mut long = build();
        long.regime.max_tour_duty_ms = (release.get() - report.get() - 1) as u64;
        assert!(long.prove().is_err(), "last tick of mandatory duty");
        let mut reordered = build();
        reordered.calls.swap(1, 2);
        assert!(reordered.prove().is_err(), "out-of-order calls");
        eprintln!(
            "127 reachable call points, 128 weeks, exact end, qualification, availability, rest, lead, release and order controls"
        );
    });
}

#[test]
fn mini_reference_jobs_have_a_witness_at_each_dated_stop() {
    visit(|t, op, _| {
        let masks = switching::masks(t, op).unwrap();
        assert_eq!(masks.len(), 6);
        for order in &t.orders {
            assert!(
                masks[&order.key].contains(&true),
                "no admissible single-car move to generated spur"
            );
        }
        let w = crew::Week::build(t, Digest::hash(b"crew test")).unwrap();
        let limit = 4usize.pow((t.mini_card().unwrap().rfq_days.len() + masks.len()) as u32)
            * w.prove().unwrap();
        assert_eq!(limit, 8_388_608);
        eprintln!(
            "six admitted placements over two classified consists, measured upper bound {limit}"
        );
    });
}
