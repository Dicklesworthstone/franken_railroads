use super::{fixtures::yards, reference::*};
use frr_core::{Digest, quantity::DurationMs, time::Tick};
use frr_harness::tier::{Agreement, TaId, run_paired};
use frr_yard::{
    ServerRole, YardFault,
    queue::{QueueOnly, Station},
};
use serde_json::json;
use std::{collections::BTreeSet, path::Path, sync::OnceLock};
use xtask::deps::{self, CargoEnv, DependencyKind};

const RECEIVING: Design = Design {
    name: "hump-receiving",
    servers: 8,
    per_day: 48,
    law: Service::Exponential,
};
const SINGLE: Design = Design {
    name: "flat-inspection",
    servers: 1,
    per_day: 6,
    law: Service::TwoPoint,
};

struct Trial {
    roster: Roster,
    yard: Arm,
    reference: Arm,
    equivalent: bool,
}

// Erlang B recursion followed by the delay (C) relation. Units are seconds.
fn erlang(c: usize, a: f64) -> (f64, f64, f64) {
    assert!(a < c as f64);
    let b = (1..=c).fold(1., |b, n| a * b / (n as f64 + a * b));
    let p = b / (1. - a / c as f64 * (1. - b));
    (b, p, p * MEAN as f64 / 1000. / (c as f64 - a))
}

fn receiving_design() -> Roster {
    // Check power BEFORE either arm runs. 48 requests/day, 2.4 hours
    // service gives a=4.8. At c=8 B=0.061 and C=0.140 to three decimals.
    let a = (RECEIVING.per_day * MEAN) as f64 / DAY as f64;
    let (b, p, w) = erlang(RECEIVING.servers, a);
    let (_, p7, w7) = erlang(RECEIVING.servers - 1, a);
    assert_eq!(
        ((b * 1000.).round() as u32, (p * 1000.).round() as u32),
        (61, 140)
    );
    assert!(p7 - p >= 2. * 0.02 && w7 - w >= 2. * (w * 0.05).max(120.));
    RECEIVING.freeze()
}

fn model(roster: Roster, yard: usize, station: Station, lost: usize) -> Arm {
    let spec = &yards()[yard].spec;
    assert_eq!(station.servers(spec, 0).unwrap(), roster.design.servers);
    let initial = QueueOnly::open(spec, station, 0, lost).unwrap();
    roster
        .score(
            0,
            (0..roster.count).map(|i| {
                let mut model = initial.clone();
                roster.observe(0, i, |at, service| {
                    let t = Tick::new(i64::try_from(at).unwrap());
                    let start = model.offer(t, DurationMs::new(service)).unwrap();
                    u64::try_from(start.get() - t.get()).unwrap()
                })
            }),
        )
        .unwrap()
}

// A predeclared conservative bound on the 95th t percentile (>= 199 df).
// Both arms use disjoint streams and replication means as sampling units.
fn interval(a: Estimate, b: Estimate) -> (f64, f64) {
    let delta = a.mean - b.mean;
    let half = 1.66 * a.se.hypot(b.se);
    (delta - half, delta + half)
}

fn compare(roster: Roster, yard: Arm, reference: Arm) -> Trial {
    let equivalent = [
        (Metric::Seconds, yard.seconds, reference.seconds, 120., 0.05),
        (
            Metric::Probability,
            yard.probability,
            reference.probability,
            0.02,
            0.,
        ),
    ]
    .map(|(metric, a, b, abs, rel)| {
        let report = run_paired(
            TaId::Ta4,
            Agreement {
                rel,
                abs,
                min_share_permille: 1000,
            },
            &Scores("T1 yard", &yard),
            &Scores("WP-10 FCFS", &reference),
            &[metric],
        )
        .unwrap();
        let margin = abs.max(rel * b.mean);
        let (lo, hi) = interval(a, b);
        report.passed && lo >= -margin && hi <= margin
    })
    .into_iter()
    .all(|ok| ok);
    Trial {
        roster,
        yard,
        reference,
        equivalent,
    }
}

