//! BD-0053 unit tests 1–18: the `frr` dispatcher run in-process with an explicit context (stdout a
//! terminal or a pipe, `FRR_ROBOT`, the working directory and a fresh state home). The e2e script
//! `e2e/m0_cab_cli.sh` runs the same paths through the real binary.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use frr_cli::doctor::{Class, DoctorEnv, Status, checks};
use frr_cli::{
    Context, DEGRADED_DIAGNOSTIC, Outcome, data_digest, registry, run_guarded, run_guarded_with,
};
use frr_verbs::{Registry, VerbKind};
use serde_json::{Value, json};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// A fresh, empty directory under the test temp dir (never shared between tests).
fn fresh_dir(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!(
        "frr-cli-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&d).expect("create temp dir");
    d
}

fn ctx(tty: bool, robot: Option<&str>) -> Context {
    Context {
        stdout_tty: tty,
        frr_robot: robot.map(str::to_owned),
        cwd: repo(),
        state_home: Some(fresh_dir("state")),
    }
}

fn argv(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

/// Run with stdout a pipe and `FRR_ROBOT` unset (robot mode by default).
fn run(args: &[&str]) -> Outcome {
    run_guarded(&argv(args), &ctx(false, None))
}

fn run_in(args: &[&str], c: &Context) -> Outcome {
    run_guarded(&argv(args), c)
}

/// The single envelope a robot-mode run wrote.
fn envelope(o: &Outcome) -> Value {
    let lines: Vec<&str> = o.stdout.lines().collect();
    assert_eq!(
        lines.len(),
        1,
        "exactly one stdout line, got {:?}",
        o.stdout
    );
    serde_json::from_str(lines[0]).expect("stdout line is JSON")
}

fn refusal_code(env: &Value) -> Option<String> {
    env.get("refusal")
        .and_then(|r| r["code"].as_str())
        .map(str::to_owned)
}

fn assert_read_only(env: &Value) {
    assert_eq!(env["flags"].as_object().unwrap().len(), 4);
    for name in frr_verbs::envelope::HARD_FALSE_FLAGS {
        assert_eq!(env["flags"][name], false, "{name}");
    }
    assert_eq!(env["effect"]["execution_authorized"], false);
}

fn assert_usage(args: &[&str]) {
    let output = run(args);
    let env = envelope(&output);
    assert_eq!(output.exit, 2, "{args:?} => {env}");
    assert_eq!(env["event"], "frr.usage/1", "{args:?}");
    assert_eq!(refusal_code(&env), None, "{args:?}");
    assert_read_only(&env);
}

#[test]
fn bad_op_is_usage() {
    for args in [
        &["net", "rights", "typo"][..],
        &["net", "rights"],
        &["net", "rights", "query", "parity"],
        &["net", "rights", "--op", "query"],
        &["net rights", "parity"],
        &["src", "candidate", "typo", "--key", "k"],
        &["decide", "atlas", "inspect", "again"],
        &["world", "show", "unregistered"],
    ] {
        assert_usage(args);
    }
    let parity = run(&["net", "rights", "parity"]);
    assert_eq!(parity.exit, 0);
    let env = envelope(&parity);
    assert_eq!(env["data"]["op"], "parity");
    assert_eq!(env["data"]["served"], false);
    assert!(env["data"]["result"].is_null());
    assert_read_only(&env);
    eprintln!("eight malformed requests rejected, parity remains an unserved read");
}

#[test]
fn flag_values_are_not_verbs() {
    for args in [
        &["net", "rights", "--r1", "query"][..],
        &["net", "rights", "query", "--unknown", "v"],
        &["net", "rights", "query", "--r1"],
        &["net", "rights", "query", "--r1", "--robot"],
        &["net", "rights", "query", "--r1", "a", "--r1", "b"],
        &["net", "rights", "query", "--section", "verbs"],
        &["net", "rights", "query", "--at", "v"],
        &["net", "rights", "query", "--key", "k"],
        &["net", "rights", "query", "--version"],
        &["world", "list", "--limit", "0"],
        &["world", "list", "--limit", "501"],
        &["world", "list", "--limit", "1.5"],
        &["world", "list", "--max-tokens", "8001"],
        &["world", "list", "--max_tokens", "10"],
        &["world", "list", "--cursor"],
        &["src", "candidate", "register", "--key", ""],
        &["src", "candidate", "register", "--key", "a", "--key", "b"],
        &["decide", "commit", "dp:x", "--expect-rev", "-1"],
        &["decide", "commit", "dp:x", "--expect-rev"],
        &["decide", "commit", "dp:x", "extra"],
        &["verbs", "--cluster", "decide", "--cluster", "net"],
        &["--typo", "world"],
        &["robot-docs", "--max-tokens", "0"],
        &["doctor", "apply", "irrelevant", "--unknown"],
        &["retry", "irrelevant", "--unknown"],
    ] {
        assert_usage(args);
    }
    for args in [
        &["net", "rights", "query", "--r1", "parity"][..],
        &["net", "--r1", "parity", "rights", "query"],
        &["--r1", "", "net", "rights", "--robot", "query"],
    ] {
        let out = run(args);
        assert_eq!(out.exit, 0, "{args:?}");
        assert_eq!(envelope(&out)["data"]["op"], "query");
    }
    for args in [
        &["world", "list", "--limit", "1", "--cursor", "abc"][..],
        &["world", "list", "--max-tokens", "8000", "--limit", "500"],
        &["op", "status", "--key", "request-7"],
        &["net", "rights", "--help"],
        &["robot", "schema", "frr.net.rights.input/1"],
    ] {
        assert_eq!(run(args).exit, 0, "{args:?}");
    }
    eprintln!(
        "checked scoped flags, arity, duplicate keys, paging bounds, explicit empty string and discovery"
    );
}

#[test]
fn registry_walk_keeps_refusals() {
    let c = ctx(false, None);
    let registry = seed_registry();
    let mut operation_count = 0;
    let mut reserved = 0;
    for entry in &registry.verbs {
        let base = words_of(&entry.verb.name.0);
        let release = entry.verb.refusals.iter().any(|code| code.raw() == 312);
        let (exit, rc) = if release {
            reserved += 1;
            (7, Some("RC-312"))
        } else if entry.verb.kind == VerbKind::Read {
            (0, None)
        } else {
            (4, Some("RC-612"))
        };
        let mut variants = entry
            .ops
            .iter()
            .map(|op| Some(op.name.as_str()))
            .collect::<Vec<_>>();
        operation_count += variants.len();
        if variants.is_empty() {
            variants.push(None);
        }
        for op in variants {
            let mut args = base.iter().map(String::as_str).collect::<Vec<_>>();
            args.extend(op);
            let out = run_in(&args, &c);
            let env = envelope(&out);
            assert_eq!(
                (out.exit, refusal_code(&env).as_deref()),
                (exit, rc),
                "{args:?}"
            );
            assert_eq!(env["data"]["op"], json!(op), "{args:?}");
            assert_read_only(&env);
            args.push("unregistered-suffix");
            let bad = run_in(&args, &c);
            let expected = if release {
                (7, Some("RC-312"))
            } else {
                (2, None)
            };
            assert_eq!(
                (bad.exit, refusal_code(&envelope(&bad)).as_deref()),
                expected,
                "{args:?}"
            );
            assert_read_only(&envelope(&bad));
        }
    }
    assert_eq!((operation_count, reserved), (8, 7));
    assert!(
        std::fs::read_dir(c.state_home.unwrap())
            .unwrap()
            .next()
            .is_none()
    );
    eprintln!(
        "{} verbs, {operation_count} operations, {reserved} human-only paths, one extra-token plant per invocation",
        registry.verbs.len()
    );
}

#[test]
fn cab_dispatch_binary_pair() {
    let state = fresh_dir("dispatch");
    let cases = [
        (&["net", "rights", "parity"][..], 0, None),
        (&["net", "rights", "typo"], 2, None),
        (&["net", "rights"], 2, None),
        (&["net", "rights", "--r1", "query", "parity"], 0, None),
        (&["net", "rights", "query", "--r1"], 2, None),
        (
            &["src", "candidate", "register", "--key", "fixed"],
            4,
            Some("RC-612"),
        ),
        (
            &["src", "candidate", "register", "--key", "fixed", "extra"],
            2,
            None,
        ),
        (&["decide", "atlas", "inspect", "--at", "0"], 0, None),
        (&["decide", "atlas", "inspect", "--typo", "x"], 2, None),
        (
            &["decide", "commit", "dp:x", "--expect-rev", "1"],
            4,
            Some("RC-612"),
        ),
        (&["world", "list", "--limit", "500"], 0, None),
        (&["world", "list", "--limit", "501"], 2, None),
        (&["src", "promote"], 2, None),
        (&["release", "approve", "d:x"], 7, Some("RC-312")),
        (&["authority", "mint"], 7, Some("RC-312")),
    ];
    eprintln!("enrolled {} requests in two renderings", cases.len());
    for (args, exit, rc) in cases {
        let invoke = |robot: &str| {
            let child = std::process::Command::new(env!("CARGO_BIN_EXE_frr"))
                .args(args)
                .env("FRR_ROBOT", robot)
                .env("XDG_STATE_HOME", &state)
                .current_dir(&state)
                .output()
                .unwrap();
            let stderr = String::from_utf8(child.stderr).unwrap();
            let stdout = String::from_utf8(child.stdout).unwrap();
            eprintln!(
                "{args:?} robot={robot} status={} stderr={stderr} stdout={stdout}",
                child.status
            );
            assert!(stderr.contains(DEGRADED_DIAGNOSTIC));
            assert_eq!(child.status.code(), Some(exit));
            assert!(
                std::fs::read_dir(&state).unwrap().next().is_none(),
                "{args:?} wrote state"
            );
            stdout
        };
        let stdout = invoke("1");
        let env: Value = serde_json::from_str(&stdout).unwrap();
        assert_read_only(&env);
        assert_eq!(refusal_code(&env).as_deref(), rc);
        if exit == 0 {
            assert_eq!(env["data"]["served"], false);
        } else if exit == 2 {
            assert_eq!(env["event"], "frr.usage/1");
        }
        let digest = data_digest(&env["data"]);
        assert_eq!(env["data_digest"], digest);
        let human = invoke("0");
        assert!(human.contains(&format!("data_digest {digest}")));
    }
}

fn words_of(verb: &str) -> Vec<String> {
    frr_verbs::cli_name(verb)
        .trim_start_matches("frr ")
        .replace('_', "-")
        .split(' ')
        .map(str::to_owned)
        .collect()
}

fn seed_registry() -> Registry {
    let text = std::fs::read_to_string(repo().join("registries/verbs.toml")).expect("verbs.toml");
    Registry::parse(&text).expect("seed registry parses")
}

const SAMPLE: &[&[&str]] = &[
    &[],
    &["verbs"],
    &["verbs", "--cluster", "decide"],
    &["robot-docs", "--max-tokens", "2000"],
    &["doctor"],
    &["doctor", "plan"],
    &["decide", "commit", "dp:x", "--expect-rev", "1"],
    &["decide", "propose", "--help"],
    &["release", "approve", "x"],
    &["no-such-verb"],
    &["src", "promote"],
    &["net", "query"],
];

/// Test 1: stdout is a pipe and `FRR_ROBOT` is unset -> NDJSON envelopes.
#[test]
fn robot_default_when_not_tty() {
    let o = run(&["verbs"]);
    let env = envelope(&o);
    assert_eq!(env["event"], json!("frr.verbs/1"));
    assert!(env["flags"].is_object() && env["data"]["verbs"].is_array());
}

/// Test 2: `FRR_ROBOT=0` on a pipe renders for humans, `FRR_ROBOT=1` on a terminal emits NDJSON, and
/// both carry the same data digest.
#[test]
fn frr_robot_env_override() {
    let human = run_in(&["verbs"], &ctx(false, Some("0")));
    assert!(serde_json::from_str::<Value>(human.stdout.lines().next().unwrap_or("")).is_err());
    let robot = run_in(&["verbs"], &ctx(true, Some("1")));
    let env = envelope(&robot);
    let digest = data_digest(&env["data"]);
    assert_eq!(env["data_digest"], json!(digest));
    assert!(
        human.stdout.contains(&format!("data_digest {digest}")),
        "human rendering carries the robot data digest"
    );
    // Without the override a terminal gets the human rendering.
    assert!(
        serde_json::from_str::<Value>(run_in(&["verbs"], &ctx(true, None)).stdout.trim()).is_err()
    );
}

/// Test 3: In robot mode every stdout line is an envelope; the diagnostic goes to stderr only.
#[test]
fn stdout_only_envelopes() {
    for args in SAMPLE {
        let o = run(args);
        for line in o.stdout.lines() {
            let v: Value = serde_json::from_str(line)
                .unwrap_or_else(|_| panic!("{args:?}: non-envelope stdout line {line:?}"));
            assert!(
                v["flags"].is_object() && v["event"].is_string(),
                "{args:?}: {line}"
            );
        }
        assert!(
            o.stderr.contains(DEGRADED_DIAGNOSTIC),
            "{args:?}: diagnostic on stderr"
        );
        for line in o.stderr.lines() {
            assert!(
                serde_json::from_str::<Value>(line).map_or(true, |v| v.get("event").is_none()),
                "{args:?}: envelope on stderr"
            );
        }
    }
}

/// Test 4: Without `frrd` every envelope carries `degraded.read_only`.
#[test]
fn degraded_read_only_warning() {
    for args in SAMPLE {
        let env = envelope(&run(args));
        let codes: Vec<&str> = env["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|w| w["code"].as_str())
            .collect();
        assert!(codes.contains(&"degraded.read_only"), "{args:?}: {codes:?}");
    }
}

/// Test 5: `frr decide commit ...` without `frrd` -> RC-612, exit 4, retry `after { ms }`.
#[test]
fn mutating_verb_rc612_exit4() {
    let o = run(&["decide", "commit", "dp:x", "--expect-rev", "1"]);
    assert_eq!(o.exit, 4);
    let env = envelope(&o);
    assert_eq!(refusal_code(&env).as_deref(), Some("RC-612"));
    assert_eq!(env["refusal"]["retry"]["kind"], json!("after"));
    assert!(env["refusal"]["retry"]["ms"].as_u64().unwrap_or(0) > 0);
    assert_eq!(env["event"], json!("frr.decide.commit/1"));
    // Every non-read, non-release verb is refused the same way.
    for e in &registry().verbs {
        if e.verb.kind != VerbKind::Read && !e.verb.refusals.iter().any(|c| c.raw() == 312) {
            let mut w = words_of(&e.verb.name.0);
            if !e.ops.is_empty() {
                // A bare family is no longer a valid mutation. Retain the
                // actual RC-612 check with an operation from this row.
                let bare = run(&w.iter().map(String::as_str).collect::<Vec<_>>());
                assert_eq!((bare.exit, refusal_code(&envelope(&bare))), (2, None));
                w.push(e.ops[0].name.clone());
            }
            let o = run(&w.iter().map(String::as_str).collect::<Vec<_>>());
            assert_eq!(
                (o.exit, refusal_code(&envelope(&o))),
                (4, Some("RC-612".into())),
                "{}",
                e.verb.name.0
            );
        }
    }
}

/// Test 6: Release paths are refused with RC-312 (exit 7), never reported as unknown verbs.
#[test]
fn release_verbs_rc312() {
    for args in [&["release", "approve", "x"][..], &["authority", "mint"][..]] {
        let o = run(args);
        assert_eq!(o.exit, 7, "{args:?}");
        assert_eq!(
            refusal_code(&envelope(&o)).as_deref(),
            Some("RC-312"),
            "{args:?}"
        );
    }
}

/// Test 7: An unknown verb is a usage error: exit 2 with no refusal code.
#[test]
fn unknown_verb_exit2() {
    let o = run(&["no-such-verb"]);
    assert_eq!(o.exit, 2);
    let env = envelope(&o);
    assert_eq!(refusal_code(&env), None);
    assert_eq!(env["data"]["error"], json!("unknown_verb"));
}

/// Test 8: A consolidated spelling exits 2 with no refusal code and one intent naming the registered
/// form; no handler runs.
#[test]
fn consolidated_spelling_hint() {
    for (args, verb, render) in [
        (
            &["src", "promote"][..],
            "src.admit",
            "frr src admit --promote",
        ),
        (
            &["net", "milepost"][..],
            "net.query",
            "frr net query --milepost",
        ),
    ] {
        let o = run(args);
        assert_eq!(o.exit, 2, "{args:?}");
        let env = envelope(&o);
        assert_eq!(refusal_code(&env), None, "{args:?}");
        assert_eq!(
            env["event"],
            json!("frr.usage/1"),
            "{args:?}: no handler ran"
        );
        assert_eq!(env["data"]["error"], json!("consolidated_spelling"));
        let next = env["next_actions"].as_array().unwrap();
        assert_eq!(next.len(), 1, "{args:?}");
        assert_eq!(next[0]["verb"], json!(verb));
        assert_eq!(next[0]["render"], json!(render));
    }
}

fn kind_wire(k: VerbKind) -> &'static str {
    match k {
        VerbKind::Read => "read",
        VerbKind::Run => "run",
        VerbKind::Prepare => "prepare",
        VerbKind::Admin => "admin",
    }
}

/// Test 9: `frr verbs` lists exactly the seed registry's rows with their labels; `--cluster` narrows it;
/// no cluster lists more than seven; ops appear under their verb, never as verbs.
#[test]
fn verbs_lists_registry() {
    let seed = seed_registry();
    let env = envelope(&run(&["verbs"]));
    let rows = env["data"]["verbs"].as_array().unwrap();
    assert_eq!(rows.len(), seed.verbs.len());
    for (row, e) in rows.iter().zip(&seed.verbs) {
        let v = &e.verb;
        assert_eq!(row["verb"], json!(v.name.0));
        assert_eq!(row["cluster"], json!(v.cluster.0));
        assert_eq!(row["kind"], json!(kind_wire(v.kind)));
        assert_eq!(row["admin"], json!(v.kind == VerbKind::Admin));
        assert_eq!(
            row["surfaces"],
            json!({"cli": v.surfaces.cli, "mcp": v.surfaces.mcp, "tui": v.surfaces.tui, "annex": v.surfaces.annex})
        );
        assert!(row["projection"].is_string());
        assert_eq!(
            row["label"],
            json!(
                e.provenance
                    .label
                    .clone()
                    .unwrap_or_else(|| "DESIGN".into())
            )
        );
        let ops: Vec<&str> = row["ops"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|o| o["op"].as_str())
            .collect();
        assert_eq!(
            ops,
            e.ops.iter().map(|o| o.name.as_str()).collect::<Vec<_>>()
        );
        for op in &e.ops {
            let as_verb = format!("{}.{}", v.name.0, op.name);
            assert!(
                rows.iter().all(|r| r["verb"] != json!(as_verb)),
                "op {as_verb} listed as a verb"
            );
        }
    }
    assert!(
        env["data"]["clusters"]
            .as_object()
            .unwrap()
            .values()
            .all(|n| n.as_u64().unwrap() <= 7)
    );
    let decide = envelope(&run(&["verbs", "--cluster", "decide"]));
    let got: Vec<&Value> = decide["data"]["verbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["verb"])
        .collect();
    let want: Vec<Value> = seed
        .verbs
        .iter()
        .filter(|e| e.verb.cluster.0 == "decide")
        .map(|e| json!(e.verb.name.0))
        .collect();
    assert_eq!(got, want.iter().collect::<Vec<_>>());
    assert!(!want.is_empty() && want.len() <= 7);
    assert_eq!(run(&["verbs", "--cluster", "nope"]).exit, 2);
}

/// Test 10: `frr --help` and `frr verbs` produce the same data digest.
#[test]
fn help_equals_verbs() {
    let a = envelope(&run(&["--help"]));
    let b = envelope(&run(&["verbs"]));
    assert_eq!(a["data_digest"], b["data_digest"]);
    assert_eq!(a["data"], b["data"]);
}

/// Test 11: Every registry verb, actor-facing refusal and DP kind appears in robot-docs, each verb with
/// its capability status and provenance label; no 7xx private-actuation code appears (PO-KERN-16).
#[test]
fn robot_docs_complete() {
    let env = envelope(&run(&["robot-docs"]));
    let d = &env["data"];
    assert_eq!(env["budget"]["truncated"], json!(false));
    let verbs: Vec<&Value> = d["verbs"].as_array().unwrap().iter().collect();
    assert_eq!(verbs.len(), registry().verbs.len());
    for (row, e) in verbs.iter().zip(&registry().verbs) {
        assert_eq!(row["verb"], json!(e.verb.name.0));
        assert!(
            ["present", "missing", "unlinked"]
                .contains(&row["capability_status"].as_str().unwrap())
        );
        assert!(row["label"].is_string() && row["input"].is_string() && row["output"].is_string());
    }
    let codes: BTreeSet<String> = d["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap().to_owned())
        .collect();
    let want: BTreeSet<String> = frr_core::refusal::actor_refusal_codes()
        .iter()
        .map(|c| format!("RC-{}", c.raw()))
        .collect();
    assert_eq!(codes, want);
    assert!(
        codes.iter().all(|c| !c.starts_with("RC-7")),
        "private actuation codes stay private"
    );
    assert!(
        d["refusals"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["exit"].is_number() && r["repair"].is_string())
    );
    // No DP-kind or desk registry exists at M0: the sections say so instead of listing nothing.
    assert_eq!(d["dp_kinds"]["status"], json!("missing"));
    assert_eq!(d["desks"]["status"], json!("missing"));
    assert!(
        d["capabilities"]["missing"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
}

#[test]
fn fresh_agent_discovers_dp_batch_schema() {
    let output = run(&["robot", "schema", "frr.dp.batch/1"]);
    let env = envelope(&output);
    assert_eq!(output.exit, 0, "{env}");
    assert_read_only(&env);
    let schema = &env["data"]["schema"];
    let checked: Value = serde_json::from_str(include_str!(
        "../../../schemas/envelope/frr.dp.batch.v1.json"
    ))
    .unwrap();
    assert_eq!(schema, &checked);
    let props = &schema["properties"];
    assert_eq!(props["event"]["const"], "frr.dp.batch/1");
    for flag in frr_verbs::envelope::HARD_FALSE_FLAGS {
        assert_eq!(props["flags"]["properties"][flag]["const"], false);
    }
    assert_eq!(
        props["effect"]["properties"]["execution_authorized"]["const"],
        false
    );
    assert_eq!(props["data"]["properties"]["pending"]["type"], "array");
    eprintln!("discovered frr.dp.batch/1 with four false authority flags and no execution grant");
}

/// Test 12: `--max-tokens 2000` truncates, stays within budget, and lists every omitted section with a
/// fetch intent that actually returns it.
#[test]
fn robot_docs_budget() {
    let o = run(&["robot-docs", "--max-tokens", "2000"]);
    let env = envelope(&o);
    assert_eq!(env["budget"]["truncated"], json!(true));
    let est = env["budget"]["est_tokens"].as_u64().unwrap();
    assert!(est <= 2000, "est_tokens {est}");
    assert!(u64::from(frr_verbs::est_tokens(o.stdout.trim_end())) <= 2000);
    let omitted = env["budget"]["omitted"].as_array().unwrap();
    assert!(!omitted.is_empty());
    for om in omitted {
        let render = om["fetch"]["render"].as_str().unwrap();
        let section = render
            .strip_prefix("frr robot-docs --section ")
            .expect("typed fetch intent");
        assert_eq!(om["path"], json!(section));
        let fetched = envelope(&run(&["robot-docs", "--section", section]));
        assert!(
            !fetched["data"][section].is_null(),
            "fetching `{section}` returns it"
        );
    }
}

/// Test 13: For every verb with a CLI surface, `--help` gives two examples that run as documented and
/// every refusal the verb can return, each with its usual repair.
#[test]
fn help_has_two_examples_and_refusals() {
    for e in registry().verbs.iter().filter(|e| e.verb.surfaces.cli) {
        let w = words_of(&e.verb.name.0);
        let mut args: Vec<&str> = w.iter().map(String::as_str).collect();
        args.push("--help");
        let o = run(&args);
        assert_eq!(o.exit, 0, "{}", e.verb.name.0);
        let h = envelope(&o)["data"].clone();
        for k in ["purpose", "inputs", "modes", "authority", "input_schema"] {
            assert!(!h[k].is_null(), "{}: {k}", e.verb.name.0);
        }
        let ex = h["examples"].as_array().unwrap();
        assert_eq!(ex.len(), 2, "{}", e.verb.name.0);
        for x in ex {
            let line = x["argv"].as_str().unwrap();
            let parts: Vec<&str> = line.split_whitespace().skip(1).collect();
            let got = run(&parts);
            assert_eq!(
                u64::from(got.exit),
                x["expect"]["exit"].as_u64().unwrap(),
                "{line}"
            );
            assert_eq!(
                refusal_code(&envelope(&got))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
                x["expect"]["refusal"],
                "{line}"
            );
        }
        let listed: BTreeSet<&str> = h["refusals"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["code"].as_str().unwrap())
            .collect();
        for c in &e.verb.refusals {
            assert!(
                listed.contains(format!("RC-{}", c.raw()).as_str()),
                "{}: RC-{}",
                e.verb.name.0,
                c.raw()
            );
        }
        assert!(
            h["refusals"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| !r["repair"].as_str().unwrap_or("").is_empty())
        );
    }
}

fn status_of<'a>(env: &'a Value, id: &str) -> &'a str {
    env["data"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!(id))
        .and_then(|c| c["status"].as_str())
        .unwrap_or_else(|| panic!("no check {id}"))
}

/// Test 14: At M0 the MCP, TUI and annex parity checks and the frrd/frr-release digest check report
/// `missing-capability`, never `pass`; so does the lockfile check outside a repository.
#[test]
fn doctor_reports_missing_capabilities() {
    let env = envelope(&run(&["doctor"]));
    for id in [
        "registry.parity.mcp",
        "registry.parity.tui",
        "registry.parity.annex",
        "policy_matrix.digest_equality",
        "store.hash_chains",
    ] {
        assert_eq!(status_of(&env, id), "missing-capability", "{id}");
    }
    assert_eq!(status_of(&env, "registry.parity.cli"), "pass");
    assert_eq!(status_of(&env, "frr.asupersync_single_package"), "pass");
    assert_eq!(env["data"]["summary"]["asupersync_packages"], json!(1));
    for c in env["data"]["checks"].as_array().unwrap() {
        assert!(["pass", "fail", "missing-capability"].contains(&c["status"].as_str().unwrap()));
    }
    let mut away = ctx(false, None);
    // Workers can put TMPDIR under the checkout. Pick the filesystem
    // root as the simulated cwd without changing the process directory.
    away.cwd = repo().ancestors().last().unwrap().to_path_buf();
    assert!(away.repo_root().is_none(), "outside the repository");
    let env = envelope(&run_in(&["doctor"], &away));
    assert_eq!(
        status_of(&env, "frr.asupersync_single_package"),
        "missing-capability"
    );
}

fn fixture_report() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exit_eval_m0_fixture.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("fixture")).expect("fixture parses")
}

/// Test 15: An evaluator report with one unmet use gives one failing check naming the use, the
/// unsatisfied predicate and the evidence that would meet it, with a next action; no report gives
/// `missing-capability`. The fixture is `frr-harness exit-eval M0-fixture` run over a copy of
/// `fixtures/exit_eval/m0_fixture`.
#[test]
fn doctor_renders_gate_predicate() {
    let env_with = DoctorEnv {
        exit_report: Some(Ok(fixture_report())),
        ..DoctorEnv::default()
    };
    let gate: Vec<_> = checks(&env_with)
        .into_iter()
        .filter(|c| c.class == Class::Gate)
        .collect();
    assert_eq!(gate.len(), 1);
    let c = &gate[0];
    assert_eq!(c.status, Status::Fail);
    assert_eq!(c.id, "milestone.M0.use:uses/M0-fixture/GATE-FIX-B.md");
    assert_eq!(c.extra["gate"], json!("GATE-FIX-B"));
    assert_eq!(
        c.extra["predicate"]["missing"],
        json!(["CheckKey: check-b"])
    );
    assert_eq!(
        c.extra["predicate"]["would_meet"],
        json!(["file an eligible receipt for `GATE-FIX-B` key `check-b`"])
    );

    let none: Vec<_> = checks(&DoctorEnv::default())
        .into_iter()
        .filter(|c| c.class == Class::Gate)
        .collect();
    assert_eq!(none.len(), 1);
    assert_eq!(
        (none[0].id.as_str(), none[0].status),
        ("milestone.M0.exit_uses", Status::MissingCapability)
    );

    // Through the binary's path: the report read from <repo>/docs/delivery/reports/.
    let root = fresh_dir("repo");
    std::fs::create_dir_all(root.join("registries")).unwrap();
    std::fs::copy(
        repo().join("registries/verbs.toml"),
        root.join("registries/verbs.toml"),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("docs/delivery/reports")).unwrap();
    std::fs::write(
        root.join(frr_cli::doctor::EXIT_REPORT_REL),
        fixture_report().to_string(),
    )
    .unwrap();
    let mut c = ctx(false, None);
    c.cwd = root;
    let env = envelope(&run_in(&["doctor"], &c));
    assert_eq!(
        status_of(&env, "milestone.M0.use:uses/M0-fixture/GATE-FIX-B.md"),
        "fail"
    );
    assert!(
        env["next_actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["verb"] == json!("exit-eval"))
    );
}

/// Test 16: Two `frr doctor plan` runs on the same environment give the same digest.
#[test]
fn doctor_plan_digest_stable() {
    let c = ctx(false, None);
    let a = envelope(&run_in(&["doctor", "plan"], &c));
    let b = envelope(&run_in(&["doctor", "plan"], &c));
    assert_eq!(a["data"]["digest"], b["data"]["digest"]);
    let plan = a["data"]["plan"].as_array().unwrap();
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0]["action"], json!("create_dir"));
    assert_eq!(plan[0]["check"], json!("state_dir.present"));
}

/// Test 17: `frr doctor apply <other digest>` is refused with RC-632 (exit 6) and executes nothing; the
/// plan's own digest executes it and the environment check then passes.
#[test]
fn doctor_apply_rejects_other_digest() {
    let c = ctx(false, None);
    let state = c.state_home.clone().unwrap().join("frr");
    let failing = run_in(&["doctor"], &c);
    assert_eq!(
        failing.exit, 4,
        "missing state dir is a failing environment check"
    );
    // Owner ruling on BD-0053/BD-0055 (frr-98u.4): the exit-4 diagnostic names RC-618.
    let failing_env = envelope(&failing);
    eprintln!("failing doctor refusal: {}", failing_env["refusal"]);
    assert_eq!(refusal_code(&failing_env).as_deref(), Some("RC-618"));
    assert_eq!(failing_env["refusal"]["exit"], json!(4));
    assert_eq!(
        status_of(&failing_env, "state_dir.present"),
        "fail",
        "the checks stay in the envelope beside the refusal"
    );
    let digest = envelope(&run_in(&["doctor", "plan"], &c))["data"]["digest"]
        .as_str()
        .unwrap()
        .to_owned();
    let other = "0".repeat(digest.len());
    let o = run_in(&["doctor", "apply", &other], &c);
    assert_eq!(o.exit, 6);
    let env = envelope(&o);
    assert_eq!(refusal_code(&env).as_deref(), Some("RC-632"));
    assert_eq!(env["data"]["executed"], json!([]));
    assert!(!state.exists(), "nothing executed");
    let o = run_in(&["doctor", "apply", &digest], &c);
    assert_eq!(o.exit, 0);
    assert_eq!(envelope(&o)["data"]["executed"][0]["ok"], json!(true));
    assert!(state.is_dir());
    let passing = run_in(&["doctor"], &c);
    assert_eq!(passing.exit, 0);
    assert_eq!(refusal_code(&envelope(&passing)), None);
}

/// Test 18: An injected panic exits 8 with RC-543; an escaped exit 1 is converted too; and no argv in a
/// deterministic sweep exits 1 or writes anything but one envelope (PO-CAB-4 is proved in BD-0055).
#[test]
fn panic_never_exit1() {
    let c = ctx(false, None);
    let o = run_guarded_with(&argv(&["verbs"]), &c, || panic!("injected fault"));
    assert_eq!(o.exit, 8);
    let env = envelope(&o);
    assert_eq!(refusal_code(&env).as_deref(), Some("RC-543"));
    assert!(
        env["data"]["fault"]
            .as_str()
            .unwrap()
            .contains("injected fault")
    );
    let o = run_guarded_with(&argv(&[]), &c, || Outcome {
        stdout: String::new(),
        stderr: String::new(),
        exit: 1,
    });
    assert_eq!(
        (o.exit, refusal_code(&envelope(&o)).as_deref()),
        (8, Some("RC-543"))
    );

    const TOK: &[&str] = &[
        "verbs",
        "doctor",
        "plan",
        "apply",
        "robot",
        "schema",
        "robot-docs",
        "--help",
        "-h",
        "--robot",
        "--json",
        "--max-tokens",
        "0",
        "7",
        "x",
        "release",
        "approve",
        "authority",
        "mint",
        "decide",
        "commit",
        "src",
        "promote",
        "net",
        "query",
        "--cluster",
        "zzz",
        "--section",
        "verbs",
        "--version",
        "--expect-rev",
        "",
    ];
    let mut seed: u64 = 0x5eed_0053;
    for _ in 0..400 {
        let n = (seed >> 60) as usize % 5;
        let mut a = Vec::new();
        for _ in 0..n {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            a.push(TOK[(seed >> 33) as usize % TOK.len()]);
        }
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let o = run_in(&a, &c);
        assert!(
            [0, 2, 4, 5, 6, 7, 8].contains(&o.exit),
            "{a:?} exited {}",
            o.exit
        );
        assert!(envelope(&o)["flags"].is_object(), "{a:?}");
    }
}

/// BD-0064 `doctor_registry_states`: both registries present and valid pass; a missing
/// `licence_positions.toml` fails naming the file; an unknown position string fails naming the row; a
/// matrix with a cell removed fails. Every failure is environment-class, so `frr doctor` exits 4.
/// Failure means a session could start on a missing or malformed licence registry.
#[test]
fn doctor_registry_states() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |rel: &str| std::fs::read_to_string(repo.join(rel)).expect("committed registry");
    let licence = read("registries/licence_positions.toml");
    let matrix = read("registries/policy_matrix.toml");
    let env = |l: Option<String>, m: Option<String>| DoctorEnv {
        repo: Some(repo.clone()),
        licence_positions: l.map(Ok),
        policy_matrix: m.map(Ok),
        ..DoctorEnv::default()
    };
    let by_id = |e: &DoctorEnv, id: &str| {
        checks(e)
            .into_iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("no check {id}"))
    };
    let ids = [
        "licence_positions.present",
        "provider_lanes.consistency",
        "policy_matrix.seed",
    ];

    let both = env(Some(licence.clone()), Some(matrix.clone()));
    for id in ids {
        let c = by_id(&both, id);
        assert_eq!(
            (c.status, c.class),
            (Status::Pass, Class::Environment),
            "{id}: {}",
            c.detail
        );
    }

    let gone = env(None, Some(matrix.clone()));
    let c = by_id(&gone, "licence_positions.present");
    assert_eq!((c.status, c.class), (Status::Fail, Class::Environment));
    assert!(
        c.detail.contains("registries/licence_positions.toml"),
        "{}",
        c.detail
    );

    let unknown = licence.replacen("position = \"undecided\"", "position = \"maybe\"", 1);
    let row = licence
        .split("[[row]]")
        .skip(1)
        .position(|r| r.contains("position = \"undecided\""))
        .expect("an undecided row")
        + 1;
    let c = by_id(
        &env(Some(unknown), Some(matrix.clone())),
        "licence_positions.present",
    );
    assert_eq!(c.status, Status::Fail);
    assert!(c.detail.contains(&format!("row {row}:")), "{}", c.detail);
    assert!(c.detail.contains("maybe"), "{}", c.detail);

    let one_cell = matrix.replacen("T = \"refuse:RC-308\"\n", "", 1);
    let c = by_id(&env(Some(licence), Some(one_cell)), "policy_matrix.seed");
    assert_eq!(c.status, Status::Fail);
    assert!(
        c.detail.contains("policy_matrix_cell_count"),
        "{}",
        c.detail
    );

    // No repository at all (an installed binary): missing-capability, never pass.
    let none = DoctorEnv::default();
    for id in ids {
        assert_eq!(by_id(&none, id).status, Status::MissingCapability, "{id}");
    }
}

