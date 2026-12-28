//! BD-0036 A3 (plan §12.6 A3, §12.5, PO-NET-7): test 8 `a3_lint_cases`, on the
//! plan's C-B1-01 counterexample. The true onset is 2026-01-01. A March extract
//! still shows the old holder, and a September extract first shows the new one.

use std::collections::BTreeMap;

use frr_core::{ContentHash, ids::ClaimId, lane::SrcId, time::UtcMillis};
use frr_net::{
    schema::{
        ChangeKind, InstrumentRef, Interval, LagAssurance, LagBound, LagBoundId, ObsWitness,
        SourceContractRef, TimeBound, ValidBasis, ValidSpan, ValidWindow,
    },
    valid_time::{self, Endpoint, Evidence, InstrumentEvidence, ValidFault},
};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// 2025-12-01, 2026-01-01, 2026-03-01, 2026-03-15, 2026-09-01, 2026-09-15 and
/// 2026-12-01, 00:00 UTC.
const DEC1_2025: i64 = 1_764_547_200_000;
const JAN1: i64 = 1_767_225_600_000;
const MAR1: i64 = 1_772_323_200_000;
const MAR15: i64 = MAR1 + 14 * DAY;
const SEP1: i64 = 1_788_220_800_000;
const SEP15: i64 = SEP1 + 14 * DAY;
const DEC1: i64 = SEP1 + 91 * DAY;

fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}

/// A one-day dated observation under a source contract.
fn witness(day: i64, label: &[u8]) -> ObsWitness {
    ObsWitness {
        window: Interval::new(UtcMillis::new(day), UtcMillis::new(day + DAY)).unwrap(),
        claim: ClaimId::from_digest(hash(label)),
        contract: SourceContractRef::new(hash(b"source contract")),
    }
}

fn lag(label: &[u8], assurance: LagAssurance) -> LagBound {
    LagBound {
        id: LagBoundId::new(hash(label)),
        source: SrcId::new("SRC-NA-001").unwrap(),
        change: ChangeKind::OwnerChange,
        pairs: 40,
        bound_days: 90,
        assurance,
        study: ClaimId::from_digest(hash(b"lag study")),
    }
}

fn between(a: i64, b: i64) -> TimeBound {
    TimeBound::Between {
        not_before: UtcMillis::new(a),
        not_after: UtcMillis::new(b),
    }
}

fn contains(bound: TimeBound, t: i64) -> bool {
    match bound {
        TimeBound::Exact(x) => x.get() == t,
        TimeBound::Between {
            not_before,
            not_after,
        } => not_before.get() <= t && t <= not_after.get(),
        TimeBound::NotAfter(x) => t <= x.get(),
        TimeBound::NotBefore(x) => x.get() <= t,
        TimeBound::Open | TimeBound::Unbounded { .. } => true,
    }
}

