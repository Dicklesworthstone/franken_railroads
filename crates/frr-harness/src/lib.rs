//! `frr-harness` (WP-10 Geometry Car; plan §39.9): the acceptance harness that
//! exists, and is red for missing capabilities, from week 1 of M0.
//!
//! Proof layer (§35.2): depends only on pure crates and fixtures; no asupersync.
//! Modules map to the BD-0047 children:
//! - [`criteria`]: BD-0047.1, one runnable case per §43.5/§43.6 M0 and M1 criterion;
//! - [`obligations`]: BD-0047.2, `registries/obligations.toml` and its loader;
//! - [`fixtures`]: BD-0047.3, the §39.5 permanent fixtures under `fixtures/permanent/`.
//! - [`week1`]: BD-0047.4, the minimal week-one checker and integrity lane;
//! - [`e2elog`]: BD-0048, the §45.2 e2e log schema and validator;
//! - [`runner`]: BD-0049, the §45.2 e2e runner contract;
//! - [`harn1`]: BD-0293, GATE-HARN-1 decision rule, receipt parser, and record checks.

pub mod criteria;
pub mod e2elog;
pub mod fixtures;
pub mod harn1;
pub mod obligations;
pub mod runner;
pub mod week1;
