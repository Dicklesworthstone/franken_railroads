//! BD-0014 unit tests 1–14: refusal registry validation, generated artifact parity,
//! PO-CAB-4/PO-CAB-5/PO-KERN-16 invariants, RC-608/RC-610 distinction, retry classes,
//! exhaustive native-error adapters, upstream-error sanitization and catalogue totality.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::crs::CrsFault;
use frr_core::digest::Digest;
use frr_core::ids::{
    AnchorRef, BeliefRev, ClaimId, ClaimRef, CompanyId, DeskId, DistrictId, FieldPath, PrincipalId,
    SchemaId, SnapshotRef, WorldGeneration, WorldId,
};
use frr_core::key::{DpKey, LegalCiteRef, PolicyRevision, Sha256, SnapshotId};
use frr_core::money::MoneyFault;
use frr_core::refusal::{
    self, ActorAnchor, Anchor, ExitCode, IntoNativeRefusal, NativeErrorContext,
    NativeRefusalMapping, ProposalPatch, PublicRefusal, RULE_DUPLICATE_CODE,
    RULE_DUPLICATE_MEANING, RULE_FAMILY_DIGIT, RULE_FORBIDDEN_EXIT, RULE_ONE_EXIT,
    RULE_PRIVATE_FAMILY, RULE_TOMBSTONE_REUSE, RankedRepair, RcCode, RcFamily, Refusal,
    RefusalBasis, RefusalCode, RefusalError, RefusalRegistry, Repair, RepairRef, RetryClass,
    RuleRef, refusal_from_native, validate_actor_list,
};
use frr_core::time::calendar::CalendarFault;
use frr_core::time::{Tick, TickInterval, UtcMillis};

const COMMITTED_CATALOGUE_RS: &str = include_str!("../src/refusal/catalogue_gen.rs");
const COMMITTED_EXIT_TABLE_MD: &str = include_str!("../../../docs/refusals_exit_table.md");
const COMMITTED_FAMILY_TABLE_MD: &str = include_str!("../../../docs/refusals_family_table.md");
const COMMITTED_DOC_MD: &str = include_str!("../../../docs/refusals.md");
const COMMITTED_SURFACES_TOML: &str = include_str!("../../../docs/refusals_surfaces.toml");

fn seeded_registry() -> RefusalRegistry {
    RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("committed registries/refusals.toml must validate cleanly")
}

