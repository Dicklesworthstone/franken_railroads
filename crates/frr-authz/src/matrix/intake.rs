//! Operation and destination binding shared by constructors and release intake.
use super::*;
use crate::{
    ActorCheckRecord, AfeId, AltId, ArtifactDigest, CheckResult, ClaimRef, CompanyId,
    DecisionCardRef, DeskId, DestinationRef, DraftRoute, EffectDraft, EffectId, ExposureEstimate,
    IdemKey, Reversibility, ReviewBundle, RoleRef, UtcMillis,
};

/// A row from the service's enabled route registry, independent of the draft.
/// Only the release service can open a connector. No key is part of this row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredRoute {
    pub operation: RegisteredOperationId,
    pub target: Target,
    pub destination: DestinationRef,
    pub destination_class: String,
    pub connector_op: String,
    pub connector_config: Digest,
    pub registry_head: Digest,
}

#[derive(Debug, Clone, Copy)]
pub struct OperationInput<'a> {
    pub operation: RegisteredOperationId,
    pub payload: &'a [u8],
    pub route: &'a DraftRoute,
    pub registered: Option<&'a RegisteredRoute>,
}

/// Evidence supplied by the service, independently of the submitted bytes.
/// The signed human and standing paths cannot be interchanged.
#[derive(Debug, Clone, Copy)]
pub enum ReleaseEvidence<'a> {
    Human {
        required: &'a [RoleRef],
        presented: &'a [RoleRef],
    },
    Standing {
        grant: &'a GrantTerms,
        evidence: &'a StandingEvidence<'a>,
    },
}

/// Complete release intake. Consumers of a submitted operation must use
/// this path. A bare AuthQuery only describes a conditional policy cell.
#[derive(Debug, Clone, Copy)]
pub struct ReleaseRequest<'a> {
    pub query: AuthQuery,
    pub input: OperationInput<'a>,
    pub evidence: ReleaseEvidence<'a>,
}

/// The caller supplies unsigned content. Class, payload digest, route and
/// matrix digest are bound by the constructor.
#[derive(Debug, Clone)]
pub struct DraftTerms {
    pub id: EffectId,
    pub company: CompanyId,
    pub desk: DeskId,
    pub cites: Vec<ClaimRef>,
    pub card: DecisionCardRef,
    pub alternative: AltId,
    pub afe: Option<AfeId>,
    pub artifact: ArtifactDigest,
    pub reversibility: Reversibility,
    pub exposure: ExposureEstimate,
    pub actor_checks: ActorCheckRecord,
    pub review: ReviewBundle,
    pub expires_at: UtcMillis,
    pub idem: IdemKey,
}

impl PolicyMatrix {
    pub(super) fn bind_effect(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        role: ReleaseType,
    ) -> Result<(AuthQuery, Requirements), RcCode> {
        let bound = self
            .bind_payload(*q, input.operation, input.payload)
            .map_err(|r| r.code)?;
        let req = match role {
            ReleaseType::HumanApproval if bound.release == role => self.decide(&bound),
            ReleaseType::HumanApproval => return Err(rc(312)),
            _ => self.constructor(&bound, role),
        }
        .requirements()?;
        let row = self
            .policy
            .operations
            .rows
            .get(&input.operation)
            .ok_or_else(|| rc(308))?;
        match (input.route, input.registered) {
            (DraftRoute::RecommendationOnly { target }, None)
                if q.release == ReleaseType::Draft && *target == q.target => {}
            (
                DraftRoute::Bound {
                    target,
                    destination,
                    connector_config,
                    registry_head,
                },
                Some(route),
            ) if *target == q.target
                && route.target == *target
                && route.destination == *destination
                && route.operation == input.operation
                && route.connector_config == *connector_config
                && route.registry_head == *registry_head
                && route.destination_class == row.destination_class
                && route.connector_op == row.connector_op
                && !row.connector_op.is_empty() => {}
            _ => return Err(rc(308)),
        }
        Ok((bound, req))
    }

    pub(super) fn checked_draft(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        terms: DraftTerms,
        now: UtcMillis,
    ) -> Result<EffectDraft, RcCode> {
        let (bound, _) = self.bind_effect(q, input, ReleaseType::Draft)?;
        if q.desk.get() != u32::from(terms.desk.tag()) || now >= terms.expires_at {
            return Err(rc(308));
        }
        let roster = &self.policy.operations.rows[&input.operation].roster;
        if !terms
            .actor_checks
            .predicates
            .iter()
            .map(|(code, _)| code)
            .eq(roster)
        {
            return Err(rc(308));
        }
        for (code, result) in &terms.actor_checks.predicates {
            if let CheckResult::Refused(_) = result {
                return Err(*code);
            }
        }
        Ok(EffectDraft {
            id: terms.id,
            class: bound.slot.effect()?,
            company: terms.company,
            desk: terms.desk,
            operation: input.operation,
            payload_digest: Digest::hash(input.payload),
            cites: terms.cites,
            card: terms.card,
            alternative: terms.alternative,
            afe: terms.afe,
            route: input.route.clone(),
            artifact: terms.artifact,
            reversibility: terms.reversibility,
            exposure: terms.exposure,
            actor_checks: terms.actor_checks,
            review: terms.review,
            expires_at: terms.expires_at,
            idem: terms.idem,
            matrix: self.policy.digest,
        })
    }

    /// Check the named roles in addition to the human-only cell. The service
    /// verifies the signers and tokens before using the result.
    pub fn approve_path(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        required: &[RoleRef],
        presented: &[RoleRef],
    ) -> Result<Requirements, RcCode> {
        self.human_requirements(q, input, required, presented)
            .map(|(_, req)| req)
    }

    fn human_requirements(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        required: &[RoleRef],
        presented: &[RoleRef],
    ) -> Result<(AuthQuery, Requirements), RcCode> {
        let (bound, mut req) = self.bind_effect(q, input, ReleaseType::HumanApproval)?;
        let roles: BTreeSet<_> = required.iter().collect();
        if roles.is_empty()
            || roles.len() != required.len()
            || presented.len() != roles.len()
            || roles != presented.iter().collect()
        {
            return Err(rc(312));
        }
        req.human_tokens = roles.len().try_into().map_err(|_| rc(312))?;
        Ok((bound, req))
    }

    pub(super) fn check_release(&self, request: ReleaseRequest<'_>) -> (AuthQuery, Decision) {
        let ReleaseRequest {
            query,
            input,
            evidence,
        } = request;
        let result = match evidence {
            ReleaseEvidence::Human {
                required,
                presented,
            } => self.human_requirements(&query, input, required, presented),
            ReleaseEvidence::Standing { grant, evidence } => {
                self.standing_requirements(&query, input, grant, *evidence)
            }
        };
        match result {
            Ok((bound, requirements)) => (bound, Decision::Admit(requirements)),
            Err(rc) => (query, Decision::Refuse(rc)),
        }
    }
}