#[test]
fn a3_lint_cases() {
    let old = witness(MAR1, b"march extract, old holder");
    let new = witness(SEP1, b"september extract, new holder");
    let next = witness(DEC1, b"december extract, next holder");
    let enclosing = lag(
        b"enclosing lag",
        LagAssurance::Enclosing {
            justification: ClaimId::from_digest(hash(b"lag justification")),
        },
    );
    let estimate = lag(
        b"fitted lag",
        LagAssurance::StatisticalEstimate {
            quantile_milli: 950,
            n: 40,
            censored: 2,
        },
    );
    let stated = InstrumentRef::new(hash(b"instrument, stated 10:00 instant"));
    let dated = InstrumentRef::new(hash(b"instrument, date only"));
    let lapsed = InstrumentRef::new(hash(b"instrument, not operative"));
    let ten_am = TimeBound::Exact(UtcMillis::new(JAN1 + 10 * HOUR));
    // Gauge's calendar resolution of the civil date 2026-01-01 in a UTC-5 zone.
    let civil_day = between(JAN1 + 5 * HOUR, JAN1 + 29 * HOUR);
    let instrument = |operative, start| InstrumentEvidence {
        operative,
        start: Some(start),
        end: None,
    };
    let instruments = BTreeMap::from([
        (stated, instrument(true, ten_am)),
        (dated, instrument(true, civil_day)),
        (lapsed, instrument(false, ten_am)),
    ]);
    let lags = BTreeMap::from([
        (enclosing.id, enclosing.clone()),
        (estimate.id, estimate.clone()),
    ]);
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let open = (TimeBound::Open, ValidBasis::Unknown);
    let check = |start: (TimeBound, ValidBasis), end: (TimeBound, ValidBasis)| {
        let span = ValidSpan {
            window: ValidWindow::new(start.0, end.0).unwrap(),
            start_basis: start.1,
            end_basis: end.1,
        };
        let verdict = valid_time::lint(&span, evidence);
        eprintln!("start {start:?}, end {end:?}: {verdict:?}");
        verdict
    };
    let asserted = ValidBasis::AssertedCurrent { new };
    let lag_basis = |lag: &LagBound| ValidBasis::LagBounded {
        old,
        new,
        lag: lag.id,
    };

    // 1. Instrument `Exact`: the instrument outranks the witnesses; accepted.
    let onset = valid_time::onset(
        Some((stated, ten_am)),
        Some((old, new, &enclosing)),
        Some(new),
    );
    assert_eq!(onset, (ten_am, ValidBasis::Instrument(stated)));
    assert_eq!(check(onset, open), Ok(()));
    assert_eq!(
        check((ten_am, ValidBasis::Instrument(lapsed)), open),
        Err(ValidFault::Instrument(Endpoint::Start))
    );

    // 2. A date-only instrument gives the calendar-resolved `Between`; accepted.
    // It establishes no instant.
    assert_eq!(
        check((civil_day, ValidBasis::Instrument(dated)), open),
        Ok(())
    );
    assert_eq!(
        check((ten_am, ValidBasis::Instrument(dated)), open),
        Err(ValidFault::InstrumentBound(Endpoint::Start))
    );

    // 3. `LagBounded` with a `StatisticalEstimate` lag: rejected. With an
    // enclosing 90-day lag, `Between(a − L, b)` holds the true date; with the
    // fitted lag, onset falls back to the September witness.
    let lagged = between(DEC1_2025, SEP1 + DAY);
    assert_eq!(
        check((lagged, lag_basis(&estimate)), open),
        Err(ValidFault::NotEnclosing(Endpoint::Start))
    );
    let onset = valid_time::onset(None, Some((old, new, &enclosing)), None);
    assert_eq!(onset, (lagged, lag_basis(&enclosing)));
    assert_eq!(check(onset, open), Ok(()));
    assert!(contains(lagged, JAN1));
    assert_eq!(
        valid_time::onset(None, Some((old, new, &estimate)), None),
        (TimeBound::NotAfter(UtcMillis::new(SEP1 + DAY)), asserted)
    );
    // The old rule, `Between(Mar, Sep)`, excludes the true date and fails.
    let reporting = between(MAR1, SEP1 + DAY);
    assert!(!contains(reporting, JAN1));
    assert_eq!(
        check((reporting, lag_basis(&enclosing)), open),
        Err(ValidFault::LagBound(Endpoint::Start))
    );
    let unknown_lag = ValidBasis::LagBounded {
        old,
        new,
        lag: LagBoundId::new(hash(b"unfiled lag")),
    };
    assert_eq!(
        check((lagged, unknown_lag), open),
        Err(ValidFault::UnknownLag(Endpoint::Start))
    );

    // 4. `AssertedCurrent` gives `NotAfter(b)` and nothing else.
    let not_after = TimeBound::NotAfter(UtcMillis::new(SEP1 + DAY));
    assert_eq!(
        valid_time::onset(None, None, Some(new)),
        (not_after, asserted)
    );
    assert_eq!(check((not_after, asserted), open), Ok(()));
    assert!(contains(not_after, JAN1));
    for wrong in [reporting, TimeBound::Exact(UtcMillis::new(SEP1))] {
        assert_eq!(
            check((wrong, asserted), open),
            Err(ValidFault::Asserted(Endpoint::Start))
        );
    }

    // 5. Metadata only: `Open`, and an `Unknown` basis supports nothing else.
    assert_eq!(valid_time::onset(None, None, None), open);
    assert_eq!(check(open, open), Ok(()));
    assert_eq!(
        check((not_after, ValidBasis::Unknown), open),
        Err(ValidFault::Unknown(Endpoint::Start))
    );

    // 6. A publication bracket in `valid` (releases k and k+1 published Mar 15
    // and Sep 15) fits no basis.
    let bracket = between(MAR15, SEP15);
    for (basis, fault) in [
        (ValidBasis::Unknown, ValidFault::Unknown(Endpoint::Start)),
        (lag_basis(&enclosing), ValidFault::LagBound(Endpoint::Start)),
        (asserted, ValidFault::Asserted(Endpoint::Start)),
    ] {
        assert_eq!(check((bracket, basis), open), Err(fault));
    }

    // The r6 endpoint fixture: an instrument start with an observation-bounded
    // end. Each endpoint is checked against its own basis.
    let ended = TimeBound::NotAfter(UtcMillis::new(DEC1 + DAY));
    let ended_by = ValidBasis::AssertedCurrent { new: next };
    assert_eq!(
        check((ten_am, ValidBasis::Instrument(stated)), (ended, ended_by)),
        Ok(())
    );
    assert_eq!(
        check(
            (ten_am, ValidBasis::Instrument(stated)),
            (ended, ValidBasis::Unknown)
        ),
        Err(ValidFault::Unknown(Endpoint::End))
    );
}
