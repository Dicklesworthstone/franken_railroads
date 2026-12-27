//! Cases 6, 10–13. Each success is assessed at the requested time,
//! including cache hits. A historical retrieval returns the saved receipt.
use super::{desk::*, h};
use frr_claim::*;
use frr_core::{
    ids::{AnchorRef, ClaimId},
    refusal::Refusal,
    time::{Bound, Bounds},
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Timeline {
    report: [i64; 2],
    grant: [i64; 2],
    wider: [i64; 2],
    reverse: [i64; 5],
    reverse_refusals: [u16; 5],
    report_expiry: [i64; 5],
    report_refusals: [u16; 5],
    grant_expiry: [i64; 5],
    grant_refusals: [u16; 5],
}

fn data() -> Timeline {
    toml::from_str(include_str!(
        "../../../../fixtures/gauge/po_epi_10/timeline.toml"
    ))
    .unwrap()
}

fn readers() -> [View; 4] {
    let original = View::standard();
    // The last trusted current view has advanced but reads the old public cut.
    [
        original,
        View {
            purpose: UsePurpose::Export,
            ..original
        },
        View {
            desk: principal(2),
            ..original
        },
        View {
            head: AnchorRef::from_digest(h(220)),
            ledger: LedgerPositionRef::from_digest(h(221)),
            ..original
        },
    ]
}

fn windows(case: &mut Case, report: [i64; 2], grant: [i64; 2], view: View) -> Request {
    let bounds = Bounds::new(Bound::Closed(at(report[0])), Bound::Open(at(report[1]))).unwrap();
    register(&mut case.ev, &case.claim, Some(bounds));
    if view.head != twin().anchor() {
        case.ev.insert_anchor(view.head, at(3));
    }
    let req = Request::from_claim(&mut case.ev, &case.claim, view);
    case.ev.set_grant_window(
        view.permissions,
        req.desk,
        req.purpose,
        req.id,
        GrantWindow {
            activate_at: at(grant[0]),
            expire_at: at(grant[1]),
        },
    );
    req
}

fn run(report: [i64; 2], grant: [i64; 2], instants: [i64; 5], expected: [u16; 5]) {
    let mut case = Case::new();
    for view in readers() {
        let req = windows(&mut case, report, grant, view);
        let before = case.warm.cache().unwrap().hits();
        let mut first = None;
        let mut outcomes = Vec::new();
        for t in instants {
            match case.assess(&req.at(t)) {
                Ok(a) => {
                    first.get_or_insert(a);
                    outcomes.push(0);
                }
                Err(err) => outcomes.push(err.code.raw()),
            }
        }
        assert_eq!(outcomes, expected, "timeline {instants:?}");
        // One cold fill and two genuine hits. Refused uses always run fresh.
        assert_eq!(case.warm.cache().unwrap().hits() - before, 2);
        let first = first.unwrap();
        let receipt = AssessmentRef::from_digest(frr_core::ContentHash::hash(
            &serde_json::to_vec(&first).unwrap(),
        ));
        case.ev
            .insert_assessment(receipt, first.clone(), view.ledger);
        assert_eq!(case.assess(&req.replay(receipt)).unwrap(), first);
        eprintln!(
            "desk {:?} {:?} deltas {instants:?} outcomes {outcomes:?} and historical replay exact",
            req.desk.id, req.purpose
        );
    }
}

pub fn expiry() {
    let d = data();
    run(d.report, d.wider, d.report_expiry, d.report_refusals);
    run(d.wider, d.grant, d.grant_expiry, d.grant_refusals);
}

pub fn order() {
    let d = data();
    run(d.report, d.grant, d.reverse, d.reverse_refusals);
    // Exercise coincident boundaries, both nestings, a one-millisecond
    // overlap and touching but disjoint windows. Each request visits both
    // sides of the boundary in both directions, without a ledger change.
    let [a, b] = d.grant;
    let mut checked = 0;
    for report in [
        d.grant,
        d.wider,
        [a + 1, b - 1],
        [b - 1, b + 1],
        [b, b + 1],
        [a - 1, a],
    ] {
        let mut case = Case::new();
        let lo = report[0].max(a);
        let hi = report[1].min(b);
        for view in readers() {
            let req = windows(&mut case, report, d.grant, view);
            let cache = case.warm.cache().unwrap();
            let before = (cache.entry_count(), cache.hits());
            let mut passes = 0_u64;
            let ticks = (a - 1)..=(b + 1);
            for t in ticks.clone().rev().chain(ticks) {
                let result = case.assess(&req.at(t));
                let expected = if !(report[0]..report[1]).contains(&t) {
                    608
                } else if !(a..b).contains(&t) {
                    302
                } else {
                    0
                };
                assert_eq!(
                    result.as_ref().err().map_or(0, |err| err.code.raw()),
                    expected,
                    "report {report:?}, grant {:?}, tick {t}",
                    d.grant
                );
                if let Ok(assessment) = result {
                    let intersection = common_stability_interval(assessment.witnesses()).unwrap();
                    assert_eq!(intersection.lower(), &Bound::Closed(at(lo)));
                    assert_eq!(intersection.upper(), &Bound::Open(at(hi)));
                    passes += 1;
                }
                checked += 1;
            }
            let cache = case.warm.cache().unwrap();
            assert_eq!(cache.entry_count() - before.0, usize::from(lo < hi));
            assert_eq!(cache.hits() - before.1, passes.saturating_sub(1));
        }
    }
    eprintln!("case 11: {checked} current-use comparisons across six report/grant boundaries");
}

struct Point(Arc<AtomicUsize>);
impl ClaimGuard for Point {
    fn check(
        &self,
        _: ClaimId,
        _: &ClaimUse,
        _: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(GuardWitness::new(
            GuardId::from_digest(h(210)),
            GuardRevisionRef::from_digest(h(211)),
            h(212),
            None,
        ))
    }
}

pub fn point() {
    let d = data();
    let mut case = Case::new();
    let cached = Arc::new(AtomicUsize::default());
    let reference = Arc::new(AtomicUsize::default());
    let service = |n: &Arc<AtomicUsize>, cache| {
        UseService::with_extra_guards(vec![Box::new(Point(n.clone()))], cache)
    };
    let mut warm = service(&cached, true);
    let mut cold = service(&reference, false);
    let mut visits = 0;
    for view in readers() {
        let req = windows(&mut case, d.report, d.grant, view);
        for delta in [5, 5, 6, 5] {
            let query = req.at(delta);
            let a = warm.assess(req.id, &query, &case.ev).unwrap();
            assert_eq!(a, cold.assess(req.id, &query, &case.ev).unwrap());
            assert_eq!(a.use_at(), &query);
            assert_eq!(common_stability_interval(a.witnesses()), None);
            visits += 1;
            assert_eq!(cached.load(Ordering::Relaxed), visits);
            assert_eq!(reference.load(Ordering::Relaxed), visits);
        }
    }
    assert_eq!(warm.cache().unwrap().entry_count(), 0);
    eprintln!("case 12 point witness forced {visits} fresh checks on both paths");
}

pub fn suspend() {
    let mut case = Case::new();
    let before = View {
        purpose: UsePurpose::DecisionInput,
        ..View::standard()
    };
    let receipt = QualificationRef::from_digest(h(133));
    case.use_now = Request::from_claim(&mut case.ev, &case.claim, before);
    let now = case.use_now;
    let id = now.id;
    case.ev
        .set_qualification_status(id, before.ledger, CalibrationStatus::Qualified { receipt });
    let (saved, original) = case.record();
    let after = View {
        ledger: LedgerPositionRef::from_digest(h(135)),
        ..before
    };
    case.ev.set_qualification_status(
        id,
        after.ledger,
        CalibrationStatus::Suspended {
            receipt,
            alarm: ClaimId::from_digest(h(136)),
        },
    );
    let new = Request::from_claim(&mut case.ev, &case.claim, after);
    assert_eq!(id, new.id);
    for t in [0, 1] {
        assert_eq!(case.assess(&new.at(t)).unwrap_err().code.raw(), 845);
    }
    assert_eq!(case.assess(&now.replay(saved)).unwrap_err().code.raw(), 302);
    let history = Request {
        purpose: UsePurpose::Render,
        ..now
    };
    assert_eq!(case.assess(&history.replay(saved)).unwrap(), original);
    assert_eq!(case.ev.recorded_ledger(saved), Some(before.ledger));
    eprintln!("case 6 decision {id:?} refused after suspension, read-only assessment preserved");
}

pub fn stale_permissions() {
    let mut case = Case::new();
    let (saved, original) = case.record();
    let old = case.use_now;
    let view = View {
        permissions: PermissionRevisionRef::from_digest(h(141)),
        ..View::standard()
    };
    let current = Request::from_claim(&mut case.ev, &case.claim, view);
    case.ev.set_grant_window(
        view.permissions,
        view.desk,
        view.purpose,
        current.id,
        GrantWindow {
            activate_at: at(-10),
            expire_at: at(0),
        },
    );
    assert_eq!(case.assess(&current.at(0)).unwrap_err().code.raw(), 302);
    assert_eq!(case.assess(&old.at(0)).unwrap_err().code.raw(), 608);
    assert_eq!(case.assess(&old.replay(saved)).unwrap(), original);
    eprintln!("case 13 old permissions cannot be selected by resubmitting a warmed request");
}
