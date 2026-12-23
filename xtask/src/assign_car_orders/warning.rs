//! BDX-0062. Evaluate precommit purchases and postcommit responses on the
//! same native Shortline books as order-timing. All values are synthetic
//! integer utility units. No forecast is inferred from the later inventory.
mod signal;
#[cfg(test)]
mod tests;

use super::{interventions, run_scenario_command, timing};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use signal::{BUY_MS, Channel, Driver, Forecast, PARTITIONS};
use std::{collections::BTreeMap, process::ExitCode};

const BASE: &[u8] = include_bytes!("../../../fixtures/shortline/car-orders.json");
const N: usize = 64;
const PAIRS: usize = N * N;
const LAW: [u16; 3] = [10, 3, 7];
type States = [i64; 3];

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Policy {
    mask: u8,
    encoding: u8,
}

impl Policy {
    /// Can be combined with a real opening observation for decide-order.
    /// No state, later report, value or pricing input is part of this rule.
    fn rule(self) -> Value {
        let action = |bit: u8| {
            if self.encoding & bit == 0 {
                "submit_now"
            } else {
                "defer_once"
            }
        };
        json!({"if_reported":action(1), "if_missing":action(2)})
    }

    // This projection, unlike the valuation table, can be handed to a desk.
    fn instruction(self, signal: &str) -> Value {
        json!({"signal":signal, "mask":self.mask, "rule":self.rule()})
    }
}

#[derive(Serialize)]
struct Row {
    policy: Policy,
    representative: u8,
    submitted_ms: [u8; 3],
    distinct_fills: [u8; 3],
    scenario_sha256: [String; 3],
    purchase_cost: i64,
    payoff: States,
    regret: States,
}

#[derive(Deserialize)]
struct World {
    mask: u8,
    encoding: u8,
    lag_ms: u8,
}

#[derive(Deserialize)]
struct Realization {
    world: World,
    scenario_sha256: String,
    submitted_ms: u8,
    distinct_fills: u8,
    actor: Value,
    batches: Value,
}

impl Realization {
    fn check(&self, receipts: &mut BTreeMap<String, Value>) -> Result<(), String> {
        let World {
            mask,
            encoding,
            lag_ms,
        } = self.world;
        if mask >= 16 || encoding >= 4 || lag_ms >= 3 {
            return Err("timing world outside the Shortline roster".into());
        }
        let visible = match (mask & 2, lag_ms) {
            (0, _) => "yard1",
            (_, 0) => "yard2",
            _ => "unreported",
        };
        let action = (encoding >> u8::from(visible == "unreported")) & 1;
        let command = if action == 0 {
            "submit_now"
        } else {
            "defer_once"
        };
        let rule = Policy { mask, encoding }.rule();
        if self.actor["input"]
            != json!({"observation":{"cursor_ms":0, "car_3":visible}, "rule":rule})
            || self.actor["decision"]
                != json!({"key":"shortline/order/101/opening",
                "policy_version":1, "cursor_ms":0, "action":command})
            || self.submitted_ms != action
        {
            return Err("opening action does not follow the delivered report".into());
        }
        let source = std::str::from_utf8(BASE).map_err(|e| e.to_string())?;
        let raw = interventions::order_input(source, mask, lag_ms, action)?;
        if self.scenario_sha256 != crate::ledger::sha256_hex(raw.as_bytes()) {
            return Err("timing evidence belongs to a different scenario".into());
        }
        // Two masks can fill the very same orders via different services.
        // Bind every attempt (including pending and replayed requests) to
        // the actual inventory, car, departure and debit at that instant.
        // A repeated input under an unreachable rule bit needs no new book.
        let receipt = match receipts.entry(self.scenario_sha256.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let (report, exit) = super::assign(raw.as_bytes())?;
                if exit != ExitCode::SUCCESS
                    || report["unique_order_count"] != 3
                    || report["requested_cars"] != 3
                {
                    return Err("incomplete standalone Shortline order book".into());
                }
                entry.insert(report)
            }
        };
        if receipt["batches"] != self.batches || receipt["assigned_cars"] != self.distinct_fills {
            return Err(format!(
                "order receipt mismatch for mask {mask}, encoding {encoding}, lag {lag_ms}"
            ));
        }
        Ok(())
    }
}

