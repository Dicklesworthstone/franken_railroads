//! BDX-0130. Independent command and wire vectors. The child-process
//! check observes M0 only. It cannot attest to a session or an action.
use std::{collections::BTreeSet, fs, path::Path, process::Command};

use frr_cli::{Context, registry, run_with_input};
use frr_core::{
    digest::Digest,
    ids::{BeliefRev, PrincipalId},
    refusal::Anchor,
};
use frr_verbs::{
    Preconditions, ResultProjection, RetryDisposition,
    grammar::{Input, Readiness, render},
};
use serde_json::{Value, json};

const VECTORS: &str = include_str!("fixtures/m1_journey_inputs.json");

fn corpus() -> Value {
    serde_json::from_str(VECTORS).unwrap()
}

fn context(label: &str) -> Context {
    let path = std::env::temp_dir().join(format!(
        "frr-journeys-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    Context {
        cwd: path.clone(),
        state_home: Some(path),
        stdout_tty: false,
        frr_robot: None,
    }
}

fn untouched(ctx: &Context) {
    assert!(
        fs::read_dir(&ctx.cwd).unwrap().next().is_none(),
        "unexpected client mutation {:?}",
        ctx.cwd
    );
}

fn words(command: &str) -> Vec<String> {
    command.split_whitespace().map(str::to_owned).collect()
}
fn args(case: &Value) -> Vec<String> {
    serde_json::from_value(case["argv"].clone()).unwrap()
}

fn first_difference(expected: &Value, actual: &Value) -> Option<String> {
    if expected == actual {
        return None;
    }
    if let (Some(e), Some(a)) = (expected.as_object(), actual.as_object()) {
        for k in e.keys().chain(a.keys()) {
            if e.get(k) != a.get(k) {
                return Some(k.clone());
            }
        }
    }
    Some("$".into())
}

fn compare(case: &Value, actual: &Value) {
    let expected = &case["input"];
    let at = first_difference(expected, actual);
    eprintln!(
        "{} expected {expected}, observed {actual}, first difference {at:?}",
        case["id"]
    );
    assert!(
        at.is_none(),
        "{} mismatch at {at:?}, expected {expected}, observed {actual}",
        case["id"]
    );
}

fn checked(ctx: &Context, case: &Value) -> Input<'static> {
    let (out, input) = run_with_input(&args(case), ctx);
    let input = input.unwrap_or_else(|| panic!("no handoff for {} {}", case["id"], out.stdout));
    assert_eq!(input.readiness(), Readiness::Complete);
    let e = input.entry();
    assert_eq!(case["verb"], e.verb.name.0);
    assert_eq!(case["event"], e.event.to_string());
    let role = match e.verb.projection {
        ResultProjection::Actor => "actor",
        ResultProjection::Evaluator => "evaluator",
        ResultProjection::Discovery => "discovery",
    };
    assert_eq!(case["projection"], role);
    compare(case, input.fields());
    input
}

fn selected(ctx: &Context, id: &str) -> Input<'static> {
    let data = corpus();
    let row = data["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap();
    checked(ctx, row)
}

fn reject(ctx: &Context, command: &str) {
    let (out, input) = run_with_input(&words(command), ctx);
    let env: Value = serde_json::from_str(&out.stdout).unwrap();
    eprintln!(
        "{command:?} expected usage, got {} {}",
        out.exit, env["data"]
    );
    assert_eq!(out.exit, 2, "{command} {env}");
    assert_eq!(env["event"], "frr.usage/1");
    assert!(input.is_none() && env.get("refusal").is_none());
}

fn check_schemas(data: &Value) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let generated = frr_verbs::schema::generate(registry());
    let previous = data["v1_blake3"].as_object().unwrap();
    assert_eq!(previous.len(), 11);
    for (verb, hash) in previous {
        let e = registry().lookup(verb).unwrap();
        assert_eq!(e.verb.input.to_string(), format!("frr.{verb}.input/2"));
        for version in [1, 2] {
            let rel = format!("verbs/frr.{verb}.input.v{version}.json");
            let bytes = fs::read(root.join(&rel)).unwrap();
            assert_eq!(
                generated[&rel].as_bytes(),
                bytes.as_slice(),
                "regeneration drift in {rel}"
            );
            if version == 1 {
                assert_eq!(
                    hash.as_str().unwrap(),
                    Digest::hash(&bytes).to_string(),
                    "published /1 changed {verb}"
                );
            }
        }
    }
}

