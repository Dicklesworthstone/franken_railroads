//! The checked Cab paths for BD-0290.3. Test the public workbook and
//! the isolated known answer independently. No network use in unit tests.
use frr_cli::{
    r1::{Error, compare},
    rebuild::{Fault, rebuild},
    registry,
};
use frr_ingest::r1::compare::{Error as Evidence, REGISTRY};
use frr_verbs::grammar::Input;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn request(fields: Value, plant: Option<&Path>) -> Option<Result<Value, Error>> {
    let entry = registry().lookup("src.compare").unwrap();
    let input = Input::from_wire(entry, fields).unwrap();
    compare(&input, plant)
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "r1-{}-{}",
        std::process::id(),
        std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
    ))
}

#[test]
fn cab_comparison_checks_population_before_grading() {
    let req = |fields| request(fields, None).unwrap();
    let d = req(json!({"operands":"720AD,755L104"})).unwrap();
    assert_eq!(d["source"], "SRC-US-032");
    assert_eq!(d["synthetic"], false);
    assert_eq!(d["admitted"], false);
    assert_eq!(d["snapshot_set"].as_array().unwrap().len(), 1);
    let c = &d["comparison"];
    assert_eq!(c["operands"][0]["million_gtm"]["rounded"], 111_987_446);
    assert_eq!(c["operands"][1]["million_gtm"]["rounded"], 1_119_892_875);
    assert_eq!(c["residual_display"], "-0.0016%");
    assert_eq!(c["disposition"], "ScopeDiscrepancy");
    assert!(d["target_percent"].is_null() && c["witness"].is_null());
    let graded =
        req(json!({"operands":"720AD,755L104","witness":"test-only-common-workbook"})).unwrap();
    assert_eq!(graded["comparison"]["disposition"], "Pass");
    assert_eq!(graded["comparison"]["operands"], c["operands"]);
    assert_eq!(graded["synthetic"], true);
    assert_eq!(graded["admitted"], false);
    assert_eq!(graded["target_percent"], "0.1");
    for name in [
        "outside",
        "test-only-common-population",
        "seeded",
        "../witness.json",
    ] {
        assert_eq!(
            req(json!({"operands":"720AD,755L104","witness":name})),
            Err(Error::Evidence(Evidence::Witness))
        );
    }
    for name in ["720TOTAL,755L104", "720AD,755L103", "720AD,720AD"] {
        assert_eq!(
            req(json!({"operands":name})),
            Err(Error::Evidence(Evidence::Operand))
        );
    }
    for fields in [
        json!({"operands":"720AD"}),
        json!({"operands":"720AD,755L104,extra"}),
        json!({"operands":"720AD,755L104","mirror":"SRC-US-042"}),
    ] {
        assert_eq!(req(fields), Err(Error::Usage));
    }
    assert!(request(json!({"freeze_frame":"src"}), None).is_none());
    println!(
        "Open workbook {}, both table ids, test-only witness, bad selectors and no implied admission",
        d["snapshot_digest"]
    );
}

const SHORTCUT: &str = r#"
["720TOTAL"]
schedule = 720
lines = [6]
columns = "b*c"
unit = "million_gtm"
scale = 100
rounding = "half_even"
"#;

