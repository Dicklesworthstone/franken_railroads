//! BD-0087.3 cases 1–7. All legislation here is synthetic. The rows exercise
//! custody and citation, and say nothing about licence review or actual law.
use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{
    AsOf, CutInputManifest, EvidenceRead, FixtureEvidence, InformationCut, ReadSetRef, TimeBound,
    ValidWindow, resolve,
};
use frr_core::{
    Blake3,
    ids::{AnchorRef, EvidenceCutId},
    key::Sha256,
    lane::{LicenceLane, SrcId},
    quantity::Mm,
    time::{CivilDate, UtcMillis},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_regime::*;
use frr_src::{
    SchemaVersion,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        Snapshot, UpstreamMeta,
    },
};
use frr_store::object::BlobRef;
use serde::Deserialize;
use sha2::Digest as _;

fn day() -> CivilDate {
    CivilDate::new(2026, 11, 20).unwrap()
}
fn window() -> ValidWindow {
    ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(10)),
        TimeBound::Exact(UtcMillis::new(40)),
    )
    .unwrap()
}

#[derive(Default)]
struct Archive {
    bytes: BTreeMap<Blake3, Vec<u8>>,
    snapshots: Vec<Snapshot>,
    laws: Vec<LawVersion>,
    clauses: Vec<ClauseSource>,
}

impl Archive {
    fn add(&mut self, issuer: Jurisdiction, source: &str, key: ClauseKey, text: &[u8]) {
        let source = SrcId::new(source).unwrap();
        let bytes = [b"HYPOTHESIS\n".as_slice(), text, b"\nEND\n"].concat();
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema: SchemaVersion {
                source,
                major: 1,
                minor: 0,
            },
            retrieved_at: day().start_of_day().unwrap(),
            retrieval: Retrieval::Archive {
                origin: "synthetic".into(),
            },
            raw: vec![BlobRef::for_bytes(&bytes)],
            upstream: UpstreamMeta::Absent,
            published: None,
            data_period: DataPeriod {
                from: day(),
                to: day(),
            },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let digest = Blake3::hash(&bytes);
        let (law, clause) = key;
        self.laws.push(LawVersion {
            id: law,
            jurisdiction: issuer,
            instrument: LegalInstrumentKind::Rule,
            citation: clause.as_str().into(),
            provision: ProvisionRef::new(clause.as_str()).unwrap(),
            status: LawStatus::InForce,
            valid: window(),
            sources: vec![SourceRef {
                url: "fixture:clause".into(),
                retrieved: day(),
                digest,
            }],
            verified_on: day(),
            text_policy: TextPolicy::ModelOnly,
            limits: vec![],
        });
        let start = b"HYPOTHESIS\n".len() as u64;
        self.clauses.push(ClauseSource {
            entry: ClauseEntry {
                law,
                clause,
                snapshot: snapshot.id(),
                text_digest: Blake3::hash(text),
                successor: None,
            },
            blob: digest,
            start,
            end: start + text.len() as u64,
        });
        self.bytes.insert(digest, bytes);
        self.snapshots.push(snapshot);
    }

    fn version(&mut self, n: u32, text: &[u8]) {
        let key = (
            LawVersionId::new_checked(n),
            ClauseRef::new("213.9(a)").unwrap(),
        );
        if let Some(old) = self.clauses.last_mut() {
            old.entry.successor = Some(key.clone());
        }
        self.add(Jurisdiction::Us, "SRC-US-070", key, text);
    }

    fn load(
        &self,
        old: &ClauseRegistry,
        lists: Vec<CodeList>,
    ) -> Result<ClauseRegistry, ClauseError> {
        let index = SnapshotIndex::from_snapshots(&self.snapshots);
        let register = load_rows(&index, self.laws.iter().cloned().map(Row::Law)).unwrap();
        old.revision(&register, &index, self.clauses.clone(), lists, |b| {
            self.bytes.get(&b).cloned()
        })
    }
}