#[test]
fn journey_schema_corpus() {
    let ctx = context("schema");
    let data = corpus();
    check_schemas(&data);
    let mut ids = BTreeSet::new();
    for case in data["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["input"].is_object())
    {
        assert!(ids.insert(case["id"].as_str().unwrap()));
        let input = checked(&ctx, case);
        let e = input.entry();
        assert_eq!(Input::from_wire(e, case["input"].clone()).unwrap(), input);
        let mut schema = frr_verbs::schema::input_schema(e);
        assert_eq!(schema["additionalProperties"], false);
        let missing = |s: &Value| {
            case["input"]
                .as_object()
                .unwrap()
                .keys()
                .find(|f| s["properties"].get(f.as_str()).is_none())
                .cloned()
        };
        assert_eq!(missing(&schema), None);
        if case["id"] == "mini_10" {
            schema["properties"]
                .as_object_mut()
                .unwrap()
                .remove("world");
            assert_eq!(missing(&schema).as_deref(), Some("world"));
        }
        let mut bad = case["input"].clone();
        bad["admin"] = json!(true);
        assert!(Input::from_wire(e, bad).unwrap_err().contains("admin"));
    }
    assert_eq!(ids.len(), 30);
    untouched(&ctx);
}

#[test]
fn journey_until_selectors() {
    let ctx = context("selectors");
    let mut seen = BTreeSet::new();
    for id in ["mini_04", "mini_05", "full_17", "full_22"] {
        let input = selected(&ctx, id);
        assert!(seen.insert(input.fields()["until"].as_str().unwrap().to_owned()));
    }
    let next = selected(&ctx, "mini_04");
    for command in [
        "run until --next-decision --key mini-04 --world w:701",
        "--next-decision run --world w:701 until --key mini-04",
        "run until --key mini-04 --world w:701 --next-decision",
    ] {
        assert_eq!(
            run_with_input(&words(command), &ctx).1.as_ref(),
            Some(&next)
        );
    }
    let mut horizon = next.fields().clone();
    horizon["until"] = json!("horizon");
    assert_eq!(
        first_difference(next.fields(), &horizon).as_deref(),
        Some("until")
    );
    for cmd in [
        "run until --world w:701 --until horizon --next-decision",
        "run until --world w:701 --next-decision --until horizon",
        "run until --world w:701 --next-decision horizon",
        "run until --world w:701 --until pending:maint.window/2",
        "run until --world w:701 --until window-end:win:",
        "run until --world w:701 --until next-decision",
        "run until --world w:701 --key mini-04",
        "run until --next-decision",
    ] {
        reject(&ctx, cmd);
    }
    untouched(&ctx);
}

#[test]
fn journey_world_and_reads() {
    let ctx = context("world");
    for id in [
        "mini_03",
        "mini_11",
        "mini_12",
        "full_01",
        "full_11",
        "full_14",
        "full_15",
        "full_16",
        "full_18",
        "full_23",
        "onboard_04",
        "onboard_14",
        "onboard_15",
    ] {
        selected(&ctx, id);
    }
    let a = selected(&ctx, "mini_10");
    let b = selected(&ctx, "full_13");
    assert_eq!(
        first_difference(a.fields(), b.fields()).as_deref(),
        Some("world")
    );
    let mut bad = selected(&ctx, "full_16").fields().clone();
    bad["slot_0"]["desk"] = json!("maintenance");
    assert!(Input::from_wire(registry().lookup("world.new").unwrap(), bad).is_err());
    for cmd in [
        "world new --family gen:shortline/v1 --seed 17 --slot-0 caller",
        "world new --family gen:shortline/v1 --seed 17 --address sealed",
        "world new --task t:shortline-e2e@b3:a --family gen:shortline/v1 --seed 17 --slot-0 caller",
        "world new --task t:x --family gen:x/v1 --seed 17 --slot-0 desk:maintenance",
        "op status --request-ref r:x --key k1",
        "op status --request-ref k1",
        "eval scorecard --world w:7c2 --actor other",
        "observe reports --world w:7c2 --since x --cursor y",
    ] {
        reject(&ctx, cmd);
    }
    let r = frr_cli::journal::request_ref("decide.commit", "k2", "s", 1, b"example");
    let (_, request) = run_with_input(&words(&format!("op status --request-ref {r}")), &ctx);
    assert_eq!(request.unwrap().fields()["request_ref"], r);
    untouched(&ctx);
}

#[test]
fn journey_operands_and_repairs() {
    let ctx = context("operands");
    for id in [
        "onboard_06",
        "onboard_07",
        "onboard_08",
        "onboard_09",
        "onboard_17",
        "full_19",
        "full_20",
    ] {
        selected(&ctx, id);
    }
    let repair = selected(&ctx, "onboard_09");
    let mut mixed = repair.fields().clone();
    mixed["action"] = json!("crew.call");
    mixed["crew"] = json!(["E-2", "C-1"]);
    assert!(
        Input::from_wire(repair.entry(), mixed)
            .unwrap_err()
            .contains("exactly one")
    );
    let mut swapped = selected(&ctx, "onboard_08").fields().clone();
    swapped["crew"] = json!(["C-1", "E-2"]);
    assert_eq!(
        first_difference(selected(&ctx, "onboard_08").fields(), &swapped).as_deref(),
        Some("crew")
    );
    for cmd in [
        "desk show dp:x dp:y",
        "desk show --dp dp:x",
        "decide preview --alts 3",
        "decide preview dp:x --alts 0",
        "decide preview dp:x --summary mean",
        "decide propose --action crew.call --crew E-2,C-1",
        "decide propose dp:x --action crew.call",
        "decide propose dp:x --action crew.call --crew E-2,,C-1",
        "decide propose dp:x --action maint.start-work/seg:S12",
        "decide propose dp:x --action maint.start-work/seg:S12/win:W5 --crew C-1",
        "decide propose dp:x --apply-repair repair:r --action crew.call --crew E-2,C-1",
        "decide propose dp:x --repair-ref repair:r",
        "decide propose dp:x --apply-repair repair:",
        "decide propose dp:x --apply-repair repair:r --crew E-2,C-1",
    ] {
        reject(&ctx, cmd);
    }
    untouched(&ctx);
}

#[test]
fn journey_commit_identity() {
    let ctx = context("commit");
    let prepare = selected(&ctx, "full_20");
    let commit = selected(&ctx, "full_21");
    assert_eq!(prepare.fields()["key"], commit.fields()["key"]);
    let identity = |i: &Input<'_>| {
        frr_cli::journal::request_ref(
            &i.entry().verb.name.0,
            i.fields()["key"].as_str().unwrap(),
            "s",
            1,
            i.fields().to_string().as_bytes(),
        )
    };
    assert_ne!(identity(&prepare), identity(&commit));
    let same = selected(&ctx, "full_21");
    assert_eq!(identity(&commit), identity(&same));
    let proposal = selected(&ctx, "onboard_10");
    let mut bad = proposal.fields().clone();
    bad["dp"] = bad.as_object_mut().unwrap().remove("proposal").unwrap();
    assert!(
        Input::from_wire(proposal.entry(), bad)
            .unwrap_err()
            .contains("dp")
    );
    for revision in [0, 1, 9811, u64::MAX] {
        let cmd = format!("decide commit dp:7c2:0041 --expect-rev {revision} --key k2");
        let (_, input) = run_with_input(&words(&cmd), &ctx);
        let input = input.unwrap();
        eprintln!(
            "{cmd} expected integer {revision}, observed {}",
            input.fields()
        );
        assert_eq!(input.fields()["expect_rev"].as_u64(), Some(revision));
        assert_ne!(identity(&input), identity(&commit));
        let mut bad = input.fields().clone();
        bad["expect_rev"] = json!(revision.to_string());
        assert!(
            Input::from_wire(input.entry(), bad)
                .unwrap_err()
                .contains("expect_rev")
        );
    }
    let (out, probe) = run_with_input(&words("decide commit dp:x --key retry-7"), &ctx);
    assert_eq!(out.exit, 4, "BD-0054 M0 key probe");
    let probe = probe.unwrap();
    assert_eq!(probe.readiness(), Readiness::Probe);
    assert_eq!(probe.fields(), &json!({"dp":"dp:x","key":"retry-7"}));
    assert!(probe.argv().is_err());
    assert!(Input::from_wire(probe.entry(), probe.fields().clone()).is_err());
    let no_revision = format!(
        "decide commit {} --key k",
        proposal.fields()["proposal"].as_str().unwrap()
    );
    reject(&ctx, &no_revision);
    for cmd in [
        "decide commit dp:x --expect-rev 18446744073709551616",
        "decide commit dp:x --expect-rev -1",
        "decide commit p:abc --expect-rev 2",
        "decide commit --expect-rev 1",
        "decide commit dp:x dp:y --expect-rev 2",
    ] {
        reject(&ctx, cmd);
    }
    untouched(&ctx);
}

