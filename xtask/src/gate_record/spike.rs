//! M0 GATE-KERN-1. The queue is the T-KERN-1 subject. Task, fiber and
//! stepper rows measure the counterfactual layouts (BD-0057, targets.queue).
use super::{Decision, Evidence, Json, Rule, json};
use std::{collections::BTreeSet, fmt::Write};
mod purity;
mod throughput;

pub(super) const RULE: Rule = Rule {
    gate: "GATE-KERN-1",
    key: "m0-spike",
    filer: "BD-0059",
    kind: "Performance",
    owner: "§15.22 GATE-KERN-1",
    owner_row: "| GATE-KERN-1 (was B2 GATE-KERN-01, amended C-B2-04) | T-KERN-1: ≤ 1 µs/event on the subdivision world and ≤ 2 µs on synthetic continental (≤ 72 min/sim-year) | M0 spike, M1 exit | Below 5×10⁵ events/s: redesign queue and layout before feature work |\n",
    criterion: "T-KERN-1: ≤ 1 µs/event on the subdivision world and ≤ 2 µs on synthetic continental (≤ 72 min/sim-year)",
    judge,
};

fn hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn require(condition: bool, why: &str) -> Result<(), String> {
    condition.then_some(()).ok_or_else(|| why.to_owned())
}

const INTRO: &str = "TARGET for the queue on the subdivision world is ≤ 1 µs/event. The continental floor is ≤ 2 µs/event, with a 1.1 µs/event target. Below 500000 events/s on any queue world, redesign the queue and layout before feature work. Task, fiber and SoA show alternative layouts.\n\nHYPOTHESIS under MF-4. At 5900000 events/day, 2 µs/event costs 11.8 s/day or 71.8 min/year. The 40 min/year budget implies 1.114 µs/event. Positive time differences mean slower than the reference. Contended receipts are diagnostic only.";

#[derive(Default)]
struct Outcomes {
    usable: bool,
    slow: bool,
    redesign: bool,
    noisy_trigger: bool,
}

impl Outcomes {
    fn observe(&mut self, decision: &mut Decision, path: &str, b: throughput::Batch) {
        let host = &b.host;
        if !self.usable || decision.host.is_none() {
            decision.host = Some(
                json!({"host":host.host,"scheduled_cores":host.scheduled_cores,"load_milli":b.peak}),
            );
        }
        self.usable |= !b.contended;
        let _ = writeln!(
            decision.summary,
            "\n\n### {}\n\n{} on cores {}, peak load {} milli, host-contended {}. Spin median {} ps/event. Build sha256:{}.\n",
            path, host.host, host.applied_affinity, b.peak, b.contended, b.delta_ps, b.build
        );
        decision.inputs.push(format!("sha256:{}", b.build));
        for trial in b.trials {
            let n = trial.n;
            let ns = trial.core_ns;
            let queue = trial.variant == "queue";
            let trigger = ns > n * 2000;
            let meets = match trial.name.as_str() {
                "subdivision" => ns <= n * 1000,
                "continental" => ns <= n * 2000,
                _ => true,
            };
            if queue && b.contended {
                self.noisy_trigger |= trigger;
            } else if queue {
                self.slow |= !meets;
                self.redesign |= trigger;
            }
            let us = ns as f64 / n as f64 / 1000.;
            let eps = n as f64 * 1e9 / ns as f64;
            let budget = 2400e6 / (365. * 5_900_000.);
            let delta = us - budget;
            decision.figures.push(json!({
                "path":path,"world":trial.name,"variant":trial.variant,"events":n,
                "core_ns":ns,"wall_ns":trial.wall_ns,"us_per_event":us,"events_per_second":eps,
                "margin_to_floor_us":us-2.0,"margin_to_1_1_us":us-1.1,
                "margin_to_40_min_us":delta,"margin_to_target_us":(delta*100.).round()/100.,
                "at_most_1_us":ns<=n*1000,"at_most_2_us":ns<=n*2000,
                "at_most_1_1_us":ns<=n*1100,"below_500k":trigger,"decisive":queue && !b.contended,
                "host":host.host,"affinity":host.applied_affinity,"scheduled_cores":host.scheduled_cores,
                "load_milli":trial.load,"peak_load_milli":b.peak,"host_contended":b.contended,
                "spin_median_delta_ps":b.delta_ps,"build_sha256":b.build,"workload_digest":trial.digest,
            }));
            let mut measured = json!({"name":format!("{}/{} µs/event",trial.name,trial.variant),
                "value":format!("{ns}/{}",n*1000)});
            if queue && !b.contended && trial.name != "region" {
                measured["threshold"] = json!(if trial.name == "subdivision" {
                    "1"
                } else {
                    "2"
                });
                measured["comparator"] = json!("<=");
            }
            decision.measured.push(measured);
            let _ = writeln!(
                decision.summary,
                "- {} {} ({}) measured {us:.6} µs/event and {eps:.3} events/s. Δ1 {:+.4}, Δ2 {:+.4}, Δ1.1 {:+.4}, Δ40 min {delta:+.2} µs/event. Below 500000 events/s {}. Load {} milli.",
                trial.name,
                trial.variant,
                trial.digest,
                us - 1.,
                us - 2.,
                us - 1.1,
                trigger,
                trial.load
            );
        }
    }
}

