//! BDX-0010 (`frr-877.15`) unit tests 1–8: conversion-surfaced refusal codes (74 active rows),
//! collision resistance (tombstones and unassigned blocks), single-meaning discipline, family-exit
//! enforcement, Table 4 reuse rulings with invariant meaning digests, total hand-off coverage in
//! `registries/refusals_conversion.md`, byte-equal generated outputs, and PO-KERN-16 actor-list
//! exclusion of 7xx private codes.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::Digest;
use frr_core::refusal::{
    self, DisclosureChannel, ExitCode, RULE_DUPLICATE_CODE, RULE_DUPLICATE_MEANING, RULE_ONE_EXIT,
    RULE_TOMBSTONE_REUSE, RcFamily, RefusalCode, RefusalRegistry, RetryClass, validate_actor_list,
};

const COMMITTED_CATALOGUE_RS: &str = include_str!("../src/refusal/catalogue_gen.rs");
const COMMITTED_EXIT_TABLE_MD: &str = include_str!("../../../docs/refusals_exit_table.md");
const COMMITTED_FAMILY_TABLE_MD: &str = include_str!("../../../docs/refusals_family_table.md");
const COMMITTED_DOC_MD: &str = include_str!("../../../docs/refusals.md");
const COMMITTED_SURFACES_TOML: &str = include_str!("../../../docs/refusals_surfaces.toml");
const COMMITTED_HANDOFF_MD: &str = include_str!("../../../registries/refusals_conversion.md");

/// All 74 BDX-0010 conversion-proposed numbers with expected (family, exit, retry).
fn expected_conversion_rows() -> Vec<(u16, RcFamily, ExitCode, RetryClass)> {
    let mut rows = Vec::with_capacity(74);
    for c in 150..=168u16 {
        rows.push((c, RcFamily::Domain, ExitCode::REFUSAL, RetryClass::Never));
    }
    for c in 250..=274u16 {
        let retry = if c == 258 {
            RetryClass::AfterRefresh
        } else {
            RetryClass::Never
        };
        rows.push((c, RcFamily::Evidence, ExitCode::REFUSAL, retry));
    }
    for c in 330..=336u16 {
        rows.push((
            c,
            RcFamily::Authority,
            ExitCode::SAFETY_AUTH,
            RetryClass::Never,
        ));
    }
    for c in 420..=422u16 {
        rows.push((
            c,
            RcFamily::SafetySemantic,
            ExitCode::SAFETY_AUTH,
            RetryClass::Never,
        ));
    }
    for c in 540..=543u16 {
        rows.push((
            c,
            RcFamily::Integrity,
            ExitCode::INTEGRITY,
            RetryClass::Never,
        ));
    }
    for c in 630..=632u16 {
        let retry = if c == 630 {
            RetryClass::Never
        } else {
            RetryClass::AfterRefresh
        };
        rows.push((c, RcFamily::GymProtocol, ExitCode::CONFLICT, retry));
    }
    for c in 860..=872u16 {
        rows.push((
            c,
            RcFamily::Qualification,
            ExitCode::REFUSAL,
            RetryClass::Never,
        ));
    }
    rows
}

/// Rows added after BDX-0010 by an owner ruling, neither seeded by BD-0014 nor converted here.
/// Both are actor- and caller-disclosed:
/// - RC-275 "committed snapshot cannot be interpreted" (BD-0032.1, frr-880.1.1)
/// - RC-618 "environment check failed" (BD-0055, frr-98u.4)
const OWNER_RULING_ROWS: &[u16] = &[275, 618];

/// The 75 BD-0014 seeded actor-facing codes prior to BDX-0010.
const BD0014_ACTOR_CODES: &[u16] = &[
    106, 131, 132, 201, 202, 210, 220, 221, 241, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310,
    311, 312, 313, 314, 320, 321, 322, 323, 401, 402, 403, 404, 405, 406, 407, 410, 411, 412, 413,
    414, 415, 525, 530, 531, 532, 601, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612, 613,
    614, 615, 616, 617, 620, 621, 840, 841, 842, 843, 844, 845, 846, 847, 848, 850, 851, 852,
];

