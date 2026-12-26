//! Planted producer captures for boundary tests only. All files are
//! indexed with the real ledger writer in a private test directory.
use crate::common::{self, file, put, read};
use serde_json::{Value as Json, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
use xtask::{deps::Topology, ledger};

pub const KEY: &str = "registries/gate_keys/GATE-KERN-1.toml";
pub const PERF: &str = "docs/delivery/receipts/BD-0057/2026-12-26-t_kern_1_spike.json";
pub const SECOND: &str = "docs/delivery/receipts/BD-0057/2026-12-26-another.json";
pub const PURE: &str = "docs/delivery/receipts/BD-0058/2026-12-26-po_kern_2_spike.json";
pub const RECORD: &str = "docs/delivery/gates/GATE-KERN-1/2026-12-26-m0-spike.md";

fn host(result: Json, busy: bool) -> Json {
    json!({"schema":"frr.t-kern-1.spike/1","label":"HYPOTHESIS","reality":"no-claim",
        "debug_assertions":false,"host":{"host":"planted-example","declared":"cores=2-3,8",
            "pinning":"Enforced","scheduled_cores":3,"applied_affinity":"2-3,8"},
        "load_milli":[500,if busy {3001} else {3000}],"host_contended":busy,"result":result})
}

pub fn calibration(delta: i64, busy: bool) -> Json {
    let pairs = (0..9)
        .map(|i| {
            json!({"null_ns":3800000,"spin_ns":3800000+delta*3800/1000,
       "delta_ps":delta,"spin_first":i%2==1})
        })
        .collect::<Vec<_>>();
    json!({"within_band":true,"capture":host(json!({"workload_digest":cards()[0].3,"events":3800,
        "pairs":pairs,"median_delta_ps":delta,"within_band":true}),busy)})
}

fn cards() -> [(&'static str, u64, u64, &'static str); 3] {
    [
        (
            "subdivision",
            40,
            3800,
            "04e6b9013e59ab25340f16534af8f13f0ed815930b3c8402e14c06a72e3fdded",
        ),
        (
            "region",
            10527,
            1000000,
            "74b74ffdccbb9a29072be137ff37db22b76f8b6ea5e904bc43fef74e874db8c8",
        ),
        (
            "continental",
            62106,
            5900000,
            "dbf491e36479a8d474af63aafb8de9876b23680a465b96ce8f53f9ad2048809e",
        ),
    ]
}

pub fn perf(sub: u64, region: u64, continental: u64, busy: bool) -> Json {
    let mut digests = json!({});
    let mut workloads = Vec::new();
    let mut runs = Vec::new();
    for ((name, trains, n, h), time) in cards().into_iter().zip([sub, region, continental]) {
        digests[name] = json!(h);
        workloads.push(
            json!({"workload_digest":h,"generated":n,"phase_counts":[1,1,1,1,1,1,1,1,n-8],
            "card":{"name":name,"trains":trains,"events":n,"seed":0x0057_0001,
             "version":"frr.t-kern-1.spike/1","stream":57,"seconds":86400,"active_seconds":21600,
             "phase_weights":[1,1,2,5,2,2,1,1,1],"same_tick_every":16}}),
        );
        for v in ["queue", "task", "fiber", "soa"] {
            if name == "region" && v != "queue" {
                continue;
            }
            // Deliberately slower alternatives, not queue observations.
            let per = if v == "queue" { time } else { 8000 };
            let core = n * per;
            runs.push(host(json!({"workload":name,"variant":v,"workload_digest":h,
                "simulated_days":1,"sample":{"core_ns":core,"wall_ns":core*2,
                    "output":{"events":n,"time_steps":if v=="soa"{21600*trains}else{0},"state":"d".repeat(64)}},
                "peak_rss_kib":4096,"events_per_core_second":1e9/per as f64,
                "events_per_wall_second":5e8/per as f64,"us_per_event":per as f64/1000.,
                "core_seconds_per_day":core as f64/1e9}), busy));
        }
    }
    json!({"schema":"frr.t-kern-1.spike.receipt/1","bead":"BD-0057","label":"HYPOTHESIS","ok":true,
       "reality":"no-claim","targets":{"label":"TARGET"},"build_sha256":"a".repeat(64),
       "allocation":host(json!({}),busy),"host_contended":busy,
       "workloads":{"capture":host(json!({"workloads":workloads}),busy),"count":3,"digests":digests},
       "runs":runs,"count":9,"calibration":calibration(1_000_000,busy)})
}

pub fn purity() -> Json {
    let src = read("registries/topology.toml");
    let t: Topology = toml::from_str(&src).unwrap();
    let rows = t
        .root
        .into_iter()
        .filter(|r| !r.test)
        .map(|r| {
            let h = ledger::sha256_hex(r.id.as_bytes());
            json!({"root":r,"target":"all","packages":["frr-kernel v0.1.0 (./crates/frr-kernel)|"],
            "edges":0,"closure_sha256":format!("sha256:{h}")})
        })
        .collect::<Vec<_>>();
    let pin = format!("sha256:{}", "a".repeat(64));
    json!({"host":"planted-example","check":"check-kernel-closure","violations":0,"details":[],
        "sources":1,"topology_sha256":format!("sha256:{}",ledger::sha256_hex(src.as_bytes())),
        "clippy_sha256":pin,"lock_sha256":pin,"selections":rows})
}

pub fn cv7(bead: &str, value: Json) -> Json {
    json!({"bead":bead,"kind":"unit_tests","date":"2026-12-26","commit":"b".repeat(40),
      "lane":"synthetic-test-only","runner":null,"run_dir_digest":null,"summary":value,
      "tests":[{"name":"fixture","verdict":"pass"}],"artifacts":[]})
}

pub fn empty() -> PathBuf {
    let d = common::fixture("t-kern-1");
    put(&d, KEY, &read(KEY));
    fs::create_dir_all(d.join(RECORD).parent().unwrap()).unwrap();
    d
}

pub fn pair(timing: Json, pure: Json) -> PathBuf {
    let d = empty();
    file(&d, PERF, &cv7("BD-0057", timing).to_string());
    file(&d, PURE, &cv7("BD-0058", pure).to_string());
    d
}

pub fn run(d: &Path, receipts: &[&str], extra: &[&str], rc: i32) -> Json {
    dispatch(d, "GATE-KERN-1", "m0-spike", receipts, extra, rc)
}

pub fn dispatch(
    d: &Path,
    gate: &str,
    key: &str,
    receipts: &[&str],
    extra: &[&str],
    rc: i32,
) -> Json {
    static ID: AtomicUsize = AtomicUsize::new(0);
    let report = d.join(format!(
        "decision-{}.json",
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(d)
        .args(["gate-record", gate, "--key", key, "--receipts"])
        .args(receipts)
        .args(extra)
        .arg("--report")
        .arg(&report)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(rc),
        "{gate}/{key} {receipts:?} {extra:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    if rc == 2 {
        assert!(!report.exists(), "usage errors must not issue decisions");
        return Json::Null;
    }
    let raw = fs::read(&report).unwrap();
    let result: Json = serde_json::from_slice(&raw).unwrap();
    assert_eq!(raw.last(), Some(&b'\n'));
    assert_eq!(
        raw.iter().filter(|&&b| b == b'\n').count(),
        1,
        "compact canonical JSON"
    );
    eprintln!(
        "{gate}/{key} {receipts:?} exit {rc}, {} {}, invalid {}, unresolved {}, match {}",
        result["verdict"],
        result["reason"],
        result["invalid_evidence"],
        result["unresolved_evidence"],
        result["record_matches"]
    );
    result
}
