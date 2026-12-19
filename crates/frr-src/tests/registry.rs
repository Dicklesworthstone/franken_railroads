//! BD-0025.1 unit tests 1–9: registration and validation over in-memory registries and TOML drafts.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use frr_core::Blake3;
use frr_core::digest::Digest;
use frr_core::key::{LegalCiteRef, PolicyRevision, Sha256, SnapshotId};
use frr_core::lane::{LicenceLane, PartnerId, PrivateScope, SrcId};
use frr_core::refusal::{RefusalBasis, RefusalCode};
use frr_core::time::CivilDate;
use frr_src::layout::{QUARANTINE_RAW, lane_root, raw_dir};
use frr_src::*;

fn id(s: &str) -> SrcId {
    SrcId::new(s).expect("valid id")
}

fn day(d: u8) -> CivilDate {
    CivilDate::new(2026, 12, d).expect("date")
}

fn snap(n: u8) -> SnapshotId {
    SnapshotId(Sha256([n; 32]))
}

fn decision() -> DecisionRef {
    DecisionRef {
        by: "owner".into(),
        on: day(4),
    }
}

fn policy_basis() -> RefusalBasis {
    RefusalBasis::ProjectPolicy {
        policy: PolicyRevision {
            policy: Digest::hash(b"OD-10 unknown licence"),
            revision: 1,
        },
    }
}

fn terms_basis() -> RefusalBasis {
    RefusalBasis::Contractual {
        terms: snap(9),
        clause: "terms of use, section 3".into(),
    }
}

fn record(bases: Vec<RefusalBasis>) -> RefusalRecord {
    RefusalRecord {
        code: RefusalCode::from_registered(210).unwrap(),
        bases,
        decision: decision(),
        repair: None,
        unresolved_legal: false,
        owner_default: Some("OD-10".into()),
        legal_review: None,
    }
}

const EP: &str = "https://example.gov/arcgis/rest/services/NARN/MapServer/0";

fn contract(cols: &[(&str, &str, bool)]) -> SchemaContract {
    SchemaContract {
        columns: cols
            .iter()
            .map(|(n, t, nullable)| ColumnSpec {
                name: (*n).into(),
                ty: (*t).into(),
                unit: None,
                nullable: *nullable,
                null_tokens: vec![],
            })
            .collect(),
        keys: vec![],
        ..SchemaContract::default()
    }
}

/// A complete entry; admissibility is a placeholder that registration overwrites.
fn entry(src: &str, version: u32, licence: Licence, evidence: Option<SnapshotId>) -> SourceEntry {
    SourceEntry {
        id: id(src),
        version,
        was: vec!["S-TEST".into()],
        title: "Test source".into(),
        publisher: "Test publisher".into(),
        jurisdiction: SourceJurisdiction::Us,
        layers: BTreeSet::from([Layer::Physical]),
        objects: BTreeSet::from([RailObject::Tracks]),
        endpoints: vec![Endpoint(EP.into())],
        access: AccessMode::ArcGisRest { page_size: 2000 },
        cadence: Cadence::Quarterly,
        poll: PollPolicy {
            every: Duration::from_secs(86_400),
            change_probe: ChangeProbe::ArcGisEditDate,
            archive_before: None,
        },
        licence,
        licence_evidence: evidence,
        internal_use: None,
        attribution: None,
        admissibility: Admissibility::Quarantined(QuarantineReason::LicenceUnknown),
        refusals: vec![],
        schema: SchemaVersion {
            source: id(src),
            major: 1,
            minor: 0,
        },
        contract: contract(&[("a", "int", false), ("b", "text", true)]),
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
    }
}

/// An empty registry whose App. J table lists `EP` for every id used here.
fn registry(ids: &[&str]) -> Registry {
    Registry {
        appendix_j: ids
            .iter()
            .map(|s| (id(s), vec![Endpoint(EP.into())]))
            .collect(),
        ..Registry::default()
    }
}

fn deny_prefix(c: DenyClass) -> String {
    format!("https://deny.example/{c:?}/")
}

