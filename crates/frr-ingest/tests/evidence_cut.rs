//! BD-0029.4. Through the actual Waybill reader, cut resolver, access adapter,
//! source claim constructor and committed store. All data are synthetic.
use frr_claim::{
    AsOf, ClaimRefusal, ClaimValue, ClockStamp, EvidenceClass, EvidenceColour, InformationCut,
    Validity, VisibilityRelationRef,
};
use frr_core::{
    ContentHash,
    ids::{ScenarioEpochId, WorldGeneration, WorldId},
    lane::LicenceLane,
    time::{AvailabilityWitnessRef, SimCursor, Tick},
};
use frr_ingest::query::fixture::{
    BACKFILL,
    Desk::{self, A, B},
    Fixture, T1, T2, T3, Version, capabilities, mass_request, time,
};
use frr_src::{
    cut::{Audience, AvailabilityEvidence, VisibilityBasis},
    taint::{AgentSession, Principal},
};

fn refused<T: std::fmt::Debug>(result: Result<T, ClaimRefusal>, code: u16, exit: u8) {
    let err = result.expect_err("expected refusal for an ineligible query");
    let r = err
        .refusal()
        .expect("registered refusal, not a proposed row");
    assert_eq!((r.code.raw(), r.exit.0), (code, exit), "{err}");
}

fn check(
    f: &mut Fixture,
    desk: Desk,
    at: &AsOf,
    version: Version,
    mass: u64,
) -> (ContentHash, Vec<u8>) {
    let caps = capabilities(false);
    let answer = f
        .archive
        .query(desk.session(&caps), at)
        .expect("authorized cut");
    assert_eq!(answer.admission, version.admission);
    assert_eq!(answer.record.committed_at(), version.anchor);
    assert_eq!(answer.cut.as_of(), at);
    assert!(!answer.cut.reconstructed_first_known());
    answer.cut.verify_id(answer.id).unwrap();
    assert_eq!(answer.access.taint().lane(), LicenceLane::Open);
    assert_eq!(answer.table.digest.0, version.table);
    assert!(answer.table.verify());
    let values = answer
        .table
        .rows
        .iter()
        .map(|r| (r.id, r.mass.get()))
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        [(1, mass)],
        "expected the single delivered freight row"
    );
    let bytes = serde_json::to_vec(&(
        answer.record,
        answer.cut.canonical_bytes(),
        answer.access.read_set(),
        answer.access.taint(),
        &answer.table.rows,
    ))
    .unwrap();
    (answer.output_digest, bytes)
}

#[test]
fn evidence_cut_one_row() {
    let mut f = Fixture::load().unwrap();
    let old = f.first;
    let a1 = f.deliver(A, None, None, false).unwrap();
    let b1 = f.deliver(B, None, None, false).unwrap();
    let a_early = A.at(old, T1, a1, Some(1));
    let b_early = B.at(old, T1, b1, Some(1));
    let first_a = check(&mut f, A, &a_early, old, 9072);
    let first_b = check(&mut f, B, &b_early, old, 9072);
    assert_ne!(first_a.0, first_b.0, "the cut binds its principal");

    let new = f.correct().unwrap();
    assert_ne!(new.table, old.table);
    assert_eq!(f.archive.head(), Some(new.admission));
    let a2 = f.deliver(A, Some(new), Some(a1), false).unwrap();
    let a_middle = A.at(new, T2, a2, Some(2));
    let b_middle = B.at(new, T2, b1, Some(1));
    let middle_a = check(&mut f, A, &a_middle, new, 18144);
    let middle_b = check(&mut f, B, &b_middle, old, 9072);
    // Both deliveries to desk A have the same tick. Cursor revision wins.
    check(&mut f, A, &A.at(new, T2, a2, Some(1)), old, 9072);
    // Admission cutoff and knowledge prefix remain independent of delivery.
    check(&mut f, A, &A.at(new, T1, a2, Some(2)), old, 9072);
    check(&mut f, A, &A.at(old, T3, a2, Some(2)), old, 9072);

    let b2 = f.deliver(B, Some(new), Some(b1), false).unwrap();
    let a_late = A.at(new, T3, a2, Some(2));
    let b_late = B.at(new, T3, b2, Some(2));
    let third_a = check(&mut f, A, &a_late, new, 18144);
    let third_b = check(&mut f, B, &b_late, new, 18144);
    assert_eq!(first_a, check(&mut f, A, &a_early, old, 9072));
    assert_eq!(first_b, check(&mut f, B, &b_early, old, 9072));
    assert_eq!(middle_a, check(&mut f, A, &a_middle, new, 18144));
    assert_eq!(middle_b, check(&mut f, B, &b_middle, old, 9072));
    assert_eq!(third_a, check(&mut f, A, &a_late, new, 18144));
    assert_eq!(third_b, check(&mut f, B, &b_late, new, 18144));
    // A cold reader built with the complete history must reproduce the old
    // result. No successful cache hit is evidence of fresh selection.
    let mut cold = Fixture::load().unwrap();
    let cold_change = cold.correct().unwrap();
    assert_eq!(cold_change, new);
    for desk in [A, B] {
        let prev = cold.deliver(desk, None, None, false).unwrap();
        cold.deliver(desk, Some(new), Some(prev), false).unwrap();
    }
    assert_eq!(third_b, check(&mut cold, B, &b_late, new, 18144));
    assert_eq!(middle_b, check(&mut cold, B, &b_middle, old, 9072));
    assert_eq!(first_a, check(&mut cold, A, &a_early, old, 9072));
    assert_eq!(first_b, check(&mut cold, B, &b_early, old, 9072));
    assert_eq!(middle_a, check(&mut cold, A, &a_middle, new, 18144));
    assert_eq!(third_a, check(&mut cold, A, &a_late, new, 18144));

    let extra = capabilities(true);
    let broader = f.archive.query(A.session(&extra), &a_late).unwrap();
    assert_eq!(broader.table.digest.0, new.table);
    assert_eq!(broader.access.taint().lane(), LicenceLane::ShareAlike);
    assert_ne!(
        broader.output_digest, third_a.0,
        "LIC-3 also binds unused capabilities"
    );
    eprintln!(
        "31: 2 desks x 3 exact cut digests and bytes, warm + cold; 9072 -> 18144 kg, same-tick order, delayed B and unused ShareAlike checked"
    );
}

