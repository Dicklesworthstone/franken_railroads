//! Real yard projections in synthetic layouts. Distances are millimetres.
//! Time and craft prices below are scenario inputs, not observed service data.
use super::*;
use crate::{
    fixture::test_support::{
        Inputs, at, car,
        operations::{
            DEPART, LAST, advance, begin, cut, dated, inspected, layout, lead, next, order, sorted,
        },
        track,
    },
    local::tests::{customer, job_and_service, plan, slot, week},
};
use ManeuverRefusal::{Fouls, LocomotiveWrongSide, NoEscape, RunaroundTooShort, Unreserved};
use ManeuverStep::{Couple, Move, Pull, Release, Runaround, Secure, Spot, Uncouple};
use TrackEnd::{A, B};

const ID: u64 = 51;
const CAPACITY: u64 = 400_000;
const ENGINE: u64 = 26_000;
const MARGIN: u64 = 5_000;

fn route(from: u32, to: u32) -> Vec<PathElem> {
    use PathElem::{Lead, Switch, Track};
    let mut path = vec![
        Track(track(3)),
        Lead(lead(1)),
        Switch(SwitchRef(1)),
        Track(track(20)),
    ];
    if from == 20 {
        path.reverse();
    }
    assert_eq!(path.last(), Some(&Track(track(to))));
    path
}

fn travel(from: u32, to: u32, mode: MoveMode) -> ManeuverStep {
    Move {
        path: route(from, to),
        mode,
        enter: A,
        clear: ClearPoint {
            track: track(to),
            foul_mm: MARGIN,
        },
    }
}

fn shove() -> ManeuverStep {
    travel(3, 20, MoveMode::Shove { protection: 99 })
}

fn home() -> ManeuverStep {
    travel(20, 3, MoveMode::Pull)
}

fn around(mm: u64) -> ManeuverStep {
    Runaround {
        via: track(4),
        cut_mm: mm,
    }
}

// Independently worked examples. Each craft serves the entire job. Only
// securement and release take crew time without powered engine time.
fn work(moves: u16, powered: i64, other: i64) -> ManeuverWork {
    let duty = Tick::new(powered + other);
    ManeuverWork {
        moves,
        engine_ms: Tick::new(powered),
        crew_ms: vec![(1, duty), (7, duty)],
    }
}

fn formation(order: Vec<EntityKey>) -> Formation {
    Formation {
        order,
        on: track(3),
        head_toward: A,
    }
}

fn rules(start: Formation, engine: EntityKey, time: i64) -> ManeuverRules {
    let from = Tick::new(time);
    let to = Tick::new(time + 600_000);
    let authority = Authority {
        from,
        to,
        grant: None,
    };
    let rate = |duration, moves, powered| WorkRate {
        duration: Tick::new(duration),
        moves,
        powered,
        crafts: vec![7, 1],
    };
    ManeuverRules {
        cut: at(time),
        depart: from,
        arriving: start,
        engines_mm: BTreeMap::from([(engine, ENGINE)]),
        sidings: BTreeMap::from([(
            track(20),
            Siding {
                clear_mm: CAPACITY,
                access: vec![(A, lead(1))],
            },
        )]),
        limits: BTreeMap::from([(
            track(20),
            Limits {
                foul_mm: MARGIN,
                ..Limits::default()
            },
        )]),
        routes: vec![
            Alignment {
                path: route(3, 20),
                exit: A,
                enter: A,
            },
            Alignment {
                path: route(20, 3),
                exit: A,
                enter: A,
            },
        ],
        runarounds: BTreeMap::from([(
            (track(3), track(4)),
            Bypass {
                lead: lead(1),
                switches: vec![SwitchRef(2), SwitchRef(3)],
            },
        )]),
        protections: BTreeSet::from([99]),
        cuts: BTreeMap::new(),
        secured: BTreeSet::new(),
        authorities: [3, 4, 20]
            .into_iter()
            .map(|n| (track(n), vec![authority]))
            .collect(),
        rates: BTreeMap::from([
            (Operation::Move, rate(10_000, 1, true)),
            (Operation::Couple, rate(5_000, 0, true)),
            (Operation::Uncouple, rate(5_000, 0, true)),
            (Operation::Runaround, rate(20_000, 2, true)),
            (Operation::Spot, rate(15_000, 1, true)),
            (Operation::Pull, rate(15_000, 1, true)),
            (Operation::Secure, rate(4_000, 0, false)),
            (Operation::Release, rate(4_000, 0, false)),
        ]),
        unavailable: BTreeSet::new(),
        switches_out: BTreeSet::new(),
    }
}

