//! T-ECON-11 (BD-0089). Check every law version at one frozen cut.
//! The caller supplies verified snapshot bytes and docket dispositions.
//! A receipt describes evidence. It cannot change the operative register.

use crate::{
    CabRegister, DocketActionId, DocketCursor, Jurisdiction, LawStatus, LawVersion, LawVersionId,
    RegisterArchive, RegisterRevision, RuleBook, SourceRef,
};
use frr_claim::{TimeBound, ValidWindow};
use frr_core::{
    Digest,
    key::SnapshotId,
    time::{CivilDate, UtcMillis},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const DAY: i64 = 86_400_000;

/// One attempt per dispositive source, in the cited order. A failed
/// acquisition is never entered in the snapshot index as evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Attempt {
    Captured {
        snapshot: SnapshotId,
        digest: Digest,
    },
    Unreachable,
}

/// A reviewed reading of a primary instrument. Its quote must occur in
/// the cited bytes. No parser interprets the quote or amends a provision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub reviewer: Digest,
    pub source: Digest,
    pub quote: String,
    pub status: LawStatus,
    pub valid: ValidWindow,
    pub successor: Option<LawVersionId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub row: LawVersionId,
    pub previous_at: UtcMillis,
    pub checked_at: UtcMillis,
    pub attempts: Vec<Attempt>,
    pub review: Option<Review>,
    #[serde(default)]
    pub planted_error: bool,
}

