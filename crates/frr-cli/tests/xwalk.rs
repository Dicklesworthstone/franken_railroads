//! Crosswalk reads from checked Cab inputs across independent calls.
use frr_cli::{
    registry,
    xwalk::{Error, compare},
};
use frr_ingest::xwalk::{
    Fault, Mirror,
    fixtures::{MISSING_YARD, SPEC, Trial},
};
use frr_verbs::grammar::Input;
use serde_json::{Value, json};

fn request(fields: Value) -> Option<Result<Value, Error>> {
    let entry = registry().lookup("src.compare").unwrap();
    let input = Input::from_wire(entry, fields).unwrap();
    compare(&input)
}

fn run(fields: Value) -> Value {
    request(fields).unwrap().unwrap()
}

#[test]
fn checked_inputs_are_bound_to_a_frozen_frame() {
    assert!(request(json!({})).is_none());
    assert!(request(json!({"operands":"a,b","witness":"other"})).is_none());
    let entry = registry().lookup("src.compare").unwrap();
    let frozen = compare(&Input::parse(entry, [], [(3, "--freeze-frame", Some(SPEC))]).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(frozen["minimum"], 4);
    assert_eq!(frozen["mirrors"].as_object().unwrap().len(), 8);
    assert_eq!(frozen["admitted"], false);
    let query = json!({"mirror":"SRC-US-043","frame":frozen["frame"],"cut":frozen["cut"]});
    let result = run(query.clone());
    assert_eq!(result["inventory"], frozen["inventory"]);
    assert_eq!(result["class"], "Divergent");
    assert_eq!(result["counts"]["equal"], 41);
    assert_eq!(result["series"].as_array().unwrap().len(), 11);
    assert_eq!(result["metrics"]["2"]["counts"], result["counts"]);
    let mut sub = query.clone();
    sub["substitute"] = result["equal_key"].clone();
    let answer = run(sub.clone());
    assert_eq!(answer["parity_receipt"], result["parity_receipt"]);
    assert_eq!(answer["reading"]["key"]["reporter"], "BNSF");
    assert_eq!(answer["cell"], result["equal_key"]);
    for key in [
        result["divergent_key"].clone(),
        json!("bad"),
        frozen["cut"].clone(),
    ] {
        sub["substitute"] = key;
        assert_eq!(
            request(sub.clone()),
            Some(Err(Error::Evidence(Fault::Backfill)))
        );
    }
    let red = run(json!({"freeze_frame":MISSING_YARD}));
    let mut other = json!({"mirror":"SRC-US-043","frame":red["frame"],"cut":red["cut"]});
    let missing = run(other.clone());
    assert_ne!(red["inventory"], frozen["inventory"]);
    assert_eq!(missing["counts"]["missing"], 4);
    assert_eq!(missing["synthetic"], true);
    for key in [missing["missing_key"].clone(), result["equal_key"].clone()] {
        other["substitute"] = key;
        assert_eq!(
            request(other.clone()),
            Some(Err(Error::Evidence(Fault::Backfill)))
        );
    }
    for bad in [
        json!({"freeze_frame":"."}),
        json!({"mirror":"SRC-US-043"}),
        json!({"mirror":"SRC-US-043","frame":frozen["frame"],"cut":red["cut"]}),
        json!({"mirror":"SRC-US-043","frame":frozen["cut"],"cut":frozen["cut"]}),
    ] {
        assert_eq!(request(bad), Some(Err(Error::Evidence(Fault::Frame))));
    }
    for bad in [
        json!({"freeze_frame":SPEC,"mirror":"SRC-US-043"}),
        json!({"mirror":"SRC-US-050","frame":frozen["frame"],"cut":frozen["cut"]}),
        json!({"mirror":"SRC-US-043","frame":frozen["frame"],"cut":frozen["cut"],"cells":"receipt","substitute":result["equal_key"]}),
        json!({"mirror":"SRC-US-043","frame":frozen["frame"],"cut":frozen["cut"],"from":"other"}),
    ] {
        assert_eq!(request(bad), Some(Err(Error::Usage)));
    }
    println!(
        "Reconstructed the sealed frame and rejected divergent, missing, mixed-cut and foreign keys"
    );
}

#[test]
fn largest_cab_receipt_reopens_within_the_runner_limit() {
    let trial = Trial::freeze(SPEC).unwrap();
    let m = Mirror::new("SRC-US-042").unwrap();
    let out =
        run(json!({"frame":trial.frame.id(),"cut":trial.frame.cut(),"mirror":m,"cells":"receipt"}));
    let size = serde_json::to_vec(&out).unwrap().len();
    println!("Portal receipt response {size} bytes before the Cab envelope");
    assert!(
        size + 8192 < 4 << 20,
        "reserve space for the actual envelope"
    );
    let bytes = out["receipt"].as_str().unwrap().as_bytes();
    let receipt = trial.frame.reopen(&trial.store, m, bytes).unwrap();
    assert_eq!(receipt.digest().to_string(), out["parity_receipt"]);
    assert_eq!(receipt.report().rows.len(), 2084);
    assert_eq!(out["counts"]["missing"], 765);
    assert_eq!(out["independent"], 24);
}

#[test]
fn witnesses_preserve_identity_and_label_synthetic_copies() {
    let f = run(json!({"freeze_frame":SPEC}));
    let witness = |name| run(json!({"frame":f["frame"],"cut":f["cut"],"witness":name}));
    let copy = witness("seeded");
    assert_eq!(copy["synthetic"], true);
    assert_eq!(copy["controls"].as_object().unwrap().len(), 5);
    assert_eq!(copy["controls"]["identity_rename"]["independent"], 4);
    let real = witness("cpkc");
    assert_eq!(real["synthetic"], false);
    assert_eq!(real["admitted"], false);
    assert_eq!(real["transition"]["windows"]["same_period"], false);
    assert_eq!(
        real["transition"]["yards"]["successors"]
            .as_array()
            .unwrap()
            .len(),
        11
    );
    println!("All five synthetic controls distinct from the archived CP, KCS and CPKC witness");
}

fn process(args: &[&str]) -> (i32, Value) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "src", "compare"])
        .args(args)
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.len() < 4 << 20, "Cab capture limit");
    let env: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["reality"], "no-claim");
    assert_eq!(env["warnings"][0]["code"], "degraded.read_only");
    (out.status.code().unwrap(), env)
}

