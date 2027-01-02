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
use frr_net_schema::{Admissibility, Ledger, NetClaim};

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
    check_lane(ceiling, read_set.lane())
}

fn check_lane(ceiling: LicenceLane, lane: LicenceLane) -> Result<(), CeilingRefusal> {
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

pub(crate) enum ReadSetFault {
    Ceiling(CeilingRefusal),
    Incomplete,
}

/// Start only at selected rows returned by LedgerStore::current, which
/// has already excluded late or ineligible inputs and their descendants.
/// A Waybill admission sets a floor on the obligations a record must
/// carry. Neither a wider ceiling nor another row can fill a missing scope.
pub(crate) fn read_set<'a>(
    ledger: &'a Ledger,
    selected: impl Iterator<Item = &'a NetClaim>,
    ceiling: LicenceLane,
    mut taint: Taint,
) -> Result<Taint, ReadSetFault> {
    let mut minimum = LicenceLane::Open;
    let mut complete = true;
    let read = crate::ledger::lineage(selected, |id| ledger.claims_map().get(id));
    for c in read.values() {
        let Admissibility::Admitted(lane) = c.admissibility else {
            return Err(ReadSetFault::Incomplete);
        };
        minimum = minimum.max(lane);
        complete &= match lane {
            LicenceLane::Open => true,
            LicenceLane::ShareAlike => c.taint().share_alike(),
            LicenceLane::Private => !c.taint().private().is_empty(),
        };
        taint = taint.join(c.taint());
    }
    check_lane(ceiling, minimum.max(taint.lane())).map_err(ReadSetFault::Ceiling)?;
    complete.then_some(taint).ok_or(ReadSetFault::Incomplete)
}
