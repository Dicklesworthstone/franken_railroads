//! BD-0041.4. Admit and decode the real ledger wire format before every
//! historical query. Instruments and witnesses here are constructed cases.
use super::*;
use frr_net::{
    schema::{
        ChangeKind, Interval, LagAssurance, LagBound, LagBoundId, ObsWitness, SourceContractRef,
    },
    valid_time::{self, InstrumentEvidence},
};

const MARCH: i64 = 59;
const SEPTEMBER: i64 = 243;
fn at(day: i64) -> UtcMillis {
    UtcMillis::new(T0 + day * DAY)
}

#[derive(Default)]
struct Inputs {
    instruments: BTreeMap<InstrumentRef, InstrumentEvidence>,
    lags: BTreeMap<LagBoundId, LagBound>,
}

impl Inputs {
    fn read(&self) -> Evidence<'_> {
        Evidence {
            instruments: &self.instruments,
            lags: &self.lags,
        }
    }
    fn instrument(
        &mut self,
        tag: u8,
        start: Option<TimeBound>,
        end: Option<TimeBound>,
    ) -> ValidBasis {
        let key = InstrumentRef::new(hash(&[b'i', tag]));
        let prev = self.instruments.insert(
            key,
            InstrumentEvidence {
                operative: true,
                start,
                end,
            },
        );
        assert!(prev.is_none());
        ValidBasis::Instrument(key)
    }

    fn reject(&self, bad: NetClaim) -> ValidFault {
        let mut book = Ledger::empty(hash(b"time control"));
        book.admit(vec![claim(80, 7, "holder", 1)], self.read())
            .unwrap();
        let before = book.canonical_bytes();
        let failed = bad.id;
        let error = book
            .admit(vec![claim(81, 8, "holder", 1), bad], self.read())
            .unwrap_err();
        let AdmitFault::ValidTime { claim, fault } = error else {
            panic!("unrelated rejection {error:?}")
        };
        assert_eq!(claim, failed);
        assert_eq!(before, book.canonical_bytes());
        eprintln!("atomic rejection claim={claim:?} fault={fault:?}");
        fault
    }
}

fn stored(book: &Ledger) -> Ledger {
    let bytes = book.canonical_bytes();
    let read = Ledger::from_bytes(&bytes).unwrap();
    assert_eq!(&read, book);
    assert_eq!(read.canonical_bytes(), bytes);
    read
}

fn derived(tag: u8, parent: ClaimId) -> NetClaim {
    let mut c = claim(tag, 7, "holder", 2);
    c.evidence = EvidenceClass::Derived;
    c.provenance = Provenance::new(
        vec![parent],
        vec![],
        None,
        EvidenceCutId::from_digest(hash(b"cut-1")),
        ReadSetRef::from_digest(hash(b"used-1")),
        ReadSetRef::from_digest(hash(b"access-1")),
        vec![],
    );
    c
}

