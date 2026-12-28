//! One v1 definition. Hash the mask and scorer independently for consumers
//! that compile only one of them, then bind the entire definition and pool.
use super::{menus, meter, micro, panel::Commitments};
use frr_core::Digest;
use frr_gen::generated::mini::ID;
use serde_json::{Value, json};

pub const HORIZON_MS: u64 = 7 * 86_400_000;
pub const H_EXT_MS: u64 = 28 * 86_400_000;

/// §27.4. Each desk still occupies slot 0. The enumerated kind on each
/// of Commercial, Car and Crew is removed from the default-only map.
const DESKS: [(&str, &[&str]); 12] = [
    (
        "DH-dispatch-lookaheadmeet@1",
        &["dispatch.conflict/1", "dispatch.exception/1"],
    ),
    ("DH-yard-fifo-block@1", &["yard.inbound/1", "yard.pull/1"]),
    ("DH-local-fixed-window@1", &["local.service_request/1"]),
    ("DH-crew-firstout@1", &["crew.call/1", "crew.hos_risk/1"]),
    ("DH-power-pool-fifo@1", &["power.assign/1"]),
    (
        "DH-car-nearest-empty@1",
        &["car.order/1", "car.empty_surplus/1", "car.itinerary/1"],
    ),
    (
        "DH-opplan-hold@1",
        &["opplan.cycle/1", "opplan.exception/1"],
    ),
    (
        "DH-maint-interval@1",
        &["maint.defect_report/1", "maint.window/1"],
    ),
    (
        "DH-commercial-tariff-list@1",
        &[
            "commercial.rfq/1",
            "commercial.contract_expiry/1",
            "commercial.bill_audit/1",
        ],
    ),
    ("DH-capital-none@1", &["capital.cycle/1", "capital.gate/1"]),
    (
        "DH-treasury-hold@1",
        &["treasury.close/1", "treasury.quarter/1"],
    ),
    (
        "DH-strategy-decline@1",
        &["strategy.offer/1", "regulator.notice/1"],
    ),
];

const REQUIREMENTS: [&str; 15] = [
    "cons.cars",
    "cons.tons",
    "cons.crews",
    "cons.locomotives",
    "cons.fuel",
    "cons.money",
    "rule.hos",
    "rule.authorized_speed",
    "rule.authority",
    "rule.brake_tests",
    "rule.inspection",
    "rule.car_serviceability",
    "legal.common_carrier",
    "contract.*",
    "safety.hazard_noninferior",
];

/// Domain-separated, canonical object-key order. Array order is semantic.
pub(super) fn hash(domain: &str, payload: &Value) -> Digest {
    let mut bytes = domain.as_bytes().to_vec();
    bytes.push(0);
    let mut canonical = payload.clone();
    canonical.sort_all_objects();
    serde_json::to_writer(&mut bytes, &canonical).expect("JSON value to memory");
    Digest::hash(&bytes)
}

fn mask() -> Value {
    let mut defaults = json!({});
    let mut baseline = json!({});
    for (answer, kinds) in DESKS {
        for &kind in kinds {
            if menus::KINDS.contains(&kind) {
                baseline[kind] = json!(answer);
            } else {
                defaults[kind] = json!(answer);
            }
        }
    }
    let mut actions = json!({});
    let mut counts = json!({});
    for (i, kind) in menus::KINDS.into_iter().enumerate() {
        actions[kind] = json!(menus::MENUS[i]);
        counts[kind] = json!(menus::MAX_CALLS[i]);
    }
    json!({
        "enumerated": menus::KINDS, "menus": actions, "max_calls": counts,
        "owner": "Agent(0)", "arms": ["F-02", "SL1-M1-CAND@1", "F-03"],
        "defer": false, "enumerated_defaults": baseline,
        "non_enumerated": "mask-fixed-to-default", "default_answers": defaults,
        "rfq_markup": menus::RFQ_MARKUP, "markup_basis": "HYPOTHESIS",
        "quote_rule": "per-car USD cents, mark C3 once, half-even then clip; preserve named actions at price ties; decline only off tariff",
        "time_to_place_rule": menus::TIME_TO_PLACE,
        "empty_order": "decline", "empty_crew": ["hold", "crew.hos_risk/1"],
        "crew_rule": "first two eligible complete engineer/conductor turns in board order, qualified through release",
    })
}

