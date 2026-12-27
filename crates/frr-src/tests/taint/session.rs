//! BD-0029.2. The only fixture port here supplies Gauge's frozen cut,
//! actor deliveries and guard metadata. It has no producer access proof.
//! The producing reads use Waybill's live ReadSet implementation and
//! real committed reader pins on the BD-0024 reference store.
use super::{NARN, OSM, id, registry, src};
use frr_claim::{
    cut::{DatumVisibility, VisibilityBasisView},
    *,
};
use frr_core::{
    ContentHash,
    ids::{
        AnchorRef, BeliefRev, CellId, ClaimId, EvidenceCutId, IdemKey, PrincipalId, PrincipalKind,
        PrincipalRef, UnitRef,
    },
    lane::{LicenceLane, Taint},
    time::{CivilDate, DeliveryCursor, SourceArtifactRef, Tick, UtcMillis, witness::RecordStamp},
};
use frr_src::{
    Registry, access,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        Snapshot, UpstreamMeta,
    },
    taint::{AgentSession, Capability, InputManifest, Principal, Readable, Store},
};
use frr_store::{
    BlobRef, CanonicalBatch, CellRead, CellWrite, GENESIS_COMMIT_REF, InlineObject, Lease,
    ReaderPin, memory::MemoryStore,
};

const PUBLIC: &[u8] = b"42";
const RESTRICTED: &[u8] = b"railway=rail";

fn h(tag: u8) -> ContentHash {
    ContentHash::hash(&[tag])
}
fn time(delta: i64) -> UtcMillis {
    UtcMillis::new(1_700_000_000_000 + delta)
}
fn reference(bytes: &[u8]) -> SourceArtifactRef {
    SourceArtifactRef::from_digest(ContentHash::hash(bytes))
}

fn snapshot(reg: &Registry, name: &str, bytes: &[u8], lane: LicenceLane) -> Snapshot {
    let entry = reg.latest(&id(name)).unwrap();
    let day = CivilDate::new(2023, 11, 13).unwrap();
    Snapshot::seal(AcquisitionManifest {
        source: entry.id.clone(),
        entry_version: entry.version,
        schema: entry.schema.clone(),
        retrieved_at: time(-10),
        retrieval: Retrieval::Archive {
            origin: "contract input".into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::Absent,
        published: Some(day),
        data_period: DataPeriod { from: day, to: day },
        licence_evidence: LicenceEvidenceRef::Captured(entry.licence_evidence.unwrap()),
        lane,
        acquisition: AcquisitionDisposition::Complete {
            pinned_cut: time(-5),
        },
    })
}

fn commit(bytes: &[u8]) -> ReaderPin {
    let mut store = MemoryStore::new();
    let cell = CellId::from_digest(h(10));
    let (mut writer, _) = store.acquire(cell).unwrap();
    let receipt = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            key: IdemKey::from_digest(h(11)),
            proposal: CanonicalBatch::new(vec![ContentHash::hash(bytes)])
                .with_inline(InlineObject::new(bytes.to_vec())),
        })
        .unwrap();
    assert_eq!(store.head(cell), receipt);
    store
        .pin(cell, AnchorRef::from_digest(receipt.digest()))
        .unwrap()
}

fn principal(broad: bool) -> Principal {
    let mut capabilities = vec![Capability {
        name: "public".into(),
        opens: vec![src(NARN)],
    }];
    if broad {
        capabilities.push(Capability {
            name: "map".into(),
            opens: vec![Readable::Store(Store::ShareAlike)],
        });
    }
    Principal::AgentSession(AgentSession {
        capabilities,
        used: vec![src(NARN)],
    })
}

fn cursor() -> DeliveryCursor {
    DeliveryCursor {
        principal: PrincipalRef {
            id: PrincipalId::new(8),
            kind: PrincipalKind::Llm,
            registry_head: h(2),
        },
        generation: None,
        revision: BeliefRev(4),
    }
}

/// Deliver the requested fixture inputs to one recipient.
fn actor_cut(ev: &mut FixtureEvidence, anchor: AnchorRef) -> EvidenceCutId {
    delivered_cut(ev, anchor, &[PUBLIC], LicenceLane::Open)
}

