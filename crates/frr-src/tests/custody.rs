//! BD-0025.2 tests 1–10: custody, interpretation, admission, evidence-cut and admission-check types.

use std::collections::BTreeMap;
use std::num::NonZeroU64;

use frr_core::Blake3;
use frr_core::digest::{ContentHash, Digest};
use frr_core::ids::{AnchorRef, BeliefRev, PrincipalId, PrincipalKind, PrincipalRef};
use frr_core::key::SnapshotId;
use frr_core::lane::{LicenceLane, SrcId};
use frr_core::refusal::RefusalCode;
use frr_core::time::witness::RecordStamp;
use frr_core::time::{CivilDate, DeliveryCursor, UtcMillis};
use frr_src::SchemaVersion;
use frr_src::admission::*;
use frr_src::check::*;
use frr_src::custody::*;
use frr_src::cut::*;
use frr_src::parse::{ParseRefusal, Parser};
use frr_src::types::Role;
use frr_store::object::{BlobRef, BlobStore};

fn h(n: u8) -> ContentHash {
    Blake3::hash(&[n])
}

fn src() -> SrcId {
    SrcId::new("SRC-US-041").unwrap()
}

fn day(d: u8) -> CivilDate {
    CivilDate::new(2026, 12, d).unwrap()
}

fn manifest(retrieved_at: i64, bytes: &[u8]) -> AcquisitionManifest {
    AcquisitionManifest {
        source: src(),
        entry_version: 1,
        schema: SchemaVersion {
            source: src(),
            major: 1,
            minor: 0,
        },
        retrieved_at: UtcMillis::new(retrieved_at),
        retrieval: Retrieval::Automated {
            client: "frr-fetch/0.1".into(),
            http_status: Some(200),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::ArcGisEditDate(UtcMillis::new(1_000)),
        published: Some(day(1)),
        data_period: DataPeriod {
            from: day(1),
            to: day(2),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    }
}

const BYTES: &[u8] = b"line_id,miles\nL1,12\nL2,7\n";
const TEN: i64 = 1_796_464_800_000;
const ELEVEN: i64 = TEN + 3_600_000;

/// Test 1: identical bytes retrieved at 10:00 and 11:00 give two SnapshotIds and one blob hash;
/// changing `lane` or `retrieval` alone also changes the ID.
#[test]
fn snapshotid_binds_retrieval() {
    let a = Snapshot::seal(manifest(TEN, BYTES));
    let b = Snapshot::seal(manifest(ELEVEN, BYTES));
    assert_ne!(a.id(), b.id());
    assert_eq!(a.manifest().raw, b.manifest().raw, "one blob hash");
    let mut lane = manifest(TEN, BYTES);
    lane.lane = LicenceLane::ShareAlike;
    assert_ne!(Snapshot::seal(lane).id(), a.id());
    let mut how = manifest(TEN, BYTES);
    how.retrieval = Retrieval::Archive {
        origin: "web.archive.org".into(),
    };
    assert_ne!(Snapshot::seal(how).id(), a.id());
    assert_eq!(
        Snapshot::seal(manifest(TEN, BYTES)).id(),
        a.id(),
        "deterministic"
    );
    assert!(a.verify());
}

fn rows(n: usize) -> Vec<(Vec<u8>, ContentHash)> {
    (0..n)
        .map(|i| {
            (
                format!("row-{i:05}").into_bytes(),
                Blake3::hash(format!("payload {i}").as_bytes()),
            )
        })
        .collect()
}

/// Test 2: 1,000 rows in two orders give one digest; one changed row hash changes it.
#[test]
fn table_digest_row_order() {
    let r = rows(1000);
    let mut shuffled = r.clone();
    let mut seed: u64 = 7;
    for i in (1..shuffled.len()).rev() {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let j = usize::try_from(seed >> 33).unwrap() % (i + 1);
        shuffled.swap(i, j);
    }
    assert_ne!(r, shuffled);
    assert_eq!(table_digest(&r), table_digest(&shuffled));
    let mut changed = r.clone();
    changed[500].1 = Blake3::hash(b"tampered");
    assert_ne!(table_digest(&r), table_digest(&changed));
}

struct MemBlobs(BTreeMap<BlobRef, Vec<u8>>);

impl BlobStore for MemBlobs {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.0.get(blob).cloned()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    id: String,
    miles: u32,
}

impl CanonicalRow for Line {
    fn key(&self) -> Vec<u8> {
        self.id.clone().into_bytes()
    }
    fn row_hash(&self) -> ContentHash {
        Blake3::hash(format!("{}|{}", self.id, self.miles).as_bytes())
    }
}

/// A CSV parser: a pure function of the snapshot's bytes.
struct Csv(u8);

impl Parser for Csv {
    type Row = Line;

    fn source(&self) -> SrcId {
        src()
    }

    fn version(&self) -> ParserVersion {
        ParserVersion(h(self.0))
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Line>, ParseRefusal> {
        let refuse = |row, detail: &str| ParseRefusal {
            code: RefusalCode::from_registered(201).unwrap(),
            row,
            detail: detail.into(),
        };
        let bytes = blobs
            .read(&snapshot.manifest().raw[0])
            .ok_or_else(|| refuse(None, "blob missing"))?;
        let text = String::from_utf8(bytes).map_err(|_| refuse(None, "not UTF-8"))?;
        let mut out = Vec::new();
        for (i, l) in text.lines().skip(1).enumerate() {
            let (id, miles) = l
                .split_once(',')
                .ok_or_else(|| refuse(Some(i as u64), "no comma"))?;
            out.push(Line {
                id: id.into(),
                miles: miles.parse().map_err(|_| refuse(Some(i as u64), "miles"))?,
            });
        }
        Ok(CanonicalTable::new(out))
    }
}

/// Test 3: a schema minor bump re-canonicalizes into a new Interpretation; the Snapshot record and
/// blob are byte-identical before and after.
#[test]
fn interpretation_on_reparse() {
    let snap = Snapshot::seal(manifest(TEN, BYTES));
    assert_eq!(Csv(1).source(), snap.manifest().source);
    let before = snap.clone();
    let blobs = MemBlobs(BTreeMap::from([(
        BlobRef::for_bytes(BYTES),
        BYTES.to_vec(),
    )]));
    let table = Csv(1).parse(&snap, &blobs).unwrap();
    let i1 = Interpretation {
        snapshot: snap.id(),
        parser: Csv(1).version(),
        schema: snap.manifest().schema.clone(),
        canonical: table.digest,
    };
    let mut minor = snap.manifest().schema.clone();
    minor.minor += 1;
    let table2 = Csv(2).parse(&snap, &blobs).unwrap();
    let i2 = Interpretation {
        snapshot: snap.id(),
        parser: Csv(2).version(),
        schema: minor,
        canonical: table2.digest,
    };
    assert_ne!(i1.id(), i2.id(), "a new interpretation");
    assert_eq!(
        table.digest, table2.digest,
        "same rows, same canonical digest"
    );
    assert_eq!(snap, before, "the snapshot record is untouched");
    assert!(snap.verify());
    assert_eq!(
        blobs.read(&snap.manifest().raw[0]).unwrap(),
        BYTES,
        "the blob is untouched"
    );
}

fn full_drift() -> DriftVerdict {
    let stat = DriftStat {
        value: DriftValue::Count(0),
        threshold: DriftValue::Count(1),
        reference: None,
    };
    DriftVerdict {
        checks: DriftKind::ALL
            .iter()
            .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
            .collect(),
        detectors: DetectorSetVersion(h(40)),
        semantic_mode: SemanticMonitorMode::Heuristic {
            sensitivity_label: "default".into(),
        },
    }
}

fn parts(origin: OriginBinding, interpretation: InterpretationId, uses: &[&str]) -> AdmissionParts {
    AdmissionParts {
        interpretation,
        drift: full_drift(),
        completeness: CompletenessVerdict {
            expected: ExtentDigest(h(41)),
            observed: ExtentDigest(h(41)),
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![],
        roster: ReaderRosterVersion(h(42)),
        read_policy: ReadPolicyRef(h(43)),
        anchor: RecordStamp::new_checked(UtcMillis::new(TEN), AnchorRef::from_digest(h(44))),
        origin,
        prev: None,
        uses: uses.iter().map(|u| (*u).to_owned()).collect(),
    }
}

/// Test 4: a Synthetic admission whose TableDigest equals a real capture's is refused by a real-default
/// head, a real Validate cut and Monitor resolution.
#[test]
fn synthetic_origin_refused() {
    let snap = Snapshot::seal(manifest(TEN, BYTES));
    let digest = table_digest(&rows(10));
    let interp = Interpretation {
        snapshot: snap.id(),
        parser: ParserVersion(h(1)),
        schema: snap.manifest().schema.clone(),
        canonical: digest,
    };
    let real = AdmissionReceipt::admit(parts(
        OriginBinding::Real { custody: snap.id() },
        interp.id(),
        &["validate"],
    ))
    .unwrap();
    let ns = SealedRunNamespace(h(50));
    let synthetic_origin = OriginBinding::Synthetic(SyntheticOrigin {
        world: h(51),
        renderer: RendererVersion(h(52)),
        run_namespace: ns,
    });
    let synthetic =
        AdmissionReceipt::admit(parts(synthetic_origin, interp.id(), &["validate"])).unwrap();
    for target in [
        ReadTarget::RealDefaultHead,
        ReadTarget::RealCut(Role::Validate),
        ReadTarget::RealMonitor,
    ] {
        assert_eq!(
            eligible(&synthetic, target),
            Err(EligibilityError::SyntheticOfferedAsReal {
                code: RefusalCode::from_registered(254)
            }),
            "{target:?}"
        );
        assert!(
            RefusalCode::from_registered(254).is_some(),
            "RC-254 is registered"
        );
        assert_eq!(eligible(&real, target), Ok(()), "{target:?}");
    }
    assert_eq!(eligible(&synthetic, ReadTarget::Synthetic(ns)), Ok(()));
    assert_eq!(
        eligible(&real, ReadTarget::Synthetic(ns)),
        Err(EligibilityError::WrongNamespace)
    );
}

/// Test 5: a verdict missing any one of the eight drift kinds fails admission.
#[test]
fn drift_verdict_all_kinds() {
    for k in DriftKind::ALL {
        let mut p = parts(
            OriginBinding::Real {
                custody: SnapshotId(frr_core::key::Sha256([1; 32])),
            },
            InterpretationId(h(2)),
            &[],
        );
        p.drift.checks.remove(&k);
        assert_eq!(
            AdmissionReceipt::admit(p).unwrap_err(),
            AdmissionError::DriftKindsMissing(vec![k]),
            "{k:?}"
        );
    }
    assert!(
        AdmissionReceipt::admit(parts(
            OriginBinding::Real {
                custody: SnapshotId(frr_core::key::Sha256([1; 32]))
            },
            InterpretationId(h(2)),
            &[]
        ))
        .is_ok()
    );
}

/// Test 6: 1/3 against 333,333/1,000,000 compares greater by cross-product; a crafted boundary pair that
/// f64 cannot separate still compares exactly (mutant `mut-drift-float`).
#[test]
fn drift_value_exact() {
    let nz = |n: u64| NonZeroU64::new(n).unwrap();
    let third = DriftValue::Ratio {
        numerator: 1,
        denominator: nz(3),
    };
    let thresh = DriftValue::Ratio {
        numerator: 333_333,
        denominator: nz(1_000_000),
    };
    assert!(third.exceeds(thresh));
    // (2^53 + 1) / 2^53 rounds to exactly 1.0 as f64, but exceeds 1.
    let boundary = DriftValue::EValue {
        numerator: (1u64 << 53) + 1,
        denominator: nz(1u64 << 53),
    };
    assert!(
        boundary.exceeds(DriftValue::Count(1)),
        "exact comparison sees the 2^-53 excess"
    );
    assert_eq!(
        DriftValue::Count(1).cmp_exact(DriftValue::Ratio {
            numerator: 2,
            denominator: nz(2)
        }),
        std::cmp::Ordering::Equal
    );
}

fn principal(n: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(n),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"registry"),
    }
}

/// Test 7: Cursor -> delivery present; Dated -> absent (and refused in a simulation cut); an in-place
/// rewrite of a relation is refused while a superseding relation is recorded.
#[test]
fn visibility_cursor_xor_dated() {
    let cursor = DeliveryCursor {
        principal: principal(1),
        generation: None,
        revision: BeliefRev(3),
    };
    assert_eq!(
        actor_delivery(&VisibilityBasis::Cursor(cursor), false),
        Ok(Some(cursor))
    );
    assert_eq!(
        actor_delivery(&VisibilityBasis::Dated(vec![]), false),
        Ok(None)
    );
    assert_eq!(
        actor_delivery(&VisibilityBasis::Dated(vec![]), true),
        Err(CutBasisError::DatedInSimulation)
    );
    let mut log = RelationLog::default();
    let r1 = VisibilityRelation {
        principal: principal(1),
        basis: VisibilityBasis::Cursor(cursor),
        grants: vec![h(60)],
        supersedes: None,
    };
    let h1 = log.record(r1.clone()).unwrap();
    let mut rewrite = r1.clone();
    rewrite.grants = vec![];
    assert_eq!(
        log.record(rewrite.clone()),
        Err(RelationError::RewriteRefused { current: h1 })
    );
    rewrite.supersedes = Some(h1);
    let h2 = log.record(rewrite).unwrap();
    assert_eq!(
        log.head(&principal(1)).unwrap().grants,
        Vec::<ContentHash>::new()
    );
    assert_eq!(
        log.get(&h1),
        Some(&r1),
        "the superseded relation stays readable"
    );
    assert_ne!(h1, h2);
}

/// Test 8: a catalog timestamp does not deserialize as availability evidence; each admitted kind
/// round-trips.
#[test]
fn availability_evidence_kinds() {
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    struct W {
        ev: AvailabilityEvidence,
    }
    assert!(toml::from_str::<W>("ev = { CatalogTimestamp = { at = 5 } }").is_err());
    assert!(toml::from_str::<W>("ev = { ReferencePeriod = { at = 5 } }").is_err());
    for ev in [
        AvailabilityEvidence::OwnRetrieval {
            retrieved_at: UtcMillis::new(TEN),
        },
        AvailabilityEvidence::ArchiveCapture {
            origin: "web.archive.org".into(),
            captured_at: UtcMillis::new(TEN),
        },
        AvailabilityEvidence::PublisherRelease {
            stamp: UtcMillis::new(TEN),
        },
    ] {
        let w = W { ev };
        let text = toml::to_string(&w).unwrap();
        assert_eq!(toml::from_str::<W>(&text).unwrap(), w, "{text}");
    }
}

/// Test 9: a read of `store/staging/`, or of a snapshot with no admission for the requested use, is
/// refused.
#[test]
fn staging_unreadable() {
    let snap = Snapshot::seal(manifest(TEN, BYTES));
    let interp = Interpretation {
        snapshot: snap.id(),
        parser: ParserVersion(h(1)),
        schema: snap.manifest().schema.clone(),
        canonical: table_digest(&rows(3)),
    };
    let mut gate = ReadGate::default();
    assert_eq!(
        gate.read("store/staging/acq-1/raw/x", snap.id(), "calibrate")
            .unwrap_err(),
        ReadRefusal::Staging
    );
    assert!(matches!(
        gate.read("store/open/raw/x", snap.id(), "calibrate"),
        Err(ReadRefusal::NoAdmission { .. })
    ));
    let adm = AdmissionReceipt::admit(parts(
        OriginBinding::Real { custody: snap.id() },
        interp.id(),
        &["calibrate"],
    ))
    .unwrap();
    gate.add(adm, interp);
    assert!(
        gate.read("store/open/raw/x", snap.id(), "calibrate")
            .is_ok()
    );
    assert!(
        matches!(
            gate.read("store/open/raw/x", snap.id(), "validate"),
            Err(ReadRefusal::NoAdmission { .. })
        ),
        "admitted for another use"
    );
    assert_eq!(
        gate.read("store/staging/acq-1/raw/x", snap.id(), "calibrate")
            .unwrap_err(),
        ReadRefusal::Staging,
        "staging stays unreadable"
    );
}

/// Test 10: frr-src depends on no runtime crate at all (asupersync is neither a dependency nor named in
/// any source file), and the fetcher contract compiles only under feature `fetch`. Stricter than the
/// bead's "no asupersync without --no-default-features": check-caps forbids a `Cx` in a pure crate even
/// behind a feature, so BD-0030's implementation binds the context type. (`frr-ingest` does not exist at
/// M0; its closure half applies when it lands.)
#[test]
fn fetch_feature_isolation() {
    let manifest = include_str!("../Cargo.toml");
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .split("\n[")
        .next()
        .unwrap();
    assert!(
        !deps.contains("asupersync"),
        "frr-src declares no runtime dependency"
    );
    let features = manifest
        .split("[features]")
        .nth(1)
        .unwrap()
        .split("\n[")
        .next()
        .unwrap();
    assert!(
        features.lines().any(|l| l.trim() == "default = []"),
        "fetch is not a default feature"
    );
    assert!(features.lines().any(|l| l.trim() == "fetch = []"));
    let lib = include_str!("../src/lib.rs");
    assert!(lib.contains("#[cfg(feature = \"fetch\")]\npub mod fetch;"));
    for (name, src) in [
        ("lib.rs", lib),
        ("custody.rs", include_str!("../src/custody.rs")),
        ("admission.rs", include_str!("../src/admission.rs")),
        ("cut.rs", include_str!("../src/cut.rs")),
        ("check.rs", include_str!("../src/check.rs")),
        ("parse.rs", include_str!("../src/parse.rs")),
        ("registry.rs", include_str!("../src/registry.rs")),
        ("types.rs", include_str!("../src/types.rs")),
        ("layout.rs", include_str!("../src/layout.rs")),
        ("fetch.rs", include_str!("../src/fetch.rs")),
    ] {
        let code: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.contains("asupersync"),
            "{name} names asupersync in code"
        );
    }
}

fn reader_run(interp: InterpretationId, outcome: ReaderOutcome) -> ReaderRunRef {
    ReaderRunRef {
        reader: h(60),
        version: CodeVersion(h(61)),
        applicability: ReaderScope {
            sources: vec!["src".into()],
            release_sets: vec![],
        },
        fixture: h(62),
        candidate: CandidateRef::Interpretation(interp.0),
        outcome,
        receipt: h(63),
    }
}

/// An admission's id binds every field: admissions that differ only in the anchor reference, a drift
/// check, the detector set, the semantic mode, completeness, a frozen-reader run, the roster, the read
/// policy, the origin, the predecessor or the uses never share an id (PeachOrchid's counterexamples
/// 1-4 at 3e92eab, Agent Mail 56377), and equal parts give equal ids.
#[test]
fn admission_id_binds_every_field() {
    let snap = Snapshot::seal(manifest(TEN, BYTES));
    let interp = Interpretation {
        snapshot: snap.id(),
        parser: ParserVersion(h(1)),
        schema: snap.manifest().schema.clone(),
        canonical: table_digest(&rows(3)),
    };
    let base = parts(
        OriginBinding::Real { custody: snap.id() },
        interp.id(),
        &["calibrate"],
    );
    let id = |p: AdmissionParts| AdmissionReceipt::admit(p).unwrap().id();
    assert_eq!(id(base.clone()), id(base.clone()), "equal parts, equal ids");

    type Edit = Box<dyn Fn(&mut AdmissionParts)>;
    let variants: Vec<(&str, Edit)> = vec![
        (
            "anchor reference",
            Box::new(|p| {
                p.anchor =
                    RecordStamp::new_checked(UtcMillis::new(TEN), AnchorRef::from_digest(h(45)));
            }),
        ),
        (
            "anchor time",
            Box::new(|p| {
                p.anchor =
                    RecordStamp::new_checked(UtcMillis::new(ELEVEN), AnchorRef::from_digest(h(44)));
            }),
        ),
        (
            "detector set",
            Box::new(|p| p.drift.detectors = DetectorSetVersion(h(50))),
        ),
        (
            "one drift check",
            Box::new(|p| {
                p.drift
                    .checks
                    .insert(DriftKind::Unit, DriftCheck::StaleUnchanged);
            }),
        ),
        (
            "drift threshold",
            Box::new(|p| {
                p.drift.checks.insert(
                    DriftKind::Schema,
                    DriftCheck::Clear {
                        stat: DriftStat {
                            value: DriftValue::Count(0),
                            threshold: DriftValue::Count(2),
                            reference: None,
                        },
                    },
                );
            }),
        ),
        (
            "semantic mode",
            Box::new(|p| {
                p.drift.semantic_mode = SemanticMonitorMode::Heuristic {
                    sensitivity_label: "strict".into(),
                };
            }),
        ),
        (
            "completeness observed",
            Box::new(|p| p.completeness.observed = ExtentDigest(h(51))),
        ),
        (
            "completeness disposition",
            Box::new(|p| {
                p.completeness.disposition = Completeness::Partial {
                    missing: vec![ExtentGap::Rows {
                        expected: 3,
                        observed: 2,
                    }],
                };
            }),
        ),
        (
            "frozen reader passed",
            Box::new(|p| {
                let r = reader_run(p.interpretation, ReaderOutcome::Pass);
                p.frozen_readers.push(r);
            }),
        ),
        (
            "frozen reader failed",
            Box::new(|p| {
                let r = reader_run(p.interpretation, ReaderOutcome::Fail { diff: h(64) });
                p.frozen_readers.push(r);
            }),
        ),
        (
            "roster",
            Box::new(|p| p.roster = ReaderRosterVersion(h(54))),
        ),
        (
            "read policy",
            Box::new(|p| p.read_policy = ReadPolicyRef(h(55))),
        ),
        (
            "origin",
            Box::new(|p| {
                p.origin = OriginBinding::Real {
                    custody: Snapshot::seal(manifest(ELEVEN, BYTES)).id(),
                };
            }),
        ),
        (
            "predecessor",
            Box::new(|p| p.prev = Some(AdmissionId(h(56)))),
        ),
        (
            "uses",
            Box::new(|p| {
                p.uses.insert("validate".into());
            }),
        ),
    ];
    let mut seen = std::collections::BTreeMap::new();
    seen.insert(id(base.clone()), "base");
    for (field, change) in &variants {
        let mut p = base.clone();
        change(&mut p);
        assert_ne!(p, base, "{field}: the variant must differ from the base");
        if let Some(prior) = seen.insert(id(p), field) {
            panic!("{field} shares an admission id with {prior}");
        }
    }
    assert_eq!(seen.len(), variants.len() + 1);
}

/// A real admission is custody of one acquisition: its interpretation may name a snapshot, but a read of
/// that snapshot is refused when the admission's custody is another acquisition (PeachOrchid's
/// counterexample 5 at 3e92eab, Agent Mail 56377).
#[test]
fn read_refuses_custody_mismatch() {
    let snap = Snapshot::seal(manifest(TEN, BYTES));
    let other = Snapshot::seal(manifest(TEN + 1, BYTES));
    assert_ne!(snap.id(), other.id());
    let interp = Interpretation {
        snapshot: snap.id(),
        parser: ParserVersion(h(1)),
        schema: snap.manifest().schema.clone(),
        canonical: table_digest(&rows(3)),
    };
    let mut gate = ReadGate::default();
    let foreign = AdmissionReceipt::admit(parts(
        OriginBinding::Real {
            custody: other.id(),
        },
        interp.id(),
        &["calibrate"],
    ))
    .unwrap();
    gate.add(foreign, interp.clone());
    for s in [snap.id(), other.id()] {
        assert!(
            matches!(
                gate.read("store/open/raw/x", s, "calibrate"),
                Err(ReadRefusal::NoAdmission { .. })
            ),
            "custody of another acquisition admits no read"
        );
    }
    let own = AdmissionReceipt::admit(parts(
        OriginBinding::Real { custody: snap.id() },
        interp.id(),
        &["calibrate"],
    ))
    .unwrap();
    gate.add(own.clone(), interp);
    assert_eq!(
        gate.read("store/open/raw/x", snap.id(), "calibrate"),
        Ok(&own)
    );
}