fn judge(e: &mut Evidence) -> Decision {
    let mut d = Decision {
        verdict: "fail",
        reason: Some("invalid-evidence"),
        scope: "T-KERN-1/m0-spike".into(),
        summary: INTRO.into(),
        inputs: throughput::CARDS
            .iter()
            .map(|c| format!("blake3:{}", c.3))
            .collect(),
        figures: Vec::new(),
        measured: Vec::new(),
        host: None,
    };
    let mut outcomes = Outcomes::default();
    let mut revisions = BTreeSet::new();
    let (mut timing, mut purity) = (0, 0);
    for r in &e.receipts {
        revisions.insert(r.field("commit"));
        let checked = match r.field("bead") {
            "BD-0057" => {
                timing += 1;
                r.producer("schema", "frr.t-kern-1.spike.receipt/1")
                    .and_then(throughput::validate)
                    .map(|batch| outcomes.observe(&mut d, &r.path, batch))
            }
            "BD-0058" => {
                purity += 1;
                purity::validate(r).map(|count| {
                    let _ = writeln!(
                        d.summary,
                        "\nPO-KERN-2 passed across {count} production selections."
                    );
                })
            }
            _ => Err("unrelated receipt".into()),
        };
        if let Err(rule) = checked {
            e.invalid.push(json!({"path":r.path,"rule":rule}));
        }
    }
    let mixed = revisions.len() > 1;
    if mixed {
        e.reject("commit", "throughput and purity revisions differ")
    }
    if timing == 0 {
        e.reject("BD-0057", "missing throughput receipt")
    }
    if purity == 0 {
        e.reject("BD-0058", "missing PO-KERN-2 receipt")
    }
    if !e.invalid.is_empty() || !e.unresolved.is_empty() {
        return d;
    }
    if outcomes.noisy_trigger {
        d.summary.push_str(
            "\nA contended queue sample fell below 500000 events/s. It does not decide redesign.\n",
        );
    }
    (d.verdict, d.reason) = if !outcomes.usable {
        d.summary
            .push_str("\nRerun BD-0057 on an uncontended scheduled allocation.\n");
        ("fail", Some("host-contended"))
    } else if outcomes.redesign {
        d.summary
            .push_str("\nRedesign the queue and layout before feature work.\n");
        ("fail-redesign", None)
    } else if outcomes.slow {
        d.summary.push_str(
            "\nThe subdivision floor failed. No redesign trigger fired on an uncontended run.\n",
        );
        ("fail-floor", None)
    } else {
        d.summary
            .push_str("\nBoth floors met. No redesign required.\n");
        ("pass", None)
    };
    d
}