fn delivered_cut(
    ev: &mut FixtureEvidence,
    anchor: AnchorRef,
    inputs: &[&[u8]],
    lane: LicenceLane,
) -> EvidenceCutId {
    let delivery = cursor();
    let visibility = VisibilityRelationRef::from_digest(h(3));
    let as_of = AsOf::new(
        anchor,
        time(0),
        InformationCut::Actor {
            principal: delivery.principal,
            visibility,
            delivery: Some(delivery),
        },
        None,
    );
    let members: std::collections::BTreeSet<_> =
        inputs.iter().map(|b| ContentHash::hash(b)).collect();
    let eligible =
        ReadSetRef::from_digest(ContentHash::hash(&serde_json::to_vec(&members).unwrap()));
    ev.insert_anchor(anchor, time(0));
    ev.insert_read_set(eligible, members.clone());
    ev.insert_actor_basis(
        delivery.principal,
        visibility,
        VisibilityBasisView::Cursor {
            witnessed: delivery,
            tick: Tick::new(20),
        },
    );
    for &datum in &members {
        ev.insert_delivery(
            visibility,
            DatumVisibility {
                datum,
                published: Tick::new(10),
                deliveries: vec![(delivery, Tick::new(15))],
                dated: vec![],
            },
        );
    }
    ev.insert_actor_inputs(
        &as_of,
        lane,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible,
            dependencies: members
                .iter()
                .map(|&datum| CutDependency {
                    digest: datum,
                    kind: DependencyKind::SourceBytes,
                    committed_at: time(-1),
                    committed_anchor: anchor,
                    release_bounds: None,
                })
                .collect(),
        },
    );
    let (resolved, key) = resolve(&as_of, lane, None, ev).unwrap();
    ev.insert_resolved_cut(key, resolved, members, time(0));
    ev.insert_estimand(EstimandRef::from_digest(h(5)), About::Record);
    key
}

fn leaf(anchor: AnchorRef, provenance: Provenance, value: i64) -> SourceLeafRequest<i64> {
    SourceLeafRequest {
        scope: ScopeKey::new(
            EstimandRef::from_digest(h(5)),
            Support::new(
                SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(6)))),
                PeriodRef::from_digest(h(7)),
                PopulationRef::from_digest(h(8)),
            ),
            VintageRef::from_digest(h(9)),
            RoleBinding::NotEvidenceForFitOrScore,
        ),
        plane: Plane::Record,
        clocks: ClockStamp::new(
            Validity::Effective {
                window: ValidWindow::new(TimeBound::Exact(time(-1)), TimeBound::Exact(time(0)))
                    .unwrap(),
                instrument: ClaimId::from_digest(h(12)),
            },
            RecordStamp::new_checked(time(0), anchor),
            None, // publication
            None, // non-simulated desk query
        ),
        unit: UnitRef::from_digest(h(13)),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(h(14)),
        },
        class: EvidenceClass::Measured,
        colour: EvidenceColour::Verified {
            witness: VerificationRef::from_digest(h(15)),
        },
        knowledge: KnowledgeState::Identified(IdentificationRef::from_digest(h(16))),
        availability: Availability::Current,
        value: ClaimValue::Exact(value),
        provenance,
        declared_taint: Taint::default(),
        access: AccessScopeRef::from_digest(h(17)),
        authority: AttestationRef::from_digest(h(18)),
        decision_facing: false,
        uncertainty: vec![],
        calibration: CalibrationStatus::Unearned,
        checks: vec![],
        validity_domain: ValidityDomainRef::from_digest(h(19)),
        guards: GuardReceiptSet::default(),
        refusal_codes: vec![],
        supersedes: None,
    }
}

fn denied(err: ClaimRefusal) {
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err.code().unwrap().raw(), 250);
    assert_eq!(err.refusal().unwrap().exit.0, 3);
}

type Catalog<'a> = [(&'a Snapshot, &'a ReaderPin); 2];

fn before_producer<'a>(
    principal: &Principal,
    reg: &Registry,
    catalog: impl IntoIterator<Item = (&'a Snapshot, &'a ReaderPin)>,
    ev: &FixtureEvidence,
    cut: EvidenceCutId,
    inputs: &[SourceArtifactRef],
    anchor: AnchorRef,
) -> ClaimRefusal {
    let mut calls = 0;
    let result = access::source_leaf(
        principal,
        reg,
        catalog,
        None,
        ev,
        (cut, inputs),
        |bytes, p| {
            calls += 1;
            Ok(leaf(
                anchor,
                p(None, vec![]),
                i64::try_from(bytes.len()).unwrap(),
            ))
        },
    );
    assert_eq!(
        calls, 0,
        "ineligible input reached a producer before refusal"
    );
    result.unwrap_err()
}