/// BD-0014 test 1: seeded `registries/refusals.toml` loads and validates cleanly;
/// every row has one family, one exit (or none for 7xx) and one retry class, and
/// its hundreds digit equals its declared D8 family.
#[test]
fn registry_loads_and_validates() {
    let reg = seeded_registry();
    assert_eq!(reg.schema_version, 1);
    assert_eq!(reg.families.len(), 8);
    assert_eq!(reg.tombstones.len(), 3);
    assert_eq!(reg.reserved_blocks.len(), 3);
    assert_eq!(
        reg.rows.len(),
        92,
        "expected all 92 seeded BD-0014 active codes"
    );

    for (&num, row) in &reg.rows {
        assert_eq!(row.code.raw(), num);
        assert_eq!(
            row.code.hundreds(),
            row.family.hundreds(),
            "{} hundreds digit must match family {}",
            row.code,
            row.family
        );
        if row.family.is_private() {
            assert_eq!(row.exit, None, "7xx {} must have no exit code", row.code);
            assert!(
                row.disclosure.iter().all(|d| !d.is_actor_facing()),
                "7xx {} must never disclose to actor/caller",
                row.code
            );
        } else {
            let exit = row.exit.expect("non-7xx code must carry an exit");
            assert!(
                (3..=9).contains(&exit.0),
                "{} exit {} must lie in 3..=9",
                row.code,
                exit.0
            );
        }
        assert!(
            reg.repair_schemas.contains_key(&row.repair_schema),
            "{} repair_schema `{}` must resolve",
            row.code,
            row.repair_schema
        );
    }

    // Exercise the shared BD-0014 value types compile and round-trip cleanly.
    let rule = RuleRef::new("§31.6/RC-608").expect("rule ref");
    let repair_ref = RepairRef::from_digest(Digest::hash(b"repair-1"));
    let mut replace = BTreeMap::new();
    replace.insert(FieldPath("proposal.tick".to_owned()), vec![1, 2, 3]);
    let patch = ProposalPatch {
        schema: SchemaId::new("frr.action", 1).expect("schema"),
        replace,
    };
    let anchor = Anchor {
        belief_rev: BeliefRev(7),
        snapshot: Some(SnapshotRef::from_digest(Digest::hash(b"snap"))),
    };
    let repair = Repair {
        reference: repair_ref,
        rank: 1,
        proposer: PrincipalId::new(42),
        dp: DpKey {
            world: WorldId::new(1),
            generation: WorldGeneration(1),
            raised_at: Tick::new(100),
            priority: 1,
            company: CompanyId::new(1),
            desk: DeskId::Crew(DistrictId::new(1)),
            seq: 1,
        },
        proposal: Digest::hash(b"prop"),
        anchor,
        patch,
        why: "refresh belief".to_owned(),
        est_effect: Some(ClaimRef::new(ClaimId::from_digest(Digest::hash(b"claim")))),
    };
    let basis = vec![
        RefusalBasis::Legal {
            cite: LegalCiteRef::new_checked(Digest::hash(b"49-cfr-228")),
        },
        RefusalBasis::Contractual {
            terms: SnapshotId(Sha256([0x11; 32])),
            clause: "section 4.2".to_owned(),
        },
        RefusalBasis::Proprietary {
            holder: "Carrier A".to_owned(),
            terms: None,
        },
        RefusalBasis::ProjectPolicy {
            policy: PolicyRevision {
                policy: Digest::hash(b"od-06"),
                revision: 1,
            },
        },
    ];
    let code: RcCode = RefusalCode::RC_608;
    let r = Refusal {
        code,
        exit: ExitCode::CONFLICT,
        family: RcFamily::GymProtocol,
        retry: RetryClass::AfterRefresh,
        message: "stale belief".to_owned(),
        binding_rule: rule.clone(),
        as_of: TickInterval::new(Tick::new(0), Tick::new(100)).unwrap(),
        basis,
        repairs: vec![repair],
        refs: vec![],
    };
    assert_eq!(r.code, RefusalCode::RC_608);
    let pub_r = PublicRefusal::new(
        RefusalCode::RC_608,
        rule,
        ActorAnchor::new(
            AnchorRef::from_digest(Digest::hash(b"anc")),
            UtcMillis::new(1000),
        ),
        vec![RankedRepair::new(
            repair_ref,
            1,
            Digest::hash(b"prop"),
            "refresh",
        )],
    )
    .expect("actor-visible public refusal");
    assert_eq!(pub_r.code(), RefusalCode::RC_608);

    eprintln!(
        "registry_loads_and_validates: validated {} active codes, 8 D8 families, 3 tombstones, 3 reserved blocks",
        reg.rows.len()
    );
}

/// BD-0014 test 2: regenerating the compiled catalogue, §31.6 exit table, §31.7 family table,
/// documentation page and surface lists produces an empty byte diff against the committed files.
#[test]
fn exit_table_regenerates_empty_diff() {
    let reg = seeded_registry();
    let artifacts = reg.generate_artifacts().expect("generate artifacts");
    assert_eq!(
        artifacts.catalogue_rs, COMMITTED_CATALOGUE_RS,
        "catalogue_gen.rs drifted from registries/refusals.toml"
    );
    assert_eq!(
        artifacts.exit_table_md, COMMITTED_EXIT_TABLE_MD,
        "docs/refusals_exit_table.md drifted from registries/refusals.toml"
    );
    assert_eq!(
        artifacts.family_table_md, COMMITTED_FAMILY_TABLE_MD,
        "docs/refusals_family_table.md drifted from registries/refusals.toml"
    );
    assert_eq!(
        artifacts.doc_md, COMMITTED_DOC_MD,
        "docs/refusals.md drifted from registries/refusals.toml"
    );
    assert_eq!(
        artifacts.surfaces_toml, COMMITTED_SURFACES_TOML,
        "docs/refusals_surfaces.toml drifted from registries/refusals.toml"
    );
    eprintln!(
        "exit_table_regenerates_empty_diff: all 5 generated outputs byte-identical to committed files"
    );
}

