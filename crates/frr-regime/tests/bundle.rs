//! BD-0087.2. These are synthetic instruments over the two sealed register
//! blobs. Status changes have new ids. No test asserts a finding of law.
#[path = "support/cut.rs"]
mod cut;

use frr_claim::{TimeBound, ValidWindow};
use frr_core::{
    Blake3,
    ids::{ClaimId, EvidenceCutId},
    key::PartyId,
    refusal::{ExitCode, RetryClass},
    time::CivilDate,
};
use frr_regime::*;
use std::collections::{BTreeMap, BTreeSet};

fn seed() -> RegisterArchive {
    serde_json::from_slice(include_bytes!("../../../fixtures/regime/register.json")).unwrap()
}

fn date(offset: i64) -> CivilDate {
    CivilDate::new(2026, 12, 1)
        .unwrap()
        .checked_add_days(offset)
        .unwrap()
}

fn window(start: i64, end: i64) -> ValidWindow {
    ValidWindow::new(
        TimeBound::Exact(date(start).start_of_day().unwrap()),
        TimeBound::Exact(date(end).start_of_day().unwrap()),
    )
    .unwrap()
}

fn id(n: u32) -> LawVersionId {
    LawVersionId::new_checked(n)
}
fn slot(name: &str) -> ProvisionRef {
    ProvisionRef::new(name).unwrap()
}
fn region(n: u8) -> RegionRef {
    RegionRef::new(Blake3::hash(&[n]))
}
fn action() -> Blake3 {
    Blake3::hash(b"fixture:rail movement")
}
fn party(n: u64) -> PartyId {
    PartyId::new_checked(n)
}
fn scope() -> ApplicabilityScope {
    ApplicabilityScope {
        action: action(),
        movement: Some(MovementRef::new("load-7").unwrap()),
        parties: vec![party(1)],
        territory: vec![region(1)],
        effective: date(0),
        carrier_class: Some(CarrierClass::ClassIII),
    }
}
fn law(n: u32, status: LawStatus) -> LawVersion {
    let mut law = seed().laws.remove(0);
    law.id = id(n);
    law.status = status;
    law.citation = format!("synthetic instrument {n}");
    law.provision = slot("fixture rate");
    law
}
fn archive(laws: Vec<LawVersion>) -> RegisterArchive {
    RegisterArchive {
        laws,
        actions: vec![],
        cards: vec![],
        reviewed_actions: vec![],
        previous_verifications: vec![],
        ..seed()
    }
}
fn rules_for(n: u32, role: InstrumentRole, terms: InstrumentTerms) -> ActionRules {
    let req = Requirement {
        role,
        alternatives: BTreeMap::from([(id(n), terms)]),
    };
    BTreeMap::from([(action(), BTreeMap::from([(slot("rate"), req)]))])
}
fn rules(n: u32) -> ActionRules {
    rules_for(n, InstrumentRole::Authority, InstrumentTerms::default())
}
fn book(mut a: RegisterArchive, r: ActionRules) -> RuleBook {
    let (ev, _) = cut::pin(&mut a, b"principal:one", &[]);
    RuleBook::new(a.open().unwrap(), r, &ev).unwrap()
}
fn advance(
    b: &mut RuleBook,
    mut a: RegisterArchive,
    r: ActionRules,
    label: &[u8],
    extra: &[Blake3],
) {
    let (ev, _) = cut::pin(&mut a, label, extra);
    b.advance(a.open().unwrap(), r, &ev).unwrap();
}
fn resolve(b: &RuleBook, s: &ApplicabilityScope) -> (RegimeVersion, Applicability) {
    b.resolve(s, s.effective, b.current_cut())
}
fn applies(result: (RegimeVersion, Applicability)) -> RegimeVersion {
    let (version, verdict) = result;
    assert!(
        matches!(verdict, Applicability::Applies { .. }),
        "expected operative bundle: {verdict:?}"
    );
    version
}
fn missing(verdict: Applicability, name: &str) {
    assert_eq!(
        verdict,
        Applicability::Unresolved {
            missing: vec![PremiseRef::new(name).unwrap()]
        },
        "wrong missing premise"
    );
}
fn current(b: &RuleBook, v: &RegimeVersion) -> Result<(), RegRefusal> {
    b.check_current_use(v, date(0), &b.docket_cursor())
}
fn refused(error: RegRefusal, why: &str) {
    let row = error.refusal();
    assert_eq!(row.code.raw(), 258);
    assert!(row.meaning.starts_with("Regime basis not current:"));
    assert_eq!(row.exit, Some(ExitCode::REFUSAL));
    assert_eq!(row.retry, RetryClass::AfterRefresh);
    assert_eq!(error.missing, [PremiseRef::new(why).unwrap()]);
    eprintln!(
        "G-REG-1 {} {} row={:?}",
        row.code.code_string(),
        why,
        error.row
    );
}
fn draft() -> Blake3 {
    Blake3::hash(b"fixture:offer")
}
fn check(b: &RuleBook) -> PreflightReceipt {
    b.preflight(draft(), &scope(), b.revision(), &b.docket_cursor())
}
fn interim() -> LawStatus {
    LawStatus::Interim {
        pending: DocketRef::new("test order").unwrap(),
    }
}

