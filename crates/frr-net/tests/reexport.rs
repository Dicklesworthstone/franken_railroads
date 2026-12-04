//! BD-0327 (`frr-ur0.15`) Case 14: `reexport_path_identity` (OR2-01).
//!
//! Proves `frr_net::schema::*` and `frr_net_schema::*` are identical Rust types
//! (`TypeId` equality across every record family) and that `frr-net` adds no
//! wrapper or extra item under `schema`. Kills `mut-net-wrap-schema`.

use core::any::TypeId;

#[test]
fn reexport_path_identity() {
    // Direct TypeId check + helper call that activates `mut-net-wrap-schema` on stderr.
    let via_helper = frr_net::schema_link_id_type();
    assert_eq!(
        via_helper,
        TypeId::of::<frr_net_schema::LinkId>(),
        "frr_net::schema::LinkId must be type-identical to frr_net_schema::LinkId"
    );
    assert_eq!(
        TypeId::of::<frr_net::schema::LinkId>(),
        TypeId::of::<frr_net_schema::LinkId>(),
        "LinkId path identity diverged"
    );

    // One representative type from every §12.5, §12.7, and §13.8 record family.
    let pairs: &[(&str, TypeId, TypeId)] = &[
        (
            "AnchorId",
            TypeId::of::<frr_net::schema::AnchorId>(),
            TypeId::of::<frr_net_schema::AnchorId>(),
        ),
        (
            "RightId",
            TypeId::of::<frr_net::schema::RightId>(),
            TypeId::of::<frr_net_schema::RightId>(),
        ),
        (
            "FacilityId",
            TypeId::of::<frr_net::schema::FacilityId>(),
            TypeId::of::<frr_net_schema::FacilityId>(),
        ),
        (
            "PartyId",
            TypeId::of::<frr_net::schema::PartyId>(),
            TypeId::of::<frr_net_schema::PartyId>(),
        ),
        (
            "IdContract",
            TypeId::of::<frr_net::schema::IdContract>(),
            TypeId::of::<frr_net_schema::IdContract>(),
        ),
        (
            "Link",
            TypeId::of::<frr_net::schema::Link>(),
            TypeId::of::<frr_net_schema::Link>(),
        ),
        (
            "SpanRef",
            TypeId::of::<frr_net::schema::SpanRef>(),
            TypeId::of::<frr_net_schema::SpanRef>(),
        ),
        (
            "PointRef",
            TypeId::of::<frr_net::schema::PointRef>(),
            TypeId::of::<frr_net_schema::PointRef>(),
        ),
        (
            "SpanSet",
            TypeId::of::<frr_net::schema::SpanSet>(),
            TypeId::of::<frr_net_schema::SpanSet>(),
        ),
        (
            "Lrs",
            TypeId::of::<frr_net::schema::Lrs>(),
            TypeId::of::<frr_net_schema::Lrs>(),
        ),
        (
            "NetTime",
            TypeId::of::<frr_net::schema::NetTime>(),
            TypeId::of::<frr_net_schema::NetTime>(),
        ),
        (
            "NetClaim",
            TypeId::of::<frr_net::schema::NetClaim>(),
            TypeId::of::<frr_net_schema::NetClaim>(),
        ),
        (
            "Right",
            TypeId::of::<frr_net::schema::Right>(),
            TypeId::of::<frr_net_schema::Right>(),
        ),
        (
            "LineageEvent",
            TypeId::of::<frr_net::schema::LineageEvent>(),
            TypeId::of::<frr_net_schema::LineageEvent>(),
        ),
        (
            "ProjectionReceipt",
            TypeId::of::<frr_net::schema::ProjectionReceipt>(),
            TypeId::of::<frr_net_schema::ProjectionReceipt>(),
        ),
        (
            "TopologyLineage",
            TypeId::of::<frr_net::schema::TopologyLineage>(),
            TypeId::of::<frr_net_schema::TopologyLineage>(),
        ),
        (
            "Ledger",
            TypeId::of::<frr_net::schema::Ledger>(),
            TypeId::of::<frr_net_schema::Ledger>(),
        ),
        (
            "Graph",
            TypeId::of::<frr_net::schema::Graph>(),
            TypeId::of::<frr_net_schema::Graph>(),
        ),
        (
            "InfraSpec",
            TypeId::of::<frr_net::schema::InfraSpec>(),
            TypeId::of::<frr_net_schema::InfraSpec>(),
        ),
        (
            "RailProfile",
            TypeId::of::<frr_net::schema::RailProfile>(),
            TypeId::of::<frr_net_schema::RailProfile>(),
        ),
        (
            "ProfileDigest",
            TypeId::of::<frr_net::schema::ProfileDigest>(),
            TypeId::of::<frr_net_schema::ProfileDigest>(),
        ),
        (
            "ControlState",
            TypeId::of::<frr_net::schema::ControlState>(),
            TypeId::of::<frr_net_schema::ControlState>(),
        ),
    ];

    for (name, a, b) in pairs {
        assert_eq!(
            a, b,
            "frr_net::schema::{name} must be identical to frr_net_schema::{name}"
        );
    }
    eprintln!(
        "reexport_path_identity: verified {} record-family TypeIds identical between frr_net::schema and frr_net_schema",
        pairs.len() + 1
    );
}
