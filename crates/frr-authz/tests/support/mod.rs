//! Independently supplied sandbox operations for positive release tests.
//! None of these R3/R4 connector rows is in the installed M1 inventory.
use frr_authz::*;
use frr_core::{
    ids::{PrincipalId, PrincipalRef, SegmentId, SigAlg},
    money::Currency,
};
use std::{collections::BTreeMap, time::Duration};

pub const SEED: &str = include_str!("../../../../registries/policy_matrix.toml");

pub fn d(n: u8) -> Digest {
    Digest::from_bytes([n; 32])
}
pub fn money(minor: i128) -> Money {
    Money::new(minor, Currency::Usd)
}
pub fn id(n: u32) -> RegisteredOperationId {
    RegisteredOperationId::new_checked(n)
}
pub fn at(n: i64) -> UtcMillis {
    UtcMillis::new(n)
}

pub fn sandbox_seed() -> String {
    let extra = r#"    { id = 101, schema = "commercial.quote/1", desk = "Commercial", slot = "EC-2", release = "Effect", allowed_fields = [{ quote = "ref" }], destination_class = "sandbox-quotes", connector_op = "post_quote", roster = [] },
    { id = 102, schema = "crew.call/1", desk = "Crew", slot = "EC-4 other", release = "Effect", allowed_fields = [{ job = "ref" }], destination_class = "sandbox-crew", connector_op = "post_call", roster = [402] },"#;
    SEED.replacen("operations = [", &format!("operations = [\n{extra}"), 1)
}

pub fn spot() -> AuthQuery {
    AuthQuery {
        mode: Mode::Delegated,
        rung: Rung::R4Delegated,
        slot: SLOTS[2],
        release: ReleaseType::Standing,
        principal: PrincipalKind::Llm,
        target: Target::Sandbox,
        desk: desk_kind("Commercial").unwrap(),
        pin: Pin::Strong,
        delegation: DelegationState::Live {
            epoch: DelegationEpoch(3),
        },
        exposure_fits: true,
    }
}

pub fn crew() -> AuthQuery {
    AuthQuery {
        mode: Mode::Recommend,
        rung: Rung::R3Recommend,
        slot: SLOTS[5],
        release: ReleaseType::Draft,
        desk: desk_kind("Crew").unwrap(),
        delegation: DelegationState::None,
        ..spot()
    }
}

pub fn payload(schema: &str, field: &str) -> Vec<u8> {
    OperationPayload {
        schema: schema.parse().unwrap(),
        fields: BTreeMap::from([(field.into(), PayloadValue::Reference(d(71)))]),
    }
    .canonical_bytes()
}

pub struct Fixture {
    pub matrix: PolicyMatrix,
    pub bytes: Vec<u8>,
    pub route: DraftRoute,
    pub registration: RegisteredRoute,
    pub terms: GrantTerms,
    pub basis: BasisScope,
    pub meter: ExposureBoundReceipt,
}

impl Fixture {
    pub fn new() -> Self {
        let bytes = payload("commercial.quote/1", "quote");
        let registration = RegisteredRoute {
            operation: id(101),
            target: Target::Sandbox,
            destination: DestinationRef::new_checked(d(1)),
            destination_class: "sandbox-quotes".into(),
            connector_op: "post_quote".into(),
            connector_config: d(2),
            registry_head: d(3),
        };
        let route = DraftRoute::Bound {
            target: registration.target,
            destination: registration.destination,
            connector_config: registration.connector_config,
            registry_head: registration.registry_head,
        };
        let terms = GrantTerms {
            id: DelegationId::new_checked(13),
            epoch: DelegationEpoch(3),
            company: CompanyId::new(1),
            desk: DeskId::Commercial(SegmentId::new(8)),
            artifact: ArtifactDigest::from_digest(d(4)),
            caveats: vec![Caveat::TargetIs(Target::Sandbox)],
            cap: ExposureCap {
                row: CapRowId(5),
                cap: money(2_500_000),
            },
            granted_by: OfficerRef::new_checked(d(6)),
            doa_row: DoaRowRef::new_checked(d(7)),
            expires_at: at(60000),
            t_detect: Duration::from_secs(1),
            monitors: [
                ("mon.drift", None, Rational::from_integer(100)),
                ("mon.override", Some(86400), Rational::new(1, 20).unwrap()),
                ("mon.refusal", Some(3600), Rational::new(1, 10).unwrap()),
                ("mon.complaint", Some(604800), Rational::from_integer(3)),
                ("mon.feed", None, Rational::from_integer(900)),
            ]
            .map(|(name, window, threshold)| MonitorSpec {
                statistic: SchemaId::new(name, 1).unwrap(),
                window: window.map(Duration::from_secs),
                threshold,
                max_age: Duration::from_secs(900),
            })
            .to_vec(),
            kill: KillSwitchRef::new_checked(d(8)),
            reviewer_policy: ReviewerPolicyRef(d(9)),
            eligibility: EligibilityRef(d(10)),
            volume: VolumeBand {
                lo_per_day: 10,
                hi_per_day: 17,
            },
            basis: StandingBasis::Identified { receipt: d(11) },
            exposure_claim: ExposureClaimKind::DeterministicBound,
        };
        let basis = BasisScope {
            basis: terms.basis,
            artifact: terms.artifact,
            desk: terms.desk,
            operation: id(101),
            support: d(12),
            intervention: InterventionMode::StandingRelease,
            reviewer_policy: terms.reviewer_policy,
            eligibility: terms.eligibility,
            volume: terms.volume,
            cap: terms.cap.clone(),
            claim: terms.exposure_claim,
        };
        let meter = ExposureBoundReceipt {
            payload: Digest::hash(&bytes),
            portfolio: d(13),
            horizon: (at(100), at(200)),
            support: d(12),
            model_version: ArtifactDigest::from_digest(d(14)),
            expiry: at(200),
            kind: terms.exposure_claim,
            level: None,
            effect_bound: money(100),
            joint_bound: money(235),
            composition: None,
            producer: PrincipalRef {
                id: PrincipalId::new(1),
                kind: PrincipalKind::Heuristic,
                registry_head: d(16),
            },
            // The service verifies signatures separately. No signature validity is claimed here.
            signature: Signature {
                key: KeyId::from_digest(d(17)),
                alg: SigAlg(1),
                bytes: vec![0x4c; 64],
            },
        };
        Self {
            matrix: PolicyMatrix::load(&sandbox_seed()).unwrap(),
            bytes,
            route,
            registration,
            terms,
            basis,
            meter,
        }
    }
    pub fn input(&self) -> OperationInput<'_> {
        OperationInput {
            operation: id(101),
            payload: &self.bytes,
            route: &self.route,
            registered: Some(&self.registration),
        }
    }
    pub fn evidence(&self) -> StandingEvidence<'_> {
        StandingEvidence {
            tier_two: None,
            scope: Some(&self.basis),
            receipt: Some(&self.meter),
            portfolio: d(13),
            support: d(12),
            producer: PrincipalRef {
                id: PrincipalId::new(1),
                kind: PrincipalKind::Heuristic,
                registry_head: d(16),
            },
            model: ArtifactDigest::from_digest(d(14)),
            now: at(120),
        }
    }
    pub fn grant(&self) -> Result<StandingDelegation, u16> {
        self.matrix
            .standing(&spot(), self.input(), self.terms.clone(), self.evidence())
            .map_err(RcCode::raw)
    }
}
