//! BD-0038 A2. Cases 1–12 are measured fixtures. A small admission
//! exercise below uses the repository extracts, never a historical pair.
#[path = "support/admission.rs"]
pub mod admission;
#[path = "support/replay.rs"]
mod cases;
#[path = "replay/m0.rs"]
mod m0;
#[path = "support/narn.rs"]
mod narn_fixture;
#[path = "replay/store.rs"]
mod store;

use cases::*;
use std::collections::{BTreeMap, BTreeSet};

use frr_claim::AttestationRef;
use frr_core::{
    ids::AnchorRef, lane::LicenceLane, quantity::Mm, refusal::RefusalCode, time::UtcMillis,
};
use frr_net::{
    replay::{
        Archive, ChainageInterval, Disposition, Fault, Holdout, Judgement, Outcome, Rate, Replay,
        Selection, SupportMap, analyse,
    },
    schema::{
        GeometryVersionId, LineageEvidence, LineageKind, Measure, NetClass, Orientation, PointRef,
        Side, SpanRef, Subject, TrackSlot, ValidBasis,
    },
};

#[test]
fn a2_order_independent() {
    let a = || vec![line(1, 0, 100_000, 0), line(2, 0, 50_000, 100_000)];
    let b = || {
        vec![
            line(3, 0, 40_000, 0),
            line(4, 40_000, 100_000, 0),
            line(2, 0, 50_000, 100_000),
        ]
    };
    let first = run(a(), b());
    assert_eq!(first.counts[&Disposition::Split], 1);
    for mask in 1..4 {
        let (mut x, mut y) = (a(), b());
        if mask & 1 != 0 {
            x.reverse()
        }
        if mask & 2 != 0 {
            y.reverse()
        }
        let other = run(x, y);
        assert_eq!(first.events, other.events);
        assert_eq!(first.after.root, other.after.root);
        assert_eq!(first, other);
    }
    let mut changed = b();
    changed[2].net = "X";
    assert_ne!(first.after.root, run(a(), changed).after.root);
}

fn controls() -> Vec<Line> {
    (10..30)
        .map(|n| line(n, 0, 100_000, i64::from(n) * 100_000))
        .collect()
}

#[test]
fn a2_reciprocal_rekey() {
    let compare = |end| {
        let (mut a, mut b) = (controls(), controls());
        a.push(line(1, -2000, 23_000, 0));
        b.push(line(2, 0, end, 0));
        run(a, b)
    };
    let both = compare(24_000);
    assert!(!both.overall.kill_net_2);
    assert_eq!(both.counts[&Disposition::Rekey], 1);
    assert_eq!(both.assignments[&id(1)][0].new.link, id(2));
    let one = compare(38_333);
    assert_eq!(one.human_queue.len(), 1);
    let x = &one.human_queue[0].alternatives[0];
    assert_eq!((x.old_milli, x.new_milli), (920, 600));
    assert!(!one.assignments.contains_key(&id(1)));
    // The overlap is 23,000 mm. One millimetre of extra new track
    // changes floor(1000 * 23000 / length) from 900 to 899.
    let edge = compare(25_555);
    assert_eq!(edge.counts[&Disposition::Rekey], 1);
    let below = compare(25_556);
    assert_eq!(below.human_queue[0].alternatives[0].new_milli, 899);
    assert!(!below.assignments.contains_key(&id(1)));
}