#[test]
fn bundle_interim_plus_rule() {
    let mut statute = law(1, LawStatus::InForce);
    statute.instrument = LegalInstrumentKind::Statute;
    statute.provision = slot("statute");
    let mut order = law(2, interim());
    order.instrument = LegalInstrumentKind::Determination;
    order.valid = window(-1, 1);
    let mut r = rules(2);
    r.get_mut(&action()).unwrap().insert(
        slot("statute"),
        Requirement {
            role: InstrumentRole::Authority,
            alternatives: BTreeMap::from([(id(1), InstrumentTerms::default())]),
        },
    );
    let b = book(archive(vec![order, statute]), r);
    let v = applies(resolve(&b, &scope()));
    assert_eq!(v.instruments, [id(1), id(2)]);
    current(&b, &v).unwrap();
    eprintln!(
        "operative statute plus interim determination {}",
        v.digest()
    );
}

#[test]
fn historical_cut_frozen() {
    let mut b = book(archive(vec![law(1, LawStatus::InForce)]), rules(1));
    let v = applies(resolve(&b, &scope()));
    let before = v.canonical_bytes();
    let vacated = seed().laws[1].status.clone();
    advance(
        &mut b,
        archive(vec![law(2, vacated)]),
        rules(2),
        b"vacatur",
        &[],
    );
    missing(resolve(&b, &scope()).1, "dispositive instrument");
    let replay = applies(b.resolve(&scope(), date(0), v.cut));
    assert_eq!(replay.canonical_bytes(), before);
    assert!(b.historical(&v, v.cut).is_ok());
    refused(
        b.historical(&v, b.current_cut()).unwrap_err(),
        "archived cut",
    );
    refused(current(&b, &v).unwrap_err(), "current cut");
    let unknown = EvidenceCutId::from_digest(Blake3::hash(b"not loaded"));
    missing(b.resolve(&scope(), date(0), unknown).1, "cut");
    eprintln!(
        "historical {:?} retained after vacatur {:?}",
        v.cut,
        b.current_cut()
    );
}

#[test]
fn current_use_boundary() {
    let row = law(1, LawStatus::InForce);
    let day = row.verified_on;
    let b = book(archive(vec![row]), rules(1));
    let v = applies(resolve(&b, &scope()));
    b.check_current_use(&v, day.checked_add_days(90).unwrap(), &b.docket_cursor())
        .unwrap();
    let stale = b
        .check_current_use(&v, day.checked_add_days(91).unwrap(), &b.docket_cursor())
        .unwrap_err();
    assert_eq!(stale.row, Some(id(1)));
    refused(stale, "verified_on");
    refused(
        b.check_current_use(&v, date(-1), &b.docket_cursor())
            .unwrap_err(),
        "current cut",
    );
}

