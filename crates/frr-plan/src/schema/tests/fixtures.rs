#![cfg(test)]

//! Synthetic authored plans and a finite table of paired replay observations.
//! No simulation, production checker or calibration claim is implied.
use super::*;
use frr_core::{
    key::SegId,
    service::{AssignmentId, AssignmentRef, ServiceDays},
};
use frr_crew::hos::CrewDistrictId;
use std::collections::BTreeMap;

pub(super) fn weekly(ms: u32) -> WeekTime {
    WeekTime::new(ms).unwrap()
}

pub(super) fn body(activation: ActivationPolicy) -> OperatingPlanBody {
    let symbol = ServiceSymbol::new(38);
    let block = BlockId::new_checked(7);
    let home = YardId::new_checked(2);
    let away = YardId::new_checked(3);
    let origin = NodeRef::Yard(home);
    let destination = NodeRef::Yard(away);
    let pickup = StopPlan::new(
        origin,
        None,
        weekly(3600000),
        vec![StopWork::PickUp(block)],
        vec![(block, weekly(3000000))],
    )
    .unwrap();
    let finish = StopPlan::new(
        destination,
        Some(weekly(7200000)),
        weekly(8100000),
        vec![StopWork::SetOut(block)],
        vec![],
    )
    .unwrap();
    OperatingPlanBody {
        id: PlanId::new(10),
        version: 2,
        valid: (Tick::new(0), Tick::new(604800000)),
        world: Digest::hash(b"division at cut 10"),
        expected_incumbent: PlanVersionRef {
            plan: PlanId::new(9),
            version: 5,
            digest: Digest::hash(b"prior schedule"),
        },
        activation,
        services: vec![TrainService {
            symbol,
            kind: ServiceKind::Scheduled,
            days: 5,
            route: vec![SegId::new_checked(1)],
            stops: vec![pickup, finish],
            max_length_mm: 1000000,
            max_gross_kg: 4000000,
            min_hp_per_ton_milli: 750,
            blocks: vec![BlockStanding {
                block,
                position: 1,
                picked_up: origin,
                set_out: destination,
            }],
            crew_districts: vec![CrewDistrictId(9)],
        }],
        blocking: BlockingPlan {
            blocks: vec![Block {
                id: block,
                origin: home,
                to: BlockDest::Yard(away),
                min_cars: 4,
            }],
            rules: vec![BlockingRule {
                at: home,
                block,
                traffic: TrafficSelector {
                    destinations: vec![destination],
                    car_types: vec![22],
                    commodity_groups: vec![10],
                },
            }],
            carried_by: vec![(block, symbol)],
        },
        standards: vec![ConnectionStandard {
            yard: home,
            inbound: ServiceSelector::Any,
            outbound: ServiceSelector::Symbol(symbol),
            min_ms: Tick::new(900000),
            basis: StandardBasis::Declared {
                why: "yard dwell".into(),
            },
        }],
        locals: vec![LocalService {
            symbol: ServiceSymbol::new(4),
            home,
            days: ServiceDays::new(5).unwrap(),
            on_duty: weekly(7000000),
            stops: vec![],
            max_cars: 15,
            assignment: AssignmentRef {
                id: AssignmentId::new(11),
                version: 2,
            },
        }],
        power: PowerPlan {
            cycles: vec![LocoCycle {
                consist: ConsistType {
                    mix: smallvec::smallvec![(8, 2)],
                    dp: true,
                },
                legs: vec![(symbol, DayIndex(0))],
                sets: 1,
            }],
            fueling: vec![FuelStop {
                service: symbol,
                at: FuelPadId(1),
                min_ml_after: 1_100_000,
            }],
            shop: vec![ShopWindow {
                shop: destination,
                from: weekly(9000000),
                to: weekly(9900000),
                sets: 1,
            }],
        },
        crew: Some(CrewPlanRef(Digest::hash(b"duty assignment"))),
        empty: EmptyDistributionPolicy {
            pools: vec![PoolRule {
                owner: OwnerClass::Pool,
                car_types: vec![22],
                may_serve: vec![ShipperSiteId::new_checked(3)],
                return_to: Some(origin),
                conditioning: vec![ResourceRef::Track(TrackId::new_checked(1))],
            }],
            horizon_days: 3,
            bucket_ms: Tick::new(3_600_000),
        },
    }
}

