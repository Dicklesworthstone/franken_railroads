//! `frr-bench` (BD-0045; plan §35.3 "executes named benchmark workloads", §15.17, §33.5, T-KERN-1 row):
//! named workloads run through BD-0043's admitted job path on a declared allocation, one benchmark
//! receipt per run carrying the host, the core allocation actually applied, concurrent host load and the
//! `host-contended` flag (MF-4), a validator that refuses a receipt missing allocation or load, and the
//! 1 µs spin calibration.

#![forbid(unsafe_code)]

pub mod backlog;
pub mod durability;
pub mod host;
pub mod receipt;
pub mod run;
pub mod t_kern_17;
pub mod workload;
pub mod workloads;

pub use host::{Allocation, Pinning, host_contended};
pub use receipt::{BenchReceipt, validate};
pub use run::{RunConfig, run};
