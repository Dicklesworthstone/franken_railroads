//! PO-YC-5. Synthetic EP 724 weeks. The forecast is a seasonal-naive
//! median: use the previous year's corresponding week, as actually delivered.
use crate::{
    common::{base_leaf_request, h},
    desk::{View, cursor, members, register},
};
use frr_claim::{
    cut::{DatumVisibility, VisibilityBasisView},
    forecast::*,
    nl::{NlRule, SliceUse, code_of, seasonal_naive},
    scope::*,
    score::{QuantityRule, ScoreRule},
    *,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, CellId, EvidenceCutId},
    lane::{LicenceLane, Taint},
    time::{SourceArtifactRef, Tick, UtcMillis, witness::*},
};

const EPOCH: i64 = 1_767_225_600_000;
const WEEK: i64 = 604_800_000;

#[derive(serde::Deserialize)]
struct Week {
    origin: i64,
    start: i64,
    next_origin: i64,
    comparator: i64,
    corrected: i64,
}

struct Clock;
impl ClockWitnessPort for Clock {
    fn read_after_durable(
        &mut self,
        anchor: CommitAnchor,
        ack: UtcMillis,
    ) -> Result<(CommitAnchor, ClockEvidence), ScaleFault> {
        Ok((
            anchor,
            ClockEvidence::SimulatedEpoch {
                tick: Tick::new(ack.get() - EPOCH),
            },
        ))
    }
}

fn key(label: &str, ms: i64) -> ContentHash {
    ContentHash::hash(format!("EP724/dwell/{label}/{ms}").as_bytes())
}
fn plan() -> RolePlanRef {
    RolePlanRef::from_digest(h(83))
}
fn period(ms: i64) -> PeriodRef {
    PeriodRef::from_digest(key("week", ms))
}
fn support(ms: i64) -> Support {
    Support::new(
        SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(17)))),
        period(ms),
        PopulationRef::from_digest(h(19)),
    )
}

struct Season {
    ev: FixtureEvidence,
    prior: Claim<i64>,
    target: SliceUse,
    request: ClaimUse,
    relation: VisibilityRelationRef,
    origin: i64,
    start: i64,
}

impl Season {
    fn visible(origin: i64, start: i64, quantity: i64, extra: Option<DependencyKind>) -> Self {
        let mut ev = FixtureEvidence::new();
        let source = key("observed", start - 52 * WEEK);
        let target = SliceUse {
            slice: key("monitor", start),
            lineage: [key("observed", start)].into(),
        };
        let mut inputs = vec![(source, DependencyKind::SourceBytes)];
        if let Some(kind) = extra {
            inputs.push((key("alias", start), kind));
            inputs.push((
                *target.lineage.first().unwrap(),
                DependencyKind::SourceBytes,
            ));
        }
        let (cut, read, view, relation) = materialize(&mut ev, origin, &inputs);
        let mut req = base_leaf_request(cut, read, read, SourceArtifactRef::from_digest(source));
        req.scope = ScopeKey::new(
            req.scope.estimand(),
            support(start - 52 * WEEK),
            VintageRef::from_digest(source),
            RoleBinding::Assigned {
                role: EvidenceRole::Calibrate,
                plan: plan(),
                slice: SourceSliceRef::from_digest(key("fit", start)),
            },
        );
        req.value = ClaimValue::Exact(quantity);
        req.class = EvidenceClass::Reported;
        req.clocks = stamp(origin, view.head);
        req.decision_facing = true;
        req.uncertainty = vec![UuTerm::flip_margin(FlipWitnessRef::from_digest(h(84)))];
        ev.insert_estimand(req.scope.estimand(), About::Record);
        let prior = Claim::source_leaf(req, &ev).unwrap();
        register(&mut ev, &prior, None);
        let request = UseService::build_current_use(
            cut,
            view.desk,
            view.purpose,
            *prior.scope(),
            LicenceLane::Open,
            view.bind(&mut ev),
            UtcMillis::new(origin),
        );
        Self {
            ev,
            prior,
            target,
            request,
            relation,
            origin,
            start,
        }
    }

    fn predict(&self) -> Result<i64, u16> {
        seasonal_naive(&self.prior, &self.request, &self.target, &self.ev).map_err(|e| e.code.raw())
    }

