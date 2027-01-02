//! BD-0036 scope 1: `LedgerStore` admits claims atomically under A3's lint,
//! chains `TwinVersion`, and serves the twin-record read path.

use std::collections::BTreeMap;

#[path = "ledger/checked.rs"]
mod checked;
#[path = "ledger/m0.rs"]
mod m0;

use frr_claim::{
    Additivity, AggregateRef, AsOf, ClaimValue, EvidenceClass, EvidenceColour, IdentificationRef,
    InformationCut, KnowledgeState, MeasureRef, PeriodRef, PopulationRef, Provenance, ReadSetRef,
    RecipeRef, SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId, Taint},
    time::{AvailabilityWitnessRef, UtcMillis, witness::RecordStamp},
};
use frr_net::{
    ledger::{AdmitFault, LedgerStore, ReadFault},
    schema::{
        Admissibility, AnchorId, AttrKey, FirstKnown, InstrumentRef, Ledger, NetClaim,
        NetClaimSpec, NetTime, NetValue, ReleaseId, Subject, TwinVersion, ValidBasis, ValidSpan,
    },
    valid_time::{Endpoint, Evidence, ValidFault},
};

/// 2026-01-01 00:00 UTC.
const T0: i64 = 1_767_225_600_000;
const DAY: i64 = 86_400_000;

fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}

fn id(tag: u8) -> ClaimId {
    ClaimId::from_digest(hash(&[b'c', tag]))
}

fn open_span() -> ValidSpan {
    ValidSpan {
        window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
        start_basis: ValidBasis::Unknown,
        end_basis: ValidBasis::Unknown,
    }
}

fn release(tag: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new("SRC-NA-003").unwrap(),
        snapshot: SnapshotId(Sha256(*hash(&[b'r', tag]).as_bytes())),
        published: None,
        data_edit: None,
    }
}

/// A claim on anchor `anchor`, first known `known_day` days after `T0`.
fn claim(tag: u8, anchor: u128, attr: &str, known_day: i64) -> NetClaim {
    let known = UtcMillis::new(T0 + known_day * DAY);
    NetClaim::from_computed(NetClaimSpec {
        id: id(tag),
        subject: Subject::Anchor(AnchorId::new(anchor)),
        attr: AttrKey::new(attr).unwrap(),
        value: ClaimValue::Exact(NetValue::Mm(1_000 + u64::from(tag))),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(hash(b"na-network"))),
            PeriodRef::from_digest(hash(b"period-2026")),
            PopulationRef::from_digest(hash(b"pop-na")),
        ),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(hash(b"length-mm")),
        },
        evidence: EvidenceClass::Reported,
        color: EvidenceColour::Estimated,
        state: KnowledgeState::Identified(IdentificationRef::from_digest(hash(b"id-1"))),
        taint: Taint::default(),
        admissibility: Admissibility::Admitted(LicenceLane::Open),
        time: NetTime {
            valid: open_span(),
            first_known: FirstKnown {
                last_without: None,
                first_with: release(tag),
                retrieved_at: known,
                reconstructed: false,
            },
            published: None,
            recorded: RecordStamp::new_checked(known, AnchorRef::from_digest(hash(&[b'a', tag]))),
        },
        provenance: Provenance::new(
            vec![],
            vec![],
            Some(RecipeRef::from_digest(hash(&[b'p', tag]))),
            EvidenceCutId::from_digest(hash(b"cut-1")),
            ReadSetRef::from_digest(hash(b"used-1")),
            ReadSetRef::from_digest(hash(b"access-1")),
            vec![],
        ),
        supersedes: None,
    })
}

fn superseding(mut claim: NetClaim, prior: &NetClaim) -> NetClaim {
    claim.supersedes = Some(prior.id);
    claim
}

/// The root the module documents: tag, previous root, then each claim's
/// canonical digest in batch order.
fn chained(previous: ContentHash, batch: &[&NetClaim]) -> ContentHash {
    let mut bytes = b"frr.net.twin_version.v1\0".to_vec();
    bytes.extend_from_slice(previous.as_bytes());
    for claim in batch {
        bytes.extend_from_slice(hash(&claim.canonical_bytes()).as_bytes());
    }
    hash(&bytes)
}

fn twin_record(cutoff_day: i64) -> AsOf {
    AsOf::new(
        AnchorRef::from_digest(hash(b"live-anchor")),
        UtcMillis::new(T0 + cutoff_day * DAY),
        InformationCut::TwinRecord,
        None,
    )
}