/// Test 1: every Table 1–3 row loads with one family, one exit, one retry class,
/// and hundreds digit equal to its family.
#[test]
fn conversion_rows_validate() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("extended registries/refusals.toml must validate");
    let expected = expected_conversion_rows();
    assert_eq!(expected.len(), 74);
    assert_eq!(reg.rows.len(), 92 + 74 + OWNER_RULING_ROWS.len());

    for (code, fam, exit, retry) in expected {
        let spec = reg
            .rows
            .get(&code)
            .unwrap_or_else(|| panic!("missing BDX-0010 row RC-{code:03}"));
        assert_eq!(spec.code.raw(), code);
        assert_eq!(spec.family, fam, "RC-{code:03} family mismatch");
        assert_eq!(
            spec.code.hundreds(),
            spec.family.hundreds(),
            "RC-{code:03} hundreds digit must match family"
        );
        assert_eq!(spec.exit, Some(exit), "RC-{code:03} exit mismatch");
        assert_eq!(spec.retry, retry, "RC-{code:03} retry mismatch");
        assert!(
            !spec.contexts.is_empty(),
            "RC-{code:03} must list emitting/asserting beads in contexts"
        );
        assert!(
            reg.repair_schemas.contains_key(&spec.repair_schema),
            "RC-{code:03} repair_schema `{}` must resolve",
            spec.repair_schema
        );
        let compiled = refusal::row(RefusalCode::from_registered(code).expect("compiled"))
            .expect("catalogue entry");
        assert_eq!(compiled.family, fam);
        assert_eq!(compiled.exit, Some(exit));
        assert_eq!(compiled.retry, retry);
    }
    eprintln!(
        "conversion_rows_validate: verified all 74 BDX-0010 active rows in TOML and compiled catalogue"
    );
}

/// Test 2 (kills `mut-rc-skip-tombstone`): no proposed number collides with any
/// seeded code, tombstone or reserved block; planted rows on 416 and 706 fail.
#[test]
fn no_collision_with_plan_codes() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("committed registry must validate");
    let expected: BTreeSet<u16> = expected_conversion_rows()
        .into_iter()
        .map(|(c, _, _, _)| c)
        .collect();
    let seeded: BTreeSet<u16> = reg
        .rows
        .keys()
        .copied()
        .filter(|c| !expected.contains(c) && !OWNER_RULING_ROWS.contains(c))
        .collect();
    assert_eq!(seeded.len(), 92, "expected 92 distinct seeded plan codes");
    for &c in &expected {
        assert!(!seeded.contains(&c), "RC-{c:03} collides with seeded code");
        assert!(
            !reg.tombstones.contains_key(&c),
            "RC-{c:03} collides with tombstone"
        );
        for blk in &reg.reserved_blocks {
            assert!(
                !(blk.start..=blk.end).contains(&c),
                "RC-{c:03} lies in reserved block {}..={}",
                blk.start,
                blk.end
            );
        }
    }

    // Planted row on unassigned block code 416 must fail refusal/tombstone-reuse.
    let plant_416 = format!(
        "{}\n[[refusal]]\ncode = 416\nfamily = \"SafetySemantic\"\nmeaning = \"Planted unassigned 416.\"\nexit = 7\nretry = {{ kind = \"never\" }}\ncontexts = [\"BDX-0010\"]\ndisclosure = [\"actor\"]\nrepair_schema = \"none\"\nowner = \"§31\"\nsources = [\"plant\"]\nstatus = \"active\"\n",
        refusal::REFUSALS_TOML
    );
    let errs_416 = RefusalRegistry::parse_and_validate(&plant_416)
        .expect_err("planted row on reserved block 416 must fail");
    assert_eq!(
        errs_416.len(),
        1,
        "expected 1 violation for 416: {errs_416:#?}"
    );
    assert_eq!(errs_416[0].rule, RULE_TOMBSTONE_REUSE);
    assert!(
        errs_416[0].detail.contains("unassigned reserved block"),
        "expected unassigned block detail, got: {}",
        errs_416[0].detail
    );

    // Planted row on tombstoned code 706 must fail refusal/tombstone-reuse (kills mut-rc-skip-tombstone).
    let plant_706 = format!(
        "{}\n[[refusal]]\ncode = 706\nfamily = \"PrivateActuation\"\nmeaning = \"Planted tombstone 706.\"\nretry = {{ kind = \"never\" }}\ncontexts = [\"BDX-0010\"]\ndisclosure = [\"evaluator\"]\nrepair_schema = \"none\"\nowner = \"§31\"\nsources = [\"plant\"]\nstatus = \"active\"\n",
        refusal::REFUSALS_TOML
    );
    let errs_706 = RefusalRegistry::parse_and_validate(&plant_706)
        .expect_err("planted row on tombstone 706 must fail");
    assert!(
        errs_706
            .iter()
            .any(|v| v.rule == RULE_TOMBSTONE_REUSE && v.detail.contains("RC-720")),
        "expected {RULE_TOMBSTONE_REUSE} citing successor RC-720, got {errs_706:#?}"
    );
    eprintln!(
        "no_collision_with_plan_codes: verified 0 collisions and rejected planted 416 and 706"
    );
}