/// BD-0014 test 3: a fixture registry where one code carries two exits fails with `refusal/one-exit`.
#[test]
fn planted_two_exits_fails() {
    let planted = refusal::REFUSALS_TOML.replacen(
        "code = 608\nfamily = \"GymProtocol\"\nmeaning = \"Commit attempted against a stale actor belief revision; refresh belief state and prepare a fresh proposal.\"\nexit = 6",
        "code = 608\nfamily = \"GymProtocol\"\nmeaning = \"Commit attempted against a stale actor belief revision; refresh belief state and prepare a fresh proposal.\"\nexit = [6, 3]",
        1,
    );
    assert_ne!(planted, refusal::REFUSALS_TOML, "plant must edit RC-608");
    let errs = RefusalRegistry::parse_and_validate(&planted)
        .expect_err("code carrying two exits must fail validation");
    assert_eq!(errs.len(), 1, "expected exactly 1 violation, got {errs:#?}");
    assert_eq!(errs[0].rule, RULE_ONE_EXIT);
    eprintln!(
        "planted_two_exits_fails: rejected two-exit RC-608 with rule `{}`",
        errs[0].rule
    );
}

/// BD-0014 test 4: one code with two meanings and two rows with the same number both fail.
#[test]
fn planted_duplicate_meaning_fails() {
    let two_meanings = refusal::REFUSALS_TOML.replacen(
        "meaning = \"Unregistered datum or coordinate-epoch mix without a registered transform.\"",
        "meaning = [\"meaning one\", \"meaning two\"]",
        1,
    );
    let errs1 = RefusalRegistry::parse_and_validate(&two_meanings)
        .expect_err("one code with two meanings must fail");
    assert!(
        errs1.iter().any(|v| v.rule == RULE_DUPLICATE_MEANING),
        "expected {RULE_DUPLICATE_MEANING}, got {errs1:#?}"
    );

    let dup_row = format!(
        "{}\n[[refusal]]\ncode = 106\nfamily = \"Domain\"\nmeaning = \"Duplicate second meaning for RC-106.\"\nexit = 3\nretry = {{ kind = \"never\" }}\ncontexts = [\"load\"]\ndisclosure = [\"actor\"]\nrepair_schema = \"none\"\nowner = \"§12\"\nsources = []\nstatus = \"active\"\n",
        refusal::REFUSALS_TOML
    );
    let errs2 =
        RefusalRegistry::parse_and_validate(&dup_row).expect_err("duplicate code row must fail");
    assert!(
        errs2.iter().any(|v| v.rule == RULE_DUPLICATE_CODE),
        "expected {RULE_DUPLICATE_CODE}, got {errs2:#?}"
    );
    assert!(
        errs2.iter().any(|v| v.rule == RULE_DUPLICATE_MEANING),
        "expected {RULE_DUPLICATE_MEANING}, got {errs2:#?}"
    );
    eprintln!(
        "planted_duplicate_meaning_fails: rejected multi-meaning row and duplicate-number row"
    );
}

