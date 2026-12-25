//! BD-0019.1 (`frr-core::gauge_wire`) unit and contract suite.
//!
//! Covers all 8 tests assigned to BD-0019.1 after polish round 2:
//! - test 1:  `roundtrip_evidence_cut_id`
//! - test 2:  `roundtrip_civil_instant_with_and_without_evidence`
//! - test 3:  `civil_instant_zone_rules_distinct`
//! - test 7: `claim_type_mapping_table` (plus `mut-gw-holdout-as-parity`,
//!   `mut-gw-integrity-as-knownanswer`, and `mut-gw-map-seven-rows`)
//! - test 8: `check_receipt_ref_has_no_kind` (plus rustdoc `compile_fail` +
//!   control on `CheckReceiptRef` and `mut-gw-ref-with-kind`)
//! - test 10: `single_definitions_type_index`
//! - test 11: `frr_core_closure_has_no_upward_edge`
//! - test 12: `canonical_bytes_isa_stable`

use core::mem::size_of;
use frr_core::ContentHash;
use frr_core::gauge_wire::{
    CLAIM_TYPE_MAPPING_TOML, CheckReceiptRef, ClaimType, ClaimTypeMappingTable, ClaimTypeTarget,
    EXPECTED_CHECK_KIND_COUNT, GaugeWireError, PublicLeg, WIRE_SCHEMA_VERSION,
    decode_civil_instant, decode_evidence_cut_id, encode_civil_instant, encode_evidence_cut_id,
};
use frr_core::ids::EvidenceCutId;
use frr_core::lane::PartnerId;
use frr_core::time::{
    CivilDate, CivilInstant, LocalDateTime, LocalResolution, LocalTime, LocalTimeEvidence,
    ZoneRulesId,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const GOLDEN_CANONICAL_BYTES_TOML: &str =
    include_str!("../../../fixtures/gauge/canonical_bytes_v1.toml");
const SINGLE_HOME_RULE: &str = "plan-check/shared-reference-single-home";

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repository root")
}

fn seq32(start: u8, step: u8) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (idx, slot) in out.iter_mut().enumerate() {
        let offset = u8::try_from(idx).expect("idx < 32").wrapping_mul(step);
        *slot = start.wrapping_add(offset);
    }
    out
}

fn fixture_evidence_cut_id() -> EvidenceCutId {
    EvidenceCutId::from_digest(ContentHash::from_bytes(seq32(0x10, 0x07)))
}

fn fixture_local_ambiguous_fall_back() -> LocalDateTime {
    let date = CivilDate::new(2025, 11, 2).expect("valid fall-back date");
    let time = LocalTime::new(1, 30, 0, 250).expect("valid ambiguous local time");
    LocalDateTime::new(date, time)
}

fn fixture_zone_chicago() -> ZoneRulesId {
    ZoneRulesId::new("America/Chicago").expect("valid IANA zone id")
}

fn fixture_rules_a() -> ContentHash {
    ContentHash::from_bytes(seq32(0x21, 0x03))
}

fn fixture_rules_b() -> ContentHash {
    ContentHash::from_bytes(seq32(0xA5, 0x05))
}

fn fixture_receipt_hash() -> ContentHash {
    ContentHash::from_bytes(seq32(0x40, 0x09))
}

fn to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0x0f)] as char);
    }
    out
}

fn run_plan_check(repo: &Path, extra_args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
    let out = Command::new(python)
        .arg("-I")
        .arg(repo.join("tools/plan-check/plan_check.py"))
        .arg("--plan")
        .arg(repo.join("COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"))
        .args(extra_args)
        .current_dir(repo)
        .output()
        .expect("spawn tools/plan-check/plan_check.py");
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {extra_args:?}] stderr:\n{stderr}");
    }
    let lines = String::from_utf8(out.stdout)
        .expect("plan-check stdout is UTF-8")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("bad JSON {line:?}: {e}")))
        .collect();
    (out.status.code(), lines)
}

fn summary_line(lines: &[Value]) -> &Value {
    lines
        .iter()
        .rfind(|v| v["check"] == "plan-check")
        .expect("plan-check summary line")
}

