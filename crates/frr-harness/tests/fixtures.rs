//! BD-0047.3 unit tests for §39.5 permanent counterexample fixtures.
//!
//! Test names follow BD-0047.3's test table verbatim:
//! - `fixtures_manifest_complete`
//! - `fixtures_digest_verified`
//! - `fixtures_removed_fails_build`
//! - `fixtures_expected_outcome_present`
//! - `fixtures_capture_record_fields`
//! - `fixtures_regenerated_from_candidate_rejected`
//! - `fixtures_known_values`

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use frr_harness::fixtures::{
    CaptureRecord, EXPECTED_CORE_FIXTURE_IDS, EXPECTED_DR_CASE_COUNT, FixtureData, FixtureError,
    FixtureSuite, PLANTED_STALE_LEGAL_FIXTURE_ID, default_fixtures_root, dr_suite_display_name,
    dr_suite_fixture_id, load_manifest, validate_capture_record, verify_permanent_fixtures,
};

static SCRATCH_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn scratch_dir(label: &str) -> PathBuf {
    let seq = SCRATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "frr-perm-fixtures-{label}-{}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create scratch dir under CARGO_TARGET_TMPDIR");
    dir
}

/// Copy `fixtures/permanent/` into a fresh scratch directory, optionally
/// skipping one fixture directory or one file inside one fixture directory.
fn copy_fixtures_tree(
    src_root: &Path,
    dst_root: &Path,
    skip_fixture_dir: Option<&str>,
    skip_file: Option<(&str, &str)>,
) {
    fs::create_dir_all(dst_root).expect("create dst root");
    for entry_res in fs::read_dir(src_root).expect("read src root") {
        let entry = entry_res.expect("dir entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        let src_path = entry.path();
        let dst_path = dst_root.join(&name);
        if src_path.is_dir() {
            if skip_fixture_dir == Some(name.as_str()) {
                continue;
            }
            fs::create_dir_all(&dst_path).expect("create fixture subdir");
            for child_res in fs::read_dir(&src_path).expect("read fixture subdir") {
                let child = child_res.expect("child entry");
                let child_name = child.file_name().to_string_lossy().into_owned();
                if skip_file == Some((name.as_str(), child_name.as_str())) {
                    continue;
                }
                let dest = dst_path.join(&child_name);
                if child.file_type().unwrap().is_dir() {
                    copy_fixtures_tree(&child.path(), &dest, None, None);
                } else {
                    fs::copy(child.path(), dest).expect("copy fixture file");
                }
            }
        } else if src_path.is_file() {
            fs::copy(&src_path, &dst_path).expect("copy top-level file");
        }
    }
}

fn flip_one_byte(path: &Path) {
    let mut bytes = fs::read(path).expect("read file to corrupt");
    assert!(!bytes.is_empty(), "cannot flip byte in empty file");
    let idx = bytes.len() / 2;
    bytes[idx] ^= 0x01;
    fs::write(path, bytes).expect("write corrupted file");
}

fn parse_i64(table: &toml::Table, key: &str) -> i64 {
    table
        .get(key)
        .and_then(toml::Value::as_integer)
        .unwrap_or_else(|| panic!("missing integer `{key}` in fixture table"))
}

fn parse_str<'a>(table: &'a toml::Table, key: &str) -> &'a str {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("missing string `{key}` in fixture table"))
}

fn parse_bool(table: &toml::Table, key: &str) -> bool {
    table
        .get(key)
        .and_then(toml::Value::as_bool)
        .unwrap_or_else(|| panic!("missing bool `{key}` in fixture table"))
}