/// BD-0122. The installed help and the independent checkout are both
/// identified, even if an operator invokes Cab against a different registry.
#[test]
fn matrix_docs_and_verb_help() {
    let args = ["robot-docs", "--section", "matrix"];
    let docs = envelope(&run(&args));
    let matrix = &docs["data"]["matrix"];
    assert_read_only(&docs);
    assert_eq!(matrix["status"], "present");
    assert_eq!(matrix["local_registry"], "matches");
    let digest = frr_core::Digest::hash(include_bytes!("../../../registries/policy_matrix.toml"))
        .to_string();
    assert_eq!(matrix["installed"]["matrix"], digest);
    assert!(matrix["markdown"].as_str().unwrap().contains(&digest));
    let ops = matrix["installed"]["tools"].as_array().unwrap();
    assert_eq!(ops.len(), 26);
    assert!(ops.iter().all(|item|item["connector"]==false && item["annotations"]["openWorldHint"]==false));
    let mut verb = registry()
        .verbs
        .iter()
        .find(|e| e.verb.name.0 == "decide.propose")
        .unwrap()
        .verb
        .clone();
    assert_eq!(
        verb.matrix_rows,
        [frr_verbs::MatrixRowRef("crew.call.action/1".into())]
    );
    let line = frr_verbs::seeds::authority_help(&verb);
    assert_eq!(line, ops[5]["help"].as_str().unwrap());
    assert!(line.contains("sim R0") && line.contains("EC-4 other"));
    verb.matrix_rows[0].0 = "crew.call.action/2".into();
    assert!(frr_verbs::seeds::authority_help(&verb).contains("No authority granted"));
    let help = envelope(&run(&["decide", "propose", "--help"]));
    assert_eq!(help["data"]["authority"], line);
    assert!(!line.contains("maint."));
    let unbound = envelope(&run(&["world", "list", "--help"]));
    assert!(
        unbound["data"]["authority"]
            .as_str()
            .unwrap()
            .contains("frr robot-docs --section matrix")
    );

    let mut other = ctx(false, None);
    other.cwd = fresh_dir("matrix-docs");
    let registries = other.cwd.join("registries");
    std::fs::create_dir_all(&registries).unwrap();
    std::fs::write(registries.join("verbs.toml"), "").unwrap();
    let local = || envelope(&run_in(&args, &other))["data"]["matrix"].clone();
    assert_eq!(local()["local_registry"], "missing");
    std::fs::write(registries.join("policy_matrix.toml"), "schema_version = 1").unwrap();
    let drift = local();
    assert_eq!(drift["local_registry"], "different");
    assert_eq!(drift["installed"], matrix["installed"]);
    eprintln!(
        "installed {digest}, {} schema-specific authority hints, stale checkout distinguished",
        ops.len()
    );
}