fn ctx() -> RegistrationContext {
    RegistrationContext {
        deny: DenyList {
            rules: DenyClass::ALL
                .iter()
                .map(|&class| DenyRule {
                    class,
                    endpoint_prefixes: vec![deny_prefix(class)],
                    was: vec![format!("X-{class:?}")],
                    bases: vec![policy_basis()],
                    unresolved_legal: false,
                    owner_default: Some("OD-10".into()),
                    legal_review: None,
                })
                .collect(),
        },
        lic9_operating_tag: false,
        od06_exposure: false,
        decision: decision(),
    }
}

fn errors(r: Result<EntryVersion, RegisterError>) -> Vec<ValidationError> {
    match r {
        Err(RegisterError::Invalid(e)) => e,
        other => panic!("expected validation errors, got {other:?}"),
    }
}

/// Test 1: `SRC-US-041` is valid; `SRC-XX-001`, `SRC-US-41` and a tombstoned (retired) id reused
/// are rejected.
#[test]
fn srcid_format() {
    assert!(SrcId::new("SRC-US-041").is_ok());
    assert!(SrcId::new("SRC-OSM-001").is_ok());
    for bad in ["SRC-XX-001", "SRC-US-41", "SRC-US-0411", "src-US-041"] {
        assert!(SrcId::new(bad).is_err(), "{bad}");
    }
    let mut reg = registry(&["SRC-US-041"]);
    let c = ctx();
    register(
        &mut reg,
        entry("SRC-US-041", 1, Licence::CcBy4, Some(snap(1))),
        &c,
    )
    .unwrap();
    let mut retired = entry("SRC-US-041", 2, Licence::CcBy4, Some(snap(1)));
    retired.status = SourceStatus::Retired;
    register(&mut reg, retired, &c).unwrap();
    for v in [3, 1] {
        let e = errors(register(
            &mut reg,
            entry("SRC-US-041", v, Licence::CcBy4, Some(snap(1))),
            &c,
        ));
        assert!(
            e.contains(&ValidationError::IdTombstoned {
                id: "SRC-US-041".into()
            }),
            "{e:?}"
        );
    }
    let toml = DRAFT.replace("SRC-US-041", "SRC-XX-001");
    assert!(matches!(
        parse_source_file(&toml),
        Err(ValidationError::Draft { .. })
    ));
}

