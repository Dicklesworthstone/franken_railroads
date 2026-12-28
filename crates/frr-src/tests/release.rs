//! BD-0025.5 tests 1–8: the release-set head compare-and-set on BD-0024's memory driver.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::{ContentHash, Digest};
use frr_core::ids::{AnchorRef, CellId, IdemKey};
use frr_core::key::{Sha256, SnapshotId};
use frr_core::time::UtcMillis;
use frr_core::time::witness::RecordStamp;
use frr_src::admission::*;
use frr_src::check::*;
use frr_src::custody::InterpretationId;
use frr_src::release::*;
use frr_store::cell::{CanonicalBatch, CellFault, CellWrite};
use frr_store::lease::Lease;
use frr_store::memory::{CrashPlan, CrashPoint, MemoryStore};
use frr_store::object::{BlobRef, BlobStore, ObjectStaging};
use frr_store::read::CellRead;

fn h(label: &str) -> ContentHash {
    Digest::hash(label.as_bytes())
}

fn key(label: &str) -> IdemKey {
    IdemKey::from_digest(h(label))
}

fn scope() -> DefaultScope {
    DefaultScope("narn/default".into())
}

fn admission(n: u8) -> AdmissionReceipt {
    admission_with(
        n,
        OriginBinding::Real {
            custody: SnapshotId(Sha256([n; 32])),
        },
    )
}

