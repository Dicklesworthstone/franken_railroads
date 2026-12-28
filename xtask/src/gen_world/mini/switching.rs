//! Exercise the real receiving and classification events before testing a
//! single-car placement. Each RFQ uses its dated reference consist. Reverse
//! and as-drawn witnesses are alternatives for a car, not extra desk actions.
use frr_core::{
    Digest,
    service::{PlanId, ServiceDate, ServiceSymbol},
    time::ScenarioEpoch,
};
use frr_gen::{
    generated::{
        GeneratedTables, Row, Schedule,
        shortline::local::{LocalSetup, Spur, SwitchingCut},
    },
    world::OperatingSetup,
};
use frr_yard::{
    AssignmentPurpose, BlockId, BlockToTrackPlan, BlockToTrackPlanRef, BlockTrackAssignment,
    CarFacts, ConsistRevision, EntityKey, EventKey, FixtureYard, GrantId, Inbound,
    MechanicalDisposition, OverflowRule, Phase, ServiceRun, SortOrder, Tick, TrackEnd,
    TrackFormulation, TrackId, YardEvent, YardId, YardInputs, YardOutputs, YardState,
    arrive::{OpeningTrain, load_opening},
    transition,
};
use std::collections::BTreeMap;

const DAY: i64 = 86_400_000;

struct Facts {
    run: ServiceRun,
    revision: ConsistRevision,
    cars: BTreeMap<EntityKey, CarFacts>,
}
impl YardInputs for Facts {
    fn car(&self, id: EntityKey) -> Option<CarFacts> {
        self.cars.get(&id).cloned()
    }
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision> {
        (self.run == run).then_some(self.revision)
    }
    fn receiving_grant(&self, _: EntityKey, _: TrackId) -> Option<GrantId> {
        None
    }
}

struct Classified {
    state: YardState,
    at: EventKey,
    facts: Facts,
    engine: EntityKey,
}

impl Classified {
    fn advance(
        &mut self,
        t: Tick,
        target: EntityKey,
        event: &YardEvent,
    ) -> Result<YardOutputs, String> {
        if t < self.at.t {
            return Err("out-of-order mini yard event".into());
        }
        let round = if t == self.at.t {
            self.at.round.checked_add(1).ok_or("yard round overflow")?
        } else {
            0
        };
        self.at = EventKey {
            t,
            target,
            round,
            oseq: self.at.oseq + 1,
            ..self.at
        };
        let (next, out) = transition(&self.state, &self.facts, self.at, event)
            .map_err(|e| format!("mini yard transition: {e:?}"))?;
        self.state = next;
        Ok(out)
    }

    fn complete(&mut self, mut out: YardOutputs) -> Result<(), String> {
        while !out.schedule.is_empty() {
            let [(at, Phase::Yard, target, event)] = out.schedule.as_slice() else {
                return Err("unexpected concurrency on the single mini lead".into());
            };
            out = self.advance(*at, *target, event)?;
        }
        Ok(())
    }

    fn position(&self) -> SwitchingCut<'_> {
        SwitchingCut {
            at: self.at,
            yard: &self.state,
            lead: self.state.layout().leads[0].id,
            symbol: self.facts.run.service,
            engine: self.engine,
        }
    }
}

