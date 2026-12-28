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
    theory: Option<Theory>,
    sampled_equivalent: bool,
    equivalent: bool,
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
struct Theory {
    law: &'static str,
    wait_seconds: f64,
    p_wait: f64,
    checked_starts: [u64; 2],
}

fn margin(seconds: f64) -> f64 {
    (0.05 * seconds).max(120.)
}

// Preserve the predeclared simultaneous 3.5-SE bands. These check each
// arm against theory separately from the two one-sided difference tests.
fn band(e: Estimate) -> [f64; 2] {
    [e.mean - 3.5 * e.se, e.mean + 3.5 * e.se]
}

impl Theory {
    fn covers(self, arm: &Arm) -> bool {
        [
            (arm.seconds, self.wait_seconds),
            (arm.probability, self.p_wait),
        ]
        .into_iter()
        .all(|(estimate, exact)| {
            let [lo, hi] = band(estimate);
            lo <= exact && exact <= hi
        })
    }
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
    observed(roster, yard, station, lost, 0, |_, _, _, _| {})
}

fn observed(
    roster: Roster,
    yard: usize,
    station: Station,
    lost: usize,
    arm: usize,
    mut record: impl FnMut(usize, u64, u64, u64),
) -> Arm {
    let spec = &yards()[yard].spec;
    assert_eq!(station.servers(spec, 0).unwrap(), roster.design.servers);
    let initial = QueueOnly::open(spec, station, 0, lost).unwrap();
    roster
        .score(
            arm,
            (0..roster.count).map(|i| {
                let mut model = initial.clone();
                // The two inference arms still have independent addresses.
                // On each stream, also check every start against
                // the remaining-work construction at its actual capacity.
                let mut shadow = Reference::new(roster.design.servers - lost);
                roster.observe(arm, i, |at, service| {
                    let t = Tick::new(i64::try_from(at).unwrap());
                    let start = model.offer(t, DurationMs::new(service)).unwrap();
                    let wait = u64::try_from(start.get() - t.get()).unwrap();
                    assert_eq!(
                        wait,
                        shadow.wait(at, service),
                        "{} stream {arm} replication {i} at {at} ms, {lost} missing servers",
                        roster.design.name
                    );
                    record(i, at, service, wait);
                    wait
                })
            }),
        )
        .unwrap()
}

/// Only the two closed-form controls take this path. The independent
/// reference still supplies every reference observation. Also replay its
/// addresses on the real queue and check starts, without pooling streams.
fn exact_trial(
    roster: Roster,
    yard: usize,
    station: Station,
    law: &'static str,
    wait_seconds: f64,
    p_wait: f64,
) -> Trial {
    let reference = roster.reference();
    let mut checked_starts = [0; 2];
    let [model, replay] = [0, 1].map(|arm| {
        observed(roster, yard, station, 0, arm, |_, at, _, _| {
            checked_starts[arm] += u64::from(at >= roster.warmup);
        })
    });
    assert_eq!(replay.rows.len(), reference.rows.len());
    for (row, original) in replay.rows.iter().zip(&reference.rows) {
        assert_eq!(
            serde_json::to_value(row).unwrap(),
            serde_json::to_value(original).unwrap(),
            "{law} changed reference replication {}",
            original.address
        );
    }
    for (arm, starts) in [&model, &reference].into_iter().zip(checked_starts) {
        assert_eq!(
            starts,
            arm.rows.iter().map(|r| r.arrivals).sum::<u64>(),
            "{law} start coverage"
        );
    }
    decide(
        roster,
        model,
        reference,
        Some(Theory {
            law,
            wait_seconds,
            p_wait,
            checked_starts,
        }),
    )
}

// A predeclared conservative bound on the 95th t percentile (>= 199 df).
// Both arms use disjoint streams and replication means as sampling units.
fn interval(a: Estimate, b: Estimate) -> (f64, f64) {
    let delta = a.mean - b.mean;
    let half = 1.66 * a.se.hypot(b.se);
    (delta - half, delta + half)
}