/// The reviewer names the exact recorded events and their review states.
/// A later correction or new order invalidates the binding.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocketReceipts {
    pub register_revision: RegisterRevision,
    pub docket: DocketCursor,
    pub observations: Vec<Observation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditArchive {
    pub register: RegisterArchive,
    pub today: CivilDate,
    pub dockets: DocketReceipts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditError {
    Register,
    Revision,
    Enrollment,
    VerificationTime,
    Snapshot,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Disposition {
    Verified,
    Corrected,
    Stale,
    Unreachable,
    PendingReview,
}

/// The hashes cover the prior and observed material, including a reviewed
/// quote when present. Text and source URLs stay in the evidence archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RowDisposition {
    pub row: LawVersionId,
    pub jurisdiction: Jurisdiction,
    pub disposition: Disposition,
    pub snapshot: Digest,
    pub valid: ValidWindow,
    pub docket: DocketCursor,
    pub previous_at: UtcMillis,
    pub verified_at: UtcMillis,
    pub checked_at: UtcMillis,
    pub attempts: Vec<Attempt>,
    pub pending_actions: Vec<DocketActionId>,
    pub review: Option<Digest>,
    pub successor: Option<LawVersionId>,
    pub planted_error: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JurisdictionScope {
    pub jurisdiction: Jurisdiction,
    pub rows: Vec<LawVersionId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct JurisdictionCounts {
    pub jurisdiction: Jurisdiction,
    pub enrolled: u32,
    pub stale: u32,
    pub pending_review: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditReceipt {
    pub register_revision: RegisterRevision,
    pub today: CivilDate,
    pub synthetic: bool,
    pub rows: Vec<RowDisposition>,
    pub releasable: Vec<JurisdictionScope>,
    pub blocked: Vec<JurisdictionScope>,
    pub by_jurisdiction: Vec<JurisdictionCounts>,
}

/// Bind standalone Cab archives to their real register revision without
/// inventing an action table, anchor or delivery history.
impl CabRegister {
    pub fn audit_revision(&self) -> RegisterRevision {
        crate::encode::revision(
            self,
            &BTreeMap::new(),
            self.docket_cursor(),
            &self.unauthenticated_bounds(),
        )
    }

    fn unauthenticated_bounds(&self) -> BTreeSet<LawVersionId> {
        self.rows()
            .laws()
            .filter(|law| {
                [law.valid.start(), law.valid.end()]
                    .into_iter()
                    .any(|b| matches!(b, TimeBound::Unbounded { .. }))
            })
            .map(|law| law.id)
            .collect()
    }
}

impl RuleBook {
    /// Audit the actual frozen edition. Eligibility and unbounded
    /// witnesses must be those bound when the edition was installed.
    pub fn audit(
        &self,
        dockets: &DocketReceipts,
        today: CivilDate,
        bytes: &BTreeMap<Digest, Vec<u8>>,
    ) -> Result<AuditReceipt, AuditError> {
        let edition = self.current();
        let register = &edition.register;
        Audit {
            register,
            revision: edition.revision,
            eligible: Some(&edition.eligible),
            unwitnessed: &edition.unwitnessed,
            bytes,
        }
        .run(dockets, today)
    }
}

impl AuditArchive {
    /// Local audit of a register and its supplied holdings. This route
    /// cannot confer a release authorization or create a new register cut.
    pub fn evaluate(self, bytes: &BTreeMap<Digest, Vec<u8>>) -> Result<AuditReceipt, AuditError> {
        let register = self.register.open().map_err(|_| AuditError::Register)?;
        let unwitnessed = register.unauthenticated_bounds();
        Audit {
            register: &register,
            revision: crate::encode::revision(
                &register,
                &BTreeMap::new(),
                register.docket_cursor(),
                &unwitnessed,
            ),
            eligible: None,
            unwitnessed: &unwitnessed,
            bytes,
        }
        .run(&self.dockets, self.today)
    }
}

struct Audit<'a> {
    register: &'a CabRegister,
    revision: RegisterRevision,
    eligible: Option<&'a BTreeSet<Digest>>,
    unwitnessed: &'a BTreeSet<LawVersionId>,
    bytes: &'a BTreeMap<Digest, Vec<u8>>,
}

fn day(at: UtcMillis) -> i64 {
    at.get().div_euclid(DAY)
}

impl Audit<'_> {
    fn captured(
        &self,
        source: &SourceRef,
        snapshot: SnapshotId,
        digest: Digest,
        checked: UtcMillis,
    ) -> bool {
        let Some(record) = self.register.snapshots.get(&snapshot) else {
            return false;
        };
        let manifest = record.manifest();
        // Even an unchanged body needs a new observation. Merely having
        // a blob with the right hash somewhere in the store cannot renew it.
        self.register
            .index
            .snapshots_of(&digest)
            .contains(&snapshot)
            && day(manifest.retrieved_at) == day(checked)
            && manifest.retrieved_at <= checked
            && self
                .register
                .index
                .snapshots_of(&source.digest)
                .iter()
                .any(|old| {
                    let prior = self.register.snapshots[old].manifest();
                    prior.source == manifest.source
                        && day(prior.retrieved_at) == source.retrieved.days_since_unix_epoch()
                })
    }

    fn held_at_retrieval(&self, source: &SourceRef) -> bool {
        self.register
            .index
            .snapshots_of(&source.digest)
            .iter()
            .any(|id| {
                day(self.register.snapshots[id].manifest().retrieved_at)
                    == source.retrieved.days_since_unix_epoch()
            })
    }

    fn run(&self, dockets: &DocketReceipts, today: CivilDate) -> Result<AuditReceipt, AuditError> {
        let register = self.register.rows();
        if self.revision != dockets.register_revision
            || self.register.docket_cursor() != dockets.docket
        {
            return Err(AuditError::Revision);
        }
        if today != self.register.as_of() {
            return Err(AuditError::VerificationTime);
        }
        let mut observations = BTreeMap::new();
        let mut held = BTreeSet::new();
        for row in &dockets.observations {
            let Some(law) = register.law(row.row) else {
                return Err(AuditError::Enrollment);
            };
            if observations.insert(row.row, row).is_some()
                || row.attempts.len() != law.sources.len()
                || (row.planted_error && !self.register.synthetic())
            {
                return Err(AuditError::Enrollment);
            }
            if day(row.checked_at) != today.days_since_unix_epoch()
                || day(row.previous_at) != law.verified_on.days_since_unix_epoch()
                || row.previous_at > row.checked_at
                || law.sources.iter().any(|s| s.retrieved > law.verified_on)
            {
                return Err(AuditError::VerificationTime);
            }
            for (src, attempt) in law.sources.iter().zip(&row.attempts) {
                if !self.held_at_retrieval(src) {
                    return Err(AuditError::Snapshot);
                }
                held.insert(src.digest);
                if let Attempt::Captured { snapshot, digest } = *attempt {
                    if !self.captured(src, snapshot, digest, row.checked_at) {
                        return Err(AuditError::Snapshot);
                    }
                    held.insert(digest);
                }
            }
        }
        if observations.is_empty() || observations.len() != register.laws().count() {
            return Err(AuditError::Enrollment);
        }
        for action in register.actions() {
            if action.verified_on > today
                || action.date > today
                || action
                    .sources
                    .iter()
                    .any(|s| s.retrieved > action.verified_on)
            {
                return Err(AuditError::VerificationTime);
            }
            for source in &action.sources {
                if !self.held_at_retrieval(source) {
                    return Err(AuditError::Snapshot);
                }
                held.insert(source.digest);
            }
        }
        if held.iter().any(|id| {
            self.eligible.is_some_and(|s| !s.contains(id))
                || self.bytes.get(id).is_none_or(|b| Digest::hash(b) != *id)
        }) {
            return Err(AuditError::Snapshot);
        }
        let mut rows = BTreeMap::new();
        for law in register.laws() {
            let row = self.assess(law, observations[&law.id], today, dockets.docket)?;
            rows.insert(law.id, row);
        }
        // A reviewed replacement must be a complete verified row in the
        // same edition. A chain, cycle or unverified successor cannot release it.
        for row in rows.values() {
            if let Some(id) = row.successor
                && rows.get(&id).is_none_or(|r| {
                    r.disposition != Disposition::Verified
                        || r.attempts.contains(&Attempt::Unreachable)
                })
            {
                return Err(AuditError::Review);
            }
        }
        Ok(partition(
            self.revision,
            today,
            self.register.synthetic(),
            rows.into_values().collect(),
        ))
    }

    fn assess(
        &self,
        law: &LawVersion,
        check: &Observation,
        today: CivilDate,
        docket: DocketCursor,
    ) -> Result<RowDisposition, AuditError> {
        let mut pending_actions: Vec<_> = self.register.pending_actions(law.id, today).collect();
        let mut changed = false;
        let mut unreachable = false;
        for (source, attempt) in law.sources.iter().zip(&check.attempts) {
            match attempt {
                Attempt::Unreachable => unreachable = true,
                Attempt::Captured { digest, .. } => changed |= *digest != source.digest,
            }
        }
        let mut stale = false;
        let mut successor = None;
        if let Some(review) = &check.review {
            let cited = law
                .sources
                .iter()
                .zip(&check.attempts)
                .any(|(src, attempt)| {
                    matches!(attempt, Attempt::Captured { digest, .. }
                    if *digest == review.source && (!changed || src.digest != *digest))
                });
            if !cited
                || review.quote.trim().is_empty()
                || !self.bytes[&review.source]
                    .windows(review.quote.len())
                    .any(|s| s == review.quote.as_bytes())
            {
                return Err(AuditError::Review);
            }
            stale = review.status != law.status || review.valid != law.valid;
            if let Some(id) = review.successor {
                let next = self.register.rows().law(id).ok_or(AuditError::Review)?;
                if id == law.id
                    || !(changed || stale)
                    || next.jurisdiction != law.jurisdiction
                    || next.provision != law.provision
                    || next.instrument != law.instrument
                    || next.status != review.status
                    || next.valid != review.valid
                    || next.verified_on < law.verified_on
                    || !next.sources.iter().any(|s| s.digest == review.source)
                    || law.sources.iter().zip(&check.attempts).any(|(src, attempt)| {
                        matches!(attempt, Attempt::Captured { digest, .. }
                            if *digest != src.digest && !next.sources.iter().any(|s| s.digest == *digest && s.retrieved == today))
                    })
                {
                    return Err(AuditError::Review);
                }
                successor = Some(id);
            }
        }
        if cfg!(feature = "mut-digest-only-renewal")
            && !changed
            && !unreachable
            && !pending_actions.is_empty()
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-digest-only-renewal (ignore unresolved docket after unchanged fetch)"
            );
            pending_actions.clear();
        }
        use Disposition::*;
        let disposition = if stale && successor.is_none() {
            Stale
        } else if !pending_actions.is_empty() || self.unwitnessed.contains(&law.id) {
            PendingReview
        } else if unreachable && !crate::cab::fresh(law.verified_on, today) {
            Unreachable
        } else if successor.is_some() && !unreachable {
            Corrected
        } else if changed || successor.is_some() {
            PendingReview
        } else {
            Verified
        };
        let renew = !unreachable && matches!(disposition, Verified | Corrected);
        Ok(RowDisposition {
            row: law.id,
            jurisdiction: law.jurisdiction,
            disposition,
            snapshot: law.sources[0].digest,
            valid: law.valid,
            docket,
            previous_at: check.previous_at,
            verified_at: if renew {
                check.checked_at
            } else {
                check.previous_at
            },
            checked_at: check.checked_at,
            attempts: check.attempts.clone(),
            pending_actions,
            review: check.review.as_ref().map(Review::digest),
            successor,
            planted_error: check.planted_error,
        })
    }
}

