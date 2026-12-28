#![cfg(test)]
use super::{entity, local, sample, span, week};
use crate::{
    check::{
        connections::{Boarding, RunCalendar, SameTickOrder},
        dated::{
            CalendarPin, DatedGraph, DatedInput, GraphFault, LocalVisit, Offer, Retained, Section,
            expand_runs,
            rights::{RightsCut, RunRights},
        },
        itinerary::{
            CarryDisposition, Handoff, LegWitness, LocalCompletion, ReleasedCar, Transfer,
        },
    },
    schema::*,
};
use frr_claim::FixtureEvidence;
use frr_core::{
    Digest,
    ids::{AnchorRef, EvidenceCutId},
    key::{EventKey, InterchangeId, Phase, RailroadId, SegId, ShipmentId},
    quantity::DurationMs,
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, TickInterval, UtcMillis, ZoneRules, ZoneRulesId, ZoneTransition,
    },
};
use std::collections::BTreeMap;

pub(super) const MIN: i64 = 60_000;
pub(super) const DAY: i64 = 1_440 * MIN;
pub(super) fn at(m: i64) -> Tick {
    Tick::new(m * MIN)
}
pub(super) fn label(m: i64) -> WeekTime {
    week(u32::try_from(m * MIN).unwrap())
}
pub(super) fn rail(n: u32) -> RailroadId {
    RailroadId::new_checked(n)
}
pub(super) fn block(i: u32) -> BlockId {
    BlockId::new_checked(i + 1)
}
pub(super) fn yard(n: u32) -> YardId {
    YardId::new(n + 1)
}
pub(super) fn cut(n: u8) -> EvidenceCutId {
    EvidenceCutId::from_digest(Digest::hash(&[n]))
}
pub(super) fn run(body: &OperatingPlanBody, i: usize) -> ServiceRun {
    ServiceRun {
        plan: body.id,
        version: body.version,
        service: body.services[i].symbol,
        date: ServiceDate::new(0),
        section: 0,
    }
}