struct Market {
    rows: Vec<Row>,
    envelope: States,
}

impl Market {
    fn from_timing(mut census: Value) -> Result<Self, String> {
        if census["source_sha256"] != interventions::SOURCE {
            return Err("warning needs the original Shortline order source".into());
        }
        let traces: Vec<Realization> = serde_json::from_value(census["trajectories"].take())
            .map_err(|e| format!("order timing evidence: {e}"))?;
        if traces.len() != N * 3 {
            return Err("incomplete timing coverage".into());
        }
        let mut index = BTreeMap::new();
        let mut receipts = BTreeMap::new();
        for row in traces {
            row.check(&mut receipts)?;
            let World {
                mask,
                encoding,
                lag_ms,
            } = row.world;
            if index.insert((mask, encoding, lag_ms), row).is_some() {
                return Err("duplicate timing world".into());
            }
        }
        let mut rows = Vec::with_capacity(N);
        let mut aliases = BTreeMap::new();
        let mut envelope = [i64::MIN; 3];
        for mask in 0_u8..16 {
            let cost = [(1_u8, 50_i64), (2, 10), (4, 10), (8, 20)]
                .into_iter()
                .filter_map(|(bit, fee)| (mask & bit != 0).then_some(fee))
                .sum::<i64>();
            for encoding in 0..4 {
                // 192 unique in-range rows imply a complete rectangular table.
                let by_lag = [0, 1, 2].map(|lag| &index[&(mask, encoding, lag)]);
                let submitted_ms = by_lag.map(|r| r.submitted_ms);
                let payoff = by_lag.map(|r| {
                    100 * (i64::from(r.distinct_fills) - 2) - cost - 10 * i64::from(r.submitted_ms)
                });
                for (top, u) in envelope.iter_mut().zip(payoff) {
                    *top = (*top).max(u);
                }
                rows.push(Row {
                    policy: Policy { mask, encoding },
                    representative: *aliases.entry((mask, submitted_ms)).or_insert(encoding),
                    submitted_ms,
                    distinct_fills: by_lag.map(|r| r.distinct_fills),
                    scenario_sha256: by_lag.map(|r| r.scenario_sha256.clone()),
                    purchase_cost: cost,
                    payoff,
                    regret: [0; 3],
                });
            }
        }
        for row in &mut rows {
            row.regret = std::array::from_fn(|state| envelope[state] - row.payoff[state]);
        }
        Ok(Self { rows, envelope })
    }
}

impl Row {
    fn distinct(&self) -> bool {
        self.policy.encoding == self.representative
    }

    fn downside(&self, weights: States) -> i64 {
        (0..3)
            .filter(|&s| weights[s] > 0)
            .map(|s| self.regret[s])
            .max()
            .unwrap_or(0)
    }
}

// Keep the denominators from the experimental design. The largest product
// is 3 * u16::MAX * 20 histories times two u32 charges in tenths, below i64.
fn fraction(numerator: i64, denominator: i64) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn weighted(values: States, weights: States) -> i64 {
    values.into_iter().zip(weights).map(|(v, w)| v * w).sum()
}

struct Cell<'a> {
    weights: States,
    score: i64,
    ties: Vec<&'a Row>,
}

#[derive(Serialize)]
struct Fallback {
    worst_regret: i64,
    choice: Policy,
    ties: Vec<Policy>,
}

