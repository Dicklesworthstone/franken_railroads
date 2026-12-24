//! PO-EPI-1. Reconstruct what was knowable, independently of what held.
mod epi;
use frr_claim::*;
use frr_core::{
    ContentHash,
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    lane::LicenceLane,
    time::{AvailabilityWitnessRef, Bound, Bounds, UtcMillis},
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dates {
    effective: i64,
    march: i64,
    september: i64,
    admission: i64,
    holders: [String; 2],
    lag_days: i64,
    expiry_minutes: [i64; 2],
    leg_minutes: [i64; 2],
}
fn dates() -> Dates {
    epi::input("temporal.toml")
}
fn h(id: &str) -> ContentHash {
    ContentHash::hash(id.as_bytes())
}
fn stamp(t: i64) -> UtcMillis {
    UtcMillis::new(t)
}
fn anchor(t: i64) -> AnchorRef {
    AnchorRef::from_digest(ContentHash::hash(&t.to_be_bytes()))
}
fn bracket(lo: i64, hi: i64) -> Bounds<UtcMillis> {
    Bounds::new(Bound::Closed(stamp(lo)), Bound::Open(stamp(hi))).unwrap()
}
fn source(digest: ContentHash, t: i64) -> CutDependency {
    CutDependency {
        digest,
        committed_anchor: anchor(t),
        committed_at: stamp(t),
        kind: DependencyKind::SourceBytes,
        release_bounds: None,
    }
}
fn install(ev: &mut FixtureEvidence, t: i64, cutoff: i64, dep: CutDependency) {
    let eligible = ReadSetRef::from_digest(dep.digest);
    ev.insert_anchor(anchor(t), stamp(t));
    ev.insert_read_set(eligible, [dep.digest].into());
    ev.insert_cut_manifest(
        anchor(t),
        stamp(cutoff),
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor(t),
            eligible,
            dependencies: vec![dep],
        },
    );
}
fn replay(ev: &FixtureEvidence, t: i64) -> (EvidenceCutId, ContentHash) {
    let (cut, id) = resolve(
        &AsOf::new(anchor(t), stamp(t), InformationCut::TwinRecord, None),
        LicenceLane::Open,
        None,
        ev,
    )
    .unwrap();
    let evidence = ev.read_set_members(cut.eligible()).unwrap();
    assert_eq!(evidence.len(), 1);
    (id, *evidence.first().unwrap())
}
fn observed(d: &Dates, lag: bool) -> StateObservationWitness {
    StateObservationWitness {
        old_state_start: stamp(d.march),
        new_state_end: stamp(d.september),
        end_bound: TimeBound::Open,
        lag: lag.then(|| TransitionLagWitness {
            lag_witness: ClaimId::from_digest(h("synthetic bounded-lag witness")),
            max_lag_ms: d.lag_days * 86_400_000,
            single_persistent_transition: true,
        }),
        observation_claim: Some(ClaimId::from_digest(h(&d.holders[1]))),
        publication_window: Some(bracket(d.march, d.september)),
    }
}

#[test]
fn epi_fixture_manifest_stable() {
    epi::verify()
}

#[test]
fn epi1_delayed_rights_before() {
    let d = dates();
    let mut ev = FixtureEvidence::new();
    install(&mut ev, d.march, d.march, source(h(&d.holders[0]), d.march));
    install(
        &mut ev,
        d.september,
        d.september,
        source(h(&d.holders[1]), d.september),
    );
    let (march, old) = replay(&ev, d.march);
    let (sept, new) = replay(&ev, d.september);
    assert_eq!(old, h(epi::expected()["march"].as_str().unwrap()));
    assert_eq!(new, h(epi::expected()["corrected"].as_str().unwrap()));
    assert_ne!((march, old), (sept, new));
    eprintln!("old holder at {march:?}, new extract at {sept:?}");
}

