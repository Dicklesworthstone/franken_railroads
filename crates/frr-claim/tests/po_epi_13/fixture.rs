//! Synthetic EP 724 inputs for the synchronous port. Only the clock and
//! acquired evidence are scripted. All state transitions go through frr-claim.

use crate::common::{MemoryEvidenceReader, base_leaf_request, h};
use frr_claim::{
    AsOf, Claim, ClaimValue, ClockStamp, CutDependency, CutInputManifest, DependencyKind,
    EvidenceRead, FixtureEvidence, InformationCut, ProducerAccessProof, Validity,
    forecast::*,
    resolve,
    scope::*,
    score::{IssuedForm, QuantityRule, ScoreRule},
};
use frr_core::{
    digest::ContentHash,
    ids::{AnchorRef, CellId, ClaimId, EvidenceCutId, UnitRef},
    lane::{LicenceLane, Taint},
    time::{
        Bound, Bounds, ConversionPolicy, ReleaseStamp, SourceArtifactRef, Tick, TimeScale,
        UtcMillis, witness::*,
    },
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const EPOCH: i64 = 1_767_225_600_000;
const MODEL: &[u8] = b"fixture fit from the prior week";
pub type Ledger = ForecastLedger<MemorySlots<Service>, Script>;

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Week {
    pub origin: i64,
    pub start: i64,
    pub end: i64,
    pub week_late: i64,
    pub before_filing: i64,
    pub filing: i64,
    pub published: i64,
    pub close: i64,
    pub correction: i64,
    pub rescore: i64,
    pub next_origin: i64,
    pub candidate: i64,
    pub comparator: i64,
    pub competing: i64,
    pub fallback: i64,
    pub observed: i64,
    pub corrected: i64,
}

pub fn at(ms: i64) -> UtcMillis {
    UtcMillis::new(ms)
}

pub fn anchor(n: u8) -> AnchorRef {
    AnchorRef::from_digest(h(n))
}

pub fn vintage(n: u8) -> VintageRef {
    VintageRef::from_digest(h(n))
}

fn roles() -> RolePlanRef {
    RolePlanRef::from_digest(h(24))
}

pub fn members(ev: &mut FixtureEvidence, inputs: BTreeSet<ContentHash>) -> ReadSetRef {
    let bytes: Vec<_> = inputs.iter().flat_map(|hash| hash.to_bytes()).collect();
    let key = ReadSetRef::from_digest(ContentHash::hash(&bytes));
    ev.insert_read_set(key, inputs);
    key
}

fn materialize(
    ev: &mut FixtureEvidence,
    head: AnchorRef,
    ms: i64,
    inputs: &[(ContentHash, DependencyKind)],
) -> EvidenceCutId {
    let time = at(ms);
    let eligible: BTreeSet<_> = inputs.iter().map(|&(hash, _)| hash).collect();
    let manifest = CutInputManifest {
        materialized_anchor: head,
        eligible: members(ev, eligible.clone()),
        dependencies: inputs
            .iter()
            .map(|&(digest, kind)| CutDependency {
                digest,
                kind,
                committed_at: time,
                committed_anchor: head,
                release_bounds: None,
            })
            .collect(),
    };
    ev.insert_anchor(head, time);
    ev.insert_cut_manifest(head, time, LicenceLane::Open, Some(roles()), manifest);
    let query = AsOf::new(head, time, InformationCut::TwinRecord, None);
    let (cut, id) = resolve(&query, LicenceLane::Open, Some(roles()), ev).unwrap();
    ev.insert_resolved_cut(id, cut, eligible, time);
    id
}

#[derive(Clone)]
pub struct Service {
    pub ev: FixtureEvidence,
    pub claims: BTreeMap<ClaimId, Claim<i64>>,
    pub primary: Acquisition,
    pub revised: Option<Acquisition>,
    contracts: BTreeMap<ResolutionContractRef, ResolutionContract>,
    target: ForecastTarget,
    rules: BTreeMap<ScorePlanRef, ScoreRule>,
    pub laws: BTreeMap<ForecastSlotRef, IssuedForm<i64>>,
}

impl ResolutionRead for Service {
    type Quantity = i64;
    fn service(&self) -> ArtifactOrPrincipalRef {
        ArtifactOrPrincipalRef::from_digest(h(20))
    }
    fn evidence(&self) -> &dyn EvidenceRead {
        &self.ev
    }
    fn claim(&self, id: ClaimId) -> Option<&Claim<i64>> {
        self.claims.get(&id)
    }
    fn rule(&self, id: ScorePlanRef) -> Option<&ScoreRule> {
        self.rules.get(&id)
    }
    fn law(&self, forecast: ForecastRef) -> Option<&IssuedForm<i64>> {
        self.laws.get(&forecast.slot)
    }
    fn contract(&self, id: ResolutionContractRef) -> Option<&ResolutionContract> {
        self.contracts.get(&id)
    }
    fn acquisition(
        &self,
        target: ForecastTarget,
        contract: ResolutionContractRef,
        revision: Option<VintageRef>,
    ) -> Option<&Acquisition> {
        self.contract(contract)?;
        if target != self.target {
            return None;
        }
        match revision {
            None => Some(&self.primary),
            Some(v) if v == vintage(2) => self.revised.as_ref(),
            _ => None,
        }
    }
}

pub struct Scenario {
    pub week: Week,
    pub service: Service,
    pub roster: Vec<RosterItem>,
    pub candidate: ForecastRequest,
    pub comparator: ForecastRequest,
    pub competing: ForecastRequest,
    pub fallback: ForecastRequest,
    pub diagnostic: ForecastRequest,
    pub distribution: ForecastRequest,
    pub outcome: ClaimId,
}

impl Service {
    fn add_claim(&mut self, req: frr_claim::SourceLeafRequest<i64>) -> ClaimId {
        self.ev.insert_estimand(req.scope.estimand(), About::Record);
        let claim = Claim::source_leaf(req, &self.ev).unwrap();
        self.ev.insert_canonical_claim(claim.canonical());
        let id = claim.id();
        self.claims.insert(id, claim);
        id
    }

    fn leaf(
        &mut self,
        cut: EvidenceCutId,
        source: ContentHash,
        used: ReadSetRef,
    ) -> frr_claim::SourceLeafRequest<i64> {
        self.ev
            .insert_producer_proof(ProducerAccessProof::bound(used, Taint::default(), h(33)));
        let mut req = base_leaf_request(cut, used, used, SourceArtifactRef::from_digest(source));
        let (head, instant) = self.ev.cut_anchor_time(cut).unwrap();
        req.clocks = ClockStamp::new(
            Validity::Unknown,
            RecordStamp::new_checked(instant, head),
            None,
            None,
        );
        req
    }

    pub fn predict(
        &mut self,
        item: RosterItem,
        cut: EvidenceCutId,
        source: ContentHash,
        value: ClaimValue<i64>,
    ) -> ForecastRequest {
        let dependencies = self.ev.resolved_cut(cut).unwrap().eligible();
        let mut req = self.leaf(cut, source, dependencies);
        let target = item.terms.target;
        req.scope = ScopeKey::new(
            target.estimand,
            target.support,
            vintage(0),
            RoleBinding::NotEvidenceForFitOrScore,
        );
        req.value = value;
        req.class = EvidenceClass::Estimated;
        ForecastRequest {
            slot: item.slot(),
            terms: item.terms,
            claim: self.add_claim(req),
            artifact: ContentHash::hash(MODEL),
            dependencies,
            role_plan: item.role_plan,
            input_cutoff: cut,
        }
    }

    fn publish(
        &mut self,
        cut: EvidenceCutId,
        time: i64,
        value: i64,
        supersedes: Option<ClaimId>,
        estimand: EstimandRef,
    ) -> (ClaimId, Release) {
        let n = if supersedes.is_some() { 2 } else { 1 };
        let source = h(100 + n);
        let inputs = members(&mut self.ev, [source].into());
        let mut req = self.leaf(cut, source, inputs);
        let published = Bounds::new(Bound::Closed(at(time)), Bound::Closed(at(time))).unwrap();
        req.clocks = ClockStamp::new(
            Validity::Unknown,
            req.clocks.record(),
            Some(ReleaseStamp {
                released: Some(published),
                retrieval: Some(SourceArtifactRef::from_digest(source)),
                witness: None,
            }),
            None,
        );
        req.scope = ScopeKey::new(
            estimand,
            self.target.support,
            vintage(n),
            RoleBinding::Assigned {
                role: EvidenceRole::Monitor,
                plan: roles(),
                slice: SourceSliceRef::from_digest(h(25)),
            },
        );
        req.class = EvidenceClass::Reported;
        req.value = ClaimValue::Exact(value);
        req.supersedes = supersedes;
        let id = self.add_claim(req);
        let digest = h(120 + n);
        self.ev.insert_source_release(digest, inputs);
        (
            id,
            Release {
                vintage: vintage(n),
                publisher: h(21),
                segment: self.target.series_segment,
                digest,
                content: ReleaseContent::Observation(id),
                published,
                covered: 7,
                received: at(time + 1),
                delivery: Delivery::Publisher,
            },
        )
    }
}

impl Scenario {
    pub fn new() -> Self {
        Self::build(false)
    }

    pub fn build(wrong_definition: bool) -> Self {
        use DependencyKind::*;
        let week: Week = toml::from_str(include_str!(
            "../../../../fixtures/gauge/forecast/ep724_week.toml"
        ))
        .unwrap();
        let mut ev = FixtureEvidence::new();
        let (_, _, _, _, prior_week) = MemoryEvidenceReader::standard();
        let source = prior_week.digest();
        let issued = materialize(
            &mut ev,
            anchor(50),
            week.origin,
            &[
                (source, SourceBytes),
                (h(41), Crosswalk),
                (ContentHash::hash(MODEL), FittedParameter),
                (h(42), LearnedFeature),
            ],
        );
        let cut = materialize(
            &mut ev,
            anchor(51),
            week.close,
            &[
                (h(101), SourceBytes),
                (h(141), SourceBytes),
                (h(142), Crosswalk),
            ],
        );
        let period = [week.start.to_be_bytes(), week.end.to_be_bytes()].concat();
        let target = ForecastTarget {
            estimand: EstimandRef::from_digest(h(10)),
            support: Support::new(
                SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(11)))),
                PeriodRef::from_digest(ContentHash::hash(&period)),
                PopulationRef::from_digest(h(13)),
            ),
            series_segment: SeriesSegmentRef::from_digest(h(14)),
        };
        let primary = Acquisition {
            anchor: anchor(51),
            cut,
            ledger: LedgerPositionRef::from_digest(h(51)),
            publisher_order: vec![vintage(1)],
            mirrors: BTreeMap::new(),
            releases: vec![],
            retired: false,
        };
        let median = ScoreRule::Quantity(QuantityRule::MedianAbsoluteError);
        let mut service = Service {
            ev,
            primary,
            target,
            revised: None,
            claims: BTreeMap::new(),
            contracts: BTreeMap::new(),
            rules: BTreeMap::from([
                (median.plan_ref(), median.clone()),
                (ScoreRule::Crps.plan_ref(), ScoreRule::Crps),
            ]),
            laws: BTreeMap::new(),
        };
        let definition = if wrong_definition {
            EstimandRef::from_digest(h(15))
        } else {
            target.estimand
        };
        let (outcome, first) =
            service.publish(cut, week.published, week.observed, None, definition);
        let mirror = h(141);
        let lineage = members(&mut service.ev, [mirror, h(101)].into());
        service.primary.mirrors.insert(
            mirror,
            MirrorProof {
                release: first.digest,
                equivalence: h(142),
                lineage,
            },
        );
        // The mirror arrives first. Transport latency cannot choose the
        // canonical copy of an observation for the primary score.
        service.primary.releases.extend([
            first,
            Release {
                delivery: Delivery::Mirror(mirror),
                received: at(week.published),
                ..first
            },
        ]);

        let primary = ResolutionContract {
            service: service.service(),
            publisher: h(21),
            unit: UnitRef::from_digest(h(60)),
            basis: Additivity::Extensive {
                measure: MeasureRef::from_digest(h(61)),
            },
            monitor_plan: roles(),
            monitor_slice: SourceSliceRef::from_digest(h(25)),
            period_end: at(week.end),
            deadline: at(week.close),
            expected: 7,
            minimum: 7,
            vintage: VintageRule::FirstEligible,
            track: TrackKind::Primary,
            observation: OutcomeSpace::Quantity,
            crosswalk: None,
            rescore: Some(RescorePlan {
                vintage: vintage(2),
                track: h(96),
                deadline: at(week.rescore),
            }),
        };
        let alternate = ResolutionContract {
            track: TrackKind::Fallback,
            ..primary.clone()
        };
        let diagnostic = ResolutionContract {
            track: TrackKind::Diagnostic {
                cutoff: at(week.start + 60_000),
            },
            vintage: VintageRule::ArrivalOrder,
            ..primary.clone()
        };
        let base = RosterItem {
            campaign: h(30),
            arm: h(31),
            track: h(32),
            origin: at(week.origin),
            period_start: at(week.start),
            role_plan: roles(),
            terms: ForecastTerms {
                target,
                horizon: HorizonRef::from_digest(h(33)),
                author: ArtifactOrPrincipalRef::from_digest(h(34)),
                family: ForecastFamilyRef::from_digest(h(35)),
                baseline: None,
                resolution: primary.contract_ref(),
                score: median.plan_ref(),
                monitoring: MonitorPlanRef::from_digest(h(36)),
            },
        };
        let main = RosterItem {
            arm: h(37),
            terms: ForecastTerms {
                baseline: Some(base.slot()),
                ..base.terms
            },
            ..base
        };
        let backup = RosterItem {
            track: h(38),
            terms: ForecastTerms {
                resolution: alternate.contract_ref(),
                ..base.terms
            },
            ..base
        };
        let late = RosterItem {
            track: h(39),
            terms: ForecastTerms {
                resolution: diagnostic.contract_ref(),
                ..base.terms
            },
            ..base
        };
        let normal = RosterItem {
            arm: h(43),
            terms: ForecastTerms {
                score: ScoreRule::Crps.plan_ref(),
                ..base.terms
            },
            ..base
        };
        for contract in [primary, alternate, diagnostic] {
            service.contracts.insert(contract.contract_ref(), contract);
        }
        let mut forecast = |item, y| service.predict(item, issued, source, ClaimValue::Exact(y));
        let candidate = forecast(main, week.candidate);
        let comparator = forecast(base, week.comparator);
        let competing = forecast(main, week.competing);
        let fallback = forecast(backup, week.fallback);
        let diagnostic = forecast(late, week.comparator);
        let law = IssuedForm::Normal {
            mean: week.candidate,
            sigma: 2,
        };
        let digest = ContentHash::hash(&law.law_bytes().unwrap());
        let distribution = service.predict(
            normal,
            issued,
            source,
            ClaimValue::Distribution(DistributionRef::from_digest(digest)),
        );
        service.laws.insert(normal.slot(), law);

        Self {
            week,
            service,
            roster: vec![main, base, backup, late, normal],
            candidate,
            comparator,
            competing,
            fallback,
            diagnostic,
            distribution,
            outcome,
        }
    }

    /// Append separate snapshots. Neither a cut nor a roster entry already
    /// used in the original report is replaced.
    pub fn append_later(&mut self) -> (ClaimId, ClaimId, ForecastRequest) {
        use DependencyKind::*;
        let w = self.week;
        let s = &mut self.service;
        let cut = materialize(&mut s.ev, anchor(52), w.rescore, &[(h(102), SourceBytes)]);
        let (corrected, release) = s.publish(
            cut,
            w.correction,
            w.corrected,
            Some(self.outcome),
            s.target.estimand,
        );
        s.revised = Some(Acquisition {
            anchor: anchor(52),
            cut,
            ledger: LedgerPositionRef::from_digest(h(52)),
            publisher_order: vec![vintage(2)],
            mirrors: BTreeMap::new(),
            releases: vec![release],
            retired: false,
        });

        let old = self.candidate;
        let source = s.claims[&old.claim].provenance().sources()[0];
        let mut copy = s.leaf(old.input_cutoff, source.digest(), old.dependencies);
        copy.scope = *s.claims[&old.claim].scope();
        copy.class = EvidenceClass::Estimated;
        copy.value = ClaimValue::Exact(w.candidate);
        copy.clocks = ClockStamp::new(
            Validity::Unknown,
            RecordStamp::new_checked(at(w.rescore), anchor(52)),
            None,
            None,
        );
        let restamped = s.add_claim(copy);

        // A subsequent weekly issue uses the new yard identity, the corrected
        // data and its own period. Its forecast is independently admissible.
        let next_cut = materialize(
            &mut s.ev,
            anchor(53),
            w.next_origin,
            &[
                (h(102), SourceBytes),
                (h(44), Crosswalk),
                (ContentHash::hash(MODEL), FittedParameter),
            ],
        );
        let shift = 21 * 86_400_000;
        let mut contract = s.contracts[&old.terms.resolution].clone();
        contract.period_end = at(w.end + shift);
        contract.deadline = at(w.close + shift);
        contract.rescore = None;
        let mut next = self.roster[0];
        next.origin = at(w.next_origin);
        next.period_start = at(w.start + shift);
        next.terms.resolution = contract.contract_ref();
        next.terms.baseline = None;
        next.terms.target.support = Support::new(
            SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(45)))),
            PeriodRef::from_digest(ContentHash::hash(
                &[
                    (w.start + shift).to_be_bytes(),
                    (w.end + shift).to_be_bytes(),
                ]
                .concat(),
            )),
            s.target.support.population(),
        );
        s.contracts.insert(next.terms.resolution, contract);
        self.roster.push(next);
        let later = s.predict(next, next_cut, h(102), ClaimValue::Exact(w.corrected));
        (corrected, restamped, later)
    }

    pub fn inputs(&self, r: ForecastRequest) -> ForecastInputs<'_, i64> {
        ForecastInputs {
            claim: &self.service.claims[&r.claim],
            artifact: MODEL,
            law: self.service.laws.get(&r.slot),
            rule: &self.service.rules[&r.terms.score],
            evidence: &self.service.ev,
        }
    }

    pub fn ledger(&self, times: impl IntoIterator<Item = i64>) -> Ledger {
        self.open(80, self.week.start - 100, Script::sim(times), None)
    }

    pub fn open(&self, cell: u8, known: i64, clock: Script, fault: Option<Injection>) -> Ledger {
        let mut slots = MemorySlots::new(CellId::from_digest(h(cell)), at(known))
            .with_resolution(self.service.clone());
        slots.inject = fault;
        self.reopen(slots, clock)
    }

    pub fn reopen(&self, slots: MemorySlots<Service>, clock: Script) -> Ledger {
        ForecastLedger::new(self.roster.clone(), slots, clock.profile(), clock)
    }
}