pub(super) struct Clock {
    rules: PinnedZoneRules,
    calendar: OperatingCalendar,
    pub epoch: ScenarioEpoch,
}
impl Clock {
    pub fn new(fall: bool) -> Self {
        let id = ZoneRulesId::new("Fixture/Division").unwrap();
        let transitions = if fall {
            vec![ZoneTransition {
                at: UtcMillis::new(10 * DAY + 120 * MIN),
                seconds_east: -3600,
            }]
        } else {
            vec![]
        };
        let zone = ZoneRules::new(
            id.clone(),
            UtcMillis::new(-15 * DAY),
            UtcMillis::new(35 * DAY),
            0,
            transitions,
        )
        .unwrap();
        let rules = PinnedZoneRules::new(Digest::hash(b"dated freight"), vec![zone]).unwrap();
        let calendar = OperatingCalendar::new(
            id,
            rules.revision(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        let epoch = ScenarioEpoch::new(UtcMillis::new(4 * DAY), calendar.digest());
        Self {
            rules,
            calendar,
            epoch,
        }
    }

    pub fn pin(&self, rule: AmbiguityRule) -> CalendarPin<'_> {
        CalendarPin {
            calendar: RunCalendar {
                service_date_origin: CivilDate::from_unix_day(4).unwrap(),
                epoch: self.epoch,
                rules: &self.rules,
                calendar: &self.calendar,
            },
            default_rule: rule,
            sections: &[],
            changes: &[],
        }
    }
}

pub(super) fn body(n: u32) -> OperatingPlanBody {
    let (mut b, _) = sample();
    let prototype = b.services.pop().unwrap();
    b.power.cycles.clear();
    b.power.fueling.clear();
    for i in 0..n {
        let mut service = prototype.clone();
        service.symbol = ServiceSymbol::new(i + 11);
        let id = block(i);
        let start = NodeRef::Yard(yard(i));
        let end = NodeRef::Yard(yard(i + 1));
        let (dep, arr, cutoff) = if n <= 2 {
            if i == 0 {
                (480, 585, 470)
            } else {
                (600, 660, 590)
            }
        } else {
            let d = i64::from(i) * 5_000;
            (d + 1_000, d + 4_500, d + 900)
        };
        let authored = |v| {
            if n <= 2 {
                label(v)
            } else {
                week(u32::try_from(v).unwrap())
            }
        };
        service.route = vec![SegId::new_checked(i + 1)];
        service.stops = vec![
            StopPlan::new(
                start,
                None,
                authored(dep),
                vec![StopWork::PickUp(id)],
                vec![(id, authored(cutoff))],
            )
            .unwrap(),
            StopPlan::new(
                end,
                Some(authored(arr)),
                authored(arr),
                vec![StopWork::SetOut(id)],
                vec![],
            )
            .unwrap(),
        ];
        service.blocks.push(BlockStanding {
            block: id,
            position: 1,
            picked_up: start,
            set_out: end,
        });
        b.blocking.blocks.push(Block {
            id,
            origin: yard(i),
            to: BlockDest::Yard(yard(i + 1)),
            min_cars: 1,
        });
        b.blocking.carried_by.push((id, service.symbol));
        b.services.push(service);
        if i > 0 {
            b.standards.push(ConnectionStandard {
                yard: yard(i),
                inbound: ServiceSelector::Any,
                outbound: ServiceSelector::Any,
                min_ms: if n <= 2 { at(15) } else { Tick::new(100) },
                basis: StandardBasis::Declared {
                    why: "terminal preparation".into(),
                },
            });
        }
    }
    b
}

pub(super) fn horizon() -> TickInterval {
    span(0, DAY)
}

pub(super) struct Route {
    pub clock: Clock,
    pub body: OperatingPlanBody,
    pub cut: EvidenceCutId,
    pub release: ReleasedCar,
    pub rights: Vec<RunRights>,
    pub transfers: Vec<Transfer>,
    pub orders: Vec<SameTickOrder>,
    pub trip: TripPlan,
    pub arrivals: Vec<Tick>,
    pub witnesses: Vec<LegWitness>,
    pub sections: Vec<Section>,
    pub local: Option<LocalVisit>,
    pub prior: Option<OperatingPlanBody>,
    pub carry: Option<CarryDisposition>,
    pub ledger: FixtureEvidence,
}

impl Route {
    pub fn new(n: u32) -> Self {
        let b = body(n);
        let clock = Clock::new(false);
        let car = entity(3, 5);
        let release = ReleasedCar {
            car,
            shipment: ShipmentId::new_checked(8),
            origin: yard(0),
            destination: yard(n),
            ready: Tick::ZERO,
            promise: ServicePromiseId(3),
        };
        let mut rights = vec![];
        let mut legs = vec![];
        let mut arrivals = vec![];
        let mut witnesses = vec![];
        let mut transfers = vec![];
        for i in 0..n {
            let k = i as usize;
            let run = run(&b, k);
            let s = &b.services[k];
            let dep = Tick::new(i64::from(s.stops[0].depart.get()));
            let cutoff = Tick::new(i64::from(s.stops[0].boarding_cutoffs[0].1.get()));
            let arrival = if n <= 2 {
                if i == 0 { at(570) } else { at(655) }
            } else {
                Tick::new(dep.get() + 3000)
            };
            let carrier = if i == 1 && n == 2 { rail(2) } else { rail(1) };
            let interchange = InterchangeId::new_checked(90);
            let handoff = (n == 2 && i == 0).then_some(interchange);
            rights.push(super::rights::trace(&clock, &b, k, carrier));
            arrivals.push(arrival);
            legs.push(TripLeg {
                yard: yard(i),
                block: block(i),
                service: s.symbol,
                run_day: DayIndex(0),
                run,
                board_at_stop: 0,
                cutoff,
                planned_depart: dep,
                planned_arrive: arrival,
                handoff,
            });
            witnesses.push(LegWitness {
                movement: k,
                transfer: k.checked_sub(1),
                carry: None,
                same_tick: None,
            });
            if i > 0 {
                transfers.push(Transfer {
                    inbound: k - 1,
                    outbound: k,
                    standard: DurationMs::new(if n == 2 { 900_000 } else { 100 }),
                    handoff: (n == 2).then_some(Handoff {
                        interchange,
                        from: rail(1),
                        to: rail(2),
                        eligible_at: at(570),
                    }),
                });
            }
        }
        let trip = TripPlan {
            car,
            shipment: release.shipment,
            promise: release.promise,
            plan: b.reference(),
            revision: 1,
            built_at: Tick::ZERO,
            planned_delivery: legs.last().map_or(Tick::ZERO, |l| l.planned_arrive),
            legs,
        };
        Self {
            clock,
            body: b,
            cut: cut(1),
            release,
            rights,
            transfers,
            orders: vec![],
            trip,
            arrivals,
            witnesses,
            sections: vec![],
            local: None,
            prior: None,
            carry: None,
            ledger: FixtureEvidence::default(),
        }
    }

    pub fn cut(&self) -> RightsCut<'_> {
        RightsCut {
            cut: self.cut,
            anchor: AnchorRef::from_digest(Digest::hash(b"delivery snapshot")),
            evidence: &self.ledger,
        }
    }

