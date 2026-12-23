use super::*;
use std::sync::OnceLock;

fn market() -> &'static Market {
    static BOOK: OnceLock<Market> = OnceLock::new();
    BOOK.get_or_init(|| Market::from_timing(timing::census().unwrap()).unwrap())
}

fn calibrated() -> &'static Value {
    static TABLE: OnceLock<Value> = OnceLock::new();
    TABLE.get_or_init(|| compare_calibration(market()).unwrap())
}

const FE: Policy = Policy {
    mask: 5,
    encoding: 0,
};
const SE: Policy = Policy {
    mask: 6,
    encoding: 2,
};

#[test]
fn zero_information_tie() {
    let m = market();
    assert_eq!(m.rows.len(), 64);
    assert_eq!(m.rows.iter().filter(|r| r.distinct()).count(), 48);
    assert_eq!(m.envelope, [80, 70, 40]);
    let reliable = &m.rows[5 * 4];
    let staged = &m.rows[6 * 4 + 2];
    assert_eq!(reliable.policy, FE);
    assert_eq!(staged.policy, SE);
    assert_eq!(reliable.payoff, [40; 3]);
    assert_eq!(staged.payoff, [80, 70, -30]);
    assert_eq!(staged.submitted_ms, [0, 1, 1]);
    let result = &calibrated()["partitions"][0]["result"];
    let row = &result["fallback"];
    assert_eq!(row["ties"], json!([FE, SE]));
    assert_eq!(row["choice"], json!(FE));
    assert_eq!(row["regret"], json!([40, 30, 0]));
    assert_eq!(result["value"], fraction(800, 20));
    assert_eq!(result["buy"], false);
    // Rounding either expected score to the nearest unit manufactures a tie.
    for (late, winner) in [(3499, SE), (3501, FE)] {
        let exact = m.fixed([5000, 5000 - late, late]);
        assert_eq!(exact.ties.len(), 1);
        assert_eq!(exact.ties[0].policy, winner);
    }
    eprintln!("64 encodings, 48 reachable strategies. Fixed-mask ties and minimax tie break {row}");
}

#[test]
fn fallback_switch() {
    let c = calibrated();
    for (k, expected, numerator) in [(6, SE, 900), (7, FE, 800), (8, FE, 800)] {
        let row = &c["late_mass"][k as usize];
        assert_eq!(row["value"], fraction(numerator, 20));
        assert_eq!(row["optimum"]["choice"], json!(expected));
    }
    let changes = c["switches"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["p2"], fraction(7, 20));
    assert_eq!(changes[0]["optimum"]["ties"], json!([FE, SE]));
    for k in 0..=10 {
        let mass = [10, 10 - k, k];
        assert_eq!(weighted(market().rows[26].payoff, mass), 1500 - 100 * k);
    }
    eprintln!("exact optimum of all policy lines as p2 varies {changes:?}");
}