/// Test 3: a planted second meaning on RC-862 fails with `refusal/duplicate-meaning`.
#[test]
fn shared_code_single_meaning() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML).unwrap();
    let orig_862 = &reg.rows[&862].meaning;

    // 3a: array-valued `meaning` on RC-862 emits exact 1 violation (`refusal/duplicate-meaning`).
    let array_plant = refusal::REFUSALS_TOML.replacen(
        &format!("meaning = {orig_862:?}"),
        "meaning = [\"First meaning for RC-862.\", \"Second meaning for RC-862.\"]",
        1,
    );
    assert_ne!(
        array_plant,
        refusal::REFUSALS_TOML,
        "plant must edit RC-862"
    );
    let errs_arr = RefusalRegistry::parse_and_validate(&array_plant)
        .expect_err("RC-862 with two meanings must fail");
    assert_eq!(
        errs_arr.len(),
        1,
        "expected exact 1 violation: {errs_arr:#?}"
    );
    assert_eq!(errs_arr[0].rule, RULE_DUPLICATE_MEANING);

    // 3b: duplicate [[refusal]] row for RC-862 with a second meaning also emits duplicate-meaning.
    let dup_plant = format!(
        "{}\n[[refusal]]\ncode = 862\nfamily = \"Qualification\"\nmeaning = \"Conflicting second meaning on RC-862.\"\nexit = 3\nretry = {{ kind = \"never\" }}\ncontexts = [\"BD-0069\"]\ndisclosure = [\"actor\", \"caller\", \"evaluator\"]\nrepair_schema = \"none\"\nowner = \"§28\"\nsources = [\"plant\"]\nstatus = \"active\"\n",
        refusal::REFUSALS_TOML
    );
    let errs_dup = RefusalRegistry::parse_and_validate(&dup_plant)
        .expect_err("duplicate RC-862 row with second meaning must fail");
    assert!(
        errs_dup.iter().any(|v| v.rule == RULE_DUPLICATE_MEANING),
        "expected {RULE_DUPLICATE_MEANING}, got {errs_dup:#?}"
    );
    assert!(
        errs_dup.iter().any(|v| v.rule == RULE_DUPLICATE_CODE),
        "expected {RULE_DUPLICATE_CODE}, got {errs_dup:#?}"
    );
    eprintln!("shared_code_single_meaning: rejected planted second meaning on RC-862");
}

/// Test 4 (kills `mut-rc-exit-any`): planted RC-630 with exit 3, or planted RC-543
/// with exit 3, fails; committed rows pass.
#[test]
fn exit_matches_family() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("committed registry must pass family-exit checks");
    assert_eq!(reg.rows[&630].exit, Some(ExitCode::CONFLICT));
    assert_eq!(reg.rows[&543].exit, Some(ExitCode::INTEGRITY));

    let plant_630 = refusal::REFUSALS_TOML.replacen(
        "code = 630\nfamily = \"GymProtocol\"\nmeaning = \"Rewrite under committed identity: A slot conflict, an edit under an already committed version, or an edit attempted after freeze.\"\nexit = 6",
        "code = 630\nfamily = \"GymProtocol\"\nmeaning = \"Rewrite under committed identity: A slot conflict, an edit under an already committed version, or an edit attempted after freeze.\"\nexit = 3",
        1,
    );
    assert_ne!(plant_630, refusal::REFUSALS_TOML, "plant must edit RC-630");
    let errs_630 = RefusalRegistry::parse_and_validate(&plant_630)
        .expect_err("planted RC-630 with exit 3 must fail");
    assert!(
        errs_630
            .iter()
            .any(|v| v.rule == RULE_ONE_EXIT && v.detail.contains("RC-630")),
        "expected {RULE_ONE_EXIT} for RC-630 exit 3, got {errs_630:#?}"
    );

    let plant_543 = refusal::REFUSALS_TOML.replacen(
        "code = 543\nfamily = \"Integrity\"\nmeaning = \"Internal fault: A panic or a sibling-library invariant breach (bug report, like RC-522..RC-524).\"\nexit = 8",
        "code = 543\nfamily = \"Integrity\"\nmeaning = \"Internal fault: A panic or a sibling-library invariant breach (bug report, like RC-522..RC-524).\"\nexit = 3",
        1,
    );
    assert_ne!(plant_543, refusal::REFUSALS_TOML, "plant must edit RC-543");
    let errs_543 = RefusalRegistry::parse_and_validate(&plant_543)
        .expect_err("planted RC-543 with exit 3 must fail");
    assert!(
        errs_543
            .iter()
            .any(|v| v.rule == RULE_ONE_EXIT && v.detail.contains("RC-543")),
        "expected {RULE_ONE_EXIT} for RC-543 exit 3, got {errs_543:#?}"
    );
    eprintln!(
        "exit_matches_family: rejected planted RC-630 exit 3 and RC-543 exit 3; committed rows pass"
    );
}

