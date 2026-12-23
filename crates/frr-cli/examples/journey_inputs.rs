//! Offline BDX-0130 test producer. It sees only argv vectors and the
//! executable path. Expectations stay with the independent reader. Nothing
//! here is compiled into the operator CLI or contacts a daemon.
use frr_cli::{Context, registry, run_with_input};
use frr_core::{
    digest::Digest,
    ids::{BeliefRev, PrincipalId},
    refusal::Anchor,
};
use frr_verbs::{Preconditions, ResultProjection, grammar::Readiness};
use serde_json::{Value, json};
use std::io;

fn parse(ctx: &Context, argv: &[String]) -> Value {
    let (out, input) = run_with_input(argv, ctx);
    let Some(input) = input else {
        return json!({"exit":out.exit,"diagnostic":out.stdout});
    };
    let e = input.entry();
    let projection = match e.verb.projection {
        ResultProjection::Actor => "actor",
        ResultProjection::Evaluator => "evaluator",
        ResultProjection::Discovery => "discovery",
    };
    let pre = Preconditions {
        anchor: Anchor {
            belief_rev: BeliefRev(0),
            snapshot: None,
        },
        principal: PrincipalId::new(0),
        dp: None,
    };
    let action = input
        .fresh_action(pre, "offline syntax example".into())
        .unwrap();
    let args: Value = serde_json::from_slice(&action.args.0).unwrap();
    let tokens = input.argv().unwrap();
    let (_, roundtrip) = run_with_input(&tokens, ctx);
    let env: Value = serde_json::from_str(&out.stdout).unwrap();
    json!({
        "verb":e.verb.name.0,"schema":e.verb.input.to_string(),"event":env["event"],
        "req":env["req"],"exit":out.exit,"refusal":env["refusal"]["code"],
        "projection":projection,"input":input.fields(),"complete":input.readiness()==Readiness::Complete,
        "roundtrip":roundtrip.as_ref().map(|r|r.fields()),
        "fresh":{"verb":action.verb.0,"schema":action.schema.to_string(),"args":args,
                 "missing":action.missing.iter().map(|f| &f.0).collect::<Vec<_>>(),"render":action.render}
    })
}

fn data(ctx: &Context, tokens: Vec<String>) -> Value {
    let (out, _) = run_with_input(&tokens, ctx);
    let env: Value = serde_json::from_str(&out.stdout).unwrap();
    env["data"].clone()
}

fn main() {
    let request: Value = serde_json::from_reader(io::stdin().lock()).unwrap();
    // The reader supplies exact UTF-8 payloads, including argv encodings
    // and the registry, to rehash without a platform-specific b3sum binary.
    if let Some(messages) = request["hash"].as_array() {
        let digests: Vec<_> = messages
            .iter()
            .map(|m| Digest::hash(m.as_str().unwrap().as_bytes()).to_string())
            .collect();
        println!("{}", json!(digests));
        return;
    }
    let ctx = Context::from_process();
    let mut rows = Vec::new();
    for command in request["commands"].as_array().unwrap() {
        let argv: Vec<String> = serde_json::from_value(command["argv"].clone()).unwrap();
        let observed = parse(&ctx, &argv);
        rows.push(json!({"id":command["id"],"argv":argv,"observed":observed}));
    }
    let docs = data(
        &ctx,
        vec!["robot-docs".into(), "--section".into(), "verbs".into()],
    );
    let mut entries = json!({});
    for e in registry().verbs.iter().filter(|e| !e.forms.is_empty()) {
        let mut args: Vec<_> = e.verb.name.0.split('.').map(str::to_owned).collect();
        args.push("--help".into());
        let help = data(&ctx, args);
        let schema = data(
            &ctx,
            vec!["robot".into(), "schema".into(), e.verb.input.to_string()],
        );
        let doc = docs["verbs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["verb"] == e.verb.name.0)
            .unwrap();
        entries[&e.verb.name.0] = json!({"schema":schema["schema"],"doc":doc,"help":help});
    }
    let registry = Digest::hash(include_bytes!("../../../registries/verbs.toml")).to_string();
    println!(
        "{}",
        json!({"entries":entries,"rows":rows,"registry_blake3":registry})
    );
}
