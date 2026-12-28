//! BD-0025.4 tests 1-8: RolePlan uniqueness and freeze, the baseline rule, holdout identity,
//! max_uses, the GB-SRC-3 alpha schedule, shared upstreams and rotation exposure.

use std::collections::BTreeMap;

use frr_core::Blake3;
use frr_core::key::{Sha256, SnapshotId};
use frr_core::lane::SrcId;
use frr_core::quantity::Rational;
use frr_src::holdout::{self, HoldoutError, SealedUseError};
use frr_src::roles::{self, AccessLog, RoleError};
use frr_src::*;

fn id(s: &str) -> SrcId {
    SrcId::new(s).expect("valid id")
}

fn method(n: u8) -> MethodVersion {
    MethodVersion(Blake3::from_bytes([n; 32]))
}

fn slice(states: &[&str], years: &[u16], groups: &[&str]) -> SliceSelector {
    SliceSelector {
        states: states.iter().map(|s| s.to_string()).collect(),
        years: years.to_vec(),
        groups: groups.iter().map(|g| GroupId(g.to_string())).collect(),
    }
}

fn assign(source: &str, slice: SliceSelector, regime: &str, role: Role) -> RoleAssignment {
    RoleAssignment {
        source: id(source),
        slice,
        regime: RegimeId(regime.into()),
        role,
    }
}

fn plan(m: u8, assignments: Vec<RoleAssignment>) -> RolePlan {
    RolePlan {
        method: method(m),
        assignments,
        holdouts: vec![],
        baseline_rule: SourceBaselineRule::LowestErrorOnCommonCases,
    }
}

const FORM54: &str = "SRC-US-054";
const NEI: &str = "SRC-US-060";

fn manifest(purpose: HoldoutPurpose, groups: &[&str], max_uses: Option<u8>) -> HoldoutManifest {
    HoldoutManifest {
        id: HoldoutId(Sha256([0; 32])),
        purpose,
        slices: vec![SourceSlice {
            source: id(NEI),
            snapshots: SliceSnapshots::Pinned(vec![SnapshotId(Sha256([3; 32]))]),
            selector: slice(&["TX"], &[2024], groups),
        }],
        group_key: GroupKey::County,
        buffer: BufferRule::Segments(1),
        shared_upstream: vec![id(FORM54)],
        negative_controls: vec![NegControl::PlantedStaleBatch, NegControl::ShuffledCounties],
        max_uses,
        alpha: AlphaSchedule { num: 1, den: 20 },
        committed: CommitRef {
            git: "0123456789abcdef0123456789abcdef01234567".into(),
            log_seq: 4,
        },
    }
    .sealed()
}

fn errs<T: std::fmt::Debug>(r: Result<(), Vec<T>>) -> Vec<T> {
    r.expect_err("expected a refusal")
}

#[test]
fn roleplan_two_roles_rejected() {
    let lin = BTreeMap::new();
    let s = || slice(&["TX"], &[2023, 2024], &[]);
    // One (source, slice, regime) with Calibrate and Validate.
    let dual = plan(
        1,
        vec![
            assign(NEI, s(), "base", Role::Calibrate),
            assign(NEI, s(), "base", Role::Validate),
        ],
    );
    let e = errs(roles::validate(&dual, &lin));
    assert!(
        matches!(
            &e[..],
            [RoleError::DualRole {
                roles: (Role::Calibrate, Role::Validate),
                ..
            }]
        ),
        "{e:?}"
    );
    // Two overlapping slices of one source and regime (same role).
    let overlap = plan(
        1,
        vec![
            assign(
                NEI,
                slice(&["TX"], &[2023, 2024], &[]),
                "base",
                Role::Calibrate,
            ),
            assign(
                NEI,
                slice(&["TX", "OK"], &[2024], &[]),
                "base",
                Role::Calibrate,
            ),
        ],
    );
    let e = errs(roles::validate(&overlap, &lin));
    assert!(
        matches!(&e[..], [RoleError::OverlappingSlices { .. }]),
        "{e:?}"
    );
    // Admitted: the same slice in another regime, and disjoint slices in one regime.
    let ok = plan(
        1,
        vec![
            assign(NEI, s(), "base", Role::Calibrate),
            assign(NEI, s(), "post-merger", Role::Validate),
            assign(
                NEI,
                slice(&["OK"], &[2023, 2024], &[]),
                "base",
                Role::Validate,
            ),
            assign(NEI, slice(&["TX"], &[2025], &[]), "base", Role::Validate),
        ],
    );
    assert_eq!(roles::validate(&ok, &lin), Ok(()));
}