type ScratchMember<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn create_scratch_workspace(tag: &str, members: &[ScratchMember<'_>]) -> PathBuf {
    let n = SCRATCH_SEQ.fetch_add(1, Ordering::SeqCst);
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0019_1_gauge_wire")
        .join(format!("{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&ws).expect("create scratch workspace dir");

    let member_list: Vec<String> = members
        .iter()
        .map(|(name, ..)| format!("\"crates/{name}\""))
        .collect();
    fs::write(
        ws.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            member_list.join(", ")
        ),
    )
    .expect("write scratch workspace Cargo.toml");

    for (name, lib_src, extra_files) in members {
        let crate_dir = ws.join("crates").join(name);
        fs::create_dir_all(crate_dir.join("src")).expect("create scratch crate src/");
        fs::write(
            crate_dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        )
        .expect("write scratch crate Cargo.toml");
        fs::write(crate_dir.join("src/lib.rs"), lib_src).expect("write scratch lib.rs");
        for (rel_path, content) in *extra_files {
            let full = crate_dir.join(rel_path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("create parent dirs for scratch file");
            }
            fs::write(full, content).expect("write scratch extra file");
        }
    }
    ws
}

/// BD-0019.1 test 1: encode -> decode -> re-encode a fixed `EvidenceCutId`; bytes equal.
#[test]
fn roundtrip_evidence_cut_id() {
    let original = fixture_evidence_cut_id();

    // Versioned gauge_wire canonical binary round-trip (OPEN-EPI-3).
    let encoded = encode_evidence_cut_id(original);
    assert_eq!(
        u16::from_be_bytes([encoded[0], encoded[1]]),
        WIRE_SCHEMA_VERSION,
        "canonical EvidenceCutId encoding must carry WIRE_SCHEMA_VERSION"
    );
    let decoded = decode_evidence_cut_id(&encoded).expect("decode canonical EvidenceCutId");
    assert_eq!(decoded, original);
    assert_eq!(
        encode_evidence_cut_id(decoded),
        encoded,
        "re-encoded canonical EvidenceCutId bytes must equal original bytes"
    );

    // Raw 32-byte ids::EvidenceCutId round-trip + JSON round-trip.
    let raw = original.to_bytes();
    assert_eq!(
        EvidenceCutId::from_bytes(&raw).expect("raw decode"),
        original
    );
    let json = serde_json::to_vec(&original).expect("serialize EvidenceCutId JSON");
    let from_json: EvidenceCutId =
        serde_json::from_slice(&json).expect("deserialize EvidenceCutId JSON");
    assert_eq!(from_json, original);
    assert_eq!(
        serde_json::to_vec(&from_json).expect("re-serialize JSON"),
        json
    );

    // Negative checks: wrong schema version and truncated payload must fail cleanly.
    let mut bad_ver = encoded;
    bad_ver[1] = 0x02;
    assert_eq!(
        decode_evidence_cut_id(&bad_ver),
        Err(GaugeWireError::UnsupportedSchemaVersion {
            expected: WIRE_SCHEMA_VERSION,
            actual: 2,
        })
    );
    assert!(matches!(
        decode_evidence_cut_id(&encoded[..34]),
        Err(GaugeWireError::Truncated { .. })
    ));

    eprintln!(
        "roundtrip_evidence_cut_id: verified 35-byte v{WIRE_SCHEMA_VERSION} canonical round-trip, raw 32-byte round-trip, JSON round-trip, and version/truncation negatives"
    );
}

/// BD-0019.1 test 2: a `CivilInstant` with `LocalTimeEvidence` (stated offset -05:00)
/// and one without; both byte-equal after round-trip, and the two differ from each other.
#[test]
fn roundtrip_civil_instant_with_and_without_evidence() {
    let with_offset = CivilInstant::new(
        fixture_local_ambiguous_fall_back(),
        fixture_zone_chicago(),
        fixture_rules_a(),
        LocalTimeEvidence::StatedOffset { minutes_east: -300 },
    );
    let without_evidence = CivilInstant::new(
        fixture_local_ambiguous_fall_back(),
        fixture_zone_chicago(),
        fixture_rules_a(),
        LocalTimeEvidence::None,
    );
    let with_occurrence = CivilInstant::new(
        fixture_local_ambiguous_fall_back(),
        fixture_zone_chicago(),
        fixture_rules_a(),
        LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence),
    );

    let bytes_with = encode_civil_instant(&with_offset).expect("encode with stated offset");
    let bytes_without = encode_civil_instant(&without_evidence).expect("encode without evidence");
    let bytes_occ = encode_civil_instant(&with_occurrence).expect("encode with occurrence");

    assert_ne!(
        with_offset, without_evidence,
        "CivilInstant with StatedOffset(-05:00) must differ from CivilInstant without evidence"
    );
    assert_ne!(
        bytes_with, bytes_without,
        "canonical bytes must distinguish StatedOffset(-05:00) from LocalTimeEvidence::None"
    );
    assert_ne!(
        bytes_with, bytes_occ,
        "canonical bytes must distinguish StatedOffset from Occurrence evidence"
    );

    for (label, expected, bytes) in [
        ("stated_offset_-05:00", &with_offset, &bytes_with),
        ("none", &without_evidence, &bytes_without),
        ("occurrence_earlier", &with_occurrence, &bytes_occ),
    ] {
        let decoded = decode_civil_instant(bytes)
            .unwrap_or_else(|e| panic!("decode CivilInstant ({label}) failed: {e}"));
        assert_eq!(&decoded, expected, "{label}: value mismatch after decode");
        let reencoded = encode_civil_instant(&decoded).expect("re-encode CivilInstant");
        assert_eq!(
            &reencoded, bytes,
            "{label}: canonical bytes changed across encode -> decode -> re-encode"
        );

        let json = serde_json::to_vec(expected).expect("serialize CivilInstant JSON");
        let from_json: CivilInstant =
            serde_json::from_slice(&json).expect("deserialize CivilInstant JSON");
        assert_eq!(&from_json, expected, "{label}: JSON round-trip mismatch");
        assert_eq!(
            serde_json::to_vec(&from_json).expect("re-serialize CivilInstant JSON"),
            json
        );
    }

    // Negative check: trailing byte must be rejected.
    let mut with_trailing = bytes_with.clone();
    with_trailing.push(0xFF);
    assert_eq!(
        decode_civil_instant(&with_trailing),
        Err(GaugeWireError::TrailingBytes { remaining: 1 })
    );

    eprintln!(
        "roundtrip_civil_instant_with_and_without_evidence: verified offset (-300m, {}B), none ({}B), and occurrence ({}B) round-trips are byte-exact and mutually distinct",
        bytes_with.len(),
        bytes_without.len(),
        bytes_occ.len()
    );
}

/// BD-0019.1 test 3: same `local` and `zone` with two different `zone_rules` digests
/// give unequal values and unequal canonical bytes.
#[test]
fn civil_instant_zone_rules_distinct() {
    let instant_a = CivilInstant::new(
        fixture_local_ambiguous_fall_back(),
        fixture_zone_chicago(),
        fixture_rules_a(),
        LocalTimeEvidence::StatedOffset { minutes_east: -300 },
    );
    let instant_b = CivilInstant::new(
        fixture_local_ambiguous_fall_back(),
        fixture_zone_chicago(),
        fixture_rules_b(),
        LocalTimeEvidence::StatedOffset { minutes_east: -300 },
    );

    assert_eq!(instant_a.local(), instant_b.local());
    assert_eq!(instant_a.zone(), instant_b.zone());
    assert_eq!(instant_a.evidence(), instant_b.evidence());
    assert_ne!(instant_a.zone_rules(), instant_b.zone_rules());
    assert_ne!(
        instant_a, instant_b,
        "changing zone_rules digest must yield unequal CivilInstant values"
    );

    let bytes_a = encode_civil_instant(&instant_a).expect("encode instant_a");
    let bytes_b = encode_civil_instant(&instant_b).expect("encode instant_b");
    assert_eq!(bytes_a.len(), bytes_b.len());
    assert_ne!(
        bytes_a, bytes_b,
        "changing zone_rules digest must yield unequal canonical bytes"
    );
    assert_eq!(decode_civil_instant(&bytes_a).expect("decode a"), instant_a);
    assert_eq!(decode_civil_instant(&bytes_b).expect("decode b"), instant_b);

    eprintln!(
        "civil_instant_zone_rules_distinct: verified identical local/zone/evidence with distinct zone_rules produce distinct values and distinct {}B canonical encodings",
        bytes_a.len()
    );
}

/// BD-0019.1 test 7: the single declared `CheckKind -> Option<ClaimType>` table has
/// exactly eight rows matching §40.2/§8.3, exercises every `ClaimType` variant in
/// `frr-core`, and rejects `mut-gw-holdout-as-parity`, `mut-gw-integrity-as-knownanswer`,
/// and a seven-row table missing `DecisionEvidence` (kills `mut-gw-map-seven-rows`).
#[test]
fn claim_type_mapping_table() {
    let table = ClaimTypeMappingTable::load_embedded()
        .expect("committed fixtures/gauge/claim_type_mapping.toml must validate");
    assert_eq!(table.schema_version(), WIRE_SCHEMA_VERSION);
    assert_eq!(
        table.rows().len(),
        EXPECTED_CHECK_KIND_COUNT,
        "mapping table must declare exactly 8 §40.2 CheckKind rows"
    );

    let partner = PartnerId::new(42);
    let expected_resolutions: [(&str, Option<PartnerId>, ClaimTypeTarget, Option<ClaimType>); 8] = [
        (
            "KnownAnswer",
            None,
            ClaimTypeTarget::KnownAnswer,
            Some(ClaimType::KnownAnswer),
        ),
        (
            "Parity",
            None,
            ClaimTypeTarget::Parity,
            Some(ClaimType::Parity),
        ),
        (
            "Holdout",
            None,
            ClaimTypeTarget::ValidatedScoped(PublicLeg::Holdout),
            Some(ClaimType::ValidatedScoped(PublicLeg::Holdout)),
        ),
        (
            "Prospective",
            None,
            ClaimTypeTarget::ValidatedScoped(PublicLeg::Prospective),
            Some(ClaimType::ValidatedScoped(PublicLeg::Prospective)),
        ),
        (
            "Reconciliation",
            Some(partner),
            ClaimTypeTarget::ReconciliationPartner,
            Some(ClaimType::Reconciliation { partner }),
        ),
        (
            "Performance",
            None,
            ClaimTypeTarget::Performance,
            Some(ClaimType::Performance),
        ),
        ("Integrity", None, ClaimTypeTarget::None, None),
        ("DecisionEvidence", None, ClaimTypeTarget::None, None),
    ];

    for (idx, (check_kind, arg_partner, expected_target, expected_claim)) in
        expected_resolutions.iter().enumerate()
    {
        let row = &table.rows()[idx];
        assert_eq!(row.check_kind, *check_kind);
        assert_eq!(row.target, *expected_target);
        assert_eq!(row.requires_partner, *check_kind == "Reconciliation");

        let resolved = table
            .resolve_claim_type(check_kind, *arg_partner)
            .unwrap_or_else(|e| panic!("resolve_claim_type({check_kind}) failed: {e}"));
        assert_eq!(resolved, *expected_claim);

        // Verify serde + canonical binary round-trip for every emitted ClaimType variant.
        if let Some(claim) = resolved {
            let bytes = claim.to_canonical_bytes();
            assert_eq!(
                ClaimType::from_canonical_bytes(&bytes).expect("decode ClaimType"),
                claim
            );
            let json = serde_json::to_vec(&claim).expect("serialize ClaimType JSON");
            let from_json: ClaimType =
                serde_json::from_slice(&json).expect("deserialize ClaimType JSON");
            assert_eq!(from_json, claim);
        }
    }

    // MF-1 / OD-11 partner discipline: Reconciliation requires PartnerId; other kinds reject it.
    assert_eq!(
        table.resolve_claim_type("Reconciliation", None),
        Err(GaugeWireError::MissingPartnerForReconciliation)
    );
    assert_eq!(
        table.resolve_claim_type("Holdout", Some(partner)),
        Err(GaugeWireError::UnexpectedPartner {
            check_kind: "Holdout".to_owned(),
        })
    );
    assert_eq!(
        table.resolve_claim_type("Integrity", Some(partner)),
        Err(GaugeWireError::UnexpectedPartner {
            check_kind: "Integrity".to_owned(),
        })
    );

    // Planted mutated table 1: `mut-gw-holdout-as-parity` maps Holdout -> Parity.
    let mut_holdout_as_parity = CLAIM_TYPE_MAPPING_TOML.replacen(
        "check_kind = \"Holdout\"\nclaim_type = \"ValidatedScoped(Holdout)\"",
        "check_kind = \"Holdout\"\nclaim_type = \"Parity\"",
        1,
    );
    assert_ne!(
        mut_holdout_as_parity, CLAIM_TYPE_MAPPING_TOML,
        "mut-gw-holdout-as-parity plant must alter the table"
    );
    assert!(
        matches!(
            ClaimTypeMappingTable::parse_and_validate(&mut_holdout_as_parity),
            Err(GaugeWireError::MappingMismatch { ref check_kind, .. }) if check_kind == "Holdout"
        ),
        "mut-gw-holdout-as-parity must fail validation"
    );

    // Planted mutated table 2: `mut-gw-integrity-as-knownanswer` maps Integrity -> KnownAnswer.
    let mut_integrity_as_ka = CLAIM_TYPE_MAPPING_TOML.replacen(
        "check_kind = \"Integrity\"\nclaim_type = \"none\"",
        "check_kind = \"Integrity\"\nclaim_type = \"KnownAnswer\"",
        1,
    );
    assert_ne!(
        mut_integrity_as_ka, CLAIM_TYPE_MAPPING_TOML,
        "mut-gw-integrity-as-knownanswer plant must alter the table"
    );
    assert!(
        matches!(
            ClaimTypeMappingTable::parse_and_validate(&mut_integrity_as_ka),
            Err(GaugeWireError::MappingMismatch { ref check_kind, .. }) if check_kind == "Integrity"
        ),
        "mut-gw-integrity-as-knownanswer must fail validation"
    );

    // Planted 7-row table missing `DecisionEvidence` (kills §39.6 mutant `mut-gw-map-seven-rows`).
    let missing_decision_marker =
        "\n[[row]]\ncheck_kind = \"DecisionEvidence\"\nclaim_type = \"none\"\n";
    assert!(
        CLAIM_TYPE_MAPPING_TOML.contains(missing_decision_marker),
        "committed table must contain DecisionEvidence row"
    );
    let seven_row_table = CLAIM_TYPE_MAPPING_TOML.replacen(missing_decision_marker, "\n", 1);
    assert_eq!(
        ClaimTypeMappingTable::parse_and_validate(&seven_row_table),
        Err(GaugeWireError::MissingCheckKind("DecisionEvidence")),
        "a 7-row table missing DecisionEvidence must be rejected (mut-gw-map-seven-rows)"
    );

    eprintln!(
        "claim_type_mapping_table: verified 8/8 §40.2 rows, all 5 ClaimType variants, partner discipline, mut-gw-holdout-as-parity, mut-gw-integrity-as-knownanswer, and 7-row missing-DecisionEvidence rejection"
    );
}

/// BD-0019.1 test 8: `CheckReceiptRef` carries only `receipt: ContentHash` and no `kind` field.
///
/// Paired with the `compile_fail,E0560` + compiling-control doctests on
/// `frr_core::gauge_wire::CheckReceiptRef`. Under `--features mut-gw-ref-with-kind`,
/// `CheckReceiptRef` gains `pub kind: Option<PlantedReceiptKind>`, failing both
/// this runtime structural/wire assertion and the rustdoc `compile_fail` test.
#[test]
fn check_receipt_ref_has_no_kind() {
    let digest = fixture_receipt_hash();
    let reference = CheckReceiptRef::new(digest);
    assert_eq!(reference.receipt(), digest);

    // 1. Memory layout: exact 32-byte digest only, zero extra kind payload.
    assert_eq!(
        size_of::<CheckReceiptRef>(),
        size_of::<ContentHash>(),
        "CheckReceiptRef must carry only a 32-byte ContentHash and no kind field (mut-gw-ref-with-kind)"
    );

    // 2. JSON representation: strictly one object key (`receipt`), never `kind`.
    let value = serde_json::to_value(reference).expect("serialize CheckReceiptRef to JSON value");
    let obj = value
        .as_object()
        .expect("CheckReceiptRef JSON must be an object");
    let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        vec!["receipt"],
        "CheckReceiptRef JSON keys must be strictly [\"receipt\"] with no kind field: {value}"
    );

    // 3. Deserializing a forged `kind` field alongside `receipt` must fail (`deny_unknown_fields`).
    let forged = format!(r#"{{"receipt":"{digest}","kind":"parity"}}"#);
    let parsed: Result<CheckReceiptRef, _> = serde_json::from_str(&forged);
    assert!(
        parsed.is_err(),
        "CheckReceiptRef must reject forged kind label at wire boundary: got {parsed:?}"
    );

    // 4. Clean JSON and canonical binary round-trips succeed.
    let clean_json = serde_json::to_string(&reference).expect("serialize clean CheckReceiptRef");
    let decoded_json: CheckReceiptRef =
        serde_json::from_str(&clean_json).expect("deserialize clean CheckReceiptRef");
    assert_eq!(decoded_json, reference);

    let canonical = reference.to_canonical_bytes();
    assert_eq!(
        CheckReceiptRef::from_canonical_bytes(&canonical)
            .expect("decode canonical CheckReceiptRef"),
        reference
    );

    eprintln!(
        "check_receipt_ref_has_no_kind: verified size_of==32B, JSON keys==[\"receipt\"], forged kind rejected, and canonical 35B round-trip"
    );
}

/// BD-0019.1 test 10: `plan-check/shared-reference-single-home` reports exactly one
/// definition each of `Bounds`, `ClaimType`, `DeliveryCursor`, `EvidenceCutId`, `Taint`
/// (plus the other Gauge wire values) in the committed workspace, and fails on a
/// planted duplicate `ClaimType` (or `Taint`) in a scratch crate.
#[test]
fn single_definitions_type_index() {
    let repo = repo_root();

    // 1. Committed workspace must pass with zero violations and all Gauge wire homes verified.
    let (code, lines) = run_plan_check(&repo, &[]);
    let summary = summary_line(&lines);
    assert_eq!(
        code,
        Some(0),
        "committed workspace plan-check must exit 0; summary={summary}"
    );
    assert!(
        !lines.iter().any(|v| v["rule"] == SINGLE_HOME_RULE),
        "committed workspace must have zero {SINGLE_HOME_RULE} violations"
    );

    let single_home = &summary["facts"]["single_home"];
    assert_eq!(single_home["checked"], true);
    assert_eq!(single_home["ids"]["checked"], true);
    assert_eq!(
        single_home["ids"]["declared_once_at_home"], single_home["ids"]["names"],
        "EvidenceCutId and all BD-0012.5 ids must be declared once at home"
    );

    let gw = &single_home["gauge_wire"];
    assert_eq!(gw["checked"], true, "gauge_wire single-home check must run");
    assert_eq!(gw["names"], 12, "expected 12 tracked gauge_wire names");
    assert_eq!(
        gw["declared_once_at_home"], 12,
        "every gauge_wire type (Bounds, ClaimType, DeliveryCursor, Taint, ...) must be declared once at home: {gw}"
    );

    // 2. Scratch workspace setup containing frr-core's committed single-home source files.
    let key_src = fs::read_to_string(repo.join("crates/frr-core/src/key.rs")).unwrap();
    let ids_src = fs::read_to_string(repo.join("crates/frr-core/src/ids.rs")).unwrap();
    let time_src = fs::read_to_string(repo.join("crates/frr-core/src/time.rs")).unwrap();
    let cal_src = fs::read_to_string(repo.join("crates/frr-core/src/time/calendar.rs")).unwrap();
    let lane_src = fs::read_to_string(repo.join("crates/frr-core/src/lane.rs")).unwrap();
    let gw_src = fs::read_to_string(repo.join("crates/frr-core/src/gauge_wire.rs")).unwrap();

    let core_extra: &[(&str, &str)] = &[
        ("src/key.rs", key_src.as_str()),
        ("src/ids.rs", ids_src.as_str()),
        ("src/time.rs", time_src.as_str()),
        ("src/time/calendar.rs", cal_src.as_str()),
        ("src/lane.rs", lane_src.as_str()),
        ("src/gauge_wire.rs", gw_src.as_str()),
    ];
    let core_member = (
        "frr-core",
        "pub mod key;\npub mod ids;\npub mod time;\npub mod lane;\npub mod gauge_wire;\n",
        core_extra,
    );

    // 3. Control scratch workspace: downstream `frr-claim` only mentions `ClaimType` in comments/strings.
    let control_ws = create_scratch_workspace(
        "control",
        &[
            core_member,
            (
                "frr-claim",
                "// pub enum ClaimType { Fake }\npub const NOTE: &str = \"pub struct Taint;\";\n",
                &[],
            ),
        ],
    );
    let (code, lines) = run_plan_check(
        &repo,
        &["--workspace", control_ws.to_str().expect("UTF-8 ws path")],
    );
    assert_eq!(code, Some(0), "control scratch workspace must exit 0");
    assert!(
        !lines.iter().any(|v| v["rule"] == SINGLE_HOME_RULE),
        "comments/strings in frr-claim must not trigger {SINGLE_HOME_RULE}"
    );

    // 4. Reject the downstream enum and both forms of the former registry
    // wrapper at the precise path that used to be exempt (BD-0046).
    let duplicates: [(&str, ScratchMember<'_>, &str); 3] = [
        (
            "dup-claim-type",
            ("frr-claim", "pub enum ClaimType { Duplicate }\n", &[]),
            "crates/frr-claim/src/lib.rs:1",
        ),
        (
            "dup-registry-struct",
            (
                "frr-harness",
                "pub mod obligations;\n",
                &[("src/obligations.rs", "pub struct ClaimType(String);\n")],
            ),
            "crates/frr-harness/src/obligations.rs:1",
        ),
        (
            "dup-registry-macro",
            (
                "frr-harness",
                "pub mod obligations;\n",
                &[(
                    "src/obligations.rs",
                    "macro_rules! label { ($name:ident) => { pub struct $name(String); } }\nlabel!(ClaimType);\n",
                )],
            ),
            "crates/frr-harness/src/obligations.rs:2",
        ),
    ];
    for (tag, duplicate, site) in duplicates {
        let workspace = create_scratch_workspace(tag, &[core_member, duplicate]);
        let (code, lines) = run_plan_check(
            &repo,
            &["--workspace", workspace.to_str().expect("UTF-8 ws path")],
        );
        assert_eq!(
            code,
            Some(3),
            "planted duplicate ClaimType at {site} must exit 3"
        );
        let viol: Vec<_> = lines
            .iter()
            .filter(|v| v["rule"] == SINGLE_HOME_RULE)
            .collect();
        assert_eq!(
            viol.len(),
            1,
            "expected 1 violation at {site}, got {viol:?}"
        );
        assert_eq!(viol[0]["subject"], "ClaimType");
        let detail = viol[0]["detail"].as_str().unwrap();
        assert!(
            detail.contains("declared 2 time(s), 1 in crates/frr-core/src/gauge_wire.rs")
                && detail.contains(site),
            "unexpected ClaimType violation detail at {site}: {detail}"
        );
        eprintln!("caught duplicate ClaimType at {site}");
    }

    // 5. Planted duplicate `Taint` in scratch `frr-src` must also fail `plan-check`.
    let dup_taint_ws = create_scratch_workspace(
        "dup-taint",
        &[core_member, ("frr-src", "pub struct Taint;\n", &[])],
    );
    let (code, lines) = run_plan_check(
        &repo,
        &["--workspace", dup_taint_ws.to_str().expect("UTF-8 ws path")],
    );
    assert_eq!(
        code,
        Some(3),
        "planted duplicate Taint in scratch frr-src must exit 3"
    );
    let viol: Vec<&Value> = lines
        .iter()
        .filter(|v| v["rule"] == SINGLE_HOME_RULE)
        .collect();
    assert_eq!(viol.len(), 1, "expected 1 violation, got: {viol:?}");
    assert_eq!(viol[0]["subject"], "Taint");
    assert!(
        viol[0]["detail"]
            .as_str()
            .unwrap()
            .contains("crates/frr-src/src/lib.rs:1")
    );

    eprintln!(
        "single_definitions_type_index: committed workspace clean (12/12 gauge_wire + 53/53 ids at home); control clean; planted duplicate ClaimType and Taint fail {SINGLE_HOME_RULE}"
    );
}

/// BD-0019.1 test 11: `cargo tree -p frr-core -e normal,build` lists no crate above
/// `frr-core` (`frr-claim`, `frr-src`, `frr-gym`, `frr-harness`, or any other `frr-*`).
#[test]
fn frr_core_closure_has_no_upward_edge() {
    let repo = repo_root();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "frr-core",
            "-e",
            "normal,build",
            "--prefix",
            "none",
            "--locked",
        ])
        .current_dir(&repo)
        .output()
        .expect("invoke cargo tree -p frr-core -e normal,build --prefix none --locked");

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "cargo tree failed (exit {:?}); stderr:\n{stderr}",
        out.status.code()
    );
    let stdout = String::from_utf8(out.stdout).expect("cargo tree stdout is UTF-8");
    let packages: BTreeSet<&str> = stdout
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(
        packages.contains("frr-core"),
        "cargo tree output must list frr-core root:\n{stdout}"
    );

    for forbidden in [
        "frr-claim",
        "frr-src",
        "frr-gym",
        "frr-harness",
        "frr-authz",
    ] {
        assert!(
            !packages.contains(forbidden),
            "§35.2 layer violation: frr-core normal/build closure contains `{forbidden}`:\n{stdout}"
        );
    }

    // Stronger invariant: no other `frr-*` workspace crate may appear in frr-core's closure.
    for &pkg in &packages {
        if pkg.starts_with("frr-") {
            assert_eq!(
                pkg, "frr-core",
                "frr-core normal/build closure must contain no upward frr-* crate, found `{pkg}` in:\n{stdout}"
            );
        }
    }

    eprintln!(
        "frr_core_closure_has_no_upward_edge: cargo tree -p frr-core -e normal,build clean ({} lines, 0 upward frr-* edges)",
        stdout.lines().count()
    );
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenCanonicalFile {
    schema_version: u16,
    vector: Vec<GoldenVector>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenVector {
    name: String,
    len: usize,
    hex: String,
}

/// BD-0019.1 test 12: canonical bytes of the fixtures in tests 1-3 and 7 (plus
/// `CheckReceiptRef`) match the independently computed golden file byte-for-byte
/// across reference ISAs (x86_64 and aarch64).
#[test]
fn canonical_bytes_isa_stable() {
    let golden: GoldenCanonicalFile =
        toml::from_str(GOLDEN_CANONICAL_BYTES_TOML).expect("parse canonical_bytes_v1.toml");
    assert_eq!(golden.schema_version, WIRE_SCHEMA_VERSION);

    let table = ClaimTypeMappingTable::load_embedded().expect("load mapping table");
    let receipt = CheckReceiptRef::new(fixture_receipt_hash());

    let computed: BTreeMap<&str, Vec<u8>> = BTreeMap::from([
        (
            "evidence_cut_id",
            encode_evidence_cut_id(fixture_evidence_cut_id()).to_vec(),
        ),
        (
            "civil_instant_with_offset",
            encode_civil_instant(&CivilInstant::new(
                fixture_local_ambiguous_fall_back(),
                fixture_zone_chicago(),
                fixture_rules_a(),
                LocalTimeEvidence::StatedOffset { minutes_east: -300 },
            ))
            .expect("encode civil_instant_with_offset"),
        ),
        (
            "civil_instant_without_evidence",
            encode_civil_instant(&CivilInstant::new(
                fixture_local_ambiguous_fall_back(),
                fixture_zone_chicago(),
                fixture_rules_a(),
                LocalTimeEvidence::None,
            ))
            .expect("encode civil_instant_without_evidence"),
        ),
        (
            "civil_instant_occurrence_earlier",
            encode_civil_instant(&CivilInstant::new(
                fixture_local_ambiguous_fall_back(),
                fixture_zone_chicago(),
                fixture_rules_a(),
                LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence),
            ))
            .expect("encode civil_instant_occurrence_earlier"),
        ),
        (
            "civil_instant_zone_rules_b",
            encode_civil_instant(&CivilInstant::new(
                fixture_local_ambiguous_fall_back(),
                fixture_zone_chicago(),
                fixture_rules_b(),
                LocalTimeEvidence::StatedOffset { minutes_east: -300 },
            ))
            .expect("encode civil_instant_zone_rules_b"),
        ),
        ("check_receipt_ref", receipt.to_canonical_bytes().to_vec()),
        (
            "claim_type_known_answer",
            ClaimType::KnownAnswer.to_canonical_bytes(),
        ),
        ("claim_type_parity", ClaimType::Parity.to_canonical_bytes()),
        (
            "claim_type_holdout",
            ClaimType::ValidatedScoped(PublicLeg::Holdout).to_canonical_bytes(),
        ),
        (
            "claim_type_prospective",
            ClaimType::ValidatedScoped(PublicLeg::Prospective).to_canonical_bytes(),
        ),
        (
            "claim_type_reconciliation_p42",
            ClaimType::Reconciliation {
                partner: PartnerId::new(42),
            }
            .to_canonical_bytes(),
        ),
        (
            "claim_type_performance",
            ClaimType::Performance.to_canonical_bytes(),
        ),
        ("claim_type_mapping_table", table.to_canonical_bytes()),
    ]);

    assert_eq!(
        golden.vector.len(),
        computed.len(),
        "golden vector count must match computed fixture count"
    );

    let mut total_bytes = 0usize;
    let mut aggregate_bytes = Vec::new();
    let mut seen_names: BTreeSet<&str> = BTreeSet::new();
    for vec in &golden.vector {
        assert!(
            seen_names.insert(vec.name.as_str()),
            "duplicate golden vector name {:?} in canonical_bytes_v1.toml",
            vec.name
        );
        let actual = computed
            .get(vec.name.as_str())
            .unwrap_or_else(|| panic!("unexpected golden vector {:?}", vec.name));
        assert_eq!(
            actual.len(),
            vec.len,
            "vector {:?} length mismatch",
            vec.name
        );
        let actual_hex = to_lower_hex(actual);
        assert_eq!(
            actual_hex, vec.hex,
            "vector {:?} canonical bytes drifted from v1 golden",
            vec.name
        );
        total_bytes += actual.len();
        aggregate_bytes.extend_from_slice(actual);
    }
    assert_eq!(
        seen_names.len(),
        computed.len(),
        "golden vector set must be a strict bijection with computed fixtures"
    );

    let digest = ContentHash::hash(&aggregate_bytes);
    eprintln!(
        "canonical_bytes_isa_stable: matched all {} independent v{WIRE_SCHEMA_VERSION} golden vectors ({total_bytes} bytes, blake3={digest})",
        golden.vector.len()
    );
}