fn scorer(seal: &Commitments) -> Value {
    let mut margins = json!({});
    for endpoint in [
        "derailment",
        "train-to-train-conflict",
        "fatigue-error",
        "grade-crossing",
        "hazmat-release",
    ] {
        let zero = matches!(endpoint, "train-to-train-conflict" | "hazmat-release");
        // Synthetic v1 hypothesis in expected events per enrolled week.
        // Separate absolute ceilings keep a larger volume from hiding a
        // higher total. The mini has no loaded hazmat exposure.
        margins[endpoint] = json!({
            "margin": [1,20], "margin_basis": "TARGET",
            "baseline": if zero { "ZeroStructural" } else { "Relative" },
            "normalization": "Both", "unit": "delivered car", "cap_basis": "HYPOTHESIS",
            "total_cap": if endpoint == "hazmat-release" { [0,1] } else { [1,20] },
        });
    }
    margins["hazmat-release"]["link"] = json!(["Consequence", "derailment"]);
    margins["hazmat-release"]["witness"] = json!(seal.world_card_digest);
    margins["train-to-train-conflict"]["witness"] = json!(seal.world_card_digest);
    let mut horizon = HORIZON_MS;
    if cfg!(feature = "mut-freeze-horizon-6d") {
        eprintln!("MUTANT_ACTIVATED: mut-freeze-horizon-6d (shortened management horizon)");
        horizon -= 86_400_000;
    }
    let mut reading = "full-inherited-set";
    let mut requirements = REQUIREMENTS.as_slice();
    if cfg!(feature = "mut-freeze-four-atom-scorer") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-freeze-four-atom-scorer (omit inherited rules and conservation)"
        );
        reading = "deciding-subset";
        requirements = &[
            "legal.common_carrier",
            "contract.*",
            "rule.hos",
            "safety.hazard_noninferior",
        ];
    }
    json!({
        "horizon_ms": horizon, "h_ext_ms": H_EXT_MS, "management_close": ["treasury.close/1"],
        "terminal_rule": {"kind":"Continuation", "policy":"F-02-handover@v",
            "same_draws":true, "carry_obligations":true, "tail":true},
        "regimes": {"parent_card": seal.comparison.shortline_card, "jurisdiction":"US",
            "duty":"actual intervals through final release", "common_carrier":"11101(a)-(c),(e)",
            "track":"213", "inspection":"213.237", "contract_traffic":"10709", "brakes":"232.205-213"},
        "beta": [2,25], "beta_basis":"HYPOTHESIS annual",
        "rank":"EV_H", "value_basis":"ScenarioCashUtility", "cash":"USD movements once",
        "bridge":"EnterpriseOperatingValue", "rank_accepted_only":true,
        // `comparison` is the sealed pair of worlds and cards. This
        // separate scoring rule must survive the merge with that pair.
        "comparison_rule":"paired F-02", "failed_baseline":"report atoms and no gap",
        "acceptance_reading":reading, "requirements":requirements, "margins":margins,
        "hazard_card": seal.hazard_card,
    })
}

pub fn definition(seal: &Commitments, answer: &micro::KnownAnswer) -> Result<Value, &'static str> {
    seal.validate()?;
    let mut record = json!(seal);
    let mask = mask();
    let scorer = scorer(seal);
    record["mask_rules"] = json!(hash("frr.mini.mask/v1", &mask));
    record["scorer"] = json!(hash("frr.mini.scorer/v1", &scorer));
    for part in [mask, scorer] {
        for (k, v) in part.as_object().ok_or("invalid mini definition")? {
            if record.get(k).is_some_and(|previous| previous != v) {
                return Err("conflicting mini fields");
            }
            record[k] = v.clone();
        }
    }
    record["family"] = json!(ID);
    record["use"] = json!("Discovery");
    record["budget"] = json!(menus::trajectory_bound(menus::MAX_CALLS)?);
    record["cap_ms"] = json!(meter::CAP_MS);
    record["cap_basis"] =
        json!("HYPOTHESIS; MF-4 scheduled single core, load recorded per address");
    record["branch_accounting"] = json!(meter::RULE);
    record["counting_rule"] = json!(hash("frr.mini.counting/v1", &record["branch_accounting"]));
    record["independent_reference"] = json!("BDX-0021 unmerged micro_64_known_answer");
    record["micro_fixture"] = json!(answer.micro_fixture);
    record["capture_record"] = json!(answer.capture_record);
    record["instance_digest"] = json!(hash("frr.mini.instance/v1", &record));
    Ok(record)
}
