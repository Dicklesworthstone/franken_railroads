//! BD-0029.5. Exercise Waybill through the unchanged reader, coherence
//! check and the memory reference store. The native driver reuses the
//! input schedule and the expected restart cuts from this TOML.
#[path = "admission_matrix/reader.rs"]
mod reader;
#[path = "admission_matrix/release.rs"]
mod release;

use frr_core::ids::AnchorRef;
use frr_ingest::narn_set::{Coherence, SetFault};
use frr_src::{admission::ReadRefusal, check::ReaderOutcome, release::*};
use frr_store::{
    idem::IdemRowStore,
    memory::{CrashPlan, CrashPoint},
    object::{BlobRef, ObjectStaging},
    read::CellRead,
};
use release::{Fixture, key, reader as identity};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    number: u8,
    cuts: Vec<u8>,
    outcome: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Matrix {
    version: u8,
    scope: String,
    seed: u64,
    original: u8,
    successor: u8,
    rival: u8,
    commit_orders: [[u8; 2]; 2],
    crash: BTreeMap<String, u8>,
    cases: BTreeMap<String, Case>,
    readers: BTreeMap<String, [String; 2]>,
    quarantined: BTreeMap<String, [String; 2]>,
}

impl Matrix {
    fn load() -> Self {
        let m: Self =
            toml::from_str(include_str!("../../../fixtures/admission_matrix.toml")).unwrap();
        assert_eq!(m.version, 1);
        assert_eq!([m.original, m.successor, m.rival], [1, 2, 3]);
        assert_eq!(m.crash.len(), CrashPoint::ALL.len());
        assert_eq!(m.cases.len(), 12);
        assert_eq!(
            m.commit_orders,
            [[m.successor, m.rival], [m.rival, m.successor]]
        );
        m
    }

    fn case<const N: usize>(&self, name: &str, number: u8, outcome: &str) -> [u8; N] {
        let c = &self.cases[name];
        assert_eq!(c.number, number);
        assert_eq!(c.outcome, outcome);
        assert!(c.cuts.iter().all(|id| (1..=3).contains(id)));
        eprintln!("{number} {name}, cuts {:?}, expect {outcome}", c.cuts);
        c.cuts.as_slice().try_into().unwrap()
    }
}

fn crash_retry(point: CrashPoint) {
    let m = Matrix::load();
    let mut f = Fixture::new(&m);
    let before = f.head();
    let next = f.offer(m.successor);
    let k = key("promotion");
    f.store.set_crash_plan(CrashPlan::at(point, 1, m.seed));
    let fault = next.advance(&mut f, k).unwrap_err();
    assert_eq!(f.store.crashed_at(), Some(point), "{fault:?}");
    f.restart();
    let expected = m.crash[point.as_str()];
    let committed = point == CrashPoint::Acknowledgement;
    assert_eq!(expected, if committed { m.successor } else { m.original });
    f.check(expected);
    let recovered = f.head();
    assert_eq!(f.store.lookup(&k).is_some(), committed);
    if !committed {
        assert_eq!(recovered, before);
    }
    let reply = next.advance(&mut f, k).unwrap();
    assert_eq!(reply.head, next.set.id());
    assert_eq!(reply.predecessor, before.state.head);
    assert_eq!(reply.seq, before.state.seq + 1);
    let after = f.head();
    if committed {
        assert_eq!(after, recovered);
    }
    assert_eq!(next.advance(&mut f, k), Ok(reply));
    assert_eq!(f.head(), after);
    f.check(m.successor);
    eprintln!(
        "{} -> cut {expected}, retry seq {}, fault {fault:?}",
        point.as_str(),
        reply.seq
    );
}

#[test]
fn crash_retry_at_object_staging() {
    crash_retry(CrashPoint::ObjectStaging)
}
#[test]
fn crash_retry_at_persistence() {
    crash_retry(CrashPoint::Persistence)
}
#[test]
fn crash_retry_at_fence_check() {
    crash_retry(CrashPoint::FenceCheck)
}
#[test]
fn crash_retry_at_metadata_commit() {
    crash_retry(CrashPoint::MetadataCommit)
}
#[test]
fn crash_retry_at_acknowledgement() {
    crash_retry(CrashPoint::Acknowledgement)
}