#[test]
fn roleplan_immutable_after_validate_read() {
    let s = || slice(&["TX"], &[2024], &[]);
    let old = plan(
        1,
        vec![
            assign(FORM54, s(), "base", Role::Calibrate),
            assign(NEI, slice(&["OK"], &[2024], &[]), "base", Role::Validate),
        ],
    );
    let mut log = AccessLog::default();
    log.record(3, &old, &id(FORM54), Role::Calibrate).unwrap();
    assert_eq!(
        log.record(4, &old, &id(NEI), Role::Calibrate),
        Err(RoleError::UndeclaredRead {
            source: id(NEI),
            role: Role::Calibrate
        })
    );
    assert_eq!(log.records().len(), 1);
    // Before any Validate read, an edit under the same method version is allowed.
    let mut edited = old.clone();
    edited.assignments[0].slice.years.push(2025);
    assert_eq!(roles::check_edit(&old, &edited, &log, 10), Ok(()));
    log.record(17, &old, &id(NEI), Role::Validate).unwrap();
    // After the Validate read at 17, the same edit at 18 is refused (RC-630).
    let e = roles::check_edit(&old, &edited, &log, 18).expect_err("edit after freeze");
    assert_eq!(
        e,
        RoleError::RewriteAfterValidate {
            read_seq: 17,
            edit_seq: 18
        }
    );
    assert_eq!(e.code(), Some(630));
    // The same edit as a new MethodVersion passes.
    let mut next = edited.clone();
    next.method = method(2);
    assert_eq!(roles::check_edit(&old, &next, &log, 18), Ok(()));
    assert_ne!(next.id(), old.id());
    // Switching versions cannot launder an edit back into the frozen one.
    assert_eq!(roles::check_edit(&next, &edited, &log, 18), Err(e.clone()));
    assert_eq!(roles::check_edit(&next, &old, &log, 18), Ok(()));
    assert_eq!(
        log.record(18, &edited, &id(FORM54), Role::Calibrate),
        Err(e)
    );
    assert_eq!(log.records().len(), 2, "refused reads consumed a sequence");
    log.record(18, &next, &id(FORM54), Role::Calibrate).unwrap();
    assert_eq!(log.first_validate_read(method(1), 19), Some(17));
    assert_eq!(log.first_validate_read(method(2), 19), None);
    eprintln!(
        "Validate at 17 froze the first method only, rejected undeclared role and method recycling"
    );
    // The log records the role of every read, in sequence.
    assert_eq!(log.records()[1].role, Role::Validate);
    assert_eq!(log.records()[1].plan, old.id());
    assert!(log.record(17, &old, &id(NEI), Role::Validate).is_err());
}