impl Trial {
    fn report(&self, label: &str) {
        let summarize = |arm: &Arm| {
            json!({
                "n": arm.rows.len(), "wait_seconds": arm.seconds, "p_wait": arm.probability,
                "arrivals": arm.rows.iter().map(|r| r.arrivals).sum::<u64>(),
                "followed": arm.rows.iter().map(|r| r.followed).sum::<u64>(),
                "open_waits": arm.rows.iter().map(|r| r.waiting_at_close).sum::<u64>(),
                "unfinished": arm.rows.iter().map(|r| r.unfinished_at_close).sum::<u64>(),
            })
        };
        let roster_digest = Digest::hash(&serde_json::to_vec(&self.roster).unwrap()).to_string();
        let summary = json!({
            "arm": label, "roster": self.roster, "roster_digest": roster_digest,
            "yard": summarize(&self.yard), "reference": summarize(&self.reference),
            "seconds_interval": interval(self.yard.seconds, self.reference.seconds),
            "probability_interval": interval(self.yard.probability, self.reference.probability),
            "equivalent": self.equivalent,
        });
        eprintln!("TA4 {summary}");
        if let Some(dir) = std::env::var_os("FRR_YARD_OBSERVATIONS") {
            let path = Path::new(&dir).join(format!("{label}.json"));
            let mut file = std::fs::File::create_new(path).unwrap();
            serde_json::to_writer(
                &mut file,
                &json!({
                    "summary": summary, "yard": self.yard.rows, "reference": self.reference.rows
                }),
            )
            .unwrap();
        }
    }

    fn analytic(&self, seconds: f64, probability: f64) {
        // The exact cases also need to contain their analytical values.
        // Predeclare simultaneous 3.5-SE bands across four estimates per case.
        for arm in [&self.reference, &self.yard] {
            for (e, exact) in [(arm.seconds, seconds), (arm.probability, probability)] {
                assert!((e.mean - exact).abs() <= 3.5 * e.se, "{e:?} vs {exact}");
            }
        }
        assert!(self.equivalent);
    }
}

fn receiving(lost: bool) -> &'static Trial {
    static CONTROL: OnceLock<Trial> = OnceLock::new();
    static PLANT: OnceLock<Trial> = OnceLock::new();
    let cache = if lost { &PLANT } else { &CONTROL };
    cache.get_or_init(|| {
        let roster = receiving_design();
        let reference = if lost {
            receiving(false).reference.clone()
        } else {
            roster.reference()
        };
        compare(
            roster,
            model(roster, 1, Station::Receiving, usize::from(lost)),
            reference,
        )
    })
}

#[test]
fn po_yard_5_erlang_c_mmc() {
    let result = receiving(false);
    result.report("mm8");
    let (_, p, w) = erlang(8, 4.8);
    result.analytic(w, p);
}

#[test]
fn po_yard_5_pk_mg1() {
    let roster = SINGLE.freeze();
    let result = compare(
        roster,
        model(roster, 0, Station::Pool(ServerRole::InboundInspect), 0),
        roster.reference(),
    );
    result.report("mg1");
    // PASTA and Pollaczek-Khinchine for equal mass at T/2 and 3T/2.
    let t = MEAN as f64 / 1000.;
    let rate = SINGLE.per_day as f64 / 86_400.;
    let rho = rate * t;
    result.analytic(rate * 1.25 * t * t / (2. * (1. - rho)), rho);
}

#[test]
fn po_yard_5_mgc_reference_margin() {
    for (name, yard, queue, servers, per_day) in [
        ("flat-receiving", 0, Station::Receiving, 2, 12),
        (
            "hump-inspection",
            1,
            Station::Pool(ServerRole::InboundInspect),
            3,
            21,
        ),
        ("hump-air", 1, Station::Pool(ServerRole::AirTest), 2, 12),
        ("hump-sort", 1, Station::Sort, 2, 12),
    ] {
        let design = Design {
            name,
            servers,
            per_day,
            law: Service::TwoPoint,
        };
        // One fewer server would overload each of these stations. Even a
        // two-day window accumulates >= 4.8 server-hours at the smaller pool.
        assert!(per_day * MEAN > (servers - 1) as u64 * DAY);
        let roster = design.freeze();
        let result = compare(roster, model(roster, yard, queue, 0), roster.reference());
        result.report(name);
        assert!(result.equivalent, "{name} missed a TA-4 margin");
    }
}