fn witness(
    r: &ManeuverRules,
    steps: Vec<ManeuverStep>,
    end: Formation,
    work: ManeuverWork,
) -> ManeuverWitness {
    ManeuverWitness {
        start: r.arriving.clone(),
        steps,
        end,
        reservations: [3, 4, 20]
            .into_iter()
            .map(|n| (track(n), r.depart, Tick::new(r.depart.get() + 600_000)))
            .collect(),
        work,
        cut: r.cut,
    }
}

fn delivery(keys: Vec<EntityKey>) -> [ManeuverStep; 4] {
    [
        shove(),
        Uncouple {
            after: u16::try_from(keys.len()).unwrap(),
            leave_on: track(20),
        },
        Spot {
            cars: keys,
            track: track(20),
        },
        home(),
    ]
}

fn call(action: YardEventKind, car: EntityKey, window: u32) -> IndustryCall {
    IndustryCall {
        action,
        car,
        customer: customer(),
        track: track(20),
        window: slot(window),
    }
}

struct Case {
    yard: YardState,
    inputs: Inputs,
    job: YardJob,
    service: LocalService,
    plan: LocalWorkPlan,
    rules: ManeuverRules,
}

impl Case {
    fn new(yard: YardState, inputs: Inputs, keys: Vec<EntityKey>) -> Self {
        let (job, service) = job_and_service(ID, 16, CAPACITY);
        let mut order = keys.clone();
        order.reverse();
        order.push(job.engine);
        let r = rules(formation(order), job.engine, LAST);
        let count = u16::try_from(keys.len()).unwrap();
        let plan = LocalWorkPlan {
            id: plan(ID),
            job: job.id,
            service: service.symbol,
            witness: witness(
                &r,
                delivery(keys).to_vec(),
                formation(vec![job.engine]),
                work(count + 2, 25_000 + 15_000 * i64::from(count), 0),
            ),
        };
        Self {
            yard,
            inputs,
            job,
            service,
            plan,
            rules: r,
        }
    }
    fn trailing() -> Self {
        let (yard, input) = sorted(false);
        Self::new(yard, input, vec![car(1), car(2)])
    }
    fn long() -> Self {
        let mut spec = layout(false);
        spec.bowl[0].clear_mm = CAPACITY;
        let rows: Vec<_> = (1..=16).map(|n| (n, 20_000)).collect();
        let (yard, input) = inspected(spec, &rows, vec![dated(3, 0, 2 * DEPART)]);
        let (yard, out) = begin(yard, &input, order());
        let (yard, out) = advance(&yard, &input, &out);
        assert!(out.schedule.is_empty());
        Self::new(yard, input, (1..=16).map(car).collect())
    }
    fn facing(&mut self) {
        self.rules.arriving.order.rotate_right(1);
        self.plan.witness.start = self.rules.arriving.clone();
        self.plan.witness.steps[0] = travel(3, 20, MoveMode::Pull);
        self.plan.witness.steps[1] = Uncouple {
            after: 1,
            leave_on: track(20),
        };
    }
    fn bypass(&mut self) {
        self.facing();
        self.plan.witness.steps = std::iter::once(around(42_000))
            .chain(delivery(vec![car(1), car(2)]))
            .collect();
        self.plan.witness.work = work(6, 75_000, 0);
    }
    fn check(&self) -> Result<ManeuverWork, ManeuverRefusal> {
        check(&self.plan, &self.yard, self.yard.layout(), &self.rules)
    }
    fn cursor(&self) -> StepFacts<'_> {
        StepFacts::new(
            &self.plan.witness,
            &self.yard,
            self.yard.layout(),
            &self.rules,
        )
        .unwrap()
    }
    fn admit(
        &mut self,
        calls: &[IndustryCall],
        present: bool,
    ) -> Result<AdmittedLocal, ManeuverRefusal> {
        self.yard.admit_local(
            LocalRequest {
                job: self.job.clone(),
                service: self.service.clone(),
                local_time: week(self.rules.depart.get()),
                calls,
                plan: present.then_some(&self.plan),
            },
            &self.rules,
        )
    }
    fn drive(&mut self, admitted: &AdmittedLocal) -> Vec<i64> {
        self.inputs.plans.insert(self.job.id, self.plan.id);
        let (mut yard, mut out) = transition(
            &self.yard,
            &self.inputs,
            at(self.rules.depart.get()),
            &admitted.departure,
        )
        .unwrap();
        let mut times = Vec::new();
        while !out.schedule.is_empty() {
            let (key, _) = next(&out);
            times.push(key.t.get());
            (yard, out) = advance(&yard, &self.inputs, &out);
        }
        self.yard = yard;
        times
    }
    fn cars(&self, n: u32) -> &[EntityKey] {
        &self.yard.tracks[self.yard.track_slot(track(n)).unwrap()].cars
    }
}