#[test]
fn baseline_rule_lowest_only() {
    let p = plan(
        1,
        vec![assign(
            NEI,
            slice(&["TX"], &[2024], &[]),
            "base",
            Role::Validate,
        )],
    );
    let text = toml::to_string(&p).unwrap();
    assert!(
        text.contains("baseline_rule = \"LowestErrorOnCommonCases\""),
        "{text}"
    );
    assert_eq!(toml::from_str::<RolePlan>(&text).unwrap(), p);
    let beat_max = text.replace("LowestErrorOnCommonCases", "BeatMaximum");
    let err = toml::from_str::<RolePlan>(&beat_max).expect_err("BeatMaximum must not deserialize");
    assert!(err.to_string().contains("BeatMaximum"), "{err}");
    // And a plan without a baseline rule is not a plan.
    let missing: String = text
        .lines()
        .filter(|l| !l.starts_with("baseline_rule"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(toml::from_str::<RolePlan>(&missing).is_err());
}

type Edit = Box<dyn Fn(&mut HoldoutManifest)>;

#[test]
fn holdout_id_is_body_hash() {
    let m = manifest(HoldoutPurpose::SealedValidate, &["48201", "48113"], Some(5));
    assert_eq!(m.id, m.body_id());
    assert_eq!(holdout::validate(&m), Ok(()));
    // Editing any one of the nine body fields changes the identity.
    let edits: Vec<(&str, Edit)> = vec![
        (
            "purpose",
            Box::new(|m: &mut HoldoutManifest| m.purpose = HoldoutPurpose::NegativeControl),
        ),
        (
            "slices",
            Box::new(|m: &mut HoldoutManifest| m.slices[0].selector.years.push(2025)),
        ),
        (
            "group_key",
            Box::new(|m: &mut HoldoutManifest| m.group_key = GroupKey::Corridor),
        ),
        (
            "buffer",
            Box::new(|m: &mut HoldoutManifest| m.buffer = BufferRule::Segments(2)),
        ),
        (
            "shared_upstream",
            Box::new(|m: &mut HoldoutManifest| m.shared_upstream.clear()),
        ),
        (
            "negative_controls",
            Box::new(|m: &mut HoldoutManifest| m.negative_controls.push(NegControl::OneWeekLate)),
        ),
        (
            "max_uses",
            Box::new(|m: &mut HoldoutManifest| m.max_uses = Some(4)),
        ),
        (
            "alpha",
            Box::new(|m: &mut HoldoutManifest| m.alpha.den = 100),
        ),
        (
            "committed",
            Box::new(|m: &mut HoldoutManifest| m.committed.log_seq = 5),
        ),
    ];
    let mut seen = vec![m.id];
    for (field, edit) in &edits {
        let mut e = m.clone();
        edit(&mut e);
        let body = e.body_id();
        assert!(
            !seen.contains(&body),
            "editing {field} kept a known identity"
        );
        seen.push(body);
        // An edit that keeps the old id is caught as tampering.
        assert!(
            errs(holdout::validate(&e))
                .iter()
                .any(|x| matches!(x, HoldoutError::IdMismatch { .. })),
            "{field}"
        );
    }
    // The tenth field: a forged id fails.
    let mut forged = m.clone();
    forged.id = HoldoutId(Sha256([9; 32]));
    assert!(matches!(
        &errs(holdout::validate(&forged))[..],
        [HoldoutError::IdMismatch { .. }]
    ));
    // Determinism: the identity is a function of the body alone.
    assert_eq!(m.clone().sealed().id, m.id);
}

#[test]
fn max_uses_sealed_only() {
    let monitor = manifest(HoldoutPurpose::ProspectiveMonitor, &["48201"], Some(5));
    assert_eq!(
        errs(holdout::validate(&monitor)),
        [HoldoutError::MaxUses {
            purpose: HoldoutPurpose::ProspectiveMonitor,
            max_uses: 5
        }]
    );
    let control = manifest(HoldoutPurpose::NegativeControl, &["48201"], Some(1));
    assert!(matches!(
        &errs(holdout::validate(&control))[..],
        [HoldoutError::MaxUses { .. }]
    ));
    let zero = manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(0));
    assert!(matches!(
        &errs(holdout::validate(&zero))[..],
        [HoldoutError::MaxUses { .. }]
    ));
    for ok in [
        manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(5)),
        manifest(HoldoutPurpose::ProspectiveMonitor, &["48201"], None),
    ] {
        assert_eq!(holdout::validate(&ok), Ok(()));
    }
    // A sealed manifest must name its groups.
    let mut open = manifest(HoldoutPurpose::SealedValidate, &[], Some(5));
    open = open.sealed();
    assert!(matches!(
        &errs(holdout::validate(&open))[..],
        [HoldoutError::SealedWithoutGroups]
    ));
}