fn classify(
    t: &GeneratedTables,
    local: &LocalSetup,
    op: &OperatingSetup,
    train: &Row<Schedule>,
) -> Result<Classified, String> {
    let yard = FixtureYard::parse(
        include_str!("../../../../fixtures/yard/fx-flat-1.toml"),
        YardId::new(1),
        BlockToTrackPlanRef { id: 1, version: 1 },
    )
    .map_err(|_| "invalid mini yard")?;
    let spare = t.mini_spares(op).map_err(|e| e.to_string())?;
    if yard.digest != t.yard || yard.spec.leads.len() != 1 {
        return Err("wrong mini yard plant".into());
    }
    let layout = yard.spec;
    let lead = layout.leads[0].id;
    let home = layout
        .receiving
        .iter()
        .find(|r| r.id != spare.value.track)
        .ok_or("no inbound track for mini")?
        .id;
    let (&engine, cars) = train.value.vehicles.split_first().ok_or("empty mini job")?;
    let day = train.value.ready.get().div_euclid(DAY);
    let date = op.epoch.origin().get().div_euclid(DAY) + day;
    let run = ServiceRun {
        plan: PlanId::new(layout.plan.id),
        version: layout.plan.version,
        service: ServiceSymbol::new(1),
        date: ServiceDate::new(i32::try_from(date).map_err(|_| "invalid local date")?),
        section: 0,
    };
    let at = EventKey {
        t: Tick::new(day * DAY),
        round: 0,
        phase: Phase::Yard,
        oseq: 1,
        origin: train.key,
        target: t
            .sites
            .iter()
            .find(|s| s.value.role == "yard")
            .ok_or("missing terminal")?
            .key,
    };
    let mut assign = Vec::new();
    let mut inventory = BTreeMap::new();
    let mut lengths_mm = Vec::new();
    for &car in cars {
        let order = t
            .orders
            .iter()
            .find(|o| o.value.car == car)
            .ok_or("unbound mini load")?;
        let spur = local
            .spurs
            .iter()
            .find(|s| s.site == order.value.destination)
            .ok_or("no spur for mini order")?;
        let block = BlockId::new_checked(spur.ordinal);
        let track = layout
            .bowl
            .get(spur.ordinal as usize - 1)
            .ok_or("no mini bowl assignment")?;
        let vehicle = t
            .vehicles
            .iter()
            .find(|v| v.key == car && !v.value.locomotive)
            .ok_or("mini car missing")?;
        lengths_mm.push(vehicle.value.length_mm);
        inventory.insert(
            car,
            CarFacts {
                length_mm: vehicle.value.length_mm,
                gross_kg: local.switching.tare_kg + u64::from(order.value.load_kg),
                block: Some(block),
                mechanical: MechanicalDisposition::InService,
                customs: None,
            },
        );
        assign.push(
            BlockTrackAssignment::new(
                block,
                track.id,
                at.t,
                train.value.ready,
                AssignmentPurpose::Classify,
                TrackEnd::A,
                lead,
                None,
            )
            .map_err(|_| "bad dated mini block")?,
        );
    }
    let revision = ConsistRevision {
        train: train.key,
        rev: 1,
        digest: Digest::hash(&cars.iter().flat_map(|k| k.to_bytes()).collect::<Vec<_>>()),
    };
    let opening = OpeningTrain {
        track: home,
        lengths_mm,
        inbound: Inbound {
            run,
            consist: revision,
            cars: cars.to_vec(),
        },
    };
    let (mut state, out) = load_opening(layout, run.version, t.network.seed, 0, at, &[opening])
        .map_err(|e| format!("mini receiving failed: {e:?}"))?;
    state
        .install_plan(BlockToTrackPlan {
            version: run.version,
            assign,
            overflow: OverflowRule::Hold,
            formulation: TrackFormulation::Dated,
        })
        .map_err(|_| "mini classification track unavailable")?;
    let mut result = Classified {
        state,
        at,
        facts: Facts {
            run,
            revision,
            cars: inventory,
        },
        engine,
    };
    result.complete(out)?;
    let sort = result
        .state
        .plan_sort(SortOrder {
            train: train.key,
            cut: local.sort_cut(),
            lead,
            from: TrackEnd::A,
            overflow: None,
            observe: Vec::new(),
        })
        .map_err(|_| "mini sort refused")?;
    let out = result.advance(result.at.t, at.target, &sort)?;
    result.complete(out)?;
    if result.at.t > train.value.ready {
        return Err("mini classification missed departure".into());
    }
    Ok(result)
}

struct Placement<'a> {
    car: EntityKey,
    spur: &'a Spur,
    track: TrackId,
    depart: Tick,
    epoch: ScenarioEpoch,
}

impl Placement<'_> {
    fn legal(&self, cut: &SwitchingCut<'_>, local: &LocalSetup, reverse: bool) -> bool {
        self.finish(cut, local, reverse).is_some()
    }

    fn finish(&self, cut: &SwitchingCut<'_>, local: &LocalSetup, reverse: bool) -> Option<Tick> {
        let request = cut
            .spot(
                local,
                self.spur,
                self.track,
                self.depart,
                reverse,
                self.epoch,
            )
            .ok()?;
        let [call] = request.calls() else {
            return None;
        };
        if call.car != self.car
            || call.customer != self.spur.customer
            || call.track != self.spur.track
        {
            return None;
        }
        let admitted = request
            .check_at(cut.yard, cut.at, Some(&request.plan))
            .ok()?;
        if admitted.return_at.get() > self.depart.get().checked_add(300_000)? {
            return None;
        }
        crate::family_freeze::menus::witnessed_spot(
            self.car,
            call.track,
            cut.yard,
            &request.plan.witness,
            request.rules(),
        )
        .filter(|t| *t >= self.depart && *t <= admitted.return_at)
    }
}