fn two_spots() -> [IndustryCall; 2] {
    [
        call(YardEventKind::Spot, car(1), 8),
        call(YardEventKind::Spot, car(2), 8),
    ]
}

#[test]
fn facing_point_no_escape() {
    let mut c = Case::trailing();
    c.facing();
    let before = c.yard.clone();
    assert_eq!(c.check(), Err(NoEscape { step: 1 }));
    assert_eq!(c.admit(&two_spots(), true), Err(NoEscape { step: 1 }));
    assert_eq!(c.yard, before);
    assert_eq!(proposal_refusal().raw(), 413);
    eprintln!("leading engine trapped at end B, uncoupling blocked at 1, no projected work");
}

#[test]
fn trailing_shove_with_protection() {
    let mut c = Case::trailing();
    let expected = work(4, 55_000, 0);
    assert_eq!(c.check(), Ok(expected.clone()));
    let admitted = c.admit(&two_spots(), true).unwrap();
    assert_eq!(admitted.work, expected);
    assert_eq!(admitted.return_at, Tick::new(LAST + 55_000));
    assert_eq!(c.drive(&admitted), [LAST + 30_000, LAST + 45_000]);
    assert!(c.cars(3).is_empty());
    assert_eq!(c.cars(20), [car(1), car(2)]);
    assert!(!c.yard.lead_available(lead(1), Tick::new(LAST + 54_999)));
    assert!(c.yard.lead_available(lead(1), admitted.return_at));
    assert_eq!(c.yard.job_plan(c.job.id), Some(c.plan.id));
    for key in [car(1), car(2)] {
        assert!(matches!(
            c.yard.industry_attempt(key, slot(8)),
            Some(YardObs::IndustryAttempt {
                step: 2,
                held: None,
                ..
            })
        ));
    }
    eprintln!(
        "protected shove and two physical spots, engine clears after the last spot at {:?}",
        admitted.return_at
    );
}

#[test]
fn shove_without_protection() {
    let mut c = Case::trailing();
    c.rules.protections.clear();
    assert_eq!(c.check(), Err(NoEscape { step: 0 }));
    c.rules.protections.insert(100);
    assert_eq!(c.check(), Err(NoEscape { step: 0 }));
    c.plan.witness.steps[0] = travel(3, 20, MoveMode::Pull);
    assert_eq!(c.check(), Err(LocomotiveWrongSide { step: 0 }));
    eprintln!("absent or unrelated grounds for protection and a disguised pull all fail at 0");
}