/// BD-0014 test 5: exit 1 and a code-bearing row with exit 2 are both rejected (PO-CAB-4, CV-3).
#[test]
fn planted_exit_one_fails() {
    assert_eq!(
        ExitCode::new_checked(1),
        Err(RefusalError::ForbiddenExitCode(1))
    );

    let exit_one = refusal::REFUSALS_TOML.replacen("exit = 3", "exit = 1", 1);
    let errs1 =
        RefusalRegistry::parse_and_validate(&exit_one).expect_err("exit 1 row must be rejected");
    assert!(
        errs1.iter().any(|v| v.rule == RULE_FORBIDDEN_EXIT),
        "expected {RULE_FORBIDDEN_EXIT} for exit 1, got {errs1:#?}"
    );

    let exit_two = refusal::REFUSALS_TOML.replacen("exit = 3", "exit = 2", 1);
    let errs2 = RefusalRegistry::parse_and_validate(&exit_two)
        .expect_err("code-bearing row with exit 2 must be rejected");
    assert!(
        errs2.iter().any(|v| v.rule == RULE_FORBIDDEN_EXIT),
        "expected {RULE_FORBIDDEN_EXIT} for exit 2, got {errs2:#?}"
    );
    eprintln!("planted_exit_one_fails: rejected exit 1 (PO-CAB-4) and coded exit 2 (CV-3)");
}

/// BD-0014 test 6: active rows on tombstones RC-706, RC-521, RC-140 (naming successor) and
/// on every unassigned block (RC-222..229, RC-416..419, RC-735..739) are rejected.
#[test]
fn tombstone_reuse_fails() {
    for (code, family, exit_line, expected_succ) in [
        (706u16, "PrivateActuation", "", "RC-720"),
        (521u16, "Integrity", "exit = 8\n", "RC-730"),
        (140u16, "Domain", "exit = 3\n", "RC-415"),
    ] {
        let disc = if family == "PrivateActuation" {
            "[\"evaluator\"]"
        } else {
            "[\"actor\"]"
        };
        let planted = format!(
            "{}\n[[refusal]]\ncode = {code}\nfamily = \"{family}\"\nmeaning = \"Planted tombstone reuse.\"\n{exit_line}retry = {{ kind = \"never\" }}\ncontexts = [\"load\"]\ndisclosure = {disc}\nrepair_schema = \"none\"\nowner = \"§31\"\nsources = []\nstatus = \"active\"\n",
            refusal::REFUSALS_TOML
        );
        let errs = RefusalRegistry::parse_and_validate(&planted)
            .expect_err("tombstone reuse must be rejected");
        assert!(
            errs.iter()
                .any(|v| v.rule == RULE_TOMBSTONE_REUSE && v.detail.contains(expected_succ)),
            "tombstone RC-{code:03} must fail {RULE_TOMBSTONE_REUSE} naming {expected_succ}: {errs:#?}"
        );
    }

    for (code, family, exit_line, disc) in [
        (222u16, "Evidence", "exit = 3\n", "[\"actor\"]"),
        (229u16, "Evidence", "exit = 3\n", "[\"actor\"]"),
        (416u16, "SafetySemantic", "exit = 7\n", "[\"actor\"]"),
        (419u16, "SafetySemantic", "exit = 7\n", "[\"actor\"]"),
        (735u16, "PrivateActuation", "", "[\"evaluator\"]"),
        (739u16, "PrivateActuation", "", "[\"evaluator\"]"),
    ] {
        let planted = format!(
            "{}\n[[refusal]]\ncode = {code}\nfamily = \"{family}\"\nmeaning = \"Planted reserved block reuse.\"\n{exit_line}retry = {{ kind = \"never\" }}\ncontexts = [\"load\"]\ndisclosure = {disc}\nrepair_schema = \"none\"\nowner = \"§31\"\nsources = []\nstatus = \"active\"\n",
            refusal::REFUSALS_TOML
        );
        let errs = RefusalRegistry::parse_and_validate(&planted)
            .expect_err("reserved block code must be rejected");
        assert!(
            errs.iter().any(|v| v.rule == RULE_TOMBSTONE_REUSE),
            "reserved code RC-{code:03} must fail {RULE_TOMBSTONE_REUSE}: {errs:#?}"
        );
    }
    eprintln!(
        "tombstone_reuse_fails: rejected RC-706/521/140 (naming successors) and reserved blocks 222..229, 416..419, 735..739"
    );
}