#[test]
fn journey_strict_no_side_effect() {
    let ctx = context("strict");
    for cmd in [
        "decide commit dp:x --expect-rev 1 --bogus abc",
        "decide commit dp:x --expect-rev 1 --key k --key k",
        "run until --world w:a --world w:b --next-decision",
        "run until --world w:a --next-decision --next-decision",
        "run until --world w:a --until",
        "run until --world w:a --until horizon --key",
        "run until --world w:a --until horizon --max-tokens 8001",
        "run until --world w: --until horizon",
        "desk pending --world w:1 --limit 501",
        "decide preview dp:x --alts 4294967296",
        "op status --request-ref req-bad",
        "op status --key --help",
        "desk show dp:x --key k",
        "observe reports --world w:1 --since --robot",
        "world snapshot --key=--help",
    ] {
        reject(&ctx, cmd);
    }
    let (out, draft) = run_with_input(&words("decide commit dp:x --expect-rev 1"), &ctx);
    let draft = draft.unwrap();
    assert_eq!(out.exit, 4);
    assert_eq!(draft.readiness(), Readiness::NeedsKey);
    assert!(draft.fields().get("key").is_none());
    assert!(Input::from_wire(draft.entry(), draft.fields().clone()).is_err());
    for cmd in [
        "release approve d:x --unknown --unknown",
        "authority mint --bad",
    ] {
        let (out, input) = run_with_input(&words(cmd), &ctx);
        assert!(input.is_none());
        assert_eq!(out.exit, 7);
        assert_eq!(
            serde_json::from_str::<Value>(&out.stdout).unwrap()["refusal"]["code"],
            "RC-312"
        );
    }
    let (out, probe) = run_with_input(&words("run until"), &ctx);
    assert_eq!(out.exit, 4);
    assert_eq!(probe.unwrap().readiness(), Readiness::Probe);
    untouched(&ctx);
}

