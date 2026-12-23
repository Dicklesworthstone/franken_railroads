use super::*;
use journal::Journal;

const CARD: &str = include_str!("../../../../../fixtures/shortline/bundle-cash.json");

fn request(study: Study) -> Request {
    let mut r: Request = serde_json::from_str(CARD).unwrap();
    r.study = study;
    r
}

fn exchange(reverse: bool, delay: bool) -> Request {
    request(Study::Substitution { reverse, delay })
}

fn pair(mask: u8, denial: Denial) -> Request {
    request(Study::Pair {
        arm: Arm {
            mask,
            denial,
            lag_ms: 0,
            wait_ms: 0,
        },
    })
}

fn checked(r: &Request) -> Value {
    let statement = report(r).expect("valid synthetic comparison");
    eprintln!(
        "study={:?} cut={:?} comparison={}",
        r.study, r.through, statement["comparison"]
    );
    statement
}

#[test]
fn displacement_net_cash() {
    let v = checked(&exchange(false, false));
    let d = &v["comparison"]["deltas"][1];
    assert_eq!(d["gained"], json!([101]));
    assert_eq!(d["displaced"], json!([102]));
    assert_eq!(d["volume"], 0);
    assert_eq!(d["cash_cents"], -50);
    assert_eq!(d["net_cents"], -50);
    assert_eq!(d["break_even_investment_cents"], -40);
    assert_eq!(d["orders"]["102"]["cash_cents"], -150);
    assert_eq!(d["orders"]["101"]["cash_cents"], 100);
    assert_eq!(d["customers"]["81"]["net_cents"], -150);
    assert_eq!(d["customers"]["82"]["net_cents"], 100);
    assert_eq!(d["customers"]["83"]["net_cents"], 0);
    let without_loss = 110 - 10;
    assert_ne!(d["cash_cents"], without_loss);
    let groups = &v["arms"][1]["allocation"]["customers"];
    assert_eq!(groups["81"]["receipts"], 75);
    assert_eq!(groups["82"]["receipts"], 110);
}

#[test]
fn opposite_margins() {
    let v = checked(&exchange(true, false));
    let d = &v["comparison"]["deltas"][1];
    assert_eq!(d["volume"], 0);
    assert_eq!(d["cash_cents"], 30);
    assert_eq!(d["net_cents"], 30);
    assert_eq!(d["break_even_investment_cents"], 40);
    assert_ne!(d["cash_cents"], 0, "equal count is not equal margin");
}