/// Test 5: Table 4 reuse rulings are recorded in `sources` on RC-201, RC-302, RC-404,
/// RC-525, RC-608, RC-840, RC-841, RC-845, and their `meaning` digests are unchanged.
#[test]
fn reuse_sources_recorded() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML).unwrap();
    let expected: &[(u16, &str, &[&str])] = &[
        (
            201,
            "Unidentified functional or unsupported domain, including a confidence label without a calibration receipt valid for its function.",
            &["BD-0021.1 (NL-13)"],
        ),
        (
            302,
            "Access-class boundary breached by the requested operation.",
            &[
                "BD-0021.1 (NL-7)",
                "BD-0155 step 4",
                "BD-0135.4",
                "BDX-0005",
            ],
        ),
        (
            404,
            "Required inspection interval has lapsed in delivered records.",
            &["BD-0111.3"],
        ),
        (
            525,
            "Certificate, content digest or cryptographic signature verification failed.",
            &[
                "BD-0019.2",
                "BD-0022",
                "BD-0085",
                "BD-0111.1",
                "BD-0129",
                "BD-0196",
                "BD-0197",
                "BD-0339",
                "BD-0354.2",
                "BD-0319",
            ],
        ),
        (
            608,
            "Commit attempted against a stale actor belief revision; refresh belief state and prepare a fresh proposal.",
            &["BD-0126.3", "BD-0133", "BD-0019.2"],
        ),
        (
            840,
            "Sealed qualification data read attempted.",
            &[
                "BD-0316.1 step 3",
                "BDX-0009",
                "BDX-0014",
                "BDX-0025",
                "BD-0029.3",
            ],
        ),
        (
            841,
            "Qualification evaluation request was not committed first.",
            &[
                "BD-0185.3 step 1",
                "BDX-0004",
                "BDX-0013",
                "BDX-0014",
                "BDX-0025",
                "BD-0029.3",
                "BD-0186.1",
                "BD-0187.1",
                "BD-0189.3",
            ],
        ),
        (
            845,
            "Cited as qualified without an admitting qualification receipt.",
            &["BD-0021.1 (NL-8)", "BD-0190.2", "BD-0319"],
        ),
    ];

    for &(code, orig_meaning, required_sources) in expected {
        let row = &reg.rows[&code];
        assert_eq!(
            Digest::hash(row.meaning.as_bytes()),
            Digest::hash(orig_meaning.as_bytes()),
            "RC-{code:03} meaning digest changed by reuse ruling"
        );
        for &src in required_sources {
            assert!(
                row.sources.iter().any(|s| s == src),
                "RC-{code:03} missing Table 4 reuse source `{src}` in {:?}",
                row.sources
            );
        }
    }
    eprintln!(
        "reuse_sources_recorded: verified all 8 Table 4 reuse rows and invariant meaning digests"
    );
}