/// Test 2: every licence variant, with and without evidence, maps as in Design detail; a hand-set
/// admissibility or lane fails.
#[test]
fn admissibility_computed() {
    use Admissibility::{Admitted, ModelOnly, Quarantined};
    use QuarantineReason::{LicenceUnknown, TermsUnchecked};
    let dua = Licence::PartnerDua(DuaId {
        partner: PartnerId::new(7),
        agreement: "DUA-7".into(),
    });
    let cases = [
        (Licence::UsPublicDomain, true, Admitted(LicenceLane::Open)),
        (Licence::UsPublicDomain, false, Quarantined(LicenceUnknown)),
        (
            Licence::OglCanada {
                version: "2.0".into(),
            },
            true,
            Admitted(LicenceLane::Open),
        ),
        (
            Licence::OglCanada {
                version: "2.0".into(),
            },
            false,
            Quarantined(LicenceUnknown),
        ),
        (Licence::StatCanOpen, true, Admitted(LicenceLane::Open)),
        (Licence::StatCanOpen, false, Quarantined(LicenceUnknown)),
        (Licence::CcBy4, true, Admitted(LicenceLane::Open)),
        (Licence::CcBy4, false, Quarantined(LicenceUnknown)),
        (Licence::Odbl1, true, Admitted(LicenceLane::ShareAlike)),
        (Licence::Odbl1, false, Quarantined(LicenceUnknown)),
        (dua.clone(), true, Admitted(LicenceLane::Private)),
        (dua, false, Admitted(LicenceLane::Private)),
        (
            Licence::NoExplicitLicence,
            true,
            Quarantined(TermsUnchecked),
        ),
        (
            Licence::NoExplicitLicence,
            false,
            Quarantined(TermsUnchecked),
        ),
        (Licence::ModelOnly, true, ModelOnly),
        (Licence::ModelOnly, false, ModelOnly),
        (Licence::Unknown, true, Quarantined(LicenceUnknown)),
        (Licence::Unknown, false, Quarantined(LicenceUnknown)),
    ];
    for (n, (licence, evidence, want)) in cases.into_iter().enumerate() {
        let src = format!("SRC-US-{:03}", n + 1);
        let mut reg = registry(&[&src]);
        let mut e = entry(&src, 1, licence.clone(), evidence.then(|| snap(1)));
        if matches!(want, Quarantined(_)) {
            e.refusals = vec![record(vec![policy_basis()])];
        }
        // A hand-set value is overwritten by the computed one.
        e.admissibility = Admitted(LicenceLane::Open);
        register(&mut reg, e, &ctx())
            .unwrap_or_else(|err| panic!("{licence:?} {evidence}: {err:?}"));
        assert_eq!(
            reg.latest(&id(&src)).unwrap().admissibility,
            want,
            "{licence:?} evidence={evidence}"
        );
        assert!(validate(&reg).is_ok());
    }
    // NoExplicitLicence with documented terms and an internal-use decision: Private(Internal) custody.
    let mut reg = registry(&["SRC-US-099"]);
    let mut e = entry("SRC-US-099", 1, Licence::NoExplicitLicence, Some(snap(2)));
    e.internal_use = Some(decision());
    register(&mut reg, e, &ctx()).unwrap();
    let got = reg.latest(&id("SRC-US-099")).unwrap();
    assert_eq!(got.admissibility, Admitted(LicenceLane::Private));
    assert_eq!(
        private_scope(got),
        Some(PrivateScope::Internal(id("SRC-US-099")))
    );
    // A stored admissibility or lane that is not the computed one fails validation.
    for (licence, stored) in [
        (Licence::Unknown, Admitted(LicenceLane::Open)),
        (Licence::CcBy4, Admitted(LicenceLane::Private)),
    ] {
        let mut reg = registry(&["SRC-US-100"]);
        let mut e = entry("SRC-US-100", 1, licence, Some(snap(1)));
        e.admissibility = stored;
        reg.entries.insert(id("SRC-US-100"), vec![e]);
        let errs = validate(&reg).unwrap_err();
        assert!(
            errs.iter()
                .any(|x| matches!(x, ValidationError::AdmissibilityNotComputed { .. })),
            "{errs:?}"
        );
    }
    // A draft that names admissibility or a lane is refused.
    for key in ["admissibility = { Admitted = \"Open\" }", "lane = \"Open\""] {
        let toml = DRAFT.replace(
            "status = \"Active\"",
            &format!("status = \"Active\"\n{key}"),
        );
        assert!(
            matches!(parse_source_file(&toml), Err(ValidationError::Draft { .. })),
            "{key}"
        );
    }
}

/// Test 3: one entry per deny class (11 cases) is refused with RC-210 carrying at least one basis.
#[test]
fn deny_match_rc210() {
    for (n, class) in DenyClass::ALL.into_iter().enumerate() {
        let src = format!("SRC-NA-{:03}", n + 1);
        let mut reg = registry(&[&src]);
        let mut e = entry(&src, 1, Licence::UsPublicDomain, Some(snap(1)));
        e.endpoints = vec![Endpoint(format!("{}data", deny_prefix(class)))];
        match register(&mut reg, e, &ctx()) {
            Err(RegisterError::Refused(r)) => {
                assert_eq!(r.code.raw(), 210, "{class:?}");
                assert!(!r.bases.is_empty(), "{class:?}");
            }
            other => panic!("{class:?}: expected RC-210, got {other:?}"),
        }
        assert!(
            reg.entries.is_empty(),
            "{class:?}: an excluded source never reaches the registry"
        );
    }
    // A provenance id match refuses too, and a deny rule without a basis cannot refuse.
    let mut e = entry("SRC-NA-050", 1, Licence::UsPublicDomain, Some(snap(1)));
    e.was = vec!["X-Railinc".into()];
    assert!(matches!(
        register(&mut registry(&["SRC-NA-050"]), e.clone(), &ctx()),
        Err(RegisterError::Refused(_))
    ));
    let mut c = ctx();
    c.deny.rules.iter_mut().for_each(|r| r.bases.clear());
    assert!(
        errors(register(&mut registry(&["SRC-NA-050"]), e, &c)).contains(
            &ValidationError::DenyRuleWithoutBasis {
                class: DenyClass::Railinc
            }
        )
    );
}