#[test]
fn exact_retry_after_head_advance() {
    let m = Matrix::load();
    let [lost, later, retry] = m.case("exact_retry_after_head_advance", 39, "original-reply");
    assert_eq!(retry, lost);
    assert_ne!(lost, later);
    let mut f = Fixture::new(&m);
    let a = f.offer(lost);
    let k = key("lost-answer");
    f.store
        .set_crash_plan(CrashPlan::at(CrashPoint::Acknowledgement, 1, m.seed));
    a.advance(&mut f, k).unwrap_err();
    assert_eq!(f.store.crashed_at(), Some(CrashPoint::Acknowledgement));
    f.restart();
    f.check(lost);
    f.save_head();
    let first = f.head().state;
    let row = f.store.lookup(&k).unwrap();
    let b = f.offer(later);
    b.advance(&mut f, key("later")).unwrap();
    f.restart();
    let current = f.head();
    let answer = a.advance(&mut f, k).unwrap();
    assert_eq!(
        answer,
        HeadCommit {
            head: first.head.unwrap(),
            predecessor: a.predecessor,
            roster: first.roster.version(),
            seq: first.seq
        }
    );
    assert_eq!(f.store.lookup(&k), Some(row));
    assert_eq!(f.head(), current);
    f.check(later);
}

#[test]
fn duplicate_page() {
    let m = Matrix::load();
    let [a, b] = m.case("duplicate_page", 40, "duplicate-object");
    assert_eq!(a, b);
    let mut f = Fixture::new(&m);
    let before = f.head();
    // The other member already made it through admission.
    f.publish(a, 1);
    reader::duplicate();
    f.restart();
    assert_eq!(f.head(), before);
    f.check(m.original);
}

#[test]
fn equal_cardinality_mixed_release() {
    let m = Matrix::load();
    let [lines, nodes] = m.case("equal_cardinality_mixed_release", 41, "not-coherent");
    assert_ne!(lines, nodes);
    let mut f = Fixture::new(&m);
    let before = f.head();
    let coherent = f.evidence(lines, lines);
    let mixed = f.evidence(lines, nodes);
    assert_eq!(coherent.lines.rows, mixed.lines.rows);
    assert_eq!(coherent.nodes.rows, mixed.nodes.rows);
    assert_eq!(coherent.nodes.table, mixed.nodes.table);
    assert_ne!(coherent.nodes.snapshot, mixed.nodes.snapshot);
    assert_eq!(mixed.integrity.dangling, 0);
    assert_eq!(mixed.incidence_mismatches, 0);
    assert_eq!(mixed.coherence, Coherence::StructuralOnly);
    f.bind(&coherent, lines, lines).unwrap();
    assert_eq!(f.bind(&mixed, lines, nodes), Err(SetFault::NotCoherent));
    assert_eq!(f.head(), before);
    f.check(m.original);
}

#[test]
fn two_racing_successors() {
    let m = Matrix::load();
    let cuts: [u8; 2] = m.case("two_racing_successors", 42, "one-winner");
    for [win, lose] in m.commit_orders {
        assert!(cuts.contains(&win) && cuts.contains(&lose));
        let mut f = Fixture::new(&m);
        let before = f.head();
        let a = f.offer(win).prepare(&f).unwrap();
        let b = f.offer(lose).prepare(&f).unwrap();
        assert_ne!(a.candidate(), b.candidate());
        let won = commit_promotion(&mut f.store, &a, key("win")).unwrap();
        let old = f.head();
        let lost = commit_promotion(&mut f.store, &b, key("lose"));
        assert_eq!(lost, Err(f.stale()));
        f.restart();
        assert_eq!(won.seq, before.state.seq + 1);
        assert_eq!(f.head(), old);
        assert!(f.store.lookup(&key("lose")).is_none());
        f.check(win);
    }
}