/// BD-0014 test 7: a row numbered 4nn declared `Integrity` fails `refusal/family-digit`.
#[test]
fn family_digit_mismatch_fails() {
    let planted = format!(
        "{}\n[[refusal]]\ncode = 499\nfamily = \"Integrity\"\nmeaning = \"Mismatched family digit.\"\nexit = 8\nretry = {{ kind = \"never\" }}\ncontexts = [\"proposal\"]\ndisclosure = [\"actor\"]\nrepair_schema = \"none\"\nowner = \"§31\"\nsources = []\nstatus = \"active\"\n",
        refusal::REFUSALS_TOML
    );
    let errs = RefusalRegistry::parse_and_validate(&planted)
        .expect_err("499 declared Integrity must fail family digit check");
    assert!(
        errs.iter().any(|v| v.rule == RULE_FAMILY_DIGIT),
        "expected {RULE_FAMILY_DIGIT}, got {errs:#?}"
    );
    eprintln!("family_digit_mismatch_fails: rejected RC-499 declared Integrity");
}

/// BD-0014 test 8: zero 7xx codes in actor lists, `PublicRefusal::new` rejects 7xx, and a
/// fixture marking RC-720 actor-visible fails `refusal/private-family` (PO-KERN-16).
#[test]
fn private_not_rendered_to_actor() {
    let actor_codes = refusal::actor_refusal_codes();
    assert!(!actor_codes.is_empty());
    validate_actor_list(actor_codes).expect("compiled actor list must contain zero 7xx codes");
    for &c in actor_codes {
        assert_ne!(
            c.hundreds(),
            7,
            "7xx code {c} leaked into actor_refusal_codes"
        );
    }

    // Parse committed generated surfaces TOML and confirm actor/caller channels have zero 7xx.
    let surfaces: toml::Table = COMMITTED_SURFACES_TOML
        .parse()
        .expect("parse surfaces toml");
    for tbl in surfaces["surface"].as_array().unwrap() {
        let ch = tbl["channel"].as_str().unwrap();
        let actor_facing = tbl["actor_facing"].as_bool().unwrap();
        let codes = tbl["codes"].as_array().unwrap();
        if actor_facing {
            for code in codes {
                let s = code.as_str().unwrap();
                assert!(
                    !s.starts_with("RC-7"),
                    "7xx code {s} leaked into actor-facing surface `{ch}`"
                );
            }
        }
    }

    // PublicRefusal refuses RC-720 at construction.
    let pub_err = PublicRefusal::new(
        RefusalCode::RC_720,
        RuleRef::new("§20").unwrap(),
        ActorAnchor::new(
            AnchorRef::from_digest(Digest::hash(b"a")),
            UtcMillis::new(0),
        ),
        vec![],
    );
    assert_eq!(
        pub_err,
        Err(RefusalError::PrivateCodeDisclosedToActor(
            RefusalCode::RC_720
        ))
    );

    // Planted fixture marking RC-720 actor-visible fails with refusal/private-family.
    let planted = refusal::REFUSALS_TOML.replacen(
        "code = 720\nfamily = \"PrivateActuation\"\nmeaning = \"Private actuation triggered the hours-of-service must-stop guard on actual duty for a granted movement.\"\nretry = { kind = \"never\" }\ncontexts = [\"actuation\"]\ndisclosure = [\"evaluator\", \"trainer\"]",
        "code = 720\nfamily = \"PrivateActuation\"\nmeaning = \"Private actuation triggered the hours-of-service must-stop guard on actual duty for a granted movement.\"\nretry = { kind = \"never\" }\ncontexts = [\"actuation\"]\ndisclosure = [\"actor\", \"evaluator\", \"trainer\"]",
        1,
    );
    assert_ne!(planted, refusal::REFUSALS_TOML, "plant must edit RC-720");
    let errs = RefusalRegistry::parse_and_validate(&planted)
        .expect_err("actor-visible RC-720 must fail validation");
    assert_eq!(errs.len(), 1, "expected 1 violation, got {errs:#?}");
    assert_eq!(errs[0].rule, RULE_PRIVATE_FAMILY);
    eprintln!(
        "private_not_rendered_to_actor: verified 0 7xx codes in actor surfaces and rejected planted actor-visible RC-720"
    );
}