#[test]
fn admit_chains_twin_version() {
    let (instruments, lags) = (BTreeMap::new(), BTreeMap::new());
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let genesis = hash(b"ledger-genesis");
    let a = claim(1, 7, "track_count", 0);
    let b = claim(2, 7, "track_count", 0);
    let mut ledger = Ledger::empty(genesis);
    let v1 = ledger.admit(vec![a.clone(), b.clone()], evidence).unwrap();
    eprintln!("v1 = {v1:?}");
    assert_eq!(
        v1,
        TwinVersion {
            seq: 1,
            root: chained(genesis, &[&a, &b]),
        }
    );
    assert_eq!(ledger.version(), v1);
    assert_eq!(ledger.claims_map().get(&a.id), Some(&a));
    assert_eq!(ledger.claims_map().get(&b.id), Some(&b));

    let c = superseding(claim(3, 7, "track_count", 1), &a);
    let v2 = ledger.admit(vec![c.clone()], evidence).unwrap();
    eprintln!("v2 = {v2:?}");
    assert_eq!(
        v2,
        TwinVersion {
            seq: 2,
            root: chained(v1.root, &[&c]),
        }
    );
    assert_eq!(ledger.claims_map().len(), 3);

    // Identical batches on identical ledgers agree; batch order is part of
    // the root.
    let mut again = Ledger::empty(genesis);
    let mut reversed = Ledger::empty(genesis);
    assert_eq!(
        again.admit(vec![a.clone(), b.clone()], evidence).unwrap(),
        v1
    );
    let flipped = reversed.admit(vec![b, a], evidence).unwrap();
    eprintln!("reversed batch = {flipped:?}");
    assert_eq!(flipped.seq, 1);
    assert_ne!(flipped.root, v1.root);
}

#[test]
fn checked_import_exhausted_version_cannot_wrap_or_change_the_head() {
    let mut ledger = Ledger::empty(hash(b"full ledger"));
    ledger.set_version(TwinVersion {
        seq: u64::MAX,
        ..ledger.version()
    });
    let before = ledger.canonical_bytes();
    let evidence = Evidence {
        instruments: &BTreeMap::new(),
        lags: &BTreeMap::new(),
    };
    assert_eq!(
        ledger.admit(vec![claim(1, 7, "track_count", 0)], evidence),
        Err(AdmitFault::VersionExhausted),
        "the last representable TwinVersion must not wrap"
    );
    assert_eq!(ledger.canonical_bytes(), before);
    eprintln!("exhausted sequence refused atomically, without creating a claim or a new root");
}

#[test]
fn refused_batches_leave_the_ledger_unchanged() {
    let (instruments, lags) = (BTreeMap::new(), BTreeMap::new());
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let a = claim(1, 7, "track_count", 0);
    let b = claim(2, 7, "track_count", 0);
    let mut ledger = Ledger::empty(hash(b"ledger-genesis"));
    ledger.admit(vec![a.clone()], evidence).unwrap();
    let before = ledger.clone();

    let mut orphan = claim(3, 7, "track_count", 0);
    orphan.supersedes = Some(id(99));
    let later = superseding(claim(4, 7, "track_count", 0), &b);
    // An Instrument basis that the evidence does not hold.
    let mut uninstrumented = claim(5, 7, "track_count", 0);
    uninstrumented.time.valid = ValidSpan {
        window: ValidWindow::new(TimeBound::Exact(UtcMillis::new(T0)), TimeBound::Open).unwrap(),
        start_basis: ValidBasis::Instrument(InstrumentRef::new(hash(b"no-such-instrument"))),
        end_basis: ValidBasis::Unknown,
    };
    // An Unknown end basis that still claims a bound.
    let mut overclaimed = claim(6, 7, "track_count", 0);
    overclaimed.time.valid = ValidSpan {
        window: ValidWindow::new(TimeBound::Open, TimeBound::NotAfter(UtcMillis::new(T0))).unwrap(),
        start_basis: ValidBasis::Unknown,
        end_basis: ValidBasis::Unknown,
    };

    let cases: [(&str, Vec<NetClaim>, AdmitFault); 7] = [
        ("empty batch", vec![], AdmitFault::Empty),
        (
            "id already held",
            vec![a.clone()],
            AdmitFault::Duplicate(a.id),
        ),
        (
            "id repeated in batch",
            vec![b.clone(), b.clone()],
            AdmitFault::Duplicate(b.id),
        ),
        (
            "supersedes an unknown claim",
            vec![b.clone(), orphan.clone()],
            AdmitFault::Orphan {
                claim: orphan.id,
                supersedes: id(99),
            },
        ),
        (
            "supersedes a later batch entry",
            vec![later.clone(), b.clone()],
            AdmitFault::Orphan {
                claim: later.id,
                supersedes: b.id,
            },
        ),
        (
            "unresolved instrument",
            vec![b.clone(), uninstrumented.clone()],
            AdmitFault::ValidTime {
                claim: uninstrumented.id,
                fault: ValidFault::Instrument(Endpoint::Start),
            },
        ),
        (
            "unknown basis with a bound",
            vec![b.clone(), overclaimed.clone()],
            AdmitFault::ValidTime {
                claim: overclaimed.id,
                fault: ValidFault::Unknown(Endpoint::End),
            },
        ),
    ];
    for (name, batch, want) in cases {
        let got = ledger.admit(batch, evidence);
        eprintln!("{name}: {got:?}");
        assert_eq!(got, Err(want), "{name}");
        assert_eq!(ledger, before, "{name}: a refused batch changed the ledger");
    }

    // The same pair in dependency order commits.
    let v = ledger.admit(vec![b, later], evidence).unwrap();
    assert_eq!(v.seq, 2);
    assert_eq!(ledger.claims_map().len(), 3);
}

