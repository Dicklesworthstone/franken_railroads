//! Review the artifact that will actually be distributed, including its
//! read set and the other views available to the recipient.
use super::*;

/// The card-specific decoder supplies the candidates consistent with one
/// visible row. A stable token may be shared across different releases.
/// The row digest prevents reviewing a different redaction of the data.
#[derive(Clone, Debug, Serialize)]
pub struct MaskObservation {
    pub row: Digest,
    pub stable_id: Option<Digest>,
    pub tariff_key: Option<Digest>,
    pub candidates: BTreeSet<Digest>,
}

#[derive(Clone, Debug)]
pub struct DatedTariff {
    pub key: Digest,
    pub start_ms: i64,
    pub end_ms: i64,
    pub candidates: BTreeSet<Digest>,
}

pub struct ReviewView<'a> {
    pub batch: &'a RenderedBatch,
    pub masks: &'a [MaskObservation],
    /// Approval binds the exact artifact, including its inputs.
    pub share_alike_approval: Option<Digest>,
}

pub struct DistributionReview {
    approved: BTreeMap<Digest, Option<Digest>>,
    minimum: usize,
}

/// Receipt of what this principal has actually seen. A new grant for the
/// same principal is not a new anonymity set. Remember commitments only,
/// never the sensitive candidate lists.
#[derive(Default)]
pub(super) struct Exposure {
    reviewed: BTreeMap<Digest, Digest>,
    minimum: usize,
}

impl DistributionReview {
    /// Intersect linkage classes on the whole collection of views available
    /// together. Overlapping applicable tariffs are alternatives, not
    /// independent filters. A missing tariff witness fails closed.
    pub fn audit(
        views: &[ReviewView<'_>],
        tariffs: &[DatedTariff],
        minimum: usize,
    ) -> Result<Self, RenderError> {
        if minimum < 2 || views.is_empty() || tariffs.iter().any(|t| t.start_ms >= t.end_ms) {
            return Err(RenderError::UnpinnedRule);
        }
        let mut linked: BTreeMap<Digest, BTreeSet<Digest>> = BTreeMap::new();
        let mut approved = BTreeMap::new();
        for view in views {
            let batch = view.batch;
            batch.validate()?;
            let reads = &batch.manifest.reads;
            if approved.contains_key(&batch.digest)
                || (reads.share_alike() && view.share_alike_approval != Some(batch.digest))
                || (matches!(batch.manifest.release.recipient, Audience::Public { .. })
                    && !reads.private().is_empty())
            {
                return Err(RenderError::OutOfScope);
            }
            if batch.rule.sampling_and_masking.is_none() && view.masks.is_empty() {
                approved.insert(batch.digest, None);
                continue;
            }
            if view.masks.len() != batch.rows.len() {
                return Err(unverified("mask coverage"));
            }
            let mut witness = commitment("frr.mask/v1", view.masks)?;
            let cut = batch.manifest.release.window.release_cut_ms;
            for (row, mask) in batch.rows.iter().zip(view.masks) {
                if Digest::hash(row) != mask.row {
                    return Err(unverified("mask row"));
                }
                let mut possible = mask.candidates.clone();
                if let Some(key) = mask.tariff_key {
                    let allowed: BTreeSet<_> = tariffs
                        .iter()
                        .filter(|t| t.key == key && t.start_ms <= cut && cut < t.end_ms)
                        .flat_map(|t| t.candidates.iter().copied())
                        .collect();
                    possible.retain(|id| allowed.contains(id));
                }
                // Pin the effective dated tariff join even when the same
                // token is reviewed again under a larger set of views.
                witness = commitment("frr.mask.candidates/v1", (witness, &possible))?;
                let remaining = if let Some(stable) = mask.stable_id {
                    let common = linked.entry(stable).or_insert_with(|| possible.clone());
                    common.retain(|id| possible.contains(id));
                    common.len()
                } else {
                    possible.len()
                };
                if remaining < minimum {
                    return Err(unverified("mask linkage"));
                }
            }
            approved.insert(batch.digest, Some(witness));
        }
        Ok(Self { approved, minimum })
    }

    pub(super) fn admit(
        &self,
        batch: &RenderedBatch,
        prior: &mut Exposure,
    ) -> Result<(), RenderError> {
        let witness = *self
            .approved
            .get(&batch.digest)
            .ok_or(RenderError::OutOfScope)?;
        if let Some(witness) = witness {
            if self.minimum < prior.minimum
                || prior
                    .reviewed
                    .iter()
                    .any(|(id, mask)| self.approved.get(id) != Some(&Some(*mask)))
            {
                return Err(unverified("joint mask review"));
            }
            prior.minimum = self.minimum;
            prior.reviewed.insert(batch.digest, witness);
        }
        Ok(())
    }
}
