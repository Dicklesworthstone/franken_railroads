//! BD-0036 scope 6. Source-local facility identity on the admitted carrier.
//! HYPOTHESIS: until A5 conflation, one named yard arc or named station
//! node is one witnessed object. Equal labels never merge sites. Neither
//! the name nor the presence of a node grants an operating connection.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::ContentHash;
use frr_net_schema::{
    FacilityId, FacilityKind, Graph, IdContract, Jurisdiction, LinkId, NativeKey,
    ProjectionReceipt, ReleaseId, SourceKey,
};

use crate::{
    carrier::{Carrier, SourceArc},
    coverage::{ReleasePin, country, country_code},
    project::{CarrierProjector, ProjectFault},
};

/// One named source witness. The key includes the layer and revision.
/// A Mexican witness remains provisional until the MF-16 overlap census.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacilityBinding {
    pub source: SourceKey,
    pub country: Jurisdiction,
    pub provisional: bool,
    pub contract: IdContract,
    pub kind: FacilityKind,
    pub name: String,
}

/// Typed graph plus the names and source keys behind its facility claims.
/// No point linkage, timetable, interchange or routing claim is implied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordProjection {
    pub graph: Graph,
    pub receipt: ProjectionReceipt,
    pub facilities: BTreeMap<FacilityId, FacilityBinding>,
}

impl RecordProjection {
    pub(crate) fn into_parts(self) -> (Graph, ProjectionReceipt) {
        (self.graph, self.receipt)
    }
}

fn named(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .filter(|s| !matches!(s.trim(), "" | "#N\\A" | "#N/A"))
}

pub(crate) fn on_graph(
    pin: &ReleasePin<'_>,
    p: &CarrierProjector<'_>,
    carrier: &Carrier,
    arcs: &[SourceArc],
    links: &BTreeSet<LinkId>,
) -> Result<BTreeMap<FacilityId, FacilityBinding>, ProjectFault> {
    // Require source support on a projected link as well as region and level.
    // A missing link must remove its facility claims from the view.
    let present: BTreeSet<_> = carrier
        .links
        .iter()
        .filter(|link| links.contains(&link.id))
        .flat_map(|link| link.arcs.iter().map(|(key, _)| *key))
        .collect();
    let mut keys = BTreeSet::new();
    let mut endpoints = BTreeSet::new();
    for a in arcs.iter().filter(|a| present.contains(&a.key)) {
        keys.insert(i64::from(a.key));
        for node in [a.from, a.to] {
            endpoints.insert((i64::from(node), a.country.as_str()));
        }
    }
    let mut facilities = BTreeMap::new();
    let mut add = |layer: &ReleaseId, key, code: &str, kind, name: &str| {
        let country = country(code).map_err(|_| ProjectFault::ReleaseMismatch)?;
        let source = SourceKey {
            release: layer.clone(),
            key,
        };
        // The source discriminant distinguishes yards (FRAARCID) from
        // stations (FRANODEID). Display names never participate in identity.
        let mut birth = b"frr.facility.narn.v1\0".to_vec();
        birth.extend(source.canonical_bytes());
        let mut bytes = [0; 16];
        bytes.copy_from_slice(&ContentHash::hash(&birth).as_bytes()[..16]);
        let id = FacilityId::new(u128::from_be_bytes(bytes));
        let binding = FacilityBinding {
            source,
            country,
            provisional: country == Jurisdiction::Mx,
            contract: IdContract::InternalOnly,
            kind,
            name: name.into(),
        };
        if facilities.insert(id, binding).is_some() {
            return Err(ProjectFault::FacilityCollision(id));
        }
        Ok(())
    };
    let key = |id: i64| u32::try_from(id).map_err(|_| ProjectFault::ReleaseMismatch);
    for row in &pin.lines.rows {
        if row.net.as_deref() == Some("Y")
            && keys.contains(&row.arc)
            && let Some(name) = named(&row.yard)
        {
            add(
                p.lines,
                NativeKey::FraArc(key(row.arc)?),
                &row.country,
                FacilityKind::Yard,
                name,
            )?;
        }
    }
    for row in &pin.nodes.rows {
        if let Some(name) = named(&row.passenger_station)
            && endpoints.contains(&(row.node, row.country.as_str()))
        {
            add(
                p.nodes,
                NativeKey::FraNode(key(row.node)?),
                &row.country,
                FacilityKind::Station,
                name,
            )?;
        }
    }
    Ok(facilities)
}

pub(crate) fn digest(facilities: &BTreeMap<FacilityId, FacilityBinding>) -> Option<ContentHash> {
    if facilities.is_empty() {
        return None;
    }
    let mut bytes = b"frr.net.facilities.v1\0".to_vec();
    for (id, site) in facilities {
        bytes.extend(id.to_bytes());
        bytes.extend(site.source.canonical_bytes());
        bytes.extend(country_code(site.country).as_bytes());
        bytes.push(u8::from(site.provisional));
        bytes.extend(site.contract.canonical_bytes());
        bytes.extend((site.name.len() as u64).to_be_bytes());
        bytes.extend(site.name.as_bytes());
    }
    Some(ContentHash::hash(&bytes))
}