#[test]
fn open_docket_event_suspends() {
    let mut a = seed();
    let b = book(a.clone(), rules(1144));
    let v = applies(resolve(&b, &scope()));
    refused(current(&b, &v).unwrap_err(), "docket review");
    assert_eq!(
        b.historical(&v, v.cut).unwrap().unresolved_actions,
        [DocketActionId::new(788)]
    );
    a.reviewed_actions.push(a.actions[0].digest());
    let reviewed = book(a.clone(), rules(1144));
    current(&reviewed, &applies(resolve(&reviewed, &scope()))).unwrap();
    assert_ne!(b.docket_cursor(), reviewed.docket_cursor());
    assert_ne!(b.revision(), reviewed.revision());
    refused(
        reviewed
            .check_current_use(&v, date(0), &b.docket_cursor())
            .unwrap_err(),
        "docket cursor",
    );
    // Same event id, new record. The previous review cannot follow it.
    a.actions[0].status = DocketStatus::UnderReview;
    assert_eq!(
        a.clone().open().unwrap_err(),
        RegisterReadError::InvalidArchive
    );
    a.reviewed_actions.clear();
    let mut later = a.actions[0].clone();
    later.id = DocketActionId::new(789);
    later.date = date(-1);
    later.verified_on = date(0);
    a.actions.push(later);
    a.reviewed_actions = a.actions.iter().map(DocketAction::digest).collect();
    let late = book(a, rules(1144));
    refused(
        current(&late, &applies(resolve(&late, &scope()))).unwrap_err(),
        "docket review",
    );
}

#[test]
fn out_of_scope_approval() {
    let mut terms = InstrumentTerms {
        movement: scope().movement,
        parties: BTreeSet::from([party(1)]),
        territory: BTreeSet::from([region(1)]),
        ..Default::default()
    };
    let b = book(
        archive(vec![law(1, LawStatus::InForce)]),
        rules_for(1, InstrumentRole::Approval, terms.clone()),
    );
    applies(resolve(&b, &scope()));
    let wrong = ApplicabilityScope {
        movement: Some(MovementRef::new("load-8").unwrap()),
        ..scope()
    };
    missing(resolve(&b, &wrong).1, "movement");
    for (s, name) in [
        (
            ApplicabilityScope {
                parties: vec![party(3)],
                ..scope()
            },
            "parties",
        ),
        (
            ApplicabilityScope {
                territory: vec![region(3)],
                ..scope()
            },
            "territory",
        ),
    ] {
        missing(resolve(&b, &s).1, name);
    }
    terms
        .conditions
        .insert(ConditionRef(Blake3::hash(b"permit")));
    let b = book(
        archive(vec![law(1, LawStatus::InForce)]),
        rules_for(1, InstrumentRole::Approval, terms),
    );
    missing(resolve(&b, &scope()).1, "conditions");
    eprintln!("approval requires the named movement, parties, territory and permit");
}

