//! Deterministic, synthetic Shortline commercial commitments (§22.8.1).
//! The simulation supplies authenticated parties and ordered decision events.
//! Financial terms stay outside the movement kernel.
pub mod billing;
pub mod notice;
pub mod pricing;
pub mod quote;
pub mod shipment;

use frr_core::Digest;
use serde::Serialize;

/// Versioned, closed records with fixed field order and integer-only leaves.
/// Never hash the author's JSON spelling or an unordered map.
fn identity(domain: &str, record: impl Serialize) -> Digest {
    let mut bytes = domain.as_bytes().to_vec();
    bytes.push(0);
    serde_json::to_writer(&mut bytes, &record).expect("fixed commercial record encodes to bytes");
    Digest::hash(&bytes)
}

/// The core's 64-bit keys use the leading eight bytes in wire order.
fn short_id(hash: Digest) -> u64 {
    u64::from_be_bytes(hash.as_bytes()[..8].try_into().expect("fixed ID width"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    NoAuthority,
    PricingGap,
    QuoteExpired,
    OutOfScope,
    CapacityDeclined,
    Conflict,
}

mod tests;