#[test]
fn pinned_calendar_covers_the_full_fixture_clock() {
    use frr_core::time::{CalendarFault, OperatingCalendar, PinnedZoneRules, UtcMillis, ZoneRules};

    let mut f = Fixture::load().unwrap();
    for second in 0..=u8::MAX {
        assert_eq!(
            f.instant(second).unwrap().resolve(&f.rules, &f.calendar),
            Ok(time(second)),
            "UTC fixture second {second}"
        );
    }

    // Recreate the old half-open window. Forward conversion succeeds but
    // the inverse search touches the excluded end at precisely 00:00:01.
    let zone = f.calendar.zone_rules().clone();
    let midnight = time(0).get();
    let clipped = ZoneRules::new(
        zone.clone(),
        UtcMillis::new(midnight - 86_400_000),
        UtcMillis::new(midnight + 86_400_000),
        0,
        vec![],
    )
    .unwrap();
    f.rules = PinnedZoneRules::new(ContentHash::hash(b"clipped UTC"), vec![clipped]).unwrap();
    f.calendar = OperatingCalendar::new(
        zone,
        f.rules.revision(),
        f.calendar.local_day_boundary(),
        f.calendar.boundary_resolution(),
    );
    assert_eq!(
        f.instant(0).unwrap().resolve(&f.rules, &f.calendar),
        Ok(time(0))
    );
    assert_eq!(
        f.instant(1).unwrap().resolve(&f.rules, &f.calendar),
        Err(CalendarFault::OutsideRuleRevision)
    );
    let change = f.correct().unwrap();
    refused(f.dated(A, change), 250, 3);
    let proof = f.witness().unwrap();
    refused(
        f.archive
            .record_availability(f.first.admission, &proof, &f.rules, &f.calendar),
        251,
        3,
    );
    eprintln!(
        "256 UTC labels round-tripped. Clipped rules refused desk dates and archive evidence."
    );
}

#[test]
fn dated_control() {
    let mut f = Fixture::load().unwrap();
    let old = f.first;
    let new = f.correct().unwrap();
    let a = f.dated(A, new).unwrap();
    let b = f.dated(B, new).unwrap();
    check(&mut f, A, &A.at(new, T2, a, None), new, 18144);
    check(&mut f, B, &B.at(new, T2, b, None), old, 9072);
    let missing =
        VisibilityRelationRef::from_digest(ContentHash::hash(b"neither cursor nor dates"));
    let caps = capabilities(false);
    let session = A.session(&caps);
    refused(
        f.archive.query(session, &A.at(new, T2, missing, None)),
        250,
        3,
    );
    refused(f.archive.query(session, &A.at(new, T2, a, Some(1))), 250, 3);
    // Visibility is inclusive at the resolved civil instant.
    check(&mut f, B, &B.at(new, time(30), b, None), old, 9072);
    check(&mut f, B, &B.at(new, time(31), b, None), new, 18144);
    let duplicate = A.relation(
        VisibilityBasis::Dated(vec![
            (old.admission.0, f.instant(11).unwrap()),
            (old.admission.0, f.instant(15).unwrap()),
        ]),
        Some(a),
    );
    refused(
        f.archive.record_dated(duplicate, &f.rules, &f.calendar),
        250,
        3,
    );
    assert_eq!(
        f.archive
            .query(session, &A.at(new, T2, a, None))
            .unwrap()
            .admission,
        new.admission
    );
    eprintln!(
        "32: t=26s, UTC visibility A=22s B=31s. Missing basis, mixed basis and duplicate dates refused; boundary inclusive."
    );
}