#[test]
fn early_correction_waits_for_retrieval_and_its_ancestors() {
    let old = claim(1, 7, "holder", 1);
    let mut late = superseding(claim(2, 7, "holder", 2), &old);
    late.time.first_known.retrieved_at = at(5);
    let copy = derived(3, late.id);
    let transitive = superseding(derived(4, copy.id), &old);
    let future = claim(5, 7, "holder", 6);
    let ahead = derived(6, future.id);
    let mut book = Ledger::empty(hash(b"late receipt"));
    let inputs = Inputs::default();
    book.admit(
        vec![old.clone(), late, copy, transitive, future, ahead],
        inputs.read(),
    )
    .unwrap();
    let loaded = stored(&book);
    for day in 1..5 {
        assert_eq!(
            loaded
                .current(&twin_record(day))
                .unwrap()
                .iter()
                .map(|c| c.id)
                .collect::<Vec<_>>(),
            vec![old.id],
            "day {day} cannot see a future parent or its descendants"
        );
    }
    let visible = |day| {
        loaded
            .current(&twin_record(day))
            .unwrap()
            .iter()
            .map(|c| c.id)
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(visible(5), [id(2), id(3), id(4)].into());
    assert_eq!(visible(6), [id(2), id(3), id(4), id(5), id(6)].into());
    eprintln!(
        "retrieval at day 5, separate parent known day 6, transitive copies follow both cuts"
    );
}

#[test]
fn raw_contradictory_windows_cannot_commit_an_unreadable_ledger() {
    let mut inputs = Inputs::default();
    let (start, end) = (TimeBound::Exact(at(2)), TimeBound::Exact(at(1)));
    let mut c = claim(1, 7, "holder", 3);
    // Each endpoint separately agrees with its applicable instrument.
    c.time.valid = ValidSpan {
        window: ValidWindow::from_raw_bounds(start, end),
        start_basis: inputs.instrument(1, Some(start), None),
        end_basis: inputs.instrument(2, None, Some(end)),
    };
    assert!(ValidSpan::from_bytes(&c.time.valid.canonical_bytes()).is_err());
    inputs.reject(c);
}

fn witness(day: i64, tag: u8) -> ObsWitness {
    ObsWitness {
        window: Interval::new(at(day), at(day + 1)).unwrap(),
        claim: id(tag),
        contract: SourceContractRef::new(hash(b"dated-state fixture")),
    }
}

fn cap() -> LagBound {
    LagBound {
        id: LagBoundId::new(hash(b"90-day limit")),
        source: release(1).source,
        change: ChangeKind::OwnerChange,
        pairs: 40,
        bound_days: 90,
        assurance: LagAssurance::Enclosing {
            justification: id(95),
        },
        study: id(96),
    }
}

#[test]
fn lag_cannot_repair_reversed_or_repeated_observations() {
    let cap = cap();
    let mut inputs = Inputs::default();
    inputs.lags.insert(cap.id, cap.clone());
    let new = witness(SEPTEMBER, 22);
    // L is long enough to hide the impossible observation chronology.
    for old in [witness(SEPTEMBER + 2, 21), new] {
        let invented = TimeBound::between(
            at(if old == new {
                SEPTEMBER - 90
            } else {
                SEPTEMBER + 2 - 90
            }),
            new.window.end,
        )
        .unwrap();
        let mut c = claim(1, 7, "holder", 300);
        c.time.valid = ValidSpan {
            window: ValidWindow::new(invented, TimeBound::Open).unwrap(),
            start_basis: ValidBasis::LagBounded {
                old,
                new,
                lag: cap.id,
            },
            end_basis: ValidBasis::Unknown,
        };
        assert_eq!(inputs.reject(c), ValidFault::LagBound(Endpoint::Start));
        assert_eq!(
            valid_time::onset(None, Some((old, new, &cap)), None),
            (
                TimeBound::NotAfter(new.window.end),
                ValidBasis::AssertedCurrent { new }
            )
        );
    }
}

#[test]
fn inverted_observation_cannot_supply_a_ceiling() {
    let mut new = witness(MARCH, 35);
    new.window.start = at(MARCH + 2);
    let mut c = claim(1, 7, "holder", 200);
    c.time.valid = ValidSpan {
        window: ValidWindow::new(TimeBound::NotAfter(new.window.end), TimeBound::Open).unwrap(),
        start_basis: ValidBasis::AssertedCurrent { new },
        end_basis: ValidBasis::Unknown,
    };
    assert!(ValidSpan::from_bytes(&c.time.valid.canonical_bytes()).is_err());
    assert_eq!(
        Inputs::default().reject(c),
        ValidFault::Asserted(Endpoint::Start)
    );
    assert_eq!(
        valid_time::onset(None, None, Some(new)),
        (TimeBound::Open, ValidBasis::Unknown)
    );
}

use frr_claim::{
    FixtureEvidence, Membership, StateObservationWitness, TransitionLagWitness, Validity, valid_at,
};
use frr_core::time::{
    CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ZoneRules,
    ZoneRulesId, ZoneTransition,
};

type Bound = (TimeBound, ValidBasis);
const OPEN: Bound = (TimeBound::Open, ValidBasis::Unknown);
const HOUR: i64 = 3_600_000;

fn handoff() -> UtcMillis {
    UtcMillis::new(T0 + 10 * HOUR)
}

fn holder(tag: u8, day: i64, start: Bound, end: Bound) -> NetClaim {
    let mut c = claim(tag, 7, "holder", day);
    c.value = ClaimValue::Exact(NetValue::Text(format!("operator-{tag}")));
    c.additivity = Additivity::NonAdditive;
    c.time.valid = ValidSpan {
        window: ValidWindow::new(start.0, end.0).unwrap(),
        start_basis: start.1,
        end_basis: end.1,
    };
    let mut march = release(31);
    march.published = Some(CivilDate::new(2026, 3, 1).unwrap());
    let mut september = release(32);
    september.published = Some(CivilDate::new(2026, 9, 1).unwrap());
    c.time.published = september.published;
    c.time.first_known = FirstKnown {
        last_without: Some(march),
        first_with: september,
        retrieved_at: at(SEPTEMBER + 2),
        reconstructed: false,
    };
    c
}

fn read_back(inputs: &Inputs, rows: Vec<NetClaim>) -> Ledger {
    let mut book = Ledger::empty(hash(b"F-LIN-5"));
    let version = book.admit(rows, inputs.read()).unwrap();
    let loaded = stored(&book);
    for c in loaded.claims_map().values() {
        valid_time::lint(&c.time.valid, inputs.read()).unwrap();
    }
    eprintln!(
        "{} stored claim(s) rechecked, version {version:?}, bytes {}",
        loaded.claims_map().len(),
        hash(&loaded.canonical_bytes())
    );
    loaded
}

fn check_onset(inputs: &Inputs, start: Bound) {
    let c = holder(1, 250, start, OPEN);
    let book = read_back(inputs, vec![c.clone()]);
    let current = book.current(&twin_record(250)).unwrap();
    assert_eq!(current, [&c]);
    let restored = current[0].time.valid;
    assert_eq!((restored.window.start(), restored.start_basis), start);
    let true_instant = handoff();
    let contains = match restored.window.start() {
        TimeBound::Exact(t) => t == true_instant,
        TimeBound::Between {
            not_before,
            not_after,
        } => not_before <= true_instant && true_instant <= not_after,
        TimeBound::NotAfter(t) => true_instant <= t,
        TimeBound::Open => true,
        _ => false,
    };
    assert!(
        contains,
        "F-LIN-5 truth {true_instant:?} outside {restored:?}"
    );
    eprintln!("Jan 1 10:00 included by {start:?}");
}

#[test]
fn flin5_base_notafter_sep() {
    let new = witness(SEPTEMBER, 23);
    let derived = valid_time::onset(None, None, Some(new));
    assert_eq!(
        derived,
        (
            TimeBound::NotAfter(at(SEPTEMBER + 1)),
            ValidBasis::AssertedCurrent { new }
        )
    );
    assert!(handoff() < at(MARCH));
    check_onset(&Inputs::default(), derived);
}

#[test]
fn flin5_base_metadata_open() {
    let derived = valid_time::onset(None, None, None);
    assert_eq!(derived, OPEN);
    let c = holder(1, 250, derived, OPEN);
    let known = &c.time.first_known;
    let date = |month| Some(CivilDate::new(2026, month, 1).unwrap());
    assert_eq!(known.last_without.as_ref().unwrap().published, date(3));
    assert_eq!(known.first_with.published, date(9));
    assert_eq!(known.retrieved_at, at(SEPTEMBER + 2));
    check_onset(&Inputs::default(), derived);
}

fn instrument_onset(inputs: &mut Inputs, bound: TimeBound) -> Bound {
    let basis = inputs.instrument(1, Some(bound), None);
    let ValidBasis::Instrument(key) = basis else {
        unreachable!()
    };
    let start = valid_time::onset(Some((key, bound)), None, Some(witness(SEPTEMBER, 23)));
    assert_eq!(start, (bound, basis));
    start
}

#[test]
fn flin5_instrument_exact() {
    let mut inputs = Inputs::default();
    let start = instrument_onset(&mut inputs, TimeBound::Exact(handoff()));
    check_onset(&inputs, start);
    inputs.instruments.values_mut().next().unwrap().operative = false;
    assert_eq!(
        inputs.reject(holder(1, 250, start, OPEN)),
        ValidFault::Instrument(Endpoint::Start)
    );
}

#[test]
fn flin5_date_only_between() {
    // The operation starts its workday at 06:00. A civil instrument does
    // not. This fixture moves the clocks forward at 02:00 on March 8.
    let zone = ZoneRulesId::new("America/Chicago").unwrap();
    let rules = PinnedZoneRules::new(
        hash(b"fixture spring transition"),
        vec![
            ZoneRules::new(
                zone.clone(),
                at(-3),
                at(100),
                -6 * 3600,
                vec![ZoneTransition {
                    at: UtcMillis::new(at(66).get() + 8 * HOUR),
                    seconds_east: -5 * 3600,
                }],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(6, 0, 0, 0).unwrap(),
        LocalResolution::RequireOffset,
    );
    let day =
        |m, d| valid_time::instrument_day(CivilDate::new(2026, m, d).unwrap(), &rules, &calendar);
    let january = day(1, 1).unwrap();
    assert_eq!(
        january,
        TimeBound::between(
            UtcMillis::new(T0 + 6 * HOUR),
            UtcMillis::new(T0 + 30 * HOUR)
        )
        .unwrap()
    );
    assert_eq!(
        day(3, 8).unwrap(),
        TimeBound::between(
            UtcMillis::new(at(66).get() + 6 * HOUR),
            UtcMillis::new(at(67).get() + 5 * HOUR)
        )
        .unwrap()
    );
    assert!(
        day(9, 1).is_err(),
        "no extrapolation beyond the rule revision"
    );
    let mut inputs = Inputs::default();
    let start = instrument_onset(&mut inputs, january);
    check_onset(&inputs, start);
    assert_eq!(
        inputs.reject(holder(1, 250, (TimeBound::Exact(handoff()), start.1), OPEN)),
        ValidFault::InstrumentBound(Endpoint::Start)
    );
}

#[test]
fn flin5_enclosing_lag_between() {
    let (old, new) = (witness(MARCH, 22), witness(SEPTEMBER, 23));
    let cap = cap();
    let start = valid_time::onset(None, Some((old, new, &cap)), None);
    let expected = TimeBound::between(at(MARCH - 90), at(SEPTEMBER + 1)).unwrap();
    assert_eq!(
        start,
        (
            expected,
            ValidBasis::LagBounded {
                old,
                new,
                lag: cap.id
            }
        )
    );
    let gauge = Validity::from_witnesses(
        None,
        Some(StateObservationWitness {
            old_state_start: old.window.start,
            new_state_end: new.window.end,
            end_bound: TimeBound::Open,
            lag: Some(TransitionLagWitness {
                lag_witness: cap.study,
                max_lag_ms: 90 * DAY,
                single_persistent_transition: true,
            }),
            observation_claim: Some(new.claim),
            publication_window: None,
        }),
    )
    .unwrap();
    assert!(matches!(gauge,Validity::Observed{window,..} if window.start()==start.0));
    let mut inputs = Inputs::default();
    inputs.lags.insert(cap.id, cap);
    check_onset(&inputs, start);
}

#[test]
fn lint_every_claim() {
    let mut inputs = Inputs::default();
    let exact = instrument_onset(&mut inputs, TimeBound::Exact(handoff()));
    let dated = valid_time::onset(None, None, Some(witness(SEPTEMBER, 23)));
    let book = read_back(
        &inputs,
        vec![
            holder(1, 250, OPEN, OPEN),
            holder(2, 251, dated, OPEN),
            holder(3, 252, exact, OPEN),
        ],
    );
    let violations = |ledger: &Ledger| {
        ledger
            .claims_map()
            .values()
            .filter_map(|claim| {
                valid_time::lint(&claim.time.valid, inputs.read())
                    .err()
                    .map(|fault| (claim.id, fault))
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(book.claims_map().len(), 3);
    assert!(violations(&book).is_empty());
    assert_eq!(frr_net::ledger::audit(&book, inputs.read()), Ok(()));
    let mut planted = book.clone();
    let bad = planted.claims_map_mut().get_mut(&id(3)).unwrap();
    bad.time.valid.start_basis = ValidBasis::Unknown;
    let expected = ValidFault::Unknown(Endpoint::Start);
    assert_eq!(inputs.reject(bad.clone()), expected);
    assert_eq!(violations(&planted), vec![(id(3), expected)]);
    assert_eq!(
        frr_net::ledger::audit(&planted, inputs.read()),
        Err(frr_net::ledger::AuditFault::ClaimTime {
            claim: id(3),
            fault: expected
        })
    );
    eprintln!(
        "all three fixture claims linted, bad basis distinguished after storage and on input"
    );
}

#[test]
fn historical_cut_before_after() {
    let mut book = Ledger::empty(hash(b"record anchor"));
    let mut inputs = Inputs::default();
    let observed = valid_time::onset(None, None, Some(witness(SEPTEMBER, 23)));
    let initial = holder(1, 250, observed, OPEN);
    let before = book.admit(vec![initial.clone()], inputs.read()).unwrap();
    let before_bytes = book.canonical_bytes();
    let exact = instrument_onset(&mut inputs, TimeBound::Exact(handoff()));
    let mut revised = superseding(holder(2, 300, exact, OPEN), &initial);
    revised.value = initial.value.clone();
    let after = book.admit(vec![revised.clone()], inputs.read()).unwrap();
    assert_ne!(before.root, after.root);
    assert_eq!(before.seq + 1, after.seq);
    let earlier = Ledger::from_bytes(&before_bytes).unwrap();
    let now = stored(&book);
    for cut in [249, 250, 299] {
        let at = twin_record(cut);
        assert_eq!(now.current(&at).unwrap(), earlier.current(&at).unwrap());
    }
    assert!(now.current(&twin_record(249)).unwrap().is_empty());
    assert_eq!(now.current(&twin_record(299)).unwrap(), [&initial]);
    assert_eq!(now.current(&twin_record(300)).unwrap(), [&revised]);
    assert_eq!(now.claims_map()[&id(1)], initial);
    assert_eq!(earlier.version(), before);
    assert_eq!(now.version(), after);
    eprintln!(
        "FRR_NET_TWIN_V1 {} {} {} {}",
        before.seq, before.root, after.seq, after.root
    );
    eprintln!(
        "F-LIN-5 before={before:?} after={after:?} observed={observed:?} corrected={exact:?}"
    );
}

#[test]
fn endpoint_1000_handoff_round_trip() {
    let mut inputs = Inputs::default();
    let active = TimeBound::Exact(at(0));
    let boundary = TimeBound::Exact(handoff());
    let end = TimeBound::Unbounded { witness: id(33) };
    let a = inputs.instrument(1, Some(active), Some(boundary));
    let b = inputs.instrument(2, Some(boundary), Some(end));
    let loaded = read_back(
        &inputs,
        vec![
            holder(1, 250, (active, a), (boundary, a)),
            holder(2, 250, (boundary, b), (end, b)),
        ],
    );
    let cut = twin_record(300);
    let pair = loaded.current(&cut).unwrap();
    assert_eq!(pair.len(), 2);
    let (first, next) = (
        &loaded.claims_map()[&id(1)].time.valid,
        &loaded.claims_map()[&id(2)].time.valid,
    );
    assert_eq!(first.end_basis, a);
    assert_eq!(next.start_basis, b);
    assert_eq!(next.window.end(), end);
    assert_eq!(first.window.end(), next.window.start());
    let mut evidence = FixtureEvidence::new();
    evidence.insert_unbounded_witness(id(33), cut.anchor());
    let holding = |time| {
        pair.iter()
            .filter(|c| {
                valid_at(&[c.time.valid.window], time, cut.anchor(), &evidence) == Membership::Holds
            })
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(holding(UtcMillis::new(handoff().get() - 1)), vec![id(1)]);
    assert_eq!(holding(handoff()), vec![id(2)]);
    assert_eq!(holding(at(20)), vec![id(2)]);
    assert_eq!(
        valid_at(
            &[next.window],
            at(20),
            AnchorRef::from_digest(hash(b"not the witness anchor")),
            &evidence
        ),
        Membership::Unresolved
    );
    eprintln!(
        "10:00 half-open handoff, predecessor inactive, successor holds only with its unbounded witness"
    );
}

#[test]
fn endpoint_instrument_start_observed_end() {
    let mut inputs = Inputs::default();
    let start = instrument_onset(&mut inputs, TimeBound::Exact(handoff()));
    let proof = witness(SEPTEMBER, 23);
    let end = (
        TimeBound::NotAfter(proof.window.end),
        ValidBasis::AssertedCurrent { new: proof },
    );
    let book = read_back(&inputs, vec![holder(1, 250, start, end)]);
    let restored = book.current(&twin_record(250)).unwrap()[0].time.valid;
    assert_eq!((restored.window.start(), restored.start_basis), start);
    assert_eq!((restored.window.end(), restored.end_basis), end);
    let at_cut = |when| {
        valid_at(
            &[restored.window],
            when,
            twin_record(250).anchor(),
            &FixtureEvidence::new(),
        )
    };
    assert_eq!(at_cut(at(0)), Membership::Inactive);
    assert_eq!(at_cut(at(1)), Membership::Unresolved);
    assert_eq!(at_cut(proof.window.end), Membership::Inactive);
    eprintln!("independent restored bases {restored:?}");
}

#[test]
fn release_dates_between() {
    let fabricated = TimeBound::between(at(MARCH), at(SEPTEMBER)).unwrap();
    assert!(handoff() < at(MARCH));
    let bad = holder(1, 250, (fabricated, ValidBasis::Unknown), OPEN);
    assert_eq!(
        Inputs::default().reject(bad),
        ValidFault::Unknown(Endpoint::Start)
    );
}

#[test]
fn statistical_lag_encloses() {
    let (old, new) = (witness(MARCH, 22), witness(SEPTEMBER, 23));
    let mut estimate = cap();
    estimate.assurance = LagAssurance::StatisticalEstimate {
        quantile_milli: 950,
        n: 40,
        censored: 2,
    };
    let fallback = valid_time::onset(None, Some((old, new, &estimate)), None);
    assert_eq!(fallback.0, TimeBound::NotAfter(new.window.end));
    let fake = (
        TimeBound::between(at(MARCH - 90), new.window.end).unwrap(),
        ValidBasis::LagBounded {
            old,
            new,
            lag: estimate.id,
        },
    );
    let mut inputs = Inputs::default();
    inputs.lags.insert(estimate.id, estimate);
    assert_eq!(
        inputs.reject(holder(1, 250, fake, OPEN)),
        ValidFault::NotEnclosing(Endpoint::Start)
    );
}

#[test]
fn publication_in_valid() {
    let mut c = holder(1, 250, OPEN, OPEN);
    let published = c.time.published.unwrap().start_of_day().unwrap();
    assert_eq!(published, at(SEPTEMBER));
    c.time.valid.window = ValidWindow::new(TimeBound::Exact(published), TimeBound::Open).unwrap();
    assert_eq!(
        Inputs::default().reject(c),
        ValidFault::Unknown(Endpoint::Start)
    );
}

#[test]
fn single_basis_both_ends() {
    let mut inputs = Inputs::default();
    let start = instrument_onset(&mut inputs, TimeBound::Exact(handoff()));
    let new = witness(SEPTEMBER, 23);
    let end = TimeBound::NotAfter(new.window.end);
    let plant = holder(1, 250, start, (end, start.1));
    assert_eq!(
        inputs.reject(plant),
        ValidFault::InstrumentBound(Endpoint::End)
    );
    let copied = ValidBasis::AssertedCurrent { new };
    let other = holder(2, 250, (start.0, copied), (end, copied));
    assert_eq!(inputs.reject(other), ValidFault::Asserted(Endpoint::Start));
}