fn admission_with(n: u8, origin: OriginBinding) -> AdmissionReceipt {
    let stat = DriftStat {
        value: DriftValue::Count(0),
        threshold: DriftValue::Count(1),
        reference: None,
    };
    AdmissionReceipt::admit(AdmissionParts {
        interpretation: InterpretationId(h(&format!("interp/{n}"))),
        drift: DriftVerdict {
            checks: DriftKind::ALL
                .iter()
                .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
                .collect(),
            detectors: DetectorSetVersion(h("detectors")),
            semantic_mode: SemanticMonitorMode::Heuristic {
                sensitivity_label: "default".into(),
            },
        },
        completeness: CompletenessVerdict {
            expected: ExtentDigest(h("extent")),
            observed: ExtentDigest(h("extent")),
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![],
        roster: ReaderRosterVersion(h("roster")),
        read_policy: ReadPolicyRef(h("policy")),
        anchor: RecordStamp::new_checked(
            UtcMillis::new(1_796_464_800_000),
            AnchorRef::from_digest(h("anchor")),
        ),
        origin,
        prev: None,
        uses: BTreeSet::from(["default".to_owned()]),
    })
    .expect("all eight drift kinds")
}

/// A release set over two admissions; its id is the candidate.
fn release_set(
    lines: &AdmissionReceipt,
    nodes: &AdmissionReceipt,
    predecessor: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
) -> EligibleRelease {
    let manifest = ReleaseSetManifest {
        contract: ReleaseSetContractRef(h("narn-contract")),
        members: BTreeMap::from([
            (MemberRole::NarnLines, lines.id()),
            (MemberRole::NarnNodes, nodes.id()),
        ]),
        coherence: CoherenceReceiptRef(h("coherent")),
        expected_predecessor: predecessor,
        expected_roster,
    };
    let admitted = EligibleRelease::for_default(&manifest, &[lines, nodes]).unwrap();
    assert_eq!(admitted.id(), manifest.id());
    admitted
}

#[test]
fn every_member_must_be_admitted_for_the_real_head() {
    let (lines, nodes, substitute) = (admission(1), admission(2), admission(3));
    let mut manifest = ReleaseSetManifest {
        contract: ReleaseSetContractRef(h("narn-contract")),
        members: BTreeMap::from([
            (MemberRole::NarnLines, lines.id()),
            (MemberRole::NarnNodes, nodes.id()),
        ]),
        coherence: CoherenceReceiptRef(h("coherent")),
        expected_predecessor: None,
        expected_roster: Roster::default().version(),
    };
    let complete = EligibleRelease::for_default(&manifest, &[&nodes, &lines]).unwrap();
    assert_eq!(complete.id(), manifest.id());
    for supplied in [
        vec![],
        vec![&lines],
        vec![&lines, &lines],
        vec![&lines, &substitute],
        vec![&nodes, &lines, &substitute],
    ] {
        assert_eq!(
            EligibleRelease::for_default(&manifest, &supplied),
            Err(ReleaseFault::AdmissionSetMismatch)
        );
    }
    let synth = admission_with(
        2,
        OriginBinding::Synthetic(SyntheticOrigin {
            world: h("world"),
            renderer: RendererVersion(h("renderer")),
            run_namespace: SealedRunNamespace(h("namespace")),
        }),
    );
    assert_eq!(nodes.interpretation(), synth.interpretation());
    assert_ne!(nodes.id(), synth.id());
    manifest.members.insert(MemberRole::NarnNodes, synth.id());
    assert_eq!(
        EligibleRelease::for_default(&manifest, &[&lines, &nodes]),
        Err(ReleaseFault::AdmissionSetMismatch)
    );
    assert!(matches!(
        EligibleRelease::for_default(&manifest, &[&lines, &synth]),
        Err(ReleaseFault::Ineligible(
            EligibilityError::SyntheticOfferedAsReal { .. }
        ))
    ));
    manifest.members.insert(MemberRole::NarnNodes, lines.id());
    assert_eq!(
        EligibleRelease::for_default(&manifest, &[&lines]),
        Err(ReleaseFault::AdmissionSetMismatch)
    );
    manifest.members.clear();
    assert_eq!(
        EligibleRelease::for_default(&manifest, &[]),
        Err(ReleaseFault::AdmissionSetMismatch)
    );
    eprintln!("Only the complete set of distinct real admissions authorizes the default head");
}

fn candidate(
    n: u8,
    predecessor: Option<ReleaseSetId>,
    roster: ReaderRosterVersion,
) -> EligibleRelease {
    release_set(
        &admission(2 * n),
        &admission(2 * n + 1),
        predecessor,
        roster,
    )
}

fn run(reader: &str, version: &str, on: EligibleRelease, outcome: ReaderOutcome) -> ReaderRunRef {
    let on = on.id();
    let id = h(reader);
    let receipt =
        Digest::hash(&[&id.as_bytes()[..], &on.0.as_bytes()[..], version.as_bytes()].concat());
    ReaderRunRef {
        reader: id,
        version: CodeVersion(h(version)),
        applicability: ReaderScope {
            sources: vec!["SRC-US-041".into()],
            release_sets: vec![on.0],
        },
        fixture: h("fixture"),
        candidate: CandidateRef::ReleaseSet(on.0),
        outcome,
        receipt,
    }
}

fn pass(reader: &str, on: EligibleRelease) -> ReaderRunRef {
    run(reader, "v1", on, ReaderOutcome::Pass)
}

fn view(store: &MemoryStore) -> HeadView {
    read_head(store, &scope()).expect("readable head")
}

fn roster(store: &MemoryStore) -> ReaderRosterVersion {
    view(store).state.roster.version()
}

fn stale_at(store: &MemoryStore) -> ReleaseFault {
    ReleaseFault::Cell(CellFault::StaleExpected {
        current: store.head(scope().cell()),
    })
}

/// A store whose scope has head H1 and `readers` enrolled against it at v1.
fn setup(readers: &[&str]) -> (MemoryStore, EligibleRelease) {
    let mut store = MemoryStore::new();
    let h1 = candidate(1, None, Roster::default().version());
    advance_head(
        &mut store,
        &scope(),
        h1,
        None,
        Roster::default().version(),
        &[],
        key("setup/h1"),
    )
    .expect("first head");
    for r in readers {
        let r0 = roster(&store);
        enroll_reader(
            &mut store,
            &scope(),
            &pass(r, h1),
            Some(h1.id()),
            r0,
            key(&format!("setup/enroll/{r}")),
        )
        .expect("enrol against the head it tested");
    }
    assert_eq!(view(&store).state.head, Some(h1.id()));
    assert_eq!(view(&store).state.roster.readers().len(), readers.len());
    (store, h1)
}

/// Test 1: two successors prepared against H1 and roster R1; exactly one commits, the loser gets
/// `StaleExpected { current }` naming the winner's commit, and the winner's head stands.
#[test]
fn cas_two_successors() {
    let (mut store, h1) = setup(&["a", "b"]);
    let r1 = roster(&store);
    let c2 = candidate(2, Some(h1.id()), r1);
    let c3 = candidate(3, Some(h1.id()), r1);
    let p2 = prepare_promotion(
        &store,
        &scope(),
        c2,
        Some(h1.id()),
        r1,
        &[pass("a", c2), pass("b", c2)],
    )
    .expect("prepared");
    let p3 = prepare_promotion(
        &store,
        &scope(),
        c3,
        Some(h1.id()),
        r1,
        &[pass("a", c3), pass("b", c3)],
    )
    .expect("prepared");

    let won = commit_promotion(&mut store, &p2, key("t1/p2")).expect("first commit wins");
    assert_eq!(won.head, c2.id());
    assert_eq!(won.predecessor, Some(h1.id()));
    assert_eq!(won.roster, r1);
    let after = view(&store);

    let lost = commit_promotion(&mut store, &p3, key("t1/p3"));
    assert_eq!(lost, Err(stale_at(&store)));
    assert_eq!(
        lost,
        Err(ReleaseFault::Cell(CellFault::StaleExpected {
            current: after.cell_commit
        }))
    );
    assert_eq!(view(&store), after, "the winning head H2 is unchanged");
    assert_eq!(view(&store).state.head, Some(c2.id()));
    eprintln!("cas_two_successors: H2 committed, loser stale at H2's commit");
}

/// Test 2: a promotion prepared at roster R1 does not commit after R2 (a new reader) is committed.
#[test]
fn cas_superseded_roster() {
    let (mut store, h1) = setup(&["a"]);
    let r1 = roster(&store);
    let c2 = candidate(2, Some(h1.id()), r1);
    let p = prepare_promotion(&store, &scope(), c2, Some(h1.id()), r1, &[pass("a", c2)])
        .expect("complete at R1");

    let r2 = enroll_reader(
        &mut store,
        &scope(),
        &pass("b", h1),
        Some(h1.id()),
        r1,
        key("t2/b"),
    )
    .expect("b enrols against H1");
    assert_ne!(r2.roster, r1);

    let out = commit_promotion(&mut store, &p, key("t2/p"));
    assert_eq!(
        out,
        Err(stale_at(&store)),
        "a new reader must not be skipped"
    );
    assert_eq!(view(&store).state.head, Some(h1.id()));

    assert_eq!(
        prepare_promotion(
            &store,
            &scope(),
            c2,
            Some(h1.id()),
            r2.roster,
            &[pass("a", c2), pass("b", c2)]
        ),
        Err(ReleaseFault::ManifestCoordinates),
        "even complete receipts cannot change the roster in a checked manifest"
    );
    let refreshed = candidate(2, Some(h1.id()), r2.roster);
    assert_ne!(c2.id(), refreshed.id());
    let c2 = refreshed;
    assert_eq!(
        prepare_promotion(
            &store,
            &scope(),
            c2,
            Some(h1.id()),
            r2.roster,
            &[pass("a", c2)]
        ),
        Err(ReleaseFault::ReaderUnavailable { reader: h("b") })
    );
    let ok = advance_head(
        &mut store,
        &scope(),
        c2,
        Some(h1.id()),
        r2.roster,
        &[pass("a", c2), pass("b", c2)],
        key("t2/p-refreshed"),
    )
    .expect("refreshed against R2");
    assert_eq!(ok.roster, r2.roster);
    eprintln!("cas_superseded_roster: R1 promotion stale after R2; refreshed promotion commits");
}

/// Test 3: an exact retry returns the original result after a later advance; the same key with a
/// different proposal is `KeyConflict`.
#[test]
fn cas_exact_retry() {
    let (mut store, h1) = setup(&["a"]);
    let r = roster(&store);
    let c2 = candidate(2, Some(h1.id()), r);
    let c3 = candidate(3, Some(c2.id()), r);
    let c4 = candidate(4, Some(c3.id()), r);
    let before = view(&store);
    assert_eq!(
        advance_head(
            &mut store,
            &scope(),
            c3,
            Some(h1.id()),
            r,
            &[pass("a", c3)],
            key("t3/skipped")
        ),
        Err(ReleaseFault::ManifestCoordinates),
        "a release pinned to H2 must not skip H2"
    );
    assert_eq!(view(&store), before);
    let k = key("t3/k");
    let first = advance_head(
        &mut store,
        &scope(),
        c2,
        Some(h1.id()),
        r,
        &[pass("a", c2)],
        k,
    )
    .expect("commit");
    advance_head(
        &mut store,
        &scope(),
        c3,
        Some(c2.id()),
        r,
        &[pass("a", c3)],
        key("t3/later"),
    )
    .expect("later advance");
    let at_h3 = view(&store);

    let again = advance_head(
        &mut store,
        &scope(),
        c2,
        Some(h1.id()),
        r,
        &[pass("a", c2)],
        k,
    );
    assert_eq!(again, Ok(first), "the original result, not a second commit");
    assert_eq!(view(&store), at_h3);

    let other = advance_head(
        &mut store,
        &scope(),
        c4,
        Some(c3.id()),
        r,
        &[pass("a", c4)],
        k,
    );
    assert_eq!(other, Err(ReleaseFault::Cell(CellFault::KeyConflict)));
    let enrol = enroll_reader(&mut store, &scope(), &pass("z", c3), Some(c3.id()), r, k);
    assert_eq!(enrol, Err(ReleaseFault::Cell(CellFault::KeyConflict)));
    assert_eq!(view(&store), at_h3);
    eprintln!(
        "cas_exact_retry: retry returned seq {}; reuse refused",
        first.seq
    );
}

#[test]
fn exact_retry_binds_the_entire_reader_run() {
    let (mut store, h1) = setup(&[]);
    let r0 = roster(&store);
    let original = pass("a", h1);
    let enrol = |store: &mut MemoryStore, run: &ReaderRunRef| {
        enroll_reader(
            store,
            &scope(),
            run,
            Some(h1.id()),
            r0,
            key("binding/enrol"),
        )
    };
    let enrolled = enrol(&mut store, &original).unwrap();
    let mut changed = original.clone();
    changed.candidate = CandidateRef::Interpretation(h("other"));
    assert_eq!(
        enrol(&mut store, &changed),
        Err(ReleaseFault::Cell(CellFault::KeyConflict))
    );
    assert_eq!(enrol(&mut store, &original), Ok(enrolled));

    let c2 = candidate(2, Some(h1.id()), enrolled.roster);
    let accepted = pass("a", c2);
    let offer = |store: &mut MemoryStore, run: &ReaderRunRef| {
        advance_head(
            store,
            &scope(),
            c2,
            Some(h1.id()),
            enrolled.roster,
            std::slice::from_ref(run),
            key("binding/promote"),
        )
    };
    let first = offer(&mut store, &accepted).unwrap();
    let after = view(&store);
    let mut failed = accepted.clone();
    failed.outcome = ReaderOutcome::Fail { diff: h("diff") };
    let mut fixture = accepted.clone();
    fixture.fixture = h("other fixture");
    let mut narrower = accepted.clone();
    narrower.applicability.sources.clear();
    let mut newer = accepted.clone();
    newer.version = CodeVersion(h("v2"));
    for altered in [failed, fixture, narrower, newer] {
        assert_eq!(altered.receipt, accepted.receipt);
        assert_eq!(
            offer(&mut store, &altered),
            Err(ReleaseFault::Cell(CellFault::KeyConflict))
        );
    }
    assert_eq!(offer(&mut store, &accepted), Ok(first));
    assert_eq!(view(&store), after);
    eprintln!(
        "same locator, altered candidate, outcome, fixture, scope or version rejected before replay"
    );
}

/// Test 4: a reader that tested H1 cannot enrol once H2 is committed; it re-tests against H2.
#[test]
fn cas_enrollment_checks_head() {
    let (mut store, h1) = setup(&["a"]);
    let r = roster(&store);
    let tested_h1 = pass("c", h1);
    let c2 = candidate(2, Some(h1.id()), r);
    advance_head(
        &mut store,
        &scope(),
        c2,
        Some(h1.id()),
        r,
        &[pass("a", c2)],
        key("t4/h2"),
    )
    .expect("H2");

    let out = enroll_reader(
        &mut store,
        &scope(),
        &tested_h1,
        Some(h1.id()),
        r,
        key("t4/c-old"),
    );
    assert_eq!(out, Err(stale_at(&store)));
    assert_eq!(roster(&store), r, "roster unchanged");

    let wrong = enroll_reader(
        &mut store,
        &scope(),
        &tested_h1,
        Some(c2.id()),
        r,
        key("t4/c-claim"),
    );
    assert_eq!(
        wrong,
        Err(ReleaseFault::ReceiptUnbound {
            reader: h("c"),
            why: Unbound::Candidate
        }),
        "a run against H1 does not certify H2"
    );
    let ok = enroll_reader(
        &mut store,
        &scope(),
        &pass("c", c2),
        Some(c2.id()),
        r,
        key("t4/c-new"),
    )
    .expect("re-tested against H2");
    assert_eq!(ok.head, Some(c2.id()));
    assert!(view(&store).state.roster.readers().contains_key(&h("c")));
    eprintln!("cas_enrollment_checks_head: stale enrolment refused; re-test enrols");
}

/// Test 5: receipts bind to the candidate, the enrolled reader and its enrolled version.
#[test]
fn cas_receipts_bound() {
    let (mut store, h1) = setup(&["a"]);
    let r = roster(&store);
    let c1 = candidate(5, Some(h1.id()), r);
    let c2 = candidate(6, Some(h1.id()), r);
    let before = view(&store);
    let offer = |store: &mut MemoryStore, receipt: ReaderRunRef, k: &str| {
        advance_head(store, &scope(), c2, Some(h1.id()), r, &[receipt], key(k))
    };
    assert_eq!(
        offer(&mut store, pass("a", c1), "t5/c1"),
        Err(ReleaseFault::ReceiptUnbound {
            reader: h("a"),
            why: Unbound::Candidate
        })
    );
    assert_eq!(
        offer(&mut store, run("a", "v2", c2, ReaderOutcome::Pass), "t5/v2"),
        Err(ReleaseFault::ReceiptUnbound {
            reader: h("a"),
            why: Unbound::Version
        })
    );
    assert_eq!(
        offer(&mut store, pass("stranger", c2), "t5/stranger"),
        Err(ReleaseFault::ReceiptUnbound {
            reader: h("stranger"),
            why: Unbound::NotEnrolled
        })
    );
    let failed = run("a", "v1", c2, ReaderOutcome::Fail { diff: h("diff") });
    assert_eq!(
        offer(&mut store, failed, "t5/fail"),
        Err(ReleaseFault::ReaderNotPassed { reader: h("a") })
    );
    assert_eq!(view(&store), before, "nothing committed");
    offer(&mut store, pass("a", c2), "t5/ok").expect("the bound receipt commits");
    eprintln!("cas_receipts_bound: candidate, version, enrolment and outcome all bind");
}

/// Test 6: with one of three enrolled readers unavailable the default stays at H1.
#[test]
fn cas_reader_unavailable_pins() {
    let (mut store, h1) = setup(&["a", "b", "c"]);
    let r = roster(&store);
    let c2 = candidate(2, Some(h1.id()), r);
    let out = advance_head(
        &mut store,
        &scope(),
        c2,
        Some(h1.id()),
        r,
        &[pass("a", c2), pass("c", c2)],
        key("t6"),
    );
    assert_eq!(out, Err(ReleaseFault::ReaderUnavailable { reader: h("b") }));
    assert_eq!(view(&store).state.head, Some(h1.id()));
    eprintln!("cas_reader_unavailable_pins: default pinned at H1");
}

/// Test 7: a crash at each PO-RT-2 point; reopen shows H1 or H2 with its state readable, and the
/// retry returns the committed result.
#[test]
fn cas_crash_points() {
    let mut results = Vec::new();
    for point in CrashPoint::ALL {
        let (mut store, h1) = setup(&["a"]);
        let r = roster(&store);
        let c2 = candidate(2, Some(h1.id()), r);
        let before = view(&store);
        let k = key("t7/k");
        store.set_crash_plan(CrashPlan::at(point, 1, 0x2505));
        let out = advance_head(
            &mut store,
            &scope(),
            c2,
            Some(h1.id()),
            r,
            &[pass("a", c2)],
            k,
        );
        assert!(out.is_err(), "{point:?}: a crash is reported");
        assert_eq!(store.crashed_at(), Some(point));

        let mut reopened = store.reopen();
        let seen = read_head(&reopened, &scope()).expect("head readable after reopen");
        let expect_head = if point == CrashPoint::Acknowledgement {
            Some(c2.id())
        } else {
            Some(h1.id())
        };
        assert_eq!(seen.state.head, expect_head, "{point:?}");
        assert!(seen.state.head == Some(h1.id()) || seen.state.head == Some(c2.id()));
        let cell = scope().cell();
        let prefix = reopened
            .resolve(cell, AnchorRef::from_digest(seen.cell_commit.digest()))
            .expect("head resolves");
        for blob in prefix.reachable_blobs() {
            assert!(reopened.read(&blob).is_some(), "{point:?}: {blob} durable");
        }

        let retry = advance_head(
            &mut reopened,
            &scope(),
            c2,
            Some(h1.id()),
            r,
            &[pass("a", c2)],
            k,
        )
        .expect("retry");
        assert_eq!(retry.head, c2.id());
        assert_eq!(retry.predecessor, Some(h1.id()));
        assert_eq!(retry.seq, before.state.seq + 1);
        assert_eq!(view(&reopened).state.head, Some(c2.id()));
        let again = advance_head(
            &mut reopened,
            &scope(),
            c2,
            Some(h1.id()),
            r,
            &[pass("a", c2)],
            k,
        );
        assert_eq!(
            again,
            Ok(retry),
            "{point:?}: second retry is the same result"
        );
        eprintln!(
            "cas_crash_points: {} -> reopen {:?}",
            point.as_str(),
            seen.state.seq
        );
        results.push(retry);
    }
    assert!(results.windows(2).all(|w| w[0] == w[1]));
}

/// The admissions, published in their own cell before any release transition.
fn publish_admissions(store: &mut MemoryStore, adms: &[AdmissionReceipt]) -> CellId {
    let cell = CellId::from_digest(h("admissions"));
    let mut batch = CanonicalBatch::new(adms.iter().map(|a| a.id().0).collect());
    for a in adms {
        let bytes = a.canonical_bytes();
        assert_eq!(Digest::hash(&bytes), a.id().0);
        let res = store
            .reserve(cell, vec![BlobRef::for_bytes(&bytes)])
            .unwrap();
        let staged = store.install(&res, &bytes).unwrap();
        store.persist(&staged).unwrap();
        batch = batch.with_staged(staged);
    }
    let (mut w, _) = store.acquire(cell).unwrap();
    w.commit(CellWrite {
        expected: store.head(cell),
        proposal: batch,
        key: key("t8/admissions"),
    })
    .unwrap();
    cell
}

fn admission_bytes(store: &MemoryStore, cell: CellId) -> Vec<Vec<u8>> {
    let head = store.head(cell);
    let prefix = store
        .resolve(cell, AnchorRef::from_digest(head.digest()))
        .unwrap();
    prefix
        .reachable_blobs()
        .iter()
        .map(|b| store.read(b).unwrap())
        .collect()
}

#[test]
fn historical_reader_pins_one_release_and_its_roster() {
    let (mut store, h1) = setup(&["a"]);
    let s = scope();
    let before = view(&store);
    let h2 = candidate(2, Some(h1.id()), before.state.roster.version());
    advance_head(
        &mut store,
        &s,
        h2,
        Some(h1.id()),
        before.state.roster.version(),
        &[pass("a", h2)],
        key("history/h2"),
    )
    .unwrap();
    let after = view(&store);
    enroll_reader(
        &mut store,
        &s,
        &pass("b", h2),
        Some(h2.id()),
        after.state.roster.version(),
        key("history/enroll/b"),
    )
    .unwrap();
    let latest = view(&store);
    assert_eq!(latest.state.head, after.state.head);
    assert_ne!(latest.state.roster, after.state.roster);
    let reopened = store.reopen();
    let reader: &dyn CellRead = &reopened;
    let foreign = DefaultScope("other/default".into());
    assert_eq!(
        read_head_at(reader, &foreign, after.cell_commit),
        Err(ReleaseFault::CorruptState {
            cell: foreign.cell()
        })
    );
    assert_eq!(read_head_at(reader, &s, before.cell_commit), Ok(before));
    assert_eq!(read_head_at(reader, &s, after.cell_commit), Ok(after));
    assert_eq!(read_head(reader, &s), Ok(latest));
    eprintln!(
        "historical_reader: H1/a, H2/a and H2/a+b survived reopen, cross-scope anchor refused"
    );
}

/// Test 8: after every case the prior admission receipts and their bytes are identical, and the
/// head cell's earlier states are never rewritten.
#[test]
fn admissions_immutable() {
    let adms: Vec<AdmissionReceipt> = (0..6).map(admission).collect();
    let ids: Vec<AdmissionId> = adms.iter().map(AdmissionReceipt::id).collect();
    let mut store = MemoryStore::new();
    let adm_cell = publish_admissions(&mut store, &adms);
    let adm_head = store.head(adm_cell);
    let adm_bytes = admission_bytes(&store, adm_cell);
    assert_eq!(adm_bytes.len(), 6);

    let s = scope();
    let h1 = release_set(&adms[0], &adms[1], None, Roster::default().version());
    let mut history: Vec<(AnchorRef, Vec<Vec<u8>>)> = Vec::new();
    let check = |store: &MemoryStore, history: &mut Vec<(AnchorRef, Vec<Vec<u8>>)>, step: &str| {
        assert_eq!(store.head(adm_cell), adm_head, "{step}: admissions cell");
        assert_eq!(
            admission_bytes(store, adm_cell),
            adm_bytes,
            "{step}: admission bytes"
        );
        let now: Vec<AdmissionId> = adms.iter().map(AdmissionReceipt::id).collect();
        assert_eq!(now, ids, "{step}: admission ids");
        for (anchor, bytes) in history.iter() {
            let prefix = store
                .resolve(s.cell(), *anchor)
                .expect("earlier anchor resolves");
            let got: Vec<Vec<u8>> = prefix
                .commits
                .iter()
                .flat_map(|c| c.object_roots.iter())
                .map(|r| store.read(&BlobRef::from_content_hash(*r)).unwrap())
                .collect();
            assert_eq!(&got, bytes, "{step}: earlier head state rewritten");
        }
        let head = store.head(s.cell());
        if let Some(prefix) = store.resolve(s.cell(), AnchorRef::from_digest(head.digest())) {
            let bytes = prefix
                .commits
                .iter()
                .flat_map(|c| c.object_roots.iter())
                .map(|r| store.read(&BlobRef::from_content_hash(*r)).unwrap())
                .collect();
            history.push((AnchorRef::from_digest(head.digest()), bytes));
        }
        eprintln!("admissions_immutable: {step} ok");
    };

    let r0 = Roster::default().version();
    advance_head(&mut store, &s, h1, None, r0, &[], key("t8/h1")).unwrap();
    check(&store, &mut history, "first head");
    let ra = enroll_reader(
        &mut store,
        &s,
        &pass("a", h1),
        Some(h1.id()),
        r0,
        key("t8/a"),
    )
    .unwrap()
    .roster;
    check(&store, &mut history, "enrol a");
    let h2 = release_set(&adms[2], &adms[3], Some(h1.id()), ra);
    let h3 = release_set(&adms[4], &adms[5], Some(h2.id()), ra);
    let rival = release_set(&adms[4], &adms[5], Some(h1.id()), ra);
    let racer =
        prepare_promotion(&store, &s, rival, Some(h1.id()), ra, &[pass("a", rival)]).unwrap();
    advance_head(
        &mut store,
        &s,
        h2,
        Some(h1.id()),
        ra,
        &[pass("a", h2)],
        key("t8/h2"),
    )
    .unwrap();
    check(&store, &mut history, "advance H2");
    assert!(commit_promotion(&mut store, &racer, key("t8/racer")).is_err());
    check(&store, &mut history, "racing successor");
    let _ = advance_head(
        &mut store,
        &s,
        h3,
        Some(h2.id()),
        ra,
        &[pass("b", h3)],
        key("t8/x"),
    );
    check(&store, &mut history, "unbound receipt");
    let _ = advance_head(
        &mut store,
        &s,
        h3,
        Some(h2.id()),
        ra,
        &[pass("a", h3)],
        key("t8/h2"),
    );
    check(&store, &mut history, "key conflict");
    store.set_crash_plan(CrashPlan::at(CrashPoint::Acknowledgement, 1, 8));
    let _ = advance_head(
        &mut store,
        &s,
        h3,
        Some(h2.id()),
        ra,
        &[pass("a", h3)],
        key("t8/h3"),
    );
    let mut store = store.reopen();
    check(&store, &mut history, "crash at acknowledgement");
    advance_head(
        &mut store,
        &s,
        h3,
        Some(h2.id()),
        ra,
        &[pass("a", h3)],
        key("t8/h3"),
    )
    .unwrap();
    check(&store, &mut history, "retry");
    assert_eq!(view(&store).state.head, Some(h3.id()));
}