fn r(num: i128, den: u128) -> Rational {
    Rational::new(num, den).unwrap()
}

#[test]
fn alpha_schedule_known_answer() {
    let s = AlphaSchedule { num: 1, den: 20 };
    let want = [r(1, 40), r(1, 120), r(1, 240), r(1, 400), r(1, 600)];
    for (i, w) in (1..=5).zip(want) {
        assert_eq!(s.level(i).unwrap(), w, "alpha_{i}");
    }
    assert_eq!(s.spent(5).unwrap(), r(1, 24));
    // Five untouched counties still spend one campaign. Include sparse
    // request IDs to distinguish the look from the caller's idempotency key.
    let mut ledger = ExposureLedger::default();
    let mut spent = r(0, 1);
    for ((i, level), county) in (1..=5)
        .zip(want)
        .zip(["48201", "48113", "48029", "48453", "48141"])
    {
        let m = manifest(HoldoutPurpose::SealedValidate, &[county], Some(1));
        let look = ledger.charge(&m, u64::from(i) * 10).unwrap();
        assert_eq!(look, i, "fresh county {county} restarted the campaign");
        assert_eq!(s.level(look).unwrap(), level);
        spent = spent.checked_add(level).unwrap();
        assert_eq!(spent, s.spent(i).unwrap());
    }
    assert_eq!(spent, r(1, 24));
    eprintln!("five disjoint single-use groups spent {spent:?} in one campaign");
    // alpha (1 - 1/(k+1)) for every k.
    for k in 1..=12u32 {
        let closed = r(1, 20)
            .checked_mul(r(1, 1).checked_sub(r(1, u128::from(k) + 1)).unwrap())
            .unwrap();
        assert_eq!(s.spent(k).unwrap(), closed, "k = {k}");
    }
    // 1/24 rounds to 0.0417; five uncorrected level-0.05 looks give 1 - 0.95^5 = 0.2262.
    let to_4dp =
        |q: Rational| (q.num * 10_000 * 2 + q.den.get() as i128) / (2 * q.den.get() as i128);
    assert_eq!(to_4dp(s.spent(5).unwrap()), 417);
    let survive = (0..5).fold(r(1, 1), |acc, _| acc.checked_mul(r(19, 20)).unwrap());
    let uncorrected = r(1, 1).checked_sub(survive).unwrap();
    assert_eq!(uncorrected, r(723_901, 3_200_000));
    assert_eq!(to_4dp(uncorrected), 2262);
    assert!(s.spent(5).unwrap() < uncorrected);
}

#[test]
fn shared_upstream_same_partition() {
    let validate_nei = manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(5));
    let lin = roles::lineage(&[validate_nei]);
    assert!(lin[&id(NEI)].contains(&id(FORM54)));
    let s = || slice(&["TX"], &[2024], &[]);
    let split = plan(
        1,
        vec![
            assign(FORM54, s(), "base", Role::Calibrate),
            assign(NEI, s(), "base", Role::Validate),
        ],
    );
    let e = errs(roles::validate(&split, &lin));
    assert!(
        matches!(&e[..], [RoleError::SharedUpstream { .. }]),
        "{e:?}"
    );
    // Without the declared upstream the same plan passes: the lineage is what forbids it.
    assert_eq!(roles::validate(&split, &BTreeMap::new()), Ok(()));
    // With both in one partition (same role) it passes.
    let together = plan(
        1,
        vec![
            assign(FORM54, s(), "base", Role::Validate),
            assign(NEI, s(), "base", Role::Validate),
        ],
    );
    assert_eq!(roles::validate(&together, &lin), Ok(()));
}