pub(super) fn issued(body: OperatingPlanBody) -> OperatingPlan {
    let plan = body.digest();
    let check = CheckReceipt {
        checker: CheckerVersion {
            code_rev: Digest::hash(b"fixture"),
            registry: Digest::hash(b"registry"),
        },
        plan,
        world: body.world,
        input: CheckInputDigest(Digest::hash(b"fixture inputs")),
        expected_incumbent: body.expected_incumbent,
        activation: match body.activation {
            ActivationPolicy::AtTick(at) => at,
            _ => Tick::new(10),
        },
        view: CheckViewRef(Digest::hash(b"synthetic view")),
        passed: true,
        violations: vec![],
    };
    OperatingPlan {
        body,
        certificate: PlanCertificate {
            plan,
            objective: Some(9500),
            bound: Some(CertifiedBound {
                value: 9000,
                kind: BoundKind::MilpBranchBound,
                witness: Digest::hash(b"fixture bound"),
                model: Digest::hash(b"fixture model"),
                scope: BoundScope::FullModel,
                direction: BoundDir::Lower,
                tolerance: NumTol { abs: 1, rel_ppm: 5 },
            }),
            gap_ppm: None,
            check,
            execution: None,
            calibration: CalibrationStatus::Unearned,
            colour: EvidenceColour::Unrated,
        },
    }
}

pub(super) fn request() -> ReplayRequest {
    let incumbent = issued(body(ActivationPolicy::AtTick(Tick::new(10))));
    let mut revision = incumbent.body.clone();
    revision.version += 1;
    revision.expected_incumbent = incumbent.body.reference();
    revision.services[0].max_length_mm += 100000;
    ReplayRequest {
        world: incumbent.body.world,
        incumbent,
        candidates: vec![issued(revision)],
        worlds: 8,
        crn: StreamNamespace(7),
        horizon: (Tick::new(10), Tick::new(1000)),
        kpis: vec![PlanKpi::ConnectionsMade],
        budget: EventBudget {
            max_events: 28,
            max_tick: Some(Tick::new(1000)),
        },
    }
}

struct ReplayRow {
    /// Total events (including the incumbent) and last event tick in each world.
    work: Vec<(u64, Tick)>,
    receipt: ReplayReceipt,
}

#[derive(Default)]
pub(super) struct TestReplayOracle {
    rows: BTreeMap<Digest, ReplayRow>,
}

impl TestReplayOracle {
    pub(super) fn fixtures() -> Self {
        let mut rows = BTreeMap::new();
        let ci = IntervalMilli {
            lo: -25,
            hi: 275,
            level_milli: 950,
        };
        for (events, last_tick) in [(28, 1000), (12, 1000), (28, 500), (0, 1000)] {
            let mut fixture = request();
            fixture.budget.max_events = events;
            fixture.budget.max_tick = Some(Tick::new(last_tick));
            let receipt = ReplayReceipt {
                request: fixture.digest(),
                incumbent: fixture.incumbent.body.reference(),
                per_candidate: vec![(
                    fixture.candidates[0].body.reference(),
                    vec![(
                        PlanKpi::ConnectionsMade,
                        PairedEstimate {
                            mean_milli: 125,
                            ci,
                            worlds: 8,
                        },
                    )],
                    ExecutionGap {
                        worlds: 8,
                        connection_rate_planned_milli: 1000,
                        connection_rate_realized_milli: 875,
                        trip_plan_compliance_milli: 750,
                        on_time_starts_milli: 875,
                        ci,
                    },
                )],
                determinism: Determinism::D0,
                trace: Digest::hash(b"synthetic paired trace"),
            };
            // Cumulative charges 2, 5, 10, 13, 17, 22, 26, 28.
            let work = [
                (2, 200),
                (3, 400),
                (5, 410),
                (3, 510),
                (4, 790),
                (5, 810),
                (4, 950),
                (2, 980),
            ]
            .map(|(events, t)| (events, Tick::new(t)))
            .to_vec();
            rows.insert(receipt.request, ReplayRow { work, receipt });
        }
        Self { rows }
    }
}

impl ReplayOracle for TestReplayOracle {
    fn replay(&self, request: &ReplayRequest) -> Result<ReplayReceipt, ReplayRefusal> {
        request.validate_bindings()?;
        let row = self
            .rows
            .get(&request.digest())
            .expect("test must provide the complete comparison");
        assert_eq!(row.work.len(), request.worlds as usize);
        let mut remaining = request.budget.max_events;
        for (i, &(events, last)) in row.work.iter().enumerate() {
            if events > remaining || request.budget.max_tick.is_some_and(|until| last > until) {
                return Err(ReplayRefusal::BudgetExhausted {
                    completed_worlds: i as u32,
                });
            }
            remaining -= events;
        }
        Ok(row.receipt.clone())
    }
}