/// Test 6: every emitting/asserting bead in Tables 1–3 appears in
/// `registries/refusals_conversion.md`, and every code named resolves.
#[test]
fn handoff_list_total() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML).unwrap();
    let conv_codes: BTreeSet<u16> = expected_conversion_rows()
        .into_iter()
        .map(|(c, _, _, _)| c)
        .collect();

    // Build expected bead -> codes map from all 74 conversion rows.
    let mut expected_beads: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();
    for &c in &conv_codes {
        for bead in &reg.rows[&c].contexts {
            expected_beads.entry(bead.clone()).or_default().insert(c);
        }
    }

    // Parse markdown table rows from registries/refusals_conversion.md.
    let mut found_t13: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();
    let mut in_t13 = false;
    let mut all_named_codes: BTreeSet<u16> = BTreeSet::new();
    for line in COMMITTED_HANDOFF_MD.lines() {
        if line.starts_with("## Emitting and Asserting Beads") {
            in_t13 = true;
            continue;
        }
        if line.starts_with("## Reuse Rulings") {
            in_t13 = false;
            continue;
        }
        if !line.starts_with("| BD") {
            continue;
        }
        let cols: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert!(cols.len() >= 3, "malformed hand-off row: {line}");
        let bead = cols[0].to_owned();
        let mut codes_here = BTreeSet::new();
        for tok in cols[1].split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-')) {
            if let Some(rest) = tok.strip_prefix("RC-")
                && rest.len() == 3
                && rest.bytes().all(|b| b.is_ascii_digit())
            {
                let num: u16 = rest.parse().unwrap();
                assert!(
                    reg.rows.contains_key(&num),
                    "hand-off row for `{bead}` cites unregistered code RC-{num:03}"
                );
                assert!(
                    RefusalCode::from_registered(num).is_some(),
                    "hand-off code RC-{num:03} missing from compiled catalogue"
                );
                codes_here.insert(num);
                all_named_codes.insert(num);
            }
        }
        assert!(
            !codes_here.is_empty(),
            "hand-off row for `{bead}` names no RC code"
        );
        if in_t13 {
            found_t13.insert(bead, codes_here);
        }
    }

    assert_eq!(
        found_t13, expected_beads,
        "registries/refusals_conversion.md bead->code map must match Tables 1-3 exactly"
    );
    assert!(
        conv_codes.is_subset(&all_named_codes),
        "every conversion code must appear in refusals_conversion.md"
    );
    eprintln!(
        "handoff_list_total: verified all {} emitting/asserting beads and {} resolved codes in refusals_conversion.md",
        found_t13.len(),
        all_named_codes.len()
    );
}

/// Test 7: regenerating the §31.6 exit table, §31.7 family table, doc page,
/// compiled catalogue and surface lists produces byte-equal output.
#[test]
fn generated_tables_empty_diff() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML).unwrap();
    let art = reg.generate_artifacts().expect("generate artifacts");
    assert_eq!(
        art.catalogue_rs, COMMITTED_CATALOGUE_RS,
        "catalogue_gen.rs drift"
    );
    assert_eq!(
        art.exit_table_md, COMMITTED_EXIT_TABLE_MD,
        "refusals_exit_table.md drift"
    );
    assert_eq!(
        art.family_table_md, COMMITTED_FAMILY_TABLE_MD,
        "refusals_family_table.md drift"
    );
    assert_eq!(art.doc_md, COMMITTED_DOC_MD, "refusals.md drift");
    assert_eq!(
        art.surfaces_toml, COMMITTED_SURFACES_TOML,
        "refusals_surfaces.toml drift"
    );
    eprintln!(
        "generated_tables_empty_diff: all 5 generated outputs match committed files byte-for-byte"
    );
}

/// Test 8: no conversion row is 7xx, and the generator's actor list is unchanged
/// apart from the new actor-disclosed conversion rows.
#[test]
fn actor_list_excludes_private() {
    let reg = RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML).unwrap();
    let expected_conv: BTreeSet<u16> = expected_conversion_rows()
        .into_iter()
        .map(|(c, _, _, _)| c)
        .collect();
    for &c in &expected_conv {
        assert_ne!(c / 100, 7, "conversion row RC-{c:03} must never be 7xx");
        assert_ne!(
            reg.rows[&c].family,
            RcFamily::PrivateActuation,
            "conversion row RC-{c:03} must not be PrivateActuation"
        );
    }

    let actor_codes = refusal::actor_refusal_codes();
    validate_actor_list(actor_codes).expect("compiled actor list must exclude all 7xx codes");
    let actor_set: BTreeSet<u16> = actor_codes.iter().map(|c| c.raw()).collect();

    let mut expected_actor: BTreeSet<u16> = BD0014_ACTOR_CODES.iter().copied().collect();
    for &c in expected_conv.iter().chain(OWNER_RULING_ROWS) {
        if reg.rows[&c].disclosure.contains(&DisclosureChannel::Actor) {
            expected_actor.insert(c);
        }
    }
    assert!(
        OWNER_RULING_ROWS.iter().all(|c| actor_set.contains(c)),
        "RC-275 and RC-618 are actor-disclosed"
    );
    assert!(
        !actor_set.contains(&543),
        "RC-543 internal fault is bug_report-only like RC-522..524"
    );
    assert_eq!(
        actor_set, expected_actor,
        "actor list must equal BD-0014 actor codes plus actor-disclosed BDX-0010 and owner-ruling rows only"
    );
    assert!(
        actor_set.iter().all(|c| c / 100 != 7),
        "actor list must contain zero 7xx codes"
    );
    eprintln!(
        "actor_list_excludes_private: verified 0 7xx conversion rows and exact {} actor-surface codes",
        actor_set.len()
    );
}