/// Test 4: empty refusals or bases on a quarantined or excluded entry fail; a `ProjectPolicy` basis
/// without the OD-10 label fails; an unchecked `Legal` basis with `unresolved_legal = false` fails.
#[test]
fn refusal_bases_nonempty() {
    let reg_with = |refusals: Vec<RefusalRecord>| {
        let mut reg = registry(&["SRC-CA-001"]);
        let mut e = entry("SRC-CA-001", 1, Licence::Unknown, None);
        e.refusals = refusals;
        register(&mut reg, e, &ctx())
    };
    assert!(
        errors(reg_with(vec![]))
            .iter()
            .any(|x| matches!(x, ValidationError::RefusalsMissing { .. }))
    );
    assert!(
        errors(reg_with(vec![record(vec![])]))
            .iter()
            .any(|x| matches!(x, ValidationError::EmptyBases { .. }))
    );
    let mut unlabelled = record(vec![policy_basis()]);
    unlabelled.owner_default = None;
    assert!(
        errors(reg_with(vec![unlabelled]))
            .iter()
            .any(|x| matches!(x, ValidationError::PolicyBasisUnlabelled { .. }))
    );
    let legal = RefusalBasis::Legal {
        cite: LegalCiteRef::from_bytes(&[7; 32]).unwrap(),
    };
    assert!(
        errors(reg_with(vec![record(vec![legal.clone()])]))
            .iter()
            .any(|x| matches!(x, ValidationError::LegalSilentlyResolved { .. }))
    );
    let mut open = record(vec![legal.clone()]);
    open.unresolved_legal = true;
    assert!(
        reg_with(vec![open]).is_ok(),
        "an unchecked legal basis left explicitly unresolved is valid"
    );
    let mut reviewed = record(vec![legal]);
    reviewed.legal_review = Some(decision());
    assert!(reg_with(vec![reviewed]).is_ok());
    assert!(reg_with(vec![record(vec![terms_basis()])]).is_ok());
    // An admitted entry carries no refusals.
    let mut e = entry("SRC-CA-002", 1, Licence::CcBy4, Some(snap(1)));
    e.refusals = vec![record(vec![terms_basis()])];
    assert!(
        errors(register(&mut registry(&["SRC-CA-002"]), e, &ctx()))
            .iter()
            .any(|x| matches!(x, ValidationError::RefusalsOnAdmitted { .. }))
    );
}

/// Test 5: an in-place edit fails; the edit as version n+1 passes and version n stays readable.
#[test]
fn registry_append_only() {
    let mut reg = registry(&["SRC-MX-001"]);
    let c = ctx();
    register(
        &mut reg,
        entry("SRC-MX-001", 1, Licence::CcBy4, Some(snap(1))),
        &c,
    )
    .unwrap();
    let mut edit = entry("SRC-MX-001", 1, Licence::CcBy4, Some(snap(1)));
    edit.title = "Edited title".into();
    assert!(
        errors(register(&mut reg, edit.clone(), &c))
            .iter()
            .any(|x| matches!(x, ValidationError::NotAppendOnly { .. }))
    );
    edit.version = 2;
    assert_eq!(register(&mut reg, edit, &c).unwrap().version, 2);
    assert_eq!(reg.get(&id("SRC-MX-001"), 1).unwrap().title, "Test source");
    assert_eq!(reg.latest(&id("SRC-MX-001")).unwrap().title, "Edited title");
    assert!(validate(&reg).is_ok());
    // A stored history with a gap or a rewrite fails validation.
    let mut gap = reg.clone();
    gap.entries.get_mut(&id("SRC-MX-001")).unwrap()[1].version = 3;
    assert!(
        validate(&gap)
            .unwrap_err()
            .iter()
            .any(|x| matches!(x, ValidationError::NotAppendOnly { .. }))
    );
    assert!(
        errors(register(
            &mut reg,
            entry("SRC-MX-001", 9, Licence::CcBy4, Some(snap(1))),
            &c
        ))
        .iter()
        .any(|x| matches!(x, ValidationError::NotAppendOnly { .. }))
    );
}