#[test]
fn preflight_stale() {
    let mut b = book(archive(vec![law(1, LawStatus::InForce)]), rules(1));
    b.freeze_draft(draft(), &scope(), &[date(3), date(3)])
        .unwrap();
    let original = b.frozen_version(draft(), date(3)).unwrap().clone();
    let before = check(&b);
    assert_eq!(before.verdict, PreflightVerdict::Admissible);
    assert_eq!(before.predicates.len(), 2);
    assert_ne!(before.predicates[0], before.predicates[1]);
    assert_eq!(before.draft_digest, draft());
    let mut successor = law(
        2,
        LawStatus::Stayed {
            by: DocketRef::new("stay-2026").unwrap(),
            since: date(2),
            until: None,
        },
    );
    successor.verified_on = date(0);
    let mut pending = archive(vec![successor]);
    let mut event = seed().actions.remove(0);
    event.targets = vec![id(2)];
    event.kind = DocketKind::CourtReview;
    event.status = DocketStatus::UnderReview;
    event.date = date(-1);
    event.verified_on = date(0);
    pending.actions.push(event);
    advance(&mut b, pending.clone(), rules(2), b"stay:pending", &[]);
    let suspended = check(&b);
    assert_eq!(
        suspended.verdict,
        PreflightVerdict::Suspended {
            stale: vec![PremiseRef::new("docket review").unwrap()]
        }
    );
    pending.reviewed_actions = vec![pending.actions[0].digest()];
    advance(&mut b, pending, rules(2), b"stay:reviewed", &[]);
    let after = check(&b);
    assert_eq!(after.register_revision, b.revision());
    assert_eq!(after.docket_cursor, b.docket_cursor());
    assert_ne!(after.register_revision, suspended.register_revision);
    assert_ne!(after.docket_cursor, suspended.docket_cursor);
    assert_eq!(
        after.predicates.len(),
        1,
        "only the first date still applies"
    );
    assert_eq!(
        after.verdict,
        PreflightVerdict::NewDraftRequired {
            changed: vec![MaterialChange::Authority]
        }
    );
    let raced = b.preflight(
        draft(),
        &scope(),
        before.register_revision,
        &before.docket_cursor,
    );
    assert!(matches!(raced.verdict, PreflightVerdict::Suspended{ref stale} if stale.len()==2));
    assert_eq!(b.frozen_version(draft(), date(3)), Some(&original));
    assert_eq!(
        applies(b.resolve(&original.scope, date(3), original.cut)),
        original
    );
    eprintln!(
        "pending review suspends, reviewed stay invalidates the performance date, original remains replayable"
    );
}

#[test]
fn hypothetical_branch_only() {
    let b = book(seed(), rules(1145));
    let (mut citation, outcome) = resolve(&b, &scope());
    missing(outcome, "dispositive instrument");
    citation.instruments = vec![id(1145)];
    refused(current(&b, &citation).unwrap_err(), "operative bundle");
    let path = RegimePathId::new("scenario-restore-1145").unwrap();
    let mut v = applies(b.resolve_hypothetical(&scope(), date(0), b.current_cut(), path));
    assert_eq!(v.instruments, citation.instruments);
    current(&b, &v).unwrap();
    v.basis = RegimeBasis::Hypothetical {
        branch: RegimePathId::new("invented").unwrap(),
    };
    refused(current(&b, &v).unwrap_err(), "operative bundle");
    v.basis = RegimeBasis::Recorded;
    refused(current(&b, &v).unwrap_err(), "operative bundle");
}

#[test]
fn overlapping_interim_and_final() {
    let mut a = law(1, interim());
    a.valid = window(-3, 1);
    let mut last = law(2, LawStatus::InForce);
    last.valid = window(0, 20);
    let mut r = rules(1);
    r.get_mut(&action())
        .unwrap()
        .get_mut(&slot("rate"))
        .unwrap()
        .alternatives
        .insert(id(2), InstrumentTerms::default());
    let b = book(archive(vec![last, a]), r);
    missing(resolve(&b, &scope()).1, "conflict");
    let tomorrow = ApplicabilityScope {
        effective: date(1),
        ..scope()
    };
    assert_eq!(applies(resolve(&b, &tomorrow)).instruments, [id(2)]);
    eprintln!("no guessed precedence on overlap; final rule alone at half-open boundary");
}

#[test]
fn mismatched_dates_cannot_supply_a_reusable_bundle() {
    let recorded = book(archive(vec![law(1, LawStatus::InForce)]), rules(1));
    let version = applies(resolve(&recorded, &scope()));
    assert_eq!(version.instruments, [id(1)]);
    current(&recorded, &version).unwrap();

    let disputed = recorded.resolve(&scope(), date(1), recorded.current_cut());
    missing(disputed.1, "effective date");
    assert!(disputed.0.instruments.is_empty());
    assert!(disputed.0.actions.is_empty());
    refused(
        current(&recorded, &disputed.0).unwrap_err(),
        "operative bundle",
    );
    refused(
        recorded.historical(&disputed.0, version.cut).unwrap_err(),
        "archived bundle",
    );

    let scenario = book(seed(), rules(1145));
    let branch = RegimePathId::new("scenario-restore-1145").unwrap();
    let disputed = scenario.resolve_hypothetical(&scope(), date(1), scenario.current_cut(), branch);
    missing(disputed.1, "effective date");
    assert!(disputed.0.instruments.is_empty());
    assert!(disputed.0.actions.is_empty());
    refused(
        current(&scenario, &disputed.0).unwrap_err(),
        "operative bundle",
    );
    assert_eq!(applies(resolve(&recorded, &scope())), version);
    eprintln!(
        "date disagreement selects no recorded or scenario instruments and cannot pass current use"
    );
}