#[test]
fn interrupted_after_member_admission() {
    let m = Matrix::load();
    let [new] = m.case("interrupted_after_member_admission", 43, "old-head");
    let mut f = Fixture::new(&m);
    let before = f.head();
    f.publish(new, 0);
    f.restart();
    assert_eq!(f.head(), before);
    f.check(m.original);
    let both = f.offer(new);
    assert_eq!(f.head(), before);
    both.advance(&mut f, key("complete")).unwrap();
    f.check(new);
}

#[test]
fn enrollment_then_promotion() {
    let m = Matrix::load();
    let [cut] = m.case("enrollment_then_promotion", 44, "stale-roster");
    let mut f = Fixture::new(&m);
    let head = f.head().state;
    let candidate = f.offer(cut);
    let prepared = candidate.prepare(&f).unwrap();
    let extra = f.run(identity("second"), head.head.unwrap());
    let enrolled = enroll_reader(
        &mut f.store,
        &f.scope,
        &extra,
        head.head,
        head.roster.version(),
        key("enroll"),
    )
    .unwrap();
    assert_ne!(enrolled.roster, head.roster.version());
    let rejected = commit_promotion(&mut f.store, &prepared, key("first-attempt"));
    assert_eq!(rejected, Err(f.stale()), "promotion skipped the new reader");
    f.check(m.original);
    let rerun = f.offer(cut);
    assert_eq!(rerun.runs.len(), 2);
    assert_ne!(rerun.set.id(), candidate.set.id());
    let accepted = rerun.advance(&mut f, key("reverified")).unwrap();
    assert_eq!(accepted.roster, enrolled.roster);
    f.check(cut);
}

#[test]
fn promotion_then_enrollment() {
    let m = Matrix::load();
    let [next, later] = m.case("promotion_then_enrollment", 45, "stale-head");
    let mut f = Fixture::new(&m);
    let old = f.head().state;
    let extra = identity("second");
    let outdated = f.run(extra, old.head.unwrap());
    let c = f.offer(next);
    c.advance(&mut f, key("advance")).unwrap();
    f.save_head();
    let roster = old.roster.version();
    let failed = enroll_reader(
        &mut f.store,
        &f.scope,
        &outdated,
        old.head,
        roster,
        key("first"),
    );
    assert_eq!(failed, Err(f.stale()));
    assert!(f.store.lookup(&key("first")).is_none());
    // A second offer can be prepared while the loser reruns on the
    // winning head. It must notice the newly committed enrolment too.
    let concurrent = f.offer(later).prepare(&f).unwrap();
    let rerun = f.run(extra, c.set.id());
    assert_ne!(outdated.receipt, rerun.receipt);
    let current = Some(c.set.id());
    assert!(matches!(
        enroll_reader(
            &mut f.store,
            &f.scope,
            &outdated,
            current,
            roster,
            key("relabel")
        ),
        Err(ReleaseFault::ReceiptUnbound {
            why: Unbound::Candidate,
            ..
        })
    ));
    enroll_reader(
        &mut f.store,
        &f.scope,
        &rerun,
        current,
        roster,
        key("recheck"),
    )
    .unwrap();
    let lost = commit_promotion(&mut f.store, &concurrent, key("overlap"));
    assert_eq!(
        lost,
        Err(f.stale()),
        "re-enrolment was invisible to the second promotion"
    );
    f.check(next);
    let checked = f.offer(later);
    assert_eq!(checked.runs.len(), 2);
    checked.advance(&mut f, key("new-promotion")).unwrap();
    f.check(later);
}

#[test]
fn unchanged_reader_precedes_promotion() {
    let m = Matrix::load();
    let [next] = m.case("unchanged_reader_precedes_promotion", 46, "missing-reader");
    let mut f = Fixture::new(&m);
    let before = f.head();
    let mut candidate = f.offer(next);
    let good = candidate.runs.pop().unwrap();
    assert_eq!(good.outcome, ReaderOutcome::Pass);
    assert_eq!(
        candidate.advance(&mut f, key("missing")),
        Err(ReleaseFault::ReaderUnavailable {
            reader: good.reader
        })
    );
    let mut corrupt = f.tables.interpretations(release::snapshots(next));
    corrupt[0].canonical = corrupt[1].canonical;
    let bad = f.tables.run(good.reader, candidate.set.id(), &corrupt);
    assert!(matches!(bad.outcome, ReaderOutcome::Fail { .. }));
    candidate.runs.push(bad);
    assert_eq!(
        candidate.advance(&mut f, key("broken")),
        Err(ReleaseFault::ReaderNotPassed {
            reader: good.reader
        })
    );
    assert_eq!(f.head(), before);
    candidate.runs[0] = good;
    candidate.advance(&mut f, key("reviewed")).unwrap();
    f.check(next);
}