/// Test 6: a minor bump that removes, renames or retypes a column is refused; adding a nullable
/// column passes.
#[test]
fn schema_minor_adds_only() {
    let attempt = |cols: &[(&str, &str, bool)], major: u16, minor: u16| {
        let mut reg = registry(&["SRC-US-200"]);
        register(
            &mut reg,
            entry("SRC-US-200", 1, Licence::CcBy4, Some(snap(1))),
            &ctx(),
        )
        .unwrap();
        let mut e = entry("SRC-US-200", 2, Licence::CcBy4, Some(snap(1)));
        e.schema.major = major;
        e.schema.minor = minor;
        e.contract = contract(cols);
        register(&mut reg, e, &ctx())
    };
    let not_additive = |r| {
        errors(r)
            .iter()
            .any(|x| matches!(x, ValidationError::SchemaNotAdditive { .. }))
    };
    assert!(
        not_additive(attempt(&[("a", "int", false)], 1, 1)),
        "removed"
    );
    assert!(
        not_additive(attempt(&[("a", "int", false), ("c", "text", true)], 1, 1)),
        "renamed"
    );
    assert!(
        not_additive(attempt(&[("a", "int", false), ("b", "int", true)], 1, 1)),
        "retyped"
    );
    assert!(
        not_additive(attempt(
            &[
                ("a", "int", false),
                ("b", "text", true),
                ("c", "int", false)
            ],
            1,
            1
        )),
        "added non-nullable"
    );
    assert!(
        attempt(
            &[("a", "int", false), ("b", "text", true), ("c", "int", true)],
            1,
            1
        )
        .is_ok(),
        "added nullable"
    );
    assert!(
        attempt(&[("a", "int", false)], 2, 0).is_ok(),
        "a major bump may remove"
    );
    let misuse = |r| {
        errors(r)
            .iter()
            .any(|x| matches!(x, ValidationError::SchemaVersionMisuse { .. }))
    };
    assert!(
        misuse(attempt(
            &[("a", "int", false), ("b", "text", true), ("c", "int", true)],
            1,
            0
        )),
        "contract change without a bump"
    );
    assert!(
        misuse(attempt(&[("a", "int", false), ("b", "text", true)], 0, 9)),
        "backwards"
    );
}

/// Test 7: an endpoint one character away from its Appendix J text fails the cross-check.
#[test]
fn endpoint_verbatim() {
    let mut reg = registry(&["SRC-US-300"]);
    let mut e = entry("SRC-US-300", 1, Licence::CcBy4, Some(snap(1)));
    e.endpoints = vec![Endpoint(EP.replace("MapServer/0", "MapServer/1"))];
    assert!(
        errors(register(&mut reg, e, &ctx()))
            .iter()
            .any(|x| matches!(x, ValidationError::EndpointNotVerbatim { .. }))
    );
    assert!(
        register(
            &mut reg,
            entry("SRC-US-300", 1, Licence::CcBy4, Some(snap(1))),
            &ctx()
        )
        .is_ok()
    );
    // A source with no Appendix J row has no registrable endpoint.
    let e = entry("SRC-US-301", 1, Licence::CcBy4, Some(snap(1)));
    assert!(
        errors(register(&mut reg, e, &ctx()))
            .iter()
            .any(|x| matches!(x, ValidationError::EndpointNotVerbatim { .. }))
    );
}

