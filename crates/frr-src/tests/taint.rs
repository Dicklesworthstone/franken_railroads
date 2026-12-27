//! BD-0025.3 tests 4, 5, 6 and 8, plus taint over registered sources (LIC-1/LIC-3/LIC-7):
//! `frr_src::taint`, the join over what a principal could read.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use frr_core::key::{Sha256, SnapshotId};
use frr_core::lane::{LicenceLane, PartnerId, PrivateScope, SrcId, Taint};
use frr_src::taint::{
    AgentSession, ArtifactRead, Capability, InputManifest, MixedScopeReceipt, Principal, ReadSet,
    Readable, ScopeTerms, Store, TaintRefusal, attribution_id, check_mixed_scopes, taint_of,
};
use frr_src::*;

fn id(s: &str) -> SrcId {
    SrcId::new(s).expect("valid id")
}

fn entry(src: &str, licence: Licence, attribution: Option<&str>) -> SourceEntry {
    let mut e = SourceEntry {
        id: id(src),
        version: 1,
        was: vec![],
        title: "Test source".into(),
        publisher: "Test publisher".into(),
        jurisdiction: SourceJurisdiction::Us,
        layers: BTreeSet::from([Layer::Physical]),
        objects: BTreeSet::from([RailObject::Tracks]),
        endpoints: vec![Endpoint("https://example.gov/data".into())],
        access: AccessMode::ArcGisRest { page_size: 2000 },
        cadence: Cadence::Quarterly,
        poll: PollPolicy {
            every: Duration::from_secs(86_400),
            change_probe: ChangeProbe::ArcGisEditDate,
            archive_before: None,
        },
        licence,
        licence_evidence: Some(SnapshotId(Sha256([7; 32]))),
        internal_use: None,
        attribution: attribution.map(|a| AttributionText(a.into())),
        admissibility: Admissibility::Quarantined(QuarantineReason::LicenceUnknown),
        refusals: vec![],
        schema: SchemaVersion {
            source: id(src),
            major: 1,
            minor: 0,
        },
        contract: SchemaContract::default(),
        vintage: VintageSemantics {
            reference_period: None,
            as_of: None,
            revisions: RevisionPolicy::Versioned,
            freshness: ChangeProbe::ArcGisEditDate,
        },
        staleness_slo: Duration::from_secs(7 * 86_400),
        mirror: MirrorPolicy::Primary,
        status: SourceStatus::Active,
        quirks: vec![],
        verification: Verification {
            mark: VerificationMark::V,
            probes: vec![],
        },
    };
    // Admissibility is computed, never hand-set (LIC-1).
    e.admissibility = licence_floor(&e);
    e
}

const NARN: &str = "SRC-US-001";
const OSM: &str = "SRC-OSM-001";
const PARTNER: &str = "SRC-US-002";
const UNKNOWN: &str = "SRC-CA-009";

fn partner(n: u32) -> PrivateScope {
    PrivateScope::Partner(PartnerId::new(n))
}

fn registry() -> Registry {
    let mut quarantined = entry(UNKNOWN, Licence::Odbl1, None);
    quarantined.licence_evidence = None;
    quarantined.admissibility = licence_floor(&quarantined);
    let entries: BTreeMap<SrcId, Vec<SourceEntry>> = [
        entry(NARN, Licence::UsPublicDomain, Some("NARN, US DOT BTS")),
        entry(OSM, Licence::Odbl1, Some("© OpenStreetMap contributors")),
        entry(
            PARTNER,
            Licence::PartnerDua(DuaId {
                partner: PartnerId::new(4),
                agreement: "DUA-4".into(),
            }),
            None,
        ),
        quarantined,
    ]
    .into_iter()
    .map(|e| (e.id.clone(), vec![e]))
    .collect();
    Registry {
        entries,
        ..Registry::default()
    }
}

fn src(s: &str) -> Readable {
    Readable::Source(id(s))
}

fn taint(p: &Principal) -> Taint {
    taint_of(&ReadSet::for_principal(p).expect("read set"), &registry())
}