fn partition(
    register_revision: RegisterRevision,
    today: CivilDate,
    synthetic: bool,
    rows: Vec<RowDisposition>,
) -> AuditReceipt {
    use Disposition::*;
    let mut scopes = BTreeMap::new();
    for row in &rows {
        let j = row.jurisdiction;
        let (counts, open, held) = scopes.entry(j).or_insert_with(|| {
            (
                JurisdictionCounts {
                    jurisdiction: j,
                    enrolled: 0,
                    stale: 0,
                    pending_review: 0,
                },
                Vec::new(),
                Vec::new(),
            )
        });
        counts.enrolled += 1;
        counts.stale += u32::from(row.disposition == Stale);
        counts.pending_review += u32::from(row.disposition == PendingReview);
        if matches!(row.disposition, Verified | Corrected) {
            open.push(row.row)
        } else {
            held.push(row.row)
        }
    }
    let mut releasable = Vec::new();
    let mut blocked = Vec::new();
    let mut by_jurisdiction = Vec::new();
    for (jurisdiction, (counts, yes, no)) in scopes {
        by_jurisdiction.push(counts);
        if !yes.is_empty() {
            releasable.push(JurisdictionScope {
                jurisdiction,
                rows: yes,
            });
        }
        if !no.is_empty() {
            blocked.push(JurisdictionScope {
                jurisdiction,
                rows: no,
            });
        }
    }
    AuditReceipt {
        register_revision,
        today,
        synthetic,
        rows,
        releasable,
        blocked,
        by_jurisdiction,
    }
}