#[test]
fn shared_upstream_closure_follows_only_declared_ancestors() {
    let report = |source, parents: &[&str]| {
        let mut m = manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(5));
        m.slices[0].source = id(source);
        m.shared_upstream = parents.iter().map(|s| id(s)).collect();
        m.sealed()
    };
    let mirror = "SRC-US-061";
    let copy = "SRC-US-062";
    let unrelated = "SRC-US-063";
    let split = |a, b| {
        plan(
            1,
            vec![
                assign(a, slice(&["TX"], &[2024], &[]), "base", Role::Calibrate),
                assign(
                    b,
                    slice(&["TX"], &[2024], &["48201"]),
                    "base",
                    Role::Validate,
                ),
            ],
        )
    };
    let mut lin = roles::lineage(&[
        report(mirror, &[NEI]),
        report(NEI, &[FORM54]),
        report(copy, &[FORM54]),
        report("SRC-US-064", &[mirror, unrelated]),
    ]);
    for (a, b) in [(mirror, FORM54), (FORM54, mirror), (mirror, copy)] {
        assert_eq!(
            roles::validate(&split(a, b), &lin),
            Err(vec![RoleError::SharedUpstream {
                sources: (id(a), id(b)),
                regime: RegimeId("base".into())
            }])
        );
    }
    // A mirror cycle cannot hide a common ancestor or join two otherwise
    // unrelated inputs to a common downstream report.
    lin.get_mut(&id(NEI)).unwrap().insert(id(mirror));
    assert!(matches!(
        errs(roles::validate(&split(copy, mirror), &lin)).as_slice(),
        [RoleError::SharedUpstream { .. }]
    ));
    assert_eq!(roles::validate(&split(mirror, unrelated), &lin), Ok(()));
    let mut control = split(mirror, FORM54);
    control.assignments[1].regime = RegimeId("other".into());
    assert_eq!(roles::validate(&control, &lin), Ok(()));
    control.assignments[1].regime = RegimeId("base".into());
    control.assignments[1].slice.years = vec![2025];
    assert_eq!(roles::validate(&control, &lin), Ok(()));
    eprintln!("ancestor, shared root and cycle blocked splits, disjoint controls admitted");
}

#[test]
fn rotation_keeps_exposure() {
    let old = manifest(HoldoutPurpose::SealedValidate, &["48201", "48113"], Some(5));
    let mut ledger = ExposureLedger::default();
    assert_eq!(ledger.charge(&old, 1), Ok(1));
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    // An exact resume of request 2 is no extra look.
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    // Rotate: drop one county, add an untouched one. A new HoldoutId…
    let mut rotated = old.clone();
    rotated.slices[0].selector.groups = vec![GroupId("48113".into()), GroupId("48029".into())];
    let rotated = rotated.sealed();
    assert_ne!(rotated.id, old.id);
    assert_eq!(holdout::validate(&rotated), Ok(()));
    // …keeps the shared group's history; the new group starts untouched.
    let e = ledger.exposure(&rotated);
    assert_eq!(e[&GroupId("48113".into())], 2);
    assert_eq!(e[&GroupId("48029".into())], 0);
    // Request 2 again, against the rotated manifest: not a resume, since it would read 48029,
    // which request 2 never charged. Refused, and nothing moves in either manifest's groups.
    let before = (ledger.exposure(&old), ledger.exposure(&rotated));
    let reused = ledger.charge(&rotated, 2);
    let after = (ledger.exposure(&old), ledger.exposure(&rotated));
    eprintln!("rotated/2: {reused:?}; exposure before {before:?}; after {after:?}");
    assert_eq!(reused, Err(SealedUseError::RequestReused { request: 2 }));
    assert_eq!(before, after);
    // The old manifest's request 2 is still an exact resume.
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    // The campaign advances while the shared group reaches its own limit.
    assert_eq!(ledger.charge(&rotated, 3), Ok(3));
    assert_eq!(ledger.charge(&rotated, 4), Ok(4));
    assert_eq!(ledger.charge(&rotated, 5), Ok(5));
    assert_eq!(
        ledger.charge(&rotated, 6),
        Err(SealedUseError::Exhausted {
            group: GroupId("48113".into()),
            uses: 5,
            max_uses: 5
        })
    );
    // Non-sealed manifests are not charged.
    let monitor = manifest(HoldoutPurpose::ProspectiveMonitor, &["48201"], None);
    assert!(matches!(
        ledger.charge(&monitor, 7),
        Err(SealedUseError::NotSealed(_))
    ));
}

