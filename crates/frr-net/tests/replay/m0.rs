//! BD-0041.3. Exercise the S2 boundary and the measured controls separately.
//! These test admissions and labelled constructions do not stand in for the
//! archived 2021/2026 pair or an independently sampled Iowa territory.
use super::*;
use frr_net::replay::{LineageReport, Survey};

#[test]
fn po_net3_s2_ledger_check() {
    use narn_fixture::{lines_table, resolving};
    use std::cell::Cell;
    // Use the admitted pair entry point, not only analyse(). Include a
    // known good span alongside the poison so partial promotion is visible.
    let rows = frr_ingest::CanonicalTable::new(
        resolving(lines_table())
            .rows
            .into_iter()
            .filter(|row| row.arc == 300_006)
            .collect(),
    );
    let (a, b, _) = test_pair(rows);
    let grant = Grant(Cell::new(true));
    let (left, right) = (pinned(&a, &grant), pinned(&b, &grant));
    let request = request();
    let archived = archive(1);
    let replay = Replay {
        predecessor: &left,
        successor: &right,
        request: &request,
        evidence: evidence(&archived),
    };
    let pair = [a.manifest.id().0, b.manifest.id().0];
    let (from, length) =
        frr_net::carrier::link_version(&a.narn.carrier.links[0], a.lines_rows.digest).unwrap();
    let (to, next_length) =
        frr_net::carrier::link_version(&b.narn.carrier.links[0], b.lines_rows.digest).unwrap();
    let whole = span(from, 0, length.get());
    let point = Subject::Point(
        PointRef::new(
            from,
            Measure::Linear { s: length },
            TrackSlot::Corridor,
            Some(Side::Left),
        )
        .unwrap(),
    );
    let clean = ledger(&[whole, point]);
    let (next, receipt) = replay.prepare(&clean, pair).unwrap();
    let r = receipt.report();
    assert_eq!(r.orphans, 0);
    assert!(!r.pending());
    assert_eq!(r.before, clean.version());
    assert_eq!(r.after, next.version());
    assert_eq!(r.after.seq, r.before.seq + 1);
    assert_eq!(next.claims_map(), clean.claims_map());
    assert_eq!(r.transfers.len(), clean.claims_map().len());
    for claim in clean.claims_map().keys() {
        let transfer = &r.transfers[claim];
        assert_eq!(transfer.outcome, Outcome::Mapped);
        assert!(transfer.extensive_held);
        assert_eq!(transfer.maps.len(), 1);
        match transfer.maps[0] {
            SupportMap::Span { source, target, .. } => {
                assert_eq!(source.link(), from);
                assert_eq!(target.link(), to);
                assert_eq!(target.length(), next_length);
            }
            SupportMap::Point { source, target, .. } => {
                assert_eq!(source.link, from);
                assert_eq!(target.link, to);
                assert!(target.s.offset().get() <= next_length.get());
            }
        }
    }
    eprintln!(
        "FRR_NET_TWIN_V1 {} {} {} {}",
        r.before.seq, r.before.root, r.after.seq, r.after.root
    );
    eprintln!(
        "S2 fixture before={:?} after={:?} report={} receipt={}",
        r.before,
        r.after,
        receipt.report_digest(),
        receipt.digest()
    );

    let orphan = span(line(999, 0, 100_000, 0).footprint().version(), 0, 50_000);
    let poisoned = ledger(&[whole, point, orphan]);
    let (held, blocked) = replay.prepare(&poisoned, pair).unwrap();
    let bad = blocked.report();
    assert_eq!(bad.orphans, 1);
    assert_eq!(bad.transfers[&claim_id(2)].outcome, Outcome::Unbound);
    assert!(bad.transfers[&claim_id(2)].maps.is_empty() && bad.pending());
    assert_ne!(blocked.report_digest(), receipt.report_digest());
    assert_eq!(bad.before, poisoned.version());
    assert_eq!(blocked.report_digest(), bad.digest());
    assert_eq!(blocked.report_digest(), hash(&blocked.report_bytes()));
    // Same head and decisions, different custody. Returning the predecessor
    // must not remove the archive binding from a pending receipt.
    let mut other = archived.witness().clone();
    other.evidence = frr_src::cut::AvailabilityEvidence::ArchiveCapture {
        origin: "fixture:another-backfill".into(),
        captured_at: UtcMillis::new(1_609_459_200_000),
    };
    let (rules, cal, _) = calendar();
    let other_archive = Archive::new(other, &rules, &cal).unwrap();
    let other_replay = Replay {
        predecessor: &left,
        successor: &right,
        request: &request,
        evidence: evidence(&other_archive),
    };
    let (_, alternate) = other_replay.prepare(&poisoned, pair).unwrap();
    assert_eq!(alternate.report().after, bad.after);
    assert_eq!(alternate.report().transfers, bad.transfers);
    assert_ne!(alternate.report_digest(), blocked.report_digest());
    assert_ne!(alternate.digest(), blocked.digest());
    assert_eq!(
        bad.after, bad.before,
        "a dangling predecessor cannot advance the release"
    );
    assert_eq!(
        held, poisoned,
        "pending writes must not append partial lineage"
    );
}

