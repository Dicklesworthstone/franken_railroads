use super::*;

fn control(view: View) -> Request {
    Request {
        schema: Schema::V1,
        view,
        mode: CacheMode::Validate,
        visit: None,
        max_arms: None,
        masks_per_slice: None,
        retained_bytes: None,
        evict_oldest: false,
        profile: false,
    }
}

#[test]
fn cache_mode_keeps_the_wire_default_and_rejects_authority_modes() {
    let mut input = json!({"schema":"frr.shortline-reuse-request/v1","view":"grid"});
    let parse = |value: &Value| serde_json::from_value::<Request>(value.clone());
    assert_eq!(parse(&input).unwrap().mode, CacheMode::Off);
    for (wire, expected) in [
        ("off", CacheMode::Off),
        ("reuse", CacheMode::Reuse),
        ("validate", CacheMode::Validate),
    ] {
        input["mode"] = json!(wire);
        let found = parse(&input).unwrap().mode;
        assert_eq!(found, expected);
        assert_eq!(json!(found), wire);
        eprintln!("cache option {wire} round-tripped");
    }
    for forbidden in ["sim", "replay", "shadow", "recommend", "delegated"] {
        input["mode"] = json!(forbidden);
        assert!(
            parse(&input).is_err(),
            "accepted authority mode {forbidden}"
        );
    }
}

#[test]
fn report_epoch_key() {
    let mut cache = Cache::new(8, MAX_BYTES, true);
    let mut rows = Vec::new();
    for lag_ms in [1, 2, 1] {
        let id = 2 * 12 + usize::from(lag_ms);
        let row = policy_arm(id, &mut cache).unwrap();
        let expected = super::super::rollout(
            World {
                mask: 2,
                encoding: 0,
                lag_ms,
            },
            TimingRun::Complete,
        )
        .unwrap();
        assert_eq!(row, expected);
        let refused = row["batches"][0]["orders"][0]["rejected"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["car"] == "3")
            .unwrap();
        assert_eq!(refused["reported_ms"], lag_ms);
        rows.push(row);
    }
    assert_eq!(rows[0]["actor"]["input"], rows[1]["actor"]["input"]);
    assert_ne!(rows[0]["batches"], rows[1]["batches"]);
    assert_eq!(rows[0], rows[2]);
    assert_eq!(
        (cache.work.rebuilt, cache.work.reused, cache.work.compared),
        (2, 1, 1)
    );
    eprintln!(
        "same delivered opening, distinct private report instants 1/2, exact repeat validated"
    );
}

#[test]
fn slot_fanout() {
    let mut cache = Cache::new(4, MAX_BYTES, true);
    let old = grid_arm(0, &mut cache, &mut None).unwrap();
    let added = grid_arm(1, &mut cache, &mut None).unwrap();
    let again = grid_arm(32, &mut cache, &mut None).unwrap();
    assert_eq!(old["report"], again["report"]);
    assert_ne!(old["context_id"], again["context_id"]);
    assert_eq!(cache.work.events[1].reason, "changed_input");
    for (row, short) in [(&old, "101"), (&added, "102")] {
        let order = row["report"]["orders"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["unfilled_cars"] == 1)
            .unwrap();
        assert_eq!(order["order"], short);
        let (cold, code) =
            super::super::super::assign(row["scenario_json"].as_str().unwrap().as_bytes()).unwrap();
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(row["report"], cold);
    }
    eprintln!("one feeder place moves the single shortage from 101 to the later request 102");
}

#[test]
fn key_collision() {
    let mut cache = Cache::new(4, MAX_BYTES, false);
    let scope = scope("frr.car-orders/v1", 0);
    let first = interventions::order_input(SOURCE, 2, 1, 0).unwrap();
    let later = interventions::order_input(SOURCE, 2, 2, 0).unwrap();
    let a = protected_grid(&first, &mut None).unwrap();
    let b = protected_grid(&later, &mut None).unwrap();
    assert_ne!(a, b);
    for (i, (raw, expected)) in [(&first, &a), (&later, &b), (&first, &a)]
        .into_iter()
        .enumerate()
    {
        let received = cache.forced_index(i, scope, raw, expected.clone()).unwrap();
        assert_eq!(&received, expected);
    }
    assert_eq!(cache.work.events[1].reason, "index_collision");
    assert_eq!(cache.work.reused, 1);
    eprintln!("one forced index for two full inputs. Collision rebuilt and exact repeat hit");
}

#[test]
fn no_cross_actor_cache() {
    let mut cache = Cache::new(12, MAX_BYTES, false);
    let root = scope("frr.car-orders/v1", 0);
    let bindings = [
        root,
        Scope {
            actor: "another desk",
            ..root
        },
        Scope {
            permission: "different grant",
            ..root
        },
        Scope {
            world: "another simulation",
            ..root
        },
        Scope { policy: 2, ..root },
        Scope {
            cursor_ms: 1,
            ..root
        },
        Scope {
            submitted_ms: 1,
            ..root
        },
        Scope {
            projection: "future schema",
            ..root
        },
    ];
    for (i, binding) in bindings.into_iter().enumerate() {
        let row = cache
            .evaluate(i, binding, SOURCE, || protected_grid(SOURCE, &mut None))
            .unwrap();
        assert_eq!(row["report"]["unfilled_cars"], 1);
    }
    assert_eq!(cache.work.rebuilt, bindings.len());
    assert_eq!(cache.work.reused, 0);
    assert!(
        cache.work.events[1..]
            .iter()
            .all(|e| e.reason == "changed_scope")
    );
    eprintln!(
        "actor, grant, world, policy, cursor, prefix action and schema each force a fresh book"
    );
}