pub enum Sample {
    Sim(VecDeque<i64>),
    Host { before: i64, sync: SyncEvidence },
    External { time: i64, committed: bool },
}

pub struct Script {
    pub sample: Sample,
    pub borrowed: Option<CommitAnchor>,
    pub calls: Vec<(CommitAnchor, UtcMillis)>,
}

fn authority() -> TimestampAuthorityRef {
    TimestampAuthorityRef::from_digest(h(77))
}

impl Script {
    pub fn new(sample: Sample) -> Self {
        Self {
            sample,
            borrowed: None,
            calls: vec![],
        }
    }

    pub fn sim(times: impl IntoIterator<Item = i64>) -> Self {
        Self::new(Sample::Sim(times.into_iter().collect()))
    }

    pub fn profile(&self) -> ClockWitness {
        let id = match self.sample {
            Sample::Sim(_) => "sim-sealed-v1",
            Sample::Host { .. } => "local-host-profile-v1",
            Sample::External { .. } => {
                return ClockWitness::new(
                    "fixture-tsa".parse().unwrap(),
                    ClockSource::ExternalTimestamp {
                        authority: authority(),
                    },
                    TimeScale::Utc,
                    ConversionPolicy::RefuseLeapLabels,
                    0,
                    0,
                )
                .unwrap();
            }
        };
        ClockWitnessRegistry::embedded()
            .unwrap()
            .get(&id.parse().unwrap())
            .unwrap()
            .clone()
    }
}