/// A request index is free again only against the body and groups it was charged with. The
/// mutant this kills answers every repeat of an index from its first look.
#[test]
fn reused_request_needs_the_same_body_and_groups() {
    let old = manifest(HoldoutPurpose::SealedValidate, &["48201", "48113"], Some(5));
    let mut ledger = ExposureLedger::default();
    assert_eq!(ledger.charge(&old, 1), Ok(1));
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    // The same groups under a raised cap: another body, so another identity.
    let mut raised = old.clone();
    raised.max_uses = Some(6);
    let raised = raised.sealed();
    // The same cap over groups request 2 never read.
    let disjoint = manifest(HoldoutPurpose::SealedValidate, &["48029", "48453"], Some(5));
    // The raised cap, still carrying the old identity: the body no longer matches it.
    let mut stale = old.clone();
    stale.max_uses = Some(6);
    assert_eq!(stale.id, old.id);
    for (name, m) in [("raised cap", &raised), ("disjoint groups", &disjoint)] {
        let before = (ledger.exposure(&old), ledger.exposure(m));
        let got = ledger.charge(m, 2);
        let after = (ledger.exposure(&old), ledger.exposure(m));
        eprintln!("{name}/2: {got:?}; exposure before {before:?}; after {after:?}");
        assert_eq!(
            got,
            Err(SealedUseError::RequestReused { request: 2 }),
            "{name}"
        );
        assert_eq!(before, after, "{name}: a refused request charged something");
    }
    // A stale identity is refused for any request, new or charged, before anything is read.
    for request in [2, 3] {
        let before = ledger.exposure(&old);
        let got = ledger.charge(&stale, request);
        eprintln!("stale/{request}: {got:?}; exposure before {before:?}");
        assert_eq!(
            got,
            Err(SealedUseError::Unsealed {
                carried: old.id,
                body: stale.body_id()
            })
        );
        assert_eq!(
            ledger.exposure(&old),
            before,
            "stale/{request} charged something"
        );
    }
    // None of that disturbed the charged requests or the next look.
    assert_eq!(ledger.charge(&old, 1), Ok(1));
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    assert_eq!(ledger.charge(&old, 3), Ok(3));
    assert_eq!(ledger.charge(&disjoint, 4), Ok(4));
    assert_eq!(ledger.charge(&old, 2), Ok(2));
    assert_eq!(ledger.charge(&disjoint, 4), Ok(4));
    let (e, d) = (ledger.exposure(&old), ledger.exposure(&disjoint));
    eprintln!("final exposure {e:?}, disjoint {d:?}");
    assert_eq!(
        (e[&GroupId("48201".into())], e[&GroupId("48113".into())]),
        (3, 3)
    );
    assert_eq!(
        (d[&GroupId("48029".into())], d[&GroupId("48453".into())]),
        (1, 1)
    );
}