    fn enrollment(&self) -> RosterItem {
        RosterItem {
            campaign: h(11),
            arm: h(12),
            track: h(13),
            origin: UtcMillis::new(self.origin + 1),
            period_start: UtcMillis::new(self.start),
            terms: ForecastTerms {
                target: ForecastTarget {
                    estimand: self.prior.scope().estimand(),
                    support: support(self.start),
                    series_segment: SeriesSegmentRef::from_digest(h(14)),
                },
                horizon: HorizonRef::from_digest(h(21)),
                author: ArtifactOrPrincipalRef::from_digest(h(22)),
                family: ForecastFamilyRef::from_digest(h(23)),
                baseline: None,
                resolution: ResolutionContractRef::from_digest(h(24)),
                score: rule().plan_ref(),
                monitoring: MonitorPlanRef::from_digest(h(25)),
            },
            role_plan: plan(),
        }
    }

    fn issue(&self, ledger: &mut ForecastLedger<MemorySlots, Clock>) -> ForecastRegistration {
        let point = self.predict().unwrap();
        let mut ev = self.ev.clone();
        let item = self.enrollment();
        let artifact = self.prior.canonical();
        let source = self.prior.provenance().sources()[0];
        let dependencies = [
            (source.digest(), DependencyKind::SourceBytes),
            (self.prior.id().digest(), DependencyKind::FittedParameter),
        ];
        let (cut, read, view, _) = materialize(&mut ev, item.origin.get(), &dependencies);
        let mut req =
            crate::graph::Graph::request_at(&[&self.prior], ClaimValue::Exact(point), cut, read);
        req.provenance = Provenance::new(
            vec![self.prior.id()],
            vec![source],
            Some(RecipeRef::from_digest(h(69))),
            cut,
            read,
            read,
            vec![],
        );
        req.clocks = stamp(item.origin.get(), view.head);
        req.scope = ScopeKey::new(
            item.terms.target.estimand,
            item.terms.target.support,
            VintageRef::from_digest(h(33)),
            RoleBinding::NotEvidenceForFitOrScore,
        );
        assert_eq!(
            self.prior.scope().support().space(),
            req.scope.support().space()
        );
        ev.set_admitted_supports(true);
        let claim = Claim::derive(req, &[&self.prior], &ev).unwrap();
        register(&mut ev, &claim, None);
        let r = ForecastRequest {
            slot: item.slot(),
            terms: item.terms,
            claim: claim.id(),
            artifact: ContentHash::hash(artifact.body()),
            dependencies: read,
            role_plan: plan(),
            input_cutoff: cut,
        };
        let rule = rule();
        let inputs = ForecastInputs {
            claim: &claim,
            artifact: artifact.body(),
            law: None,
            rule: &rule,
            evidence: &ev,
        };
        let id = ledger.admit(r, &inputs).unwrap();
        assert_eq!(ledger.eligibility(id), Eligibility::Eligible);
        ledger.issued(id, &claim, None, &rule).unwrap();
        ledger.registration(id.slot).unwrap().clone()
    }
}

fn rule() -> ScoreRule {
    ScoreRule::Quantity(QuantityRule::MedianAbsoluteError)
}

fn stamp(ms: i64, head: AnchorRef) -> ClockStamp {
    ClockStamp::new(
        Validity::Unknown,
        RecordStamp::new_checked(UtcMillis::new(ms), head),
        None,
        None,
    )
}

fn materialize(
    ev: &mut FixtureEvidence,
    origin: i64,
    inputs: &[(ContentHash, DependencyKind)],
) -> (EvidenceCutId, ReadSetRef, View, VisibilityRelationRef) {
    let now = UtcMillis::new(origin);
    let delivery = cursor(1, 4);
    let visibility = VisibilityRelationRef::from_digest(key("desk", origin));
    let view = View {
        purpose: UsePurpose::DecisionInput,
        cursor: Some(delivery),
        head: AnchorRef::from_digest(key("anchor", origin)),
        ..View::standard()
    };
    ev.insert_anchor(view.head, now);
    let at = AsOf::new(
        view.head,
        now,
        InformationCut::Actor {
            principal: view.desk,
            visibility,
            delivery: Some(delivery),
        },
        None,
    );
    ev.insert_actor_basis(
        view.desk,
        visibility,
        VisibilityBasisView::Cursor {
            witnessed: delivery,
            tick: Tick::new(40),
        },
    );
    let ids: Vec<_> = inputs.iter().map(|&(id, _)| id).collect();
    for &datum in &ids {
        ev.insert_delivery(
            visibility,
            DatumVisibility {
                datum,
                published: Tick::new(10),
                deliveries: vec![(delivery, Tick::new(30))],
                dated: vec![],
            },
        );
    }
    let read = members(ev, &ids);
    ev.insert_producer_proof(ProducerAccessProof::bound(read, Taint::default(), h(33)));
    ev.insert_actor_inputs(
        &at,
        LicenceLane::Open,
        Some(plan()),
        CutInputManifest {
            materialized_anchor: view.head,
            eligible: read,
            dependencies: inputs
                .iter()
                .map(|&(digest, kind)| CutDependency {
                    digest,
                    kind,
                    committed_at: now,
                    committed_anchor: view.head,
                    release_bounds: None,
                })
                .collect(),
        },
    );
    let (resolved, id) = resolve(&at, LicenceLane::Open, Some(plan()), ev).unwrap();
    ev.insert_resolved_cut(id, resolved, ids.into_iter().collect(), now);
    (id, read, view, visibility)
}