fn served(args: &[&str]) -> Value {
    let (exit, env) = process(args);
    assert_eq!(exit, 0, "{args:?}");
    assert_eq!(env["event"], "frr.src.compare/1");
    assert!(env.get("refusal").is_none());
    assert_eq!(env["data"]["served"], true, "{args:?}");
    assert_eq!(env["data"]["admitted"], false);
    env
}

#[test]
fn offline_frame_action_preserves_the_revision_across_processes() {
    let (code, help) = process(&["--help"]);
    assert_eq!(code, 0);
    let examples = help["data"]["examples"].as_array().unwrap();
    assert_eq!(examples.len(), 2);
    for (example, spec) in examples.iter().zip([SPEC, MISSING_YARD]) {
        let line = example["argv"].as_str().unwrap();
        assert_eq!(
            line,
            format!("frr src compare --freeze-frame {spec} --robot")
        );
        let frozen = served(&["--freeze-frame", spec]);
        let frame = frozen["data"]["frame"].as_str().unwrap();
        let cut = frozen["data"]["cut"].as_str().unwrap();
        let command = frozen["next_actions"][0]["render"].as_str().unwrap();
        let flags = command.strip_prefix("frr src compare ").unwrap();
        let args: Vec<_> = flags.split_whitespace().collect();
        let answer = served(&args);
        let d = &answer["data"];
        assert_eq!(d["inventory"], frozen["data"]["inventory"]);
        assert_eq!(d["frame"], frame);
        assert_eq!(d["cut"], cut);
        assert_eq!(d["mirror"], "SRC-US-043");
        assert_eq!(d["synthetic"], spec == MISSING_YARD);
        assert_eq!(d["counts"]["expected"], 44);
        assert_eq!(d["counts"]["missing"], if spec == SPEC { 0 } else { 4 });
        if spec == SPEC {
            let mut sub = args.clone();
            sub.extend(["--substitute", d["equal_key"].as_str().unwrap()]);
            let cell = served(&sub);
            assert_eq!(cell["data"]["reading"]["key"]["reporter"], "BNSF");
            assert_eq!(cell["data"]["parity_receipt"], d["parity_receipt"]);
        }
        let missing = if spec == SPEC {
            "divergent_key"
        } else {
            "missing_key"
        };
        let bad = d[missing].as_str().unwrap();
        for denied in [
            [args.as_slice(), &["--substitute", bad]].concat(),
            vec!["--mirror", "SRC-US-043", "--frame", cut, "--cut", frame],
        ] {
            let (_, reply) = process(&denied);
            let data = &reply["data"];
            assert_ne!(data["served"], true);
            for key in ["reading", "cell", "receipt", "parity_receipt", "counts"] {
                assert!(data.get(key).is_none(), "disclosed {key}");
            }
        }
        let mut mixed = args;
        mixed.extend(["--operands", "720AD,755L104"]);
        let (exit, usage) = process(&mixed);
        assert_eq!(exit, 2);
        assert_eq!(usage["event"], "frr.usage/1");
        eprintln!("{spec}: frame {frame} cut {cut} 043 {:?}", d["counts"]);
    }
}