#[test]
fn po_net3_pending_blocks_promotion() {
    use frr_src::taint::{Principal, Store};
    let a = survey(
        1,
        vec![line(1, 0, 250_000, 0), line(4, 0, 250_000, 100_000)],
    );
    let b = survey(
        2,
        vec![
            line(2, 0, 250_000, 5_000),
            line(3, 0, 250_000, -5_000),
            line(4, 0, 250_000, 100_000),
        ],
    );
    let old = ledger(&[
        span(a.links()[&id(1)].version(), 1, 2),
        span(a.links()[&id(4)].version(), 1, 2),
    ]);
    let witness = archive(1);
    let mut ev = evidence(&witness);
    let (held, r) = analyse(&old, &a, &b, &ev).unwrap();
    assert!(r.pending());
    assert_eq!(r.orphans, 0);
    assert_eq!(r.human_queue.len(), 1);
    assert_eq!(r.transfers[&claim_id(0)].outcome, Outcome::Queued);
    assert!(r.transfers[&claim_id(0)].maps.is_empty());
    assert_eq!(r.transfers[&claim_id(1)].outcome, Outcome::Mapped);
    assert_eq!(
        held.version(),
        old.version(),
        "unresolved support consumed a release"
    );
    assert_eq!(held, old);
    assert_eq!(r.after, r.before);
    let choices = [Selection::from_viewer(
        &r.human_queue[0],
        &Principal::HumanAttestation {
            visible_layers: BTreeSet::from([Store::Open]),
        },
        AttestationRef::new(hash(b"viewer"), 1),
        BTreeMap::from([(id(1), id(3))]),
    )
    .unwrap()];
    ev.selections = &choices;
    let (done, revised) = analyse(&held, &a, &b, &ev).unwrap();
    assert!(!revised.pending());
    assert_eq!(done.version().seq, old.version().seq + 1);
    assert_eq!(done.lineage(), revised.events);
    assert_eq!(revised.assignments[&id(1)][0].new.link, id(3));
    assert_eq!(revised.transfers[&claim_id(0)].outcome, Outcome::Mapped);
    assert_eq!(done.claims_map(), old.claims_map());
    assert_eq!(analyse(&done, &a, &b, &ev).unwrap_err(), Fault::Release);
    eprintln!(
        "queued head {:?} retained, then resolved once at {:?}",
        held.version(),
        done.version()
    );
}

