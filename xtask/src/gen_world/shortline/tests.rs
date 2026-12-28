use super::*;
use frr_core::time::Tick;
use frr_crew::hos::{
    ClauseId, DutyHistory, ScenarioVariantRef,
    synthetic::{ActivityKind, Clause, DutyFault, HistoryBasis},
};
use frr_econ::pricing::{GapReason, RateCard, price_episode};
use frr_gen::generated::generate_world;

fn generated(inspect: impl FnOnce(&GeneratedTables, &ShortlineSetup, Digest)) {
    let mut store = Evaluator::default();
    let world = generate_world(&mut store, "gen:shortline/v1", 42).unwrap();
    visit(&store, &world, |t, s, r| {
        inspect(t, s, r.operating.resources);
        Ok(())
    })
    .unwrap();
}

#[test]
fn appointments_bind_named_cars_and_dated_itineraries() {
    generated(|t, s, resources| {
        use frr_plan_solve::itinerary::Gap;
        let book = commerce::Book::load(s).unwrap();
        let mut orders = book.intake(t, s).unwrap();
        assert_eq!(orders.len(), 12);
        let mut projected = 0;
        for (i, booking) in orders.iter().enumerate() {
            let q = booking.record.quote;
            assert_eq!(q.instrument, booking.terms.digest());
            assert!(q.rfq.delivered_ms < q.released_ms);
            assert!(q.released_ms < booking.accepted.accepted_ms);
            assert!(booking.accepted.accepted_ms < booking.record.ack.committed_by.t);
            assert!(booking.record.ack.committed_by.t < booking.request.window.start);
            assert!(booking.request.window.end <= Tick::ZERO);
            assert_eq!(q.per_car_cents, if i % 2 == 0 { 120_000 } else { 110_000 });
            projected += q.per_car_cents;
        }
        assert_eq!(projected, 1_380_000);
        let supply = supply::allocate(t, s, &orders).unwrap();
        assert_eq!(supply.loaded.len(), 12);
        assert_eq!(supply.consist.cars, 12);
        assert_eq!(supply.consist.length_mm, 216_000);
        assert_eq!(
            supply.consist.gross_kg,
            orders.iter().map(|b| b.kg + 30_000).sum::<u64>()
        );
        let ready = itinerary::plan(t, s, &orders, &supply, resources, Tick::ZERO).unwrap();
        assert!(ready.missed.is_empty());
        assert_eq!(ready.plans.len(), 12);
        for b in &orders {
            let loaded = supply.loaded[&b.car];
            assert_eq!(loaded.shipment(), b.record.order.shipment);
            assert_eq!(
                loaded.loading().placed_ms.get(),
                b.request.window.start.get() + 60_000
            );
            assert_eq!(
                loaded.ready_ms().get(),
                b.request.window.start.get() + 540_000
            );
            let checked = &ready.plans[&b.car];
            let trip = &checked.trip;
            assert_eq!(trip.shipment, loaded.shipment());
            assert_eq!(trip.digest(), checked.receipt.itinerary);
            assert_eq!(trip.legs.len(), 1);
            let block = s.blocks.iter().find(|w| w.cars.contains(&b.car)).unwrap();
            assert_eq!(trip.legs[0].block, block.assemble.block);
            assert_eq!(trip.legs[0].cutoff, block.assemble.cutoff().unwrap());
            assert_eq!(trip.legs[0].planned_depart, t.schedules[0].value.ready);
            assert_eq!(
                trip.planned_delivery,
                s.local
                    .spurs
                    .iter()
                    .find(|v| v.car == b.car)
                    .unwrap()
                    .arrival
            );
        }
        let cutoff = s.blocks[0].assemble.cutoff().unwrap();
        let late = itinerary::plan(
            t,
            s,
            &orders,
            &supply,
            resources,
            Tick::new(cutoff.get() + 1),
        )
        .unwrap();
        assert!(late.plans.is_empty());
        assert_eq!(late.missed.len(), 12);
        assert!(
            late.missed
                .values()
                .all(|g| matches!(g, Gap::MissedBoarding { cutoff: end, .. } if *end == cutoff))
        );
        orders.reverse();
        let reordered = supply::allocate(t, s, &orders).unwrap();
        assert_eq!(reordered.loaded, supply.loaded);
        let original = orders[0].car;
        orders[0].car = orders[1].car;
        assert!(supply::allocate(t, s, &orders).is_err());
        orders[0].car = original;
        orders[0].kg = s.intake.max_consist_kg;
        assert!(
            supply::allocate(t, s, &orders)
                .err()
                .unwrap()
                .contains("consist limit")
        );
        eprintln!(
            "12 appointment debits, $13,800 projected, 216 m checked, 12 dated paths and 12 late refusals. Wrong car and overweight rejected."
        );
    });
}

