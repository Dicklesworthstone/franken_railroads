//! Run Cab as a separate process. Even the successful examples are synthetic.
use frr_ingest::query::fixture::{Fixture, capabilities};
use serde_json::{Value, json};
use std::process::Command;

fn run(args: &[&str], exit: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "src", "query"])
        .args(args)
        .output()
        .unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    let diagnostics = String::from_utf8(out.stderr).unwrap();
    assert!(!line.contains("private-input") && !diagnostics.contains("private-input"));
    eprint!("{diagnostics}");
    assert_eq!(out.status.code(), Some(exit), "{line}");
    assert_eq!(line.lines().count(), 1, "single robot envelope");
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v["data_digest"], frr_cli::data_digest(&v["data"]));
    assert_eq!(v["warnings"][0]["code"], "degraded.read_only");
    v
}
fn query(name: &str, exit: i32) -> Value {
    let env = run(
        &["--source", "SRC-US-066", "--at", &format!("fixture:{name}")],
        exit,
    );
    assert_eq!(env["event"], "frr.src.query/1");
    assert_eq!(env["data"]["synthetic"], true);
    env
}

#[test]
fn cab_evidence_cut_is_the_waybill_answer() {
    for (case, mass) in [
        ("desk-a:t1", 9072),
        ("desk-b:t1", 9072),
        ("desk-a:t2", 18144),
        ("desk-b:t2", 9072),
        ("desk-a:t3", 18144),
        ("desk-b:t3", 18144),
        ("desk-a:dated", 18144),
        ("desk-b:dated", 9072),
    ] {
        let env = query(case, 0);
        let data = &env["data"];
        let mut f = Fixture::load().unwrap();
        let (desk, at) = f.request(case).unwrap();
        let grants = capabilities(false);
        let answer = f.archive.query(desk.session(&grants), &at).unwrap();
        assert_eq!(data["served"], true);
        assert_eq!(data["reconstructed_first_known"], false);
        assert!(data["claim"].is_null());
        assert_eq!(data["rows"][0]["mass"], mass, "{case}");
        assert_eq!(data["rows"], json!(answer.table.rows));
        assert_eq!(data["cut"], json!(answer.id.digest()));
        assert_eq!(data["admission"], json!(answer.admission.0));
        assert_eq!(data["answer_digest"], json!(answer.output_digest));
        assert_eq!(data["record"], json!(answer.record));
        assert_eq!(data["at"], json!(at));
    }
    let env = query("desk-a:hindcast", 0);
    let data = &env["data"];
    assert_eq!(data["reconstructed_first_known"], true);
    assert_eq!(data["claim"]["reconstructed_first_known"], true);
    assert_eq!(data["claim"]["cut"], data["cut"]);
    assert_eq!(
        data["claim"]["value"],
        json!({"value_kind":"exact","payload":9072})
    );
    assert_eq!(data["claim"]["class"], "synthetic");
    assert_eq!(data["claim"]["colour"]["kind"], "unrated");
    assert_eq!(data["record"]["committed_at"], data["at"]["anchor"]);
    assert!(
        data["record"]["first_known_at"].as_i64().unwrap() > data["at"]["cutoff"].as_i64().unwrap()
    );
    assert_eq!(
        env["data_digest"],
        query("desk-a:hindcast", 0)["data_digest"]
    );
    eprintln!(
        "Cab and Waybill agree for six actor cuts, two dated controls and the labelled mass hindcast"
    );
}

#[test]
fn cab_requires_both_grant_and_basis() {
    for (name, code, exit) in [
        ("desk-a:no-basis", "RC-250", 3),
        ("desk-b:unwitnessed", "RC-251", 3),
        ("desk-a:withdrawn", "RC-302", 7),
        ("desk-a:private-input", "RC-250", 3),
    ] {
        let env = query(name, exit);
        assert_eq!(env["refusal"]["code"], code);
        assert_eq!(env["refusal"]["exit"], exit);
        assert_eq!(env["next_actions"], json!([]));
        for key in [
            "rows",
            "claim",
            "record",
            "admission",
            "cut",
            "table_digest",
        ] {
            assert!(env["data"].get(key).is_none(), "refusal exposed {key}");
        }
    }
    eprintln!("RC-250 / RC-251 / RC-302 before any actor data");
}

#[test]
fn offline_read_is_only_the_explicit_fixture() {
    for args in [
        &[][..],
        &["--source", "SRC-US-066"],
        &["--at", "fixture:desk-a:t2"],
        &["--source", "SRC-US-001", "--at", "fixture:desk-a:t2"],
        &["--source", "SRC-US-066", "--at", "desk-a:t2"],
        &[
            "--source",
            "SRC-US-066",
            "--at",
            "fixture:desk-a:t2",
            "--reviews",
            "pending",
        ],
        &[
            "--source",
            "SRC-US-066",
            "--at",
            "fixture:desk-a:t2",
            "--candidates",
            "pending",
        ],
        &[
            "--source",
            "SRC-US-066",
            "--at",
            "fixture:desk-a:t2",
            "--cursor",
            "page-2",
        ],
    ] {
        let env = run(args, 0);
        assert_eq!(env["data"]["served"], false);
        assert!(env["data"].get("synthetic").is_none());
        assert!(env["data"]["result"].is_null());
    }
    let help = run(&["--help"], 0);
    let samples = help["data"]["examples"].as_array().unwrap();
    assert_eq!(samples.len(), 2);
    for (sample, desk) in samples.iter().zip(["a", "b"]) {
        assert!(
            sample["argv"]
                .as_str()
                .unwrap()
                .contains(&format!("fixture:desk-{desk}:t2"))
        );
    }
    eprintln!(
        "Only explicit synthetic selectors are served. Ordinary M0 probes and daemon requests are unchanged."
    );
}
