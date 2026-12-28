//! BD-0101, TA-4 reference. This module is also compiled and tested by
//! frr-harness on its own, without the yard, generator or xtask.
//! Time below is integer milliseconds. Each visit is addressed by
//! (fixture, arm, replication, ordinal) before either model sees it.
use frr_harness::tier::{NamedFixture, Tier};
use serde::Serialize;
use std::collections::BTreeMap;

pub const DAY: u64 = 86_400_000;
pub const MEAN: u64 = DAY / 10;
pub const COUNT: usize = 256;
pub const DURATION: u64 = 180 * DAY;

#[derive(Clone, Copy, Debug, Serialize)]
pub enum Service {
    Exponential,
    TwoPoint,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Design {
    pub name: &'static str,
    pub servers: usize,
    pub per_day: u64,
    pub law: Service,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Roster {
    pub design: Design,
    pub warmup: u64,
    pub duration: u64,
    pub reference_sojourn_ms: u64,
    pub seeds: [u64; 2],
    pub count: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Row {
    pub address: u64,
    pub arrivals: u64,
    pub waiting_at_close: u64,
    pub unfinished_at_close: u64,
    pub followed: u64,
    pub total_wait: u64,
    pub positive: u64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Estimate {
    pub mean: f64,
    pub se: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Arm {
    pub rows: Vec<Row>,
    pub seconds: Estimate,
    pub probability: Estimate,
}

#[derive(Clone, Copy)]
pub enum Metric {
    Seconds,
    Probability,
}

impl NamedFixture for Metric {
    fn fixture_id(&self) -> &'static str {
        match self {
            Self::Seconds => "mean wait (s)",
            Self::Probability => "P(wait > 0)",
        }
    }
}

pub struct Scores<'a>(pub &'static str, pub &'a Arm);

impl Tier<Metric> for Scores<'_> {
    fn name(&self) -> &'static str {
        self.0
    }
    fn evaluate(&self, m: &Metric) -> Result<f64, String> {
        Ok(match m {
            Metric::Seconds => self.1.seconds.mean,
            Metric::Probability => self.1.probability.mean,
        })
    }
}

// Independent FCFS construction using the sorted remaining-work vector
// (Kiefer-Wolfowitz), not absolute service slots or a completion calendar.
pub struct Reference {
    last: u64,
    load: Vec<u64>,
}

impl Reference {
    pub fn new(c: usize) -> Self {
        assert!(c > 0);
        Self {
            last: 0,
            load: vec![0; c],
        }
    }

    pub fn wait(&mut self, arrival: u64, service: u64) -> u64 {
        let elapsed = arrival.checked_sub(self.last).expect("arrival order");
        self.last = arrival;
        for w in &mut self.load {
            *w = w.saturating_sub(elapsed);
        }
        let wait = self.load[0];
        self.load[0] = wait.checked_add(service).expect("workload overflow");
        self.load.sort_unstable();
        wait
    }
}

// SplitMix64 keyed by the predeclared stream and draw index. Two separate
// counters per arrival keep the service law from moving the arrival stream.
fn word(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn exponential(bits: u64, mean: f64) -> u64 {
    let u = ((bits >> 12) as f64 + 0.5) / (1u64 << 52) as f64;
    (-u.ln() * mean).round().max(1.0) as u64
}

impl Design {
    fn jobs(&self, address: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        let mut t = 0;
        (0..).map(move |i: u64| {
            assert!(i < 1 << 31, "replication stream exhausted");
            let pair = address.checked_add(i * 2).unwrap();
            t += exponential(word(pair), DAY as f64 / self.per_day as f64);
            let draw = word(pair + 1);
            let service = match self.law {
                Service::Exponential => exponential(draw, MEAN as f64),
                Service::TwoPoint => {
                    if draw & 1 == 0 {
                        MEAN / 2
                    } else {
                        MEAN * 3 / 2
                    }
                }
            };
            (t, service)
        })
    }

    pub fn freeze(self) -> Roster {
        assert!(self.servers > 0 && self.per_day > 0 && self.per_day < 10 * self.servers as u64);
        // Reserve disjoint 2^32-draw ranges per replication. Pilot is a
        // separate stream, excluded from both arms and all comparisons.
        let base = word(
            self.name
                .bytes()
                .fold(1u64, |h, b| h.wrapping_mul(257).wrapping_add(u64::from(b))),
        ) & 0xffff_0000_0000_0000;
        let mut sim = Reference::new(self.servers);
        let pilot = self
            .jobs(base)
            .take(50_000)
            .map(|(a, s)| sim.wait(a, s) + s)
            .sum::<u64>()
            .div_ceil(50_000);
        Roster {
            design: self,
            warmup: (20 * pilot).max(48 * 3_600_000),
            duration: DURATION.max(50 * pilot),
            reference_sojourn_ms: pilot,
            seeds: [base | (1 << 44), base | (2 << 44)],
            count: COUNT,
        }
    }
}

impl Roster {
    fn address(&self, arm: usize, i: usize) -> u64 {
        self.seeds[arm] | ((i as u64) << 32)
    }

    pub fn observe(&self, arm: usize, i: usize, mut wait: impl FnMut(u64, u64) -> u64) -> Row {
        let address = self.address(arm, i);
        let close = self.warmup + self.duration;
        let mut r = Row {
            address,
            arrivals: 0,
            waiting_at_close: 0,
            unfinished_at_close: 0,
            followed: 0,
            total_wait: 0,
            positive: 0,
        };
        for (at, service) in self.design.jobs(address).take_while(|&(t, _)| t < close) {
            let w = wait(at, service);
            if at < self.warmup {
                continue;
            }
            r.arrivals += 1;
            r.waiting_at_close += u64::from(at + w >= close);
            r.unfinished_at_close += u64::from(at + w + service >= close);
            // FCFS fixes every start on admission. Follow it even beyond
            // the right endpoint, never substituting censored zero waits.
            r.followed += 1;
            r.total_wait += w;
            r.positive += u64::from(w > 0);
        }
        r
    }

    pub fn reference(&self) -> Arm {
        let rows = (0..self.count).map(|i| {
            let mut q = Reference::new(self.design.servers);
            self.observe(1, i, |a, s| q.wait(a, s))
        });
        self.score(1, rows).unwrap()
    }

    pub fn score(
        &self,
        arm: usize,
        rows: impl IntoIterator<Item = Row>,
    ) -> Result<Arm, &'static str> {
        let mut seen = BTreeMap::new();
        for r in rows {
            if seen.insert(r.address, r).is_some() {
                return Err("duplicate replication");
            }
        }
        if seen.len() != self.count || self.count < 200 {
            return Err("incomplete roster");
        }
        let mut rows = Vec::with_capacity(self.count);
        for i in 0..self.count {
            let r = seen
                .remove(&self.address(arm, i))
                .ok_or("wrong replication address")?;
            if r.arrivals == 0
                || r.followed != r.arrivals
                || r.positive > r.arrivals
                || r.waiting_at_close > r.unfinished_at_close
                || r.unfinished_at_close > r.arrivals
            {
                return Err("incomplete follow-up");
            }
            rows.push(r);
        }
        let estimate = |metric: fn(&Row) -> u64, scale: f64| {
            let n = rows.len() as f64;
            let y = |r: &Row| metric(r) as f64 / (scale * r.arrivals as f64);
            let mean = rows.iter().map(y).sum::<f64>() / n;
            let var = rows.iter().map(|r| (y(r) - mean).powi(2)).sum::<f64>() / (n - 1.0);
            Estimate {
                mean,
                se: (var / n).sqrt(),
            }
        };
        Ok(Arm {
            seconds: estimate(|r| r.total_wait, 1000.),
            probability: estimate(|r| r.positive, 1.),
            rows,
        })
    }
}