impl Cell<'_> {
    fn least_regret(&self) -> i64 {
        self.ties
            .iter()
            .map(|r| r.downside(self.weights))
            .min()
            .unwrap_or(0)
    }

    fn choose(&self, bound: i64) -> Option<&Row> {
        self.ties
            .iter()
            .copied()
            .filter(|r| r.downside(self.weights) <= bound)
            .min_by_key(|r| r.policy)
    }

    fn instruction(&self, class: &str, bound: i64) -> Result<Value, String> {
        let choice = self
            .choose(bound)
            .ok_or("no policy for a reachable signal")?;
        Ok(choice.policy.instruction(class))
    }

    fn evidence(&self, class: &str, bound: i64) -> Value {
        let chosen = self.choose(bound);
        json!({
            "class":class, "mass": self.weights.iter().sum::<i64>(),
            "state_weights":self.weights, "contribution":self.score,
            "ties":self.ties.iter().map(|r|r.policy).collect::<Vec<_>>(),
            "choice":chosen.map(|r| r.policy),
            "rule":chosen.map(|r|r.policy.rule()),
            "submitted_ms":chosen.map(|r| r.submitted_ms),
            "regret":chosen.map(|r| r.regret),
        })
    }
}

impl Market {
    fn fixed(&self, weights: States) -> Cell<'_> {
        let mut best = Cell {
            weights,
            score: i64::MIN,
            ties: Vec::new(),
        };
        let reachable = weights != [0; 3];
        for row in &self.rows {
            let score = weighted(row.payoff, weights);
            if score > best.score {
                best.score = score;
                best.ties.clear();
            }
            if reachable && score == best.score && row.distinct() {
                best.ties.push(row);
            }
        }
        best
    }

    fn robust(&self) -> Result<Fallback, String> {
        let cost = |r: &Row| r.downside([1; 3]);
        let best = self.rows.iter().map(cost).min().ok_or("empty market")?;
        let ties: Vec<_> = self
            .rows
            .iter()
            .filter(|r| r.distinct() && cost(r) == best)
            .map(|r| r.policy)
            .collect();
        Ok(Fallback {
            worst_regret: best,
            choice: *ties.first().ok_or("no robust policy")?,
            ties,
        })
    }

    fn cells(&self, weights: States, channel: &Channel) -> Vec<Cell<'_>> {
        (0..channel.names.len())
            .map(|col| {
                self.fixed(std::array::from_fn(|s| {
                    weights[s] * channel.frequencies[s][col]
                }))
            })
            .collect()
    }

    /// Evaluate every encoded pair, including aliases, before grouping the
    /// maximizers. Three-way revelation uses the separable cell bound.
    fn optimum(&self, cells: &[Cell<'_>]) -> Result<i64, String> {
        let total = cells.iter().map(|c| c.score).sum();
        if let [left, right] = cells {
            let right_values: Vec<_> = self
                .rows
                .iter()
                .map(|r| weighted(r.payoff, right.weights))
                .collect();
            let mut best = i64::MIN;
            let mut count = 0;
            for r in &self.rows {
                let prefix = weighted(r.payoff, left.weights);
                for v in &right_values {
                    best = best.max(prefix + v);
                    count += 1;
                }
            }
            if count != PAIRS || best != total {
                return Err("binary mapping coverage or optimum differs".into());
            }
        }
        Ok(total)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Study {
    source_sha256: String,
    law: Option<[u16; 3]>,
    driver: Driver,
    fee_tenths: Vec<Option<u32>>,
    latency_tenths: u32,
    mapping_budget: usize,
}

impl Study {
    fn calibration(forecast: Forecast) -> Self {
        let count = match forecast {
            Forecast::Blind => 1,
            Forecast::Full => 3,
            _ => 2,
        };
        Self {
            source_sha256: interventions::SOURCE.into(),
            law: Some(LAW),
            driver: Driver::calibration(forecast),
            fee_tenths: vec![Some(0); count],
            latency_tenths: 0,
            mapping_budget: PAIRS,
        }
    }

    fn compare(&self, market: &Market) -> Result<Value, String> {
        if self.source_sha256 != interventions::SOURCE {
            return Err("study requires original Shortline scenario digest".into());
        }
        let channel = self.driver.channel()?;
        let count = channel.names.len();
        if self.law == Some([0; 3]) {
            return Err("empty probability law".into());
        }
        let required = match count {
            _ if self.law.is_none() => N,
            1 => N,
            2 => PAIRS,
            _ => 3 * N,
        };
        if self.mapping_budget < required || market.rows.len() != N {
            return Ok(
                json!({"status":"unresolved","reason":"incomplete_coverage","required":required}),
            );
        }
        let Some(law) = self.law else {
            let fallback = market.robust()?;
            return Ok(
                json!({"status":"support_only", "criterion":"worst_regret", "fallback":fallback,
                    "recommendation":[fallback.choice.instruction("none")]}),
            );
        };
        let weights = law.map(i64::from);
        let mass: i64 = weights.iter().sum();
        let blind = market.fixed(weights);
        let fallback = blind.evidence("none", blind.least_regret());
        let act_now = blind.instruction("none", blind.least_regret())?;
        if let Some(reason) = channel.unavailable {
            return Ok(json!({"status":"unavailable","reason":reason,"buy":false,
                "value":fraction(blind.score,mass),"fallback":fallback, "recommendation":[act_now]}));
        }
        if self.fee_tenths.len() != count {
            return Err("one price is required for each signal class".into());
        }
        let cells = market.cells(weights, &channel);
        let mut price = 0;
        for (cell, cost) in cells.iter().zip(&self.fee_tenths) {
            let size: i64 = cell.weights.iter().sum();
            if size == 0 {
                continue;
            }
            let Some(fee) = cost else {
                return Ok(json!({"status":"unresolved","reason":"unpriced_branch"}));
            };
            price += size * i64::from(*fee);
        }
        let value = market.optimum(&cells)?;
        let denom = mass * channel.scale;
        let gross = value - blind.score * channel.scale;
        let ceiling = 10 * gross - denom * i64::from(self.latency_tenths);
        let net = ceiling - price;
        let bound = cells
            .iter()
            .map(Cell::least_regret)
            .max()
            .ok_or("empty signal")?;
        let rows: Vec<_> = cells
            .iter()
            .zip(channel.names)
            .map(|(cell, name)| cell.evidence(name, bound))
            .collect();
        let recommendation = if net > 0 {
            cells
                .iter()
                .zip(channel.names)
                .filter(|(cell, _)| cell.weights != [0; 3])
                .map(|(cell, name)| cell.instruction(name, bound))
                .collect::<Result<Vec<_>, _>>()?
        } else {
            vec![act_now]
        };
        Ok(json!({
            "status":"compared", "fallback":fallback, "classes":rows,
            "recommendation":recommendation,
            "comparisons":required, "separable":count==3, "worst_regret":bound,
            "scale":channel.scale, "frequency":channel.frequencies, "buy":net>0,
            "value":fraction(value,denom), "act_now":fraction(blind.score,mass),
            "full_information":fraction(weighted(market.envelope, weights),mass),
            "gross_gain":fraction(gross,denom), "fee":fraction(price,10*denom),
            "fee_ceiling":fraction(ceiling,10*denom), "net_gain":fraction(net,10*denom),
            "chosen_value":fraction(10*blind.score*channel.scale+net.max(0),10*denom),
        }))
    }
}

fn crossing(market: &Market) -> Vec<Value> {
    // Twice the expected utility is a line a + b*p2 on [0, 1/2].
    // An upper-envelope change must occur at an intersection. Test each
    // rational candidate against the entire field, including exact ties.
    let lines: Vec<_> = market
        .rows
        .iter()
        .filter(|r| r.distinct())
        .map(|r| {
            let [u0, u1, u2] = r.payoff;
            (r.policy, u0 + u1, 2 * (u2 - u1))
        })
        .collect();
    let mut changes = Vec::new();
    for (i, &(_, ai, bi)) in lines.iter().enumerate() {
        for &(_, aj, bj) in &lines[i + 1..] {
            let (mut n, mut d) = (aj - ai, bi - bj);
            if d < 0 {
                (n, d) = (-n, -d);
            }
            if n <= 0 || 2 * n >= d || changes.iter().any(|&(x, y)| n * y == d * x) {
                continue;
            }
            let score = ai * d + bi * n;
            if lines.iter().all(|&(_, a, b)| a * d + b * n <= score) {
                let (mut x, mut y) = (n, d);
                while y != 0 {
                    (x, y) = (y, x % y);
                }
                changes.push((n / x, d / x));
            }
        }
    }
    changes.sort_by(|&(a, b), &(c, d)| (a * d).cmp(&(c * b)));
    changes
        .into_iter()
        .map(|(n, d)| {
            let optimum = market.fixed([d, d - 2 * n, 2 * n]);
            json!({"p2":fraction(n,d), "optimum":optimum.evidence("none",optimum.least_regret()),
               "value":fraction(optimum.score,2*d)})
        })
        .collect()
}

fn compare_calibration(market: &Market) -> Result<Value, String> {
    let mut partitions = Vec::new();
    let mut least = Vec::new();
    let mut classes = usize::MAX;
    for kind in PARTITIONS {
        let study = Study::calibration(kind);
        let result = study.compare(market)?;
        if result["status"] != "compared" {
            return Err("incomplete partition comparison".into());
        }
        let size = study.fee_tenths.len();
        if result["value"] == result["full_information"] && size <= classes {
            if size < classes {
                least.clear();
            }
            classes = size;
            least.push(kind);
        }
        partitions.push(json!({"driver":study.driver,"result":result}));
    }
    let mut warnings = Vec::new();
    for q in [10, 12, 15, 16, 18, 19, 20] {
        let mut study = Study::calibration(Forecast::LateWarning {
            sensitivity: q,
            specificity: q,
        });
        study.fee_tenths.fill(Some(150));
        warnings.push(json!({"study":study,"result":study.compare(market)?}));
    }
    let mut sensitivity = Vec::new();
    for k in 0..=10 {
        let weights = [10, 10 - k, k];
        let best = market.fixed(weights);
        sensitivity.push(json!({"weights":weights,"value":fraction(best.score,20),
                "optimum":best.evidence("none",best.least_regret())}));
    }
    Ok(
        json!({"law":LAW,"partitions":partitions,"least_classes":classes,
              "least_informative":least,"warnings":warnings,"late_mass":sensitivity,
              "switches":crossing(market),"support_only":market.robust()?}),
    )
}

fn evaluate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let study = if bytes == BASE {
        None
    } else {
        let request: Study = serde_json::from_slice(bytes)
            .map_err(|_| "expected the frozen Shortline scenario or a warning study")?;
        let mut raw = serde_json::from_slice::<Value>(bytes).map_err(|e| e.to_string())?;
        if let Some(object) = raw.as_object_mut() {
            object.entry("law").or_insert(Value::Null);
        }
        if raw != json!(request) {
            return Err("use the named warning study fields".into());
        }
        Some(request)
    };
    let mut out = json!({"schema":"frr.shortline-report-warning/v1", "scope":"evaluator_only",
        "reality":"no-claim", "unit":"synthetic_utility", "source_sha256":interventions::SOURCE,
        "purchase_ms":BUY_MS, "order":["signal_delivery","investment","opening_stock","submission"],
        "bits":{"F":1,"S":2,"E":4,"L":8}, "tie_break":["least_worst_regret","mask","encoding"]});
    let market = match timing::census().and_then(Market::from_timing) {
        Ok(m) => m,
        Err(reason) => {
            out["result"] = json!({"status":"unresolved","reason":reason});
            return Ok((out, ExitCode::FAILURE));
        }
    };
    out["envelope"] = json!(market.envelope);
    out["policies"] = json!(market.rows);
    if let Some(study) = study {
        out["result"] = study.compare(&market)?;
        out["study"] = json!(study);
    } else {
        out["calibration"] = compare_calibration(&market)?;
    }
    Ok((out, ExitCode::SUCCESS))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("report-warning", args, evaluate)
}