fn compare(roster: Roster, yard: Arm, reference: Arm) -> Trial {
    decide(roster, yard, reference, None)
}

fn decide(roster: Roster, yard: Arm, reference: Arm, theory: Option<Theory>) -> Trial {
    let agrees = |metric: Metric, a: Estimate, b: Estimate, abs: f64, rel: f64| {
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
    };
    let probability_ok = agrees(
        Metric::Probability,
        yard.probability,
        reference.probability,
        0.02,
        0.,
    );
    let sampled_equivalent =
        agrees(Metric::Seconds, yard.seconds, reference.seconds, 120., 0.05) && probability_ok;
    // Operator ruling, 2026-12-28. Scale only the 5% term by the known
    // steady-state mean. Keep the measured contrast, both SEs, the
    // 120-second floor, the probability bound and the original verdict.
    let equivalent = match theory {
        Some(exact) => {
            let waits_ok = agrees(
                Metric::Seconds,
                yard.seconds,
                reference.seconds,
                margin(exact.wait_seconds),
                0.,
            );
            waits_ok && probability_ok && exact.covers(&yard) && exact.covers(&reference)
        }
        None => sampled_equivalent,
    };
    Trial {
        roster,
        yard,
        reference,
        theory,
        sampled_equivalent,
        equivalent,
    }
}