fn issue(
    principal: &Principal,
    reg: &Registry,
    catalog: Catalog<'_>,
    ev: &FixtureEvidence,
    cut: EvidenceCutId,
    anchor: AnchorRef,
) -> Claim<i64> {
    let (proof, _) = access::attest(principal, reg, catalog, None).unwrap();
    let public = [reference(PUBLIC)];
    let valid = access::source_leaf(
        principal,
        reg,
        catalog,
        None,
        ev,
        (cut, &public),
        |bytes, provenance| {
            let value = std::str::from_utf8(&bytes[0])
                .unwrap()
                .parse::<i64>()
                .unwrap();
            let p = provenance(Some(RecipeRef::from_digest(h(22))), vec![]);
            assert_eq!(p.producer_access(), proof.read_set());
            assert_eq!(p.sources(), &public);
            assert!(ev.producer_access_proof(p.producer_access()).is_none());
            Ok(leaf(anchor, p, value))
        },
    )
    .unwrap();
    valid.verify_id().unwrap();
    let excluded = [reference(PUBLIC), reference(RESTRICTED)];
    // Both partial availability and a forged declaration must fail.
    denied(before_producer(
        principal, reg, catalog, ev, cut, &excluded, anchor,
    ));
    denied(
        access::source_leaf(
            principal,
            reg,
            catalog,
            None,
            ev,
            (cut, &public),
            |_, provenance| {
                let p = provenance(None, vec![]);
                let forged = Provenance::new(
                    vec![],
                    excluded.to_vec(),
                    None,
                    cut,
                    p.used_inputs(),
                    p.producer_access(),
                    vec![],
                );
                Ok(leaf(anchor, forged, 42))
            },
        )
        .unwrap_err(),
    );
    valid
}

fn projections(ev: &mut FixtureEvidence, value: &Claim<i64>, anchor: AnchorRef) {
    let id = value.id();
    let p = value.provenance();
    let lane = value.licence().lane();
    ev.insert_read_set(p.used_inputs(), [ContentHash::hash(PUBLIC)].into());
    ev.insert_claim(
        value.canonical(),
        ClaimGuardMeta {
            issued_at: p.cut(),
            used_inputs: p.used_inputs(),
            scope: *value.scope(),
            unit: value.unit(),
            lane,
            availability: value.availability(),
            decision_facing: false,
            uu_term_count: 0,
            within_applicability_domain: true,
            od05_public_operator_split: false,
            freshness_window: None,
            redaction: RedactionRef::from_digest(h(23)),
            qualification_state: QualificationStateRef::from_digest(h(24)),
            expected_unit: Some(value.unit()),
        },
    );
    let delivery = cursor();
    let actor = delivery.principal;
    let purpose = UsePurpose::Render;
    let view = CurrentUseView::new(
        actor,
        AccessScopeRef::from_digest(h(17)),
        purpose,
        Some(delivery),
        PermissionRevisionRef::from_digest(h(25)),
        anchor,
        LedgerPositionRef::from_digest(h(26)),
    );
    let key =
        CurrentUseViewRef::from_digest(ContentHash::hash(&serde_json::to_vec(&view).unwrap()));
    ev.insert_current_view(key, view);
    ev.set_trusted_current_view(actor, purpose, key);
    ev.set_trusted_dependency_head(actor, purpose, anchor);
    let at = |target| {
        UseService::build_current_use(
            p.cut(),
            actor,
            purpose,
            *value.scope(),
            target,
            key,
            time(0),
        )
    };
    let mut warm = UseService::new_cached();
    let mut cold = UseService::new_uncached();
    let request = at(lane);
    let first = cold.assess(id, &request, ev).unwrap();
    let delivered = recipient::project(value, &request, ev).unwrap();
    assert_eq!(delivered.body, value.canonical());
    for _ in 0..2 {
        let hit = warm.assess(id, &request, ev).unwrap();
        assert_eq!(hit, first);
        assert_eq!(hit, cold.assess(id, &request, ev).unwrap());
        let next = recipient::project(value, &request, ev).unwrap();
        assert_eq!(
            serde_json::to_vec(&next).unwrap(),
            serde_json::to_vec(&delivered).unwrap()
        );
    }
    assert_eq!(warm.cache().unwrap().hits(), 1);
    let open = at(LicenceLane::Open);
    let cached = warm.assess(id, &open, ev);
    let direct = cold.assess(id, &open, ev);
    let projection = recipient::project(value, &open, ev);
    if lane == LicenceLane::Open {
        assert_eq!(cached.unwrap(), first);
        assert_eq!(direct.unwrap(), first);
        assert_eq!(projection.unwrap(), delivered);
    } else {
        assert_eq!(cached.unwrap_err().code.raw(), 306);
        assert_eq!(direct.unwrap_err().code.raw(), 306);
        assert_eq!(projection.unwrap_err().code.raw(), 303);
    }
}