#[test]
fn runaround_too_short() {
    let mut c = Case::long();
    c.facing();
    for declaration in [320_000, 300_000] {
        c.plan.witness.steps[0] = around(declaration);
        let w = &c.plan.witness;
        let expected = RunaroundTooShort {
            step: 0,
            short_mm: 20_000,
        };
        assert_eq!(check_step(w, 0, &c.cursor()), Err(expected));
        assert_eq!(c.check(), Err(expected));
    }
    eprintln!("measured 16 x 20 m cut is 20 m too long even when declared as 300 m");
}

#[test]
fn split_and_double_pays() {
    let mut c = Case::long();
    let direct = c.check().unwrap();
    assert_eq!(direct, work(18, 265_000, 0));
    c.facing();
    let first: Vec<_> = (9..=16).map(car).collect();
    let second: Vec<_> = (1..=8).map(car).collect();
    c.rules
        .cuts
        .insert(cut(2), second.iter().rev().copied().collect());
    let mut steps = vec![
        Uncouple {
            after: 9,
            leave_on: track(3),
        },
        around(160_000),
    ];
    steps.extend(delivery(first.clone()));
    steps.push(Couple {
        target: cut(2),
        at: A,
    });
    steps.push(around(160_000));
    steps.extend(delivery(second.clone()));
    c.plan.witness.steps = steps;
    c.plan.witness.work = direct.clone();
    assert_eq!(c.check(), Err(NoEscape { step: 11 }));
    let actual = work(24, 340_000, 0);
    c.plan.witness.work = actual.clone();
    assert_eq!(c.check(), Ok(actual.clone()));
    assert!(actual.moves > direct.moves && actual.engine_ms > direct.engine_ms);
    assert_eq!(
        actual.crew_ms[0].1.get() - direct.crew_ms[0].1.get(),
        75_000
    );
    let calls: Vec<_> = first
        .into_iter()
        .chain(second)
        .map(|key| call(YardEventKind::Spot, key, 11))
        .collect();
    let admitted = c.admit(&calls, true).unwrap();
    assert_eq!(admitted.work, actual);
    let finishes = c.drive(&admitted);
    assert_eq!(finishes.len(), 16);
    assert_eq!(finishes[7], LAST + 160_000);
    assert_eq!(finishes[8], LAST + 225_000);
    assert_eq!(finishes[15], LAST + 330_000);
    assert!(c.cars(3).is_empty());
    assert_eq!(c.cars(20), (1..=16).map(car).collect::<Vec<_>>());
    eprintln!(
        "320 m split into two 160 m cuts, six more moves and 75 seconds per craft, final order A to B"
    );
}

#[test]
fn destination_unreserved() {
    let mut c = Case::trailing();
    let id = track(20);
    c.plan.witness.reservations.retain(|&(t, _, _)| t != id);
    assert_eq!(c.check(), Err(Unreserved { step: 0, track: id }));
    c.plan
        .witness
        .reservations
        .push((id, Tick::new(LAST), Tick::new(LAST + 55_000)));
    assert!(c.check().is_ok());
    c.rules.authorities.get_mut(&id).unwrap()[0].to = Tick::new(LAST + 54_999);
    assert_eq!(c.check(), Err(Unreserved { step: 3, track: id }));
    let mut truth = c.cursor();
    truth.advance().unwrap();
    truth.revoke(id);
    assert_eq!(
        check_step(&c.plan.witness, 1, &truth),
        Err(Unreserved { step: 1, track: id })
    );
    eprintln!("arrival, occupation, withdrawal and a truth revocation all require authority");
}

#[test]
fn fouling_point() {
    let mut c = Case::trailing();
    let needed = 42_000 + ENGINE + MARGIN;
    c.rules.sidings.get_mut(&track(20)).unwrap().clear_mm = needed;
    assert!(c.check().is_ok());
    c.rules.sidings.get_mut(&track(20)).unwrap().clear_mm -= 1;
    assert_eq!(c.check(), Err(Fouls { step: 0 }));
    c.rules.sidings.get_mut(&track(20)).unwrap().clear_mm = CAPACITY;
    let Move { clear, .. } = &mut c.plan.witness.steps[0] else {
        unreachable!()
    };
    clear.foul_mm -= 1;
    assert_eq!(c.check(), Err(Fouls { step: 0 }));
    eprintln!("exact clearance passed, one mm shortage or one mm margin underclaim failed");
}

