//! BD-0032.1 test 11. Run the real Cab process and inspect its single envelope.
use frr_ingest::fixture::{Fixtures, PARSER_ID};
use serde_json::Value;
use std::process::Command;

fn run(args: &[&str], expected: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "src", "interpret"])
        .args(args)
        .output()
        .unwrap();
    let diagnostics = String::from_utf8(out.stderr).unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    for private in [
        "1.123",
        "../../secret",
        "private-filename",
        "example.invalid",
        "fixture-local",
    ] {
        assert!(
            !stdout.contains(private) && !diagnostics.contains(private),
            "response exposed a caller value or source field"
        );
    }
    eprint!("{diagnostics}");
    assert_eq!(out.status.code(), Some(expected), "{stdout}");
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    let env: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["warnings"][0]["code"], "degraded.read_only");
    env
}

#[test]
fn interpret_verb_exits() {
    let mut fixtures = Fixtures::load().unwrap();
    let input = fixtures.input.0.to_string();
    let bad = fixtures.malformed.0.to_string();
    let expected = fixtures.interpret(&input, PARSER_ID).unwrap();
    let ok = run(&["--snapshot", &input, "--parser", PARSER_ID], 0);
    assert_eq!(ok["event"], "frr.src.interpret/1");
    assert!(ok.get("refusal").is_none());
    assert_eq!(ok["data"]["synthetic"], true);
    assert_eq!(ok["data"]["admitted"], false);
    assert_eq!(ok["data"]["interpretation_id"], expected.id().0.to_string());
    let record = &ok["data"]["interpretation"];
    assert_eq!(record["snapshot"], input);
    assert_eq!(record["parser"], expected.parser.0.to_string());
    assert_eq!(
        record["canonical"],
        include_str!("../../../fixtures/ingest/SRC-US-066/0.1/expected.digest").trim()
    );
    assert_eq!(
        record["schema"],
        serde_json::to_value(&expected.schema).unwrap()
    );
    let keyed = run(
        &[
            "--snapshot",
            &input,
            "--parser",
            &expected.parser.0.to_string(),
            "--key",
            "fixture-local",
        ],
        0,
    );
    assert_eq!(keyed["data"], ok["data"]);

    let err = run(&["--snapshot", &bad, "--parser", PARSER_ID], 3);
    let refusal = &err["refusal"];
    assert_eq!(err["event"], ok["event"]);
    assert_eq!(refusal["code"], "RC-275");
    // The Cab carries the registered schema name even when repair is unavailable.
    assert_eq!(refusal["repair"], "none");
    assert_eq!(err["next_actions"], serde_json::json!([]));
    assert_eq!(refusal["family"], "Evidence");
    assert_eq!(refusal["exit"], 3);
    assert_eq!(refusal["retry"]["kind"], "never");
    let parse = &err["data"]["parse_refusal"];
    assert_eq!(parse["code"], refusal["code"]);
    assert_eq!(parse["row"], 2);
    assert!(parse["detail"].as_str().unwrap().starts_with("usd:"));
    assert!(err["data"].get("interpretation").is_none());
    eprintln!(
        "Verified the real CLI, stable interpretation {}, refusal {} at row 2.",
        expected.id().0,
        refusal["code"]
    );
}

#[test]
fn fixture_scope_is_read_only() {
    let input = Fixtures::load().unwrap().input.0.to_string();
    for (s, p) in [
        ("../../secret", PARSER_ID),
        ("https://example.invalid", PARSER_ID),
        (&input, "private-filename"),
    ] {
        let env = run(&["--snapshot", s, "--parser", p], 3);
        assert_eq!(env["data"]["parse_refusal"]["code"], "RC-275");
        assert_eq!(env["refusal"]["repair"], "none");
        assert_eq!(env["next_actions"], serde_json::json!([]));
        assert!(env["data"]["parse_refusal"]["row"].is_null());
    }
    assert_eq!(run(&[], 4)["refusal"]["code"], "RC-612");
    assert_eq!(run(&["--snapshot", &input], 4)["refusal"]["code"], "RC-612");
    for flag in ["--rebuild", "--emit", "--scope", "--region", "--offline"] {
        assert_eq!(
            run(
                &["--snapshot", &input, "--parser", PARSER_ID, flag, "request"],
                4
            )["refusal"]["code"],
            "RC-612"
        );
    }
    assert!(
        run(
            &[
                "--snapshot",
                &input,
                "--snapshot",
                &input,
                "--parser",
                PARSER_ID
            ],
            2
        )
        .get("refusal")
        .is_none()
    );
    eprintln!("Refused paths, unknown parser, duplicate flags and daemon-only requests.");
}

/// BD-0032.3.3: an AgTransport excerpt interprets through the same verb, and
/// the envelope says the rows are real (not synthetic) and still unadmitted.
#[test]
fn agtransport_excerpt_interprets() {
    let excerpts = frr_ingest::excerpts::Excerpts::load().unwrap();
    let parser = frr_ingest::excerpts::parser_id("SRC-US-049");
    let snapshot = excerpts.snapshot_of(&parser).unwrap().0.to_string();
    let ok = run(&["--snapshot", &snapshot, "--parser", &parser], 0);
    assert_eq!(ok["data"]["synthetic"], false);
    assert_eq!(ok["data"]["admitted"], false);
    let record = &ok["data"]["interpretation"];
    assert_eq!(record["snapshot"], snapshot);
    assert_eq!(record["schema"]["source"], "SRC-US-049");
    assert_eq!(
        record["canonical"],
        include_str!("../../../fixtures/ingest/SRC-US-049/1.0/expected.digest").trim()
    );
    // An excerpt id with another dataset's parser is refused, not misread.
    let other = frr_ingest::excerpts::parser_id("SRC-US-044");
    let refused = run(&["--snapshot", &snapshot, "--parser", &other], 3);
    assert_eq!(refused["data"]["parse_refusal"]["code"], "RC-275");
}

#[test]
fn same_source_portal_layouts_select_their_own_pins() {
    use frr_ingest::excerpts::{Excerpts, PORTAL, PORTAL_CHICAGO};
    let excerpts = Excerpts::load().unwrap();
    for (parser, other, major, pin) in [
        (
            PORTAL,
            PORTAL_CHICAGO,
            1,
            include_str!("../../../fixtures/ingest/SRC-US-042/1.0/expected.digest"),
        ),
        (
            PORTAL_CHICAGO,
            PORTAL,
            2,
            include_str!("../../../fixtures/ingest/SRC-US-042/2.0/expected.digest"),
        ),
    ] {
        let id = excerpts.snapshot_of(parser).unwrap().0.to_string();
        let ok = run(&["--snapshot", &id, "--parser", parser], 0);
        let record = &ok["data"]["interpretation"];
        assert_eq!(record["snapshot"], id);
        assert_eq!(record["schema"]["source"], "SRC-US-042");
        assert_eq!(record["schema"]["major"], major);
        assert_eq!(record["schema"]["minor"], 0);
        assert_eq!(record["canonical"], pin.trim());
        assert_eq!(ok["data"]["synthetic"], false);
        assert_eq!(ok["data"]["admitted"], false);
        let swapped = run(&["--snapshot", &id, "--parser", other], 3);
        assert_eq!(swapped["refusal"]["code"], "RC-275");
        assert_eq!(
            swapped["data"]["parse_refusal"]["detail"],
            "snapshot schema incompatible with parser"
        );
        assert!(swapped["data"].get("interpretation").is_none());
        eprintln!("SRC-US-042 {major}.0: {parser} matched the reviewed table, {other} refused");
    }
}