#[test]
fn epi1_delayed_rights_after() {
    let d = dates();
    let mut ev = FixtureEvidence::new();
    install(&mut ev, d.march, d.march, source(h(&d.holders[0]), d.march));
    let before = replay(&ev, d.march);
    let instrument = ClaimId::from_digest(h("operative transfer to South"));
    let mut correction = source(h(&d.holders[1]), d.admission);
    correction.kind = DependencyKind::HumanCorrection;
    install(&mut ev, d.admission, d.admission, correction.clone());
    let valid = Validity::from_witnesses(
        Some(EffectiveInstrumentWitness {
            instrument,
            window: ValidWindow::new(TimeBound::Exact(stamp(d.effective)), TimeBound::Open)
                .unwrap(),
        }),
        Some(observed(&d, true)),
    )
    .unwrap();
    let Validity::Effective {
        window,
        instrument: proof,
    } = valid
    else {
        panic!("expected operative instrument, got {valid:?}")
    };
    assert_eq!(proof, instrument);
    assert_eq!(window.start(), TimeBound::Exact(stamp(1_735_689_600_000)));
    assert_eq!(replay(&ev, d.march), before);
    assert_eq!(
        replay(&ev, d.admission).1,
        h(epi::expected()["corrected"].as_str().unwrap())
    );
    install(&mut ev, d.march, d.march, correction);
    let query = AsOf::new(
        anchor(d.march),
        stamp(d.march),
        InformationCut::TwinRecord,
        None,
    );
    assert_eq!(
        resolve(&query, LicenceLane::Open, None, &ev)
            .unwrap_err()
            .row_name(),
        Some(ROW_INFORMATION_CUT_INELIGIBLE)
    );
    eprintln!(
        "January instrument in October leaves March cut {:?} intact",
        before.0
    );
}

#[test]
fn epi1_delayed_rights_no_instrument() {
    let d = dates();
    let obs = observed(&d, false);
    let got = Validity::from_witnesses(None, Some(obs)).unwrap();
    eprintln!("no lag or instrument, {got:?}");
    assert_eq!(
        got,
        Validity::Observed {
            window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
            lag_witness: obs.observation_claim.unwrap()
        }
    );
}

#[test]
fn epi1_delayed_rights_lag_bound() {
    let d = dates();
    let obs = observed(&d, true);
    let got = Validity::from_witnesses(None, Some(obs)).unwrap();
    let start = TimeBound::between(
        stamp(epi::expected()["lag_onset"].as_integer().unwrap()),
        stamp(d.september),
    )
    .unwrap();
    eprintln!("single persistent change, seven-day limit, {got:?}");
    assert_eq!(
        got,
        Validity::Observed {
            window: ValidWindow::new(start, TimeBound::Open).unwrap(),
            lag_witness: obs.lag.unwrap().lag_witness
        }
    );
}

fn archive(d: &Dates, release: Option<Bounds<UtcMillis>>) -> (FixtureEvidence, AsOf) {
    let mut ev = FixtureEvidence::new();
    let archive = anchor(d.admission);
    let availability = AvailabilityWitnessRef::from_digest(h("dated public copy"));
    let edition = h("historical yard report");
    install(&mut ev, d.admission, d.march, source(edition, d.admission));
    if let Some(released) = release {
        ev.insert_availability_witness(
            availability,
            AvailabilityWitnessRecord {
                archive,
                released,
                covered_inputs: [edition].into(),
            },
        );
    }
    (
        ev,
        AsOf::new(
            archive,
            stamp(d.march),
            InformationCut::PublicHindcast {
                archive,
                availability,
            },
            None,
        ),
    )
}
#[test]
fn epi1_date_only_straddle_unresolved() {
    let d = dates();
    let bounds = bracket(d.march - 43_200_000, d.march + 43_200_000);
    assert_eq!(
        release_eligibility(bounds, stamp(d.march)),
        ReleaseEligibility::Unresolved
    );
    let (ev, q) = archive(&d, Some(bounds));
    let err = resolve(&q, LicenceLane::Open, None, &ev).unwrap_err();
    eprintln!("straddling date: {err}");
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
}

#[test]
fn epi1_late_vintage_served_as_hindcast() {
    let d = dates();
    let (mut ev, q) = archive(&d, Some(bracket(d.effective, d.march)));
    let (cut, id) = resolve(&q, LicenceLane::Open, None, &ev).unwrap();
    assert!(cut.reconstructed_first_known());
    assert_eq!(
        cut.first_known_basis(),
        FirstKnownBasis::ReconstructedFirstKnown
    );
    assert_eq!(cut.as_of(), &q);
    let twin = AsOf::new(q.anchor(), q.cutoff(), InformationCut::TwinRecord, None);
    assert!(resolve(&twin, LicenceLane::Open, None, &ev).is_err());
    let mut late = source(h("historical yard report"), d.admission);
    for kind in [
        DependencyKind::Crosswalk,
        DependencyKind::FittedParameter,
        DependencyKind::LearnedFeature,
        DependencyKind::HumanCorrection,
        DependencyKind::RegimeInput,
    ] {
        late.kind = kind;
        install(&mut ev, d.admission, d.march, late.clone());
        assert_eq!(
            resolve(&q, LicenceLane::Open, None, &ev)
                .unwrap_err()
                .row_name(),
            Some(ROW_INFORMATION_CUT_INELIGIBLE),
            "{kind:?} borrowed a source release"
        );
    }
    install(
        &mut ev,
        d.admission,
        d.march,
        source(h("different edition"), d.admission),
    );
    assert!(resolve(&q, LicenceLane::Open, None, &ev).is_err());
    eprintln!("exact release only, no late transforms or later edition, cut={id:?}");
}