#[test]
fn reconstructed_hindcast_refused() {
    let mut f = Fixture::load().unwrap();
    let first = f.first;
    let caps = capabilities(false);
    let session = A.session(&caps);
    let missing = f.hindcast(AvailabilityWitnessRef::from_digest(
        ContentHash::from_bytes([0; 32]),
    ));
    refused(
        f.archive.reconstruct(session, &missing, mass_request),
        251,
        3,
    );
    for label in ["CatalogTimestamp", "ReferencePeriod", "Restatement"] {
        let pseudo = serde_json::json!({(label):{"stamp":time(2)}});
        assert!(serde_json::from_value::<AvailabilityEvidence>(pseudo.clone()).is_err());
        let requested = AvailabilityWitnessRef::from_digest(ContentHash::hash(
            &serde_json::to_vec(&pseudo).unwrap(),
        ));
        let at = f.hindcast(requested);
        refused(f.archive.query(session, &at), 251, 3);
    }
    let proof = f.witness().unwrap();
    let mut scoped = proof.clone();
    scoped.audience = Audience::Scoped(A.actor());
    let mut wrong_origin = proof.clone();
    wrong_origin.evidence = AvailabilityEvidence::ArchiveCapture {
        origin: "other archive".into(),
        captured_at: time(3),
    };
    let mut premature = proof.clone();
    premature.available_by = f.instant(2).unwrap();
    let mut fake_retrieval = proof.clone();
    fake_retrieval.evidence = AvailabilityEvidence::OwnRetrieval {
        retrieved_at: time(3),
    };
    for bad in [scoped, wrong_origin, premature, fake_retrieval] {
        refused(
            f.archive
                .record_availability(first.admission, &bad, &f.rules, &f.calendar),
            251,
            3,
        );
    }
    let witness = f
        .archive
        .record_availability(first.admission, &proof, &f.rules, &f.calendar)
        .unwrap();
    let at = f.hindcast(witness);
    let early = AsOf::new(first.anchor, time(3), at.information().clone(), None);
    refused(f.archive.query(session, &early), 250, 3);
    let (answer, claim) = f.archive.reconstruct(session, &at, mass_request).unwrap();
    assert!(answer.cut.reconstructed_first_known());
    assert_eq!(answer.cut.as_of().cutoff(), BACKFILL);
    assert_eq!(answer.cut.as_of().anchor(), first.anchor);
    assert_eq!(answer.record.first_known_at(), time(10));
    assert!(answer.record.first_known_at() > BACKFILL);
    assert_eq!(claim.clocks().record(), answer.record);
    assert_eq!(claim.clocks().record().committed_at(), first.anchor);
    assert_eq!(claim.provenance().cut(), answer.id);
    assert_eq!(
        claim.provenance().producer_access(),
        answer.access.read_set()
    );
    assert_eq!(claim.provenance().sources().len(), 1);
    assert_eq!(claim.class(), EvidenceClass::Synthetic);
    assert_eq!(claim.colour(), EvidenceColour::Unrated);
    assert_eq!(
        claim.value(),
        &ClaimValue::Exact(frr_core::quantity::Kg::new(9072))
    );
    answer.cut.verify_id(claim.provenance().cut()).unwrap();
    claim.verify_id().unwrap();
    let next = f.correct().unwrap();
    refused(
        f.archive
            .record_availability(next.admission, &proof, &f.rules, &f.calendar),
        251,
        3,
    );
    let wrong = AsOf::new(
        next.anchor,
        BACKFILL,
        InformationCut::PublicHindcast {
            archive: next.anchor,
            availability: witness,
        },
        None,
    );
    refused(f.archive.query(session, &wrong), 250, 3);
    let relation = f.deliver(A, Some(next), None, false).unwrap();
    let other = f
        .archive
        .query(session, &A.at(next, T3, relation, Some(2)))
        .unwrap()
        .record;
    refused(
        f.archive.reconstruct(session, &at, |answer, provenance| {
            let mut request = mass_request(answer, provenance)?;
            request.clocks = ClockStamp::new(Validity::Unknown, other, None, None);
            Ok(request)
        }),
        250,
        3,
    );
    eprintln!(
        "33: RC-251 without vintage proof. ArchiveCapture supports a reconstructed, unrated claim {} with later admission unchanged; substituted clocks and witnesses refused",
        claim.id().digest()
    );
}