fn parse_i64_array(table: &toml::Table, key: &str) -> Vec<i64> {
    table
        .get(key)
        .and_then(toml::Value::as_array)
        .unwrap_or_else(|| panic!("missing array `{key}`"))
        .iter()
        .map(|v| v.as_integer().expect("array element integer"))
        .collect()
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Round nonnegative exact fraction `num / den` to `digits` decimal places
/// (half-up for positive test values, formatted as `"0.xxxx"`).
fn format_4dp(num: u128, den: u128) -> String {
    let scaled = (num * 10_000 * 2 + den) / (2 * den);
    let whole = scaled / 10_000;
    let frac = scaled % 10_000;
    format!("{whole}.{frac:04}")
}

#[test]
fn fixtures_manifest_complete() {
    let root = default_fixtures_root();
    let report = verify_permanent_fixtures(&root)
        .expect("committed fixtures/permanent/ tree must pass full verification");
    assert_eq!(
        report.fixture_count,
        EXPECTED_CORE_FIXTURE_IDS.len() + usize::from(EXPECTED_DR_CASE_COUNT) + 1,
        "expected all 36 §39.5 fixtures plus the BD-0070 Gauge suite"
    );
    let gauge = report
        .fixtures
        .iter()
        .find(|f| f.id == "gauge")
        .expect("BD-0070 suite");
    assert_eq!(gauge.data_state, frr_harness::fixtures::DataState::Complete);
    assert_eq!(
        gauge.consumers.proof_obligations,
        ["PO-EPI-1", "PO-EPI-2", "PO-EPI-3", "PO-EPI-4"]
    );
    let manifest = root.join("gauge/epi/MANIFEST.toml");
    assert_eq!(
        gauge.data.inputs["blake3"].as_str().unwrap(),
        frr_harness::fixtures::compute_file_digest(&manifest).unwrap()
    );
    assert!(
        report.assertions_executed > 100,
        "verification must execute non-vacuous assertions"
    );
    for &core_id in &EXPECTED_CORE_FIXTURE_IDS {
        let found = report
            .fixtures
            .iter()
            .find(|f| f.id == core_id)
            .unwrap_or_else(|| panic!("missing core §39.5 fixture `{core_id}`"));
        assert_eq!(found.suite, FixtureSuite::Core);
        assert!(root.join(core_id).is_dir());
    }
    for case_no in 1..=EXPECTED_DR_CASE_COUNT {
        let dr_id = dr_suite_fixture_id(case_no);
        let expected_name = dr_suite_display_name(case_no);
        let found = report
            .fixtures
            .iter()
            .find(|f| f.id == dr_id)
            .unwrap_or_else(|| panic!("missing DR suite case `{dr_id}`"));
        assert_eq!(found.suite, FixtureSuite::DrSuite);
        assert_eq!(found.dr_case, Some(case_no));
        assert_eq!(found.display_name, expected_name);
        assert!(
            !found.id.to_ascii_lowercase().contains("f-dr-")
                && !found.display_name.to_ascii_lowercase().contains("f-dr-"),
            "no F-DR-* prefix may be minted"
        );
        assert!(root.join(&dr_id).is_dir());
    }
    let stale = report
        .fixtures
        .iter()
        .find(|f| f.id == PLANTED_STALE_LEGAL_FIXTURE_ID)
        .expect("planted stale legal status fixture");
    assert_eq!(stale.expected.planted_error, Some(true));
    assert_eq!(stale.expected.never_correct_in_place, Some(true));
    eprintln!(
        "fixtures_manifest_complete: verified {} fixtures ({} complete, {} pending_data), manifest_digest={}, assertions={}",
        report.fixture_count,
        report.complete_count,
        report.pending_data_count,
        report.manifest_digest,
        report.assertions_executed
    );
}

#[test]
fn fixtures_digest_verified() {
    let root = default_fixtures_root();
    verify_permanent_fixtures(&root).expect("baseline fixtures/permanent/ tree must be clean");

    // Flip a byte in each of the four file kinds in separate scratch copies.
    // Note: flipping a byte in `data.toml` or `expected.toml` also trips
    // capture digest verification; flipping a byte in `consumers.toml` or
    // `capture.toml` changes the directory digest against MANIFEST.toml.
    let targets = [
        ("f-id-1", "data.toml"),
        ("f-id-1", "expected.toml"),
        ("three-link-capital-chain", "consumers.toml"),
        ("dr-suite-case-13", "capture.toml"),
        ("gauge", "epi/temporal.toml"),
    ];
    for (fixture_id, file_name) in targets {
        let scratch = scratch_dir(&format!(
            "flip-{fixture_id}-{}",
            file_name.replace('/', "-")
        ));
        copy_fixtures_tree(&root, &scratch, None, None);
        let file_path = scratch.join(fixture_id).join(file_name);
        // Append a valid TOML comment byte so TOML parsing stays valid and only
        // the content digest changes (testing digest enforcement specifically,
        // never succeeding via a parse error).
        let mut content = fs::read_to_string(&file_path).expect("read fixture file");
        content.push_str("# tampered-byte\n");
        fs::write(&file_path, content).expect("write tampered fixture file");

        let err = match verify_permanent_fixtures(&scratch) {
            Ok(_) => panic!("tampering {fixture_id}/{file_name} must fail digest verification"),
            Err(err) => err,
        };
        assert!(
            matches!(
                err,
                FixtureError::DigestMismatch { .. } | FixtureError::CaptureDigestMismatch { .. }
            ),
            "expected digest mismatch for {fixture_id}/{file_name}, got: {err}"
        );
    }

    // Also test flipping a raw byte inside an existing comment line of a
    // committed fixture file so exact single-byte modification is checked.
    let single_byte_scratch = scratch_dir("flip-single-byte");
    copy_fixtures_tree(&root, &single_byte_scratch, None, None);
    let consumers_path = single_byte_scratch
        .join("f-lin-2-fresh-id-mutation")
        .join("consumers.toml");
    // Flip a byte inside the header comment on line 1 (stays valid UTF-8/TOML).
    let mut bytes = fs::read(&consumers_path).expect("read consumers.toml");
    assert_eq!(bytes[0], b'#');
    bytes[2] = if bytes[2] == b'X' { b'Y' } else { b'X' };
    fs::write(&consumers_path, bytes).expect("write single-byte flip");
    let err = verify_permanent_fixtures(&single_byte_scratch)
        .expect_err("single-byte flip in consumers.toml must fail manifest digest check");
    assert!(
        matches!(err, FixtureError::DigestMismatch { ref fixture_id, .. } if fixture_id == "f-lin-2-fresh-id-mutation"),
        "expected DigestMismatch for f-lin-2-fresh-id-mutation, got: {err}"
    );

    // Raw arbitrary byte flip also fails (never silently passes).
    let raw_scratch = scratch_dir("flip-raw-byte");
    copy_fixtures_tree(&root, &raw_scratch, None, None);
    flip_one_byte(&raw_scratch.join("lowest-baseline").join("data.toml"));
    assert!(
        verify_permanent_fixtures(&raw_scratch).is_err(),
        "raw flipped byte must fail verification"
    );

    eprintln!(
        "fixtures_digest_verified: verified baseline pass and digest failure across all four fixture file types + single-byte flip"
    );
}

#[test]
fn fixtures_removed_fails_build() {
    let root = default_fixtures_root();

    // Case 1: omit a listed core fixture directory in a scratch copy.
    let scratch_core = scratch_dir("remove-core");
    copy_fixtures_tree(&root, &scratch_core, Some("f-id-1"), None);
    let err = verify_permanent_fixtures(&scratch_core)
        .expect_err("removing listed core fixture f-id-1 must fail");
    assert!(
        matches!(err, FixtureError::MissingFixtureDir { ref id } if id == "f-id-1"),
        "expected MissingFixtureDir(f-id-1), got: {err}"
    );

    // Case 2: omit a listed DR suite fixture directory in a scratch copy.
    let scratch_dr = scratch_dir("remove-dr");
    copy_fixtures_tree(&root, &scratch_dr, Some("dr-suite-case-15"), None);
    let err = verify_permanent_fixtures(&scratch_dr)
        .expect_err("removing listed DR fixture dr-suite-case-15 must fail");
    assert!(
        matches!(err, FixtureError::MissingFixtureDir { ref id } if id == "dr-suite-case-15"),
        "expected MissingFixtureDir(dr-suite-case-15), got: {err}"
    );

    // Case 3: remove a fixture from MANIFEST.toml as well as its directory ->
    // completeness check still fails because §39.5 counterexamples are permanent.
    let scratch_unlisted = scratch_dir("remove-from-manifest");
    copy_fixtures_tree(&root, &scratch_unlisted, Some("lowest-baseline"), None);
    let (mut manifest, _) = load_manifest(&scratch_unlisted).expect("load scratch manifest");
    manifest.fixture.retain(|row| row.id != "lowest-baseline");
    fs::write(
        scratch_unlisted.join("MANIFEST.toml"),
        toml::to_string_pretty(&manifest).expect("serialize reduced manifest"),
    )
    .expect("write reduced manifest");
    let err = verify_permanent_fixtures(&scratch_unlisted)
        .expect_err("deleting a §39.5 row from both disk and manifest must still fail");
    assert!(
        matches!(err, FixtureError::MissingRequiredFixture { ref id } if id == "lowest-baseline"),
        "expected MissingRequiredFixture(lowest-baseline), got: {err}"
    );

    // Case 4: omit one required file inside a fixture directory.
    let scratch_file = scratch_dir("remove-file");
    copy_fixtures_tree(
        &root,
        &scratch_file,
        None,
        Some(("three-link-capital-chain", "capture.toml")),
    );
    let err = verify_permanent_fixtures(&scratch_file)
        .expect_err("removing capture.toml from a fixture must fail");
    assert!(
        matches!(
            err,
            FixtureError::MissingFile {
                ref fixture_id,
                ref file
            } if fixture_id == "three-link-capital-chain" && file == "capture.toml"
        ),
        "expected MissingFile(three-link-capital-chain/capture.toml), got: {err}"
    );

    eprintln!(
        "fixtures_removed_fails_build: verified core removal, DR removal, manifest removal and single-file removal all fail"
    );
}

#[test]
fn fixtures_expected_outcome_present() {
    let root = default_fixtures_root();
    let report = verify_permanent_fixtures(&root).expect("baseline passes");
    for fixture in &report.fixtures {
        assert!(!fixture.expected.summary.trim().is_empty());
        assert!(!fixture.expected.must_happen.is_empty());
    }

    // Plant 1: blank expected.toml.
    let scratch_blank = scratch_dir("empty-expected-blank");
    copy_fixtures_tree(&root, &scratch_blank, None, None);
    fs::write(scratch_blank.join("f-id-1").join("expected.toml"), "   \n")
        .expect("write blank expected.toml");
    let err = verify_permanent_fixtures(&scratch_blank).expect_err("blank expected.toml must fail");
    assert!(
        matches!(err, FixtureError::EmptyExpectedOutcome { ref fixture_id, .. } if fixture_id == "f-id-1"),
        "expected EmptyExpectedOutcome for blank file, got: {err}"
    );

    // Plant 2: empty summary string.
    let scratch_summary = scratch_dir("empty-expected-summary");
    copy_fixtures_tree(&root, &scratch_summary, None, None);
    fs::write(
        scratch_summary.join("f-id-1").join("expected.toml"),
        "summary = \"   \"\nmust_happen = [\"something\"]\n",
    )
    .expect("write empty summary");
    let err = verify_permanent_fixtures(&scratch_summary).expect_err("empty summary must fail");
    assert!(
        matches!(err, FixtureError::EmptyExpectedOutcome { ref fixture_id, .. } if fixture_id == "f-id-1"),
        "expected EmptyExpectedOutcome for empty summary, got: {err}"
    );

    // Plant 3: empty must_happen list.
    let scratch_list = scratch_dir("empty-expected-list");
    copy_fixtures_tree(&root, &scratch_list, None, None);
    fs::write(
        scratch_list.join("f-id-1").join("expected.toml"),
        "summary = \"present\"\nmust_happen = []\n",
    )
    .expect("write empty must_happen");
    let err =
        verify_permanent_fixtures(&scratch_list).expect_err("empty must_happen list must fail");
    assert!(
        matches!(err, FixtureError::EmptyExpectedOutcome { ref fixture_id, .. } if fixture_id == "f-id-1"),
        "expected EmptyExpectedOutcome for empty must_happen, got: {err}"
    );

    // Plant 4: DR suite fixture missing named_mutants.
    let scratch_dr = scratch_dir("empty-dr-mutants");
    copy_fixtures_tree(&root, &scratch_dr, None, None);
    fs::write(
        scratch_dr.join("dr-suite-case-13").join("expected.toml"),
        "summary = \"present\"\nmust_happen = [\"check\"]\ngreen_control = \"paired\"\nnamed_mutants = []\n",
    )
    .expect("write empty named_mutants");
    let err = verify_permanent_fixtures(&scratch_dr)
        .expect_err("DR fixture without named_mutants must fail");
    assert!(
        matches!(err, FixtureError::EmptyExpectedOutcome { ref fixture_id, .. } if fixture_id == "dr-suite-case-13"),
        "expected EmptyExpectedOutcome for missing DR mutants, got: {err}"
    );

    eprintln!(
        "fixtures_expected_outcome_present: verified blank file, empty summary, empty must_happen and empty DR mutants all rejected"
    );
}

#[test]
fn fixtures_capture_record_fields() {
    let root = default_fixtures_root();
    let sample_capture_path = root.join("f-id-1").join("capture.toml");
    let sample_raw = fs::read_to_string(&sample_capture_path).expect("read sample capture.toml");

    const TEN_FIELDS: [&str; 10] = [
        "oracle",
        "version",
        "platform",
        "inputs_digest",
        "outputs_digest",
        "command",
        "captured_by",
        "date",
        "licence",
        "candidate_independence",
    ];

    for &missing_field in &TEN_FIELDS {
        // Test A: field omitted entirely from capture.toml.
        let mut table: toml::Table = toml::from_str(&sample_raw).expect("parse capture.toml");
        table.remove(missing_field);
        let scratch = scratch_dir(&format!("cap-missing-{missing_field}"));
        copy_fixtures_tree(&root, &scratch, None, None);
        fs::write(
            scratch.join("f-id-1").join("capture.toml"),
            toml::to_string_pretty(&table).expect("serialize capture without field"),
        )
        .expect("write capture without field");
        let err = match verify_permanent_fixtures(&scratch) {
            Ok(_) => panic!("capture.toml missing `{missing_field}` must fail"),
            Err(err) => err,
        };
        assert!(
            matches!(
                err,
                FixtureError::InvalidCaptureRecord { ref field, .. } if field == missing_field
            ),
            "expected InvalidCaptureRecord for missing `{missing_field}`, got: {err}"
        );

        // Test B: field present but blank/whitespace.
        let mut blank_table: toml::Table = toml::from_str(&sample_raw).expect("parse capture.toml");
        blank_table.insert(
            missing_field.to_string(),
            toml::Value::String("   ".to_string()),
        );
        let scratch_blank = scratch_dir(&format!("cap-blank-{missing_field}"));
        copy_fixtures_tree(&root, &scratch_blank, None, None);
        fs::write(
            scratch_blank.join("f-id-1").join("capture.toml"),
            toml::to_string_pretty(&blank_table).expect("serialize blank capture field"),
        )
        .expect("write blank capture field");
        let err = match verify_permanent_fixtures(&scratch_blank) {
            Ok(_) => panic!("capture.toml with blank `{missing_field}` must fail"),
            Err(err) => err,
        };
        assert!(
            matches!(
                err,
                FixtureError::InvalidCaptureRecord { ref field, .. } if field == missing_field
            ),
            "expected InvalidCaptureRecord for blank `{missing_field}`, got: {err}"
        );
    }

    eprintln!(
        "fixtures_capture_record_fields: verified all 10 §39.10 capture fields rejected when omitted or blank"
    );
}

#[test]
fn fixtures_regenerated_from_candidate_rejected() {
    let root = default_fixtures_root();
    let sample_capture: CaptureRecord = toml::from_str(
        &fs::read_to_string(root.join("f-id-1").join("capture.toml")).expect("read capture.toml"),
    )
    .expect("parse capture.toml");

    // Baseline independent capture record must pass.
    validate_capture_record("f-id-1", &sample_capture)
        .expect("independent capture record must pass");

    // Candidate binaries in `command` must be rejected.
    let bad_commands = [
        "frr eval --fixture f-id-1 --write-expected",
        "./target/release/frr run --world shortline",
        "/usr/local/bin/frrd --snapshot out.json",
        "cargo run -p frr-kernel -- --dump-trace",
        "cargo run --bin frr -- check",
        "frr-cli solve --fixture three-link-capital-chain",
    ];
    for cmd in bad_commands {
        let mut forged = sample_capture.clone();
        forged.command = cmd.to_string();
        let err = match validate_capture_record("f-id-1", &forged) {
            Ok(_) => panic!("candidate command `{cmd}` must be rejected"),
            Err(err) => err,
        };
        assert!(
            matches!(
                err,
                FixtureError::CandidateOracleForbidden { ref field, .. } if field == "command"
            ),
            "expected CandidateOracleForbidden on command `{cmd}`, got: {err}"
        );
    }

    // Candidate binaries/crates named in `oracle` must also be rejected.
    for bad_oracle in ["frr", "frrd", "frr-core", "frr-kernel"] {
        let mut forged = sample_capture.clone();
        forged.oracle = bad_oracle.to_string();
        let err = match validate_capture_record("f-id-1", &forged) {
            Ok(_) => panic!("candidate oracle `{bad_oracle}` must be rejected"),
            Err(err) => err,
        };
        assert!(
            matches!(
                err,
                FixtureError::CandidateOracleForbidden { ref field, .. } if field == "oracle"
            ),
            "expected CandidateOracleForbidden on oracle `{bad_oracle}`, got: {err}"
        );
    }

    // End-to-end check through `verify_permanent_fixtures` on a scratch tree
    // whose capture record invokes `frr` as oracle.
    let scratch = scratch_dir("candidate-oracle-tree");
    copy_fixtures_tree(&root, &scratch, None, None);
    let mut forged = sample_capture;
    forged.command = "frr eval --fixture f-id-1".to_string();
    fs::write(
        scratch.join("f-id-1").join("capture.toml"),
        toml::to_string_pretty(&forged).expect("serialize forged capture"),
    )
    .expect("write forged capture");
    let err = verify_permanent_fixtures(&scratch)
        .expect_err("scratch tree with frr command in capture.toml must fail");
    assert!(
        matches!(
            err,
            FixtureError::CandidateOracleForbidden { ref fixture_id, .. } if fixture_id == "f-id-1"
        ),
        "expected CandidateOracleForbidden through verify_permanent_fixtures, got: {err}"
    );

    eprintln!(
        "fixtures_regenerated_from_candidate_rejected: verified candidate frr binaries in command and oracle are rejected"
    );
}

#[test]
fn fixtures_known_values() {
    let root = default_fixtures_root();
    let report = verify_permanent_fixtures(&root).expect("baseline passes");
    let get = |id: &str| {
        report
            .fixtures
            .iter()
            .find(|f| f.id == id)
            .unwrap_or_else(|| panic!("fixture `{id}` not found"))
    };

    // 1. F-ID-1: delta(Y) = rho^2 / (Var(X) + sigma_e^2) = (99/100)^2 / (1 + 1/100) = 9801/10100 -> 0.9704.
    let fid1 = get("f-id-1");
    let var_x_num = parse_i64(&fid1.data.inputs, "prior_var_x_num") as u128;
    let var_x_den = parse_i64(&fid1.data.inputs, "prior_var_x_den") as u128;
    let var_y_num = parse_i64(&fid1.data.inputs, "prior_var_y_num") as u128;
    let var_y_den = parse_i64(&fid1.data.inputs, "prior_var_y_den") as u128;
    let rho_num = parse_i64(&fid1.data.inputs, "prior_corr_num") as u128;
    let rho_den = parse_i64(&fid1.data.inputs, "prior_corr_den") as u128;
    let err_num = parse_i64(&fid1.data.inputs, "obs_error_var_x_num") as u128;
    let err_den = parse_i64(&fid1.data.inputs, "obs_error_var_x_den") as u128;
    assert_eq!(var_x_num, var_x_den, "F-ID-1 prior Var(X) = 1");
    assert_eq!(var_y_num, var_y_den, "F-ID-1 prior Var(Y) = 1");
    // Var(Z) = Var(X) + Var(eps) = (var_x_num*err_den + err_num*var_x_den) / (var_x_den*err_den).
    let var_z_num = var_x_num * err_den + err_num * var_x_den;
    let var_z_den = var_x_den * err_den;
    // delta(Y) = (rho^2 * Var(X) * Var(Y)) / (Var(Y) * Var(Z)) = (rho_num^2 * var_x_num * var_z_den) / (rho_den^2 * var_x_den * var_z_num).
    let raw_num = rho_num * rho_num * var_x_num * var_z_den;
    let raw_den = rho_den * rho_den * var_x_den * var_z_num;
    let g = gcd_u128(raw_num, raw_den);
    let delta_num = raw_num / g;
    let delta_den = raw_den / g;
    assert_eq!(delta_num, 9_801);
    assert_eq!(delta_den, 10_100);
    assert_eq!(format_4dp(delta_num, delta_den), "0.9704");
    assert_eq!(
        parse_i64(&fid1.expected.values, "contraction_delta_y_num") as u128,
        delta_num
    );
    assert_eq!(
        parse_i64(&fid1.expected.values, "contraction_delta_y_den") as u128,
        delta_den
    );
    assert_eq!(
        parse_str(&fid1.expected.values, "contraction_delta_y_4dp"),
        "0.9704"
    );
    assert!(parse_bool(&fid1.expected.values, "y_never_identified"));

    // 2. F-LIN-2 (6% fresh-ID mutation -> 0.8868 < 0.90) & F-LIN-1 (5% -> 0.9048 >= 0.90).
    let flin = get("f-lin-2-fresh-id-mutation");
    let total = parse_i64(&flin.data.inputs, "total_fraarcids") as u128;
    let repl_6 = parse_i64(&flin.data.inputs, "f_lin_2_replaced_with_fresh_ids") as u128;
    let repl_5 = parse_i64(&flin.data.inputs, "f_lin_1_replaced_with_fresh_ids") as u128;
    let thresh_num = parse_i64(&flin.data.inputs, "kill_net_2_threshold_num") as u128;
    let thresh_den = parse_i64(&flin.data.inputs, "kill_net_2_threshold_den") as u128;

    let j2_num_raw = total - repl_6;
    let j2_den_raw = total + repl_6;
    let g2 = gcd_u128(j2_num_raw, j2_den_raw);
    let (j2_num, j2_den) = (j2_num_raw / g2, j2_den_raw / g2);
    assert_eq!((j2_num, j2_den), (47, 53));
    assert_eq!(format_4dp(j2_num, j2_den), "0.8868");
    assert!(
        j2_num * thresh_den < thresh_num * j2_den,
        "F-LIN-2 must be strictly below KILL-NET-2 threshold 0.90"
    );
    assert_eq!(
        parse_i64(&flin.expected.values, "f_lin_2_jaccard_num") as u128,
        j2_num
    );
    assert_eq!(
        parse_i64(&flin.expected.values, "f_lin_2_jaccard_den") as u128,
        j2_den
    );
    assert_eq!(
        parse_str(&flin.expected.values, "f_lin_2_jaccard_4dp"),
        "0.8868"
    );
    assert!(parse_bool(
        &flin.expected.values,
        "f_lin_2_fires_kill_net_2"
    ));

    let j1_num_raw = total - repl_5;
    let j1_den_raw = total + repl_5;
    let g1 = gcd_u128(j1_num_raw, j1_den_raw);
    let (j1_num, j1_den) = (j1_num_raw / g1, j1_den_raw / g1);
    assert_eq!((j1_num, j1_den), (19, 21));
    assert_eq!(format_4dp(j1_num, j1_den), "0.9048");
    assert!(
        j1_num * thresh_den >= thresh_num * j1_den,
        "F-LIN-1 must stay at or above 0.90"
    );
    assert_eq!(
        parse_i64(&flin.expected.values, "f_lin_1_jaccard_num") as u128,
        j1_num
    );
    assert_eq!(
        parse_i64(&flin.expected.values, "f_lin_1_jaccard_den") as u128,
        j1_den
    );
    assert_eq!(
        parse_str(&flin.expected.values, "f_lin_1_jaccard_4dp"),
        "0.9048"
    );
    assert!(!parse_bool(
        &flin.expected.values,
        "f_lin_1_fires_kill_net_2"
    ));

    // 3. Three-link capital chain: pairwise surrogate = -$3M vs true = +$7M.
    let cap = get("three-link-capital-chain");
    let link_costs = parse_i64_array(&cap.data.inputs, "link_costs_usd");
    let standalone = parse_i64_array(&cap.data.inputs, "standalone_benefits_usd");
    let pair_interactions = parse_i64_array(&cap.data.inputs, "pair_interaction_benefits_usd");
    let full_benefit = parse_i64(&cap.data.inputs, "full_path_benefit_usd");

    let total_cost: i64 = link_costs.iter().sum();
    let total_standalone: i64 = standalone.iter().sum();
    let total_pairs: i64 = pair_interactions.iter().sum();
    let pairwise_surrogate = total_standalone - total_cost + total_pairs;
    let true_bundle = full_benefit - total_cost;

    assert_eq!(pairwise_surrogate, -3_000_000);
    assert_eq!(true_bundle, 7_000_000);
    assert_eq!(
        parse_i64(&cap.expected.values, "pairwise_surrogate_net_usd"),
        pairwise_surrogate
    );
    assert_eq!(
        parse_i64(&cap.expected.values, "true_bundle_net_usd"),
        true_bundle
    );

    // 4. Independent sanity check on additional stored arithmetic fixtures:
    //    lowest-baseline, DR-6 (50 J), DR-10 (480 h / 3 emp), DR-12 (23/10),
    //    DR-13 ([-15, 25]), DR-17 (+50/11).
    let lb = get("lowest-baseline");
    let baselines = parse_i64_array(&lb.data.inputs, "baseline_errors_num");
    let candidate = parse_i64(&lb.data.inputs, "candidate_error_num");
    let lowest = *baselines.iter().min().expect("non-empty baselines");
    assert_eq!(lowest, 20);
    assert!(candidate > lowest);
    assert!(!parse_bool(&lb.expected.values, "candidate_passes"));

    let dr6 = get("dr-suite-case-06");
    let k = parse_i64(&dr6.data.inputs, "draft_gear_stiffness_n_per_m") as i128;
    let dx_mm = parse_i64(&dr6.data.inputs, "compression_mm") as i128;
    let energy_j = (k * dx_mm * dx_mm) / (2 * 1_000_000);
    assert_eq!(energy_j, 50);
    assert_eq!(
        parse_i64(&dr6.expected.values, "stored_energy_joules") as i128,
        energy_j
    );

    let dr10 = get("dr-suite-case-10");
    let starts = parse_i64(&dr10.data.inputs, "starts");
    let hours = parse_i64(&dr10.data.inputs, "hours_per_start");
    let persons = parse_i64(&dr10.data.inputs, "crew_size_persons");
    let monthly = parse_i64(&dr10.data.inputs, "monthly_hours_per_employee");
    assert_eq!(starts * hours * persons, 480);
    assert_eq!((starts * hours * persons) / monthly, 3);
    assert_eq!(parse_i64(&dr10.expected.values, "employee_hours"), 480);
    assert_eq!(parse_i64(&dr10.expected.values, "required_employees"), 3);

    let dr13 = get("dr-suite-case-13");
    let lhs_lo = parse_i64(&dr13.data.inputs, "lhs_lower");
    let lhs_hi = parse_i64(&dr13.data.inputs, "lhs_upper");
    let rhs_lo = parse_i64(&dr13.data.inputs, "rhs_lower");
    let rhs_hi = parse_i64(&dr13.data.inputs, "rhs_upper");
    assert_eq!(lhs_lo - rhs_hi, -15);
    assert_eq!(lhs_hi - rhs_lo, 25);
    assert_eq!(parse_i64(&dr13.expected.values, "unpaired_lower"), -15);
    assert_eq!(parse_i64(&dr13.expected.values, "unpaired_upper"), 25);

    let dr17 = get("dr-suite-case-17");
    let draw = parse_i64(&dr17.data.inputs, "draw_t0");
    let repay = parse_i64(&dr17.data.inputs, "repay_t1");
    let df_num = parse_i64(&dr17.data.inputs, "discount_factor_exp_neg_beta_num");
    let df_den = parse_i64(&dr17.data.inputs, "discount_factor_exp_neg_beta_den");
    // 100 - 105 * 10 / 11 = (1100 - 1050) / 11 = 50 / 11.
    assert_eq!(draw * df_den - repay * df_num, 50);
    assert_eq!(
        parse_i64(&dr17.expected.values, "scenario_cash_utility_num"),
        50
    );
    assert_eq!(
        parse_i64(&dr17.expected.values, "scenario_cash_utility_den"),
        11
    );

    // Ensure `FixtureData` parses directly for the planted stale legal status.
    let stale_data: FixtureData = toml::from_str(
        &fs::read_to_string(root.join(PLANTED_STALE_LEGAL_FIXTURE_ID).join("data.toml"))
            .expect("read planted stale legal data"),
    )
    .expect("parse planted stale legal data");
    assert_eq!(parse_str(&stale_data.inputs, "planted_status"), "InForce");
    assert_eq!(parse_str(&stale_data.inputs, "vacated_date"), "2025-07-08");

    eprintln!(
        "fixtures_known_values: recomputed F-ID-1 (9801/10100=0.9704), F-LIN-2 (47/53=0.8868), F-LIN-1 (19/21=0.9048), capital chain (-3M/+7M), lowest-baseline, DR-6, DR-10, DR-13, DR-17"
    );
}
