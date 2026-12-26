//! BD-0081.3. Bounded observation on the real scheduler, admission ledgers
//! and native compartment. The daemon gate belongs to BD-0168.
#![cfg(test)]
use crate::admission::AdmissionMetrics;
use frr_core::Digest;
use serde_json::{Value, json};
use std::{
    env,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

mod manifest;
mod mutations;
mod restart;
mod schedule;
mod tests;

// Shared with the RT-3 schedule observer in this test build.
pub(crate) fn queue(metrics: &AdmissionMetrics, admitted: usize) -> Value {
    json!({"depth":metrics.occupancy.queued,"age_ms":metrics.queue_age_ms_max,
        "admitted":admitted,"refused":metrics.total_refusals})
}

pub(crate) fn worker(held: usize, after: usize) -> Value {
    json!({"permits_held":held,"permits_released_at_retirement":held.checked_sub(after),
        "permits_remaining":after})
}

fn write(path: &Path, data: &Value) {
    let mut f =
        File::create_new(path).unwrap_or_else(|e| panic!("fresh evidence {}: {e}", path.display()));
    writeln!(f, "{data}").unwrap();
    f.sync_all().unwrap();
}

fn output_dir() -> PathBuf {
    env::var_os("FRR_BATTERY_DIR").map_or_else(crate::native_store::tests::directory, PathBuf::from)
}

fn digest(data: &Value) -> String {
    Digest::hash(&serde_json::to_vec(data).unwrap()).to_string()
}

// No successful item can erase a prior failure. Retain the replay inputs
// before raising an assertion, including for direct libtest invocations.
fn retain(dir: &Path, item: &Value) -> Value {
    let bundle = json!({"schema":"frr.ballast.replay/1","scenario":item["scenario"],
        "seed":item["seed"],"step":item["failure"],"schedule_trace_digest":item["schedule_trace_digest"],
        "last_verified_checkpoint":item["checkpoint"], "first_divergent_key":item["key"],
        "replay":item["replay"]});
    let name = format!("failure-{}.json", digest(&bundle));
    let path = dir.join(&name);
    if path.exists() {
        assert_eq!(
            serde_json::from_reader::<_, Value>(File::open(path).unwrap()).unwrap(),
            bundle
        );
    } else {
        write(&path, &bundle);
    }
    eprintln!("BD-0081.3 retained {name} {bundle}");
    json!({"path":name,"bundle":bundle})
}

fn evidence(item: &Value) -> bool {
    let q = &item["queue"];
    let w = &item["worker"];
    let r = &item["restart"];
    ["depth", "age_ms", "admitted", "refused"]
        .iter()
        .all(|k| q[*k].is_u64())
        && q["admitted"].as_u64().is_some_and(|n| n > 0)
        && w["permits_held"].as_u64().is_some_and(|n| n > 0)
        && w["permits_held"] == w["permits_released_at_retirement"]
        && w["permits_remaining"] == 0
        && (item.get("native").is_none()
            || (w["scope"] == "process_local_dispatch"
                && w["retirement"] == "writer_reaped"
                && w["writer_pid"].as_u64().is_some_and(|pid| pid > 0)
                && w["writer_pid"] == item["native"]["pid"]
                && item["native"]["signal"] == 9))
        && ["before", "after"].iter().all(|k| {
            let s = &item["store"][*k];
            s["heads"]
                .as_array()
                .is_some_and(|h| !h.is_empty() && h.iter().all(|v| v.is_string()))
                && s["idempotency_rows"].is_u64()
                && s["reservations"].is_u64()
        })
        && r.get("cut").is_some()
        && r["reopen"].is_string()
        && r["obligations_resolved"].is_boolean()
}

struct Report {
    dir: PathBuf,
    manifest: Value,
    items: Vec<Value>,
    failures: Vec<Value>,
}

impl Report {
    fn new(dir: &Path, native: bool) -> Self {
        Self {
            dir: dir.into(),
            manifest: manifest::load(native),
            items: vec![],
            failures: vec![],
        }
    }

    fn add(&mut self, row: &Value, mut item: Value) {
        item["scenario"] = row["id"].clone();
        for field in [
            "seeds",
            "bounds",
            "trace_classes",
            "crash_cuts",
            "mutations",
        ] {
            item[field] = row[field].clone();
        }
        if item["failure"].is_null() {
            let failure = if !evidence(&item) {
                Some("incomplete_evidence")
            } else if item["restart"]["obligations_resolved"] != true
                || item["store"]["after"]["reservations"] != 0
            {
                Some("lost_obligation")
            } else if item["publication_verified"] != true {
                Some("orphan_publication")
            } else if item["fence_verified"] != true {
                Some("fence_violation")
            } else {
                None
            };
            item["failure"] = json!(failure);
        }
        if !item["failure"].is_null() {
            self.failures.push(retain(&self.dir, &item));
        }
        self.items.push(item);
    }

    fn finish(self, other: Value) -> Value {
        let mut seeds = 0;
        for row in self.manifest["scenarios"].as_array().unwrap() {
            let entries: Vec<_> = self
                .items
                .iter()
                .filter(|e| e["scenario"] == row["id"])
                .collect();
            for seed in manifest::seeds(row) {
                seeds += 1;
                let count = entries.iter().filter(|e| e["root_seed"] == seed).count();
                assert!(
                    count > 0
                        && count as u64
                            <= row["bounds"]["max_schedules_per_seed"].as_u64().unwrap(),
                    "missing/out of bounds seed {seed} in {}",
                    row["id"]
                );
            }
            for class in row["trace_classes"].as_array().unwrap() {
                assert!(
                    entries.iter().any(|e| e["trace_class"] == *class),
                    "unwitnessed {class} in {}",
                    row["id"]
                );
            }
            for e in entries {
                assert!(row["seeds"].as_array().unwrap().contains(&e["root_seed"]));
                assert!(
                    row["trace_classes"]
                        .as_array()
                        .unwrap()
                        .contains(&e["trace_class"])
                );
                assert!(e["steps"].as_u64().is_some_and(|n| n>0 && n<=row["bounds"]["max_steps"].as_u64().unwrap()));
            }
        }
        let count = |key: &str| self.items.iter().filter(|e| e["failure"] == key).count();
        let src = if self.manifest["repetitions"].is_u64() {
            manifest::RESTART
        } else {
            manifest::SCHEDULE
        };
        let trace: Vec<_> = self
            .items
            .iter()
            .map(|i| &i["schedule_trace_digest"])
            .collect();
        eprintln!(
            "{} seeds={seeds} schedules={} bounds={}",
            self.manifest["schema"],
            self.items.len(),
            self.manifest["scenarios"][0]["bounds"]
        );
        json!({"schema":"frr.ballast.run/1","manifest":self.manifest,
            "manifest_blake3":Digest::hash(src.as_bytes()).to_string(),
            "bounds":self.manifest["scenarios"][0]["bounds"],
            "seed_count":seeds,"executed":self.items.len(),"trace_digest":digest(&json!(trace)),
            "lost_obligations":count("lost_obligation"),"orphan_publications":count("orphan_publication"),
            "fence_violations":count("fence_violation"),"passed":self.failures.is_empty(),
            "failures":self.failures,"items":self.items,"additional":other})
    }
}