    pub fn graph(&self) -> Result<DatedGraph, GraphFault> {
        let mut pin = self.clock.pin(AmbiguityRule::Refuse);
        pin.sections = &self.sections;
        let schedule = expand_runs(&self.body, horizon(), &pin).unwrap();
        let earlier = self
            .prior
            .as_ref()
            .map(|b| expand_runs(b, horizon(), &pin).unwrap());
        let offers: Vec<_> = self
            .rights
            .iter()
            .enumerate()
            .map(|(i, authority)| {
                let retained = earlier.as_ref().zip(self.carry).filter(|_| i == 0).map(
                    |(schedule, disposition)| Retained {
                        schedule,
                        disposition,
                    },
                );
                Offer {
                    authority,
                    rights: self.cut(),
                    retained,
                    board: 0,
                    set_out: 1,
                    block: block(u32::try_from(i).unwrap()),
                    arrival: self.arrivals[i],
                }
            })
            .collect();
        DatedGraph::build(
            &schedule,
            &DatedInput {
                cut: self.cut,
                anchor: self.cut().anchor,
                release: self.release,
                offers: &offers,
                transfers: &self.transfers,
                ready_orders: &self.orders,
                local: self.local,
            },
        )
    }

    pub fn ordered(&mut self) {
        let leg = &self.trip.legs[1];
        let event = |oseq| EventKey {
            t: leg.cutoff,
            round: 0,
            phase: Phase::Yard,
            target: entity(2, 2),
            origin: entity(1, 1),
            oseq,
        };
        self.orders.push(SameTickOrder {
            car: self.trip.car,
            boarding: Boarding {
                run: leg.run,
                stop: 0,
                block: leg.block,
            },
            ready_event: event(1),
            close_event: event(2),
        });
        self.witnesses[1].same_tick = Some(0);
    }

    pub fn make_local(&mut self) {
        let service = local();
        let symbol = service.symbol;
        let site = service.stops[0].customer;
        self.body.locals.push(service);
        self.trip.plan = self.body.reference();
        self.trip.planned_delivery = Tick::new(2_000);
        self.release.destination = yard(1);
        self.local = Some(LocalVisit {
            completion: LocalCompletion {
                service: ServiceRun {
                    plan: self.body.id,
                    version: self.body.version,
                    service: symbol,
                    date: ServiceDate::new(0),
                    section: 0,
                },
                from: yard(0),
                to: yard(1),
                window: (Tick::new(1_000), Tick::new(3_000)),
                pickup: Tick::new(1_100),
                delivered: Tick::new(2_000),
            },
            site,
            stop: 0,
        });
    }

    pub fn retain(&mut self) {
        let mut earlier = self.body.clone();
        earlier.version -= 1;
        let r = run(&earlier, 0);
        self.rights[0].run = r;
        self.trip.legs[0].run = r;
        self.witnesses[0].carry = Some(0);
        self.carry = Some(CarryDisposition {
            run: r,
            issued_by: earlier.reference(),
        });
        self.prior = Some(earlier);
    }

    pub fn contingent(&mut self) -> Contingency {
        self.body.services[0].kind = ServiceKind::Tonnage {
            min_cars: 2,
            max_hold_ms: at(15),
        };
        self.trip.plan = self.body.reference();
        let condition = Contingency {
            release: Digest::hash(b"minimum traffic reached"),
            fallback: Some(run(&self.body, 1)),
        };
        self.sections.push(Section {
            service: self.body.services[0].symbol,
            section: 0,
            rule: AmbiguityRule::Refuse,
            contingencies: Some(BTreeMap::from([(ServiceDate::new(0), condition)])),
        });
        condition
    }
}

#[test]
fn rights_refusal_keeps_the_run_leg_span_and_failed_basis() {
    use crate::check::dated::rights::{Finding, Predicate, check_rights};
    use frr_net_schema::ValidBasis;

    let mut case = Route::new(2);
    let pin = case.clock.pin(AmbiguityRule::Refuse);
    let schedule = expand_runs(&case.body, horizon(), &pin).unwrap();
    assert!(case.graph().is_ok());
    case.rights[1].traversals[0].validity.end_basis = ValidBasis::Unknown;
    let trace = &case.rights[1];
    let step = &trace.traversals[0];
    let finding: Box<Finding> = check_rights(&schedule, trace, case.cut()).unwrap_err();
    assert_eq!(
        *finding,
        Finding {
            run: trace.run,
            leg: Some(step.leg.spec().id),
            span: Some(step.span),
            predicate: Predicate::EndBasis,
        }
    );
    let Err(GraphFault::Rights(graph)) = case.graph() else {
        panic!("the second operating leg lost its missing end-basis diagnostic")
    };
    assert_eq!(graph, finding);
    eprintln!("direct and graph admission both rejected {finding:?}");
}