// Exercise full claim transfer as well as the balance totals. A result can
// conserve a total while mapping a subspan twice or omitting a successor.
fn repartition(left: Vec<Line>, right: Vec<Line>, expected: Disposition, seed: u8) {
    let (a, b) = (survey(1, left), survey(2, right));
    let mut subjects = vec![];
    let mut target_lengths = BTreeMap::new();
    for f in a.links().values() {
        let length = f.path().last().unwrap().at_mm;
        subjects.push(span(f.version(), 0, length));
        subjects.push(span(f.version(), 17, length - 23));
    }
    let old = ledger(&subjects);
    let (next, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    assert!(!r.pending(), "seed={seed} {expected:?} {:?}", r.counts);
    assert_eq!(r.counts[&expected], 1, "seed={seed}");
    assert_eq!(r.balances.len(), a.links().len());
    assert_eq!(r.transfers.len(), subjects.len());
    assert_eq!(next.claims_map(), old.claims_map());
    for (index, subject) in subjects.iter().enumerate() {
        let Subject::Span(original) = subject else {
            unreachable!()
        };
        let transfer = &r.transfers[&claim_id(u8::try_from(index).unwrap())];
        assert!(transfer.extensive_held);
        assert_eq!(transfer.outcome, Outcome::Mapped);
        let mut cursor = original.start().offset().get();
        let mut length = 0;
        for map in &transfer.maps {
            let SupportMap::Span {
                source,
                target,
                residual_mm,
                ..
            } = map
            else {
                panic!("span changed dimension")
            };
            assert_eq!(source.link(), original.link());
            assert_eq!(source.start().offset().get(), cursor);
            cursor = source.end().offset().get();
            assert_eq!(source.length(), target.length());
            assert_eq!(*residual_mm, 0);
            let f = &b.links()[&target.link().link];
            assert_eq!(target.link(), f.version());
            assert!(target.end().offset().get() <= f.path().last().unwrap().at_mm);
            length += target.length().get();
            if index.is_multiple_of(2) {
                *target_lengths.entry(target.link().link).or_insert(0_u64) += target.length().get();
            }
        }
        assert_eq!(cursor, original.end().offset().get());
        assert_eq!(length, original.length().get());
    }
    for (key, f) in a.links() {
        let v = r.balances[key];
        let measured = f.path().last().unwrap().at_mm;
        assert!(!v.resurvey);
        assert_eq!(v.old_mm, measured);
        assert!(v.new_mm.abs_diff(measured) <= 1);
        let tracks = u128::from(measured) * u128::from(f.sections()[0].tracks.unwrap());
        assert_eq!(v.old_track_mm, Some(tracks));
        assert!(v.new_track_mm.unwrap().abs_diff(tracks) <= 1);
    }
    for (key, f) in b.links() {
        assert_eq!(target_lengths[key], f.path().last().unwrap().at_mm);
    }
}

#[test]
fn po_net4_exact_split_merge_rekey() {
    for seed in 0_u8..32 {
        let digest = hash(&[4, seed]);
        let sample = |i: usize| {
            250_000
                + i64::from(u16::from_be_bytes([
                    digest.as_bytes()[i],
                    digest.as_bytes()[i + 1],
                ]))
        };
        let x = sample(0);
        let end = x + sample(2);
        let parts = || {
            let mut lines = vec![
                line(2, 0, x, 0),
                if seed & 1 == 0 {
                    line(3, x, end, 0)
                } else {
                    line(3, end, x, 0)
                },
            ];
            if seed & 2 != 0 {
                lines.reverse()
            }
            lines
        };
        let whole = || vec![line(1, 0, end, 0)];
        repartition(whole(), parts(), Disposition::Split, seed);
        repartition(parts(), whole(), Disposition::Merge, seed);
        // The unchanged controls keep Jaccard above the KILL-NET-2 trigger.
        let (mut left, mut right) = (controls(), controls());
        left.extend(whole());
        right.push(line(2, 0, end, 0));
        repartition(left, right, Disposition::Rekey, seed);
    }
    eprintln!(
        "32 lengths and both orientations, 96 split/merge/rekey checks on full and interior claims"
    );
}

#[test]
fn po_net4_resurvey_not_failure() {
    let mut revised = line(1, 0, 1_000_000, 0);
    revised.points[1][0] = 1_004_000;
    let a = survey(1, vec![line(1, 0, 1_000_000, 0)]);
    let b = survey(2, vec![revised]);
    let old = ledger(&[span(a.links()[&id(1)].version(), 0, 1_000_000)]);
    let (_, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    assert!(!r.pending());
    let (v, m) = (r.balances[&id(1)], &r.assignments[&id(1)][0]);
    assert!(v.resurvey);
    assert_eq!(r.counts[&Disposition::Realign], 1);
    assert_eq!(m.residual_mm, 4_000);
    assert_ne!(m.old.geometry_version, m.new.geometry_version);
    assert_eq!(
        (v.old_track_mm, v.new_track_mm),
        (Some(2_000_000), Some(2_008_000))
    );
    assert!(matches!(
        r.transfers[&claim_id(0)].maps.as_slice(),
        [SupportMap::Span {
            residual_mm: 4_000,
            ..
        }]
    ));
    eprintln!("1 km +0.4% resurvey, {v:?}, 4000 mm residual");
}

fn measured(a: &Survey, b: &Survey, sample: &Holdout, selections: &[Selection]) -> LineageReport {
    let witness = archive(1);
    let mut ev = evidence(&witness);
    ev.holdout = Some((sample, sample.digest()));
    ev.selections = selections;
    analyse(&prior(), a, b, &ev).unwrap().1
}

fn fresh(case: u32) -> LineageReport {
    let changed = counterexample(F_LIN, &format!("f_lin_{case}_replaced_with_fresh_ids"));
    assert_eq!(changed, case + 4);
    let (a, b) = flin(changed);
    // Score the changed members alone. An overall percentage would mask
    // the very losses these two controls are intended to detect.
    let expected = Holdout::freeze(
        a.release_set(),
        b.release_set(),
        (1..=changed).map(|i| Judgement {
            old: id(i),
            expected: BTreeSet::from([id(i + 100)]),
        }),
    )
    .unwrap();
    let r = measured(&a, &b, &expected, &[]);
    eprintln!(
        "F-LIN-{case} known mutation {} sample={} report={} {:?}",
        hash(F_LIN.as_bytes()),
        expected.digest(),
        r.digest(),
        r.territories
    );
    r
}

fn recovered(r: &LineageReport, count: u32) {
    let scores = r.territories["US-IA"];
    let recovered = (1..=count)
        .filter(|&i| {
            r.assignments.get(&id(i)).is_some_and(|ms| {
                ms.len() == 1
                    && ms[0].new.link == id(100 + i)
                    && matches!(
                        ms[0].evidence,
                        LineageEvidence::Auto {
                            coverage_milli: 1000,
                            hausdorff_mm: 0
                        }
                    )
            })
        })
        .count();
    assert!(100 * recovered >= 99 * count as usize);
    assert_eq!(scores.labelled_links, u64::from(count));
    assert_eq!(scores.missed_matches, 0);
    assert_eq!(
        scores.precision,
        Rate {
            numerator: u64::from(count),
            denominator: u64::from(count)
        }
    );
    assert!(!r.pending());
}

#[test]
fn flin1_jaccard_09048() {
    let r = fresh(1);
    let m = r.territories["US-IA"];
    assert_eq!(
        m.jaccard,
        Rate {
            numerator: 95,
            denominator: 105
        }
    );
    assert!(m.jaccard.per_million().unwrap().abs_diff(904_800) <= 100);
    assert!(!m.kill_net_2 && !r.overall.kill_net_2);
    assert_eq!(r.counts[&Disposition::Rekey], 5);
}

#[test]
fn flin1_recovery_99pct() {
    recovered(&fresh(1), 5);
}

#[test]
fn flin2_kill_net2_fires() {
    let r = fresh(2);
    let m = r.territories["US-IA"];
    assert_eq!(
        m.jaccard,
        Rate {
            numerator: 94,
            denominator: 106
        }
    );
    assert!(m.jaccard.per_million().unwrap().abs_diff(886_800) <= 100);
    assert!(m.kill_net_2 && r.overall.kill_net_2);
    assert!(!r.counts.contains_key(&Disposition::Rekey));
}

#[test]
fn flin2_recovery_99pct() {
    recovered(&fresh(2), 6);
}

fn permutations(old: impl Fn() -> Vec<Line>, new: impl Fn() -> Vec<Line>) -> LineageReport {
    let mut first = None;
    for bits in 0..4 {
        let (mut left, mut right) = (old(), new());
        if bits & 1 != 0 {
            left.reverse()
        }
        if bits & 2 != 0 {
            right.reverse()
        }
        let keys = |rows: &[Line]| {
            rows.iter()
                .map(|a| a.key.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let (old_keys, new_keys) = (keys(&left), keys(&right));
        let r = run(left, right);
        eprintln!(
            "FRR_NET_REPLAY_V1 {bits} {old_keys} {new_keys} {}",
            r.digest()
        );
        if let Some(previous) = &first {
            assert_eq!(&r, previous, "mask={bits}");
        } else {
            first = Some(r);
        }
    }
    first.unwrap()
}

#[test]
fn flin3_merge_control_both_orders() {
    let r = permutations(
        || {
            vec![
                line(1, 0, 1_000_000, 0),
                line(2, 1_000_000, 2_000_000, 0),
                line(9, 0, 2_000_000, 90_000),
            ]
        },
        || vec![line(3, 0, 2_000_000, 0), line(9, 0, 2_000_000, 90_000)],
    );
    assert_eq!(r.counts[&Disposition::Merge], 1);
    assert!(!r.pending());
    assert!(r.events.iter().any(|e| e.kind
        == LineageKind::Merge {
            parents: vec![id(1), id(2)]
        }));
    for (row, start) in [(1, 0), (2, 1_000_000)] {
        let piece = &r.assignments[&id(row)];
        assert_eq!(piece.len(), 1);
        assert_eq!(piece[0].new.link, id(3));
        assert_eq!(
            piece[0].target,
            ChainageInterval {
                start,
                end: start + 1_000_000
            }
        );
    }
}

fn bend() -> Line {
    let mut next = line(1, 0, 1_000_000, 0);
    next.points = vec![
        [0, 0, 0],
        [503_000, 500_000, 10_000],
        [1_004_000, 1_000_000, 0],
    ];
    next
}

#[test]
fn flin3_realign_control_both_orders() {
    let r = permutations(
        || vec![line(1, 0, 1_000_000, 0), line(9, 0, 2_000_000, 90_000)],
        || vec![bend(), line(9, 0, 2_000_000, 90_000)],
    );
    assert_eq!(r.counts[&Disposition::Realign], 1);
    let m = &r.assignments[&id(1)][0];
    assert_ne!(m.old.geometry_version, m.new.geometry_version);
    assert_eq!(m.old.link, m.new.link);
    assert!(matches!(
        m.evidence,
        LineageEvidence::Auto {
            hausdorff_mm: 10_000,
            ..
        }
    ));
    assert_eq!(m.residual_mm, 4000);
}

#[test]
fn one_sided_rekey() {
    let (mut left, mut right) = (controls(), controls());
    left.push(line(1, -2_000, 23_000, 0));
    right.push(line(2, 0, 38_333, 0));
    let r = run(left, right);
    assert!(r.pending() && !r.assignments.contains_key(&id(1)));
    let alt = &r.human_queue[0].alternatives[0];
    assert_eq!((alt.old_milli, alt.new_milli), (920, 600));
    assert!(!r.overall.kill_net_2);
}

#[test]
fn reuse_offsets_changed_geometry() {
    let a = survey(1, vec![line(1, 0, 1_000_000, 0)]);
    let b = survey(2, vec![bend()]);
    let v = a.links()[&id(1)].version();
    let old = ledger(&[span(v, 250_000, 750_000)]);
    let (_, r) = analyse(&old, &a, &b, &evidence(&archive(1))).unwrap();
    let [SupportMap::Span { source, target, .. }] = r.transfers[&claim_id(0)].maps.as_slice()
    else {
        panic!("expected one span")
    };
    assert_eq!(source.link(), v);
    assert_eq!(target.link(), b.links()[&id(1)].version());
    // Half of 503 m and halfway from 503 to 1004 m, independently.
    assert_eq!(target.start().offset().get(), 251_500);
    assert_eq!(target.end().offset().get(), 753_500);
    eprintln!("changed stationing {source:?} maps to {target:?}");
}

#[test]
fn order_dependent_accept() {
    let r = permutations(
        || vec![line(1, 0, 1_000_000, 0), line(9, 0, 1_000_000, 90_000)],
        || {
            vec![
                line(1, 0, 1_000_000, 15_000),
                line(2, 0, 1_000_000, 5_000),
                line(9, 0, 1_000_000, 90_000),
            ]
        },
    );
    assert!(r.pending() && !r.assignments.contains_key(&id(1)));
    let candidates = &r.human_queue[0].alternatives;
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].distance_mm, Some(5000));
    assert_eq!(candidates[1].distance_mm, Some(15_000));
    assert!(candidates[1].same_key);
}

// Two pairs of plausible wrong candidates. One pair runs in parallel,
// the other fans out from a common terminal. A fifth, isolated line tests
// that an abstention on the others is not scored as a successful match.
fn labelled(reverse: bool) -> (Survey, Survey, Holdout) {
    let lines = |revision: u8| {
        let (key, dy) = if revision == 1 { (0, 0) } else { (10, 1_000) };
        let branch = |id, delta| {
            let mut row = line(id, 0, 1_000_000, 100_000);
            row.points[1][2] += delta;
            row
        };
        let mut lines = vec![
            line(1 + key, 0, 1_000_000, dy),
            line(2 + key, 0, 1_000_000, 10_000 + dy),
            branch(3 + key, -5_000 + dy),
            branch(4 + key, 5_000 + dy),
            line(5, 0, 1_000_000, 200_000),
        ];
        if reverse {
            lines.reverse();
        }
        survey(revision, lines)
    };
    let (a, b) = (lines(1), lines(2));
    let sample = Holdout::freeze(
        a.release_set(),
        b.release_set(),
        [(1, 11), (2, 12), (3, 13), (4, 14), (5, 5)].map(|(old, new)| Judgement {
            old: id(old),
            expected: BTreeSet::from([id(new)]),
        }),
    )
    .unwrap();
    (a, b, sample)
}

fn adjudicated(a: &Survey, b: &Survey, sample: &Holdout, swap: bool) -> LineageReport {
    use frr_src::taint::{Principal, Store};
    let preliminary = measured(a, b, sample, &[]);
    assert_eq!(preliminary.human_queue.len(), 2);
    assert_eq!(preliminary.overall.missed_matches, 4);
    assert_eq!(
        preliminary.overall.precision,
        Rate {
            numerator: 1,
            denominator: 1
        }
    );
    let selected = BTreeMap::from([
        (id(1), id(if swap { 12 } else { 11 })),
        (id(2), id(if swap { 11 } else { 12 })),
        (id(3), id(13)),
        (id(4), id(14)),
    ]);
    let choices: Vec<_> = preliminary
        .human_queue
        .iter()
        .map(|review| {
            assert_eq!(review.old.len(), 2);
            assert_eq!(review.alternatives.len(), 4);
            assert_eq!(
                review
                    .alternatives
                    .iter()
                    .filter(|edge| { matches!(edge.distance_mm, Some(5_000..=15_000)) })
                    .count(),
                2
            );
            Selection::from_viewer(
                review,
                &Principal::HumanAttestation {
                    visible_layers: BTreeSet::from([Store::Open]),
                },
                AttestationRef::new(hash(b"test viewer"), 1),
                review.old.iter().map(|k| (*k, selected[k])).collect(),
            )
            .unwrap()
        })
        .collect();
    measured(a, b, sample, &choices)
}

#[test]
fn flin3_precision_report() {
    let mut first = None;
    for reverse in [false, true] {
        let (a, b, sample) = labelled(reverse);
        let good = adjudicated(&a, &b, &sample, false);
        let wrong = adjudicated(&a, &b, &sample, true);
        assert!(!good.pending() && !wrong.pending());
        assert_eq!(good.overall.labelled_links, 5);
        assert_eq!(
            good.overall.precision,
            Rate {
                numerator: 5,
                denominator: 5
            }
        );
        assert_eq!(
            wrong.overall.precision,
            Rate {
                numerator: 3,
                denominator: 5
            }
        );
        assert_eq!(wrong.overall.missed_matches, 2);
        assert_eq!(good.holdout, Some(sample.digest()));
        assert_eq!(good.holdout, wrong.holdout);
        assert_ne!(good.digest(), wrong.digest());
        assert_ne!(good.after, wrong.after);
        eprintln!(
            "F-LIN-3 constructed control, reverse={reverse} holdout={} correct={:?} swapped={:?}",
            sample.digest(),
            good.overall,
            wrong.overall
        );
        let both = (good, wrong);
        if let Some(expected) = &first {
            assert_eq!(&both, expected)
        } else {
            first = Some(both)
        }
    }
}

#[test]
fn po_net14_three_numbers() {
    let (a, b, sample) = labelled(false);
    let r = adjudicated(&a, &b, &sample, true);
    let m = r.territories["US-IA"];
    assert_eq!(m, r.overall);
    assert_eq!(
        m.persistence,
        Rate {
            numerator: 1,
            denominator: 5
        }
    );
    assert_eq!(
        m.jaccard,
        Rate {
            numerator: 1,
            denominator: 9
        }
    );
    assert_eq!(
        m.precision,
        Rate {
            numerator: 3,
            denominator: 5
        }
    );
    assert_eq!(m.labelled_links, 5);
    assert_eq!(m.missed_matches, 2);
    eprintln!(
        "US-IA fixture only {m:?} before={:?} after={:?} report={}",
        r.before,
        r.after,
        r.digest()
    );
}