#[test]
fn a2_realign_new_geometry_version() {
    let a = survey(1, vec![line(1, 0, 100_000, 0)]);
    let mut revised = line(1, 0, 100_000, 0);
    revised.points = vec![[0, 0, 0], [60_000, 50_000, 8_000], [110_000, 100_000, 0]];
    let b = survey(2, vec![revised]);
    let v = a.links()[&id(1)].version();
    let old = ledger(&[span(v, 25_000, 75_000)]);
    let (next, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("bend={:?} offsets={:?}", r.events, r.assignments);
    assert_ne!(
        v.geometry_version,
        b.links()[&id(1)].version().geometry_version
    );
    assert!(r.events.iter().any(|e| e.kind
        == LineageKind::Realign {
            hausdorff_mm: 8_000
        }));
    let SupportMap::Span { source, target, .. } = r.transfers[&claim_id(0)].maps[0] else {
        panic!("missing mapped span")
    };
    assert_eq!(source.link(), v);
    assert_eq!(target.link(), b.links()[&id(1)].version());
    assert_eq!(
        (target.start().offset().get(), target.end().offset().get()),
        (30_000, 85_000)
    );
    assert_eq!(next.claims_map(), old.claims_map());
}

#[test]
fn a2_merge_two_1km_into_2km() {
    let mut prior = None;
    for rev in [false, true] {
        let mut a = vec![line(1, 0, 1_000_000, 0), line(2, 1_000_000, 2_000_000, 0)];
        if rev {
            a.reverse()
        }
        let r = run(a, vec![line(3, 0, 2_000_000, 0)]);
        assert_eq!(r.events.len(), 1);
        assert_eq!(
            r.events[0].kind,
            LineageKind::Merge {
                parents: vec![id(1), id(2)]
            }
        );
        assert_eq!(
            r.assignments[&id(2)][0].target,
            ChainageInterval {
                start: 1_000_000,
                end: 2_000_000
            }
        );
        if let Some(p) = prior {
            assert_eq!(p, r.after)
        }
        prior = Some(r.after);
    }
}

#[test]
fn a2_retire_below_30pct() {
    let a = survey(1, vec![line(1, 0, 1_000_000, 0)]);
    let b = survey(2, vec![line(2, 0, 250_000, 0)]);
    let old = ledger(&[span(a.links()[&id(1)].version(), 1, 2)]);
    let (next, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("retired={:?} gaps={:?}", r.events, r.uncovered);
    assert_eq!(r.events[0].kind, LineageKind::Retire);
    assert_eq!(
        r.uncovered[&id(1)],
        vec![ChainageInterval {
            start: 250_000,
            end: 1_000_000
        }]
    );
    assert_eq!(r.transfers[&claim_id(0)].outcome, Outcome::Retired);
    assert_eq!(next.claims_map(), old.claims_map());
    assert!(!r.pending());
    let at = run(vec![line(1, 0, 1_000_000, 0)], vec![line(2, 0, 300_000, 0)]);
    assert_eq!(at.human_queue.len(), 1);
}

#[test]
fn a2_competing_assignments_unresolved() {
    let a = survey(1, vec![line(1, 0, 250_000, 0)]);
    let b = survey(
        2,
        vec![line(1, 0, 250_000, 5_000), line(2, 0, 250_000, 15_000)],
    );
    let old = ledger(&[span(a.links()[&id(1)].version(), 10, 2000)]);
    let (next, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("parallel alternatives={:?}", r.human_queue);
    assert_eq!(r.human_queue.len(), 1);
    let opts = &r.human_queue[0].alternatives;
    assert_eq!(opts.len(), 2);
    assert!(opts[0].same_key && opts[0].same_nodes);
    assert_eq!(opts[0].distance_mm, Some(5000));
    assert_eq!(opts[1].distance_mm, Some(15_000));
    assert_eq!(r.transfers[&claim_id(0)].outcome, Outcome::Queued);
    assert!(r.assignments.is_empty() && r.pending());
    assert_eq!(next.claims_map(), old.claims_map());
}

#[test]
fn span_transfer_conserves_1mm() {
    let a = survey(1, vec![line(1, 0, 3_000_000, 0)]);
    let b = survey(
        2,
        vec![line(3, 3_000_000, 1_000_000, 0), line(2, 0, 1_000_000, 0)],
    );
    let v = a.links()[&id(1)].version();
    let p = PointRef::new(
        v,
        Measure::Linear {
            s: Mm::new(1_000_000),
        },
        TrackSlot::Main(1),
        Some(Side::Left),
    )
    .unwrap();
    let old = ledger(&[
        span(v, 0, 3_000_000),
        span(v, 900_000, 1_200_000),
        Subject::Point(p),
    ]);
    let (next, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("split balances={:?} maps={:?}", r.balances, r.transfers);
    assert_eq!(
        r.events[0].kind,
        LineageKind::Split {
            children: vec![id(2), id(3)]
        }
    );
    let v = r.balances[&id(1)];
    assert_eq!((v.old_mm, v.new_mm), (3_000_000, 3_000_000));
    assert_eq!(
        (v.old_track_mm, v.new_track_mm),
        (Some(6_000_000), Some(6_000_000))
    );
    assert!(!v.resurvey && !r.pending());
    for (tag, length) in [(0, 3_000_000), (1, 300_000)] {
        let t = &r.transfers[&claim_id(tag)];
        assert!(t.extensive_held);
        assert_eq!(t.maps.len(), 2);
        let total: u64 = t
            .maps
            .iter()
            .map(|m| {
                let SupportMap::Span {
                    source,
                    target,
                    residual_mm,
                    ..
                } = m
                else {
                    panic!("expected span")
                };
                assert_eq!(*residual_mm, 0);
                assert_eq!(source.length(), target.length());
                target.length().get()
            })
            .sum();
        assert_eq!(total, length);
        assert_eq!(t.first_known, r.time.first_known);
    }
    let maps = &r.transfers[&claim_id(2)].maps;
    let [
        SupportMap::Point {
            target, direction, ..
        },
    ] = maps.as_slice()
    else {
        panic!("point should transfer once")
    };
    assert_eq!(*direction, Orientation::Reversed);
    assert_eq!(target.link.link, id(3));
    assert_eq!(target.s.offset().get(), 2_000_000);
    assert_eq!((target.track, target.side), (p.track, Some(Side::Right)));
    assert_eq!(old.claims_map(), next.claims_map());
}

#[test]
fn resurvey_not_conservation_failure() {
    let mut b = line(1, 0, 100_000, 0);
    b.points[1][0] = 100_523;
    let r = run(vec![line(1, 0, 100_000, 0)], vec![b]);
    assert_eq!(r.assignments[&id(1)][0].residual_mm, 523);
    let v = r.balances[&id(1)];
    assert_eq!(v.new_mm, 100_523);
    assert!(v.resurvey && !r.pending());
    assert_eq!(r.counts[&Disposition::Realign], 1);
}

const F_LIN: &str = include_str!("../../../fixtures/permanent/f-lin-2-fresh-id-mutation/data.toml");
const F_LIN_EXPECTED: &str =
    include_str!("../../../fixtures/permanent/f-lin-2-fresh-id-mutation/expected.toml");

// These fixture fields are decimal scalars. Reject a changed format or
// duplicate field instead of falling back to the old in-test constants.
fn counterexample(bytes: &str, key: &str) -> u32 {
    let mut fields = bytes
        .lines()
        .filter_map(|s| s.split_once(" = "))
        .filter_map(|(k, v)| (k == key).then_some(v));
    let n = fields.next().unwrap().parse().unwrap();
    assert!(fields.next().is_none(), "duplicate {key}");
    n
}

fn flin(changed: u32) -> (frr_net::replay::Survey, frr_net::replay::Survey) {
    let total = counterexample(F_LIN, "total_fraarcids");
    assert_eq!(total, 100);
    let links = |replace| {
        (1..=total)
            .map(|i| {
                line(
                    if replace && i <= changed {
                        total + i
                    } else {
                        i
                    },
                    0,
                    100_000,
                    i64::from(i) * 50_000,
                )
            })
            .collect()
    };
    (survey(1, links(false)), survey(2, links(true)))
}

#[test]
fn metrics_three_numbers() {
    let (a, b) = flin(counterexample(F_LIN, "f_lin_1_replaced_with_fresh_ids"));
    let labels = Holdout::freeze(
        a.release_set(),
        b.release_set(),
        [
            Judgement {
                old: id(1),
                expected: BTreeSet::from([id(101)]),
            },
            Judgement {
                old: id(6),
                expected: BTreeSet::new(),
            },
            Judgement {
                old: id(99),
                expected: BTreeSet::from([id(99)]),
            },
        ],
    )
    .unwrap();
    let witness = archive(1);
    let mut ev = evidence(&witness);
    ev.holdout = Some((&labels, labels.digest()));
    let (_, r) = analyse(&prior(), &a, &b, &ev).unwrap();
    let m = r.territories["US-IA"];
    eprintln!("F-LIN-1 fixture {m:?}");
    assert_eq!(m, r.overall);
    assert_eq!(
        m.persistence,
        Rate {
            numerator: 95,
            denominator: 100
        }
    );
    assert_eq!(
        m.jaccard,
        Rate {
            numerator: 95,
            denominator: 105
        }
    );
    assert_eq!(m.jaccard.per_million(), Some(904_761));
    assert_eq!(
        m.precision,
        Rate {
            numerator: 2,
            denominator: 3
        }
    );
    assert_eq!(m.labelled_links, 3);
    ev.holdout = Some((&labels, hash(b"post hoc edits")));
    assert_eq!(analyse(&prior(), &a, &b, &ev).unwrap_err(), Fault::Holdout);
}

#[test]
fn kill_net2_fires_on_flin2() {
    let threshold_num = counterexample(F_LIN, "kill_net_2_threshold_num");
    let threshold_den = counterexample(F_LIN, "kill_net_2_threshold_den");
    assert_eq!((threshold_num, threshold_den), (9, 10));
    for case in [1, 2] {
        let replaced = counterexample(F_LIN, &format!("f_lin_{case}_replaced_with_fresh_ids"));
        assert_eq!(replaced, case + 4);
        let (a, b) = flin(replaced);
        let (_, r) = analyse(&prior(), &a, &b, &evidence(&archive(1))).unwrap();
        let m = r.overall;
        eprintln!("replaced={replaced}, {m:?}, events={:?}", r.counts);
        let n = counterexample(F_LIN_EXPECTED, &format!("f_lin_{case}_jaccard_num"));
        let d = counterexample(F_LIN_EXPECTED, &format!("f_lin_{case}_jaccard_den"));
        assert_eq!(
            m.jaccard.numerator * u64::from(d),
            m.jaccard.denominator * u64::from(n)
        );
        assert_eq!(m.kill_net_2, n * threshold_den < d * threshold_num);
        assert_eq!(
            m.jaccard.per_million(),
            Some(if replaced == 5 { 904_761 } else { 886_792 })
        );
        assert_eq!(m.precision.per_million(), None);
        assert_eq!(m.kill_net_2, replaced == 6);
        assert_eq!(
            r.counts.get(&Disposition::Rekey).copied().unwrap_or(0),
            if replaced == 5 { 5 } else { 0 }
        );
        assert_eq!(r.assignments.len(), 100);
    }
    let stable = |n| {
        (1..=n)
            .map(|k| line(k, 0, 50_000, i64::from(k) * 40_000))
            .collect()
    };
    let threshold = run(stable(10), stable(9));
    assert_eq!(
        threshold.overall.jaccard,
        Rate {
            numerator: 9,
            denominator: 10
        }
    );
    assert!(!threshold.overall.kill_net_2);
}

#[test]
fn diagnostics_order() {
    let r = run(
        vec![line(1, 0, 100_000, 0)],
        vec![
            line(2, 0, 100_000, 10_000),
            line(3, 0, 100_000, -10_000),
            line(4, 0, 100_000, 5000),
        ],
    );
    let alt = &r.human_queue[0].alternatives;
    let (x, y) = (id(2), id(3));
    assert_eq!(
        alt.iter().map(|e| e.new).collect::<Vec<_>>(),
        [id(4), x.min(y), x.max(y)]
    );
}

#[test]
fn first_known_reconstructed() {
    let (a, b) = (
        survey(1, vec![line(1, 0, 1000, 0)]),
        survey(2, vec![line(1, 0, 1000, 0)]),
    );
    let (_, r) = analyse(&prior(), &a, &b, &evidence(&archive(1))).unwrap();
    let t = &r.events[0].time;
    eprintln!("reconstruction={t:?}");
    assert!(t.first_known.reconstructed);
    assert_eq!(t.first_known.last_without.as_ref(), Some(a.lines()));
    assert_eq!(t.first_known.first_with, *b.lines());
    assert_eq!(t.first_known.retrieved_at, UtcMillis::new(T0 + 2 * DAY));
    assert_eq!(r.archive.witness().snapshot, a.lines().snapshot);
    assert_eq!(t.valid.start_basis, ValidBasis::Unknown);
    assert_eq!(t.valid.end_basis, ValidBasis::Unknown);
    assert_eq!(
        t.valid.window,
        frr_claim::ValidWindow::new(frr_claim::TimeBound::Open, frr_claim::TimeBound::Open)
            .unwrap()
    );
    assert_eq!(
        analyse(&prior(), &a, &b, &evidence(&archive(7))).unwrap_err(),
        Fault::Archive
    );
    let mut invalid = archive(1).witness().clone();
    invalid.evidence = frr_src::cut::AvailabilityEvidence::OwnRetrieval {
        retrieved_at: UtcMillis::new(T0),
    };
    let (rules, cal, _) = calendar();
    assert_eq!(
        Archive::new(invalid, &rules, &cal).unwrap_err(),
        Fault::Archive
    );
}

#[test]
fn po_net1_human_session() {
    use frr_src::{
        Registry,
        taint::{Principal, ReadSet, Store, taint_of},
    };
    let before = survey(1, vec![line(1, 0, 250_000, 0)]);
    let after = survey(
        2,
        vec![line(2, 0, 250_000, 5000), line(3, 0, 250_000, -5000)],
    );
    let proof = archive(1);
    let mut ev = evidence(&proof);
    let (_, pending) = analyse(&prior(), &before, &after, &ev).unwrap();
    assert_eq!(pending.human_queue.len(), 1);
    let resolve = |visible_layers| {
        let principal = Principal::HumanAttestation { visible_layers };
        let reads = ReadSet::for_principal(&principal).unwrap();
        let taint = taint_of(&reads, &Registry::default());
        let selection = Selection::from_viewer(
            &pending.human_queue[0],
            &principal,
            AttestationRef::new(hash(b"same Open judgement"), 1),
            BTreeMap::from([(id(1), id(2))]),
        );
        (taint, selection)
    };
    let (mixed, rejected) = resolve(BTreeSet::from([Store::Open, Store::ShareAlike]));
    assert!(mixed.share_alike());
    assert!(!mixed.publishable_open());
    assert!(matches!(rejected, Err(Fault::Attestation)));
    let (open, accepted) = resolve(BTreeSet::from([Store::Open]));
    assert!(open.publishable_open());
    let selections = [accepted.unwrap()];
    ev.selections = &selections;
    let (_, done) = analyse(&prior(), &before, &after, &ev).unwrap();
    assert!(done.human_queue.is_empty());
    assert_eq!(done.assignments[&id(1)][0].new.link, id(2));
    assert!(matches!(
        done.events[0].evidence,
        LineageEvidence::Attested {
            session_lane: LicenceLane::Open,
            ..
        }
    ));
    eprintln!("T-NET-3 same judgement, ShareAlike-visible refused, Open-only applied");
}

#[test]
fn only_open_viewer_can_resolve_the_presented_pair() {
    use frr_src::taint::{Principal, Store};
    let a = survey(1, vec![line(1, 0, 250_000, 0)]);
    let rows = || vec![line(2, 0, 250_000, 5000), line(3, 0, 250_000, -5000)];
    let b = survey(2, rows());
    let proof = archive(1);
    let mut ev = evidence(&proof);
    let (_, r) = analyse(&prior(), &a, &b, &ev).unwrap();
    let choose = |visible_layers, key| {
        Selection::from_viewer(
            &r.human_queue[0],
            &Principal::HumanAttestation { visible_layers },
            AttestationRef::new(hash(b"fixture judgement"), 1),
            BTreeMap::from([(id(1), id(key))]),
        )
    };
    assert!(matches!(
        choose(BTreeSet::from([Store::Open, Store::ShareAlike]), 2),
        Err(Fault::Attestation)
    ));
    assert!(matches!(
        choose(BTreeSet::from([Store::Open]), 7),
        Err(Fault::Attestation)
    ));
    let selections = [choose(BTreeSet::from([Store::Open]), 3).unwrap()];
    ev.selections = &selections;
    let (_, done) = analyse(&prior(), &a, &b, &ev).unwrap();
    eprintln!("Open-only choice={:?}", done.assignments);
    assert!(done.human_queue.is_empty());
    assert!(matches!(
        done.events[0].evidence,
        LineageEvidence::Attested {
            session_lane: LicenceLane::Open,
            ..
        }
    ));
    assert_eq!(done.assignments[&id(1)][0].new.link, id(3));
    assert_eq!(
        analyse(&prior(), &a, &survey(3, rows()), &ev).unwrap_err(),
        Fault::Attestation
    );
}

#[test]
fn exact_joins_only_and_no_crossing_credit() {
    for pos in [49_999, 50_001] {
        let r = run(
            vec![line(1, 0, 100_000, 0)],
            vec![line(2, 0, 50_000, 0), line(3, pos, 100_000, 0)],
        );
        assert_eq!(r.human_queue.len(), 1);
        assert!(r.assignments.is_empty());
        if pos > 50_000 {
            assert_eq!(
                r.uncovered[&id(1)],
                vec![ChainageInterval {
                    start: 50_000,
                    end: 50_001
                }]
            );
        }
    }
    let mut vertical = line(3, 0, 100_000, 0);
    vertical.points = vec![[0, 50_000, -50_000], [100_000, 50_000, 50_000]];
    let r = run(
        vec![line(1, 0, 100_000, 0)],
        vec![line(2, 100_000, 200_000, 0), vertical],
    );
    assert_eq!(r.events[0].kind, LineageKind::Retire);
    assert_eq!(
        r.uncovered[&id(1)],
        [ChainageInterval {
            start: 0,
            end: 100_000
        }]
    );
}

#[test]
fn one_direction_must_explain_both_sides_of_a_bend() {
    // Parallel chord contact within 10 m in the opposite direction is
    // not a second complete traversal. The leading 30 m disambiguates.
    let bend = |reverse| {
        let mut l = line(1, 0, 180_000, 0);
        l.points = vec![
            [0, 0, 0],
            [100_000, 100_000, 0],
            [110_000, 100_000, 10_000],
            [180_000, 30_000, 10_000],
        ];
        if reverse {
            l.points.reverse();
            for v in &mut l.points {
                v[0] = 180_000 - v[0];
            }
        }
        l
    };
    for (reverse, direction) in [
        (false, Orientation::Canonical),
        (true, Orientation::Reversed),
    ] {
        let r = run(vec![bend(false)], vec![bend(reverse)]);
        assert_eq!(r.counts[&Disposition::Persist], 1);
        assert_eq!(r.assignments[&id(1)][0].direction, direction);
        assert!(!r.pending());
    }
    // Same segment out and back. Either direction covers everything.
    let fold = || {
        let mut l = line(1, 0, 200_000, 0);
        l.points = vec![[0, 0, 0], [100_000, 100_000, 0], [200_000, 0, 0]];
        l
    };
    let r = run(vec![fold()], vec![fold()]);
    assert_eq!(r.human_queue[0].alternatives[0].direction, None);
    assert!(r.assignments.is_empty());
}

#[test]
fn unchanged_key_cannot_override_changed_endpoint_connectivity() {
    let mut spur = line(3, 0, 50_000, 0);
    spur.points = vec![[0, 100_000, 0], [50_000, 100_000, 50_000]];
    let r = run(
        vec![line(1, 0, 100_000, 0)],
        vec![line(1, 0, 100_000, 0), spur],
    );
    assert!(r.assignments.is_empty());
    let x = &r.human_queue[0].alternatives[0];
    assert!(x.same_key && x.same_nodes && x.distance_mm == Some(0));
}

#[test]
fn stale_geometry_never_borrows_the_same_id() {
    let a = survey(1, vec![line(1, 0, 100_000, 0)]);
    let mut changed = line(1, 0, 100_000, 0);
    changed.net = "A";
    let b = survey(2, vec![changed]);
    let mut v = a.links()[&id(1)].version();
    v.geometry_version = GeometryVersionId::new(hash(b"older stationing"));
    let old = ledger(&[span(v, 5, 250)]);
    let (_, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("in-place NET change with old claim {:?}", r.transfers);
    assert_eq!(r.orphans, 1);
    assert_eq!(r.transfers[&claim_id(0)].outcome, Outcome::Unbound);
    assert!(r.pending());
    assert!(r.events.iter().any(|e| e.kind
        == LineageKind::Reclassify {
            from_net: NetClass::Main,
            to_net: NetClass::Abandoned
        }));
    assert!(!r.events.iter().any(|e| e.kind == LineageKind::Retire));
}

#[test]
fn stale_cut_rejected_and_circular_seam_accounted_once() {
    let circle = || {
        let mut l = line(1, 0, 1, 0);
        l.points = vec![
            [0, 0, 0],
            [100_000, 100_000, 0],
            [200_000, 100_000, 100_000],
            [300_000, 0, 100_000],
            [400_000, 0, 0],
        ];
        l
    };
    let (a, b) = (survey(1, vec![circle()]), survey(2, vec![circle()]));
    let v = a.links()[&id(1)].version();
    let wrap = SpanRef::circular(
        v,
        Mm::new(370_000),
        Mm::new(10_000),
        Mm::new(400_000),
        TrackSlot::Corridor,
    )
    .unwrap();
    let old = ledger(&[Subject::Span(wrap)]);
    let (_, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!("loop outcome {:?}", r.transfers);
    let moves = &r.transfers[&claim_id(0)].maps;
    assert_eq!(moves.len(), 2);
    let total: u64 = moves
        .iter()
        .map(|m| match m {
            SupportMap::Span { target, .. } => target.length().get(),
            _ => panic!("expected spans"),
        })
        .sum();
    assert_eq!(total, 40_000);
    let bad = ledger(&[span(v, 0, 50_000)]);
    assert_eq!(
        analyse(&bad, &a, &b, &evidence(&archive(1))).unwrap_err(),
        Fault::InvalidSupport(claim_id(0))
    );
}

#[test]
fn territory_membership_and_missing_precision_are_local() {
    let mut x = line(2, 0, 10_000, 100_000);
    x.region = "US-MN";
    let mut y = line(3, 0, 10_000, 100_000);
    y.region = "US-MN";
    let r = run(
        vec![line(1, 0, 10_000, 0), x],
        vec![line(1, 0, 10_000, 0), y],
    );
    assert_eq!(
        r.territories["US-IA"].persistence.per_million(),
        Some(1_000_000)
    );
    assert_eq!(r.territories["US-MN"].jaccard.per_million(), Some(0));
    assert_eq!(r.territories["US-MN"].precision.per_million(), None);
    assert_eq!(r.overall.jaccard.per_million(), Some(333_333));
}

#[test]
fn missing_materialized_link_never_looks_like_retirement() {
    use narn_fixture::{lines_table, resolving};
    use std::cell::Cell;
    let rows = resolving(lines_table());
    assert_eq!(rows.rows.len(), 18);
    let (a, b, _) = test_pair(rows);
    let grants = Grant(Cell::new(true));
    let (mut left, mut right) = (pinned(&a, &grants), pinned(&b, &grants));
    let req = request();
    let archived = archive(1);
    let pair = [a.manifest.id().0, b.manifest.id().0];
    let old = prior();
    let run = |p: &frr_net::parity::NarnProjector<'_>, q: &frr_net::parity::NarnProjector<'_>| {
        Replay {
            predecessor: p,
            successor: q,
            request: &req,
            evidence: evidence(&archived),
        }
        .prepare(&old, pair)
    };
    let (_, receipt) = run(&left, &right).unwrap();
    let report = receipt.report();
    let all = a.narn.carrier.links.len();
    eprintln!(
        "18 resolving source arcs, {all} links, dispositions {:?}, queued {}",
        report.counts,
        report.human_queue.len()
    );
    assert_eq!(
        report.overall.persistence,
        Rate {
            numerator: 18,
            denominator: 18
        }
    );
    assert_eq!(report.overall.jaccard, report.overall.persistence);
    assert_eq!(report.overall.precision.per_million(), None);
    assert_eq!(
        report.components.iter().map(|c| c.old.len()).sum::<usize>(),
        all
    );
    assert!(!report.counts.contains_key(&Disposition::Retire));
    assert!(!report.assignments.is_empty());
    let mut lost = b.narn.carrier.clone();
    let missing = lost.links.pop().unwrap();
    eprintln!("successor cache omitted {:?}", missing.id);
    assert!(!lost.links.is_empty());
    right.carrier.carrier = &lost;
    let refusal = RefusalCode::from_registered(250).unwrap();
    assert_eq!(run(&left, &right).unwrap_err().code, refusal);
    let mut short = a.narn.carrier.clone();
    short.links.remove(0);
    left.carrier.carrier = &short;
    let intact = pinned(&b, &grants);
    assert_eq!(run(&left, &intact).unwrap_err().code, refusal);
}

#[test]
fn admitted_pair_rechecks_each_member_and_binds_dated_geometry() {
    use narn_fixture::{lines_table, resolving};
    use std::cell::Cell;
    // Explicit test admissions over one committed line and its source
    // nodes. This exercises A1 and both read gates, never SRC-NA-003.
    let rows = || {
        frr_ingest::CanonicalTable::new(
            resolving(lines_table())
                .rows
                .into_iter()
                .filter(|r| r.arc == 300_006)
                .collect(),
        )
    };
    let (a, b, restricted) = test_pair(rows());
    let before = Grant(Cell::new(true));
    let after = Grant(Cell::new(true));
    let (left, right) = (pinned(&a, &before), pinned(&b, &after));
    let req = request();
    let archive = archive(1);
    let entry = Replay {
        predecessor: &left,
        successor: &right,
        request: &req,
        evidence: evidence(&archive),
    };
    let k = &a.narn.carrier.links[0];
    let (version, len) = frr_net::carrier::link_version(k, a.lines_rows.digest).unwrap();
    let old = ledger(&[span(version, 0, len.get())]);
    let (next, r) = entry.replay(&old, b.manifest.clone()).unwrap();
    eprintln!(
        "fixture input {:?} -> {:?} count {:?}",
        r.before, r.after, r.counts
    );
    assert_eq!(r.after, next.version());
    assert_eq!(r.before, old.version());
    assert_eq!(r.after.seq, r.before.seq + 1);
    assert_eq!(r.transfers[&claim_id(0)].outcome, Outcome::Mapped);
    let (target, _) =
        frr_net::carrier::link_version(&b.narn.carrier.links[0], b.lines_rows.digest).unwrap();
    assert_eq!(r.assignments[&version.link][0].new, target);
    let pair = [a.manifest.id().0, b.manifest.id().0];
    let (prepared, receipt) = entry.prepare(&old, pair).unwrap();
    assert_eq!(prepared, next);
    assert_eq!(receipt.report(), &r);
    assert_eq!(receipt.digest(), hash(&receipt.canonical_bytes()));
    assert_eq!(receipt.queue_digest(), hash(&r.queue_bytes()));
    assert_eq!(receipt.report_digest(), hash(&receipt.report_bytes()));
    assert_eq!(receipt.cut(), left.carrier.cut);
    assert_eq!(receipt.coherence(), &[a.receipt.clone(), b.receipt.clone()]);
    assert!(matches!(
        receipt.coherence()[0].coherence,
        frr_ingest::narn_set::Coherence::StructuralOnly
    ));
    assert!(matches!(
        receipt.coherence()[1].coherence,
        frr_ingest::narn_set::Coherence::Coherent { .. }
    ));
    // A retry on the prior head reproduces the exact receipt. Applying
    // the same successor on top of the candidate must not append twice.
    assert_eq!(
        entry.prepare(&prepared, pair).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    assert_eq!(
        entry.prepare(&old, pair).unwrap().1.digest(),
        receipt.digest()
    );
    assert_eq!(
        entry.prepare(&old, [pair[1], pair[0]]).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    let mut late = old.clone();
    late.claims_map_mut()
        .get_mut(&claim_id(0))
        .unwrap()
        .time
        .recorded = frr_core::time::witness::RecordStamp::new_checked(
        UtcMillis::new(req.as_of.cutoff().get() + 1),
        AnchorRef::from_digest(hash(b"late")),
    );
    assert_eq!(
        entry.prepare(&late, pair).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    let mut future = old.clone();
    future
        .claims_map_mut()
        .get_mut(&claim_id(0))
        .unwrap()
        .time
        .first_known
        .retrieved_at = UtcMillis::new(req.as_of.cutoff().get() + 1);
    assert_eq!(
        entry.prepare(&future, pair).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    let mut early = evidence(&archive);
    early.recorded = frr_core::time::witness::RecordStamp::new_checked(
        UtcMillis::new(admission::ADMITTED_AT - 1),
        AnchorRef::from_digest(hash(b"before admission")),
    );
    let premature = Replay {
        evidence: early,
        predecessor: &left,
        successor: &right,
        request: &req,
    };
    assert_eq!(
        premature.prepare(&old, pair).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    let mut private = old.clone();
    private
        .claims_map_mut()
        .get_mut(&claim_id(0))
        .unwrap()
        .admissibility = frr_net::schema::Admissibility::Admitted(LicenceLane::Private);
    assert_eq!(
        entry.prepare(&private, pair).unwrap_err().code,
        RefusalCode::from_registered(330).unwrap()
    );
    let mut simulated = old.clone();
    simulated
        .claims_map_mut()
        .get_mut(&claim_id(0))
        .unwrap()
        .evidence = frr_claim::EvidenceClass::Synthetic;
    assert_eq!(
        entry.prepare(&simulated, pair).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    let code = |entry: &Replay<'_>, manifest| entry.replay(&old, manifest).unwrap_err().code;
    for grant in [&before, &after] {
        grant.0.set(false);
        assert_eq!(
            entry.prepare(&old, pair).unwrap_err().code,
            RefusalCode::from_registered(302).unwrap()
        );
        assert_eq!(
            code(&entry, b.manifest.clone()),
            RefusalCode::from_registered(302).unwrap()
        );
        grant.0.set(true);
    }
    assert_eq!(
        code(&entry, a.manifest.clone()),
        RefusalCode::from_registered(250).unwrap()
    );
    let mut no_use = pinned(&a, &before);
    no_use.pin.gate = &restricted.gate;
    let mut no_successor = pinned(&b, &after);
    no_successor.pin.gate = &restricted.gate;
    let unseen = Replay {
        evidence: evidence(&archive),
        predecessor: &left,
        successor: &no_successor,
        request: &req,
    };
    assert_eq!(
        unseen.prepare(&private, pair).unwrap_err().code,
        RefusalCode::from_registered(306).unwrap()
    );
    let denied = Replay {
        predecessor: &no_use,
        ..entry
    };
    assert_eq!(
        code(&denied, b.manifest.clone()),
        RefusalCode::from_registered(306).unwrap()
    );
}