impl ClockWitnessPort for Script {
    fn read_after_durable(
        &mut self,
        anchor: CommitAnchor,
        ack: UtcMillis,
    ) -> Result<(CommitAnchor, ClockEvidence), ScaleFault> {
        self.calls.push((anchor, ack));
        let evidence = match &mut self.sample {
            Sample::Sim(times) => {
                let ms = times
                    .pop_front()
                    .expect("unexpected clock read, possibly on retry");
                assert!(
                    at(ms) >= ack,
                    "scripted sample predates its durable acknowledgement"
                );
                ClockEvidence::SimulatedEpoch {
                    tick: Tick::new(ms - EPOCH),
                }
            }
            Sample::Host { before, sync } => ClockEvidence::HostRealtime(HostRealtimeSample {
                before: at(*before),
                after: Some(ack),
                sync_evidence: *sync,
            }),
            Sample::External { time, committed } => {
                ClockEvidence::ExternalTimestamp(ExternalTimestampToken {
                    authority: authority(),
                    covered_root: anchor.head(),
                    root_committed: *committed,
                    token_time: at(*time),
                    token_evidence: TokenEvidence::WithinBound {
                        measured_bound_ms: 0,
                        token_digest: h(87),
                    },
                })
            }
        };
        Ok((self.borrowed.unwrap_or(anchor), evidence))
    }
}