#[test]
fn resealed_invalid_manifest_never_charges_or_resumes() {
    let old = manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(5));
    let mut ledger = ExposureLedger::default();
    assert_eq!(ledger.charge(&old, 7), Ok(1));
    let mut missing = old.clone();
    missing.slices.clear();
    let mut overlap = old.clone();
    overlap.slices.push(old.slices[0].clone());
    let mut bad_alpha = old.clone();
    bad_alpha.alpha.num = bad_alpha.alpha.den;
    let before = ledger.clone();
    for m in [
        missing.sealed(),
        overlap.sealed(),
        bad_alpha.sealed(),
        manifest(HoldoutPurpose::SealedValidate, &[], Some(5)),
        manifest(HoldoutPurpose::SealedValidate, &["48201", " "], Some(5)),
        manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(0)),
    ] {
        let errors = errs(holdout::validate(&m));
        for request in [7, 8] {
            assert_eq!(
                ledger.charge(&m, request),
                Err(SealedUseError::InvalidManifest(errors.clone()))
            );
            assert_eq!(ledger, before);
        }
        eprintln!("refused on both new request and resume without mutation: {errors:?}");
    }
    assert_eq!(ledger.charge(&old, 8), Ok(2));
}

#[test]
fn rotation_cannot_unretire_a_group_or_replace_the_schedule() {
    let old = manifest(HoldoutPurpose::SealedValidate, &["48201"], Some(1));
    let mut ledger = ExposureLedger::default();
    assert_eq!(ledger.charge(&old, 19), Ok(1));
    let before = ledger.clone();
    for cap in [Some(5), None] {
        let mixed = manifest(HoldoutPurpose::SealedValidate, &["48029", "48201"], cap);
        assert_eq!(
            ledger.charge(&mixed, 22),
            Err(SealedUseError::Exhausted {
                group: GroupId("48201".into()),
                uses: 1,
                max_uses: 1
            })
        );
        assert_eq!(ledger, before, "the untouched first group was charged");
    }
    let mut fresh = manifest(HoldoutPurpose::SealedValidate, &["48029"], Some(1));
    fresh.alpha.num = 2;
    assert_eq!(
        ledger.charge(&fresh.clone().sealed(), 22),
        Err(SealedUseError::ScheduleMismatch)
    );
    assert_eq!(ledger, before);
    fresh.alpha.den = 40; // 2/40 and 1/20 are the same schedule.
    assert_eq!(ledger.charge(&fresh.sealed(), 22), Ok(2));
    assert_eq!(ledger.charge(&old, 19), Ok(1));
    eprintln!("retirement and alpha survived a rotation, exact resume remained free");
}

#[test]
fn strictest_accepted_ceiling_follows_the_group_across_rotations() {
    let mut ledger = ExposureLedger::default();
    let first = manifest(HoldoutPurpose::SealedValidate, &["48113"], Some(4));
    let tight = manifest(HoldoutPurpose::SealedValidate, &["48113"], Some(2));
    let other = manifest(HoldoutPurpose::SealedValidate, &["48029"], Some(1));
    let unlimited = manifest(HoldoutPurpose::SealedValidate, &["48001", "48113"], None);
    assert_eq!(ledger.charge(&first, 90), Ok(1));
    assert_eq!(ledger.charge(&tight, 40), Ok(2));
    assert_eq!(ledger.charge(&other, 10), Ok(3));
    let before = ledger.clone();
    for m in [&first, &unlimited] {
        assert_eq!(
            ledger.charge(m, 20),
            Err(SealedUseError::Exhausted {
                group: GroupId("48113".into()),
                uses: 2,
                max_uses: 2,
            })
        );
        assert_eq!(ledger, before);
    }
    assert_eq!(ledger.charge(&tight, 40), Ok(2));
    let fresh = manifest(HoldoutPurpose::SealedValidate, &["48001"], None);
    assert_eq!(ledger.charge(&fresh, 20), Ok(4));
    eprintln!(
        "4 to 2 survived an intervening cap of 1 on a disjoint group. Both refusals left look 4 free."
    );
}