/// A move survives the legal mask only if the yard replays its witness on
/// this car at the real stop. No helper locomotive or new track is offered.
pub(super) fn masks(
    t: &GeneratedTables,
    op: &OperatingSetup,
) -> Result<BTreeMap<EntityKey, [bool; 2]>, String> {
    let local = t.mini_local(op).map_err(|e| e.to_string())?;
    let mut masks = BTreeMap::new();
    for train in t.schedules.iter().filter(|j| j.value.vehicles.len() > 1) {
        let yard = classify(t, local, op, train)?;
        let cut = yard.position();
        for &car in &train.value.vehicles[1..] {
            let order = t
                .orders
                .iter()
                .find(|o| o.value.car == car)
                .ok_or("unknown mini order")?;
            let track = yard
                .state
                .tracks
                .iter()
                .find(|r| r.cars == [car])
                .ok_or("mini load missed its bowl")?
                .track;
            let spur = local
                .spurs
                .iter()
                .find(|s| s.site == order.value.destination)
                .ok_or("missing stop")?;
            let svc = t
                .services
                .iter()
                .find(|s| s.value.train == train.key && s.value.destination == spur.site)
                .ok_or("missing dated stop")?;
            let spot = Placement {
                car,
                spur,
                track,
                depart: svc.value.window.end,
                epoch: op.epoch,
            };
            let allowed = [false, true].map(|reverse| spot.legal(&cut, local, reverse));
            if masks.insert(order.key, allowed).is_some() {
                return Err("duplicate mini switch order".into());
            }
        }
    }
    Ok(masks)
}

#[test]
fn mini_yard_rejects_an_unwitnessed_or_stale_placement() {
    super::tests::visit(|t, op, _| {
        let local = t.mini_local(op).unwrap();
        let yard = classify(t, local, op, &t.schedules[0]).unwrap();
        let cut = yard.position();
        let mut spur = local.spurs[0];
        let track = yard
            .state
            .tracks
            .iter()
            .find(|r| r.cars == [spur.car])
            .unwrap()
            .track;
        let reverse = spur.facing;
        let request = cut
            .spot(local, &spur, track, spur.arrival, reverse, op.epoch)
            .unwrap();
        let admitted = request
            .check_at(cut.yard, cut.at, Some(&request.plan))
            .unwrap();
        use crate::family_freeze::menus::{Order, ReportedEmpty, car_order, witnessed_spot};
        let finish = witnessed_spot(
            spur.car,
            spur.track,
            cut.yard,
            &request.plan.witness,
            request.rules(),
        )
        .unwrap();
        assert!(finish > spur.arrival && finish < admitted.return_at);
        let interval = frr_core::time::TickInterval::new(spur.arrival, admitted.return_at).unwrap();
        let report = ReportedEmpty {
            car: spur.car,
            distance_mm: 0,
            spot_finish: Some(finish),
        };
        assert_eq!(
            car_order(spur.arrival, interval, &[report]).unwrap(),
            [Order::Fill(spur.car)]
        );
        assert_eq!(
            witnessed_spot(
                spur.car,
                track,
                cut.yard,
                &request.plan.witness,
                request.rules()
            ),
            None
        );
        eprintln!(
            "mini car spot {finish:?} precedes exclusive return cut {:?}",
            admitted.return_at
        );
        assert!(request.check_at(cut.yard, cut.at, None).is_err());
        let stale = EventKey {
            oseq: cut.at.oseq + 1,
            ..cut.at
        };
        assert!(
            request
                .check_at(cut.yard, stale, Some(&request.plan))
                .is_err()
        );
        let mut altered = request.plan.clone();
        altered.witness.steps.clear();
        assert!(request.check_at(cut.yard, cut.at, Some(&altered)).is_err());
        spur.facing = true;
        spur.runaround = None;
        let spot = Placement {
            spur: &spur,
            track,
            car: spur.car,
            depart: spur.arrival,
            epoch: op.epoch,
        };
        assert!(
            !spot.legal(&cut, local, false),
            "no escape from a facing spur"
        );
        assert!(
            spot.legal(&cut, local, true),
            "reverse approach gives a real shove"
        );
        spur.clear_mm = 1;
        let short = Placement {
            spur: &spur,
            track,
            car: spur.car,
            depart: spur.arrival,
            epoch: op.epoch,
        };
        assert!(!short.legal(&cut, local, true), "no room even in reverse");
        eprintln!("yard replay excluded missing, stale, empty, trapped and short-track proposals");
    });
}