pub(super) fn compare_sessions() {
    let reg = registry();
    let public = commit(PUBLIC);
    let map = commit(RESTRICTED);
    let narn = snapshot(&reg, NARN, PUBLIC, LicenceLane::Open);
    let osm = snapshot(&reg, OSM, RESTRICTED, LicenceLane::ShareAlike);
    let catalog = [(&narn, &public), (&osm, &map)];
    let (open, open_members) = access::attest(&principal(false), &reg, catalog, None).unwrap();
    let (broad, broad_members) = access::attest(&principal(true), &reg, catalog, None).unwrap();
    let anchor = public.anchor();
    let mut ev = FixtureEvidence::new();
    let cut = actor_cut(&mut ev, anchor);
    let a = issue(&principal(false), &reg, catalog, &ev, cut, anchor);
    let b = issue(&principal(true), &reg, catalog, &ev, cut, anchor);
    eprintln!(
        "case 50 one actor cut, public bytes, session lanes {:?} and {:?}",
        a.licence().lane(),
        b.licence().lane()
    );
    assert_eq!(a.value(), b.value());
    assert_eq!(a.provenance().cut(), b.provenance().cut());
    assert_eq!(a.provenance().used_inputs(), b.provenance().used_inputs());
    assert_eq!(a.licence().lane(), LicenceLane::Open);
    assert_eq!(b.licence().lane(), LicenceLane::ShareAlike);
    assert_ne!(
        a.provenance().producer_access(),
        b.provenance().producer_access()
    );
    assert_eq!(open_members, [ContentHash::hash(PUBLIC)].into());
    assert_eq!(
        broad_members,
        [ContentHash::hash(PUBLIC), ContentHash::hash(RESTRICTED)].into()
    );
    for (session, claim) in [(&open, &a), (&broad, &b)] {
        assert_eq!(claim.provenance().producer_access(), session.read_set());
        assert_eq!(claim.licence().taint(), session.taint());
        projections(&mut ev, claim, anchor);
    }
    // Two independent guards: the access record must match even when the
    // cut, value, read log and every raw input are all identical.
    denied(
        access::source_leaf(
            &principal(true),
            &reg,
            catalog,
            None,
            &ev,
            (cut, &[reference(PUBLIC)]),
            |_, _| Ok(leaf(anchor, a.provenance().clone(), 42)),
        )
        .unwrap_err(),
    );
    let mut reversed = catalog;
    reversed.reverse();
    let mut alternate = principal(true);
    if let Principal::AgentSession(ref mut actor) = alternate {
        actor.capabilities.reverse();
        actor.used.clear();
    }
    assert_eq!(
        access::attest(&alternate, &reg, reversed, None).unwrap(),
        (broad, broad_members)
    );
    eprintln!(
        "case 50 RC-250 for excluded reads and narrower proof, equal warm and cold answers, Open boundary preserved"
    );
}

pub(super) fn same_bytes() {
    // Competing source obligations can cover exactly the same bytes.
    // Keying producer access by the consumed hashes aliases these sessions.
    let reg = registry();
    let pin = commit(PUBLIC);
    let a = snapshot(&reg, NARN, PUBLIC, LicenceLane::Open);
    let b = snapshot(&reg, OSM, PUBLIC, LicenceLane::ShareAlike);
    let catalog = [(&a, &pin), (&b, &pin)];
    let (open, open_members) = access::attest(&principal(false), &reg, catalog, None).unwrap();
    let (broad, broad_members) = access::attest(&principal(true), &reg, catalog, None).unwrap();
    assert_eq!(open_members, broad_members);
    eprintln!("case 56 equal content, distinct grants and licence obligations");
    assert!(open.taint().publishable_open());
    assert!(!broad.taint().publishable_open());
    assert_eq!(broad.taint().attribution().len(), 2);
    assert_ne!(open.read_set(), broad.read_set());
    assert_ne!(open.adapter_attestation(), broad.adapter_attestation());
}

