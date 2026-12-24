//! Synthetic acquisition adapter. Claims, materialized cuts, clock readings,
//! admissions, scores and close appends exercise the production transitions.
#![cfg(test)]

use super::super::*;
use crate::{
    AsOf, ClaimValue, ClockStamp, CutDependency, CutInputManifest, DependencyKind, FixtureEvidence,
    GuardReceiptSet, InformationCut, KnowledgeState, ProducerAccessProof, Provenance,
    SourceLeafRequest, Validity,
    forecast::*,
    resolve,
    scope::*,
    score::{IssuedForm, QuantityRule, ScoreRule},
};
use frr_core::{
    digest::ContentHash,
    ids::{CellId, EvidenceCutId, UnitRef},
    lane::{LicenceLane, Taint},
    time::{Bound, Bounds, ReleaseStamp, SourceArtifactRef, Tick, witness::*},
};
use std::collections::BTreeSet;

pub const START: i64 = 1_767_225_601_000;
pub const END: i64 = START + 7 * 86_400_000;
pub const DUE: i64 = END + 10_000;
pub const REVISED: i64 = DUE + 10_000;
pub const MODEL: &[u8] = b"registered fit";
pub type Ledger = ForecastLedger<MemorySlots<Service>, Script>;

pub fn h(n: u8) -> ContentHash {
    ContentHash::hash(&[b'c', n])
}
pub fn at(n: i64) -> UtcMillis {
    UtcMillis::new(n)
}
pub fn anchor(n: u8) -> AnchorRef {
    AnchorRef::from_digest(h(n))
}
pub fn vintage(n: u8) -> VintageRef {
    VintageRef::from_digest(h(n))
}
pub fn target() -> ForecastTarget {
    ForecastTarget {
        estimand: EstimandRef::from_digest(h(10)),
        support: Support::new(
            SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(11)))),
            PeriodRef::from_digest(h(12)),
            PopulationRef::from_digest(h(13)),
        ),
        series_segment: SeriesSegmentRef::from_digest(h(14)),
    }
}

pub fn profile() -> ClockWitness {
    ClockWitnessRegistry::embedded()
        .unwrap()
        .get(&"sim-sealed-v1".parse().unwrap())
        .unwrap()
        .clone()
}

pub struct Script(pub Result<i64, ScaleFault>);
impl ClockWitnessPort for Script {
    fn read_after_durable(
        &mut self,
        anchor: CommitAnchor,
        _: UtcMillis,
    ) -> Result<(CommitAnchor, ClockEvidence), ScaleFault> {
        Ok((
            anchor,
            ClockEvidence::SimulatedEpoch {
                tick: Tick::new(self.0?),
            },
        ))
    }
}

pub fn plan() -> ResolutionContract {
    ResolutionContract {
        service: ArtifactOrPrincipalRef::from_digest(h(20)),
        publisher: h(21),
        unit: UnitRef::from_digest(h(22)),
        basis: Additivity::Extensive {
            measure: MeasureRef::from_digest(h(23)),
        },
        monitor_plan: RolePlanRef::from_digest(h(24)),
        monitor_slice: SourceSliceRef::from_digest(h(25)),
        period_end: at(END),
        deadline: at(DUE),
        expected: 7,
        minimum: 7,
        vintage: VintageRule::FirstEligible,
        track: TrackKind::Primary,
        observation: OutcomeSpace::Quantity,
        rescore: None,
        crosswalk: None,
    }
}

fn cut(
    ev: &mut FixtureEvidence,
    n: u8,
    time: i64,
    members: BTreeSet<ContentHash>,
) -> EvidenceCutId {
    let anchor = anchor(n);
    let role = Some(plan().monitor_plan);
    let eligible = ReadSetRef::from_digest(h(n));
    ev.insert_anchor(anchor, at(time));
    ev.insert_read_set(eligible, members.clone());
    let dependencies = members
        .iter()
        .map(|&digest| CutDependency {
            digest,
            kind: DependencyKind::SourceBytes,
            committed_at: at(time),
            committed_anchor: anchor,
            release_bounds: None,
        })
        .collect();
    ev.insert_cut_manifest(
        anchor,
        at(time),
        LicenceLane::Open,
        role,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible,
            dependencies,
        },
    );
    let (resolved, id) = resolve(
        &AsOf::new(anchor, at(time), InformationCut::TwinRecord, None),
        LicenceLane::Open,
        role,
        ev,
    )
    .unwrap();
    ev.insert_resolved_cut(id, resolved, members, at(time));
    id
}