fn first() -> Archive {
    let mut archive = Archive::default();
    archive.version(1, b"class before amendment");
    archive
}

#[test]
fn clause_pins_text() {
    let mut archive = first();
    let pin = archive.clauses[0].entry.citation();
    let old = archive.load(&ClauseRegistry::default(), vec![]).unwrap();
    archive.version(2, b"class after amendment");
    let new = archive.load(&old, vec![]).unwrap();
    let row = new.pinned(&pin).unwrap();
    eprintln!(
        "213.9(a) original snapshot {:?}, pinned digest {}",
        pin.snapshot, row.text_digest
    );
    assert_eq!(row.text_digest, Blake3::hash(b"class before amendment"));
    assert_eq!(row.citation(), pin);
    assert_eq!(
        row.successor,
        Some((LawVersionId::new_checked(2), pin.clause.clone()))
    );
    assert!(old.pinned(&pin).unwrap().successor.is_none());
    let mut forged = pin.clone();
    forged.snapshot = archive.snapshots[1].id();
    assert!(new.pinned(&forged).is_none());
    archive.clauses[0].entry.snapshot = forged.snapshot;
    assert!(matches!(
        archive.load(&old, vec![]),
        Err(ClauseError::WrongSnapshot(_))
    ));
    let mut rewrite = Archive::default();
    rewrite.version(1, b"silent amendment");
    assert!(matches!(
        rewrite.load(&old, vec![]),
        Err(ClauseError::ChangedPin(_))
    ));
}

#[test]
fn clause_source_integrity() {
    let mut a = first();
    a.clauses[0].end += 1;
    assert!(matches!(
        a.load(&ClauseRegistry::default(), vec![]),
        Err(ClauseError::WrongText(_))
    ));
    a.clauses[0].end = u64::MAX;
    assert!(matches!(
        a.load(&ClauseRegistry::default(), vec![]),
        Err(ClauseError::WrongText(_))
    ));
    let mut a = first();
    let blob = a.clauses[0].blob;
    a.bytes.get_mut(&blob).unwrap()[0] ^= 1;
    assert_eq!(
        a.load(&ClauseRegistry::default(), vec![]).unwrap_err(),
        ClauseError::Unreadable(blob)
    );
    eprintln!("wrong range, oversized end and corruption outside excerpt rejected");
}