#[test]
fn order_change_outside_declared_steps() {
    let c = Case::trailing();
    let mut truth = c.cursor();
    truth.advance().unwrap();
    let mut arrival = c.rules.arriving.clone();
    arrival.on = track(20);
    arrival.head_toward = B;
    assert_eq!(truth.formation(), &arrival);
    let paid = truth.work().clone();
    let t = truth.time();
    arrival.order.swap(0, 1);
    truth.observe(t, arrival);
    assert_eq!(
        check_step(&c.plan.witness, 1, &truth),
        Err(NoEscape { step: 1 })
    );
    assert_eq!(truth.advance(), Err(NoEscape { step: 1 }));
    assert_eq!(truth.work(), &paid);
    assert_eq!(truth.time(), t);
    let mut changed = c.plan.witness.clone();
    changed.steps[1] = home();
    assert_eq!(check_step(&changed, 1, &truth), Err(NoEscape { step: 1 }));
    eprintln!("movement preserved order, observed swap rejected without debiting a second action");
}

#[test]
fn final_formation_must_match() {
    let mut c = Case::trailing();
    let correct = c.plan.witness.end.clone();
    c.plan.witness.end.head_toward = B;
    assert_eq!(c.check(), Err(NoEscape { step: 3 }));
    c.plan.witness.end = correct.clone();
    c.plan.witness.end.on = track(20);
    assert_eq!(c.check(), Err(NoEscape { step: 3 }));
    c.plan.witness.end = correct;
    c.plan.witness.end.order.push(car(2));
    assert_eq!(c.check(), Err(NoEscape { step: 3 }));
    eprintln!("exit orientation, position and returned vehicle identities are checked");
}

#[test]
fn tangent_rule_data() {
    let mut c = Case::trailing();
    let id = track(20);
    // HYPOTHESIS carrier scenario with a 175 foot rule (53,340 mm).
    c.rules.limits.get_mut(&id).unwrap().tangent = Some((45_720, 53_340));
    assert_eq!(c.check(), Err(Fouls { step: 1 }));
    c.rules.limits.get_mut(&id).unwrap().tangent = Some((53_340, 53_340));
    assert!(c.check().is_ok());
    c.rules.limits.get_mut(&id).unwrap().tangent = None;
    assert!(c.check().is_ok());
    c.rules.limits.get_mut(&id).unwrap().coupling_prohibited = true;
    assert_eq!(c.check(), Err(Fouls { step: 1 }));
    eprintln!(
        "150 ft failed the supplied 175 ft row, equality and no row passed, coupling prohibition refused"
    );
}

#[test]
fn witness_free_order_refused() {
    let mut c = Case::trailing();
    let pristine = c.yard.clone();
    let calls = two_spots();
    assert_eq!(c.admit(&calls, false), Err(NoEscape { step: 0 }));
    let event = YardEvent::LocalDepart {
        job: c.job.id,
        plan: c.plan.id,
    };
    c.inputs.plans.insert(c.job.id, c.plan.id);
    assert_eq!(
        transition(&c.yard, &c.inputs, at(LAST), &event),
        Err(YardFault::UnresolvedPlan(c.plan.id))
    );
    let mut changed = calls;
    changed.swap(0, 1);
    assert_eq!(c.admit(&changed, true), Err(NoEscape { step: 2 }));
    assert_eq!(c.admit(&calls[..1], true), Err(NoEscape { step: 2 }));
    assert_eq!(c.yard, pristine);
    let admitted = c.admit(&calls, true).unwrap();
    assert_eq!(event, admitted.departure);
    c.inputs.plans.clear();
    assert_eq!(
        transition(&c.yard, &c.inputs, at(LAST), &event),
        Err(YardFault::UnresolvedPlan(c.plan.id))
    );
    eprintln!(
        "missing witness, forged reference, mismatched calls and revoked admission all refused before departure"
    );
}