#[test]
fn po_yard_5_one_fewer_server_flagged() {
    let result = receiving(true);
    result.report("missing-receiving");
    assert!(!result.equivalent);
    assert!(interval(result.yard.seconds, result.reference.seconds).0 > 120.);
    assert!(interval(result.yard.probability, result.reference.probability).0 > 0.02);
}

#[test]
fn po_yard_5_equal_server_control() {
    let lost = std::env::var("FRR_YARD_PLANT").as_deref() == Ok("one_fewer_receiving");
    let control = receiving(lost);
    control.report("control");
    assert!(
        control.equivalent,
        "TA-4 receiving queue outside frozen margins"
    );
}

#[test]
fn ta4_endpoint_filter_plant_refused() {
    // 7.2 server loads fit eight receivers. Seven accumulate a backlog.
    let roster = Design {
        name: "endpoint",
        per_day: 72,
        ..RECEIVING
    }
    .freeze();
    let plant = compare(
        roster,
        model(roster, 1, Station::Receiving, 1),
        roster.reference(),
    );
    plant.report("endpoint");
    assert!(!plant.equivalent);
    assert_eq!(plant.yard.rows.len(), COUNT);
    let screened = plant
        .yard
        .rows
        .iter()
        .copied()
        .filter(|r| r.waiting_at_close == 0);
    assert_eq!(roster.score(0, screened).unwrap_err(), "incomplete roster");
    let mut rows = plant.yard.rows.clone();
    let worst = rows
        .iter()
        .enumerate()
        .max_by_key(|(_, r)| r.waiting_at_close)
        .unwrap()
        .0;
    let omitted = rows.swap_remove(worst);
    assert!(omitted.waiting_at_close > 0);
    assert_eq!(
        roster.score(0, rows.iter().copied()).unwrap_err(),
        "incomplete roster"
    );
    if std::env::var("FRR_YARD_PLANT").as_deref() != Ok("drop_replication") {
        rows.push(omitted);
    }
    roster
        .score(0, rows)
        .expect("TA-4 missing enrolled replication after observation");
}

#[test]
fn po_yard_5_reference_links_no_frr_yard() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let graph = deps::metadata(
        root,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    let harness = &graph.members["frr-harness"];
    let mut pending = vec![harness];
    let mut seen = BTreeSet::new();
    while let Some(p) = pending.pop() {
        if !seen.insert(p) {
            continue;
        }
        let name = graph.packages[p].name.as_str();
        assert_ne!(name, "frr-yard", "WP-10 reference links the modeled yard");
        for edge in &graph.resolve {
            if &edge.from == p && (p == harness || edge.kind != DependencyKind::Dev) {
                pending.push(&edge.to);
            }
        }
    }
    assert!(seen.contains(&graph.members["frr-core"]));
    assert!(graph.members.contains_key("frr-yard"));
    eprintln!(
        "WP-10 reference with test dependencies: {} resolved packages, no yard",
        seen.len()
    );
}

#[test]
fn queue_capacity_order_and_error_atomicity() {
    let mut q = QueueOnly::open(&yards()[0].spec, Station::Sort, 0, 0).unwrap();
    let offer = |q: &mut QueueOnly, t, s| q.offer(Tick::new(t), DurationMs::new(s));
    assert_eq!(offer(&mut q, 4, 10), Ok(Tick::new(4)));
    assert_eq!(offer(&mut q, 4, 2), Ok(Tick::new(14)));
    assert_eq!(offer(&mut q, 3, 100), Err(YardFault::InvalidTiming));
    assert_eq!(offer(&mut q, 7, 0), Err(YardFault::InvalidTiming));
    assert_eq!(offer(&mut q, i64::MAX, 1), Err(YardFault::InvalidTiming));
    assert_eq!(offer(&mut q, 8, 1), Ok(Tick::new(16)));
    assert_eq!(offer(&mut q, 17, 1), Ok(Tick::new(17)));
    let hump = &yards()[1].spec;
    assert!(QueueOnly::open(hump, Station::Receiving, 0, 8).is_err());
    assert!(QueueOnly::open(hump, Station::Receiving, 3, 0).is_err());
    assert!(QueueOnly::open(hump, Station::Pool(ServerRole::Rip), 0, 0).is_err());
    eprintln!("FCFS, simultaneous offers, release tie, no slot consumed on refusal");
}
