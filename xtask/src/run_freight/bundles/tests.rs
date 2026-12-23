use super::*;
use frr_kernel::entity::loading::{LoadingBay, LoadingJob, LoadingResult};

fn request(mask: u8, denial: Denial) -> RunRequest {
    let mut r: RunRequest = serde_json::from_str(FIXTURE).unwrap();
    r.case.mask = mask;
    r.case.denial = denial;
    r
}

fn observed(mask: u8, denial: Denial) -> Value {
    eprintln!("running mask={mask} denial={denial:?}");
    let r = execute(&request(mask, denial)).expect("valid operating case");
    eprintln!(
        "mask={mask} denial={denial:?} delivered={} backlog={} refusals={}",
        r["delivered"], r["backlog"], r["refusals"]
    );
    r
}

fn entries<'a>(v: &'a Value, field: &str) -> &'a [Value] {
    v[field].as_array().unwrap()
}

#[test]
fn staging_conserves_identity() {
    let mut r = request(6, Denial::None);
    r.case.lag_ms = 2;
    let mut day = Day::new(&r.world, r.case).unwrap();
    let three = physical::key(3, 3).unwrap();
    assert_eq!(day.stock[&three].get(), 1);
    let original = *day.roster.car(three).unwrap();
    day.prepare().unwrap();
    assert_eq!(day.stock[&three].get(), 2);
    assert_eq!(*day.roster.car(three).unwrap(), original);
    assert_eq!(day.trains[0]["cars"], json!([3]));
    assert_eq!(day.trains[0]["custody"][1]["action"], "setout");
    day.book().unwrap();
    assert_eq!(
        day.decision["timing"]["actor"]["input"]["observation"]["car_3"],
        "unreported"
    );
    let report = entries(&day.decision, "reports")
        .iter()
        .find(|r| r["car"] == 3)
        .unwrap();
    assert_eq!(report["reported_ms"], r.world.opening_ms.get() + 2);
    day.stock.insert(three, YardId::new(1));
    let error = day.book().unwrap_err();
    eprintln!("real setout, delayed announcement, planted stale origin rejected: {error}");
    assert!(error.contains("staged custody"));
    let denied = observed(6, Denial::StageTrack);
    assert_eq!(denied["staged"], false);
    assert_eq!(denied["refusals"][0]["reason"], "protected_track");
    assert_eq!(denied["decision"]["timing"]["world"]["mask"], 4);
}

#[test]
fn train_slot_has_power() {
    let control = observed(5, Denial::None);
    assert_eq!(control["delivered"], json!([100, 101, 102, 103]));
    for (mask, denial, service, reason) in [
        (5, Denial::FeederPower, FEEDER, "unserviceable_locomotive"),
        (5, Denial::EarlyPower, EARLY, "unserviceable_locomotive"),
        (6, Denial::EarlyCrew, EARLY, "crew_hold"),
        (9, Denial::LateCrew, LATE, "crew_hold"),
        (10, Denial::LateTrack, LATE, "protected_track"),
        (9, Denial::LateFuel, LATE, "tank_shortage"),
        (5, Denial::ReturnPower, RETURN, "unserviceable_locomotive"),
    ] {
        let v = observed(mask, denial);
        assert_eq!(v["refusals"][0]["service"], service);
        assert_eq!(v["refusals"][0]["reason"], reason);
        assert_eq!(v["decision"]["timing"]["distinct_fills"], 3);
        assert!(!v["backlog"].as_object().unwrap().is_empty());
        let bill = entries(&v["obligations"], "entries");
        assert_eq!(
            bill.iter()
                .filter(|e| e["kind"] == "commitment"
                    && e["service"] == service
                    && e["amount_cents"].as_u64().unwrap() > 0)
                .count(),
            1
        );
        assert!(
            !entries(&v, "deliveries")
                .iter()
                .any(|d| d["service"] == service)
        );
        if denial == Denial::LateFuel {
            assert_eq!(
                entries(&v, "cars")
                    .iter()
                    .filter(|c| c["train"] == 53 && c["yard"].is_null())
                    .count(),
                2
            );
            assert!(
                bill.iter()
                    .any(|e| e["kind"] == "pickup" && e["service"] == LATE)
            );
            assert!(
                !bill
                    .iter()
                    .any(|e| e["kind"] == "setout" && e["service"] == LATE)
            );
        }
    }
}

#[test]
fn loading_respects_deadline() {
    let control = observed(5, Denial::None);
    let same = observed(5, Denial::FinishAtCutoff);
    let closed = observed(5, Denial::TerminalClosed);
    assert_eq!(control["delivered"], json!([100, 101, 102, 103]));
    assert_eq!(same["delivered"], json!([102, 103]));
    assert_eq!(closed["delivered"], json!([]));
    assert!(
        entries(&closed, "loading")
            .iter()
            .all(|j| j["status"] == "no_window")
    );
    for b in entries(&same, "boardings")
        .iter()
        .filter(|b| b["service"] == EARLY)
    {
        let load = entries(&same, "loading")
            .iter()
            .find(|l| l["order"] == b["order"])
            .unwrap();
        assert_eq!(load["finish"]["t"], b["close"]["t"]);
        assert!(b["ready"].is_null());
        assert_eq!(b["boarded"], false);
    }
    eprintln!(
        "a same-tick Yard finish cannot cause earlier readiness, even with BeforeClose preference"
    );
}

