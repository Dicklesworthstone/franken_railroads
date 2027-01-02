//! Revalidate a complete imported TwinRecord. Canonical decoding alone
//! cannot resolve instruments or establish how claims supersede one another.
use super::{ClaimId, Evidence, Ledger, ValidFault, valid_time};
use std::collections::{BTreeMap, btree_map::Entry};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditFault {
    Identity { key: ClaimId, claim: ClaimId },
    Orphan { claim: ClaimId, supersedes: ClaimId },
    Cycle(ClaimId),
    ClaimTime { claim: ClaimId, fault: ValidFault },
    EventTime { index: usize, fault: ValidFault },
}

/// Inspect every stored claim, including superseded versions, and every
/// lineage event. The caller must have access to the whole ledger and
/// supply the evidence resolved for that inventory.
pub fn audit(ledger: &Ledger, evidence: Evidence<'_>) -> Result<(), AuditFault> {
    let claims = ledger.claims_map();
    // Imported maps are ordered by ID, never by acceptance time. Each row
    // has at most one predecessor. A second visit in this walk is a cycle,
    // while joining an earlier walk reaches an already checked chain.
    let mut walked = BTreeMap::new();
    for (&key, claim) in claims {
        if key != claim.id {
            return Err(AuditFault::Identity {
                key,
                claim: claim.id,
            });
        }
        valid_time::lint(&claim.time.valid, evidence)
            .map_err(|fault| AuditFault::ClaimTime { claim: key, fault })?;
        let (mut id, mut row) = (key, claim);
        while let Some(prior) = row.supersedes {
            match walked.entry(id) {
                Entry::Occupied(at) if *at.get() == key => return Err(AuditFault::Cycle(id)),
                Entry::Occupied(_) => break,
                Entry::Vacant(at) => {
                    at.insert(key);
                }
            }
            row = claims.get(&prior).ok_or(AuditFault::Orphan {
                claim: id,
                supersedes: prior,
            })?;
            id = prior;
        }
    }
    for (index, event) in ledger.lineage().iter().enumerate() {
        valid_time::lint(&event.time.valid, evidence)
            .map_err(|fault| AuditFault::EventTime { index, fault })?;
    }
    Ok(())
}