/// Test 8: a TOML entry with a `role` field fails; `roles()` over a two-plan registry returns both
/// plans' assignments.
#[test]
fn roles_not_stored() {
    let drafts = parse_source_file(DRAFT).expect("fixture draft parses");
    assert_eq!(drafts.len(), 1);
    let mut reg = registry(&["SRC-US-041"]);
    register(
        &mut reg,
        drafts.into_iter().next().unwrap().into_entry(),
        &ctx(),
    )
    .expect("draft registers");
    let toml = DRAFT.replace(
        "status = \"Active\"",
        "status = \"Active\"\nrole = \"Calibrate\"",
    );
    assert!(matches!(
        parse_source_file(&toml),
        Err(ValidationError::Draft { .. })
    ));

    let slice = SliceSelector {
        states: vec!["IA".into()],
        years: vec![2025],
        groups: vec![],
    };
    let plan = |n: u8, role: Role, source: &str| RolePlan {
        method: MethodVersion(Blake3::from_bytes([n; 32])),
        assignments: vec![RoleAssignment {
            source: id(source),
            slice: slice.clone(),
            regime: RegimeId("r1".into()),
            role,
        }],
        holdouts: vec![],
        baseline_rule: SourceBaselineRule::LowestErrorOnCommonCases,
    };
    let roles = RoleRegistry {
        plans: BTreeMap::from([
            (
                RolePlanId(Sha256([1; 32])),
                plan(1, Role::Calibrate, "SRC-US-041"),
            ),
            (
                RolePlanId(Sha256([2; 32])),
                plan(2, Role::Validate, "SRC-US-041"),
            ),
            (
                RolePlanId(Sha256([3; 32])),
                plan(3, Role::Monitor, "SRC-US-042"),
            ),
        ]),
    };
    let got = reg.latest(&id("SRC-US-041")).unwrap().roles(&roles);
    assert_eq!(got.len(), 2);
    assert_eq!(
        got.iter().map(|r| r.3).collect::<Vec<_>>(),
        vec![Role::Calibrate, Role::Validate]
    );
    assert_eq!(got[0].0, MethodVersion(Blake3::from_bytes([1; 32])));
}

/// Test 9: a quarantined entry's bytes resolve only to `store/quarantine/`, and no `LicenceLane`
/// value represents quarantine.
#[test]
fn quarantine_not_lane() {
    let mut reg = registry(&["SRC-US-400", "SRC-US-401", "SRC-US-402"]);
    let mut q = entry("SRC-US-400", 1, Licence::Unknown, None);
    q.refusals = vec![record(vec![policy_basis()])];
    register(&mut reg, q, &ctx()).unwrap();
    let q = reg.latest(&id("SRC-US-400")).unwrap();
    assert_eq!(raw_dir(q).as_deref(), Some(QUARANTINE_RAW));
    register(
        &mut reg,
        entry("SRC-US-401", 1, Licence::Odbl1, Some(snap(1))),
        &ctx(),
    )
    .unwrap();
    assert_eq!(
        raw_dir(reg.latest(&id("SRC-US-401")).unwrap()).as_deref(),
        Some("store/sharealike/raw")
    );
    register(
        &mut reg,
        entry("SRC-US-402", 1, Licence::ModelOnly, None),
        &ctx(),
    )
    .unwrap();
    assert_eq!(
        raw_dir(reg.latest(&id("SRC-US-402")).unwrap()),
        None,
        "model-only sources store no bytes"
    );
    let scope = PrivateScope::Partner(PartnerId::new(3));
    for lane in [
        LicenceLane::Open,
        LicenceLane::ShareAlike,
        LicenceLane::Private,
    ] {
        // Exhaustive: a fourth lane would not compile here.
        match lane {
            LicenceLane::Open | LicenceLane::ShareAlike | LicenceLane::Private => {}
        }
        let root = lane_root(lane, Some(&scope)).unwrap();
        assert!(!root.contains("quarantine"), "{lane:?}: {root}");
    }
    assert_eq!(
        lane_root(LicenceLane::Private, None),
        None,
        "a Private lane needs a scope"
    );
}