#[test]
fn offline_cab_uses_only_the_fixed_workbook_and_registered_pair() {
    // Even in a directory containing the negative control the public
    // command must never install it as the operand registry.
    let dir = root();
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("r1_operands.toml"),
        format!("{REGISTRY}{SHORTCUT}"),
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_frr"))
            .current_dir(&dir)
            .env("E2E_RUN_DIR", &dir)
            .args(["--robot", "src", "compare"])
            .args(args)
            .output()
            .unwrap();
        let diagnostics = String::from_utf8(out.stderr).unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        eprint!("{diagnostics}");
        assert!(!stdout.contains("private-witness") && !diagnostics.contains("private-witness"));
        assert_eq!(stdout.lines().count(), 1);
        let reply: Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(reply["data_digest"], frr_cli::data_digest(&reply["data"]));
        assert_eq!(reply["reality"], "no-claim");
        (out.status.code().unwrap(), reply)
    };
    let args = ["--operands", "720AD,755L104"];
    let (exit, raw) = run(&args);
    assert_eq!(exit, 0);
    assert_eq!(raw["event"], "frr.src.compare/1");
    let data = &raw["data"];
    assert_eq!(
        *data,
        request(json!({"operands":args[1]}), None).unwrap().unwrap()
    );
    assert_eq!(data["comparison"]["disposition"], "ScopeDiscrepancy");
    assert_eq!(data["comparison"]["residual_display"], "-0.0016%");
    assert_eq!(
        data["comparison"]["residual_percent"],
        json!({"num":-14732,"den":8959143})
    );
    assert!(data["target_percent"].is_null());
    let (exit, graded) = run(&[args[0], args[1], "--witness", "test-only-common-workbook"]);
    assert_eq!(exit, 0);
    assert_eq!(graded["data"]["synthetic"], true);
    assert_eq!(graded["data"]["admitted"], false);
    assert_eq!(graded["data"]["comparison"]["disposition"], "Pass");
    assert_eq!(
        graded["data"]["comparison"]["operands"],
        data["comparison"]["operands"]
    );
    let denied: &[&[&str]] = &[
        &["--operands", "720TOTAL,755L104"],
        &[args[0], args[1], "--witness", "test-only-common-population"],
        &[args[0], args[1], "--witness", "../private-witness"],
        &[args[0], args[1], "--witness", "seeded"],
    ];
    for flags in denied {
        let (_, rejected) = run(flags);
        assert_ne!(rejected["data"]["served"], true);
        assert!(rejected["data"].get("comparison").is_none());
        assert!(rejected["data"].get("controls").is_none());
    }
    for flags in [
        [args[0], args[1], "--mirror", "SRC-US-043"],
        [args[0], args[1], "--freeze-frame", "week0-bnsf-2026-11-18"],
    ] {
        let (exit, rejected) = run(&flags);
        assert_eq!(exit, 2);
        assert_eq!(rejected["event"], "frr.usage/1");
    }
    eprintln!(
        "Independent Cab process read {} without grading an unwitnessed comparison",
        data["snapshot_digest"]
    );
}

#[test]
fn shortcut_operand_registered() {
    let dir = root();
    fs::create_dir(&dir).unwrap();
    let path = dir.join("r1_operands.toml");
    let shortcut = || json!({"operands":"720TOTAL,755L104"});
    let planted = || request(shortcut(), Some(&dir)).unwrap();
    for bad in [
        REGISTRY.into(),
        REGISTRY.replace("1, 2, 3, 4", "6"),
        "x".repeat(4097),
    ] {
        let file = dir.join(format!("bad-{}", bad.len()));
        fs::create_dir(&file).unwrap();
        fs::write(file.join("r1_operands.toml"), bad).unwrap();
        assert_eq!(
            request(shortcut(), Some(&file)),
            Some(Err(Error::Evidence(Evidence::Registry)))
        );
    }
    assert!(planted().is_err());
    let ctx = frr_cli::Context::from_process();
    let mut argv = [
        "--robot",
        "src",
        "compare",
        "--operands",
        "720TOTAL,755L104",
    ]
    .map(String::from);
    let invoke = |args: &[String]| frr_cli::r1::run_shortcut(args, &ctx, &dir);
    let absent: Value = serde_json::from_str(&invoke(&argv).stdout).unwrap();
    assert!(absent["data"].get("comparison").is_none());
    fs::write(path, format!("{REGISTRY}{SHORTCUT}")).unwrap();
    let d = planted().unwrap();
    let outcome = invoke(&argv);
    assert_eq!(outcome.exit, 0);
    assert_eq!(outcome.stdout.lines().count(), 1);
    let env: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(env["event"], "frr.src.compare/1");
    assert_eq!(env["data"], d);
    assert_eq!(env["reality"], "no-claim");
    assert!(env["refusal"].is_null() && env["claim_type"].is_null());
    let mut witnessed = argv.to_vec();
    witnessed.extend(["--witness".into(), "test-only-common-workbook".into()]);
    let denied: Value = serde_json::from_str(&invoke(&witnessed).stdout).unwrap();
    assert!(denied["data"].get("comparison").is_none());
    argv[4] = "720AD,755L104".into();
    let proper: Value = serde_json::from_str(&invoke(&argv).stdout).unwrap();
    assert_eq!(proper["data"]["planted"], false);
    assert_eq!(d["admitted"], false);
    assert_eq!(d["planted"], true);
    assert_eq!(d["synthetic"], true);
    assert_eq!(
        d["comparison"]["operands"][0]["million_gtm"]["rounded"],
        146_506_278
    );
    assert_eq!(d["comparison"]["residual_display"], "30.8217%");
    assert_eq!(d["comparison"]["disposition"], "ScopeDiscrepancy");
    assert_eq!(
        request(shortcut(), None),
        Some(Err(Error::Evidence(Evidence::Operand)))
    );
    println!("Isolated registry admits the real 6(b) × 6(c) product only in the negative run");
}