#[test]
fn registry_lanes_and_fail_closed() {
    let reg = registry();
    assert_eq!(
        reg.latest(&id(UNKNOWN)).unwrap().admissibility,
        Admissibility::Quarantined(QuarantineReason::LicenceUnknown)
    );
    let recipe = |inputs: Vec<Readable>| Principal::Recipe {
        lane: LicenceLane::ShareAlike,
        manifest: InputManifest { inputs },
    };
    let open = taint(&recipe(vec![src(NARN)]));
    assert_eq!(open.lane(), LicenceLane::Open);
    let narn_attr = attribution_id(reg.latest(&id(NARN)).unwrap()).unwrap();
    assert_eq!(open.attribution(), &BTreeSet::from([narn_attr]));
    // LIC-7: a fit over OSM inherits ShareAlike, and keeps both attribution obligations.
    let fit = taint(&recipe(vec![src(NARN), src(OSM)]));
    assert_eq!(fit.lane(), LicenceLane::ShareAlike);
    assert_eq!(fit.attribution().len(), 2);
    // A partner DUA source taints its partner scope.
    let p = taint(&recipe(vec![src(NARN), src(PARTNER)]));
    assert_eq!(p.private(), &BTreeSet::from([partner(4)]));
    // Quarantined and unregistered sources fail closed to their own internal scope.
    for s in [UNKNOWN, "SRC-MX-404"] {
        let t = taint(&recipe(vec![src(NARN), src(s)]));
        assert_eq!(
            t.private(),
            &BTreeSet::from([PrivateScope::Internal(id(s))]),
            "{s}"
        );
        assert!(!t.publishable_open());
    }
}

#[test]
fn unused_capability_taints() {
    let session = AgentSession {
        capabilities: vec![
            Capability {
                name: "narn-read".into(),
                opens: vec![src(NARN), Readable::Store(Store::Open)],
            },
            Capability {
                name: "sharealike-store".into(),
                opens: vec![Readable::Store(Store::ShareAlike), src(OSM)],
            },
        ],
        // Only Open inputs were ever used.
        used: vec![src(NARN)],
    };
    let t = taint(&Principal::AgentSession(session.clone()));
    assert!(
        t.share_alike(),
        "a held ShareAlike capability taints even unused: {t:?}"
    );
    assert_eq!(t.lane(), LicenceLane::ShareAlike);
    assert!(!t.publishable_open(), "the session cannot emit into Open");
    // Negative control: without the ShareAlike capability the same session stays Open.
    let open_only = AgentSession {
        capabilities: session.capabilities[..1].to_vec(),
        used: session.used,
    };
    assert!(taint(&Principal::AgentSession(open_only)).publishable_open());
}

#[test]
fn human_attestation_layers() {
    let record = taint(&Principal::Recipe {
        lane: LicenceLane::Open,
        manifest: InputManifest {
            inputs: vec![src(NARN)],
        },
    });
    assert!(record.publishable_open());
    let attester = |layers: &[Store]| {
        taint(&Principal::HumanAttestation {
            visible_layers: layers.iter().cloned().collect(),
        })
    };
    // An attester who could see ShareAlike taints the attested Open record ShareAlike (LIC-5).
    let attested = record.join(&attester(&[Store::Open, Store::ShareAlike]));
    assert_eq!(attested.lane(), LicenceLane::ShareAlike);
    // An Open-only viewer leaves it Open.
    assert!(record.join(&attester(&[Store::Open])).publishable_open());
    // A viewer showing a Private layer taints that scope.
    let private = attester(&[Store::Open, Store::Private(partner(4))]);
    assert_eq!(private.private(), &BTreeSet::from([partner(4)]));
}

