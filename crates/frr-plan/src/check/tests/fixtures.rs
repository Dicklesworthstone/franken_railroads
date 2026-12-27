#![cfg(test)]
use super::*;
use frr_core::{
    key::{EntityKindRegistry, SegId},
    money::Currency,
    rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId},
    service::{AssignmentId, AssignmentRef, ServiceDays},
};

pub(super) fn entity(kind: u8, serial: u64) -> EntityKey {
    use std::sync::OnceLock;
    static KINDS: OnceLock<EntityKindRegistry> = OnceLock::new();
    let kinds = KINDS.get_or_init(|| EntityKindRegistry::built_in().unwrap());
    EntityKey::new_checked(kinds.kind(kind).unwrap(), serial).unwrap()
}

pub(super) fn week(t: u32) -> WeekTime {
    WeekTime::new(t).unwrap()
}

pub(super) fn span(a: i64, b: i64) -> TickInterval {
    TickInterval::new(Tick::new(a), Tick::new(b)).unwrap()
}

pub(super) fn flow() -> FlowSubmission {
    let arc = |from, to, unit_cost| FlowArc {
        from,
        to,
        capacity: 3,
        unit_cost,
    };
    let network = FlowModel {
        context: Digest::hash(b"four node time expansion"),
        unit: FlowUnit::Cars,
        currency: Currency::Usd,
        demands: vec![-3, 0, 0, 3],
        arcs: vec![arc(0, 1, 2), arc(1, 3, 2), arc(0, 2, 3), arc(2, 3, 4)],
    };
    FlowSubmission {
        submitted_model: network.digest(),
        network,
        solver_status: "feasible".into(),
        flows: vec![3, 3, 0, 0],
        objective: 12,
        potentials: None,
    }
}

pub(super) fn local() -> LocalService {
    let knots = vec![500_i64; QUANTILE_KNOTS].into_boxed_slice();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let hash = IntQuantileTable::content_digest(&knots, law).unwrap();
    LocalService {
        symbol: ServiceSymbol::new(3),
        home: YardId::new(1),
        days: ServiceDays::new(5).unwrap(),
        on_duty: week(1),
        stops: vec![IndustryStop {
            customer: ShipperSiteId::new_checked(90),
            tracks: vec![TrackId::new_checked(9)],
            capacity_mm: 240_000,
            window: (week(1_000), week(3_000)),
            switch_time: IntQuantileTable::new(knots, law, hash).unwrap(),
        }],
        max_cars: 8,
        assignment: AssignmentRef {
            id: AssignmentId::new(4),
            version: 1,
        },
    }
}

