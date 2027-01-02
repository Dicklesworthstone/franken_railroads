//! The claim ledger's behavior (BD-0036 scope 1; plan §12.5, §13).
//!
//! The container is BD-0327's [`Ledger`]. Rust allows inherent methods only
//! in the defining crate, so its behavior is the [`LedgerStore`] trait
//! (HYPOTHESIS name, per the bead).
//!
//! [`LedgerStore::admit`] commits a batch of claims, all or nothing. A claim is
//! refused when:
//! - its id is already held, or repeats within the batch;
//! - it supersedes a claim that neither the ledger nor an earlier batch entry
//!   holds;
//! - A3's lint rejects its valid time.
//!
//! A refused batch leaves the ledger unchanged. Each commit advances
//! [`TwinVersion`]: `seq + 1`, and a root chained from the previous root and
//! each admitted claim's digest in batch order. HYPOTHESIS: the plan fixes no
//! root construction.
//!
//! [`LedgerStore::claims`] is §13's read path for the twin-record information
//! cut. It returns the admitted, non-synthetic claims on a subject and
//! attribute both recorded and retrieved by the cutoff, minus any superseded
//! by another eligible claim known by then, in id order. A
//! hindcast or actor cut needs §11's availability and visibility evidence. The
//! ledger does not hold that evidence, so those cuts are refused rather than
//! approximated.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::InformationCut;
use frr_core::ContentHash;
use frr_net_schema::{
    Admissibility, AsOf, AttrKey, ClaimId, EvidenceClass, Ledger, NetClaim, Subject, TwinVersion,
};

use crate::valid_time::{self, Evidence, ValidFault};

mod audit;
pub use audit::{AuditFault, audit};

const ROOT_TAG: &[u8] = b"frr.net.twin_version.v1\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmitFault {
    /// A commit with no claims.
    Empty,
    /// No successor to the last representable ledger version.
    VersionExhausted,
    /// The id is already in the ledger, or earlier in the batch.
    Duplicate(ClaimId),
    /// `supersedes` names a claim that neither the ledger nor an earlier batch
    /// entry holds.
    Orphan { claim: ClaimId, supersedes: ClaimId },
    /// A3's lint rejects the claim's valid time.
    ValidTime { claim: ClaimId, fault: ValidFault },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadFault {
    /// The ledger serves only the twin-record information cut.
    InformationCut,
    /// An eligible row is indexed as a different claim.
    Identity,
}

/// Follow local provenance once per claim, including parents on other
/// subjects. Authority follows current parents only. A copy retains the
/// licence terms of its actual inputs even after they were superseded.
pub(crate) fn lineage<'a>(
    selected: impl Iterator<Item = &'a NetClaim>,
    lookup: impl Fn(&ClaimId) -> Option<&'a NetClaim>,
) -> BTreeMap<ClaimId, &'a NetClaim> {
    let mut read = BTreeMap::new();
    let mut stack: Vec<_> = selected.collect();
    while let Some(c) = stack.pop() {
        if read.insert(c.id, c).is_none() {
            stack.extend(c.provenance.parents().iter().filter_map(&lookup));
        }
    }
    read
}

pub trait LedgerStore {
    /// Admit `batch` as one commit and return the new version.
    fn admit(
        &mut self,
        batch: Vec<NetClaim>,
        evidence: Evidence<'_>,
    ) -> Result<TwinVersion, AdmitFault>;

    /// Every claim current for the twin record as of `as_of`, in id order.
    fn current(&self, as_of: &AsOf) -> Result<Vec<&NetClaim>, ReadFault>;

    /// The claims on `subject` and `attr` current as of `as_of`.
    fn claims(
        &self,
        subject: &Subject,
        attr: &AttrKey,
        as_of: &AsOf,
    ) -> Result<Vec<&NetClaim>, ReadFault> {
        let mut current = self.current(as_of)?;
        current.retain(|c| c.subject == *subject && c.attr == *attr);
        Ok(current)
    }
}

