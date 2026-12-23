use super::*;
use std::sync::OnceLock;

fn table() -> &'static Value {
    static TABLE: OnceLock<Value> = OnceLock::new();
    TABLE.get_or_init(|| census().unwrap())
}

#[test]
fn timing_uses_the_exact_versioned_intervention_inputs() {
    let (grid, status) = interventions::compare(SOURCE.as_bytes()).unwrap();
    assert_eq!(status, ExitCode::SUCCESS);
    let arms = grid["cases"].as_array().unwrap();
    assert_eq!(arms.len(), 96);
    for arm in arms {
        let field = |key: &str| u8::try_from(arm[key].as_u64().unwrap()).unwrap();
        let raw =
            interventions::order_input(SOURCE, field("mask"), field("lag_ms"), field("wait_ms"))
                .unwrap();
        assert_eq!(arm["scenario_json"], raw, "{}", arm["context_id"]);
    }
    for (mask, lag, wait) in [(16, 0, 0), (0, 3, 0), (0, 0, 2)] {
        assert!(interventions::order_input(SOURCE, mask, lag, wait).is_err());
    }
    assert!(interventions::order_input(&format!("{SOURCE} "), 0, 0, 0).is_err());
    eprintln!("all 96 scenarios match the comparator byte for byte, off-roster requests refused");
}

fn trace(mask: usize, encoding: usize, lag: usize) -> &'static Value {
    let row = &table()["trajectories"][(mask * 4 + encoding) * 3 + lag];
    assert_eq!(
        row["world"],
        json!({"mask":mask,"encoding":encoding,"lag_ms":lag})
    );
    row
}

#[test]
fn equal_history_bytes() {
    for mask in (0..16).filter(|m| m & 2 != 0) {
        for encoding in 0..4 {
            let [a, b] = [1, 2].map(|lag| &trace(mask, encoding, lag)["actor"]);
            assert_eq!(
                serde_json::to_vec(&a["input"]).unwrap(),
                serde_json::to_vec(&b["input"]).unwrap()
            );
            assert_eq!(
                a["input"]["observation"],
                json!({"cursor_ms":0,"car_3":"unreported"})
            );
            assert_eq!(a["subsequent"][0], json!({"cursor_ms":1,"car_3":"yard2"}));
            assert_eq!(
                b["subsequent"][0],
                json!({"cursor_ms":1,"car_3":"unreported"})
            );
            assert_eq!(a["subsequent"][1], b["subsequent"][1]);
        }
    }
    let actor = &trace(7, 2, 1)["actor"];
    let input = &actor["input"];
    assert_eq!(
        json!(public_decision(&serde_json::to_vec(input).unwrap()).unwrap()),
        actor["decision"]
    );
    for field in [
        "reported_ms",
        "row_count",
        "scenario_sha256",
        "rejected",
        "menu",
        "lag_ms",
    ] {
        let mut leak = input.clone();
        leak["observation"][field] = json!(2);
        let error = public_decision(&serde_json::to_vec(&leak).unwrap()).unwrap_err();
        eprintln!("controlled leak at observation.{field}: {error}");
        assert_eq!(error, "invalid public decision input");
    }
    let mut hidden = input.clone();
    hidden["rule"]["if_late"] = json!("defer_once");
    assert!(public_decision(&serde_json::to_vec(&hidden).unwrap()).is_err());
    for raw in [
        br#"[["submit_now","defer_once"],[0,"unreported"]]"#.as_slice(),
        br#"{"rule":{"if_reported":"submit_now","if_missing":"defer_once"},"observation":{"car_3":"unreported","cursor_ms":0,"cursor_ms":0}}"#,
        br#"{"rule":{"if_reported":"submit_now","if_missing":"defer_once"},"observation":{"car_3":"yard2","cursor_ms":1}}"#,
    ] {
        assert_eq!(public_decision(raw).unwrap_err(), "invalid public decision input");
    }
    assert!(public_decision(&vec![b' '; 4097]).is_err());
}

#[test]
fn no_early_branch() {
    let rows = table()["trajectories"].as_array().unwrap();
    assert_eq!(rows.len(), 192);
    let reproducible = |actor: &Value| {
        let decided = public_decision(&serde_json::to_vec(&actor["input"]).unwrap()).unwrap();
        json!(decided) == actor["decision"]
    };
    for row in rows {
        assert!(reproducible(&row["actor"]), "world {}", row["world"]);
        let action = row["actor"]["decision"]["action"].as_str().unwrap();
        assert_eq!(row["submitted_ms"], u8::from(action == "defer_once"));
    }
    let mut leaked = trace(7, 2, 2)["actor"].clone();
    assert_eq!(leaked["decision"], trace(7, 2, 1)["actor"]["decision"]);
    leaked["decision"]["action"] = json!("submit_now");
    assert!(!reproducible(&leaked));
    eprintln!("replayed 192 opening decisions and rejected a lag-2-only change");
}