pub(super) fn sample() -> (OperatingPlanBody, CheckInput) {
    let home = YardId::new(1);
    let away = YardId::new(2);
    let symbol = ServiceSymbol::new(8);
    let seg = SegId::new_checked;
    let world = Digest::hash(b"synthetic plan day");
    let incumbent = PlanVersionRef {
        plan: PlanId::new(3),
        version: 2,
        digest: Digest::hash(b"previous"),
    };
    let activation = Tick::new(200);
    let service = TrainService {
        symbol,
        kind: ServiceKind::Scheduled,
        days: 1,
        route: vec![seg(1), seg(2)],
        stops: vec![
            StopPlan::new(NodeRef::Yard(home), None, week(1000), vec![], vec![]).unwrap(),
            StopPlan::new(
                NodeRef::Yard(away),
                Some(week(4000)),
                week(5000),
                vec![],
                vec![],
            )
            .unwrap(),
        ],
        max_length_mm: 2_000_000,
        max_gross_kg: 2_000_000,
        min_hp_per_ton_milli: 800,
        blocks: vec![],
        crew_districts: vec![],
    };
    let body = OperatingPlanBody {
        id: incumbent.plan,
        version: 3,
        valid: (Tick::ZERO, Tick::new(86_400_000)),
        expected_incumbent: incumbent,
        world,
        activation: ActivationPolicy::AtTick(activation),
        services: vec![service],
        blocking: BlockingPlan {
            blocks: vec![],
            rules: vec![],
            carried_by: vec![],
        },
        standards: vec![],
        locals: vec![],
        power: PowerPlan {
            cycles: vec![LocoCycle {
                consist: ConsistType {
                    mix: smallvec::smallvec![(4, 1)],
                    dp: true,
                },
                legs: vec![(symbol, DayIndex(0))],
                sets: 1,
            }],
            fueling: vec![FuelStop {
                service: symbol,
                at: FuelPadId(7),
                min_ml_after: 1_000,
            }],
            shop: vec![],
        },
        crew: None,
        empty: EmptyDistributionPolicy {
            pools: vec![],
            horizon_days: 1,
            bucket_ms: Tick::new(1_000),
        },
    };
    let clearance = |index, role, clear_mm| Clearance {
        resource: entity(10, index),
        track: TrackId::new_checked(u32::try_from(index).unwrap()),
        role,
        clear_mm,
    };
    let engine = entity(7, 10);
    let mut consist = vec![Vehicle {
        key: engine,
        position: Position::Locomotive { class: 4 },
        length_mm: 20_000,
        gross_kg: 170_000,
    }];
    consist.extend((1..=8).map(|n| Vehicle {
        key: entity(3, n),
        position: Position::Ordinary,
        length_mm: 18_000,
        gross_kg: 110_000,
    }));
    let route = |n, pad_after| RouteSegment {
        segment: seg(n),
        length_mm: 45_000_000,
        classes: vec![4],
        distributed_power: true,
        pad_after,
    };
    let input = CheckInput {
        world,
        incumbent,
        frontier: Tick::new(100),
        view: View::Truth,
        checkpoint: Digest::hash(b"disclosed cut"),
        activation,
        activation_policy: body.activation,
        services: vec![ServiceFacts {
            symbol,
            train: entity(2, 1),
            consist,
            clearances: vec![
                clearance(1, TrackUse::Departure(home), 2_100_000),
                clearance(2, TrackUse::Meet, 2_000_000),
                clearance(3, TrackUse::Receiving(away), 2_100_000),
            ],
            route: vec![route(1, Some(FuelPadId(7))), route(2, None)],
            authorized: vec![seg(1), seg(2)],
            covered_districts: vec![],
            duties: vec![Duty {
                locomotive: engine,
                day: DayIndex(0),
                window: span(1_000, 5_000),
                fuel_range_mm: 50_000_000,
                inspection_due: Tick::new(5_000),
                shop: vec![span(5_000, 6_000)],
            }],
        }],
        commitments: vec![],
        shop_bookings: vec![],
        handoffs: vec![],
        suitability: vec![],
        assignments: vec![],
        traffic: vec![],
        active_trips: vec![],
        flows: vec![],
        claims: vec![],
        supply: vec![],
    };
    (body, input)
}

pub(super) fn with_blocks() -> (OperatingPlanBody, CheckInput) {
    let (mut body, mut input) = sample();
    let origin = YardId::new(1);
    let away = YardId::new(2);
    let destination = NodeRef::Yard(away);
    for position in [1_u8, 2] {
        let block = BlockId::new_checked(u32::from(position));
        let s = &mut body.services[0];
        s.stops[0].work.push(StopWork::PickUp(block));
        s.stops[0].boarding_cutoffs.push((block, week(900)));
        s.stops[1].work.push(StopWork::SetOut(block));
        s.blocks.push(BlockStanding {
            block,
            position,
            picked_up: NodeRef::Yard(origin),
            set_out: destination,
        });
        body.blocking.blocks.push(Block {
            id: block,
            origin,
            to: BlockDest::Yard(away),
            min_cars: 1,
        });
        body.blocking.carried_by.push((block, s.symbol));
        body.blocking.rules.push(BlockingRule {
            at: origin,
            block,
            traffic: TrafficSelector {
                destinations: vec![destination],
                car_types: vec![22],
                commodity_groups: vec![10],
            },
        });
    }
    input.traffic.push(Traffic {
        car: entity(3, 1),
        car_type: 22,
        commodity: 10,
        destination,
        path: vec![origin],
    });
    (body, input)
}