impl Trial {
    fn report(&self, label: &str) {
        let summarize = |arm: &Arm| {
            json!({
                "n": arm.rows.len(), "wait_seconds": arm.seconds, "p_wait": arm.probability,
                "seconds_band": band(arm.seconds), "probability_band": band(arm.probability),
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
            "theory": self.theory,
            "margin_seconds": margin(self.theory.map_or(self.reference.seconds.mean, |t| t.wait_seconds)),
            "sampled_margin_seconds": margin(self.reference.seconds.mean),
            "sampled_equivalent": self.sampled_equivalent,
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

    fn analytic(&self) {
        let theory = self
            .theory
            .expect("closed-form control requires both replays");
        assert!(theory.covers(&self.yard), "yard band misses {theory:?}");
        assert!(
            theory.covers(&self.reference),
            "reference band misses {theory:?}"
        );
        assert!(self.equivalent, "TA-4 contrast outside {theory:?}");
    }
}

fn receiving(lost: bool) -> &'static Trial {
    static CONTROL: OnceLock<Trial> = OnceLock::new();
    static PLANT: OnceLock<Trial> = OnceLock::new();
    let cache = if lost { &PLANT } else { &CONTROL };
    cache.get_or_init(|| {
        let roster = receiving_design();
        if lost {
            compare(
                roster,
                model(roster, 1, Station::Receiving, 1),
                receiving(false).reference.clone(),
            )
        } else {
            let (_, p, w) = erlang(
                RECEIVING.servers,
                (RECEIVING.per_day * MEAN) as f64 / DAY as f64,
            );
            exact_trial(roster, 1, Station::Receiving, "Erlang-C", w, p)
        }
    })
}

#[test]
fn po_yard_5_erlang_c_mmc() {
    let result = receiving(false);
    result.report("mm8");
    result.analytic();
}

#[test]
fn po_yard_5_pk_mg1() {
    let roster = SINGLE.freeze();
    // PASTA and Pollaczek-Khinchine for equal mass at T/2 and 3T/2.
    let t = MEAN as f64 / 1000.;
    let rate = SINGLE.per_day as f64 / 86_400.;
    let rho = rate * t;
    let w = rate * 1.25 * t * t / (2. * (1. - rho));
    assert!((w - 8100.).abs() < 1e-9);
    let result = exact_trial(
        roster,
        0,
        Station::Pool(ServerRole::InboundInspect),
        "Pollaczek-Khinchine",
        w,
        rho,
    );
    result.report("mg1");
    result.analytic();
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

/// Inventory immediately before each endpoint and the clipped integral
/// over [warmup, close). A completion at close still counts at that edge.
#[derive(Default, serde::Serialize)]
struct Inventory {
    initial: u64,
    final_count: u64,
    car_ms: u64,
}

impl Inventory {
    fn count(&mut self, r: Roster, arrival: u64, finish: u64) {
        let close = r.warmup + r.duration;
        self.initial += u64::from(arrival < r.warmup && finish >= r.warmup);
        self.final_count += u64::from(arrival < close && finish >= close);
        self.car_ms += finish.min(close).saturating_sub(arrival.max(r.warmup));
    }

    fn within(&self, duration: u64) -> bool {
        let delta = self.initial.abs_diff(self.final_count);
        delta <= 2 || u128::from(delta) * u128::from(duration) * 50 <= u128::from(self.car_ms)
    }
}

#[test]
fn endpoint_inventory_includes_carry_in_and_respects_half_open_edges() {
    let r = Roster {
        warmup: 10,
        duration: 100,
        ..RECEIVING.freeze()
    };
    let mut stock = Inventory::default();
    for (arrive, leave) in [(1, 10), (5, 20), (10, 110), (109, 140), (110, 111)] {
        stock.count(r, arrive, leave);
    }
    assert_eq!(
        (stock.initial, stock.final_count, stock.car_ms),
        (2, 2, 111)
    );
    stock.final_count += 2;
    assert!(stock.within(r.duration));
    stock.final_count += 1;
    assert!(!stock.within(r.duration));
    stock.car_ms = 150 * r.duration;
    assert!(stock.within(r.duration));
    stock.car_ms -= 1;
    assert!(!stock.within(r.duration));
    eprintln!(
        "Inventory at each edge includes a departure on that edge, excludes an arrival, and uses the exact two percent threshold"
    );
}

// Apply the *forbidden* post-run screen to a copy. Reuse the missing-server
// workload for an eight-server counterfactual, including all warm-up jobs.
// Keep the independent reference arm and the reported trial untouched.
fn with_endpoint_screen(r: Roster) -> Arm {
    let mut pairs: Vec<_> = (0..r.count)
        .map(|_| {
            (
                Reference::new(r.design.servers),
                Inventory::default(),
                Inventory::default(),
            )
        })
        .collect();
    let plant = observed(r, 1, Station::Receiving, 1, 0, |i, at, service, wait| {
        let (eight, yard, control) = &mut pairs[i];
        yard.count(r, at, at + wait + service);
        control.count(r, at, at + eight.wait(at, service) + service);
    });
    let mut admitted = Vec::new();
    let mut matched = 0;
    let mut observations = Vec::new();
    assert_eq!(plant.rows.len(), pairs.len());
    for (row, (_, yard, control)) in plant.rows.iter().zip(pairs) {
        let eligible = yard.within(r.duration);
        if eligible {
            admitted.push(*row);
        } else if control.within(r.duration) && yard.final_count > yard.initial {
            matched += 1;
        }
        observations
            .push(json!({"address":row.address,"seven":yard,"eight":control,"eligible":eligible}));
    }
    eprintln!(
        "TA-4 endpoints: {matched} matched controls in tolerance with growing seven-server backlog outside, {} of {} retained by invalid screen",
        admitted.len(),
        r.count
    );
    assert!(matched > 0, "no matched endpoint counterexample");
    assert_eq!(r.score(0, admitted).unwrap_err(), "incomplete roster");
    if let Some(dir) = std::env::var_os("FRR_YARD_OBSERVATIONS") {
        let file = std::fs::File::create_new(Path::new(&dir).join("screen.json")).unwrap();
        serde_json::to_writer(file, &observations).unwrap();
    }
    plant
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
    let plant = compare(roster, with_endpoint_screen(roster), roster.reference());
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
