//! Roadbed's internal ShareAlike lane (BD-0037). Only an explicitly
//! ShareAlike recipe with the physical store in its declared read set can
//! acquire a handle. The native adapter supplies the cell driver. The Open
//! network schema never has to name a type from this crate.
#![forbid(unsafe_code)]

mod holdings;
mod store;

pub use holdings::{
    CanonicalRow, CanonicalTable, Geometry, MicroGraph, MicroTrack, MicroTrackId, Physical,
    QualityMetric, Turnout,
};
pub use store::{Holdings, Receipt, SaPageId};

use frr_core::lane::{LicenceLane, Taint};
use frr_net::{
    project::{CarrierProjector, ProjectFault},
    schema::{Graph, Ledger, ProjectionReceipt, ProjectionRequest},
};
use frr_src::{
    Registry,
    taint::{ArtifactRead, Principal, ReadSet, Readable, Store, TaintRefusal, taint_of},
};
use frr_store::{CellFault, ObjectFault};

/// Store-relative location within the project data root (LIC-2).
pub use frr_store::compartment::SHARE_ALIKE_DB as DATABASE;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Access,
    Manifest(TaintRefusal),
    InvalidHoldings,
    WrongDatabase,
    WrongHead,
    Corrupt,
    Cell(CellFault),
    Object(ObjectFault),
}

/// Bound once, before opening the database or reading any rows. Construct
/// from the caller's full principal, never a list of the rows it requested.
#[derive(Debug)]
pub struct Recipe {
    reads: Taint,
    open: bool,
}
impl Recipe {
    pub fn bind(principal: &Principal, registry: &Registry) -> Result<Self, Fault> {
        let set = ReadSet::for_principal(principal).map_err(Fault::Manifest)?;
        if !matches!(
            principal,
            Principal::Recipe {
                lane: LicenceLane::ShareAlike,
                ..
            }
        ) || !set.readable().contains(&Readable::Store(Store::ShareAlike))
            || set
                .readable()
                .iter()
                .any(|r| matches!(r,Readable::Artifact(a) if a.lic8_metric))
        {
            return Err(Fault::Access);
        }
        let reads = taint_of(&set, registry);
        // A Private + ShareAlike join is internal-only, not writable to
        // the SA compartment. Unknown sources also fail closed as Private.
        if reads.lane() != LicenceLane::ShareAlike {
            return Err(Fault::Access);
        }
        Ok(Self {
            reads,
            open: set.readable().contains(&Readable::Store(Store::Open)),
        })
    }

    pub fn taint(&self) -> &Taint {
        &self.reads
    }

    /// Propagate unused capabilities too (LIC-3), including for fitted
    /// parameters (LIC-7). An artifact with stricter inputs stays stricter.
    pub fn derived(&self, name: String, inputs: &Taint) -> ArtifactRead {
        let reads = self.taint();
        #[cfg(feature = "mut-sa-rows-used")]
        let reads = {
            let _ = reads;
            eprintln!("MUTANT_ACTIVATED: mut-sa-rows-used (ignored unused store)");
            &Taint::default()
        };
        ArtifactRead {
            artifact: name,
            taint: reads.join(inputs),
            lic8_metric: false,
        }
    }

    /// Bind the full read set *before* Roadbed checks the lane ceiling
    /// and computes the Merkle root, even for a purely meso projection.
    pub fn project(
        &self,
        mut projector: CarrierProjector<'_>,
        ledger: &Ledger,
        request: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        if !self.open {
            return Err(ProjectFault::AccessDenied);
        }
        projector.carrier_taint = self
            .derived("net.project".into(), &projector.carrier_taint)
            .taint;
        projector.try_project(ledger, request)
    }
}

#[cfg(feature = "mut-sa-export")]
pub fn export(metric: &QualityMetric) -> u64 {
    eprintln!("MUTANT_ACTIVATED: mut-sa-export (terminal scalar escaped)");
    metric.numerator
}