/// BD-0014 test 9: RC-608 (stale belief, exit 6, after_refresh) and RC-610 (fork before
/// frontier, exit 3, not after_refresh) have distinct exits, retry classes, messages and doc entries.
#[test]
fn rc608_rc610_distinct() {
    let r608 = refusal::row(RefusalCode::RC_608).expect("RC-608 registered");
    let r610 = refusal::row(RefusalCode::RC_610).expect("RC-610 registered");

    assert_eq!(r608.family, RcFamily::GymProtocol);
    assert_eq!(r608.exit, Some(ExitCode::CONFLICT));
    assert_eq!(r608.retry, RetryClass::AfterRefresh);

    assert_eq!(r610.family, RcFamily::GymProtocol);
    assert_eq!(r610.exit, Some(ExitCode::REFUSAL));
    assert_ne!(r610.retry, RetryClass::AfterRefresh);
    assert_eq!(r610.retry, RetryClass::Never);

    assert_ne!(r608.meaning, r610.meaning);
    assert_ne!(r608.repair_schema, r610.repair_schema);

    let line608 = COMMITTED_DOC_MD
        .lines()
        .find(|l| l.starts_with("| RC-608 |"))
        .expect("RC-608 doc row");
    let line610 = COMMITTED_DOC_MD
        .lines()
        .find(|l| l.starts_with("| RC-610 |"))
        .expect("RC-610 doc row");
    assert!(line608.contains("| 6 | after_refresh |"));
    assert!(line610.contains("| 3 | never |"));
    assert_ne!(line608, line610);
    eprintln!(
        "rc608_rc610_distinct: verified RC-608 (exit 6, after_refresh) vs RC-610 (exit 3, never) distinct in catalogue and docs"
    );
}

/// BD-0014 test 10: retry classes and exit 9 match all §31.6/§31.7 examples verbatim.
#[test]
fn retry_classes_match_examples() {
    let get = |n: u16| refusal::row(RefusalCode::from_registered(n).expect("registered")).unwrap();

    for n in [313u16, 608] {
        assert_eq!(
            get(n).retry,
            RetryClass::AfterRefresh,
            "RC-{n:03} must be after_refresh"
        );
    }
    for n in [612u16, 613, 614, 617] {
        assert!(
            matches!(get(n).retry, RetryClass::After { ms } if ms > 0),
            "RC-{n:03} must be after{{ms}}, got {:?}",
            get(n).retry
        );
    }
    for n in [609u16, 615, 314] {
        assert_eq!(get(n).retry, RetryClass::Never, "RC-{n:03} must be never");
    }
    assert_eq!(get(314).exit, Some(ExitCode::INDETERMINATE));
    assert_eq!(get(612).exit, Some(ExitCode::DEGRADED));
    assert_eq!(get(617).exit, Some(ExitCode::DEGRADED));
    assert_eq!(get(613).exit, Some(ExitCode::IO));
    assert_eq!(get(609).exit, Some(ExitCode::CONFLICT));
    assert_eq!(get(614).exit, Some(ExitCode::CONFLICT));
    assert_eq!(get(615).exit, Some(ExitCode::CONFLICT));
    assert_eq!(get(616).exit, Some(ExitCode::CONFLICT));
    assert_eq!(get(840).exit, Some(ExitCode::SAFETY_AUTH));
    assert_eq!(get(843).exit, Some(ExitCode::SAFETY_AUTH));
    eprintln!("retry_classes_match_examples: verified all retry classes and special exit codes");
}