impl LedgerStore for Ledger {
    fn admit(
        &mut self,
        batch: Vec<NetClaim>,
        evidence: Evidence<'_>,
    ) -> Result<TwinVersion, AdmitFault> {
        if batch.is_empty() {
            return Err(AdmitFault::Empty);
        }
        let mut earlier = BTreeSet::new();
        for claim in &batch {
            let id = claim.id;
            let held = |c: &ClaimId| self.claims_map().contains_key(c) || earlier.contains(c);
            if held(&id) {
                return Err(AdmitFault::Duplicate(id));
            }
            if let Some(prior) = claim.supersedes
                && !held(&prior)
            {
                return Err(AdmitFault::Orphan {
                    claim: id,
                    supersedes: prior,
                });
            }
            valid_time::lint(&claim.time.valid, evidence)
                .map_err(|fault| AdmitFault::ValidTime { claim: id, fault })?;
            earlier.insert(id);
        }
        let previous = self.version();
        let seq = previous
            .seq
            .checked_add(1)
            .ok_or(AdmitFault::VersionExhausted)?;
        let mut chain = ROOT_TAG.to_vec();
        chain.extend_from_slice(previous.root.as_bytes());
        for claim in &batch {
            chain.extend_from_slice(ContentHash::hash(&claim.canonical_bytes()).as_bytes());
        }
        let version = TwinVersion {
            seq,
            root: ContentHash::hash(&chain),
        };
        for claim in batch {
            self.claims_map_mut().insert(claim.id, claim);
        }
        self.set_version(version);
        Ok(version)
    }

    fn current(&self, as_of: &AsOf) -> Result<Vec<&NetClaim>, ReadFault> {
        if !matches!(as_of.information(), InformationCut::TwinRecord) {
            return Err(ReadFault::InformationCut);
        }
        let cutoff = as_of.cutoff();
        let recorded = || {
            self.claims_map()
                .iter()
                .filter(move |(_, c)| c.time.recorded.first_known_at() <= cutoff)
        };
        // A reconstructed record stamp cannot backdate source custody.
        // Exclude late claims and copies before applying supersession.
        // Parent references may be external to this ledger. Only local
        // parents have a record stamp available to check here.
        let mut excluded: BTreeSet<_> = recorded()
            .filter(|(_, c)| {
                c.evidence == EvidenceClass::Synthetic
                    || !matches!(c.admissibility, Admissibility::Admitted(_))
                    || c.time.first_known.retrieved_at > cutoff
                    || c.provenance.parents().iter().any(|p| {
                        self.claims_map()
                            .get(p)
                            .is_some_and(|parent| parent.time.recorded.first_known_at() > cutoff)
                    })
            })
            .map(|(&key, _)| key)
            .collect();
        if !excluded.is_empty() {
            // A copy or derivation of an excluded claim is still excluded.
            // Propagate once per edge, without recursing through deep lineage.
            let mut children: BTreeMap<ClaimId, Vec<ClaimId>> = BTreeMap::new();
            for (&key, c) in recorded() {
                for parent in c.provenance.parents() {
                    children.entry(*parent).or_default().push(key);
                }
            }
            let mut stack: Vec<_> = excluded.iter().copied().collect();
            while let Some(parent) = stack.pop() {
                if let Some(ids) = children.remove(&parent) {
                    stack.extend(ids.into_iter().filter(|id| excluded.insert(*id)));
                }
            }
        }
        let eligible = || recorded().filter(|(key, _)| !excluded.contains(*key));
        let mut superseded = BTreeSet::new();
        for (&key, c) in eligible() {
            if key != c.id {
                return Err(ReadFault::Identity);
            }
            superseded.extend(c.supersedes);
        }
        Ok(eligible()
            .filter_map(|(key, c)| (!superseded.contains(key)).then_some(c))
            .collect())
    }
}