#[test]
fn seasonal_naive_at_original_delivery() {
    let week: Week = toml::from_str(include_str!(
        "../../../../fixtures/gauge/forecast/ep724_week.toml"
    ))
    .unwrap();
    let old = Season::visible(week.origin, week.start, week.comparator, None);
    assert_eq!(old.predict(), Ok(week.comparator));
    for alias in [
        DependencyKind::SourceBytes,
        DependencyKind::FittedParameter,
        DependencyKind::HumanCorrection,
    ] {
        let leak = Season::visible(week.origin, week.start, week.comparator, Some(alias));
        let denied = leak.predict().unwrap_err();
        assert_eq!(Some(denied), code_of(NlRule::Nl15));
        eprintln!("{alias:?} carries the target through a different slice, RC-{denied}");
    }

    // Hold publication, cut ID and role fixed. Change the actual delivery
    // tick or revision, including a delivery to the wrong desk.
    for delivery in [
        (cursor(1, 4), Tick::new(41)),
        (cursor(1, 5), Tick::new(30)),
        (cursor(2, 4), Tick::new(30)),
    ] {
        let mut late = Season::visible(week.origin, week.start, week.comparator, None);
        let datum = late.prior.provenance().sources()[0].digest();
        late.ev.insert_delivery(
            late.relation,
            DatumVisibility {
                datum,
                published: Tick::new(10),
                deliveries: vec![delivery],
                dated: vec![],
            },
        );
        assert_eq!(late.predict(), Err(250), "{delivery:?}");
        eprintln!("published at tick 10, unavailable at tick 40 and revision 4: {delivery:?}");
    }

    let later = Season::visible(
        week.next_origin,
        week.start + 3 * WEEK,
        week.corrected,
        None,
    );
    let profile = ClockWitnessRegistry::embedded()
        .unwrap()
        .get(&"sim-sealed-v1".parse().unwrap())
        .unwrap()
        .clone();
    let slots = MemorySlots::new(CellId::from_digest(h(43)), UtcMillis::new(week.origin + 2));
    let roster = [old.enrollment(), later.enrollment()];
    let mut ledger = ForecastLedger::new(roster, slots, profile.clone(), Clock);
    let original = old.issue(&mut ledger);
    let (mut slots, _) = ledger.into_parts();
    let next = UtcMillis::new(week.next_origin + 2);
    assert!(slots.advance_time(next));
    assert!(!slots.advance_time(UtcMillis::new(week.origin)));
    let mut ledger = ForecastLedger::new(roster, slots, profile.clone(), Clock);
    let after = later.issue(&mut ledger);
    assert_eq!(after.committed_at.first_known_at(), next);
    assert_eq!(
        original.committed_at.first_known_at(),
        UtcMillis::new(week.origin + 2)
    );
    assert_ne!(original.record.prediction(), after.record.prediction());
    let (slots, _) = ledger.into_parts();
    let mut reopened = ForecastLedger::new(roster, slots, profile.clone(), Clock);
    assert_eq!(old.issue(&mut reopened), original);
    // An empty ledger forces full input validation and a fresh commitment,
    // independently of the exact-retry fast path.
    let fresh = MemorySlots::new(CellId::from_digest(h(43)), UtcMillis::new(week.origin + 2));
    let mut replay = ForecastLedger::new(roster, fresh, profile, Clock);
    assert_eq!(old.issue(&mut replay), original);
    eprintln!(
        "earlier forecast {} reproduced after refit {}",
        original.record.root(),
        after.record.root()
    );
}
