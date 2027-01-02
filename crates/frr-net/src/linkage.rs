//! M0 point linkage on an authorized D0 record (§12.6 A5, PO-NET-18).
//!
//! An inventory has a source, a vintage and an evaluated area. V1 stores
//! counts on the projection in order, with no free-form label field.
//! [`LinkedRecord::strata`] supplies the key and source observations at
//! the same index. The projection root commits to that association.
//! An unobserved kind has a single zero row, no key and no precision claim.
//!
//! Form 71 measures crossings. NARN Y arcs measure individual
//! source-local yard footprints against *other* arcs. They do not stand
//! in for NTAD yards, a terminal census, service rights or an audit.

use frr_core::{ContentHash, quantity::Mm};
use frr_net_schema::{
    ExclusionReason, Jurisdiction, Ledger, Level, NetSelection, PointRef, ProjectionRequest,
    Region, ReleaseId,
};
use frr_src::admission::ReadRefusal;

use crate::{parity::NarnProjector, project::ProjectFault};

mod geometry;
mod inventory;
mod point;
mod receipt;
mod yard;

pub use inventory::Form71;
pub(crate) use receipt::unobserved;
pub use receipt::{LinkedRecord, Stratum, balanced};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Projection(ProjectFault),
    Read(ReadRefusal),
    Scope,
    Inventory,
    Geometry,
    Overflow,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scope {
    pub release: ReleaseId,
    pub country: Jurisdiction,
    /// FIPS for US inputs. An absent state never borrows a nearby state.
    pub state: Option<String>,
    pub region: Region,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Unique,
    Ambiguous,
    Unmatched,
    Excluded(ExclusionReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Corridor resolution only. No particular track is identified.
    pub point: PointRef,
    pub distance: Mm,
}

/// Crossing position is a separate Form 71 field from public/private type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    AtGrade,
    RailUnder,
    RailOver,
    Unspecified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Witness {
    Crossing {
        number: String,
        position: Position,
    },
    Yard {
        arc: u32,
        /// Twice the length within 30 m, retaining half-intervals.
        within_twice_mm: u64,
        length: Mm,
        /// Candidate connections need documentary follow-up. Geometry
        /// alone can never populate a service-access claim.
        service_access: Option<frr_net_schema::ClaimId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// Canonical row hash within this stratum's release.
    pub row: ContentHash,
    pub witness: Witness,
    pub decision: Decision,
    /// Even a rejected match can have a nearby candidate worth inspecting.
    /// For yards these are candidate connections, never access grants.
    pub candidates: Vec<Candidate>,
}

impl NarnProjector<'_> {
    /// Evaluate the exact admitted meso inventory. Recheck principal, use,
    /// member interpretations and cut on *every* call before touching rows.
    /// No grant on a NARN release authorizes a crossing table.
    pub fn linkage(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        crossings: Option<Form71<'_>>,
    ) -> Result<LinkedRecord, Fault> {
        if req.level != Level::Meso || !matches!(req.selection, NetSelection::AsKnown) {
            return Err(Fault::Scope);
        }
        let record = self.record(ledger, req).map_err(Fault::Projection)?;
        let inventory = crossings.map(|pin| pin.authorize(req)).transpose()?;
        let index = geometry::Index::build(self, &record.graph, &req.region)?;
        let mut groups = receipt::Groups::new();
        if let Some(pin) = &inventory {
            inventory::crossings(&index, req, pin, &mut groups);
        }
        yard::footprints(self, req, &index, &mut groups)?;
        receipt::finish(record, groups, inventory.as_ref())
    }
}