#[test]
fn clause_successor_chain() {
    let mut a = first();
    let pin = a.clauses[0].entry.citation();
    let old = a.load(&ClauseRegistry::default(), vec![]).unwrap();
    a.version(2, b"first amendment");
    let mid = a.load(&old, vec![]).unwrap();
    a.version(3, b"replacement");
    let new = a.load(&mid, vec![]).unwrap();
    assert_eq!(new.latest(&pin), Some(&a.clauses[2].entry));
    a.clauses[2].entry.successor = Some((pin.law, pin.clause.clone()));
    assert!(matches!(a.load(&new, vec![]), Err(ClauseError::Cycle(_))));
    a.clauses[2].entry.successor = Some((LawVersionId::new_checked(4), pin.clause));
    assert!(matches!(
        a.load(&new, vec![]),
        Err(ClauseError::UnknownSuccessor(_))
    ));
    a.clauses[2].entry.successor = None;
    a.laws[2].jurisdiction = Jurisdiction::Mx;
    assert!(matches!(
        a.load(&new, vec![]),
        Err(ClauseError::CrossJurisdiction(_))
    ));
    eprintln!("followed two successors. Back edge, dangling edge and cross-border edge rejected");
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Seed {
    evidence: String,
    source: String,
    list: CodeList,
}

fn seeds() -> (Archive, Vec<CodeList>) {
    let rows: Vec<Seed> =
        serde_json::from_str(include_str!("../../../fixtures/regime/track-classes.json")).unwrap();
    let mut a = Archive::default();
    let mut lists = vec![];
    for row in rows {
        assert!(row.evidence.starts_with("HYPOTHESIS synthetic"));
        let issuer = match row.source.as_str() {
            "SRC-US-070" => Jurisdiction::Us,
            "SRC-CA-019" => {
                assert!(row.evidence.contains("OPEN-SRC-6"));
                Jurisdiction::Ca
            }
            "SRC-MX-010" => Jurisdiction::Mx,
            other => panic!("unexpected fixture source {other}"),
        };
        // Treat the supplied synthetic enumeration itself as the clause text.
        let text = serde_json::to_vec(&row.list.codes).unwrap();
        let entries: Vec<CodeEntry> = serde_json::from_slice(&text).unwrap();
        a.add(issuer, &row.source, row.list.defined_by.clone(), &text);
        lists.push(CodeList {
            codes: entries,
            ..row.list
        });
    }
    (a, lists)
}

#[test]
fn code_list_from_clause() {
    let (a, mut lists) = seeds();
    let base = ClauseRegistry::default();
    let old = a.load(&base, lists.clone()).unwrap();
    let id = lists[0].id.clone();
    assert_eq!(old.list(&id), Some(&lists[0]));
    let mut changed = lists.clone();
    changed[0].codes[0].label.push_str(" replacement");
    assert_eq!(
        a.load(&old, changed).unwrap_err(),
        ClauseError::ChangedList(id.clone())
    );
    let mut bad = lists.clone();
    bad[0].codes[0].code.list = lists[1].id.clone();
    assert_eq!(
        a.load(&base, bad).unwrap_err(),
        ClauseError::InvalidList(id.clone())
    );
    lists[0].defined_by.1 = ClauseRef::new("absent clause").unwrap();
    eprintln!("replaced label, foreign list ID and missing defining clause checked for {id:?}");
    assert_eq!(
        a.load(&base, lists).unwrap_err(),
        ClauseError::OrphanList(id)
    );
}

#[test]
fn three_jurisdiction_lists() {
    let (a, lists) = seeds();
    assert_eq!(lists.len(), 3);
    let registry = a.load(&ClauseRegistry::default(), lists.clone()).unwrap();
    for ((list, pin), (count, issuer)) in lists.iter().zip(&a.clauses).zip([
        (10, Jurisdiction::Us),
        (6, Jurisdiction::Ca),
        (7, Jurisdiction::Mx),
    ]) {
        let rule = pin.entry.citation();
        assert_eq!(list.defined_by, (rule.law, rule.clause.clone()));
        assert_eq!(
            a.laws
                .iter()
                .find(|l| l.id == rule.law)
                .unwrap()
                .jurisdiction,
            issuer
        );
        assert_eq!(list.codes.len(), count);
        let class = |code: &str| TrackClassCode {
            list: list.id.clone(),
            code: code.into(),
        };
        let x = registry.track_class(&rule, &class("X")).unwrap();
        assert!(x.flags.excepted && !x.flags.higher_class_subpart);
        for number in 1..count {
            let row = registry
                .track_class(&rule, &class(&number.to_string()))
                .unwrap();
            assert!(!row.flags.excepted);
            assert_eq!(
                row.flags.higher_class_subpart,
                issuer == Jurisdiction::Us && number > 5
            );
        }
        assert!(registry.track_class(&rule, &class("10")).is_none());
        if issuer != Jurisdiction::Us {
            assert!(
                registry
                    .track_class(&a.clauses[0].entry.citation(), &class("1"))
                    .is_none()
            );
        }
        eprintln!("{issuer:?} {count} synthetic codes bound to {rule:?}");
    }
}

fn span(a: &Archive, seed: u64) -> SpanRef {
    let birth = LinkBirthKey::generated(
        a.snapshots[0].id(),
        AnchorId::new(1),
        AnchorId::new(2),
        seed,
        Mm::ZERO,
        Mm::new(1000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(Blake3::hash(&seed.to_be_bytes())),
    };
    SpanRef::linear(link, Mm::new(100), Mm::new(900), TrackSlot::Main(1)).unwrap()
}

fn scope(a: &Archive) -> ScopedRule {
    ScopedRule {
        rule: a.clauses[0].entry.citation(),
        authority: Some(InstrumentRef::new(Blake3::hash(b"approval"))),
        window: window(),
        span: span(a, 1),
        operation: OperationScope {
            movement_kinds: vec!["freight".into()],
            max_speed_kmh: Some(60),
            conditions: vec![ConditionRef(Blake3::hash(b"operation inspected"))],
        },
        conditions: vec![ConditionRef(Blake3::hash(b"maintenance complete"))],
    }
}

fn request(a: &Archive, admitted: &[&[u8]]) -> (FixtureEvidence, Operation<'static>) {
    let mut ev = FixtureEvidence::new();
    let mut members = BTreeSet::from([a.clauses[0].blob]);
    members.extend(admitted.iter().map(|s| Blake3::hash(s)));
    let bytes: Vec<_> = members.iter().flat_map(|h| h.to_bytes()).collect();
    let eligible = ReadSetRef::from_digest(Blake3::hash(&bytes));
    let anchor = AnchorRef::from_digest(Blake3::hash(b"fixture:admission"));
    let time = UtcMillis::new(20);
    let as_of = AsOf::new(anchor, time, InformationCut::TwinRecord, None);
    ev.insert_anchor(anchor, time);
    ev.insert_read_set(eligible, members.clone());
    ev.insert_cut_manifest(
        anchor,
        time,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible,
            dependencies: vec![],
        },
    );
    let (cut, id) = resolve(&as_of, LicenceLane::Open, None, &ev).unwrap();
    ev.insert_resolved_cut(id, cut, members, time);
    (
        ev,
        Operation {
            at: time,
            span: span(a, 1),
            kind: "freight",
            speed_kmh: Some(60),
            cut: id,
        },
    )
}

const ALL: &[&[u8]] = &[b"approval", b"operation inspected", b"maintenance complete"];

#[test]
fn receipt_ref_sha256() {
    let a = first();
    let reg = a.load(&ClauseRegistry::default(), vec![]).unwrap();
    let (ev, req) = request(&a, ALL);
    let receipt = reg.assess(&scope(&a), req, &ev);
    assert!(matches!(receipt.verdict, Applicability::Applies { .. }));
    let encoded = receipt.canonical_bytes();
    assert!(encoded.starts_with(b"frr.regime.scoped_rule.v1\0"));
    assert!(encoded.ends_with(&req.cut.to_bytes()));
    let address = receipt.receipt_ref();
    assert_eq!(
        address,
        ScopedRuleReceiptRef::new(Sha256(sha2::Sha256::digest(&encoded).into()))
    );
    let check = |r: &ScopedRuleReceipt| {
        assert_ne!(r.canonical_bytes(), encoded);
        assert_ne!(r.receipt_ref(), address);
    };
    let mut changed = receipt.clone();
    changed.cut = EvidenceCutId::from_digest(Blake3::hash(b"later cut"));
    check(&changed);
    let mut changed = receipt.clone();
    changed.rule.0 = LawVersionId::new_checked(2);
    check(&changed);
    let mut changed = receipt.clone();
    changed.rule.1 = ClauseRef::new("213.9(b)").unwrap();
    check(&changed);
    let mut changed = receipt.clone();
    changed.authority = None;
    check(&changed);
    let mut changed = receipt.clone();
    changed.window =
        ValidWindow::new(TimeBound::Open, TimeBound::Exact(UtcMillis::new(40))).unwrap();
    check(&changed);
    let mut changed = receipt.clone();
    changed.span = span(&a, 2);
    check(&changed);
    let mut changed = receipt.clone();
    changed.operation.movement_kinds.push("passenger".into());
    check(&changed);
    let mut changed = receipt.clone();
    changed.operation.max_speed_kmh = Some(59);
    check(&changed);
    let mut changed = receipt.clone();
    changed.operation.conditions.clear();
    check(&changed);
    let mut changed = receipt.clone();
    changed.conditions.clear();
    check(&changed);
    let mut changed = receipt.clone();
    changed.verdict = Applicability::OutsideScope;
    check(&changed);
    changed.verdict = Applicability::Unresolved {
        missing: vec![PremiseRef::new("a").unwrap()],
    };
    check(&changed);
    let unresolved = changed.receipt_ref();
    changed.verdict = Applicability::Unresolved {
        missing: vec![PremiseRef::new("b").unwrap()],
    };
    assert_ne!(changed.receipt_ref(), unresolved);
    eprintln!(
        "independent SHA-256, every scoped field, missing-premise identity and final cut checked"
    );
}

#[test]
fn applicability_unresolved_lists_missing() {
    let a = first();
    let reg = a.load(&ClauseRegistry::default(), vec![]).unwrap();
    let rule = scope(&a);
    let (ev, req) = request(&a, &[b"operation inspected"]);
    let missing = vec![
        PremiseRef::new(format!("authority:{}", Blake3::hash(b"approval"))).unwrap(),
        PremiseRef::new(format!(
            "condition:{}",
            Blake3::hash(b"maintenance complete")
        ))
        .unwrap(),
    ];
    assert_eq!(
        reg.assess(&rule, req, &ev).verdict,
        Applicability::Unresolved { missing }
    );
    let (mut ev, req) = request(&a, ALL);
    let proved = reg.assess(&rule, req, &ev);
    assert!(matches!(proved.verdict, Applicability::Applies { .. }));
    let different = reg.assess(
        &rule,
        Operation {
            speed_kmh: Some(59),
            ..req
        },
        &ev,
    );
    assert!(matches!(different.verdict, Applicability::Applies { .. }));
    assert_ne!(proved.verdict, different.verdict);
    // Corrupt the projection of an otherwise known read set.
    let resolved = ev.resolved_cut(req.cut).unwrap();
    ev.insert_read_set(resolved.eligible(), BTreeSet::new());
    assert!(
        matches!(reg.assess(&rule,req,&ev).verdict,Applicability::Unresolved{missing} if missing.contains(&PremiseRef::new("cut").unwrap()))
    );
    eprintln!(
        "missing authority and condition both identified, admitted cut proved, mismatched read set refused"
    );
}

#[test]
fn outside_scope_distinct() {
    let a = first();
    let reg = a.load(&ClauseRegistry::default(), vec![]).unwrap();
    let rule = scope(&a);
    let (ev, req) = request(&a, &[]);
    for excluded in [
        Operation {
            kind: "passenger",
            ..req
        },
        Operation {
            span: span(&a, 2),
            ..req
        },
        Operation {
            speed_kmh: Some(61),
            ..req
        },
        Operation {
            at: UtcMillis::new(40),
            ..req
        },
    ] {
        assert_eq!(
            reg.assess(&rule, excluded, &ev).verdict,
            Applicability::OutsideScope,
            "{excluded:?}"
        );
    }
    let (ev, req) = request(&a, ALL);
    for unknown in [
        Operation { kind: "", ..req },
        Operation {
            speed_kmh: None,
            ..req
        },
        Operation {
            cut: EvidenceCutId::from_digest(Blake3::hash(b"missing")),
            ..req
        },
    ] {
        assert!(matches!(
            reg.assess(&rule, unknown, &ev).verdict,
            Applicability::Unresolved { .. }
        ));
    }
    let mut uncertain = rule.clone();
    uncertain.window = ValidWindow::new(
        TimeBound::between(UtcMillis::new(15), UtcMillis::new(25)).unwrap(),
        TimeBound::Exact(UtcMillis::new(40)),
    )
    .unwrap();
    assert_eq!(
        reg.assess(&uncertain, req, &ev).verdict,
        Applicability::Unresolved {
            missing: vec![PremiseRef::new("valid_window").unwrap()]
        }
    );
    eprintln!("kind, span, speed and end boundary excluded. Unknown values unresolved");
}