/// BD-0014 test 11: exhaustive native-error adapters map the 4 registered core faults to
/// RC-532, RC-530, RC-531 and RC-106, and keep pending variants as `PendingRegistryReview`
/// (never collapsed into RC-525 by a wildcard arm; killed by `mut-refusal-wildcard-adapter`).
#[test]
fn adapter_mapping_exhaustive() {
    assert_eq!(
        MoneyFault::RegistryAlias.map_refusal(),
        NativeRefusalMapping::Registered(RefusalCode::RC_532)
    );
    assert_eq!(
        CalendarFault::UndeclaredScale.map_refusal(),
        NativeRefusalMapping::Registered(RefusalCode::RC_530)
    );
    assert_eq!(
        CalendarFault::LeapSecondLabel.map_refusal(),
        NativeRefusalMapping::Registered(RefusalCode::RC_531)
    );
    assert_eq!(
        CrsFault::DatumMixWithoutTransform.map_refusal(),
        NativeRefusalMapping::Registered(RefusalCode::RC_106)
    );

    // Every non-registered native variant must map explicitly to PendingRegistryReview,
    // never silently swallowed into RC-525 by a wildcard arm.
    for fault in [
        MoneyFault::Overflow,
        MoneyFault::CurrencyMismatch,
        MoneyFault::RateDirectionMismatch,
        MoneyFault::MissingRate,
        MoneyFault::InexactRounding,
    ] {
        assert!(
            matches!(
                fault.map_refusal(),
                NativeRefusalMapping::PendingRegistryReview { .. }
            ),
            "{fault:?} must stay PendingRegistryReview, not wildcard-mapped"
        );
    }
    for fault in [
        CalendarFault::UnknownZoneRules,
        CalendarFault::AmbiguousLocalTime,
        CalendarFault::NonexistentLocalTime,
        CalendarFault::OutsideRuleRevision,
    ] {
        assert!(
            matches!(
                fault.map_refusal(),
                NativeRefusalMapping::PendingRegistryReview { .. }
            ),
            "{fault:?} must stay PendingRegistryReview, not wildcard-mapped"
        );
    }
    for fault in [
        CrsFault::UnregisteredFrame,
        CrsFault::UnknownProjection,
        CrsFault::MissingEpoch,
    ] {
        assert!(
            matches!(
                fault.map_refusal(),
                NativeRefusalMapping::PendingRegistryReview { .. }
            ),
            "{fault:?} must stay PendingRegistryReview, not wildcard-mapped"
        );
    }
    eprintln!(
        "adapter_mapping_exhaustive: verified MoneyFault->RC-532, CalendarFault->RC-530/531, CrsFault->RC-106 and explicit pending arms"
    );
}