#[test]
fn later_correction_visible_later() {
    let mut original = law(1, LawStatus::InForce);
    original.valid = window(-2, 9);
    let mut b = book(archive(vec![original.clone()]), rules(1));
    let old = applies(resolve(&b, &scope()));
    original.valid = window(1, 9);
    let mut rewrite = archive(vec![original.clone()]);
    let (ev, _) = cut::pin(&mut rewrite, b"backfill", &[]);
    refused(
        b.advance(rewrite.open().unwrap(), rules(1), &ev)
            .unwrap_err(),
        "successor law version",
    );
    assert_eq!(b.current_cut(), old.cut);
    original.id = id(2);
    advance(
        &mut b,
        archive(vec![original]),
        rules(2),
        b"correction",
        &[],
    );
    missing(resolve(&b, &scope()).1, "dispositive instrument");
    assert_eq!(applies(b.resolve(&scope(), date(0), old.cut)), old);
    assert_eq!(
        applies(resolve(
            &b,
            &ApplicabilityScope {
                effective: date(1),
                ..scope()
            }
        ))
        .instruments,
        [id(2)]
    );
    missing(
        b.resolve(&scope(), date(1), b.current_cut()).1,
        "effective date",
    );
    eprintln!("corrected date delayed applicability at the second cut only");
}

#[test]
fn territory_and_party_scope() {
    let terms = InstrumentTerms {
        parties: BTreeSet::from([party(1)]),
        territory: BTreeSet::from([region(1), region(2)]),
        carrier_class: Some(CarrierClass::ClassIII),
        ..Default::default()
    };
    let b = book(
        archive(vec![law(1, LawStatus::InForce)]),
        rules_for(1, InstrumentRole::Authority, terms),
    );
    applies(resolve(&b, &scope()));
    let mut s = scope();
    s.territory.push(region(3));
    missing(resolve(&b, &s).1, "territory");
    s.parties = vec![party(4)];
    assert_eq!(resolve(&b, &s).1, Applicability::OutsideScope);
    s = scope();
    s.parties.clear();
    missing(resolve(&b, &s).1, "parties");
    s = scope();
    s.carrier_class = None;
    missing(resolve(&b, &s).1, "carrier class");
    s.carrier_class = Some(CarrierClass::NonUs);
    assert_eq!(resolve(&b, &s).1, Applicability::OutsideScope);
    eprintln!(
        "restricted party, partial territory, unknown class and explicit NonUs distinguished"
    );
}

#[test]
fn expired_instrument_missing_dispositive() {
    let b = book(
        archive(vec![law(1, LawStatus::Expired { date: date(-1) })]),
        rules(1),
    );
    missing(resolve(&b, &scope()).1, "dispositive instrument");
    assert!(
        b.resolve(&scope(), date(0), b.current_cut())
            .0
            .instruments
            .is_empty()
    );
    let absent = book(archive(vec![]), rules(99));
    missing(resolve(&absent, &scope()).1, "dispositive instrument");
    eprintln!("expired and absent authorities both unresolved");
}