#[test]
#[cfg(unix)]
fn offline_rebuild_byte_identical() {
    let root = root();
    let stage = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../e2e/lib/fetch_split.py");
    assert!(
        std::process::Command::new("python3")
            .arg("-IB")
            .arg(stage)
            .arg("stage-r1")
            .arg(&root)
            .status()
            .unwrap()
            .success()
    );
    let entry = registry().lookup("src.interpret").unwrap();
    let input = Input::parse(
        entry,
        [],
        [
            (3, "--rebuild", None),
            (4, "--offline", None),
            (5, "--scope", Some("r1-720-755")),
        ],
    )
    .unwrap();
    let run = |p: &Path| rebuild(&input, p).unwrap();
    let result = run(&root).unwrap();
    assert_eq!(result, run(&root).unwrap());
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_frr"))
        .args([
            "--robot",
            "src",
            "interpret",
            "--offline",
            "--rebuild",
            "--scope",
            "r1-720-755",
        ])
        .current_dir(&root)
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success());
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["event"], "frr.src.interpret/1");
    assert_eq!(answer["reality"], "no-claim");
    assert_eq!(answer["data"], result);
    assert_eq!(result["snapshot_set"].as_array().unwrap().len(), 2);
    assert_eq!(
        result["snapshot_digest"],
        "cf880a8b68c8d954e2d0874b0ff6f46306d6053d4cbfe483a6e26f0aed6ad656"
    );
    assert_eq!(result["admitted"], false);
    let items = result["artifacts"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    for (item, name) in items.iter().zip(["r1-720", "r1-755", "r1.known_answers"]) {
        assert_eq!(item["name"], name);
        assert_eq!(item["digest"], item["expected"]);
        assert_eq!(item["equal"], true);
        assert_eq!(item["detail"]["quarantined_test_only"], true);
    }
    assert_eq!(
        items[2]["digest"],
        "cd9a2bb88b3d681af6e209e465222a203612232c7bf63fefa7cde6385b62676c"
    );
    assert_eq!(
        items[2]["detail"]["receipt"].as_str().unwrap().as_bytes(),
        include_bytes!("../../../fixtures/ingest/SRC-US-094/1.0/known_answers.json")
    );
    assert_eq!(run(&root.join("refusal.live_720")), Err(Fault::LiveFetch));
    assert_eq!(run(&root.join("empty")), Err(Fault::Input));
    println!(
        "BNSF snapshots verified twice, all three outputs match, missing input and live redirect refused"
    );
}