#[test]
fn bounded_eviction() {
    let mut probe = Cache::new(4, MAX_BYTES, true);
    let first = grid_arm(0, &mut probe, &mut None).unwrap();
    let cap = probe.work.retained_bytes;
    let mut cache = Cache::new(4, cap, true);
    assert_eq!(grid_arm(0, &mut cache, &mut None).unwrap(), first);
    let second = grid_arm(1, &mut cache, &mut None).unwrap();
    assert_eq!(second, grid_arm(1, &mut probe, &mut None).unwrap());
    assert_eq!(cache.work.events[1].reason, "not_retained");
    assert_eq!(grid_arm(0, &mut cache, &mut None).unwrap(), first);
    assert_eq!((cache.work.reused, cache.work.bypassed), (1, 1));
    assert_eq!(cache.work.retained_bytes, cap);
    let mut empty = Cache::new(4, 0, true);
    for _ in 0..2 {
        assert_eq!(grid_arm(0, &mut empty, &mut None).unwrap(), first);
    }
    assert_eq!((empty.work.peak_bytes, empty.work.reused), (0, 0));
    for (arms, per, expected) in [
        (Some(17), None, 17),
        (None, Some(15), 15),
        (Some(0), None, 0),
    ] {
        let mut request = control(View::Grid);
        request.max_arms = arms;
        request.masks_per_slice = per;
        let (result, status) = run_job(request).unwrap();
        assert_eq!(status, ExitCode::from(crate::EXIT_USAGE));
        assert_eq!(result["coverage"]["completed"], expected);
        assert_eq!(result["status"], "unresolved");
        assert!(result.get("result").is_none());
        assert_eq!(result["incumbent_changed"], false);
    }
    eprintln!(
        "checked zero capacity, failed second fill at {cap} bytes, global and per-slice exhaustion"
    );
}

#[test]
fn reduced_capacity_rebuilds_an_evicted_prefix() {
    let mut cold = Cache::new(4, 0, false);
    let mut one = Cache::new(4, MAX_BYTES, false);
    let mut two = Cache::new(4, MAX_BYTES, false);
    grid_arm(0, &mut one, &mut None).unwrap();
    grid_arm(1, &mut two, &mut None).unwrap();
    let cap = one.work.retained_bytes.max(two.work.retained_bytes);
    let mut cache = Cache::new(4, cap, true);
    cache.evict_oldest = true;
    for id in [0, 1, 32, 64] {
        assert_eq!(
            grid_arm(id, &mut cache, &mut None).unwrap(),
            grid_arm(id, &mut cold, &mut None).unwrap()
        );
    }
    assert_eq!(cache.work.evicted, 2);
    assert_eq!(cache.work.events[2].reason, "evicted_oldest");
    assert_eq!(cache.work.events[3].outcome, "hit");
    assert!(cache.work.peak_bytes <= cap);
    // A larger-than-budget candidate cannot disturb the surviving entry.
    let huge = "x".repeat(cap);
    cache
        .evaluate(5, scope("frr.car-orders/v1", 0), &huge, || Ok(json!(0)))
        .unwrap();
    assert_eq!(cache.work.bypassed, 1);
    grid_arm(0, &mut cache, &mut None).unwrap();
    assert_eq!((cache.work.evicted, cache.work.reused), (2, 2));
    eprintln!("one-entry budget {cap}, two evictions, exact rebuild and two validated hits");
}

#[test]
fn stale_answer_disables_the_rest_of_the_job() {
    for reseal in [false, true] {
        let mut cache = Cache::new(4, MAX_BYTES, true);
        let clean = grid_arm(0, &mut cache, &mut None).unwrap();
        let mut corrupt = protected_grid(SOURCE, &mut None).unwrap();
        corrupt["report"]["unfilled_cars"] = json!(0);
        cache.stale(&corrupt, reseal);
        let checked = grid_arm(32, &mut cache, &mut None).unwrap();
        assert_eq!(checked["report"], clean["report"]);
        let where_failed = cache.work.first_difference.clone().unwrap();
        assert!(where_failed.ends_with(if reseal {
            "report.unfilled_cars.value"
        } else {
            "retained_bytes"
        }));
        let _ = grid_arm(64, &mut cache, &mut None).unwrap();
        assert_eq!(cache.work.events.last().unwrap().reason, "disabled");
        assert_eq!(cache.work.retained_bytes, 0);
        eprintln!("stale product detected at {where_failed} and no later hit accepted");
    }
}

#[test]
fn stable_iteration() {
    for view in [View::Grid, View::Interactions, View::Policies] {
        let (expected, ok) = cold(view).unwrap();
        assert_eq!(ok, ExitCode::SUCCESS);
        for reverse in [false, true] {
            let mut request = control(view);
            if reverse {
                request.visit = Some((0..view.count()).rev().collect());
            }
            let (result, status) = run_job(request).unwrap();
            assert_eq!(status, ok);
            assert_eq!(result["result"], expected);
            let work = &result["work"];
            assert_eq!(work["rebuilt"], 64);
            assert_eq!(work["reused"], view.count() - 64);
            assert_eq!(work["compared"], work["reused"]);
            assert!(work["peak_bytes"].as_u64().unwrap() <= MAX_BYTES as u64);
            eprintln!(
                "{view:?} reverse={reverse} {} projections, {} rebuilt, {} validated hits",
                view.count(),
                work["rebuilt"],
                work["compared"]
            );
        }
    }
}
