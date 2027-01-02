//! The exact inputs a projection reads (BD-0036 test 15; plan §12.5
//! `admitted_inputs`: the "exact (AdmissionId, InterpretationId) pairs and
//! release-set members read").
//!
//! [`AdmittedInputs::from_manifest`] pairs each member of a BD-0032.2
//! release-set manifest with the interpretation its admission receipt
//! committed and the custody snapshot that admission binds. The projector
//! refuses a carrier whose lines or nodes snapshot is not the admitted
//! member's, so A1 never reads an input the manifest does not name.
//! [`AdmittedInputs::digest`] is the receipt's `InputManifestRef`, and the
//! receipt's `coherence` is the manifest's, copied.

use std::collections::BTreeMap;

mod load;
pub use load::{LoadedNarn, NarnReader, NarnSource};

use frr_core::key::SnapshotId;
use frr_net_schema::{CoherenceReceiptRef, InputManifestRef};
use frr_src::{
    admission::{
        AdmissionId, AdmissionReceipt, MemberRole, OriginBinding, ReleaseSetId, ReleaseSetManifest,
    },
    custody::InterpretationId,
};

/// One release-set member as read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub admission: AdmissionId,
    pub interpretation: InterpretationId,
    /// The custody snapshot the admission binds; `None` for a synthetic origin.
    pub snapshot: Option<SnapshotId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedInputs {
    pub release_set: ReleaseSetId,
    pub coherence: CoherenceReceiptRef,
    pub members: BTreeMap<MemberRole, Member>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmittedFault {
    /// The manifest names an admission whose receipt was not supplied.
    UnknownAdmission {
        role: MemberRole,
        admission: AdmissionId,
    },
}

impl AdmittedInputs {
    /// Resolve each manifest member against the admission receipts.
    pub fn from_manifest(
        manifest: &ReleaseSetManifest,
        receipts: &[AdmissionReceipt],
    ) -> Result<Self, AdmittedFault> {
        let by_id: BTreeMap<AdmissionId, &AdmissionReceipt> =
            receipts.iter().map(|r| (r.id(), r)).collect();
        let mut members = BTreeMap::new();
        for (&role, &admission) in &manifest.members {
            let receipt = by_id
                .get(&admission)
                .ok_or(AdmittedFault::UnknownAdmission { role, admission })?;
            let snapshot = match receipt.origin() {
                OriginBinding::Real { custody } => Some(custody),
                OriginBinding::Synthetic(_) => None,
            };
            members.insert(
                role,
                Member {
                    admission,
                    interpretation: receipt.interpretation(),
                    snapshot,
                },
            );
        }
        Ok(Self {
            release_set: manifest.id(),
            coherence: CoherenceReceiptRef(manifest.coherence.0),
            members,
        })
    }

    /// The content address of the release set and each member's
    /// (admission, interpretation) pair, in role order.
    pub fn digest(&self) -> InputManifestRef {
        frr_net_schema::opening::manifest_ref(
            self.release_set.0,
            self.members
                .iter()
                .map(|(role, m)| (*role as u8, m.admission.0, m.interpretation.0)),
        )
    }

    /// The roles `self` reads that `other` does not read identically.
    pub fn missing_from(&self, other: &Self) -> Vec<MemberRole> {
        self.members
            .iter()
            .filter(|&(role, member)| other.members.get(role) != Some(member))
            .map(|(role, _)| *role)
            .collect()
    }
}
