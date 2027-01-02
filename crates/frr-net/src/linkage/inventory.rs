//! The crossing read is separately authorized. The admitted canonical
//! table is the denominator, including rows later excluded from matching.
use std::collections::BTreeMap;

use frr_core::{key::SnapshotId, lane::LicenceLane};
use frr_ingest::{
    CanonicalRow, CanonicalTable, CommittedSnapshots, Interpretation, Parser,
    form71::{Form71CurrentParser, Form71Row, form71_schema},
};
use frr_net_schema::{Jurisdiction, LinkedObject, ProjectionRequest, ReleaseId};
use frr_src::{
    admission::{AdmissionId, ReadGate},
    custody::UpstreamMeta,
};

use super::{Fault, Scope, geometry::Index, point, receipt::Groups};
use crate::parity::READ_SCOPE;

pub struct Form71<'a> {
    pub gate: &'a ReadGate,
    pub admission: AdmissionId,
    pub path: &'a str,
    pub committed: &'a CommittedSnapshots,
    pub snapshot: SnapshotId,
    pub table: &'a CanonicalTable<Form71Row>,
}

pub(super) struct Authorized<'a> {
    pub admission: AdmissionId,
    pub release: ReleaseId,
    table: &'a CanonicalTable<Form71Row>,
}

impl<'a> Form71<'a> {
    pub(super) fn authorize(self, req: &ProjectionRequest) -> Result<Authorized<'a>, Fault> {
        if !req.region.0.split(',').any(|c| c == "US") {
            return Err(Fault::Scope);
        }
        let grant = self
            .gate
            .read_member(self.path, self.snapshot, READ_SCOPE, self.admission)
            .map_err(Fault::Read)?;
        let cut = req.as_of.cutoff();
        if grant.anchor().first_known_at() > cut {
            return Err(Fault::Inventory);
        }
        let manifest = self
            .committed
            .snapshot(self.snapshot)
            .ok_or(Fault::Inventory)?
            .manifest();
        let schema = form71_schema();
        if manifest.source != schema.source
            || manifest.schema != schema
            || manifest.retrieved_at > cut
            || manifest.lane != LicenceLane::Open
        {
            return Err(Fault::Inventory);
        }
        let release = ReleaseId {
            source: schema.source.clone(),
            snapshot: self.snapshot,
            published: manifest.published,
            data_edit: match manifest.upstream {
                UpstreamMeta::SocrataRowsUpdatedAt(at) => Some(at),
                _ => None,
            },
        };
        let expected = Interpretation {
            snapshot: self.snapshot,
            parser: Form71CurrentParser.version(),
            schema,
            canonical: self.table.digest,
        };
        if grant.interpretation() != expected.id()
            || !self.table.verify()
            || self
                .table
                .rows
                .iter()
                .any(|r| r.key.cut != release.data_edit)
        {
            return Err(Fault::Inventory);
        }
        Ok(Authorized {
            admission: self.admission,
            release,
            table: self.table,
        })
    }
}

fn agrees(a: &Form71Row, b: &Form71Row) -> bool {
    a.place.state == b.place.state
        && a.place.position == b.place.position
        && a.place.latitude == b.place.latitude
        && a.place.longitude == b.place.longitude
        && (a.reason == "Closed") == (b.reason == "Closed")
}

pub(super) fn crossings(
    index: &Index<'_>,
    req: &ProjectionRequest,
    pin: &Authorized<'_>,
    groups: &mut Groups,
) {
    let key = |state| {
        (
            LinkedObject::Crossing,
            Scope {
                release: pin.release.clone(),
                country: Jurisdiction::Us,
                state,
                region: req.region.clone(),
            },
        )
    };
    if pin.table.rows.is_empty() {
        groups.entry(key(None)).or_default();
        return;
    }
    // Multiple submitters can describe the same physical DOT crossing.
    // Resolve identical reports once. A disagreement on geometry, state,
    // closure or crossing position can never be resolved by file order.
    let mut by_id = BTreeMap::<&str, Vec<&Form71Row>>::new();
    for row in &pin.table.rows {
        by_id.entry(row.key.crossing.trim()).or_default().push(row);
    }
    for mut rows in by_id.into_values() {
        if rows.len() > 1 {
            rows.sort_by_cached_key(|r| r.row_hash());
        }
        let conflict = rows[1..].iter().any(|r| !agrees(rows[0], r));
        for (i, row) in rows.into_iter().enumerate() {
            let state = row.place.state.trim();
            groups
                .entry(key((!state.is_empty()).then(|| state.to_owned())))
                .or_default()
                .push(point::crossing(index, row, i != 0, conflict));
        }
    }
}