#[test]
fn ineligible_claims_and_their_copies_cannot_retire_the_record() {
    let (instruments, lags) = (BTreeMap::new(), BTreeMap::new());
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let a = claim(1, 7, "track_count", 0);
    let mut simulated = superseding(claim(2, 7, "track_count", 2), &a);
    simulated.evidence = EvidenceClass::Synthetic;
    let mut held = superseding(claim(3, 7, "track_count", 3), &a);
    held.admissibility = Admissibility::Quarantined {
        reason: "pending review".into(),
    };
    let mut rejected = superseding(claim(4, 7, "track_count", 4), &a);
    rejected.admissibility = Admissibility::Rejected {
        reason: "wrong source".into(),
    };
    let copy = |tag, parent| {
        let mut c = superseding(claim(tag, 7, "track_count", i64::from(tag)), &a);
        c.evidence = EvidenceClass::Derived;
        c.provenance = Provenance::new(
            vec![parent],
            vec![],
            None,
            EvidenceCutId::from_digest(hash(b"cut-1")),
            ReadSetRef::from_digest(hash(b"used-1")),
            ReadSetRef::from_digest(hash(b"access-1")),
            vec![],
        );
        c
    };
    let mut book = Ledger::empty(hash(b"ledger-genesis"));
    book.admit(
        vec![
            a.clone(),
            simulated,
            held,
            rejected,
            copy(5, id(2)),
            copy(6, id(5)),
            copy(7, id(3)),
            copy(8, id(4)),
        ],
        evidence,
    )
    .unwrap();
    assert_eq!(book.claims_map().len(), 8);
    for day in 0..=9 {
        assert_eq!(
            book.claims(&a.subject, &a.attr, &twin_record(day)).unwrap(),
            vec![&a]
        );
    }
    let replacement = superseding(claim(10, 7, "track_count", 10), &a);
    book.admit(vec![replacement.clone()], evidence).unwrap();
    assert_eq!(book.current(&twin_record(9)).unwrap(), vec![&a]);
    assert_eq!(book.current(&twin_record(10)).unwrap(), vec![&replacement]);
    eprintln!(
        "audit history preserved, synthetic and excluded ancestry cannot supersede a real observation"
    );
}

#[test]
fn claims_read_path_applies_cutoff_and_supersession() {
    let (instruments, lags) = (BTreeMap::new(), BTreeMap::new());
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let a = claim(1, 7, "track_count", 0);
    let other_attr = claim(2, 7, "max_speed", 0);
    let other_subject = claim(3, 8, "track_count", 0);
    let c = superseding(claim(4, 7, "track_count", 10), &a);
    let f = claim(5, 7, "track_count", 20);
    let mut ledger = Ledger::empty(hash(b"ledger-genesis"));
    ledger
        .admit(vec![a.clone(), other_attr, other_subject], evidence)
        .unwrap();
    ledger.admit(vec![c.clone()], evidence).unwrap();
    ledger.admit(vec![f.clone()], evidence).unwrap();

    let subject = Subject::Anchor(AnchorId::new(7));
    let attr = AttrKey::new("track_count").unwrap();
    let ids = |cutoff_day: i64| -> Vec<ClaimId> {
        let got = ledger
            .claims(&subject, &attr, &twin_record(cutoff_day))
            .unwrap()
            .into_iter()
            .map(|claim| claim.id)
            .collect();
        eprintln!("cutoff day {cutoff_day}: {got:?}");
        got
    };
    let mut c_and_f = vec![c.id, f.id];
    c_and_f.sort();

    assert_eq!(
        ids(-1),
        Vec::<ClaimId>::new(),
        "nothing is known before the first record"
    );
    assert_eq!(ids(5), vec![a.id], "c is not yet known, so a stands");
    assert_eq!(ids(10), vec![c.id], "the cutoff is inclusive; c hides a");
    assert_eq!(ids(30), c_and_f, "id order, superseded a excluded");

    let hindcast = AsOf::new(
        AnchorRef::from_digest(hash(b"live-anchor")),
        UtcMillis::new(T0 + 30 * DAY),
        InformationCut::PublicHindcast {
            archive: AnchorRef::from_digest(hash(b"archive")),
            availability: AvailabilityWitnessRef::from_digest(hash(b"witness")),
        },
        None,
    );
    assert_eq!(
        ledger.claims(&subject, &attr, &hindcast),
        Err(ReadFault::InformationCut)
    );
}
