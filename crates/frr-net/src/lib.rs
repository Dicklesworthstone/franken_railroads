//! Roadbed Open-lane crate (`frr-net`, OR2-01, BD-0327 / BD-0036).
//!
//! Re-exports the parser-free [`frr_net_schema`] crate unchanged as [`schema`]
//! so consumer paths `frr_net::schema::*` remain type-identical to
//! `frr_net_schema::*` while schema-only consumers never link `frr-net`.

use core::any::TypeId;

pub mod admitted;
pub mod cache;
pub mod carrier;
pub mod ceiling;
pub mod coverage;
pub mod dated;
pub mod facility;
pub mod geodesy;
pub mod ledger;
pub mod linkage;
pub mod narn;
pub mod opening;
pub mod parity;
pub mod project;
pub mod replay;
pub mod rights;
pub mod shards;
pub mod traversal;
pub mod valid_time;

#[cfg(not(feature = "mut-net-wrap-schema"))]
pub use frr_net_schema as schema;

#[cfg(feature = "mut-net-wrap-schema")]
pub mod schema {
    pub use frr_net_schema::*;

    /// Planted BD-0327 case-14 mutant wrapper shadowing `frr_net_schema::LinkId`
    /// with a distinct type instead of an unchanged re-export.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct LinkId(pub frr_net_schema::LinkId);
}

/// Returns the concrete `TypeId` of `frr_net::schema::LinkId` for path-identity
/// verification (BD-0327 case 14).
pub fn schema_link_id_type() -> TypeId {
    #[cfg(feature = "mut-net-wrap-schema")]
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-net-wrap-schema (frr_net::schema wraps LinkId instead of re-exporting frr_net_schema unchanged)"
        );
    }
    TypeId::of::<schema::LinkId>()
}