#[test]
fn binary_sufficiency() {
    let c = calibrated();
    let rows = c["partitions"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    for (row, expected) in rows.iter().zip([800, 1200, 890, 1290, 1290]) {
        assert_eq!(row["result"]["value"], fraction(expected, 20));
    }
    assert_eq!(c["least_classes"], 2);
    assert_eq!(c["least_informative"], json!([Forecast::IsolateLate]));
    let useful = &rows[3]["result"];
    assert_eq!(useful["gross_gain"], fraction(490, 20));
    assert_eq!(useful["comparisons"], 4096);
    assert_eq!(useful["classes"][0]["choice"], json!(SE));
    assert_eq!(useful["classes"][1]["choice"], json!(FE));
    assert_eq!(
        useful["recommendation"],
        json!([SE.instruction("ordinary"), FE.instruction("warning")])
    );
    assert_eq!(
        useful["classes"][0]["rule"],
        json!({"if_reported":"submit_now","if_missing":"defer_once"})
    );
    let mut cut = Study::calibration(Forecast::IsolateLate);
    cut.mapping_budget = 4095;
    let short = cut.compare(market()).unwrap();
    assert_eq!(short["status"], "unresolved");
    assert!(short.get("value").is_none());
    assert!(short.get("recommendation").is_none());
    eprintln!("only the late bit attains 1290/20. Truncated comparison {short}");
}

#[test]
fn noisy_signal_cost() {
    let c = calibrated();
    let warnings = c["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 7);
    for (row, score) in warnings
        .iter()
        .zip([16000, 17960, 20900, 21880, 23840, 24820, 25800])
    {
        assert_eq!(row["result"]["value"], fraction(score, 400));
    }
    let eighty = &warnings[3]["result"];
    assert_eq!(eighty["gross_gain"], fraction(5880, 400));
    assert_eq!(eighty["fee_ceiling"], fraction(58800, 4000));
    assert_eq!(eighty["net_gain"], fraction(-1200, 4000));
    assert_eq!(eighty["buy"], false);
    let mut study = Study::calibration(Forecast::LateWarning {
        sensitivity: 16,
        specificity: 16,
    });
    study.fee_tenths.fill(Some(146));
    for (delay, buy) in [(0, true), (1, false), (2, false)] {
        study.latency_tenths = delay;
        let result = study.compare(market()).unwrap();
        assert_eq!(result["buy"], buy);
        let instructions = if buy {
            json!([SE.instruction("ordinary"), FE.instruction("warning")])
        } else {
            json!([FE.instruction("none")])
        };
        assert_eq!(result["recommendation"], instructions);
    }
    study.fee_tenths[1] = None;
    let gap = study.compare(market()).unwrap();
    assert_eq!(gap["reason"], "unpriced_branch");
    assert!(gap.get("buy").is_none());
    assert!(gap.get("recommendation").is_none());
    eprintln!("q=16/20, gross 14.7, fee 15, loss 0.3. Missing quote {gap}");
}

#[test]
fn late_signal_expiry() {
    let mut study = Study::calibration(Forecast::IsolateLate);
    study.driver.delivered_ms = Some(BUY_MS);
    assert_eq!(study.compare(market()).unwrap()["buy"], true);
    for (delivered_ms, expires_ms, licensed, reason) in [
        (Some(0), 1, true, "too_late"),
        (None, 0, true, "not_delivered"),
        (Some(-2), -1, true, "expired"),
        (Some(-2), 0, false, "not_licensed"),
    ] {
        study.driver = Driver {
            delivered_ms,
            expires_ms,
            licensed,
            ..study.driver
        };
        let unavailable = study.compare(market()).unwrap();
        assert_eq!(unavailable["reason"], reason);
        assert_eq!(unavailable["fallback"]["choice"], json!(FE));
        assert_eq!(unavailable["buy"], false);
        assert_eq!(
            unavailable["recommendation"],
            json!([FE.instruction("none")])
        );
        assert_eq!(unavailable["value"], fraction(800, 20));
        assert!(unavailable.get("classes").is_none());
        eprintln!(
            "preinvestment driver {reason}, unchanged choice {}",
            unavailable["fallback"]
        );
    }
}

#[test]
fn support_only_regret() {
    let mut study = Study::calibration(Forecast::Full);
    study.law = None;
    study.mapping_budget = 63;
    assert_eq!(study.compare(market()).unwrap()["status"], "unresolved");
    study.mapping_budget = 64;
    let safe = study.compare(market()).unwrap();
    assert_eq!(safe["status"], "support_only");
    assert_eq!(safe["fallback"]["choice"], json!(FE));
    assert_eq!(safe["fallback"]["worst_regret"], 40);
    assert_eq!(safe["recommendation"], json!([FE.instruction("none")]));
    for key in ["value", "classes", "net_gain", "buy", "act_now"] {
        assert!(safe.get(key).is_none(), "invented a prior for {key}");
    }
    study.law = Some([0, 0, 0]);
    assert!(study.compare(market()).is_err());
    study.mapping_budget = 192;
    study.law = Some([10, 10, 0]);
    study.fee_tenths[2] = None;
    let support = study.compare(market()).unwrap();
    assert_eq!(support["classes"][2]["choice"], Value::Null);
    assert_eq!(support["value"], fraction(1500, 20));
    eprintln!("support-only {safe}, zero support emits no decision for that cell");
}

#[test]
fn fees_follow_emitted_classes_and_only_reached_actions() {
    let mut study = Study::calibration(Forecast::IsolateLate);
    study.fee_tenths = vec![Some(0), Some(700)];
    let result = study.compare(market()).unwrap();
    assert_eq!(result["fee"], fraction(4900, 200));
    assert_eq!(result["net_gain"], fraction(0, 200));
    assert_eq!(result["recommendation"], json!([FE.instruction("none")]));
    study.fee_tenths[1] = Some(699);
    let positive = study.compare(market()).unwrap();
    assert_eq!(positive["net_gain"], fraction(7, 200));
    assert_eq!(positive["buy"], true);
    study.driver.forecast = Forecast::LateWarning {
        sensitivity: 16,
        specificity: 18,
    };
    let noisy = study.compare(market()).unwrap();
    assert_eq!(noisy["classes"][1]["mass"], 138);
    assert_eq!(noisy["fee"], fraction(138 * 699, 4000));
    assert_eq!(noisy["buy"], false);
    eprintln!("7/20 warnings at 70 break even, 69.9 buys. Asymmetric driver charges 138/400");
}

#[test]
fn same_fill_different_train_and_future_fields_are_rejected() {
    let data = timing::census().unwrap();
    let rows = data["trajectories"].as_array().unwrap();
    let at = |mask: u8| {
        rows.iter()
            .find(|r| r["world"] == json!({"mask":mask, "encoding":0, "lag_ms":0}))
            .unwrap()
    };
    let mut receipt: Realization = serde_json::from_value(at(5).clone()).unwrap();
    let mut replay = BTreeMap::new();
    receipt.check(&mut replay).unwrap();
    assert_eq!(at(9)["distinct_fills"], receipt.distinct_fills);
    assert_ne!(at(9)["batches"], receipt.batches);
    receipt.batches = at(9)["batches"].clone();
    assert!(
        receipt
            .check(&mut replay)
            .unwrap_err()
            .contains("receipt mismatch")
    );
    for (part, field, value) in [
        ("input", "lag_ms", json!(0)),
        ("decision", "cursor_ms", json!(1)),
        ("decision", "key", json!("shortline/order/100/opening")),
    ] {
        let mut hidden: Realization = serde_json::from_value(at(5).clone()).unwrap();
        hidden.actor[part][field] = value;
        assert!(hidden.check(&mut replay).unwrap_err().contains("delivered"));
        eprintln!("rejected altered opening {part}.{field} before scoring");
    }
    eprintln!("mask 9 also fills all three orders but sends car 3 on the later service");
}

#[test]
fn no_future_or_partial_timing_table() {
    let mut data = timing::census().unwrap();
    data["trajectories"].as_array_mut().unwrap().reverse();
    let m = Market::from_timing(data.clone()).unwrap();
    assert_eq!(json!(m.rows), json!(market().rows));
    let mut edited = data.clone();
    edited["trajectories"][0]["actor"]["input"]["observation"]["car_3"] = json!("yard2");
    assert!(
        Market::from_timing(edited)
            .err()
            .unwrap()
            .contains("delivered")
    );
    let mut other = data.clone();
    other["trajectories"][0]["scenario_sha256"] =
        data["trajectories"][12]["scenario_sha256"].clone();
    assert!(
        Market::from_timing(other)
            .err()
            .unwrap()
            .contains("different scenario")
    );
    data["trajectories"].as_array_mut().unwrap().pop();
    assert!(
        Market::from_timing(data)
            .err()
            .unwrap()
            .contains("incomplete")
    );
    eprintln!(
        "all 192 facts reorder exactly, rejected future inventory, other mask digest and dropped world"
    );
}