fn pre() -> Preconditions {
    Preconditions {
        anchor: Anchor {
            belief_rev: BeliefRev(9812),
            snapshot: None,
        },
        principal: PrincipalId::new(0),
        dp: None,
    }
}

#[test]
fn journey_discovery_roundtrip() {
    let ctx = context("discovery");
    let (docs, _) = run_with_input(&words("robot-docs --section verbs"), &ctx);
    let docs: Value = serde_json::from_str(&docs.stdout).unwrap();
    assert!(registry().cluster_counts().values().all(|n| *n <= 7));
    for e in registry().verbs.iter().filter(|e| !e.forms.is_empty()) {
        let cmd = format!("{} --help", e.verb.name.0.replace('.', " "));
        let help = run_with_input(&words(&cmd), &ctx).0;
        let doc: Value = serde_json::from_str(&help.stdout).unwrap();
        let h = &doc["data"];
        let row = docs["data"]["verbs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["verb"] == e.verb.name.0)
            .unwrap();
        assert_eq!(h["input_schema"], row["input"]);
        assert_eq!(h["bindings"], row["grammar"]["bindings"]);
        assert_eq!(h["forms"], row["grammar"]["forms"]);
        assert_eq!(h["flags"], row["grammar"]["flags"]);
        if let Some(budget) = e.verb.budget {
            assert!(frr_verbs::est_tokens(&help.stdout) <= budget.max_tokens);
        }
        assert_eq!(h["examples"].as_array().unwrap().len(), 2);
        for (i, sample) in h["examples"].as_array().unwrap().iter().enumerate() {
            assert_eq!(sample["tokens"], row["grammar"]["examples"][i]["tokens"]);
            let (_, got) = run_with_input(
                &words(
                    sample["argv"]
                        .as_str()
                        .unwrap()
                        .strip_prefix("frr ")
                        .unwrap(),
                ),
                &ctx,
            );
            assert_eq!(got.unwrap().fields(), &sample["input"]);
        }
    }
    for case in corpus()["cases"].as_array().unwrap().iter().take(30) {
        let input = checked(&ctx, case);
        let hint = input.fresh_action(pre(), "fixture".into()).unwrap();
        assert_eq!(hint.pre, pre());
        assert_eq!(hint.retry, RetryDisposition::Fresh);
        assert_eq!(hint.schema, input.entry().verb.input);
        assert_eq!(hint.verb, input.entry().verb.name);
        let mut unpacked: Value = serde_json::from_slice(&hint.args.0).unwrap();
        let rendered = hint.render.as_deref().unwrap();
        let mut command = rendered.to_owned();
        if input.entry().verb.idem.takes_key {
            assert_eq!(hint.missing, vec![frr_core::ids::FieldPath("key".into())]);
            assert!(unpacked.get("key").is_none());
            unpacked["key"] = case["input"]["key"].clone();
            command = command.replace("'<fresh>'", unpacked["key"].as_str().unwrap());
        } else {
            assert!(hint.missing.is_empty());
        }
        compare(case, &unpacked);
        let (_, got) = run_with_input(&words(command.strip_prefix("frr ").unwrap()), &ctx);
        compare(case, got.unwrap().fields());
    }
    let cursor = "--'a;$x`";
    let mut query = json!({"world":"w:x","since":cursor});
    let input =
        Input::from_wire(registry().lookup("observe.reports").unwrap(), query.clone()).unwrap();
    let tokens = input.argv().unwrap();
    assert_eq!(run_with_input(&tokens, &ctx).1.unwrap(), input);
    assert!(render(&tokens).ends_with(&format!("'--since=--'\\''{}'", &cursor[3..])));
    query.as_object_mut().unwrap().remove("since");
    assert_eq!(
        first_difference(input.fields(), &query).as_deref(),
        Some("since")
    );
    for size in [127, 128, 129] {
        let mut v = words("op status --key");
        v.push("!".repeat(size));
        assert_eq!(run_with_input(&v, &ctx).1.is_some(), size <= 128);
    }
    untouched(&ctx);
}

#[test]
fn journey_disconnected_boundary() {
    let ctx = context("dispatch");
    let data = corpus();
    let mut counts = [0; 4];
    let mut saw_loss = false;
    for case in data["cases"].as_array().unwrap() {
        let argv = args(case);
        let id = case["id"].as_str().unwrap();
        let (out, input) = run_with_input(&argv, &ctx);
        let env: Value = serde_json::from_str(&out.stdout).unwrap();
        eprintln!(
            "{id} expected exit {} event {} observed {} {}",
            case["exit"], case["event"], out.exit, env["event"]
        );
        assert_eq!(case["exit"], out.exit);
        assert_eq!(case["event"], env["event"]);
        assert_eq!(case["req"], env["req"]);
        assert_eq!(case["refusal"], env["refusal"]["code"]);
        assert_eq!(env["flags"].as_object().unwrap().len(), 4);
        for k in frr_verbs::envelope::HARD_FALSE_FLAGS {
            assert_eq!(env["flags"][k], false);
        }
        assert_eq!(env["effect"]["execution_authorized"], false);
        assert_eq!(env["reality"], "no-claim");
        if case["input"].is_object() {
            let actual = input.unwrap();
            assert_eq!(actual.readiness(), Readiness::Complete);
            assert_eq!(actual.entry().verb.name.0, case["verb"]);
            compare(case, actual.fields());
            if id == "full_19" {
                let mut lost = actual.fields().clone();
                lost.as_object_mut().unwrap().remove("window");
                assert_eq!(
                    first_difference(&case["input"], &lost).as_deref(),
                    Some("window")
                );
                saw_loss = true;
            }
        } else {
            assert!(input.is_none());
        }
        match out.exit {
            0 => {
                counts[0] += 1;
                assert_eq!(env["data"]["served"], false);
                assert_eq!(env["data"].get("result"), Some(&Value::Null));
                assert!(env.get("refusal").is_none());
            }
            4 => {
                counts[1] += 1;
                assert_eq!(env["refusal"]["code"], "RC-612");
            }
            2 => {
                counts[2] += 1;
                assert!(env.get("refusal").is_none());
            }
            7 => {
                counts[3] += 1;
                assert_eq!(env["refusal"]["code"], "RC-312");
            }
            _ => panic!("{id} {env}"),
        }
        let child = Command::new(env!("CARGO_BIN_EXE_frr"))
            .args(&argv)
            .current_dir(&ctx.cwd)
            .env_clear()
            .env("HOME", &ctx.cwd)
            .env("XDG_STATE_HOME", &ctx.cwd)
            .env("XDG_CONFIG_HOME", &ctx.cwd)
            .output()
            .unwrap();
        assert_eq!(
            child.status.code(),
            Some(i32::from(out.exit)),
            "{id} {}",
            String::from_utf8_lossy(&child.stderr)
        );
        assert_eq!(String::from_utf8(child.stdout).unwrap(), out.stdout, "{id}");
        assert!(
            String::from_utf8(child.stderr)
                .unwrap()
                .contains(frr_cli::DEGRADED_DIAGNOSTIC)
        );
        untouched(&ctx);
    }
    assert!(saw_loss);
    assert_eq!(counts, [9, 21, 6, 2]);
}