#[test]
fn grant_withdrawal_warm_hit() {
    let mut f = Fixture::load().unwrap();
    let first = f.first;
    let a = f.deliver(A, None, None, false).unwrap();
    let b = f.deliver(B, None, None, false).unwrap();
    let at = A.at(first, T1, a, Some(1));
    let caps = capabilities(false);
    let session = A.session(&caps);
    let before = check(&mut f, A, &at, first, 9072);
    assert_eq!(f.archive.cache_hits(), 0);
    assert_eq!(before, check(&mut f, A, &at, first, 9072));
    assert_eq!(f.archive.cache_hits(), 1);
    let after = f.deliver(A, None, Some(a), true).unwrap();
    refused(f.archive.query(session, &at), 302, 7);
    refused(
        f.archive.query(session, &A.at(first, T3, a, Some(1))),
        302,
        7,
    );
    refused(
        f.archive.query(session, &A.at(first, T3, after, Some(1))),
        302,
        7,
    );
    assert_eq!(f.archive.cache_hits(), 1, "no reads from the retired grant");
    check(&mut f, B, &B.at(first, T1, b, Some(1)), first, 9072);
    eprintln!(
        "54: one warm hit then RC-302 on the same request, a cold earlier relation and the withdrawn head. Other desk still served."
    );
}

#[test]
fn pinned_session_and_delivery_stream() {
    let mut f = Fixture::load().unwrap();
    let first = f.first;
    let a = f.deliver(A, None, None, false).unwrap();
    let at = A.at(first, T1, a, Some(1));
    let caps = capabilities(false);
    let session = A.session(&caps);
    check(&mut f, A, &at, first, 9072);
    refused(f.archive.query(B.session(&caps), &at), 302, 7);
    let empty = Principal::AgentSession(AgentSession {
        capabilities: vec![],
        used: vec![],
    });
    refused(f.archive.query(A.session(&empty), &at), 302, 7);
    refused(
        f.archive.query(session, &A.at(first, T1, a, Some(2))),
        250,
        3,
    );
    refused(f.archive.query(session, &A.at(first, T1, a, None)), 250, 3);
    let invalid = A.relation(VisibilityBasis::Cursor(A.cursor(2)), Some(a));
    refused(
        f.archive.record_cursor(
            invalid,
            None,
            Tick::new(2),
            [(first.admission, Tick::ZERO, A.cursor(2), Tick::new(2))],
        ),
        250,
        3,
    );
    let wrong = B.relation(VisibilityBasis::Cursor(B.cursor(1)), None);
    refused(
        f.archive.record_cursor(
            wrong,
            None,
            Tick::new(1),
            [(first.admission, Tick::ZERO, A.cursor(1), Tick::new(1))],
        ),
        250,
        3,
    );
    let published = B.relation(VisibilityBasis::Cursor(B.cursor(1)), None);
    let empty = f
        .archive
        .record_cursor(published, None, Tick::new(1), [])
        .unwrap();
    refused(
        f.archive
            .query(B.session(&caps), &B.at(first, T1, empty, Some(1))),
        250,
        3,
    );
    check(&mut f, A, &at, first, 9072);
    eprintln!(
        "A cursor cannot confer an unreadable source, impersonate a desk, backdate a delivery or turn publication into receipt"
    );
}

#[test]
fn replay_clock_and_generation_are_pinned() {
    let mut f = Fixture::load().unwrap();
    let world = WorldId::new(1);
    let generation = WorldGeneration(5);
    let mut c = A.cursor(1);
    c.generation = Some(generation);
    let relation = A.relation(VisibilityBasis::Cursor(c), None);
    let view = f
        .archive
        .record_cursor(
            relation,
            Some((world, generation)),
            Tick::new(7),
            [(f.first.admission, Tick::new(5), c, Tick::new(7))],
        )
        .unwrap();
    let at = |world, tick, delivery| {
        AsOf::new(
            f.first.anchor,
            T1,
            InformationCut::Actor {
                principal: A.actor(),
                visibility: view,
                delivery: Some(delivery),
            },
            Some(SimCursor {
                world,
                epoch: ScenarioEpochId::from_digest(ContentHash::hash(b"fixture epoch")),
                tick: Tick::new(tick),
                frontier: ContentHash::hash(b"fixture frontier"),
            }),
        )
    };
    let caps = capabilities(false);
    let session = A.session(&caps);
    refused(f.archive.query(session, &at(world, 6, c)), 250, 3);
    refused(f.archive.query(session, &at(WorldId::new(2), 7, c)), 250, 3);
    let mut wrong = c;
    wrong.generation = Some(WorldGeneration(6));
    refused(f.archive.query(session, &at(world, 7, wrong)), 250, 3);
    assert_eq!(
        f.archive
            .query(session, &at(world, 7, c))
            .unwrap()
            .admission,
        f.first.admission
    );
    eprintln!(
        "Simulated delivery requires world 1 generation 5 at tick 7, even with the right revision"
    );
}