fn valid_retry(row: &Value) -> bool {
    let batch = &row["batches"][row["submitted_ms"].as_u64().unwrap() as usize];
    let mut expected = batch["orders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["order"] == "101")
        .unwrap()
        .clone();
    expected["replayed"] = json!(true);
    row["retry"]["order"] == expected && row["retry"]["utilization"] == batch["utilization"]
}

#[test]
fn defer_exactly_once() {
    assert!(
        table()["trajectories"]
            .as_array()
            .unwrap()
            .iter()
            .all(valid_retry)
    );
    let early = trace(7, 0, 1);
    let just = trace(7, 2, 1);
    let late = trace(7, 2, 2);
    assert_eq!(early["retry"]["order"]["unfilled_cars"], 1);
    assert_eq!(early["retry"]["order"]["evaluated_at_ms"], 0);
    assert_eq!(just["retry"]["order"]["assignments"][0]["car"], "3");
    assert_eq!(just["retry"]["order"]["evaluated_at_ms"], 1);
    assert_eq!(late["retry"]["order"]["unfilled_cars"], 1);
    assert_eq!(
        [early, just, late].map(|r| r["distinct_fills"].as_u64().unwrap()),
        [2, 3, 2]
    );
    let mut refreshed = early.clone();
    refreshed["retry"] = just["retry"].clone();
    assert!(!valid_retry(&refreshed));
    refreshed["retry"] = early["retry"].clone();
    refreshed["retry"]["utilization"][0]["booked_cars"] = json!(2);
    assert!(!valid_retry(&refreshed));
    eprintln!(
        "same 101 retry after delivery stays short; only a fresh first submission at 1 ms gains car 3"
    );
}

fn request(value: &Value) -> Result<Value, String> {
    evaluate(&serde_json::to_vec(value).unwrap()).map(|(out, _)| out)
}

#[test]
fn resume_pending_101() {
    for row in table()["trajectories"].as_array().unwrap() {
        let world = &row["world"];
        let paused = request(&json!({"op":"pause","world":world})).unwrap();
        let saved = &paused["checkpoint"];
        assert_eq!(saved["opening"], row["batches"][0]);
        assert_eq!(saved["input"], row["actor"]["input"]);
        assert_eq!(saved["decision"], row["actor"]["decision"]);
        let resumed =
            request(&json!({"op":"resume","world":world,"at_ms":1,"checkpoint":saved})).unwrap();
        assert_eq!(&resumed, row, "resume {world}");
        assert_eq!(
            resumed["batches"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|b| b["orders"].as_array().unwrap())
                .filter(|r| r["order"] == "101")
                .count(),
            1
        );
    }
    let world = &trace(7, 2, 1)["world"];
    let paused = request(&json!({"op":"pause","world":world})).unwrap();
    let normal = json!({"op":"resume","world":world,"at_ms":1,"checkpoint":paused["checkpoint"]});
    for (pointer, value) in [
        ("/decision/key", json!("other")),
        ("/decision/action", json!("submit_now")),
        ("/decision/cursor_ms", json!(1)),
        ("/decision/policy_version", json!(2)),
        ("/input/rule/if_reported", json!("defer_once")),
        ("/opening/orders/1/replayed", json!(true)),
        ("/scenario_sha256", json!("foreign")),
        ("/world/lag_ms", json!(2)),
    ] {
        let mut bad = normal.clone();
        *bad["checkpoint"].pointer_mut(pointer).unwrap() = value;
        eprintln!("restart rejects {pointer}");
        assert_eq!(
            request(&bad).unwrap_err(),
            "stale or altered timing checkpoint"
        );
    }
    for cursor in [0, 2] {
        let mut bad = normal.clone();
        bad["at_ms"] = json!(cursor);
        assert_eq!(
            request(&bad).unwrap_err(),
            "expired or premature submission cursor"
        );
    }
}

#[test]
fn no_s_rule_alias() {
    let policies = table()["policies"].as_array().unwrap();
    assert_eq!(policies.len(), 64);
    let correct = |m: usize, p: &[Value]| {
        p.len() == 4
            && p.iter().enumerate().all(|(encoding, row)| {
                row["encoding"] == encoding
                    && row["mask"] == m
                    && row["representative"] == if m & 2 == 0 { encoding & 1 } else { encoding }
            })
    };
    let (groups, remainder) = policies.as_chunks::<4>();
    assert!(remainder.is_empty());
    for (mask, group) in groups.iter().enumerate() {
        assert!(correct(mask, group));
        if mask & 2 == 0 {
            for e in 0..4 {
                for lag in 0..3 {
                    assert_eq!(
                        trace(mask, e, lag)["actor"]["input"]["observation"]["car_3"],
                        "yard1"
                    );
                    assert_eq!(
                        trace(mask, e, lag)["batches"],
                        trace(mask, e & 1, lag)["batches"]
                    );
                }
            }
        }
    }
    let mut charged = policies[..4].to_vec();
    charged[2]["representative"] = json!(2);
    assert!(!correct(0, &charged));
    eprintln!("64 encodings and 48 reachable behaviors, rejected a false no-S distinction");
}

#[test]
fn pending_102_order() {
    let valid = |batches: &Value| {
        let first = &batches[0];
        let pending = &first["orders"][1];
        first["orders"][0]["order"] == "100"
            && pending["order"] == "102"
            && pending["status"] == "awaiting_report"
            && pending["replayed"] == false
            && first["utilization"][2]["booked_cars"] == 0
            && batches[1]["orders"][0]["order"] == "101"
            && batches[1]["at_ms"] == 1
            && batches[2]["at_ms"] == 120000
            && batches[2]["orders"][0]["replayed"] == true
            && batches[2]["orders"][1]["order"] == "102"
            && batches[2]["orders"][1]["replayed"] == false
            && batches[2]["orders"][1]["assignments"][0]["car"] == "4"
            && batches[2]["utilization"][2]["booked_cars"] == 1
    };
    let normal = &trace(7, 2, 1)["batches"];
    assert!(valid(normal));
    let mut premature = normal.clone();
    premature[0]["orders"][1]["status"] = json!("planned");
    assert!(!valid(&premature));
    premature = normal.clone();
    premature[0]["utilization"][2]["booked_cars"] = json!(1);
    assert!(!valid(&premature));
    eprintln!(
        "102 is pending before 101, then loaded on the later train after its 120000 ms report"
    );
}