#[test]
fn check_step_runaround_occupied() {
    let mut c = Case::trailing();
    c.bypass();
    assert_eq!(c.check(), Ok(work(6, 75_000, 0)));
    let mut truth = c.cursor();
    let w = &c.plan.witness;
    assert_eq!(check_step(w, 0, &truth), Ok(()));
    let mut changed = c.yard.tracks[c.yard.track_slot(track(4)).unwrap()].clone();
    changed.cars.push(car(90));
    changed.used_mm = 20_000;
    truth.observe_track(&changed);
    let refusal = check_step(w, 0, &truth).unwrap_err();
    assert_eq!(refusal, NoEscape { step: 0 });
    assert_eq!(refusal.step(), 0);
    assert_eq!(actuation_refusal().raw(), 734);
    assert_eq!(truth.work().moves, 0);
    let mut truth = c.cursor();
    truth.disable_switch(SwitchRef(3));
    assert_eq!(check_step(w, 0, &truth), Err(NoEscape { step: 0 }));
    eprintln!(
        "available on the proposal cut, blocked by standing occupation or switch outage on truth"
    );
}

fn replay_steps(c: &Case) -> Result<ManeuverWork, ManeuverRefusal> {
    let w = &c.plan.witness;
    let mut truth = StepFacts::new(w, &c.yard, c.yard.layout(), &c.rules)?;
    for i in 0..w.steps.len() {
        let before = truth.time();
        let result = check_step(w, u16::try_from(i).unwrap(), &truth);
        assert_eq!(truth.time(), before);
        assert_eq!(result, truth.advance());
        result?;
        assert!(truth.time() > before);
    }
    Ok(truth.work().clone())
}

#[test]
fn check_is_fold_of_check_step() {
    // Twenty different travel rates on each side of ten independent controls.
    let mut simple = Case::trailing();
    let mut around = Case::trailing();
    around.bypass();
    let mut accepted = 0;
    for seed in 0..200 {
        let bypass = (seed / 10) % 2 == 1;
        let c = if bypass { &mut around } else { &mut simple };
        let saved = (c.rules.clone(), c.plan.witness.clone());
        let delta = 17 * (seed / 10 + 1);
        c.rules.rates.get_mut(&Operation::Move).unwrap().duration = Tick::new(10_000 + delta);
        let w = &mut c.plan.witness;
        let total = if bypass { 75_000 } else { 55_000 } + 2 * delta;
        w.work = work(if bypass { 6 } else { 4 }, total, 0);
        match seed % 10 {
            0 => (),
            1 => w.reservations.reverse(),
            2 => c.rules.limits.get_mut(&track(20)).unwrap().tangent = Some((54_000, 53_340)),
            3 => c.rules.authorities.get_mut(&track(20)).unwrap()[0].to = Tick::new(LAST + total),
            4 => c.rules.protections.clear(),
            5 => {
                c.rules.authorities.get_mut(&track(20)).unwrap()[0].to = Tick::new(LAST + total - 1)
            }
            6 => {
                c.rules.switches_out.insert(SwitchRef(1));
            }
            7 => {
                let Some(Spot { cars, .. }) = w.steps.iter_mut().find(|s| matches!(s, Spot { .. }))
                else {
                    unreachable!()
                };
                cars.reverse();
            }
            8 => w.end.head_toward = B,
            _ => w.work.crew_ms[1].1 = Tick::new(total - 1),
        }
        let result = c.check();
        assert_eq!(result, replay_steps(c), "witness {seed}");
        assert_eq!(result.is_ok(), seed % 10 < 4, "witness {seed} {result:?}");
        accepted += usize::from(result.is_ok());
        (c.rules, c.plan.witness) = saved;
    }
    assert_eq!(accepted, 80);
    eprintln!("200 actor and execution folds agree, 80 valid, 120 deliberate refusals");
}