#[test]
fn mixed_private_scopes() {
    let t = taint(&Principal::Recipe {
        lane: LicenceLane::Private,
        manifest: InputManifest {
            inputs: vec![
                Readable::Store(Store::Private(partner(1))),
                Readable::Store(Store::Private(partner(2))),
            ],
        },
    });
    assert_eq!(t.private().len(), 2);
    let terms = |scope, producers: &[&str], recipients: &[&str]| ScopeTerms {
        scope,
        producers: producers.iter().map(|s| s.to_string()).collect(),
        recipients: recipients.iter().map(|s| s.to_string()).collect(),
    };
    let both = [
        terms(partner(1), &["fit-recipe"], &["ops", "planning"]),
        terms(partner(2), &["fit-recipe"], &["ops"]),
    ];
    let receipt = |producer: &str, recipients: &[&str]| MixedScopeReceipt {
        producer: producer.into(),
        recipients: recipients.iter().map(|s| s.to_string()).collect(),
    };
    let refused = |r: Result<(), TaintRefusal>| match r {
        Err(TaintRefusal::MixedScopes { scopes, detail }) => {
            assert_eq!(scopes, vec![partner(1), partner(2)]);
            detail
        }
        other => panic!("expected a mixed-scope refusal, got {other:?}"),
    };
    // No receipt: refused.
    assert!(refused(check_mixed_scopes(&t, &both, None)).contains("no mixed-scope receipt"));
    // A producer only partner 1 authorizes: refused.
    let one = [both[0].clone(), terms(partner(2), &["other"], &["ops"])];
    let d = refused(check_mixed_scopes(
        &t,
        &one,
        Some(&receipt("fit-recipe", &["ops"])),
    ));
    assert!(d.contains("not authorized"), "{d}");
    // A recipient partner 2 does not permit: refused.
    let d = refused(check_mixed_scopes(
        &t,
        &both,
        Some(&receipt("fit-recipe", &["ops", "planning"])),
    ));
    assert!(d.contains("planning"), "{d}");
    // No terms for a scope: refused.
    let d = refused(check_mixed_scopes(
        &t,
        &both[..1],
        Some(&receipt("fit-recipe", &["ops"])),
    ));
    assert!(d.contains("no terms"), "{d}");
    // Authorized producer, recipients permitted by every scope: admitted.
    assert_eq!(
        check_mixed_scopes(&t, &both, Some(&receipt("fit-recipe", &["ops"]))),
        Ok(())
    );
    // A second agreement covering the same scope cannot be hidden by
    // submitting the less restrictive one first.
    for extra in [
        terms(partner(1), &["other"], &["ops"]),
        terms(partner(2), &["fit-recipe"], &["finance"]),
    ] {
        let mut conflicting = both.to_vec();
        conflicting.push(extra);
        for _ in 0..2 {
            assert!(
                check_mixed_scopes(&t, &conflicting, Some(&receipt("fit-recipe", &["ops"])))
                    .is_err()
            );
            conflicting.reverse();
        }
    }
    eprintln!("case 6 mixed scopes require the producer and recipients under all applicable terms");
    // One scope needs no receipt.
    let single = Taint::new(BTreeSet::new(), false, BTreeSet::from([partner(1)]));
    assert_eq!(check_mixed_scopes(&single, &[], None), Ok(()));
}

#[test]
fn lic8_metric_unreadable() {
    let metric = Readable::Artifact(ArtifactRead {
        artifact: "metric:open-vs-osm-coverage".into(),
        taint: Taint::new(BTreeSet::new(), true, BTreeSet::new()),
        lic8_metric: true,
    });
    let recipe = |lane| Principal::Recipe {
        lane,
        manifest: InputManifest {
            inputs: vec![src(NARN), metric.clone()],
        },
    };
    let err = ReadSet::for_principal(&recipe(LicenceLane::Open)).expect_err("Open recipe refused");
    assert_eq!(
        err,
        TaintRefusal::Lic8MetricRead {
            artifact: "metric:open-vs-osm-coverage".into()
        }
    );
    assert_eq!(err.code(), Some(330));
    // A ShareAlike recipe may read it, and its output is ShareAlike.
    assert_eq!(
        taint(&recipe(LicenceLane::ShareAlike)).lane(),
        LicenceLane::ShareAlike
    );
    // An ordinary ShareAlike artifact is not refused to an Open recipe at construction; taint
    // restricts where the output may go instead.
    let plain = Principal::Recipe {
        lane: LicenceLane::Open,
        manifest: InputManifest {
            inputs: vec![Readable::Artifact(ArtifactRead {
                artifact: "osm-derived".into(),
                taint: Taint::new(BTreeSet::new(), true, BTreeSet::new()),
                lic8_metric: false,
            })],
        },
    };
    assert!(!taint(&plain).publishable_open());
}

// BD-0029.2 runs alongside the original mutation producer, so exact
// failure sets include all independent discriminators of this feature.
#[path = "taint/contract.rs"]
mod contract;
#[path = "taint/session.rs"]
mod session;

#[test]
fn unused_capability_negative_control() {
    contract::unused_capability();
}

#[test]
fn producer_access_open_vs_sharealike() {
    session::compare_sessions();
}

#[test]
fn mutant_taint_by_values() {
    session::same_bytes();
}