#[test]
fn resume_after_preposition() {
    for denial in [Denial::None, Denial::EarlyCrew] {
        let mut r = request(6, denial);
        r.case.lag_ms = 1;
        r.case.wait_ms = 1;
        let cold = execute(&r).unwrap();
        for boundary in [
            Boundary::BeforeReport,
            Boundary::AfterReservation,
            Boundary::AfterFeeder,
        ] {
            r.through = boundary;
            let saved = execute(&r).unwrap();
            assert_eq!(
                entries(&saved, "trains")
                    .iter()
                    .filter(|t| t["service"] == STAGE)
                    .count(),
                1
            );
            if boundary == Boundary::BeforeReport {
                assert!(saved["decision"].is_null());
            }
            r.through = Boundary::Complete;
            r.resume = Some(saved.clone());
            assert_eq!(execute(&r).unwrap(), cold);
            let mut corrupted = saved.clone();
            let mut entries = entries(&saved["obligations"], "entries").to_vec();
            entries.push(entries[0].clone());
            corrupted["obligations"]["entries"] = json!(entries);
            r.resume = Some(corrupted);
            let refusal = execute(&r).unwrap_err();
            assert!(refusal.contains("altered bundle checkpoint"));
            eprintln!("{boundary:?} {denial:?} cold = resumed, second staging charge rejected");
            r.resume = Some(saved);
        }
    }
}

#[test]
fn return_only_after_release() {
    for mask in [5, 6, 9, 10] {
        let clean = observed(mask, Denial::None);
        assert_eq!(clean["delivered"], json!([100, 101, 102, 103]));
        let follow = &clean["follow_on"];
        assert_eq!(follow["car"], 4);
        let original = entries(&clean, "deliveries")
            .iter()
            .find(|d| d["source"]["order"] == 102)
            .unwrap();
        assert_eq!(original["car"], follow["car"]);
        assert_eq!(original["release"], follow["release"]);
        assert!(
            follow["release"]["t"].as_i64().unwrap() < follow["decision"]["t"].as_i64().unwrap()
        );
        assert!(
            follow["decision"]["t"].as_i64().unwrap() < follow["finish"]["t"].as_i64().unwrap()
        );
        assert!(
            entries(&clean, "cars")
                .iter()
                .any(|c| c["car"] == 4 && c["yard"] == 2 && c["load_kg"] == 0)
        );
        let held = observed(mask, Denial::LateReport);
        assert_eq!(held["delivered"], json!([100, 101, 102]));
        assert_eq!(held["follow_on"]["status"], "release_not_observed");
        let original = entries(&held, "deliveries")
            .iter()
            .find(|d| d["car"] == 4)
            .unwrap();
        let at = held["follow_on"]["decision"]["t"].as_i64().unwrap();
        assert!(original["completed"]["t"].as_i64().unwrap() < at);
        assert!(original["release"]["t"].as_i64().unwrap() > at);
        assert!(
            !entries(&held, "reservations")
                .iter()
                .any(|r| r["service"] == RETURN)
        );
    }
}

#[test]
fn common_site_different_accounts() {
    let mut r = request(6, Denial::None);
    let legal = execute(&r).unwrap();
    assert_eq!(
        legal["accounts"][0]["customer"],
        legal["accounts"][2]["customer"]
    );
    assert_eq!(legal["accounts"][0]["site"], legal["accounts"][1]["site"]);
    assert_ne!(
        legal["accounts"][0]["customer"],
        legal["accounts"][1]["customer"]
    );
    r.world.accounts[1].customer = r.world.accounts[0].customer;
    let error = execute(&r).unwrap_err();
    eprintln!("same-site account merge rejected: {error}");
    assert!(error.contains("customer relationship"));
}

#[test]
fn denial_requires_the_named_resource_to_be_in_use() {
    let early = observed(4, Denial::LateReport);
    let held = entries(&early, "deliveries")
        .iter()
        .find(|d| d["car"] == 4)
        .unwrap();
    assert_eq!(held["service"], EARLY);
    assert_eq!(early["follow_on"]["status"], "release_not_observed");
    assert!(
        held["release"]["t"].as_i64().unwrap()
            > early["follow_on"]["decision"]["t"].as_i64().unwrap()
    );
    for (mask, denial) in [
        (4, Denial::LateCrew),
        (0, Denial::StageTrack),
        (1, Denial::ReturnPower),
    ] {
        let error = execute(&request(mask, denial)).unwrap_err();
        eprintln!("no target for {denial:?} in mask {mask}: {error}");
        assert!(error.contains("denial has no"));
    }
}

#[test]
fn finite_bay_is_atomic_and_orders_equal_tick_turnover() {
    let r = request(0, Denial::None);
    let mut d = Day::new(&r.world, r.case).unwrap();
    let bay = LoadingBay {
        site: physical::key(1, 7).unwrap(),
        spots: 1,
        epoch: d.calendar.table.epoch(),
        opens: Tick::new(5),
    };
    let job = |n| LoadingJob {
        assignment: Digest::hash(&[n]),
        car: physical::key(3, u64::from(n)).unwrap(),
        custodian: r.world.owner(),
        supplied: Tick::new(4),
        window: (Tick::new(5), Tick::new(15)),
        duration: DurationMs::new(5),
        payload: d.payload,
    };
    let initial = d.roster.clone();
    assert!(bay.execute(&mut d.roster, vec![job(4), job(4)]).is_err());
    assert_eq!(d.roster, initial);
    let result = bay.execute(&mut d.roster, vec![job(4), job(2)]).unwrap();
    assert!(
        matches!(
            result.as_slice(),
            [
                LoadingResult::Loaded { finish, car: a, spot:0, .. },
                LoadingResult::Loaded { start, car: b, spot:0, .. },
            ] if (a.serial(), b.serial()) == (2,4) && finish.t == start.t && finish < start
        ),
        "unexpected bay sequence {result:?}"
    );
    let before = d.roster.clone();
    assert!(bay.execute(&mut d.roster, vec![job(4)]).is_err());
    assert_eq!(d.roster, before);
    eprintln!("bay duplicate, double load and atomic turnover checked: {result:?}");
}
