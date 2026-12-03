//! Writer leases and fencing epochs (BD-0024.1; §33.4).

use frr_core::ids::CellId;

use crate::cell::{CellFault, CellWriter};

/// Durable lease acquisition for an authority cell (§33.4).
///
/// Acquiring a lease durably advances the cell's fencing epoch and invalidates the prior writer.
pub trait Lease {
    /// Durably advance the fencing epoch for `cell` and return a fenced writer handle plus its epoch.
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault>;

    /// Current durable fencing epoch of `cell` (`0` if never leased).
    fn current_epoch(&self, cell: CellId) -> u64;
}
