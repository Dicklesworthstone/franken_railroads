//! The lane ceiling of a projection request (BD-0036; plan §12.5, ID-42, LIC-3).
//!
//! Before reading anything, a projection computes the taint of its producer's
//! full read set: everything it could read, not just what it uses (LIC-3). A
//! request whose taint lane exceeds its `lane_ceiling` is refused through
//! §31's authority/wall family, as RC-330 (NL-11 export closure breach). It is
//! never widened to fit.

use frr_core::{
    lane::{LicenceLane, Taint},
    refusal::RefusalCode,
};

/// A read set above the request's lane ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CeilingRefusal {
    pub ceiling: LicenceLane,
    /// The lane of the read set's taint.
    pub lane: LicenceLane,
}

impl CeilingRefusal {
    /// RC-330, in the authority family; `None` only if the catalogue drops it.
    pub fn code(&self) -> Option<RefusalCode> {
        RefusalCode::from_registered(330)
    }
}

/// Admits a request only when `read_set`, the join of its producer's full read
/// set, fits under `ceiling`.
pub fn within_ceiling(ceiling: LicenceLane, read_set: &Taint) -> Result<(), CeilingRefusal> {
    let lane = read_set.lane();
    if cfg!(feature = "mut-net-widen-ceiling") {
        eprintln!("MUTANT_ACTIVATED: mut-net-widen-ceiling (read set admitted above the ceiling)");
        return Ok(());
    }
    if lane <= ceiling {
        Ok(())
    } else {
        Err(CeilingRefusal { ceiling, lane })
    }
}