fn leaf(
    ev: &mut FixtureEvidence,
    cut: EvidenceCutId,
    n: u8,
    v: VintageRef,
    value: ClaimValue<i64>,
    published: Option<Bounds<UtcMillis>>,
) -> SourceLeafRequest<i64> {
    let (a, time) = ev.cut_anchor_time(cut).unwrap();
    let source = SourceArtifactRef::from_digest(h(n));
    let inputs = ReadSetRef::from_digest(h(n));
    ev.insert_read_set(inputs, BTreeSet::from([h(n)]));
    ev.insert_producer_proof(ProducerAccessProof::bound(inputs, Taint::default(), h(44)));
    let role = if published.is_some() {
        RoleBinding::Assigned {
            role: EvidenceRole::Monitor,
            plan: plan().monitor_plan,
            slice: plan().monitor_slice,
        }
    } else {
        RoleBinding::NotEvidenceForFitOrScore
    };
    SourceLeafRequest {
        scope: ScopeKey::new(target().estimand, target().support, v, role),
        plane: Plane::Record,
        clocks: ClockStamp::new(
            Validity::Unknown,
            RecordStamp::new_checked(time, a),
            published.map(|bounds| ReleaseStamp {
                released: Some(bounds),
                retrieval: Some(source),
                witness: None,
            }),
            None,
        ),
        unit: plan().unit,
        additivity: plan().basis,
        class: if published.is_some() {
            EvidenceClass::Reported
        } else {
            EvidenceClass::Estimated
        },
        colour: EvidenceColour::Verified {
            witness: VerificationRef::from_digest(h(45)),
        },
        knowledge: KnowledgeState::Identified(IdentificationRef::from_digest(h(46))),
        availability: Availability::Current,
        value,
        provenance: Provenance::new(vec![], vec![source], None, cut, inputs, inputs, vec![]),
        declared_taint: Taint::default(),
        access: AccessScopeRef::from_digest(h(47)),
        authority: AttestationRef::from_digest(h(48)),
        decision_facing: false,
        uncertainty: vec![],
        calibration: CalibrationStatus::Unearned,
        checks: vec![],
        validity_domain: ValidityDomainRef::from_digest(h(49)),
        guards: GuardReceiptSet::default(),
        refusal_codes: vec![],
        supersedes: None,
    }
}

#[derive(Clone)]
pub struct Service {
    pub ev: FixtureEvidence,
    pub claims: BTreeMap<ClaimId, Claim<i64>>,
    pub contracts: BTreeMap<ResolutionContractRef, ResolutionContract>,
    pub primary: Acquisition,
    pub revised: Acquisition,
    pub caller: ArtifactOrPrincipalRef,
    pub issue: EvidenceCutId,
    pub rule: ScoreRule,
    pub law: Option<IssuedForm<i64>>,
}

impl ResolutionRead for Service {
    type Quantity = i64;
    fn service(&self) -> ArtifactOrPrincipalRef {
        self.caller
    }
    fn evidence(&self) -> &dyn EvidenceRead {
        &self.ev
    }
    fn contract(&self, id: ResolutionContractRef) -> Option<&ResolutionContract> {
        self.contracts.get(&id)
    }
    fn acquisition(
        &self,
        _: ForecastTarget,
        _: ResolutionContractRef,
        revision: Option<VintageRef>,
    ) -> Option<&Acquisition> {
        Some(if revision.is_some() {
            &self.revised
        } else {
            &self.primary
        })
    }
    fn claim(&self, id: ClaimId) -> Option<&Claim<i64>> {
        self.claims.get(&id)
    }
    fn rule(&self, _: ScorePlanRef) -> Option<&ScoreRule> {
        Some(&self.rule)
    }
    fn law(&self, _: ForecastRef) -> Option<&IssuedForm<i64>> {
        self.law.as_ref()
    }
}

impl Service {
    pub fn new() -> Self {
        let mut ev = FixtureEvidence::new();
        ev.insert_estimand(target().estimand, About::Record);
        let issue = cut(&mut ev, 50, START - 500, BTreeSet::from([h(70)]));
        let snapshot = |ev: &mut FixtureEvidence, n, time| Acquisition {
            anchor: anchor(n),
            cut: cut(ev, n, time, [101, 102, 103, 104, 141, 142].map(h).into()),
            ledger: LedgerPositionRef::from_digest(h(n)),
            publisher_order: vec![],
            mirrors: BTreeMap::new(),
            releases: vec![],
            retired: false,
        };
        let primary = snapshot(&mut ev, 51, DUE);
        let revised = snapshot(&mut ev, 52, REVISED);
        Self {
            ev,
            issue,
            primary,
            revised,
            caller: plan().service,
            contracts: BTreeMap::new(),
            claims: BTreeMap::new(),
            rule: ScoreRule::Quantity(QuantityRule::MedianAbsoluteError),
            law: None,
        }
    }

    pub fn enroll(&mut self, contract: ResolutionContract) -> [RosterItem; 2] {
        let id = contract.contract_ref();
        self.contracts.insert(id, contract);
        let base = RosterItem {
            campaign: h(30),
            arm: h(31),
            track: h(32),
            origin: at(START - 500),
            period_start: at(START),
            terms: ForecastTerms {
                target: target(),
                horizon: HorizonRef::from_digest(h(33)),
                author: ArtifactOrPrincipalRef::from_digest(h(34)),
                family: ForecastFamilyRef::from_digest(h(35)),
                baseline: None,
                resolution: id,
                score: self.rule.plan_ref(),
                monitoring: MonitorPlanRef::from_digest(h(36)),
            },
            role_plan: plan().monitor_plan,
        };
        [
            RosterItem {
                arm: h(37),
                terms: ForecastTerms {
                    baseline: Some(base.slot()),
                    ..base.terms
                },
                ..base
            },
            base,
        ]
    }

