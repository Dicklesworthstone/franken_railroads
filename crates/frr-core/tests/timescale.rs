//! BD-0345 (frr-877.8 sibling frr-877.9) tests 1–6 and 9–11: time scales and
//! conversion, DR suite case 15 (plan §32.4, r7 DR P-12, PO-DET-7).
//!
//! Expected values come from an independent Python oracle (`datetime` plus
//! `fractions.Fraction`) over the committed IERS `Leap_Second.dat`. Mutants:
//! `mut-dr-p12-clamp` (tests 1–2) and `mut-dr-p12-smear-as-utc` (tests 3–4).
//! Lines `E2E_FIELD key=value` on stdout feed `e2e/m0_dr_case_15.sh`.

use frr_core::ContentHash;
use frr_core::Digest;
use frr_core::refusal::{ExitCode, IntoNativeRefusal, NativeRefusalMapping, RefusalCode, row};
use frr_core::time::scale::{
    CutoffVerdict, LeapSecondTable, LeapTableError, ScaleTables, ScaledReading, UtcLabel,
    WitnessBoundShortfall, cutoff_verdict, exact_elapsed, render_posix, smear_inverse, tai_to_utc,
    to_tai, witness_bound_composition as compose_bound,
};
use frr_core::time::witness::{ClockSource, ClockWitness, SyncPolicyRef};
use frr_core::time::{
    CalendarFault, ConversionPolicy, SmearFunctionId, TimeLabelEvidence, TimeScale, UtcMillis,
};
use std::path::PathBuf;

/// BLAKE3 of the committed copy (b3sum), fetched 2026-12-04, IERS Bulletin C 72.
const IERS_B3: &str = "173a33453905d31df6512c11883dba6f80537effc0fad1caab46b0a31d881382";
/// TAI of 2017-01-01T00:00:00Z in ms since 1970-01-01T00:00:00 TAI (oracle).
const TAI_2017: i64 = 1_483_228_837_000;
const SMEAR: SmearFunctionId = SmearFunctionId::from_registered(1);

fn iers_bytes() -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/core/timescale/Leap_Second.dat");
    std::fs::read(path).expect("committed IERS table")
}