#[test]
fn resolve_deterministic() {
    let mut a = seed();
    let mut more = a.actions[0].clone();
    more.id = DocketActionId::new(1);
    a.actions.push(more);
    let mut rev = a.clone();
    rev.actions.reverse();
    rev.laws.reverse();
    rev.snapshots.reverse();
    let b = book(a, rules(1144));
    let other = book(rev, rules(1144));
    let mut s = scope();
    s.parties.extend([party(3), party(1)]);
    s.territory.extend([region(3), region(1)]);
    let first = resolve(&b, &s);
    assert_eq!(first, resolve(&b, &s));
    s.parties.reverse();
    s.territory.reverse();
    let second = resolve(&other, &s);
    assert_eq!(b.revision(), other.revision());
    assert_eq!(first, second);
    let v = applies(first);
    assert_eq!(v.canonical_bytes(), second.0.canonical_bytes());
    assert_eq!(v.scope.territory.len(), 2);
    assert_eq!(v.scope.parties, [party(1), party(3)]);
    assert_eq!(
        v.actions,
        [DocketActionId::new(1), DocketActionId::new(788)]
    );
    assert_ne!(v.digest(), applies(resolve(&b, &scope())).digest());
    eprintln!(
        "BD-0087.2 D0 version={} revision={} bytes={}",
        v.digest(),
        b.revision().0,
        v.canonical_bytes().len()
    );
}

#[test]
fn material_change_requires_new_draft() {
    let old = Blake3::hash(b"rate:100");
    let new = Blake3::hash(b"rate:110");
    let pricing = |n, basis| {
        rules_for(
            n,
            InstrumentRole::PriceBasis,
            InstrumentTerms {
                price_basis: Some(basis),
                ..Default::default()
            },
        )
    };
    let mut a = archive(vec![law(1, LawStatus::InForce)]);
    let (ev, _) = cut::pin(&mut a, b"price 1", &[old]);
    let mut b = RuleBook::new(a.open().unwrap(), pricing(1, old), &ev).unwrap();
    b.freeze_draft(draft(), &scope(), &[]).unwrap();
    let frozen = b.frozen_version(draft(), date(0)).unwrap().clone();
    let prior = check(&b);
    assert_eq!(prior.verdict, PreflightVerdict::Admissible);
    advance(
        &mut b,
        archive(vec![law(2, LawStatus::InForce)]),
        pricing(2, new),
        b"price 2",
        &[new],
    );
    let after = check(&b);
    assert_ne!(prior.predicates, after.predicates);
    assert_eq!(
        after.verdict,
        PreflightVerdict::NewDraftRequired {
            changed: vec![MaterialChange::PriceBasis]
        }
    );
    assert_eq!(b.frozen_version(draft(), date(0)), Some(&frozen));
    refused(
        b.freeze_draft(draft(), &scope(), &[]).unwrap_err(),
        "draft already bound",
    );
    eprintln!(
        "changed price authority requires new draft, frozen version {}",
        frozen.digest()
    );
}

#[test]
fn unbounded_needs_its_own_anchor_and_source() {
    let witness = ClaimId::from_digest(Blake3::hash(b"law authorizing open-ended applicability"));
    let mut row = law(1, LawStatus::InForce);
    row.valid = ValidWindow::new(
        TimeBound::Exact(date(-1).start_of_day().unwrap()),
        TimeBound::Unbounded { witness },
    )
    .unwrap();
    let mut a = archive(vec![row]);
    let (mut ev, anchor) = cut::pin(&mut a, b"known", &[]);
    let missing_witness = RuleBook::new(a.clone().open().unwrap(), rules(1), &ev).unwrap();
    ev.insert_unbounded_witness(witness, anchor);
    missing(
        resolve(&missing_witness, &scope()).1,
        "valid window witness",
    );
    let observed = RuleBook::new(a.clone().open().unwrap(), rules(1), &ev).unwrap();
    applies(resolve(&observed, &scope()));
    assert_ne!(observed.revision(), missing_witness.revision());
    let mut another = a.clone();
    // Both blobs are sealed in this archive, but only the law blob was eligible.
    another.laws[0].sources = seed().actions[0].sources.clone();
    refused(
        RuleBook::new(another.open().unwrap(), rules(1), &ev).unwrap_err(),
        "law source at cut",
    );
    let mut b = observed;
    refused(
        b.advance(a.open().unwrap(), rules(1), &ev).unwrap_err(),
        "successor cut",
    );
}

