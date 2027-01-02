//! A replay produces a candidate ledger and a receipt. Only the writer
//! can promote a head. The review export and report are bound to the
//! release pair, prior head and evidence cut, independent of input order.
use super::{Disposition, Fault, LineageReport, Replay, Wire, decisions, write_queue};
use frr_core::{ContentHash, ids::EvidenceCutId, refusal::Refusal};
use frr_ingest::narn_set::{Coherence, CoherenceReceipt};
use frr_net_schema::Ledger;

impl Disposition {
    pub(super) const fn tag(self) -> u8 {
        match self {
            Self::Persist => 0,
            Self::Reclassify => 1,
            Self::Split => 2,
            Self::Merge => 3,
            Self::Realign => 4,
            Self::Rekey => 5,
            Self::NewJunction => 6,
            Self::Retire => 7,
            Self::Revive => 8,
            Self::Unresolved => 9,
        }
    }
}

impl LineageReport {
    /// Digest of the same report bytes a replay receipt binds. A measured
    /// fixture can identify its report without claiming a live receipt.
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&ReplayReceipt::encode_report(self))
    }

    /// Includes all alternatives, with explicit unknown distances and
    /// the exact intervals that remain on the predecessor.
    pub fn queue_bytes(&self) -> Vec<u8> {
        let mut w = Wire(b"frr.net.review.v1\0".to_vec());
        w.0.extend(self.old.0.as_bytes());
        w.0.extend(self.new.0.as_bytes());
        w.block(&self.before.canonical_bytes());
        write_queue(&mut w, self);
        w.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayReceipt {
    report: LineageReport,
    cut: EvidenceCutId,
    request: ContentHash,
    coherence: [CoherenceReceipt; 2],
    report_digest: ContentHash,
    queue_digest: ContentHash,
}

impl ReplayReceipt {
    pub fn report(&self) -> &LineageReport {
        &self.report
    }
    pub fn report_digest(&self) -> ContentHash {
        self.report_digest
    }
    pub fn queue_digest(&self) -> ContentHash {
        self.queue_digest
    }
    pub fn cut(&self) -> EvidenceCutId {
        self.cut
    }
    /// Verified predecessor and successor evidence, in request order.
    /// StructuralOnly describes an exact pin, never a publisher bundle.
    pub fn coherence(&self) -> &[CoherenceReceipt; 2] {
        &self.coherence
    }
    /// A compact index over the versioned claim and event bytes in the
    /// ledger. Full transfer details stay available through report().
    pub fn report_bytes(&self) -> Vec<u8> {
        Self::encode_report(&self.report)
    }
    fn encode_report(r: &LineageReport) -> Vec<u8> {
        // For a completed replay the after root already commits the
        // archive witness, precise stationing and every prior claim. A
        // pending replay must still bind them without advancing that head.
        let mut w = match r.pending_commitment {
            Some(root) => {
                let mut bytes = b"frr.net.lineage_report.pending.v1\0".to_vec();
                bytes.extend(root.as_bytes());
                Wire(bytes)
            }
            None => Wire(b"frr.net.lineage_report.v1\0".to_vec()),
        };
        w.0.extend(r.old.0.as_bytes());
        w.0.extend(r.new.0.as_bytes());
        w.block(&r.before.canonical_bytes());
        w.block(&r.after.canonical_bytes());
        w.block(&r.time.canonical_bytes());
        w.n(r.events.len());
        for event in &r.events {
            w.block(&event.canonical_bytes());
        }
        decisions(&mut w, r);
        w.0
    }
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let r = &self.report;
        Self::encode(
            self.request,
            self.cut,
            [r.old.0, r.new.0],
            [self.report_digest, self.queue_digest],
            [r.before, r.after],
            r.pending(),
            [&self.coherence[0], &self.coherence[1]],
        )
    }

    /// Reconstruct the same receipt from the writer's pinned, authorized
    /// inputs and the four blobs belonging to one store commit.
    pub(super) fn encode(
        request: ContentHash,
        cut: EvidenceCutId,
        pair: [ContentHash; 2],
        artifacts: [ContentHash; 2],
        versions: [super::TwinVersion; 2],
        pending: bool,
        coherence: [&CoherenceReceipt; 2],
    ) -> Vec<u8> {
        let mut w = Wire(b"frr.net.replay_receipt.v1\0".to_vec());
        w.0.extend(request.as_bytes());
        w.0.extend(cut.to_bytes());
        for d in pair.into_iter().chain(artifacts) {
            w.0.extend(d.as_bytes());
        }
        for version in versions {
            w.block(&version.canonical_bytes());
        }
        w.0.push(u8::from(pending));
        for receipt in coherence {
            w.0.extend(receipt.reference().0.as_bytes());
            w.0.push(match &receipt.coherence {
                Coherence::Coherent { .. } => 0,
                Coherence::StructuralOnly => 1,
                Coherence::Mixed { .. } => 2,
            });
        }
        w.0
    }
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

impl Replay<'_> {
    /// Match both requested manifest digests under the same authority
    /// check that opens the tables. An unrelated, but internally coherent,
    /// pair is still the wrong replay.
    pub fn prepare(
        &self,
        old: &Ledger,
        pair: [ContentHash; 2],
    ) -> Result<(Ledger, ReplayReceipt), Box<Refusal>> {
        let (ledger, report) = self
            .checked(old, self.successor.pin.manifest, Some(pair))
            .map_err(Fault::refusal)?;
        let request = ContentHash::hash(&self.request.canonical_bytes());
        let receipt = ReplayReceipt {
            cut: self.predecessor.carrier.cut,
            coherence: [
                self.predecessor.pin.receipt.clone(),
                self.successor.pin.receipt.clone(),
            ],
            queue_digest: ContentHash::hash(&report.queue_bytes()),
            report_digest: report.digest(),
            report,
            request,
        };
        Ok((ledger, receipt))
    }
}