fn table() -> LeapSecondTable {
    let bytes = iers_bytes();
    let t = LeapSecondTable::parse_iers(&bytes).expect("IERS table parses");
    assert_eq!(hex(t.source().as_bytes()), IERS_B3, "pinned table digest");
    t
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn label(text: &str) -> UtcLabel {
    UtcLabel::parse_rfc3339(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn utc(text: &str, policy: Option<ConversionPolicy>) -> ScaledReading {
    ScaledReading {
        label: label(text),
        scale: Some(TimeScale::Utc),
        policy,
    }
}

fn leap_table(t: &LeapSecondTable) -> Option<ConversionPolicy> {
    Some(ConversionPolicy::LeapTable { table: t.source() })
}

fn smeared(
    text: &str,
    scale: Option<TimeScale>,
    policy: Option<ConversionPolicy>,
) -> ScaledReading {
    ScaledReading {
        label: label(text),
        scale,
        policy,
    }
}

fn code_of(fault: CalendarFault) -> RefusalCode {
    match fault.map_refusal() {
        NativeRefusalMapping::Registered(code) => code,
        other => panic!("{fault:?} has no registered code: {other:?}"),
    }
}

/// Test 1: the leap label is staged as `LeapSecond` and refused as an exact instant
/// (RC-531) under `RefuseLeapLabels` or without its pinned table; the refusal is
/// scoped to that record.
#[test]
fn leap_refused_rc531() {
    let t = table();
    let leap = label("2016-12-31T23:59:60Z");
    eprintln!(
        "[leap_refused_rc531] staged {leap:?} as {}",
        leap.to_rfc3339()
    );
    assert!(leap.is_leap(), "second 60 must be staged as leap evidence");
    assert!(matches!(
        leap.evidence(),
        TimeLabelEvidence::LeapSecond { .. }
    ));
    assert_eq!(leap.to_rfc3339(), "2016-12-31T23:59:60.000Z");
    assert_eq!(leap.posix(), Err(CalendarFault::LeapSecondLabel));
    // The same label with a numeric offset names the same UTC leap second.
    assert_eq!(label("2016-12-31T18:59:60-05:00"), leap);

    let refuse = ScaledReading {
        label: leap,
        scale: Some(TimeScale::Utc),
        policy: Some(ConversionPolicy::RefuseLeapLabels),
    };
    let unpinned = utc("2016-12-31T23:59:60Z", leap_table(&t));
    let wrong_table = utc(
        "2016-12-31T23:59:60Z",
        Some(ConversionPolicy::LeapTable {
            table: ContentHash::hash(b"some other table"),
        }),
    );
    let with_table = ScaleTables { leap: Some(&t) };
    let batch = [
        to_tai(&refuse, &with_table),
        to_tai(&unpinned, &ScaleTables::default()),
        to_tai(&wrong_table, &with_table),
        to_tai(&utc("2016-12-31T23:59:58Z", leap_table(&t)), &with_table),
    ];
    eprintln!("[leap_refused_rc531] batch {batch:?}");
    for r in &batch[..3] {
        assert_eq!(*r, Err(CalendarFault::LeapSecondLabel));
    }
    assert_eq!(
        batch[3].map(|i| i.millis()),
        Ok(TAI_2017 - 3_000),
        "the rest of the batch converts (23:59:58Z is 3 SI s before midnight)"
    );
    let code = code_of(CalendarFault::LeapSecondLabel);
    assert_eq!(code, RefusalCode::RC_531);
    assert_eq!(row(code).and_then(|r| r.exit), Some(ExitCode(8)));
    println!("E2E_FIELD refusal_code={code}");
    println!("E2E_FIELD staged=LeapSecond");
}

/// Test 2: under the pinned IERS table the leap label is one SI second before
/// 2017-01-01T00:00:00Z, 23:59:59Z → 00:00:01Z is exactly 3 SI seconds (2 POSIX
/// seconds), and the POSIX rendering of the leap second is flagged ambiguous.
#[test]
fn leap_converted_tai() {
    let t = table();
    let tables = ScaleTables { leap: Some(&t) };
    let leap = to_tai(&utc("2016-12-31T23:59:60Z", leap_table(&t)), &tables).expect("converts");
    let midnight = to_tai(&utc("2017-01-01T00:00:00Z", leap_table(&t)), &tables).unwrap();
    eprintln!("[leap_converted_tai] leap {leap:?} midnight {midnight:?}");
    assert_eq!(midnight.millis(), TAI_2017);
    assert_eq!(leap.millis(), TAI_2017 - 1_000);
    assert!(leap.is_exact());
    let elapsed = exact_elapsed(
        &utc("2016-12-31T23:59:59Z", leap_table(&t)),
        &utc("2017-01-01T00:00:01Z", leap_table(&t)),
        &tables,
    );
    let posix = label("2017-01-01T00:00:01Z").posix().unwrap().get()
        - label("2016-12-31T23:59:59Z").posix().unwrap().get();
    eprintln!("[leap_converted_tai] SI elapsed {elapsed:?} ms, POSIX difference {posix} ms");
    assert_eq!(elapsed, Ok(3_000));
    assert_eq!(posix, 2_000);
    let rendering = render_posix(leap, &t).unwrap();
    assert!(
        rendering.ambiguous,
        "the POSIX rendering of a leap second is ambiguous"
    );
    assert_eq!(rendering.at, label("2016-12-31T23:59:59Z").posix().unwrap());
    assert!(!render_posix(midnight, &t).unwrap().ambiguous);
    assert_eq!(
        tai_to_utc(leap.millis(), &t).unwrap().to_rfc3339(),
        "2016-12-31T23:59:60.000Z"
    );
    // A POSIX-ms reading inside the repeated second cannot be placed exactly.
    let posix_reading = ScaledReading {
        label: label("2016-12-31T23:59:59.500Z"),
        scale: Some(TimeScale::PosixMs),
        policy: leap_table(&t),
    };
    assert_eq!(
        to_tai(&posix_reading, &tables),
        Err(CalendarFault::AmbiguousLocalTime)
    );
    println!("E2E_FIELD tai_ms={}", leap.millis());
    println!("E2E_FIELD si_elapsed_ms={}", elapsed.unwrap());
}

/// Test 3: the smeared stamp 2017-01-01T00:00:00.300 inverts to UTC 23:59:60.800,
/// 0.2 s before the midnight cutoff, within the inverse's 3,473 ns bound; read as
/// plain UTC it would look 0.3 s late.
#[test]
fn smear_declared() {
    let t = table();
    let tables = ScaleTables { leap: Some(&t) };
    let (utc_label, bound_ns) = smear_inverse(
        label("2017-01-01T00:00:00.300Z").posix().unwrap(),
        SMEAR,
        &t,
    )
    .unwrap();
    eprintln!(
        "[smear_declared] inverse {} bound {bound_ns} ns",
        utc_label.to_rfc3339()
    );
    assert_eq!(utc_label.to_rfc3339(), "2016-12-31T23:59:60.800Z");
    assert_eq!(bound_ns, 3_473);
    let reading = smeared(
        "2017-01-01T00:00:00.300Z",
        Some(TimeScale::Smeared { function: SMEAR }),
        Some(ConversionPolicy::SmearInverse {
            function: SMEAR,
            table: t.source(),
        }),
    );
    let cutoff = utc("2017-01-01T00:00:00Z", leap_table(&t));
    let tai = to_tai(&reading, &tables).unwrap();
    assert_eq!((tai.millis(), tai.residual_ns()), (TAI_2017 - 200, 3_473));
    let verdict = cutoff_verdict(&reading, &cutoff, &tables);
    let as_utc = cutoff_verdict(
        &utc("2017-01-01T00:00:00.300Z", leap_table(&t)),
        &cutoff,
        &tables,
    );
    eprintln!("[smear_declared] verdict {verdict:?}; the same stamp as plain UTC {as_utc:?}");
    assert_eq!(verdict, CutoffVerdict::Before);
    assert_eq!(as_utc, CutoffVerdict::AtOrAfter);
    // Away from the boundary the inverse is exact: 18:00 and 06:00 on the smeared clock.
    let at = |s: &str| smear_inverse(label(s).posix().unwrap(), SMEAR, &t).unwrap();
    assert_eq!(
        at("2016-12-31T18:00:00Z").0.to_rfc3339(),
        "2016-12-31T18:00:00.250Z"
    );
    assert_eq!(
        at("2017-01-01T06:00:00Z").0.to_rfc3339(),
        "2017-01-01T05:59:59.750Z"
    );
    assert_eq!(at("2017-01-01T06:00:00Z").1, 0);
    // A smeared clock never shows second 60, and an inexact inverse is not an exact elapsed.
    assert_eq!(
        exact_elapsed(&reading, &cutoff, &tables),
        Err(CalendarFault::UndeclaredScale)
    );
    println!("E2E_FIELD utc={}", utc_label.to_rfc3339());
    println!("E2E_FIELD bound_ns={bound_ns}");
    println!("E2E_FIELD verdict={verdict:?}");
}

/// Test 4: the same stamp with no smear declared stays `Unresolved`, never "late"
/// and never "exact UTC"; a smeared scale under any policy but its `SmearInverse`
/// is unresolved too.
#[test]
fn smear_undeclared() {
    let t = table();
    let tables = ScaleTables { leap: Some(&t) };
    let cutoff = utc("2017-01-01T00:00:00Z", leap_table(&t));
    let undeclared = smeared("2017-01-01T00:00:00.300Z", None, None);
    let wrong_policy = smeared(
        "2017-01-01T00:00:00.300Z",
        Some(TimeScale::Smeared { function: SMEAR }),
        Some(ConversionPolicy::RefuseLeapLabels),
    );
    let unregistered = smeared(
        "2017-01-01T00:00:00.300Z",
        Some(TimeScale::Smeared {
            function: SmearFunctionId::from_registered(99),
        }),
        Some(ConversionPolicy::SmearInverse {
            function: SmearFunctionId::from_registered(99),
            table: t.source(),
        }),
    );
    let verdicts =
        [&undeclared, &wrong_policy, &unregistered].map(|r| cutoff_verdict(r, &cutoff, &tables));
    eprintln!("[smear_undeclared] verdicts {verdicts:?}");
    assert_eq!(verdicts, [CutoffVerdict::Unresolved; 3]);
    assert_eq!(
        to_tai(&undeclared, &tables),
        Err(CalendarFault::UndeclaredScale)
    );
    assert_eq!(
        to_tai(&wrong_policy, &tables),
        Err(CalendarFault::UndeclaredScale)
    );
    println!("E2E_FIELD verdict={:?}", verdicts[0]);
}

/// Test 5 (green control): an ordinary 2026 interval on `PosixMs` under a
/// `NoLeapInSupport` covering it is exact; `PosixMs` stays the default scale.
#[test]
fn no_leap_control() {
    let t = table();
    let support = Some(ConversionPolicy::NoLeapInSupport {
        from: UtcMillis::new(1_767_225_600_000),
        to: UtcMillis::new(1_798_761_600_000),
    });
    let posix = |s: &str| ScaledReading {
        label: label(s),
        scale: Some(TimeScale::PosixMs),
        policy: support,
    };
    let (a, b) = (
        posix("2026-03-01T00:00:00Z"),
        posix("2026-03-02T06:30:00.250Z"),
    );
    let without_table = exact_elapsed(&a, &b, &ScaleTables::default());
    let with_table = exact_elapsed(&a, &b, &ScaleTables { leap: Some(&t) });
    eprintln!("[no_leap_control] elapsed {without_table:?} / {with_table:?}");
    assert_eq!(without_table, Ok(109_800_250));
    assert_eq!(with_table, Ok(109_800_250));
    assert_eq!(TimeScale::default(), TimeScale::PosixMs);
    // A support that contains a leap boundary is refused once the table shows it.
    let bad_support = Some(ConversionPolicy::NoLeapInSupport {
        from: label("2016-12-31T00:00:00Z").posix().unwrap(),
        to: label("2017-01-02T00:00:00Z").posix().unwrap(),
    });
    let across = |s: &str| ScaledReading {
        label: label(s),
        scale: Some(TimeScale::PosixMs),
        policy: bad_support,
    };
    assert_eq!(
        exact_elapsed(
            &across("2016-12-31T23:59:59Z"),
            &across("2017-01-01T00:00:01Z"),
            &ScaleTables { leap: Some(&t) }
        ),
        Err(CalendarFault::UndeclaredScale)
    );
    println!("E2E_FIELD elapsed_ms={}", without_table.unwrap());
}

/// Test 6: an exact elapsed request on an undeclared scale inside a batch of valid
/// requests is RC-530 for that record; the rest of the batch still converts.
#[test]
fn undeclared_rc530() {
    let t = table();
    let tables = ScaleTables { leap: Some(&t) };
    let lt = leap_table(&t);
    let undeclared = |s: &str| ScaledReading {
        label: label(s),
        scale: None,
        policy: None,
    };
    let batch = [
        (
            utc("2016-12-31T23:59:59Z", lt),
            utc("2017-01-01T00:00:01Z", lt),
        ),
        (
            undeclared("2026-05-01T00:00:00Z"),
            undeclared("2026-05-01T01:00:00Z"),
        ),
        (
            utc("2026-05-01T00:00:00Z", lt),
            utc("2026-05-01T01:00:00Z", lt),
        ),
        (
            ScaledReading {
                label: label("2026-05-01T00:00:00Z"),
                scale: Some(TimeScale::Utc),
                policy: None,
            },
            utc("2026-05-01T01:00:00Z", lt),
        ),
    ];
    let results: Vec<_> = batch
        .iter()
        .map(|(a, b)| exact_elapsed(a, b, &tables))
        .collect();
    eprintln!("[undeclared_rc530] {results:?}");
    assert_eq!(
        results,
        [
            Ok(3_000),
            Err(CalendarFault::UndeclaredScale),
            Ok(3_600_000),
            Err(CalendarFault::UndeclaredScale)
        ]
    );
    let code = code_of(CalendarFault::UndeclaredScale);
    assert_eq!(code, RefusalCode::RC_530);
    assert_eq!(row(code).and_then(|r| r.exit), Some(ExitCode(8)));
    println!("E2E_FIELD refusal_code={code}");
}

fn witness(
    scale: TimeScale,
    conversion: ConversionPolicy,
    uncertainty_bound_ms: u32,
) -> ClockWitness {
    ClockWitness::new(
        "scale-test-v1".parse().unwrap(),
        ClockSource::HostRealtime {
            sync_policy: SyncPolicyRef::from_digest(Digest::from_bytes([0xaa; 32])),
        },
        scale,
        conversion,
        1,
        uncertainty_bound_ms,
    )
    .expect("valid witness")
}

/// Test 9: a witness bound that omits the conversion uncertainty fails the
/// bound-composition check; one that includes it passes.
#[test]
fn witness_bound_composition() {
    let t = table();
    let smear = (
        TimeScale::Smeared { function: SMEAR },
        ConversionPolicy::SmearInverse {
            function: SMEAR,
            table: t.source(),
        },
    );
    let omits = compose_bound(&witness(smear.0, smear.1, 50), 50);
    let covers = compose_bound(&witness(smear.0, smear.1, 51), 50);
    let exact = compose_bound(
        &witness(
            TimeScale::Utc,
            ConversionPolicy::LeapTable { table: t.source() },
            50,
        ),
        50,
    );
    let refuses = compose_bound(
        &witness(TimeScale::PosixMs, ConversionPolicy::RefuseLeapLabels, 500),
        50,
    );
    eprintln!("[witness_bound_composition] {omits:?} {covers:?} {exact:?} {refuses:?}");
    assert_eq!(
        omits,
        Err(WitnessBoundShortfall::Short {
            required_ms: 51,
            declared_ms: 50
        })
    );
    assert_eq!(covers, Ok(51));
    assert_eq!(exact, Ok(50));
    assert_eq!(refuses, Err(WitnessBoundShortfall::NoExactConversion));
}

/// Test 10: both `CalendarFault` scale variants map through the native-error adapter
/// to registered rows with exit 8.
#[test]
fn fault_mapping_registered() {
    for (fault, code, meaning) in [
        (
            CalendarFault::UndeclaredScale,
            RefusalCode::RC_530,
            "Exact instant supplied on an undeclared time scale.",
        ),
        (
            CalendarFault::LeapSecondLabel,
            RefusalCode::RC_531,
            "Leap-second label supplied without a pinned conversion table.",
        ),
    ] {
        let r = row(code_of(fault)).expect("registered row");
        eprintln!(
            "[fault_mapping_registered] {fault:?} -> {} exit {:?}",
            r.code, r.exit
        );
        assert_eq!(r.code, code);
        assert_eq!(r.exit, Some(ExitCode(8)));
        assert_eq!(r.meaning, meaning);
    }
}

/// Test 11: every leap second of the pinned table converts to the oracle's TAI
/// instant and back (the same values on both reference ISAs); the loader refuses
/// corrupted tables.
#[test]
fn cross_isa() {
    const LEAPS: [(&str, i64); 27] = [
        ("1972-06-30T23:59:60Z", 78_796_810_000),
        ("1972-12-31T23:59:60Z", 94_694_411_000),
        ("1973-12-31T23:59:60Z", 126_230_412_000),
        ("1974-12-31T23:59:60Z", 157_766_413_000),
        ("1975-12-31T23:59:60Z", 189_302_414_000),
        ("1976-12-31T23:59:60Z", 220_924_815_000),
        ("1977-12-31T23:59:60Z", 252_460_816_000),
        ("1978-12-31T23:59:60Z", 283_996_817_000),
        ("1979-12-31T23:59:60Z", 315_532_818_000),
        ("1981-06-30T23:59:60Z", 362_793_619_000),
        ("1982-06-30T23:59:60Z", 394_329_620_000),
        ("1983-06-30T23:59:60Z", 425_865_621_000),
        ("1985-06-30T23:59:60Z", 489_024_022_000),
        ("1987-12-31T23:59:60Z", 567_993_623_000),
        ("1989-12-31T23:59:60Z", 631_152_024_000),
        ("1990-12-31T23:59:60Z", 662_688_025_000),
        ("1992-06-30T23:59:60Z", 709_948_826_000),
        ("1993-06-30T23:59:60Z", 741_484_827_000),
        ("1994-06-30T23:59:60Z", 773_020_828_000),
        ("1995-12-31T23:59:60Z", 820_454_429_000),
        ("1997-06-30T23:59:60Z", 867_715_230_000),
        ("1998-12-31T23:59:60Z", 915_148_831_000),
        ("2005-12-31T23:59:60Z", 1_136_073_632_000),
        ("2008-12-31T23:59:60Z", 1_230_768_033_000),
        ("2012-06-30T23:59:60Z", 1_341_100_834_000),
        ("2015-06-30T23:59:60Z", 1_435_708_835_000),
        ("2016-12-31T23:59:60Z", 1_483_228_836_000),
    ];
    let t = table();
    assert_eq!(t.rows(), 28);
    assert_eq!(t.expires(), UtcMillis::new(1_814_140_800_000));
    let tables = ScaleTables { leap: Some(&t) };
    for (text, tai) in LEAPS {
        let got = to_tai(&utc(text, leap_table(&t)), &tables).map(|i| i.millis());
        assert_eq!(got, Ok(tai), "{text}");
        assert_eq!(
            tai_to_utc(tai, &t).unwrap().to_rfc3339(),
            text.replace("60Z", "60.000Z")
        );
    }
    // No leap second at the end of 2018: second 60 names no instant there.
    assert_eq!(
        to_tai(&utc("2018-12-31T23:59:60Z", leap_table(&t)), &tables),
        Err(CalendarFault::NonexistentLocalTime)
    );
    // Before the table and after its expiry the offset is unknown.
    for text in ["1971-12-31T00:00:00Z", "2027-06-28T00:00:00Z"] {
        assert_eq!(
            to_tai(&utc(text, leap_table(&t)), &tables),
            Err(CalendarFault::OutsideRuleRevision),
            "{text}"
        );
    }
    let text = String::from_utf8(iers_bytes()).unwrap();
    let corrupt =
        |from: &str, to: &str| LeapSecondTable::parse_iers(text.replacen(from, to, 1).as_bytes());
    assert_eq!(
        corrupt("57754.0", "57755.0"),
        Err(LeapTableError::MjdMismatch { line: 41 })
    );
    assert_eq!(
        corrupt("2017       37", "2017       38"),
        Err(LeapTableError::StepNotOneSecond { line: 41 })
    );
    assert_eq!(
        corrupt("File expires on", "File expiry on"),
        Err(LeapTableError::MissingExpiry)
    );
    assert!(matches!(
        UtcLabel::parse_rfc3339("2016-12-31T12:30:60Z"),
        Err(frr_core::time::scale::LabelError::LeapSecondNotAtEndOfUtcDay)
    ));
    assert!(matches!(
        UtcLabel::parse_rfc3339("2017-01-01T00:00:00.3001Z"),
        Err(frr_core::time::scale::LabelError::SubMillisecond)
    ));
}