    pub fn add(&mut self, n: u8, y: i64) -> ClaimId {
        self.release(n, y, None, |_| {})
    }

    pub fn release(
        &mut self,
        n: u8,
        y: i64,
        correction: Option<ClaimId>,
        edit: impl FnOnce(&mut SourceLeafRequest<i64>),
    ) -> ClaimId {
        let snapshot = if correction.is_some() {
            &mut self.revised
        } else {
            &mut self.primary
        };
        let time = if correction.is_some() { DUE } else { END } + 100 * i64::from(n);
        let published = Bounds::new(Bound::Closed(at(time)), Bound::Closed(at(time))).unwrap();
        let mut request = leaf(
            &mut self.ev,
            snapshot.cut,
            100 + n,
            vintage(n),
            ClaimValue::Exact(y),
            Some(published),
        );
        request.supersedes = correction;
        edit(&mut request);
        self.ev
            .insert_estimand(request.scope.estimand(), About::Record);
        let claim = Claim::source_leaf(request, &self.ev).unwrap();
        let id = claim.id();
        self.ev.insert_canonical_claim(claim.canonical());
        let digest = h(120 + n);
        self.ev
            .insert_source_release(digest, claim.provenance().used_inputs());
        self.claims.insert(id, claim);
        snapshot.publisher_order.push(vintage(n));
        snapshot.releases.push(Release {
            vintage: vintage(n),
            publisher: plan().publisher,
            segment: target().series_segment,
            digest,
            content: ReleaseContent::Observation(id),
            published,
            covered: 7,
            received: at(time + 1),
            delivery: Delivery::Publisher,
        });
        id
    }

    pub fn ledger(self, items: impl IntoIterator<Item = RosterItem>) -> Ledger {
        let store =
            MemorySlots::new(CellId::from_digest(h(80)), at(START - 100)).with_resolution(self);
        ForecastLedger::new(items, store, profile(), Script(Ok(999)))
    }
}

pub fn try_submit(
    ledger: &mut Ledger,
    item: RosterItem,
    value: i64,
) -> Result<ForecastRef, ClaimRefusal> {
    let service = &mut ledger.slots.reader;
    let value = if let Some(law) = &service.law {
        ClaimValue::Distribution(DistributionRef::from_digest(ContentHash::hash(
            &law.law_bytes().unwrap(),
        )))
    } else {
        ClaimValue::Exact(value)
    };
    let mut leaf = leaf(&mut service.ev, service.issue, 70, vintage(0), value, None);
    let contract = &service.contracts[&item.terms.resolution];
    leaf.unit = contract.unit;
    leaf.additivity = contract.basis;
    let claim = Claim::source_leaf(leaf, &service.ev).unwrap();
    service.ev.insert_canonical_claim(claim.canonical());
    service.claims.insert(claim.id(), claim.clone());
    let req = ForecastRequest {
        slot: item.slot(),
        terms: item.terms,
        claim: claim.id(),
        artifact: ContentHash::hash(MODEL),
        dependencies: claim.provenance().used_inputs(),
        role_plan: item.role_plan,
        input_cutoff: service.issue,
    };
    let ev = service.ev.clone();
    let law = service.law.clone();
    let rule = service.rule.clone();
    ledger.admit(
        req,
        &ForecastInputs {
            claim: &claim,
            artifact: MODEL,
            law: law.as_ref(),
            rule: &rule,
            evidence: &ev,
        },
    )
}

pub fn submit(ledger: &mut Ledger, item: RosterItem, y: i64) -> ForecastRef {
    try_submit(ledger, item, y).unwrap()
}

pub fn single(mut service: Service, contract: ResolutionContract) -> (Ledger, ForecastRef) {
    let [item, base] = service.enroll(contract);
    let mut ledger = service.ledger([item, base]);
    let f = submit(&mut ledger, item, 8);
    (ledger, f)
}

pub fn row(ledger: &Ledger, f: ForecastRef) -> &CloseRecord {
    ledger.disposition(CloseKey::primary(f.slot)).unwrap()
}

pub fn score(record: &CloseRecord) -> &Score {
    record.score().expect("scored forecast on this track")
}

pub fn paired(record: &CloseRecord) -> &PairDisposition {
    &record.pair.as_ref().expect("pair disposition").disposition
}

pub fn resolve_now(ledger: &mut Ledger, f: ForecastRef) -> Resolution {
    let result = ledger.close(f, anchor(51)).unwrap();
    eprintln!("registration {:?}, committed {result:?}", f.anchor);
    result
}