#[test]
fn old_cut_whole() {
    let m = Matrix::load();
    let cuts: [u8; 2] = m.case("old_cut_whole", 47, "history-intact");
    let mut f = Fixture::new(&m);
    let first = f.head();
    let other = DefaultScope(format!("{}/other", m.scope));
    assert_eq!(
        read_head_at(&f.store, &other, first.cell_commit),
        Err(ReleaseFault::CorruptState { cell: other.cell() })
    );
    for cut in cuts {
        let offer = f.offer(cut);
        offer
            .advance(&mut f, key(&format!("advance/{cut}")))
            .unwrap();
        f.save_head();
        f.restart();
        f.check(cut);
    }
}

#[test]
fn reference_reader_fixtures() {
    let m = Matrix::load();
    let [first] = m.case("reference_reader_fixtures", 51, "pinned-tables");
    reader::archive(&m.readers, &m.quarantined);
    let f = Fixture::new(&m);
    f.check(first);
}

#[test]
fn staged_material_unreadable() {
    let m = Matrix::load();
    let [cut] = m.case("staged_material_unreadable", 53, "staging-refused");
    let mut f = Fixture::new(&m);
    let offer = f.offer(cut);
    let prepared = offer.prepare(&f).unwrap();
    let bytes = prepared.request();
    let blob = BlobRef::for_bytes(bytes.as_bytes());
    let reservation = f.store.reserve(f.scope.cell(), vec![blob]).unwrap();
    let installed = f.store.install(&reservation, bytes.as_bytes()).unwrap();
    f.store.persist(&installed).unwrap();
    // A failure for lack of an admission would not prove the path rule.
    let snapshot = release::snapshots(cut)[0];
    let path = format!("store/staging/{blob}");
    assert!(f.gate.read("store/admitted", snapshot, "default").is_ok());
    assert_eq!(
        f.gate.read(&path, snapshot, "default"),
        Err(ReadRefusal::Staging)
    );
    let at = AnchorRef::from_digest(f.head().cell_commit.digest());
    let pin = f.store.pin(f.scope.cell(), at).unwrap();
    assert_eq!(pin.read_blob(&blob), None, "uncommitted object exposed");
    assert!(
        pin.prefix()
            .head_blobs()
            .iter()
            .all(|b| pin.read_blob(b).is_some())
    );
    f.check(m.original);
    f.store.abandon(&reservation).unwrap();
    commit_promotion(&mut f.store, &prepared, key("publish")).unwrap();
    assert_ne!(pin.head(), f.head().cell_commit);
    for b in pin.prefix().head_blobs() {
        assert!(
            pin.read_blob(&b).is_some(),
            "the active reader lost its old prefix"
        );
    }
    f.check(cut);
}

#[test]
fn mutant_head_only_cas() {
    let m = Matrix::load();
    let [cut] = m.case("mutant_head_only_cas", 55, "stale-roster");
    let mut f = Fixture::new(&m);
    let head = f.head().state;
    let offer = f.offer(cut);
    let ready = offer.prepare(&f).unwrap();
    let new = f.run(identity("watcher"), head.head.unwrap());
    enroll_reader(
        &mut f.store,
        &f.scope,
        &new,
        head.head,
        head.roster.version(),
        key("watch"),
    )
    .unwrap();
    let state = f.head().state;
    assert_eq!(head.head, state.head);
    assert_ne!(head.roster.version(), state.roster.version());
    // The production mut-cas-head-only feature now publishes a stale
    // prepared offer here and in both interleavings (44 and 45).
    let result = commit_promotion(&mut f.store, &ready, key("stale"));
    assert_eq!(result, Err(f.stale()));
    assert_eq!(f.head().state, state);
    f.check(m.original);
}