#[test]
fn committed_snapshot_binding() {
    let reg = registry();
    let public = commit(PUBLIC);
    let other = commit(RESTRICTED);
    let narn = snapshot(&reg, NARN, PUBLIC, LicenceLane::Open);
    let principal = Principal::Recipe {
        lane: LicenceLane::Open,
        manifest: InputManifest {
            inputs: vec![src(NARN)],
        },
    };
    let accepts = |s: &Snapshot, pin: &ReaderPin| {
        access::attest(&principal, &reg, [(s, pin)], None).map(|_| ())
    };
    assert_eq!(accepts(&narn, &public), Ok(()));
    assert_eq!(
        accepts(&narn, &other).unwrap_err().code().unwrap().raw(),
        525
    );
    for change in 0..5 {
        let mut m = narn.manifest().clone();
        match change {
            0 => m.entry_version += 1,
            1 => m.lane = LicenceLane::ShareAlike,
            2 => {
                m.acquisition = AcquisitionDisposition::Partial {
                    reason: "truncated".into(),
                }
            }
            3 => m.licence_evidence = LicenceEvidenceRef::IsEvidence,
            _ => m.schema.minor += 1,
        }
        denied(accepts(&Snapshot::seal(m), &public).unwrap_err());
    }
    let mut ev = FixtureEvidence::new();
    let cut = actor_cut(&mut ev, public.anchor());
    let eligible = ev.resolved_cut(cut).unwrap().eligible();
    ev.insert_read_set(eligible, [ContentHash::hash(RESTRICTED)].into());
    let err = before_producer(
        &principal,
        &reg,
        [(&narn, &public)],
        &ev,
        cut,
        &[reference(PUBLIC)],
        public.anchor(),
    );
    assert_eq!(err.code().unwrap().raw(), 525);
    eprintln!(
        "uncommitted root, version, lane, short read, licence substitution, schema and cut membership all rejected"
    );
}

#[test]
fn eligible_inputs_still_require_a_grant() {
    let reg = registry();
    let public = commit(PUBLIC);
    let map = commit(RESTRICTED);
    let narn = snapshot(&reg, NARN, PUBLIC, LicenceLane::Open);
    let osm = snapshot(&reg, OSM, RESTRICTED, LicenceLane::ShareAlike);
    let catalog = [(&narn, &public), (&osm, &map)];
    let anchor = public.anchor();
    let mut ev = FixtureEvidence::new();
    let cut = delivered_cut(
        &mut ev,
        anchor,
        &[PUBLIC, RESTRICTED],
        LicenceLane::ShareAlike,
    );
    let order = [reference(RESTRICTED), reference(PUBLIC)];
    let recipe = |inputs| Principal::Recipe {
        lane: LicenceLane::ShareAlike,
        manifest: InputManifest { inputs },
    };
    let full = recipe(vec![src(OSM), src(NARN)]);
    let reduced = recipe(vec![src(NARN)]);
    let value = access::source_leaf(
        &full,
        &reg,
        catalog,
        None,
        &ev,
        (cut, &order),
        |parts, p| {
            assert_eq!(parts, [RESTRICTED.to_vec(), PUBLIC.to_vec()]);
            let selected = if parts[0] == RESTRICTED {
                std::str::from_utf8(&parts[1]).unwrap().parse().unwrap()
            } else {
                0
            };
            Ok(leaf(anchor, p(None, vec![]), selected))
        },
    )
    .unwrap();
    assert_eq!(value.licence().lane(), LicenceLane::ShareAlike);
    assert_eq!(value.provenance().sources(), order);
    let (proof, _) = access::attest(&full, &reg, catalog, None).unwrap();
    assert_eq!(value.provenance().producer_access(), proof.read_set());
    for inputs in [&order[..], &order[..0]] {
        denied(before_producer(
            &reduced, &reg, catalog, &ev, cut, inputs, anchor,
        ));
    }
    denied(
        access::source_leaf(&full, &reg, catalog, None, &ev, (cut, &order), |_, p| {
            let actual = p(None, vec![]);
            let forged = Provenance::new(
                vec![],
                vec![reference(PUBLIC)],
                None,
                cut,
                actual.used_inputs(),
                actual.producer_access(),
                vec![],
            );
            Ok(leaf(anchor, forged, 42))
        })
        .unwrap_err(),
    );
    eprintln!(
        "two eligible inputs read in request order only with both grants, omitted selection input refused"
    );
}