/// A complete `registries/sources/SRC-US-041.toml` draft (one version).
const DRAFT: &str = r#"
[[version]]
id = "SRC-US-041"
version = 1
was = ["S-NARN"]
title = "North American Rail Network lines"
publisher = "US DOT BTS"
jurisdiction = "Us"
layers = ["Physical"]
objects = ["Tracks"]
endpoints = ["https://example.gov/arcgis/rest/services/NARN/MapServer/0"]
access = { ArcGisRest = { page_size = 2000 } }
cadence = "Quarterly"
licence = "UsPublicDomain"
licence_evidence = "0101010101010101010101010101010101010101010101010101010101010101"
staleness_slo = { secs = 604800, nanos = 0 }
mirror = "Primary"
status = "Active"

[version.poll]
every = { secs = 86400, nanos = 0 }
change_probe = "ArcGisEditDate"

[version.schema]
source = "SRC-US-041"
major = 1
minor = 0

[version.contract]
columns = [{ name = "a", ty = "int", nullable = false }]

[version.vintage]
revisions = "Versioned"
freshness = "ArcGisEditDate"

[version.verification]
mark = "V"
probes = []
"#;

/// BD-0025 case 17. A minor version may add nullable columns. An older
/// reader must still see the same reporting population and row identity.
#[test]
fn minor_schema_preserves_registered_contract() {
    use frr_src::check::{
        ExpectedExtentRule, GranularityContract, InvariantExpr, RelTolerance, RowKindSpec,
        UnitInvariant,
    };
    let mut stored = registry(&["SRC-US-200"]);
    let mut first = entry("SRC-US-200", 1, Licence::CcBy4, Some(snap(1)));
    first.admissibility = compute(&first, &ctx()).unwrap();
    first.contract.keys.push(KeySpec {
        fields: vec!["a".into()],
        unique_within: "release".into(),
    });
    first.contract.granularity.push(GranularityContract {
        field: "a".into(),
        support: "system x month".into(),
    });
    first.contract.unit_invariants.push(UnitInvariant {
        id: "total".into(),
        identity: InvariantExpr {
            lhs: "a".into(),
            rhs: "sum(a)".into(),
            population: "system".into(),
        },
        support: SliceSelector {
            states: vec![],
            years: vec![],
            groups: vec![],
        },
        tolerance: RelTolerance::PublishedRounding,
    });
    first.contract.row_kinds.push(RowKindSpec {
        kind: "total".into(),
        discriminator: "b".into(),
    });
    stored.entries.insert(first.id.clone(), vec![first.clone()]);
    validate(&stored).unwrap();

    let mut next = first.clone();
    next.version += 1;
    next.schema.minor += 1;
    next.contract
        .columns
        .extend(contract(&[("c", "text", true)]).columns);
    let mut valid = stored.clone();
    register(&mut valid, next.clone(), &ctx()).unwrap();
    validate(&valid).unwrap();
    assert_eq!(valid.get(&first.id, 1), Some(&first));
    assert_eq!(valid.get(&first.id, 2), Some(&next));
    check_interpretation_versions(&valid, &first.id);

    let reject = |bad: SourceEntry, expected: &str| {
        let mut live = stored.clone();
        let faults = errors(register(&mut live, bad.clone(), &ctx()));
        assert_eq!(live, stored, "failed append rewrote history");
        live.entries.get_mut(&first.id).unwrap().push(bad);
        assert_eq!(validate(&live).unwrap_err(), faults);
        eprintln!("{expected} rejected on append and replay: {faults:?}");
        assert!(faults.iter().any(|fault| match fault {
            ValidationError::SchemaNotAdditive { detail, .. }
            | ValidationError::SchemaVersionMisuse { detail, .. } => detail.contains(expected),
            _ => false,
        }));
    };
    type Edit = fn(&mut SchemaContract);
    let changes: [(&str, Edit); 7] = [
        ("keys", |c| c.keys[0].unique_within = "county".into()),
        ("granularity", |c| {
            c.granularity[0].support = "county x month".into()
        }),
        ("unit invariants", |c| c.unit_invariants.clear()),
        ("row kinds", |c| c.row_kinds.clear()),
        ("extent", |c| {
            c.extent = ExpectedExtentRule::Pages { per_page: 10 }
        }),
        ("retyped", |c| c.columns[0].unit = Some("km".into())),
        ("retyped", |c| {
            c.columns[1].null_tokens.push("missing".into())
        }),
    ];
    for (field, change) in changes {
        let mut bad = next.clone();
        change(&mut bad.contract);
        reject(bad.clone(), field);
        bad.schema.major += 1;
        bad.schema.minor = 0;
        let mut major = stored.clone();
        register(&mut major, bad, &ctx()).unwrap();
        validate(&major).unwrap();
    }

    for duplicate in [
        ("a", "text", false),
        ("b", "int", true),
        ("c", "text", true),
    ] {
        let mut bad = next.clone();
        bad.contract.columns.extend(contract(&[duplicate]).columns);
        reject(bad, "duplicate column");
    }
    let mut ambiguous = first;
    ambiguous.contract.columns.reverse();
    ambiguous
        .contract
        .columns
        .extend(contract(&[("a", "int", false)]).columns);
    let mut empty = registry(&["SRC-US-200"]);
    let faults = errors(register(&mut empty, ambiguous, &ctx()));
    assert!(
        matches!(faults.as_slice(), [ValidationError::SchemaVersionMisuse{detail, ..}] if detail.contains("duplicate column"))
    );
    assert!(empty.entries.is_empty());
}