#[test]
fn epi1_hindcast_without_witness_refused() {
    let d = dates();
    let (ev, q) = archive(&d, None);
    let err = resolve(&q, LicenceLane::Open, None, &ev).unwrap_err();
    eprintln!("unwitnessed historical byte: {err}");
    assert_eq!(err.row_name(), Some("Hindcast without witness"));
    assert_eq!(
        i64::from(err.code().unwrap().raw()),
        epi::expected()["missing_hindcast_witness"]
            .as_integer()
            .unwrap()
    );
}

fn minute(n: i64) -> UtcMillis {
    stamp(n * 60_000)
}
fn window(start: i64, end: TimeBound) -> ValidWindow {
    ValidWindow::new(TimeBound::Exact(minute(start)), end).unwrap()
}
fn uncertain(d: &Dates) -> ValidWindow {
    let [lo, hi] = d.expiry_minutes;
    window(0, TimeBound::between(minute(lo), minute(hi)).unwrap())
}
fn at(windows: &[ValidWindow], t: i64) -> Membership {
    let outcome = valid_at(windows, minute(t), anchor(1), &FixtureEvidence::new());
    eprintln!("{windows:?} at minute {t}: {outcome:?}");
    outcome
}

#[test]
fn epi1_membership_censored_expiry() {
    let d = dates();
    let w = uncertain(&d);
    assert_eq!(at(&[w], 599), Membership::Holds);
    assert_eq!(at(&[w], 600), Membership::Unresolved);
    assert_eq!(at(&[w], 660), Membership::Inactive);
}
#[test]
fn epi1_membership_shared_boundary() {
    let [t, u] = dates().expiry_minutes;
    let old = window(0, TimeBound::Exact(minute(t)));
    let new = window(t, TimeBound::Exact(minute(u)));
    assert_eq!(at(&[old], 600), Membership::Inactive);
    assert_eq!(at(&[new], 600), Membership::Holds);
}
#[test]
fn epi1_membership_crossing_leg() {
    let d = dates();
    let [a, b] = d.leg_minutes;
    let leg = HalfOpenCivil::new(minute(a), minute(b)).unwrap();
    let coverage = covers(&[uncertain(&d)], leg, anchor(1), &FixtureEvidence::new());
    eprintln!("09:30–10:30 crosses censored expiry, {coverage:?}");
    assert_eq!(coverage, Membership::Unresolved);
}
#[test]
fn epi1_membership_open_vs_unbounded() {
    let mut ev = FixtureEvidence::new();
    let witness = ClaimId::from_digest(h("continuing right"));
    ev.insert_unbounded_witness(witness, anchor(1));
    let t = minute(dates().expiry_minutes[1]);
    let covered = |bound, a| {
        covers(
            &[window(0, bound)],
            HalfOpenCivil::new(minute(1), t).unwrap(),
            anchor(a),
            &ev,
        )
    };
    assert_eq!(covered(TimeBound::Open, 1), Membership::Unresolved);
    assert_eq!(
        covered(TimeBound::Unbounded { witness }, 1),
        Membership::Holds
    );
    assert_eq!(
        covered(TimeBound::Unbounded { witness }, 2),
        Membership::Unresolved
    );
    eprintln!("only the witnessed continuation at its original anchor covers the leg");
}
#[test]
fn epi1_membership_partial_unresolved() {
    let d = dates();
    let next = window(d.expiry_minutes[1], TimeBound::Exact(minute(720)));
    let pair = [uncertain(&d), next];
    assert_eq!(at(&pair, d.leg_minutes[1]), Membership::Unresolved);
    assert_eq!(at(&pair, 660), Membership::Holds);
}
#[test]
fn epi1_membership_inconsistent_conflicted() {
    let [a, b] = dates().expiry_minutes;
    let invalid =
        ValidWindow::from_raw_bounds(TimeBound::Exact(minute(b)), TimeBound::Exact(minute(a)));
    assert_eq!(at(&[invalid], a), Membership::Conflicted);
}