#[test]
fn waived_fees_create_neither_debt_nor_transfers() {
    for (switch, fee) in [(0, 7), (10, 0), (0, 0)] {
        let mut r = exchange(false, false);
        r.terms.example.switch_cents = switch;
        r.terms.example.unpaid_cents = fee;
        let v = report(&r).unwrap();
        let d = &v["comparison"]["deltas"][1];
        assert_eq!(v["comparison"]["status"], "complete");
        assert_eq!(d["investment_cents"], switch);
        assert_eq!(d["cash_cents"], -40 - i64::try_from(switch).unwrap());
        assert_eq!(d["net_cents"], d["cash_cents"]);
        assert_eq!(d["break_even_investment_cents"], -40);
        for (i, arm) in v["arms"].as_array().unwrap().iter().enumerate() {
            let paid = if i == 0 { 0 } else { switch };
            let total = &arm["allocation"]["total"];
            assert_eq!(total["payables"], fee);
            assert_eq!(total["disbursements"], paid);
            assert_eq!(total["incurred"], fee + paid);
            let charges = arm["journal"]["legs"].as_array().unwrap();
            assert_eq!(
                charges.len(),
                2 + usize::from(fee > 0) + usize::from(paid > 0)
            );
            assert!(
                arm["journal"]["flows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|f| f["event"]["cents"] != 0)
            );
        }
        eprintln!(
            "explicit prices switch={switch} unpaid={fee}, change={}",
            d["cash_cents"]
        );
    }
}

#[test]
fn invoice_is_not_cash() {
    let v = checked(&exchange(false, true));
    let d = &v["comparison"]["deltas"][1];
    assert_eq!(d["cash_cents"], -160);
    assert_eq!(d["net_cents"], -50);
    let item = &v["arms"][1]["allocation"]["orders"]["101"];
    assert_eq!(item["earned"], 110);
    assert_eq!(item["receipts"], 0);
    assert_eq!(item["receivables"], 110);
    assert_eq!(item["disbursements"], 10);
    assert_eq!(item["incurred"], 10);
    assert_ne!(d["cash_cents"], d["net_cents"]);
    assert_eq!(d["customers"]["82"]["cash_cents"], -10);
    assert_eq!(d["customers"]["82"]["receivables"], 110);
    assert_eq!(d["customers"]["82"]["net_cents"], 100);
}

#[test]
fn track_closure_only_exempts_the_no_investment_control() {
    let valid = report(&pair(6, Denial::StageTrack)).unwrap();
    let arms = valid["arms"].as_array().unwrap();
    assert_eq!(arms.len(), 2);
    for (arm, mask, denial) in [(&arms[0], 0, "none"), (&arms[1], 6, "stage_track")] {
        assert_eq!(arm["source"]["case"]["mask"], mask);
        assert_eq!(arm["source"]["case"]["denial"], denial);
        assert_eq!(arm["source"]["outside_event"], "stage_track");
    }
    for cut in [Cut::FirstCollection, Cut::Close] {
        let mut invalid = pair(5, Denial::StageTrack);
        invalid.through = cut;
        assert_eq!(
            report(&invalid).unwrap_err(),
            "denial has no scheduled preposition"
        );
        eprintln!("cut={cut:?} mask 5 cannot silently clear a staging-track closure");
    }
}

#[test]
fn no_free_preparation() {
    let r = pair(6, Denial::StageTrack);
    let mut day: RunRequest = serde_json::from_str(FIXTURE).unwrap();
    let Study::Pair { arm } = r.study else {
        unreachable!()
    };
    day.case = arm;
    let physical = super::super::execute(&day).unwrap();
    let until = day.world.horizon_ms.get();
    let original = serde_json::from_value(physical.clone()).unwrap();
    let book = Journal::operating(&r.terms, &original, until).unwrap();
    assert_eq!(book.intervention_cents, 1600);
    assert_eq!(book.refusals[0]["reason"], "protected_track");
    let mut altered = physical;
    let rows = altered["obligations"]["entries"].as_array_mut().unwrap();
    let index = rows
        .iter()
        .position(|w| w["id"] == "preposition/commitment/[]")
        .unwrap();
    rows.remove(index);
    let missing = serde_json::from_value(altered).unwrap();
    let reason = Journal::operating(&r.terms, &missing, until).err().unwrap();
    eprintln!("omitted blocked staging bill rejected at {reason}");
    assert!(reason.contains("preposition/commitment/[]"));
    let mut doubled = book;
    let receipt = doubled
        .flows
        .iter()
        .find(|f| {
            f.leg == "work/preposition/commitment/[]"
                && matches!(f.event, Settlement::CashMoved { .. })
        })
        .unwrap();
    doubled.flows.push(journal::Flow {
        leg: receipt.leg.clone(),
        event: receipt.event.clone(),
    });
    let reason = comparison::outcome(&r.terms, until, Value::Null, doubled)
        .err()
        .unwrap();
    eprintln!("duplicate payment rejected at {reason}");
    assert!(reason.contains("preposition/commitment/[]"));
}

#[test]
fn shared_account_fold() {
    let r = exchange(false, false);
    let until = r.terms.second_ms;
    let journal = Journal::substitution(&r.terms, false, false, false, until).unwrap();
    let mut a = comparison::outcome(&r.terms, until, Value::Null, journal)
        .unwrap()
        .allocation;
    assert_eq!(a.orders[&100].payables, 3);
    assert_eq!(a.orders[&102].payables, 3);
    assert_eq!(a.customers[&81].payables, 6);
    assert_eq!(a.unallocated.payables, 1);
    assert_eq!(a.total.payables, 7);
    assert_eq!(a.total.disbursements, 0);
    a.orders.get_mut(&102).unwrap().payables = 7;
    let error = a.verify(&r.terms).unwrap_err();
    eprintln!("assigning shared fee twice: {error}");
    assert!(error.contains("residue"));
    let mut wrong = exchange(false, false);
    wrong.terms.contracts[1].source.customer = 81;
    assert!(report(&wrong).unwrap_err().contains("customer map"));
    wrong.terms.contracts.pop();
    assert!(
        report(&wrong)
            .unwrap_err()
            .contains("incomplete customer map")
    );
}

#[test]
fn zero_balance_owners_stay_enrolled() {
    let r = exchange(false, false);
    let until = r.terms.second_ms;
    let journal = Journal::substitution(&r.terms, false, false, false, until).unwrap();
    let mut a = comparison::outcome(&r.terms, until, Value::Null, journal)
        .unwrap()
        .allocation;
    a.verify(&r.terms).unwrap();
    assert_eq!(a.orders[&103], audit::Totals::default());
    assert_eq!(a.customers[&83], audit::Totals::default());

    let empty = a.customers.remove(&83).unwrap();
    let missing = a.verify(&r.terms).unwrap_err();
    assert!(missing.contains("customer 83"), "{missing}");
    a.customers.insert(93, empty);
    let replaced = a.verify(&r.terms).unwrap_err();
    assert!(replaced.contains("customer 83"), "{replaced}");
    a.customers.insert(83, empty);
    let extra = a.verify(&r.terms).unwrap_err();
    assert!(extra.contains("customer 93"), "{extra}");
    a.customers.remove(&93);
    let order = a.orders.remove(&103).unwrap();
    a.orders.insert(104, order);
    let swapped = a.verify(&r.terms).unwrap_err();
    assert!(swapped.contains("order 103"), "{swapped}");
    eprintln!("unchanged totals rejected: {missing}, {replaced}, {extra}, {swapped}");
}

#[test]
fn operating_crosswalk_requires_each_original_order_once() {
    let request: RunRequest = serde_json::from_str(FIXTURE).unwrap();
    let until = request.world.horizon_ms.get();
    let terms = pair(6, Denial::None).terms;
    let mut day = super::super::execute(&request).unwrap();
    let clean = serde_json::from_value(day.clone()).unwrap();
    Journal::operating(&terms, &clean, until).unwrap();
    // Orders 100 and 102 share a customer and site. Repeating the former
    // preserves the number of rows and customers, but loses a shipment.
    assert_eq!(day["accounts"][0]["order"], 100);
    assert_eq!(day["accounts"][2]["order"], 102);
    day["accounts"][2] = day["accounts"][0].clone();
    let duplicate = serde_json::from_value(day).unwrap();
    let err = Journal::operating(&terms, &duplicate, until).err().unwrap();
    eprintln!("same-customer substitution rejected: {err}");
    assert!(err.contains("duplicate operating order 100"), "{err}");
}

#[test]
fn one_customer_cannot_exchange_earmarked_receipts() {
    let mut r = exchange(false, false);
    r.terms.example.common_cents = r.terms.example.high_cents;
    let until = r.terms.second_ms;
    let clean = Journal::substitution(&r.terms, false, false, false, until).unwrap();
    let mut book = comparison::outcome(&r.terms, until, Value::Null, clean)
        .expect("the two equally priced shipments both reconcile")
        .journal;
    let mut payments = book.flows.iter_mut().filter_map(|f| match &mut f.event {
        Settlement::CashApplied {
            transfer, at_ms, ..
        } if *at_ms == until => Some(transfer),
        _ => None,
    });
    let first = payments.next().unwrap();
    let second = payments.next().unwrap();
    assert_ne!(first, second);
    std::mem::swap(first, second);
    let reason = comparison::outcome(&r.terms, until, Value::Null, book)
        .err()
        .unwrap();
    eprintln!("exchanged payments for the same account rejected at {reason}");
    assert!(reason.contains("foreign transfer"));
}

#[test]
fn pending_corrections_preserve_each_transfer_at_the_cut() {
    let terms = exchange(false, false).terms;
    let until = terms.second_ms;
    let book = Journal::substitution(&terms, true, false, false, until).unwrap();
    let mut outcome = comparison::outcome(&terms, until, Value::Null, book).unwrap();
    let pending = outcome.management.periods[0].unapplied.clone();
    assert_eq!(pending.len(), 2);
    assert!(pending.iter().all(|r| r.remaining_cents == 1));
    assert_ne!(pending[0].party, pending[1].party);
    assert!(outcome.management.periods[1].unapplied.is_empty());
    // The independent fold must follow application IDs, not journal order.
    outcome.journal.flows.reverse();
    let verify =
        |o: &comparison::Outcome| audit::reconcile(&terms, until, &o.journal, &o.management);
    assert_eq!(verify(&outcome).unwrap().total, outcome.allocation.total);
    for defect in [
        "party",
        "date",
        "original",
        "duplicate",
        "balanced",
        "identity",
    ] {
        let lines = &mut outcome.management.periods[0].unapplied;
        lines.clone_from(&pending);
        match defect {
            "party" => lines[0].party = pending[1].party.clone(),
            "date" => lines[0].moved_at_ms += 1,
            "original" => lines[0].original_cents += 1,
            "duplicate" => lines.push(pending[0].clone()),
            "balanced" => {
                lines[0].remaining_cents += 1;
                lines[1].remaining_cents -= 1;
            }
            "identity" => lines[0].transfer = pending[1].transfer.clone(),
            _ => unreachable!(),
        }
        let error = verify(&outcome).unwrap_err();
        eprintln!("pending receipt defect={defect} rejected at {error}");
        assert!(error.contains("unapplied transfer evidence"));
    }
}

#[test]
fn statements_bind_the_collection_calendar_and_raw_allocations() {
    let terms = exchange(false, false).terms;
    let until = terms.second_ms;
    let clean = || {
        let book = Journal::substitution(&terms, true, false, false, until).unwrap();
        comparison::outcome(&terms, until, Value::Null, book).unwrap()
    };
    let verify =
        |o: &comparison::Outcome| audit::reconcile(&terms, until, &o.journal, &o.management);
    let control = clean();
    assert_eq!(verify(&control).unwrap().total, control.allocation.total);
    for (defect, reason) in [
        ("authority", "management basis"),
        ("currency", "management basis"),
        ("basis", "management basis"),
        ("date", "close calendar"),
        ("missing close", "close calendar"),
        ("unscheduled", "close calendar"),
        ("misordered", "settlement evidence"),
        ("missing allocation", "settlement evidence"),
    ] {
        let mut changed = clean();
        let m = &mut changed.management;
        match defect {
            "authority" => m.authority = "authoritative",
            "currency" => m.currency = "CAD",
            "basis" => m.basis = "cash",
            "date" => m.periods[1].through_ms += 1,
            "missing close" => m.periods.truncate(1),
            "unscheduled" => m.periods[0].scheduled_close = false,
            "misordered" => m.periods[0].settlements.swap(0, 1),
            "missing allocation" => {
                m.periods[1].settlements.remove(0);
            }
            _ => unreachable!(),
        }
        let error = verify(&changed).unwrap_err();
        eprintln!("statement defect={defect} rejected at {error}");
        assert!(error.contains(reason));
    }
}

#[test]
fn a_paid_leg_reopened_and_settled_in_the_same_tick_still_needs_a_row() {
    let terms = exchange(false, false).terms;
    let until = terms.second_ms;
    let mut book = Journal::substitution(&terms, true, false, false, until).unwrap();
    let bill = "work/example/switch";
    let (reverses, transfer) = book
        .flows
        .iter()
        .find_map(|f| match &f.event {
            Settlement::CashApplied {
                id, transfer, leg, ..
            } if leg == bill => Some((id.clone(), transfer.clone())),
            _ => None,
        })
        .unwrap();
    // Journal insertion order differs from economic precedence.
    for event in [
        Settlement::CashApplied {
            id: "paid-again".into(),
            transfer,
            leg: bill.into(),
            at_ms: until,
            cents: 1,
        },
        Settlement::Correction {
            id: "reopened".into(),
            reverses,
            leg: bill.into(),
            at_ms: until,
            cents: 1,
        },
    ] {
        book.flows.push(journal::Flow {
            leg: bill.into(),
            event,
        });
    }
    let mut outcome = comparison::outcome(&terms, until, Value::Null, book).unwrap();
    let period = &mut outcome.management.periods[1];
    assert_eq!(period.payments_cents, 0);
    let row = period
        .open_items
        .iter()
        .position(|r| r.leg == bill)
        .unwrap();
    let hidden = period.open_items.remove(row);
    assert_eq!(
        (
            hidden.opening_cents,
            hidden.cash_applied_cents,
            hidden.closing_cents
        ),
        (0, 0, 0)
    );
    let error = audit::reconcile(&terms, until, &outcome.journal, &outcome.management).unwrap_err();
    eprintln!("hidden correction rejected at {error}");
    assert_eq!(error, format!("missing open item {bill}"));
}

#[test]
fn per_ton_invoices_bind_actual_unloads_before_rounding_or_minimums() {
    for order in [100, 103] {
        let mut r = pair(6, Denial::None);
        let rate = |weight_kg| RateBasis::PerTon {
            cents: 95,
            weight_kg,
            minimum_tons: 100,
        };
        let i = r
            .terms
            .contracts
            .iter()
            .position(|c| c.source.order == order)
            .unwrap();
        r.terms.contracts[i].rate.linehaul = Some(rate(90_000));
        let valid = report(&r).unwrap();
        for arm in valid["arms"].as_array().unwrap() {
            let bill = arm["journal"]["invoices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|b| b["order"] == order)
                .unwrap();
            assert_eq!(bill["source"]["unloaded_kg"], 90_000);
            assert_eq!(
                bill["pricing"]["lines"][0],
                json!({"code":"linehaul","basis":{"kind":"tons","tons":100},"amount_cents":9500})
            );
        }
        r.terms.contracts[i].rate.linehaul = Some(rate(89_999));
        let reason = report(&r).unwrap_err();
        assert_eq!(
            reason,
            format!("order {order} billed weight differs from payload")
        );
        eprintln!("order {order}: same 100-ton minimum, false 89,999 kg rejected: {reason}");
    }
}

#[test]
fn switching_requires_one_recorded_setout_and_storage_requires_evidence() {
    let mut r = pair(6, Denial::None);
    let valid = report(&r).unwrap();
    let bill = valid["arms"][1]["journal"]["invoices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["order"] == 100)
        .unwrap();
    assert_eq!(bill["pricing"]["total_cents"], 12_100);
    assert_eq!(bill["pricing"]["lines"][1]["code"], "switching");
    assert!(bill["source"]["setout"]["t"].is_i64());

    let rate = &mut r.terms.contracts[0].rate;
    rate.accessorials[0].units = Some(2);
    let err = report(&r).unwrap_err();
    assert_eq!(err, "order 100 switching units differ from setout");
    r.terms.contracts[0].rate.accessorials[0].units = Some(1);
    r.terms.contracts[0]
        .rate
        .accessorials
        .push(frr_econ::pricing::Accessorial {
            kind: frr_econ::pricing::Service::Storage,
            units: Some(3),
            cents_per_unit: 50,
        });
    let gap = report(&r).unwrap();
    assert_eq!(gap["comparison"]["status"], "unresolved");
    assert!(gap["comparison"]["deltas"][1]["net_cents"].is_null());
    for arm in gap["arms"].as_array().unwrap() {
        let invoice = arm["journal"]["invoices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["order"] == 100)
            .unwrap();
        assert_eq!(invoice["pricing"]["lines"], bill["pricing"]["lines"]);
        assert_eq!(
            invoice["pricing"]["gaps"],
            json!([{"code":"storage","reason":"missing_handling_units"}])
        );
        assert!(invoice["pricing"]["total_cents"].is_null());
        assert_eq!(arm["allocation"]["orders"]["100"]["receipts"], 0);
    }
    eprintln!(
        "one destination switch earned, extra unit refused, unproved storage left unresolved"
    );
}

#[test]
fn matching_cost_totals_do_not_authorize_a_different_delivery_event() {
    let day: RunRequest = serde_json::from_str(FIXTURE).unwrap();
    let terms = pair(6, Denial::None).terms;
    let until = day.world.horizon_ms.get();
    let physical = super::super::execute(&day).unwrap();
    let clean = serde_json::from_value(physical.clone()).unwrap();
    Journal::operating(&terms, &clean, until).unwrap();
    let service = &physical["deliveries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["source"]["order"] == 100)
        .unwrap()["service"];
    for kind in ["setout", "unload"] {
        let mut altered = physical.clone();
        let work = altered["obligations"]["entries"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|w| {
                w["kind"] == kind
                    && w["orders"].as_array().unwrap().contains(&json!(100))
                    && &w["service"] == service
            })
            .unwrap();
        work["source"]["oseq"] = json!(u64::MAX);
        let id = work["id"].as_str().unwrap().to_owned();
        let changed = serde_json::from_value(altered).unwrap();
        let err = Journal::operating(&terms, &changed, until).err().unwrap();
        assert!(err.contains(&id), "{err}");
        eprintln!("{kind} with unchanged cost at a foreign event rejected: {err}");
    }
}

#[test]
fn partial_price_support() {
    let mut r = pair(5, Denial::None);
    let base = checked(&r);
    assert_eq!(base["comparison"]["status"], "complete");
    assert!(base["comparison"]["deltas"][1]["net_cents"].is_i64());
    r.terms.contracts[1].rate.fuel = Some(
        serde_json::from_value(json!({
            "applicability":"unresolved","weekly_mills":[3100],"strike_mills":3000,"step_mills":100,
            "basis":{"kind":"per_mile","miles":5,"cents_per_step":1}
        }))
        .unwrap(),
    );
    let fuel = checked(&r);
    assert_eq!(fuel["comparison"]["status"], "unresolved");
    assert_eq!(fuel["comparison"]["first_gap"]["gap"]["order"], 101);
    assert!(fuel["comparison"]["deltas"][1]["net_cents"].is_null());
    assert!(fuel["comparison"]["ranking"].is_null());
    r.terms.contracts[1].rate.fuel = None;
    r.terms.contracts[1].currency = "CAD".into();
    let fx = checked(&r);
    assert!(fx["arms"][1]["net_cents"].is_null());
    let delta = &fx["comparison"]["deltas"][1];
    assert!(delta["orders"]["101"]["earned"].is_null());
    assert!(delta["customers"]["82"]["net_cents"].is_null());
    assert!(delta["customers"]["81"]["net_cents"].is_i64());
    assert!(delta["customers"]["82"]["cash_cents"].is_i64());
    assert_eq!(
        fx["comparison"]["first_gap"]["gap"]["reason"]["unsupported_currency"],
        "CAD"
    );
    r.terms.contracts[1].currency = "USD".into();
    r.terms.contracts[1].rate.linehaul = Some(RateBasis::PerCar { cents: 0 });
    r.terms.contracts[1].rate.demurrage = None;
    let free = checked(&r);
    assert_eq!(free["comparison"]["status"], "complete");
    assert_eq!(free["arms"][1]["allocation"]["orders"]["101"]["earned"], 0);
    assert!(free["arms"][1]["net_cents"].is_i64());
}

#[test]
fn restart_pending_bill() {
    let mut r = exchange(false, false);
    let cold = checked(&r);
    r.through = Cut::FirstCollection;
    let mut prefix = checked(&r);
    let partial = &prefix["arms"][1]["allocation"]["total"];
    assert_eq!(partial["receipts"], 92);
    assert_eq!(partial["receivables"], 95);
    assert_eq!(partial["unapplied"], 2);
    assert!(prefix["comparison"]["deltas"][1]["net_cents"].is_null());
    r.through = Cut::Close;
    r.resume = Some(prefix.clone());
    assert_eq!(checked(&r), cold);
    prefix["arms"][1]["allocation"]["total"]["receivables"] = json!(94);
    r.resume = Some(prefix);
    assert!(report(&r).unwrap_err().contains("altered settlement"));
}

#[test]
fn reconstruct_every_complete_cell_and_withhold_partial_rankings() {
    let mut r = request(Study::Cell {
        lag_ms: 1,
        wait_ms: 0,
    });
    let v = checked(&r);
    let a = v["arms"].as_array().unwrap();
    assert_eq!(a.len(), 16);
    for (mask, arm) in a.iter().enumerate() {
        let sum: i64 = v["comparison"]["interactions"]["net_cents"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(sub, _)| *sub & mask == *sub)
            .map(|(_, v)| v.as_i64().unwrap())
            .sum();
        assert_eq!(arm["net_cents"], sum);
    }
    r.terms.contracts[1].currency = "CAD".into();
    let incomplete = checked(&r);
    assert_eq!(incomplete["comparison"]["status"], "unresolved");
    assert!(incomplete["comparison"]["interactions"].is_null());
    assert!(incomplete["comparison"]["ranking"].is_null());
}