/// BD-0014 test 12: raw upstream error strings (paths, SQL, provider internals) carried on a
/// native error context never enter the produced `Refusal`'s `message` or `basis`.
#[test]
fn raw_upstream_error_not_in_message() {
    let secret_upstream = "postgres://admin:s3cr3t@internal-db:5432/prod SELECT * FROM /etc/shadow";
    let interval = TickInterval::new(Tick::new(10), Tick::new(20)).unwrap();
    let rule = RuleRef::new("§32/adapter").unwrap();

    let r_money = refusal_from_native(
        &NativeErrorContext::new(MoneyFault::RegistryAlias, Some(secret_upstream.to_owned())),
        rule.clone(),
        interval,
        vec![],
        vec![],
        vec![],
    )
    .expect("RC-532 refusal");
    assert_eq!(r_money.code, RefusalCode::RC_532);
    assert_eq!(r_money.exit, ExitCode::INTEGRITY);
    assert!(!r_money.message.contains("postgres"));
    assert!(!r_money.message.contains("s3cr3t"));
    assert!(!r_money.message.contains("/etc/shadow"));
    assert!(r_money.basis.is_empty());

    let r_crs = refusal_from_native(
        &NativeErrorContext::new(
            CrsFault::DatumMixWithoutTransform,
            Some(secret_upstream.to_owned()),
        ),
        rule,
        interval,
        vec![],
        vec![],
        vec![],
    )
    .expect("RC-106 refusal");
    assert_eq!(r_crs.code, RefusalCode::RC_106);
    assert_eq!(r_crs.exit, ExitCode::REFUSAL);
    assert!(!r_crs.message.contains("SELECT"));
    assert!(!r_crs.message.contains("internal-db"));
    eprintln!(
        "raw_upstream_error_not_in_message: verified zero upstream leakage into Refusal.message and Refusal.basis"
    );
}

/// BD-0014 test 13: every registered code in `registries/refusals.toml` resolves through
/// `frr_core::refusal::row`, and unregistered / tombstoned / reserved numbers return `None`.
#[test]
fn catalogue_lookup_total() {
    let reg = seeded_registry();
    let compiled = refusal::all_rows();
    assert_eq!(compiled.len(), reg.rows.len());

    let mut seen = BTreeSet::new();
    for (&num, spec) in &reg.rows {
        let code = RefusalCode::from_registered(num)
            .unwrap_or_else(|| panic!("RC-{num:03} missing from compiled catalogue"));
        let entry = refusal::row(code).expect("row lookup must succeed");
        assert_eq!(entry.code, spec.code);
        assert_eq!(entry.family, spec.family);
        assert_eq!(entry.exit, spec.exit);
        assert_eq!(entry.retry, spec.retry);
        assert_eq!(entry.meaning, spec.meaning);
        assert!(seen.insert(num));
    }

    // Unregistered, tombstoned and reserved codes must return None.
    for absent in [100u16, 140, 222, 229, 416, 419, 521, 706, 735, 739, 899] {
        let candidate = RefusalCode::new_in_family_range(absent).unwrap();
        assert!(
            refusal::row(candidate).is_none(),
            "absent/tombstoned/reserved RC-{absent:03} must return None"
        );
        assert!(RefusalCode::from_registered(absent).is_none());
    }
    eprintln!(
        "catalogue_lookup_total: verified all {} active codes resolve and 11 unregistered/tombstoned/reserved codes return None",
        compiled.len()
    );
}

/// BD-0014 test 14: verify the non-mutant production `IntoNativeRefusal` adapters contain
/// zero `_ =>` wildcard arms (paired with the §39.6 feature-gated mutant
/// `mut-refusal-wildcard-adapter`, which plants a `_ => RC_525` wildcard and is killed by
/// `adapter_mapping_exhaustive`).
#[test]
fn mutant_wildcard_adapter() {
    let src = include_str!("../src/refusal.rs");
    let not_mut_marker = "#[cfg(not(feature = \"mut-refusal-wildcard-adapter\"))]";
    let blocks: Vec<&str> = src.split(not_mut_marker).skip(1).collect();
    assert_eq!(
        blocks.len(),
        3,
        "expected 3 non-mutant exhaustive IntoNativeRefusal blocks (MoneyFault, CalendarFault, CrsFault)"
    );
    for (idx, block) in blocks.iter().enumerate() {
        let end = block
            .find("\n    }\n}")
            .expect("end of IntoNativeRefusal impl");
        let body = &block[..end];
        assert!(
            !body.contains("_ =>"),
            "production IntoNativeRefusal block #{idx} must contain no wildcard `_ =>` arm"
        );
    }
    eprintln!(
        "mutant_wildcard_adapter: verified all 3 production IntoNativeRefusal impls have zero wildcard arms"
    );
}