#[test]
fn work_is_yard_owned() {
    for (name, src) in [
        ("maneuver", include_str!("../maneuver.rs")),
        ("steps", include_str!("steps.rs")),
        ("admission", include_str!("../local/admission.rs")),
        ("crate", include_str!("../../Cargo.toml")),
    ] {
        for name_or_type in [
            "frr_crew",
            "frr-crew",
            "frr_econ",
            "frr-econ",
            "DutyProposal",
            "UsageEvent",
        ] {
            assert!(
                !src.contains(name_or_type),
                "{name} improperly depends on {name_or_type}"
            );
        }
    }
    eprintln!("work crosses the yard boundary as amounts and craft identifiers");
}

#[test]
fn paid_release_and_pickup_preserve_return_order() {
    let mut c = Case::trailing();
    let spot = c.admit(&two_spots(), true).unwrap();
    c.drive(&spot);
    let depart = spot.return_at.get();
    for key in [car(1), car(2)] {
        c.yard
            .release_customer_car(key, track(20), spot.return_at)
            .unwrap();
    }
    (c.job, c.service) = job_and_service(ID + 1, 16, CAPACITY);
    let engine = c.job.engine;
    c.rules = rules(formation(vec![engine]), engine, depart);
    c.rules.cuts.insert(cut(5), vec![car(1), car(2)]);
    let steps = vec![
        travel(3, 20, MoveMode::Pull),
        Secure { cut: cut(5) },
        Release { cut: cut(5) },
        Couple {
            target: cut(5),
            at: A,
        },
        Pull {
            cars: vec![car(1), car(2)],
            track: track(20),
        },
        home(),
    ];
    c.plan = LocalWorkPlan {
        id: plan(ID + 1),
        job: c.job.id,
        service: c.service.symbol,
        witness: witness(
            &c.rules,
            steps,
            formation(vec![car(2), car(1), engine]),
            work(4, 55_000, 8_000),
        ),
    };
    let mut truth = c.cursor();
    truth.advance().unwrap();
    truth.advance().unwrap();
    assert_eq!(truth.standing(track(20)).unwrap(), [car(1), car(2)]);
    let mut missed = c.plan.clone();
    missed.witness.steps.remove(2);
    assert_eq!(
        check(&missed, &c.yard, c.yard.layout(), &c.rules),
        Err(NoEscape { step: 2 })
    );
    let calls = [
        call(YardEventKind::Pull, car(1), 9),
        call(YardEventKind::Pull, car(2), 9),
    ];
    let pickup = c.admit(&calls, true).unwrap();
    assert_eq!(pickup.work, work(4, 55_000, 8_000));
    assert_eq!(c.drive(&pickup), [depart + 38_000, depart + 53_000]);
    assert_eq!(c.cars(3), [car(2), car(1)]);
    assert!(c.cars(20).is_empty());
    assert_eq!(
        c.yard.tracks[c.yard.track_slot(track(3)).unwrap()].used_mm,
        42_000
    );
    eprintln!(
        "ordered spot and pickup round trip conserved both vehicles and 42 m, paid eight seconds of standing work"
    );
}

#[test]
fn wrong_cut_or_unpaid_time_cannot_project_any_service() {
    let mut c = Case::trailing();
    let before = c.yard.clone();
    c.plan.witness.cut.oseq += 1;
    assert_eq!(c.admit(&two_spots(), true), Err(NoEscape { step: 0 }));
    c.plan.witness.cut = c.rules.cut;
    c.plan.witness.work.engine_ms = Tick::new(54_999);
    assert_eq!(c.admit(&two_spots(), true), Err(NoEscape { step: 3 }));
    c.plan.witness.work = work(4, 54_998, 0);
    c.rules.rates.get_mut(&Operation::Spot).unwrap().duration = Tick::new(14_999);
    assert!(c.check().is_ok());
    assert_eq!(c.admit(&two_spots(), true), Err(NoEscape { step: 2 }));
    assert_eq!(c.yard, before);
    c.rules.rates.get_mut(&Operation::Spot).unwrap().duration = Tick::new(i64::MAX);
    assert_eq!(c.check(), Err(NoEscape { step: 2 }));
    eprintln!(
        "wrong event cut, understated duration, unpriced switch draw and overflow leave no service"
    );
}