pub(super) fn inspect_tour(
    seed: u64,
    inspect: impl FnOnce(&GeneratedTables, &ShortlineSetup, &AnswerKey<'_>),
) {
    let mut store = Evaluator::default();
    let world = generate_world(&mut store, "gen:shortline/v1", seed).unwrap();
    visit(&store, &world, |t, s, answer| {
        inspect(t, s, answer);
        Ok(())
    })
    .unwrap();
}

#[test]
fn dated_itineraries_keep_the_generated_clock_on_both_transition_days() {
    // Epoch day 50_000 + seed lands on Chicago's two 2107 changes.
    for (seed, month, hours) in [(109, 3, 23), (347, 11, 25)] {
        inspect_tour(seed, |t, s, answer| {
            let day = s
                .calendar
                .rules
                .local_at(s.epoch.origin(), &s.calendar.operating)
                .unwrap()
                .date();
            assert_eq!((day.year(), day.month()), (2107, month));
            let (start, end) = s
                .calendar
                .rules
                .operating_interval(day, &s.calendar.operating)
                .unwrap();
            assert_eq!(end.checked_sub(start).unwrap(), hours * 3_600_000);
            let orders = commerce::Book::load(s).unwrap().intake(t, s).unwrap();
            let supply = supply::allocate(t, s, &orders).unwrap();
            let trips = itinerary::plan(
                t,
                s,
                &orders,
                &supply,
                answer.operating.resources,
                Tick::ZERO,
            )
            .unwrap();
            assert!(trips.missed.is_empty());
            assert_eq!(trips.plans.len(), 12);
            for b in &orders {
                let trip = &trips.plans[&b.car].trip;
                let call = t
                    .services
                    .iter()
                    .find(|row| row.value.destination == b.site)
                    .unwrap();
                assert_eq!(
                    trip.legs[0].planned_depart,
                    t.services[0].value.window.start
                );
                assert_eq!(trip.planned_delivery, call.value.window.end);
                assert_eq!(trip.legs[0].cutoff, Tick::new(55 * 60_000));
            }
            eprintln!(
                "{hours}-hour day {day:?}: 12 appointments retained their dated service windows"
            );
        });
    }
}

#[test]
fn desk_trail_complete() {
    inspect_tour(42, |t, s, answer| {
        let plan = desk::Manifest::plan(t, s, answer.operating.resources).unwrap();
        let service = plan.operate(s, answer, s.classified(t).unwrap()).unwrap();
        let (invoices, statement) = plan.close(s, answer, &service).unwrap();
        assert_eq!(plan.bookings.len(), 12);
        for b in &plan.bookings {
            let load = plan.supply.loaded[&b.car];
            let trip = &plan.trips.plans[&b.car].trip;
            assert_eq!(load.shipment(), b.record.order.shipment);
            assert_eq!(trip.shipment, load.shipment());
            assert_eq!(trip.legs[0].planned_depart, s.recovery.departure);
            assert!(service.deliveries.trips.iter().any(|w| {
                service
                    .yard
                    .placement(w)
                    .is_ok_and(|(_, spot)| spot.car == b.car)
            }));
        }
        assert_eq!(plan.trips.plans.len(), 12);
        assert!(plan.trips.missed.is_empty());
        assert_eq!(plan.dispatch.power.units[0].locomotive, s.local.road_engine);
        assert_eq!(plan.dispatch.employee, plan.crew.local.employee);
        assert_eq!(plan.dispatch.duty.occupied.start, s.recovery.departure);
        assert_eq!(service.maintained.len(), 1);
        assert_eq!(plan.routes.len(), 13);
        assert!(s.recovery.disrupted < s.recovery.departure);
        assert_eq!(service.exchange.pickup.actions.len(), 1);
        assert!(
            service
                .yard
                .yard()
                .custody_due(service.exchange.car, service.exchange.lineage)
                .is_some()
        );
        assert_eq!(invoices, 12);
        let [first, last] = statement.periods.as_slice() else {
            panic!("need two closes")
        };
        assert!(!first.open_items.is_empty());
        assert!(!last.settlements.is_empty());
        assert_ne!(first.closing_cash_cents, last.closing_cash_cents);
        eprintln!(
            "one sealed Shortline day linked quote, supply, dispatch, protected work, local exchange and settlement"
        );
    });
}

#[test]
fn customer_earnings_partner_charges_and_cash_close_separately() {
    use frr_ledger::Settlement;
    for seed in [0, 42, 103] {
        inspect_tour(seed, |t, s, answer| {
            let plan = desk::Manifest::plan(t, s, answer.operating.resources).unwrap();
            let service = plan.operate(s, answer, s.classified(t).unwrap()).unwrap();
            let (n, statement) = plan.close(s, answer, &service).unwrap();
            assert_eq!(n, 12);
            assert_eq!(statement.basis, "management");
            assert_eq!(statement.currency, "USD");
            assert_eq!(statement.authority, "non_authoritative");
            let [earned, paid] = statement.periods.as_slice() else {
                panic!("expected two closes")
            };
            assert!(earned.scheduled_close && paid.scheduled_close);
            assert_eq!([earned.through_ms, paid.through_ms], s.settlement.closes_ms);
            assert!(earned.settlements.is_empty());
            assert_eq!(earned.opening_cash_cents, 25_000_000);
            assert_eq!(earned.closing_cash_cents, earned.opening_cash_cents);
            assert_eq!(earned.open_items.len(), 18);
            let freight = earned
                .open_items
                .iter()
                .filter(|i| i.family == "linehaul")
                .collect::<Vec<_>>();
            assert_eq!(freight.len(), 12);
            assert_eq!(
                freight.iter().map(|r| r.recognized_cents).sum::<i64>(),
                1_380_000
            );
            for work in &service.deliveries.trips {
                let (at, call) = service.yard.placement(work).unwrap();
                let b = plan.bookings.iter().find(|b| b.car == call.car).unwrap();
                let item = freight
                    .iter()
                    .find(|item| item.party == format!("shipper:{}", b.accepted.shipper.get()))
                    .unwrap();
                assert_eq!(item.recognized_at_ms, at.t.get());
                assert_eq!(
                    u64::try_from(item.recognized_cents),
                    Ok(b.record.quote.per_car_cents)
                );
            }
            let partner = earned
                .open_items
                .iter()
                .find(|i| i.family == "interchange")
                .unwrap();
            assert_eq!(
                (partner.recognized_cents, partner.recognized_at_ms),
                (-7500, service.exchange.confirmed.t.get())
            );
            assert_eq!(paid.opening_cash_cents, earned.closing_cash_cents);
            assert_eq!(
                (
                    paid.receipts_cents,
                    paid.payments_cents,
                    paid.closing_cash_cents
                ),
                (100_000, 5000, 25_095_000)
            );
            assert_eq!(paid.settlements.len(), 4);
            assert!(matches!(
                &paid.settlements[0],
                Settlement::CashMoved {
                    at_ms: 72_000_000,
                    cents: 100_000,
                    ..
                }
            ));
            assert!(matches!(
                &paid.settlements[1],
                Settlement::CashMoved {
                    at_ms: 75_600_000,
                    cents: -5000,
                    ..
                }
            ));
            assert!(paid.settlements[2..].iter().all(|v| matches!(
                v,
                Settlement::CashApplied {
                    at_ms: 79_200_000,
                    ..
                }
            )));
            let mut wages = 0;
            for (a, b) in earned.open_items.iter().zip(&paid.open_items) {
                assert_eq!(a.leg, b.leg);
                assert_eq!(a.closing_cents, b.opening_cents);
                assert_eq!(b.closing_cents, b.opening_cents - b.cash_applied_cents);
                assert_eq!((b.recognized_cents, b.written_off_cents), (0, 0));
                match b.family.as_str() {
                    "crew" => {
                        assert!(b.closing_cents < 0);
                        wages -= b.closing_cents;
                    }
                    "interchange" => assert_eq!(b.closing_cents, -2500),
                    "linehaul" if b.party == "shipper:101" => assert_eq!(b.closing_cents, 20_000),
                    "linehaul" => assert_eq!(b.closing_cents, b.opening_cents),
                    _ => panic!("unregistered item {b:?}"),
                }
            }
            assert_eq!(
                wages,
                service
                    .labour
                    .pricing
                    .charges
                    .iter()
                    .map(|c| c.cents)
                    .sum::<i64>()
            );
            assert!(wages > 0 && paid.unapplied.is_empty());
            assert_eq!(
                (n, statement),
                plan.close(s, answer, &service).unwrap(),
                "reprojection changed cash"
            );
            eprintln!(
                "seed {seed}: 12 deliveries earned 1380000 cents. Receipt 100000 and payment 5000 left 2500 owed to partner and {wages} wages open."
            );
        });
    }
}

#[test]
fn close_refuses_foreign_evidence_missed_connections_and_missing_cash() {
    use frr_gen::world::InitialCashState;
    inspect_tour(42, |t, s, answer| {
        let mut plan = desk::Manifest::plan(t, s, answer.operating.resources).unwrap();
        let mut service = plan.operate(s, answer, s.classified(t).unwrap()).unwrap();
        let previous = plan.close(s, answer, &service).unwrap();
        let last = service.deliveries.trips.pop().unwrap();
        assert!(plan.close(s, answer, &service).is_err());
        service.deliveries.trips.push(last);
        let placement = service.deliveries.trips[1].actions[0];
        service.deliveries.trips[1].actions[0] = service.deliveries.trips[0].actions[0];
        assert!(plan.close(s, answer, &service).is_err());
        service.deliveries.trips[1].actions[0] = placement;
        let key = service.exchange.confirmed;
        service.exchange.confirmed = service.exchange.delivered;
        assert!(plan.close(s, answer, &service).is_err());
        service.exchange.confirmed = key;
        let empty = InitialCashState {
            opening_cash: Vec::new(),
        };
        let absent = AnswerKey {
            initial_cash: &empty,
            ..*answer
        };
        assert!(plan.close(s, &absent, &service).is_err());
        let car = plan.bookings[0].car;
        let trip = plan.trips.plans.remove(&car).unwrap();
        assert!(plan.close(s, answer, &service).is_err());
        plan.trips.plans.insert(car, trip);
        let original = plan.bookings[0].kg;
        plan.bookings[0].kg += 1;
        assert!(plan.close(s, answer, &service).is_err());
        plan.bookings[0].kg = original;
        assert_eq!(plan.close(s, answer, &service).unwrap(), previous);
        eprintln!(
            "Missing spot, duplicate, premature custody, absent cash, missing path and substituted load all refused. Original replay unchanged."
        );
    });
}

#[test]
fn released_tour_pays_only_witnessed_switching_and_reserves_securement() {
    inspect_tour(42, |t, s, answer| {
        let mut plan = desk::Manifest::plan(t, s, answer.operating.resources).unwrap();
        let service = plan.operate(s, answer, s.classified(t).unwrap()).unwrap();
        let expected = service
            .deliveries
            .trips
            .iter()
            .chain([&service.exchange.pickup])
            .map(|work| work.returned.t.get().abs_diff(work.departed.t.get()))
            .sum::<u64>();
        let rows = &service.labour.pricing.charges;
        let duration = |kind: &str| {
            rows.iter()
                .find(|c| c.kind == format!("activity:{kind}"))
                .unwrap()
                .quantity_ms
        };
        assert_eq!(duration("switching"), expected);
        assert_eq!(duration("securement"), 600_000);
        assert_eq!(duration("handover"), 150_000);
        assert!(duration("standby") > 0);
        assert_eq!(
            duration("operating"),
            t.services
                .iter()
                .map(|row| row
                    .value
                    .window
                    .end
                    .get()
                    .abs_diff(row.value.window.start.get()))
                .sum::<u64>()
        );
        assert_eq!(
            rows.iter().map(|c| c.quantity_ms).sum::<u64>(),
            service.labour.tour_ms
        );
        let release = service.exchange.confirmed.t.get() + 600_000;
        assert!(rows.iter().all(|c| c.earned_at == Tick::new(release)));
        plan.crew.regime.max_tour_duty_ms = service.labour.tour_ms;
        let mut y = s.classified(t).unwrap();
        let run = y.deliver().unwrap();
        let last = run.trips.last().unwrap();
        let mut order = y.exchange_order(last, t).unwrap();
        order.confirmed = Tick::new(order.confirmed.get() + 1);
        let late = y.exchange(answer, last, order).unwrap();
        let replay = |crew: &duty::Roster| local::tour(crew, s, &plan.job, &run, &late);
        assert!(replay(&plan.crew).err().unwrap().contains("LimitExceeded"));
        plan.crew.regime.max_tour_duty_ms += 1;
        let delayed = replay(&plan.crew).unwrap();
        assert_eq!(delayed.tour_ms, service.labour.tour_ms + 1);
        assert!(
            delayed
                .pricing
                .charges
                .iter()
                .all(|r| r.earned_at == Tick::new(release + 1))
        );
        eprintln!(
            "Observed {expected} switching ms across twelve spots and one pull. Late confirmation did not shorten securement."
        );
    });
}

#[test]
fn dated_classification_and_assembly_check() {
    generated(|t, s, _| {
        let usage = blocking(t, s, &s.blocks).unwrap();
        assert_eq!(usage.peak_length.len(), 4);
        for b in &s.blocks {
            for slot in [&b.classify, &b.assemble] {
                assert_eq!(usage.peak_length[&slot.track], Mm::new(108_000));
            }
        }
        assert!(
            blocking(t, s, &s.blocks[..1])
                .unwrap_err()
                .contains("cover")
        );
        let mut trial: Vec<_> = s
            .blocks
            .iter()
            .map(|b| BlockWindow {
                cars: b.cars.clone(),
                length_mm: b.length_mm,
                classify: b.classify.clone(),
                assemble: b.assemble.clone(),
            })
            .collect();
        trial[1].classify.track = trial[0].classify.track;
        assert!(
            blocking(t, s, &trial)
                .unwrap_err()
                .contains("IncompatibleCuts")
        );
        eprintln!(
            "D5 measured four track occupancies. Missing cars and an overlapping bowl booking were rejected."
        );
    });
}

#[test]
fn runaround_cost_reaches_hos_and_paymaster() {
    use frr_gen::generated::shortline::local::Approach::{LongRunaround, Reverse, SplitAndDouble};
    generated(|t, s, resources| {
        let roster = duty::roster(t, s, resources).unwrap();
        let mut direct_limit = 0;
        for (approach, moves, ms, cents) in [
            (Reverse, 8, 115_000, 115),
            (LongRunaround, 10, 135_000, 135),
            (SplitAndDouble, 14, 190_000, 190),
        ] {
            let mut yard = s.classified(t).unwrap();
            let request = yard.c4_request(approach).unwrap();
            let work = yard.execute(&request).unwrap();
            let during =
                local::switching(&roster, s, &work, Tick::new(work.returned.t.get() - 1)).unwrap();
            assert_eq!(during.pricing.pending.len(), 1);
            assert!(during.pricing.charges.is_empty());
            let labour = local::switching(&roster, s, &work, work.returned.t).unwrap();
            assert_eq!((labour.moves, labour.tour_ms), (moves, ms));
            assert!(labour.pricing.pending.is_empty() && labour.pricing.gaps.is_empty());
            let charges = labour
                .pricing
                .charges
                .iter()
                .filter(|c| c.kind == "activity:switching")
                .collect::<Vec<_>>();
            assert_eq!(charges.len(), 1);
            let row = charges[0];
            assert_eq!(row.quantity_ms, ms);
            assert_eq!(row.cents, cents);
            assert_eq!(row.earned_at, work.returned.t);
            assert_eq!(row.earned_by.phase, frr_core::key::Phase::Crew);
            assert_eq!(row.duty.employee, roster.local.employee);
            assert_eq!(row.duty.train, s.lead.train);
            if approach == Reverse {
                direct_limit = ms;
            }
            let mut tight = duty::roster(t, s, resources).unwrap();
            tight.regime.max_tour_duty_ms = direct_limit;
            let constrained = local::switching(&tight, s, &work, work.returned.t);
            if approach == Reverse {
                assert!(constrained.is_ok());
            } else {
                assert!(constrained.err().unwrap().contains("LimitExceeded"));
            }
            eprintln!(
                "{approach:?} {moves} moves, {ms} ms on duty, {cents} cents at release, no premature charge"
            );
        }
    });
}

#[test]
fn duty_history_declared_synthetic() {
    generated(|t, s, resources| {
        let mut crew = duty::roster(t, s, resources).unwrap();
        assert!(!t.employees.is_empty());
        assert_eq!(crew.openings.len(), t.employees.len());
        let scenario = ScenarioVariantRef(resources);
        for (row, history) in s.crew.iter().zip(&crew.openings) {
            let (mut start, evidence) =
                duty::declare(row, t.legs[0].spec().operating_carrier, scenario).unwrap();
            assert_eq!(history, &evidence);
            assert_eq!(start.employee, row.key);
            assert_eq!(start.through, Tick::ZERO);
            assert_eq!(start.bounds, [(ClauseId(1), Tick::ZERO)]);
            assert!(
                matches!(history, DutyHistory::DeclaredSynthetic { state, scenario: v }
                if *v == scenario && *state == start.reference(scenario).unwrap())
            );
            let missing = DutyHistory::missing(vec![ClauseId(1)], None).unwrap();
            assert!(duty::history(&start, &missing, &crew.regime).is_err());
            start.bounds[0].1 = Tick::new(1);
            assert!(duty::history(&start, history, &crew.regime).is_err());
        }
        assert_eq!(
            crew.local.basis,
            HistoryBasis::DeclaredRested {
                scenario: resources
            }
        );
        assert_eq!(crew.local.through, t.schedules[0].value.ready);
        let mut job = duty::proposal(t, s).unwrap();
        let projection = crew.project(&job).unwrap();
        let release = job.suffix.last().unwrap().to;
        let elapsed = release.get().abs_diff(crew.local.through.get());
        assert_eq!(projection.tour_duty_ms, elapsed);
        assert_eq!(
            job.suffix
                .iter()
                .filter(|r| r.activity == ActivityKind::Operating)
                .count(),
            t.services.len()
        );
        assert_eq!(
            job.suffix
                .iter()
                .filter(|r| r.activity == ActivityKind::YardOrLocalWork)
                .count(),
            t.services.len() - 1
        );
        assert!(projection.final_release >= release);
        crew.regime.max_tour_duty_ms = elapsed;
        assert_eq!(crew.project(&job).unwrap().final_release, release);
        crew.regime.max_tour_duty_ms -= 1;
        assert!(matches!(
            crew.project(&job),
            Err(DutyFault::LimitExceeded {
                clause: Clause::TourDuty,
                ..
            })
        ));
        assert_eq!(job.suffix.pop().unwrap().activity, ActivityKind::Securement);
        assert_eq!(crew.project(&job), Err(DutyFault::MissingSecurement));
        eprintln!(
            "Declared employee histories matched. Checked all service and local intervals plus securement, {elapsed} ms, including a 1 ms overrun."
        );
    });
}

#[test]
fn cited_rates_use_econ_and_require_delivery_of_notice() {
    generated(|t, s, _| {
        let terms = commerce::Book::load(s).unwrap();
        let offers = terms.offers(t).unwrap();
        assert_eq!(offers.len(), 12);
        for [mut tariff, contract] in offers {
            assert_eq!(price_episode(&tariff, None).total_cents, Some(120_000));
            assert_eq!(price_episode(&contract, None).total_cents, Some(110_000));
            let placed = 5_000;
            let hour = 3_600_000;
            let price = |card: &RateCard, hours: i64| {
                price_episode(card, Some((placed, placed + hours * hour)))
            };
            let absent = price(&tariff, 72);
            assert_eq!(absent.total_cents, None);
            assert_eq!(absent.gaps[0].reason, GapReason::MissingPriorNotice);
            tariff.demurrage.as_mut().unwrap().notice_ms = Some(placed - 1);
            assert_eq!(price(&tariff, 48).total_cents, Some(120_000));
            assert_eq!(price(&tariff, 49).total_cents, Some(125_000));
            assert_eq!(price(&tariff, 144).total_cents, Some(140_000));
            assert_eq!(price(&tariff, 145).total_cents, Some(150_000));
        }
        eprintln!(
            "Checked both offers on each car and D7 actual prior notice, free time, first and later detention tiers."
        );
    });
}
