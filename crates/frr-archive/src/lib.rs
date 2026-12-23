//! Week-0 archive tooling for FrankenRailroads (BD-0007).
//!
//! The STB EP 724 consolidated workbook is discontinued after 2026-12-31, so
//! Week 0 archives first and interprets later. This crate holds:
//!
//! - [`appj`]: the App. J source table the inventory answers to (SRC IDs,
//!   classes, endpoints, Socrata datasets);
//! - [`inventory`]: the frozen target inventory, an inventory of
//!   *obligations* (BD-0007.1): schema, canonical digest, append-only
//!   re-freeze, the EP 724 overlap selector and validation;
//! - [`listing`]: enumeration of the STB Rail Service Data publisher listing
//!   into inventory rows;
//! - [`catalog`]: the rows that do not come from the STB listing (the
//!   Federal Register notice, the Open Data Portal, the Socrata and ArcGIS
//!   series).
//!
//! - [`capture`], [`manifest`], [`store`], [`fetch`], [`observe`]: the
//!   snapshot tool `frr-archive capture` and its hash-chained manifest
//!   (BD-0007.2);
//! - [`adopt`]: adoption of raw captures taken outside the tool (BD-0007.4).

pub mod adopt;
pub mod appj;
pub mod audit;
pub mod capture;
pub mod catalog;
pub mod fetch;
pub mod gate;
pub mod inventory;
pub mod listing;
pub mod manifest;
pub mod observe;
pub mod output;
pub mod report;
pub mod service;
pub mod store;
pub mod supersede;
pub mod time;

use sha2::{Digest, Sha256};

/// Lower-case hex sha256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push(char::from(b"0123456789abcdef"[usize::from(b >> 4)]));
        out.push(char::from(b"0123456789abcdef"[usize::from(b & 0x0f)]));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha256_hex_known_vector() {
        assert_eq!(
            super::sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