/// Isolate the schema contribution to identity. The nullable extension
/// leaves the fixture's sparse canonical row and parser unchanged.
fn check_interpretation_versions(registry: &Registry, source: &SrcId) {
    use frr_core::time::UtcMillis;
    use frr_src::custody::*;
    use frr_store::object::BlobRef;

    let original = registry.get(source, 1).unwrap();
    let row = br#"{"a":42,"b":"total"}"#;
    let blob = BlobRef::for_bytes(row);
    let snapshot = Snapshot::seal(AcquisitionManifest {
        source: source.clone(),
        entry_version: original.version,
        schema: original.schema.clone(),
        retrieved_at: UtcMillis::new(1_796_464_800_000),
        retrieval: Retrieval::Archive {
            origin: "registry-test".into(),
        },
        raw: vec![blob],
        upstream: UpstreamMeta::Absent,
        published: Some(day(3)),
        data_period: DataPeriod {
            from: day(1),
            to: day(2),
        },
        licence_evidence: LicenceEvidenceRef::Captured(original.licence_evidence.unwrap()),
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    });
    let reading = |version| Interpretation {
        snapshot: snapshot.id(),
        parser: ParserVersion(Blake3::hash(b"sparse-row-fixture/v1")),
        schema: registry.get(source, version).unwrap().schema.clone(),
        canonical: table_digest(&[(b"42".to_vec(), Blake3::hash(row))]),
    };
    let (before, after) = (reading(1), reading(2));
    assert_ne!(before.id(), after.id());
    assert_eq!(before.snapshot, after.snapshot);
    assert_eq!(snapshot.manifest().schema, before.schema);
    assert_eq!(snapshot.manifest().raw, [blob]);
    assert!(snapshot.verify());
    eprintln!(
        "one sealed snapshot {:?}, two registered readings {:?} and {:?}",
        before.snapshot,
        before.id(),
        after.id()
    );
}

#[test]
fn last_entry_version_cannot_wrap() {
    let mut reg = registry(&["SRC-US-200"]);
    let last = entry("SRC-US-200", u32::MAX, Licence::CcBy4, Some(snap(1)));
    reg.entries.insert(last.id.clone(), vec![last.clone()]);
    let before = reg.clone();
    let mut wrapped = last;
    wrapped.version = 0;
    let faults = errors(register(&mut reg, wrapped, &ctx()));
    eprintln!("exhausted entry version rejected: {faults:?}");
    assert!(matches!(
        faults.as_slice(),
        [ValidationError::NotAppendOnly { .. }]
    ));
    assert_eq!(reg, before);
}