#[test]
fn immutable_dates_recheck_conditions_and_scope() {
    let mut b = book(archive(vec![law(1, LawStatus::InForce)]), rules(1));
    b.freeze_draft(draft(), &scope(), &[date(1)]).unwrap();
    let age = b.preflight_on(
        draft(),
        &scope(),
        b.revision(),
        &b.docket_cursor(),
        date(91),
    );
    assert!(matches!(age.verdict, PreflightVerdict::Suspended { .. }));
    let wrong = b.preflight(
        Blake3::hash(b"different offer"),
        &scope(),
        b.revision(),
        &b.docket_cursor(),
    );
    assert!(matches!(wrong.verdict, PreflightVerdict::Suspended { .. }));
    let changed = b.preflight(
        draft(),
        &ApplicabilityScope {
            territory: vec![region(2)],
            ..scope()
        },
        b.revision(),
        &b.docket_cursor(),
    );
    assert_eq!(
        changed.verdict,
        PreflightVerdict::NewDraftRequired {
            changed: vec![MaterialChange::Scope]
        }
    );
    let condition = Blake3::hash(b"required permit");
    let terms = InstrumentTerms {
        parties: BTreeSet::from([party(1)]),
        conditions: BTreeSet::from([ConditionRef(condition)]),
        ..Default::default()
    };
    let r = rules_for(1, InstrumentRole::Authority, terms);
    advance(
        &mut b,
        archive(vec![law(1, LawStatus::InForce)]),
        r.clone(),
        b"no approval",
        &[],
    );
    assert!(matches!(
        check(&b).verdict,
        PreflightVerdict::Suspended { .. }
    ));
    advance(
        &mut b,
        archive(vec![law(1, LawStatus::InForce)]),
        r,
        b"approval",
        &[condition],
    );
    assert_eq!(
        check(&b).verdict,
        PreflightVerdict::NewDraftRequired {
            changed: vec![MaterialChange::Scope, MaterialChange::Conditions]
        }
    );
    eprintln!("all dates rechecked, no implicit waiver for missing conditions");
}

#[test]
fn performance_date_cannot_be_shortened_or_forged() {
    let mut row = law(1, LawStatus::InForce);
    row.valid = window(-1, 2);
    let mut b = book(archive(vec![row]), rules(1));
    refused(
        b.freeze_draft(draft(), &scope(), &[date(2)]).unwrap_err(),
        "operative bundle",
    );
    assert!(b.frozen_version(draft(), date(0)).is_none());
    b.freeze_draft(draft(), &scope(), &[date(1)]).unwrap();
    refused(
        b.freeze_draft(draft(), &scope(), &[]).unwrap_err(),
        "draft already bound",
    );
    let mut citation = b.frozen_version(draft(), date(1)).unwrap().clone();
    citation.instruments.clear();
    refused(current(&b, &citation).unwrap_err(), "operative bundle");
    citation.actions.push(DocketActionId::new(77));
    refused(
        b.historical(&citation, b.current_cut()).unwrap_err(),
        "archived bundle",
    );
}

#[test]
fn verification_refresh_preserves_the_offer() {
    let mut row = law(1, LawStatus::InForce);
    let mut b = book(archive(vec![row.clone()]), rules(1));
    b.freeze_draft(draft(), &scope(), &[date(4)]).unwrap();
    let before = check(&b);
    row.verified_on = date(0);
    advance(&mut b, archive(vec![row]), rules(1), b"re-verified", &[]);
    let after = check(&b);
    assert_eq!(after.verdict, PreflightVerdict::Admissible);
    assert_ne!(after.register_revision, before.register_revision);
    assert_ne!(after.predicates, before.predicates);
    assert_eq!(after.predicates.len(), 2);
    let raced = b.preflight(
        draft(),
        &scope(),
        before.register_revision,
        &after.docket_cursor,
    );
    assert!(matches!(raced.verdict, PreflightVerdict::Suspended { .. }));
    eprintln!("same instrument and terms, fresh dated evidence and predicates");
}
