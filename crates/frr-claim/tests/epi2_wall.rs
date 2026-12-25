//! PO-EPI-2. Every observation comes from the desk's delivery relation.
mod common;
mod epi;
use common::{base_leaf_request, default_clocks, default_scope, h};
use frr_claim::{
    cut::{DatumVisibility, VisibilityBasisView},
    recipient, *,
};
use frr_core::{
    ContentHash,
    ids::{
        AnchorRef, BeliefRev, CompanyId, DeskId, DistrictId, EvidenceCutId, FieldPath, PrincipalId,
        PrincipalKind, PrincipalRef, SchemaId, WorldGeneration, WorldId,
    },
    key::DpKey,
    lane::{LicenceLane, Taint},
    refusal::{Anchor, ProposalPatch, Refusal, Repair, RepairRef},
    time::*,
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Wall {
    published: i64,
    tick: i64,
    ordered: [u64; 2],
    bilateral: [u64; 2],
    cutoff: i64,
    dated_offsets: [i64; 2],
    desks: [u32; 2],
    internal_heads: [u8; 2],
    hidden_orders: [i64; 2],
    delivered_orders: i64,
}

fn wall() -> Wall {
    epi::input("wall.toml")
}
fn relation() -> VisibilityRelationRef {
    VisibilityRelationRef::from_digest(h(90))
}
fn stamp(t: i64) -> UtcMillis {
    UtcMillis::new(t)
}
fn desk(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Llm,
        registry_head: h(6),
    }
}
fn cursor(id: u32, n: u64) -> DeliveryCursor {
    DeliveryCursor {
        principal: desk(id),
        generation: None,
        revision: BeliefRev(n),
    }
}
fn position(at: DeliveryCursor, t: i64) -> VisibilityBasisView {
    VisibilityBasisView::Cursor {
        witnessed: at,
        tick: Tick::new(t),
    }
}
fn ineligible<T>(r: Result<T, ClaimRefusal>) {
    let Err(fault) = r else {
        panic!("read with no eligible delivery")
    };
    eprintln!("denied before reading: {fault:?}");
    assert_eq!(fault.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    let row = claim::lookup_row_by_name(ROW_INFORMATION_CUT_INELIGIBLE).unwrap();
    assert_eq!(fault.code(), Some(row.code));
    assert_eq!(
        Some(i64::from(row.code.raw())),
        epi::expected()["ineligible_cut"].as_integer()
    );
}

impl Wall {
    fn anchor(&self) -> AnchorRef {
        AnchorRef::from_digest(h(self.internal_heads[0]))
    }
    fn query(&self, id: u32, delivery: Option<DeliveryCursor>) -> AsOf {
        AsOf::new(
            self.anchor(),
            stamp(self.cutoff),
            InformationCut::Actor {
                principal: desk(id),
                visibility: relation(),
                delivery,
            },
            None,
        )
    }
    fn row(&self, datum: ContentHash, recipients: &[DeliveryCursor]) -> DatumVisibility {
        DatumVisibility {
            datum,
            published: Tick::new(self.published),
            deliveries: recipients
                .iter()
                .map(|r| (*r, Tick::new(self.tick)))
                .collect(),
            dated: vec![],
        }
    }
    fn dep(&self, digest: ContentHash) -> CutDependency {
        CutDependency {
            digest,
            committed_anchor: self.anchor(),
            committed_at: stamp(self.cutoff - 7_200_000),
            kind: DependencyKind::SourceBytes,
            release_bounds: None,
        }
    }
    // Materialize an explicit read set, including the empty case. No call here
    // populates the basis or delivery table from the offered position.
    fn install(
        &self,
        ev: &mut FixtureEvidence,
        q: &AsOf,
        members: &[ContentHash],
        deps: &[ContentHash],
    ) -> ReadSetRef {
        let bytes: Vec<_> = members
            .iter()
            .flat_map(|m| m.as_bytes().iter().copied())
            .collect();
        let eligible = ReadSetRef::from_digest(ContentHash::hash(&bytes));
        ev.insert_anchor(self.anchor(), stamp(self.cutoff));
        ev.insert_read_set(eligible, members.iter().copied().collect());
        let manifest = CutInputManifest {
            materialized_anchor: self.anchor(),
            eligible,
            dependencies: deps.iter().map(|d| self.dep(*d)).collect(),
        };
        if matches!(q.information(), InformationCut::Actor { .. }) {
            ev.insert_actor_inputs(q, LicenceLane::Open, None, manifest);
        } else {
            ev.insert_cut_manifest(q.anchor(), q.cutoff(), LicenceLane::Open, None, manifest);
        }
        eligible
    }
    fn read(
        &self,
        ev: &mut FixtureEvidence,
        q: &AsOf,
        digest: ContentHash,
    ) -> Result<EvidenceCutId, ClaimRefusal> {
        let set = self.install(ev, q, &[digest], &[digest]);
        let (cut, id) = resolve(q, LicenceLane::Open, None, ev)?;
        assert_eq!(
            ev.read_set_members(cut.eligible()).unwrap(),
            [digest].into()
        );
        assert_eq!(cut.eligible(), set);
        ev.insert_resolved_cut(id, cut, [digest].into(), stamp(self.cutoff));
        Ok(id)
    }
}

#[test]
fn epi2_same_tick_order() {
    let d = wall();
    let a = d.desks[0];
    let [first, second] = d.ordered.map(|n| cursor(a, n));
    let mut ev = FixtureEvidence::new();
    ev.insert_actor_basis(desk(a), relation(), position(second, d.tick));
    ev.insert_delivery(relation(), d.row(h(41), &[first]));
    ev.insert_delivery(relation(), d.row(h(42), &[second]));
    let q = d.query(a, Some(first));
    let early = d.read(&mut ev, &q, h(41)).unwrap();
    ineligible(d.read(&mut ev, &q, h(42)));
    // A later datum cannot evade MF-2 by appearing only on one side.
    for (used, dep) in [(41, 42), (42, 41)] {
        d.install(&mut ev, &q, &[h(used)], &[h(dep)]);
        ineligible(resolve(&q, LicenceLane::Open, None, &ev));
    }
    let late = d.read(&mut ev, &d.query(a, Some(second)), h(42)).unwrap();
    assert_ne!(late, early);
    eprintln!("same tick {} ordered by revisions {:?}", d.tick, d.ordered);
}

#[test]
fn epi2_bilateral_two_positions() {
    let d = wall();
    let [x, y] = d.desks;
    let [a, b] = d.bilateral;
    let mut ev = FixtureEvidence::new();
    let report = h(38);
    ev.insert_delivery(relation(), d.row(report, &[cursor(x, a), cursor(y, b)]));
    for (id, n) in [(x, a), (y, b)] {
        let right = cursor(id, n);
        ev.insert_actor_basis(desk(id), relation(), position(right, d.tick));
        ineligible(d.read(&mut ev, &d.query(id, Some(cursor(id, n - 1))), report));
        d.read(&mut ev, &d.query(id, Some(right)), report).unwrap();
    }
    eprintln!("one report, independently served at {a} and {b}");
}

#[test]
fn epi2_dated_cut_desks_a_b() {
    let d = wall();
    let mut ev = FixtureEvidence::new();
    let (before, correction) = (h(8), h(9));
    let mut old = d.row(before, &[]);
    let mut update = d.row(correction, &[]);
    for (id, offset) in d.desks.into_iter().zip(d.dated_offsets) {
        old.dated.push((desk(id), stamp(d.cutoff - 7_200_000)));
        update.dated.push((desk(id), stamp(d.cutoff + offset)));
        ev.insert_actor_basis(
            desk(id),
            relation(),
            VisibilityBasisView::Dated(vec![
                (before, stamp(d.cutoff - 7_200_000)),
                (correction, stamp(d.cutoff + offset)),
            ]),
        );
    }
    ev.insert_delivery(relation(), old);
    ev.insert_delivery(relation(), update.clone());
    let twin = AsOf::new(
        d.anchor(),
        stamp(d.cutoff),
        InformationCut::TwinRecord,
        None,
    );
    d.read(&mut ev, &twin, correction).unwrap();
    let [a, b] = d.desks.map(|id| d.query(id, None));
    let expected = epi::expected();
    let corrected = d.read(&mut ev, &a, correction);
    let delayed = d.read(&mut ev, &b, correction);
    for (i, ok) in [corrected.is_ok(), delayed.is_ok()].into_iter().enumerate() {
        assert_eq!(Some(ok), expected["admitted_before_cutoff"][i].as_bool());
    }
    ineligible(delayed);
    let first = corrected.unwrap();
    let second = d.read(&mut ev, &b, before).unwrap();
    assert_eq!(ev.resolved_cut_eligible(first), Some([correction].into()));
    assert_eq!(ev.resolved_cut_eligible(second), Some([before].into()));
    for (q, id) in [(&a, first), (&b, second)] {
        assert_eq!(resolve(q, LicenceLane::Open, None, &ev).unwrap().1, id);
    }
    update.dated[1].1 = stamp(d.cutoff - 1);
    ev.insert_delivery(relation(), update);
    ineligible(d.read(&mut ev, &b, correction));
    eprintln!("correction in the twin and desk A, original only at desk B");
}

fn empty_query(
    d: &Wall,
    ev: &mut FixtureEvidence,
    q: &AsOf,
) -> Result<EvidenceCutId, ClaimRefusal> {
    d.install(ev, q, &[], &[]);
    resolve(q, LicenceLane::Open, None, ev).map(|(_, id)| id)
}
#[test]
fn epi2_no_basis_ineligible() {
    let d = wall();
    let a = d.desks[0];
    let mut ev = FixtureEvidence::new();
    for offered in [None, Some(cursor(a, 4))] {
        ineligible(empty_query(&d, &mut ev, &d.query(a, offered)));
    }
}
#[test]
fn epi2_cursor_with_dated_ineligible() {
    let d = wall();
    let a = d.desks[0];
    let mut ev = FixtureEvidence::new();
    ev.insert_actor_basis(desk(a), relation(), VisibilityBasisView::Dated(vec![]));
    ineligible(empty_query(&d, &mut ev, &d.query(a, Some(cursor(a, 4)))));
    empty_query(&d, &mut ev, &d.query(a, None)).unwrap();
    ev.insert_actor_basis(
        desk(a),
        relation(),
        VisibilityBasisView::Dated(vec![(h(1), stamp(1)), (h(1), stamp(2))]),
    );
    ineligible(empty_query(&d, &mut ev, &d.query(a, None)));
}
#[test]
fn epi2_foreign_cursor_ineligible() {
    let d = wall();
    let [a, b] = d.desks;
    let mut ev = FixtureEvidence::new();
    let here = DeliveryCursor {
        generation: Some(WorldGeneration(2)),
        ..cursor(a, 4)
    };
    ev.insert_actor_basis(desk(a), relation(), position(here, d.tick));
    for other in [
        DeliveryCursor {
            principal: desk(b),
            ..here
        },
        DeliveryCursor {
            generation: Some(WorldGeneration(3)),
            ..here
        },
    ] {
        ineligible(empty_query(&d, &mut ev, &d.query(a, Some(other))));
    }
    // Reusing a previously resolved cut cannot skip the principal check.
    let revision = d.ordered[0];
    let mut materialized = Desk::deliver(&d, d.delivered_orders, revision, Taint::default());
    let mut warm = UseService::new_cached();
    let claim = materialized.claim.id();
    warm.assess(claim, &materialized.at, &materialized.ev)
        .unwrap();
    for (i, delivery) in [
        cursor(b, revision),
        cursor(a, revision - 1),
        DeliveryCursor {
            generation: Some(WorldGeneration(2)),
            ..cursor(a, revision)
        },
    ]
    .into_iter()
    .enumerate()
    {
        let p = delivery.principal;
        let view = CurrentUseViewRef::from_digest(h(130 + u8::try_from(i).unwrap()));
        materialized.ev.insert_current_view(
            view,
            CurrentUseView::new(
                p,
                AccessScopeRef::from_digest(h(21)),
                UsePurpose::Render,
                Some(delivery),
                PermissionRevisionRef::from_digest(h(22)),
                d.anchor(),
                LedgerPositionRef::from_digest(h(24)),
            ),
        );
        materialized
            .ev
            .set_trusted_current_view(p, UsePurpose::Render, view);
        let request = UseService::build_current_use(
            materialized.at.cut(),
            p,
            UsePurpose::Render,
            *materialized.claim.scope(),
            LicenceLane::Open,
            view,
            stamp(d.cutoff + 100),
        );
        let denied = warm.assess(claim, &request, &materialized.ev).unwrap_err();
        assert_eq!(
            denied.code,
            claim::lookup_row_by_name(ROW_INFORMATION_CUT_INELIGIBLE)
                .unwrap()
                .code
        );
        assert_eq!(
            denied,
            UseService::new_uncached()
                .assess(claim, &request, &materialized.ev)
                .unwrap_err()
        );
        assert!(recipient::project(&materialized.claim, &request, &materialized.ev).is_err());
    }
}

fn empty_actor(d: &Wall, ev: &mut FixtureEvidence, id: u32, n: u64) -> EvidenceCutId {
    let at = cursor(id, n);
    ev.insert_actor_basis(desk(id), relation(), position(at, d.tick));
    empty_query(d, ev, &d.query(id, Some(at))).unwrap()
}
#[test]
fn epi2_cut_ids_twin_vs_actor() {
    let d = wall();
    let mut ev = FixtureEvidence::new();
    let twin = AsOf::new(
        d.anchor(),
        stamp(d.cutoff),
        InformationCut::TwinRecord,
        None,
    );
    let v = empty_query(&d, &mut ev, &twin).unwrap();
    assert_ne!(v, empty_actor(&d, &mut ev, d.desks[0], d.ordered[0]));
}
#[test]
fn epi2_cut_ids_two_positions() {
    let d = wall();
    let [x, y] = d.desks;
    let [a, b] = d.bilateral;
    let mut ev = FixtureEvidence::new();
    let first = empty_actor(&d, &mut ev, x, a);
    assert_ne!(first, empty_actor(&d, &mut ev, y, b));
    assert_ne!(first, empty_actor(&d, &mut ev, x, b));
    assert_ne!(first, empty_actor(&d, &mut ev, y, a));
    eprintln!("changing just principal or revision changes identity even for an empty read set");
}
#[test]
fn epi2_cut_ids_reresolve_stable() {
    let d = wall();
    let mut ev = FixtureEvidence::new();
    let a = d.desks[0];
    let n = d.ordered[0];
    let first = empty_actor(&d, &mut ev, a, n);
    ev.insert_anchor(
        AnchorRef::from_digest(h(d.internal_heads[1])),
        stamp(d.cutoff + 1),
    );
    assert_eq!(
        resolve(
            &d.query(a, Some(cursor(a, n))),
            LicenceLane::Open,
            None,
            &ev
        )
        .unwrap()
        .1,
        first
    );
}
#[test]
fn epi2_fallback_hour_refuses() {
    let zone = ZoneRulesId::new("Synthetic/Eastern").unwrap();
    let rules = ZoneRules::new(
        zone.clone(),
        stamp(1_790_000_000_000),
        stamp(1_800_000_000_000),
        -14_400,
        vec![ZoneTransition {
            at: stamp(1_793_512_800_000),
            seconds_east: -18_000,
        }],
    )
    .unwrap();
    let pinned = PinnedZoneRules::new(h(101), vec![rules]).unwrap();
    let cal = OperatingCalendar::new(
        zone.clone(),
        pinned.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::RequireOffset,
    );
    let label = LocalDateTime::new(
        CivilDate::new(2026, 11, 1).unwrap(),
        LocalTime::new(1, 30, 0, 0).unwrap(),
    );
    let read = |evidence| {
        CivilInstant::new(label, zone.clone(), pinned.revision(), evidence).resolve(&pinned, &cal)
    };
    assert_eq!(
        read(LocalTimeEvidence::None),
        Err(CalendarFault::AmbiguousLocalTime)
    );
    for (minutes_east, instant) in [(-240, 1_793_511_000_000), (-300, 1_793_514_600_000)] {
        assert_eq!(
            read(LocalTimeEvidence::StatedOffset { minutes_east }),
            Ok(stamp(instant))
        );
    }
    eprintln!("01:30 on the synthetic fall-back day has two distinct offsets");
}

struct Desk {
    ev: FixtureEvidence,
    claim: Claim<i64>,
    at: ClaimUse,
}

impl Desk {
    fn deliver(d: &Wall, orders: i64, revision: u64, access: Taint) -> Self {
        let mut ev = FixtureEvidence::new();
        let a = d.desks[0];
        let at = cursor(a, revision);
        let q = d.query(a, Some(at));
        ev.insert_actor_basis(desk(a), relation(), position(at, d.tick));
        let digest = ContentHash::hash(&orders.to_be_bytes());
        ev.insert_delivery(relation(), d.row(digest, &[at]));
        let cut = d.read(&mut ev, &q, digest).unwrap();
        let used = ev.resolved_cut(cut).unwrap().eligible();
        let producer = ReadSetRef::from_digest(h(32));
        ev.insert_read_set(producer, [digest].into());
        ev.insert_producer_proof(ProducerAccessProof::bound(producer, access, h(34)));
        let mut req =
            base_leaf_request(cut, used, producer, SourceArtifactRef::from_digest(digest));
        ev.insert_estimand(req.scope.estimand(), About::Record);
        req.clocks = default_clocks(d.cutoff, d.internal_heads[0]);
        req.value = ClaimValue::Exact(orders);
        let claim = Claim::source_leaf(req, &ev).unwrap();
        ev.insert_claim(
            claim.to_canonical(),
            ClaimGuardMeta {
                issued_at: cut,
                used_inputs: used,
                scope: *claim.scope(),
                unit: claim.unit(),
                lane: claim.licence().lane(),
                availability: Availability::Current,
                decision_facing: false,
                uu_term_count: 0,
                within_applicability_domain: true,
                od05_public_operator_split: false,
                freshness_window: None,
                redaction: RedactionRef::from_digest(h(12)),
                qualification_state: QualificationStateRef::from_digest(h(13)),
                expected_unit: None,
            },
        );
        let view = CurrentUseViewRef::from_digest(h(d.internal_heads[0]));
        let at = UseService::build_current_use(
            cut,
            desk(a),
            UsePurpose::Render,
            *claim.scope(),
            LicenceLane::Open,
            view,
            stamp(d.cutoff + 100),
        );
        let mut result = Self { ev, claim, at };
        result.commit(d, 0, revision);
        result
    }

    // A real change to the trusted view, dependency anchor and internal
    // qualification ledger. The desk's delivery revision remains fixed.
    fn commit(&mut self, d: &Wall, index: usize, revision: u64) {
        let seed = d.internal_heads[index];
        let internal = AnchorRef::from_digest(h(seed));
        let hidden = ContentHash::hash(&d.hidden_orders[index].to_be_bytes());
        let private = ReadSetRef::from_digest(hidden);
        self.ev.insert_read_set(private, [hidden].into());
        self.ev.insert_source_release(hidden, private);
        self.ev
            .insert_anchor(internal, stamp(d.cutoff + i64::try_from(index).unwrap()));
        let view = CurrentUseViewRef::from_digest(h(seed));
        let p = self.at.principal();
        self.ev.insert_current_view(
            view,
            CurrentUseView::new(
                p,
                AccessScopeRef::from_digest(h(21)),
                UsePurpose::Render,
                Some(cursor(d.desks[0], revision)),
                PermissionRevisionRef::from_digest(h(22)),
                internal,
                LedgerPositionRef::new(hidden, u32::from(seed)),
            ),
        );
        self.ev
            .set_trusted_current_view(p, UsePurpose::Render, view);
        self.ev
            .set_trusted_dependency_head(p, UsePurpose::Render, internal);
        self.at = UseService::build_current_use(
            self.at.cut(),
            p,
            UsePurpose::Render,
            *self.claim.scope(),
            LicenceLane::Open,
            view,
            stamp(d.cutoff + 100),
        );
    }
    fn project(&self) -> Result<recipient::RecipientProjection, Box<Refusal>> {
        recipient::project(&self.claim, &self.at, &self.ev)
    }
    fn observe(&self, d: &Wall) -> Observation {
        let record = self.project().unwrap();
        let UseContext::Current { view, evaluated_at } = *self.at.context() else {
            panic!("current actor")
        };
        let request = UseService::build_current_use(
            self.at.cut(),
            self.at.principal(),
            UsePurpose::Render,
            default_scope(2),
            LicenceLane::Open,
            view,
            evaluated_at,
        );
        let denied = recipient::project(&self.claim, &request, &self.ev).unwrap_err();
        let repair = |rank, field: &str, value: Vec<u8>| Repair {
            reference: RepairRef::from_digest(h(rank)),
            rank,
            proposer: self.at.principal().id,
            dp: DpKey {
                world: WorldId::new(1),
                generation: WorldGeneration(1),
                raised_at: Tick::new(d.tick),
                priority: 1,
                company: CompanyId::new(1),
                desk: DeskId::Crew(DistrictId::new(1)),
                seq: 1,
            },
            proposal: self.claim.id().digest(),
            anchor: Anchor {
                belief_rev: BeliefRev(d.ordered[0]),
                snapshot: None,
            },
            patch: ProposalPatch {
                schema: SchemaId::new("frr.claim.label", 1).unwrap(),
                replace: [(FieldPath(field.into()), value)].into(),
            },
            why: String::new(),
            est_effect: None,
        };
        let refusal = promote::confidence_label(None, || {
            [
                repair(
                    1,
                    "calibration",
                    CalibrationRef::from_digest(h(64)).to_bytes().to_vec(),
                ),
                repair(2, "region", b"sensitivity".to_vec()),
            ]
        })
        .unwrap_err();
        assert_eq!(refusal.repairs.len(), 2);
        assert_ne!(refusal.repairs[0].reference, refusal.repairs[1].reference);
        Observation {
            record,
            denied,
            refusal,
        }
    }
}

#[derive(serde::Serialize)]
struct Observation {
    record: recipient::RecipientProjection,
    denied: Box<Refusal>,
    refusal: Box<Refusal>,
}

fn indistinguishable(a: &Observation, b: &Observation, d: &Wall) {
    let (x, y) = (&a.record, &b.record);
    assert_eq!(x.observed_at, stamp(d.cutoff));
    // At delivery, both desks see a fresh record. Evaluation is 100 ms
    // later and their internal dependency heads differ.
    assert_eq!(x.features.age_millis(), Some(0));
    assert_eq!(x.observed_at, y.observed_at);
    assert_eq!(x.body.body(), y.body.body());
    assert_eq!(x.features.point(), Some(i128::from(d.delivered_orders)));
    assert!(x.features.presence().has_any_numeric());
    assert_eq!(x.features.to_feature_bytes(), y.features.to_feature_bytes());
    assert_eq!(x.assessment, y.assessment);
    assert_eq!(a.denied, b.denied);
    assert_eq!(a.refusal, b.refusal);
    assert_eq!(x.continuation, y.continuation);
    let l = serde_json::to_vec(a).unwrap();
    let r = serde_json::to_vec(b).unwrap();
    assert_eq!(
        Some(l == r),
        epi::expected()["byte_equal_before_delivery"].as_bool()
    );
    assert_eq!(l, r);
    eprintln!(
        "actor view {} bytes, digest {}, including two repairs",
        l.len(),
        ContentHash::hash(&l)
    );
}

#[test]
fn epi2_twin_ab_byte_equal() {
    epi::verify();
    let d = wall();
    let [before, after] = d.ordered;
    let a = Desk::deliver(&d, d.delivered_orders, before, Taint::default());
    let mut b = Desk::deliver(&d, d.delivered_orders, before, Taint::default());
    b.commit(&d, 1, before);
    assert_ne!(a.at, b.at);
    assert_ne!(
        a.ev.trusted_dependency_head(a.at.principal(), UsePurpose::Render),
        b.ev.trusted_dependency_head(b.at.principal(), UsePurpose::Render)
    );
    let left = a.observe(&d);
    let right = b.observe(&d);
    indistinguishable(&left, &right, &d);
    let [new_a, new_b] = d.hidden_orders.map(|n| {
        Desk::deliver(&d, n, after, Taint::default())
            .project()
            .unwrap()
    });
    assert_ne!(new_a.body, new_b.body);
    assert_ne!(
        new_a.features.to_feature_bytes(),
        new_b.features.to_feature_bytes()
    );
    assert_ne!(new_a.continuation, new_b.continuation);
    assert_ne!(
        new_a.assessment.use_at().cut(),
        left.record.assessment.use_at().cut()
    );
    assert_eq!(new_b.features.point(), Some(i128::from(d.hidden_orders[1])));
}

#[test]
fn epi2_recipient_projection_hidden_commit() {
    let d = wall();
    let revision = d.ordered[0];
    let mut actor = Desk::deliver(&d, d.delivered_orders, revision, Taint::default());
    let first = actor.observe(&d);
    let prior = actor.at.clone();
    actor.commit(&d, 1, revision);
    assert!(recipient::project(&actor.claim, &prior, &actor.ev).is_err());
    let next = actor.observe(&d);
    indistinguishable(&first, &next, &d);
    assert_ne!(&actor.at, next.record.assessment.use_at());
    assert_eq!(next.record.body, actor.claim.to_canonical());
    assert_eq!(next.record.assessment.claim(), actor.claim.id());
    actor
        .ev
        .withdraw_grant(actor.at.principal(), actor.at.cut());
    assert!(
        actor.project().is_err(),
        "a continuation confers no permission"
    );
    let taint = Taint::new(Default::default(), true, Default::default());
    let constrained = Desk::deliver(&d, d.delivered_orders, revision, taint.clone());
    assert_eq!(
        constrained.claim.provenance().used_inputs(),
        actor.claim.provenance().used_inputs()
    );
    assert_eq!(constrained.claim.licence().taint(), &taint);
    assert_eq!(constrained.claim.licence().lane(), LicenceLane::ShareAlike);
    assert!(
        constrained.project().is_err(),
        "Open render must retain producer taint"
    );
    let (missing, ..) = common::MemoryEvidenceReader::standard();
    assert!(recipient::project(&actor.claim, &actor.at, &missing).is_err());
}
