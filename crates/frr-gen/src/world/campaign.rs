//! One confirmed request. Freeze the evaluator inputs before intake, then
//! the request before generating any holdouts. Never expose seed bytes.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RequestKey {
    pub campaign: Digest,
    /// The spending authority supplies the resolved family, not a display name.
    pub selection_family: Digest,
    pub index: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Intake {
    pub candidate: Digest,
    pub baseline: Digest,
    pub task: Digest,
    pub rule: Digest,
    pub strata: Vec<Digest>,
    pub clusters: u32,
    /// Maximum number of independent cluster draws for this request.
    pub budget: u32,
}

/// A non-cloneable evaluator-side request. Replaying with the same private
/// material and identical commitments produces exactly the same roster.
pub struct Campaign {
    seed: [u8; 32],
    precommit: Digest,
    accepted: Option<(Digest, u32)>,
    roster: Option<Roster>,
}

struct Roster {
    commitment: Digest,
    family: Digest,
    streams: Vec<WorldStreams>,
}

impl Campaign {
    pub fn begin(
        key: RequestKey,
        policy: Digest,
        evaluator: Digest,
        seed: [u8; 32],
    ) -> Result<Self, WorldError> {
        if key.index == 0 {
            return Err(invalid("confirmation request indices start at one"));
        }
        let seed_commitment = root("frr.seed/v1", (key, policy, evaluator, seed))?;
        let precommit = root("frr.campaign/v1", (key, policy, evaluator, seed_commitment))?;
        Ok(Self {
            seed,
            precommit,
            accepted: None,
            roster: None,
        })
    }

    pub fn precommit(&self) -> Digest {
        self.precommit
    }

    pub fn accept(&mut self, mut request: Intake) -> Result<Digest, WorldError> {
        if self.accepted.is_some() {
            return Err(invalid("request already committed"));
        }
        if request.clusters == 0 || request.strata.is_empty() {
            return Err(invalid("empty confirmation design"));
        }
        if request.clusters > request.budget {
            return Err(WorldError::BudgetExhausted);
        }
        request.strata = canonical_set(&request.strata)?;
        let id = root("frr.intake/v1", (self.precommit, &request))?;
        self.accepted = Some((id, request.clusters));
        Ok(id)
    }

    pub fn derive_roster(
        &mut self,
        spec: &WorldSpec,
        family: &FamilyManifest,
        context: &DrawContext,
    ) -> Result<Digest, WorldError> {
        let (intake, count) = self
            .accepted
            .ok_or_else(|| invalid("no committed intake"))?;
        if self.roster.is_some() {
            return Err(invalid("roster already committed"));
        }
        if spec.use_case != WorldUse::BlindedPolicyQualification
            || !family.eligible_uses.contains(&spec.use_case)
            || family.id != spec.truth_family
            || family.hazard_card.is_none()
        {
            return Err(WorldError::IneligibleUse(spec.use_case));
        }
        let family_root = root(
            "frr.enrolled.family/v1",
            (family.recipe()?, family.hazard_card, spec.digest()?),
        )?;
        let mut streams = Vec::new();
        streams
            .try_reserve_exact(count as usize)
            .map_err(|_| WorldError::BudgetExhausted)?;
        let mut commitments = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for cluster in 0..count {
            let salt = root("frr.cluster/v1", (intake, cluster))?;
            let private = blake3::keyed_hash(&self.seed, salt.as_bytes());
            let namespace = Digest::from_bytes(*private.as_bytes());
            let address = WorldAddress::derive(spec, family, context, namespace)?;
            if !seen.insert(address.philox_world()) {
                return Err(invalid("cluster draw namespace collision"));
            }
            let row = WorldStreams::enroll(address, spec.scenario_cards, &context.reports)?;
            commitments.push(root("frr.enrolled/v1", (cluster, address.0, &row.streams))?);
            streams.push(row);
        }
        let commitment = root("frr.roster/v1", (intake, family_root, commitments))?;
        self.roster = Some(Roster {
            commitment,
            family: family_root,
            streams,
        });
        Ok(commitment)
    }

    pub fn roster_commitment(&self) -> Option<Digest> {
        self.roster.as_ref().map(|r| r.commitment)
    }

    pub(super) fn enrolled(
        &self,
        index: u32,
        spec: &WorldSpec,
        family: &FamilyManifest,
    ) -> Result<(Digest, &WorldStreams), WorldError> {
        let roster = self
            .roster
            .as_ref()
            .ok_or_else(|| invalid("scoring requires a committed roster"))?;
        if roster.family
            != root(
                "frr.enrolled.family/v1",
                (family.recipe()?, family.hazard_card, spec.digest()?),
            )?
        {
            return Err(invalid("world does not match enrolled recipe"));
        }
        let row = roster
            .streams
            .get(index as usize)
            .ok_or(WorldError::BudgetExhausted)?;
        Ok((roster.commitment, row))
    }
}
