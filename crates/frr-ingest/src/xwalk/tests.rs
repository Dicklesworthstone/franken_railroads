//! Small controlled editions exercise the policy independently of the
//! real workbook and CSV integration tests in tests/xwalk.rs.
use super::*;
use crate::ep724::{Period, PeriodBasis, Revision};
use frr_core::key::Sha256;

fn id(n: u8) -> SnapshotId {
    SnapshotId(Sha256([n; 32]))
}
fn mirror() -> Mirror {
    Mirror::new("SRC-US-043").unwrap()
}

fn edition(primary: bool, weeks: usize, yards: usize) -> Edition {
    let mut readings = Readings::new();
    for i in 0..weeks {
        let date = |n: i64| {
            CivilDate::new(2026, 10, 24)
                .unwrap()
                .checked_add_days(n + i as i64 * 7)
                .unwrap()
        };
        let filing = date(11);
        let days = Days {
            start: date(0),
            end: date(7),
        };
        for n in 0..yards {
            let label = format!("TEST {n:02}");
            let key = CellKey {
                reporter: "CSXT".into(),
                item: 2,
                measure: if primary {
                    "Average Terminal Dwell Time (Excluding Cars on Run Through Trains) (Hours)"
                } else {
                    "Value"
                }
                .into(),
                series: [String::new(), label, String::new()],
                occurrence: 1,
                segment: 1,
                period: Period {
                    basis: PeriodBasis::SaturdayFriday,
                    days,
                },
                kind: ReportKind::Weekly,
                revision: if primary {
                    Revision::Consolidated {
                        through: CivilDate::new(2026, 12, 30).unwrap(),
                        filed: filing,
                    }
                } else {
                    Revision::Mirror { submitted: filing }
                },
            };
            let (s, c) = rows::filing(
                crate::ep724::Ep724Row {
                    key,
                    value: ValueState::Value("12.00".into()),
                    gap: None,
                },
                Clock {
                    filing,
                    explained: true,
                },
            );
            assert!(readings.insert(s, c).is_none());
        }
    }
    let stamp = Stamp {
        snapshot: id(if primary { 1 } else { 2 }),
        parser: Digest::hash(b"test"),
        table: hash("synthetic", readings.iter().collect::<Vec<_>>()).unwrap(),
    };
    Edition { readings, stamp }
}

fn plan() -> Plan {
    Plan::new(id(1), BTreeMap::from([(mirror(), id(2))]))
}
fn freeze(p: Plan, primary: Edition) -> Frame {
    Frame::bind(
        p,
        primary,
        BTreeMap::from([(mirror(), Digest::hash(b"test"))]),
    )
    .unwrap()
}
fn trial(primary: Edition, mut copy: Edition) -> Receipt {
    copy.stamp.table = hash("synthetic", copy.readings.iter().collect::<Vec<_>>()).unwrap();
    freeze(plan(), primary).evaluate(mirror(), copy).unwrap()
}

#[test]
fn frame_frozen_first() {
    assert_eq!(
        compare(None, &CommittedSnapshots::default(), mirror(), id(2)).unwrap_err(),
        Fault::Frame
    );
    let mut p = plan();
    let base = freeze(p.clone(), edition(true, 4, 1));
    p.minimum = NonZeroU16::new(3).unwrap();
    let short = freeze(p, edition(true, 4, 1));
    assert_eq!(base.cut(), short.cut());
    assert_ne!(base.id(), short.id());
    let mut changed = plan();
    changed.mirrors.insert(mirror(), id(5));
    let other = freeze(changed, edition(true, 4, 1));
    assert_ne!(base.id(), other.id());
    assert_ne!(base.cut(), other.cut());
    let mut invalid = plan();
    invalid
        .bounds
        .insert(mirror(), BTreeMap::from([(2, Rational::from_integer(-1))]));
    assert!(matches!(
        Frame::bind(
            invalid,
            edition(true, 1, 1),
            BTreeMap::from([(mirror(), Digest::hash(b"test"))])
        ),
        Err(Fault::Frame)
    ));
    println!(
        "Rejected an absent frame before reading any snapshot. Minimum and cut bind the frame."
    );
}

fn hundred(different: usize) -> Summary {
    let mut copy = edition(false, 4, 25);
    for row in copy.readings.values_mut().take(different) {
        row.value = ValueState::Value("13".into());
    }
    let out = trial(edition(true, 4, 25), copy).report.overall;
    println!("four weeks and 25 terminals {out:?}");
    assert_eq!(out.comparable_weeks, 4);
    assert_eq!(out.counts.comparable, 100);
    assert_eq!(out.counts.divergent, different as u64);
    out
}

#[test]
fn pass_class() {
    assert_eq!(hundred(4).class, Class::Pass);
    assert_eq!(hundred(5).class, Class::Pass);
}

#[test]
fn divergent_class() {
    assert_eq!(hundred(6).class, Class::Divergent);
}

#[test]
fn insufficient_overlap() {
    let r = trial(edition(true, 3, 25), edition(false, 3, 25));
    assert_eq!(r.report.overall.counts.equal, 75);
    assert_eq!(r.report.overall.class, Class::InsufficientOverlap);
    assert_eq!(r.report.overall.comparable_weeks, 3);
    println!("75 matches across only three weeks");
}

#[test]
fn no_legacy_series() {
    let source = Mirror::new(portal::SOURCE).unwrap();
    let mut native = edition(false, 4, 1);
    for (slot, r) in std::mem::take(&mut native.readings) {
        let mut key = r.key;
        key.reporter = "NEW".into();
        key.measure = "Average Terminal Dwell Time".into();
        key.revision = Revision::Portal {
            processed: frr_core::time::UtcMillis::new(10),
        };
        let (slot, row) = rows::published(
            portal::PortalRow {
                key,
                value: r.value,
                gap: r.gap,
                units: r.unit,
                filed: None,
                label: slot.series.label,
            },
            Clock {
                filing: slot.filing,
                explained: true,
            },
            "1",
            "average_terminal_dwell_time",
        );
        native.readings.insert(slot, row);
    }
    native.stamp.table = hash("native", native.readings.iter().collect::<Vec<_>>()).unwrap();
    let frame = Frame::bind(
        Plan::new(id(1), BTreeMap::from([(source, id(2))])),
        edition(true, 0, 0),
        BTreeMap::from([(source, native.stamp.parser)]),
    )
    .unwrap();
    let r = frame.evaluate(source, native).unwrap();
    assert_eq!(r.report.series[0].0.reporter, "NEW");
    assert_eq!(r.report.overall.class, Class::NoLegacySeries);
    assert_eq!(r.report.independent.len(), 4);
    assert_eq!(r.report.series[0].1.class, Class::NoLegacySeries);
    assert_eq!(
        r.substitute(r.report.cut, Digest::hash(b"independent")),
        Err(Fault::Backfill)
    );
    println!("A mirror-only series has four independent records and no substitutable history");
}

#[test]
fn restatements_do_not_inflate_weeks() {
    let same_period = |primary| {
        let mut a = edition(primary, 4, 1);
        let first = a.readings.values().next().unwrap().key.period;
        for r in a.readings.values_mut() {
            r.key.period = first;
        }
        a
    };
    let r = trial(same_period(true), same_period(false));
    assert_eq!(r.report.overall.counts.equal, 4);
    assert_eq!(r.report.overall.comparable_weeks, 1);
    assert_eq!(r.report.overall.class, Class::InsufficientOverlap);
    println!("Four separate filings about one week count as one week");
}

#[test]
fn mixed_reporting_bases_cannot_double_the_sample() {
    let mixed = |primary, weeks| {
        let mut ed = edition(primary, weeks, 2);
        let original = std::mem::take(&mut ed.readings);
        for (mut slot, mut reading) in original {
            if slot.series.label.ends_with('1') {
                reading.key.reporter = "CP".into();
                slot.series.reporter = reading.key.reporter.clone();
                reading.key.period =
                    crate::ep724::period(PeriodBasis::SundaySaturday, slot.filing).unwrap();
            }
            ed.readings.insert(slot, reading);
        }
        ed
    };
    for (weeks, class) in [(3, Class::InsufficientOverlap), (4, Class::Pass)] {
        let receipt = trial(mixed(true, weeks), mixed(false, weeks));
        let report = &receipt.report;
        assert_eq!(report.overall.counts.equal, 2 * weeks as u64);
        assert_eq!(report.overall.comparable_weeks, weeks);
        assert_eq!(report.overall.class, class);
        assert_eq!(report.metrics[&2].comparable_weeks, weeks);
        assert!(
            report
                .series
                .iter()
                .all(|(_, s)| s.comparable_weeks == weeks)
        );
        assert_eq!(
            report
                .rows
                .iter()
                .map(|c| c.primary.key.period.days)
                .collect::<BTreeSet<_>>()
                .len(),
            2 * weeks
        );
    }
    let mut copy = mixed(false, 4);
    for (slot, reading) in &mut copy.readings {
        if slot.series.reporter == "CP" {
            reading.key.period =
                crate::ep724::period(PeriodBasis::SaturdayFriday, slot.filing).unwrap();
        }
    }
    let mismatch = trial(mixed(true, 4), copy);
    assert_eq!(mismatch.report.overall.counts.noncomparable, 4);
    assert!(
        mismatch
            .report
            .rows
            .iter()
            .filter(|c| c.slot.series.reporter == "CP")
            .all(|c| c.reason == Some(Reason::Period))
    );
    println!("Two reporting bases give one weekly observation cycle, never one matching key");
}

#[test]
fn gateway_items_are_counted_outside_railroad_comparisons() {
    let mut primary = edition(true, 4, 1);
    let gateway = edition(true, 4, 1);
    for (mut slot, mut reading) in gateway.readings {
        slot.series.reporter = crate::ep724::CHICAGO.into();
        reading.key.reporter = slot.series.reporter.clone();
        reading.key.measure =
            "Average Daily Number Of Trains Held For Delivery To Chicago by Receiving Carrier"
                .into();
        assert!(primary.readings.insert(slot, reading).is_none());
    }
    let mut p = plan();
    let portal = Mirror::new(portal::SOURCE).unwrap();
    p.mirrors.insert(portal, id(3));
    let versions = p
        .mirrors
        .keys()
        .map(|&m| (m, Digest::hash(m.source().as_bytes())))
        .collect();
    let frame = Frame::bind(p, primary, versions).unwrap();
    assert_eq!(frame.primary.readings.len(), 8);
    for m in [portal, mirror()] {
        let mut copy = edition(false, 4, 1);
        copy.stamp.snapshot = frame.mirrors()[&m];
        let r = frame.evaluate(m, copy).unwrap();
        assert_eq!(r.report.chicago_gateway_cells, 4);
        assert_eq!(r.report.overall.counts.expected, 4);
        assert_eq!(r.report.overall.counts.missing, 0);
        assert_eq!(r.report.series.len(), 1);
    }
    println!(
        "The primary retains all eight observations. Four Chicago item 2 counts cannot measure railroad dwell"
    );
}

#[test]
fn exact_segment_cannot_also_explain_an_absent_segment() {
    let mut primary = edition(true, 1, 1);
    let mut copy = edition(false, 1, 1);
    let (mut slot, mut row) = copy.readings.pop_first().unwrap();
    slot.series.segment = 2;
    row.key.segment = 2;
    copy.readings.insert(slot.clone(), row);
    let mut same = primary.readings.values().next().unwrap().clone();
    same.key.segment = 2;
    primary.readings.insert(slot, same);
    let r = trial(primary, copy);
    assert_eq!(r.report.rows[0].reason, Some(Reason::Absent));
    assert_eq!(r.report.rows[1].status, Status::Equal);
    assert!(r.report.independent.is_empty());
    println!("The only available segment belonged to the second primary");
}

#[test]
fn counts_complete() {
    let mut copy = edition(false, 4, 2);
    let mut it = copy.readings.values_mut();
    it.next().unwrap().value = ValueState::Blank;
    it.next().unwrap().value = ValueState::Missing {
        marker: Some("NR".into()),
    };
    it.next().unwrap().value = ValueState::Zero;
    it.next().unwrap().unit = "minutes".into();
    copy.readings.pop_last();
    let r = trial(edition(true, 4, 2), copy);
    let summary = &r.report.overall;
    assert_eq!(
        summary.counts,
        Counts {
            expected: 8,
            comparable: 4,
            equal: 3,
            divergent: 1,
            missing: 3,
            noncomparable: 1
        }
    );
    assert_eq!(summary.withheld, 2);
    assert_eq!(summary.eligible_primary, 8);
    for s in std::iter::once(summary)
        .chain(r.report.metrics.values())
        .chain(r.report.series.iter().map(|s| &s.1))
    {
        let c = s.counts;
        assert_eq!(c.expected, c.comparable + c.missing + c.noncomparable);
        assert_eq!(c.comparable, c.equal + c.divergent);
    }
    println!(
        "All three partitions include absent yard and distinct blank, NR and zero {summary:?}"
    );
}

#[test]
fn missing_yard_visible() {
    let r = trial(edition(true, 4, 25), edition(false, 4, 24));
    let last = &r.report.series.last().unwrap().1;
    assert_eq!(r.report.overall.counts.equal, 96);
    assert_eq!(last.counts.missing, 4);
    assert_eq!(last.class, Class::InsufficientOverlap);
    for row in &r.report.rows[96..] {
        assert_eq!(r.substitute(r.report.cut, row.id), Err(Fault::Backfill));
    }
    println!("All observed readings agree but the last yard has no coverage {last:?}");
}

#[test]
fn partial_vs_restated() {
    let mut primary = edition(true, 1, 1);
    let gap = Days {
        start: CivilDate::new(2026, 10, 27).unwrap(),
        end: CivilDate::new(2026, 10, 30).unwrap(),
    };
    primary.readings.values_mut().next().unwrap().gap = Some(gap);
    let r = trial(primary, edition(false, 1, 1));
    let row = &r.report.rows[0];
    assert_eq!(row.reason, Some(Reason::Coverage));
    assert_eq!(row.status, Status::Noncomparable);
    assert_eq!(row.primary.gap, Some(gap));
    assert_eq!(row.mirror.as_ref().unwrap().gap, None);
    assert_eq!(row.mirror.as_ref().unwrap().value, row.primary.value);
    assert_eq!(r.digest(), Digest::hash(&r.canonical_bytes().unwrap()));
    println!("Retained both observations of the CSXT outage week and their different coverage");
}

#[test]
fn mutant_cell() {
    let mut b = edition(false, 4, 1);
    b.readings.values_mut().next().unwrap().value = ValueState::Value("12.0001".into());
    let r = trial(edition(true, 4, 1), b);
    assert_eq!(r.report.rows[0].status, Status::Divergent);
    assert_eq!(r.report.overall.counts.divergent, 1);
    println!(
        "A single changed cell was localized to {}",
        r.report.rows[0].id
    );
}

#[test]
fn mutant_unit_x1000() {
    let mut b = edition(false, 1, 2);
    let mut i = b.readings.values_mut();
    i.next().unwrap().value = ValueState::Value("12000".into());
    i.next().unwrap().unit = "millihours".into();
    let r = trial(edition(true, 1, 2), b);
    assert_eq!(r.report.rows[0].status, Status::Divergent);
    assert_eq!(r.report.rows[1].reason, Some(Reason::Unit));
    println!("Thousandfold value drift and unit drift detected separately");
}

#[test]
fn mutant_identity_rename() {
    let mut b = edition(false, 1, 1);
    let (mut s, mut r) = b.readings.pop_first().unwrap();
    s.series.label = "RENAMED".into();
    r.key.series[1] = s.series.label.clone();
    b.readings.insert(s, r);
    let r = trial(edition(true, 1, 1), b);
    assert_eq!(r.report.rows[0].status, Status::Missing);
    assert_eq!(r.report.independent[0].0.series.label, "RENAMED");
    println!("Renamed terminal did not acquire the missing terminal's history");
}

#[test]
fn mutant_missing_series() {
    let r = trial(edition(true, 4, 1), edition(false, 0, 0));
    assert_eq!(r.report.overall.counts.missing, 4);
    assert!(
        r.report
            .rows
            .iter()
            .all(|row| row.reason == Some(Reason::Absent))
    );
    println!("An empty mirror leaves all four keys in the expected population");
}

#[test]
fn mutant_carrier_method() {
    let mut b = edition(false, 1, 1);
    let (mut s, mut r) = b.readings.pop_first().unwrap();
    s.series.segment = 2;
    r.key.segment = 2;
    b.readings.insert(s, r);
    let r = trial(edition(true, 1, 1), b);
    assert_eq!(r.report.rows[0].reason, Some(Reason::Definition));
    assert_eq!(r.report.independent[0].0.series.segment, 2);
    let observations = r.observations().collect::<Vec<_>>();
    assert_eq!(observations, [&r.report.independent[0].1]);
    assert_eq!(r.report.series[1].1.class, Class::NoLegacySeries);
    println!("New definition did not inherit the prior series");
}

#[test]
fn rounding_bound_edge() {
    let mut p = plan();
    p.bounds.insert(
        mirror(),
        BTreeMap::from([(2, Rational::new(1, 200).unwrap())]),
    );
    let frame = freeze(p, edition(true, 1, 3));
    let mut b = edition(false, 1, 3);
    for (r, v) in b
        .readings
        .values_mut()
        .zip(["1.2005E+1", "11.994999", "11.995"])
    {
        r.value = ValueState::Value(v.into());
    }
    let r = frame.evaluate(mirror(), b).unwrap();
    assert_eq!(
        r.report.rows.iter().map(|v| v.status).collect::<Vec<_>>(),
        [Status::Equal, Status::Divergent, Status::Equal]
    );
    assert_eq!(
        amount::within(
            &ValueState::Value("1e-99999999".into()),
            &ValueState::Zero,
            Rational::ZERO
        ),
        Err(Fault::Quantity)
    );
    println!("Inclusive ±0.005, one millionth beyond it and exponent overflow checked exactly");
}

#[test]
fn substitute_only_equal() {
    let mut b = edition(false, 1, 2);
    b.readings.values_mut().next().unwrap().value = ValueState::Value("10".into());
    let r = trial(edition(true, 1, 3), b);
    let cells = &r.report.rows;
    let cut = r.report.cut;
    assert_eq!(r.substitute(cut, cells[0].id), Err(Fault::Backfill));
    assert_eq!(
        r.substitute(cut, cells[1].id).unwrap(),
        cells[1].mirror.as_ref().unwrap()
    );
    assert_eq!(r.substitute(cut, cells[2].id), Err(Fault::Backfill));
    assert_eq!(
        r.substitute(Digest::hash(b"other"), cells[1].id),
        Err(Fault::Backfill)
    );
    println!("Exact approved key resolved. Divergent, missing and foreign-cut keys refused.");
}

#[test]
fn revision_cut_pinned() {
    let mut b = edition(false, 4, 1);
    b.stamp.snapshot = id(3);
    let r = trial(edition(true, 4, 1), b);
    assert_eq!(r.report.overall.counts.noncomparable, 4);
    assert!(
        r.report
            .rows
            .iter()
            .all(|s| s.reason == Some(Reason::Revision))
    );
    println!("Same displayed values at a different observed revision are noncomparable");
}

#[test]
fn denominator_sources() {
    for n in 42..=49 {
        assert!(Mirror::new(&format!("SRC-US-{n:03}")).is_ok());
    }
    for n in [41, 50, 51, 52, 54] {
        assert_eq!(Mirror::new(&format!("SRC-US-{n:03}")), Err(Fault::Source));
    }
    println!("Portal and seven mirrors only. Neither Calibrate series, PUWS nor EP 787 entered.");
}

#[test]
fn unexplained_time_basis() {
    let mut b = edition(false, 1, 1);
    b.readings.values_mut().next().unwrap().explained = false;
    let r = trial(edition(true, 1, 1), b);
    assert_eq!(r.report.rows[0].deadline, Deadline::Unresolved);
    assert_eq!(r.report.rows[0].reason, Some(Reason::UnexplainedTime));
    println!("No commitment deadline inferred from an unexplained clock");
}

#[test]
fn dated_dwell_inventory_belongs_to_the_frozen_comparison() {
    let input = agtransport::mirror(
        agtransport::dataset("SRC-US-043").unwrap(),
        include_bytes!("../../../../fixtures/ingest/ep724/cpkc.csv"),
        Some(frr_core::time::UtcMillis::new(1_795_098_168_000)),
    )
    .unwrap();
    let change = identity::cpkc(&input).unwrap();
    let mut dwell = edition(false, 0, 0);
    dwell.stamp.table = input.table.digest.0;
    for row in input.table.rows {
        let Revision::Mirror { submitted } = row.key.revision else {
            panic!("not an AgTransport observation")
        };
        let (slot, value) = rows::filing(
            row,
            Clock {
                filing: submitted,
                explained: true,
            },
        );
        assert!(dwell.readings.insert(slot, value).is_none());
    }
    // The controlled primary has no matching history. The 45 actual
    // observations remain recoverable from the independent inventory.
    let frame = freeze(plan(), edition(true, 1, 1));
    let receipt = frame.evaluate(mirror(), dwell).unwrap();
    assert_eq!(receipt.report().independent.len(), 45);
    assert_eq!(receipt.observations().count(), 45);
    assert_eq!(identity::from_dwell_receipt(&frame, &receipt), Ok(change));
    let revised_frame = freeze(plan(), edition(true, 2, 1));
    assert_eq!(
        identity::from_dwell_receipt(&revised_frame, &receipt),
        Err(Fault::Frame)
    );
    let mut changed = edition(false, 1, 1);
    changed.stamp.snapshot = id(3);
    let other_cut = frame.evaluate(mirror(), changed).unwrap();
    assert_eq!(
        identity::from_dwell_receipt(&frame, &other_cut),
        Err(Fault::Frame)
    );
    let speed = Mirror::new("SRC-US-044").unwrap();
    let unrelated = Frame::bind(
        Plan::new(id(1), BTreeMap::from([(speed, id(2))])),
        edition(true, 1, 1),
        BTreeMap::from([(speed, Digest::hash(b"test"))]),
    )
    .unwrap();
    let other_source = unrelated.evaluate(speed, edition(false, 0, 0)).unwrap();
    assert_eq!(
        identity::from_dwell_receipt(&unrelated, &other_source),
        Err(Fault::Source)
    );
    println!(
        "Reproduced 45 independent dwell labels. Different frame, snapshot and series rejected."
    );
}

fn portal_outage_week(row: &str) -> Result<Edition, Fault> {
    use crate::{BlobRef, BlobStore, Snapshot};
    use frr_core::time::UtcMillis;
    use frr_src::{
        LicenceLane,
        custody::{
            AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
            UpstreamMeta,
        },
    };

    struct Body(Vec<u8>);
    impl BlobStore for Body {
        fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
            (BlobRef::for_bytes(&self.0) == *blob).then(|| self.0.clone())
        }
    }
    let csv = include_str!("../../../../fixtures/ingest/SRC-US-042/1.0/input.csv");
    let header = csv.lines().next().unwrap();
    let day = |d| CivilDate::new(2026, 10, d).unwrap();
    let period = Days {
        start: day(24),
        end: day(31),
    };
    let clock = Clock {
        filing: CivilDate::new(2026, 11, 4).unwrap(),
        explained: true,
    };
    let calendar = BTreeMap::from([(period, clock)]);
    let raw = Body(format!("{header}\n{row}\n").into_bytes());
    let mut store = CommittedSnapshots::default();
    let sealed = Snapshot::seal(AcquisitionManifest {
        source: portal::source(),
        entry_version: 1,
        schema: portal::Layout::Railroad.schema(),
        retrieved_at: UtcMillis::new(1_796_017_250_489),
        retrieval: Retrieval::Archive {
            origin: "single record and identity controls".into(),
        },
        raw: vec![BlobRef::for_bytes(&raw.0)],
        upstream: UpstreamMeta::LastModified("data_processed=2026-11-20T01:12:54+00:00".into()),
        published: None,
        data_period: DataPeriod {
            from: day(24),
            to: day(30),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    });
    let id = store.commit(sealed, &raw).unwrap();
    snapshot::mirror(&store, Mirror::new(portal::SOURCE).unwrap(), id, &calendar)
}

#[test]
fn portal_conflicting_measure_code_loses_parity() {
    let line = include_str!("../../../../fixtures/ingest/ep724/SRC-US-042.csv")
        .lines()
        .find(|s| {
            s.contains(",average_trains_holding_crew,Automotive unit,") && s.contains("2026-10-24")
        })
        .unwrap();
    let conflicting = line.replacen(
        "average_trains_holding_crew",
        "average_trains_holding_locomotive",
        1,
    );
    let (slot, original) = portal_outage_week(line)
        .unwrap()
        .readings
        .pop_first()
        .unwrap();
    let (other, changed) = portal_outage_week(&conflicting)
        .unwrap()
        .readings
        .pop_first()
        .unwrap();
    assert_eq!(slot, other);
    assert_eq!(slot.series.component, "CREW");
    assert_eq!(original.value, changed.value);
    assert_eq!(
        outcome(&original, Some(&original), true, Rational::ZERO),
        Ok((Status::Equal, None))
    );
    assert_eq!(
        outcome(&original, Some(&changed), true, Rational::ZERO),
        Ok((Status::Noncomparable, Some(Reason::Definition)))
    );
    println!("Same BNSF week, value and crew caption. Locomotive analytics code prevents a match.");
}

#[test]
fn portal_csxt_uses_the_filed_reporter_with_its_original_gap() {
    let csv = include_str!("../../../../fixtures/ingest/SRC-US-042/1.0/input.csv");
    let line = csv
        .lines()
        .find(|s| s.starts_with("CSXT,") && s.contains("Toledo, OH") && s.contains("2026-10-24"))
        .unwrap();
    let day = |d| CivilDate::new(2026, 10, d).unwrap();
    let open = portal_outage_week;
    let (slot, reading) = open(line).unwrap().readings.pop_first().unwrap();
    assert_eq!(slot.series.reporter, "CSX");
    assert_eq!(reading.key.reporter, "CSXT");
    assert_eq!(
        reading.gap,
        Some(Days {
            start: day(27),
            end: day(30)
        })
    );
    for (from, to, expected) in [
        ("CSX TRANSPORTATION", "OTHER", "CSXT"),
        (",CSX,STB", ",KCS,STB", "CSXT"),
        ("CSXT,", "CPKC,", "CPKC"),
    ] {
        let altered = line.replacen(from, to, 1);
        assert_ne!(altered, line);
        let (k, _) = open(&altered).unwrap().readings.pop_first().unwrap();
        assert_eq!(k.series.reporter, expected);
    }
    let duplicate = line.replacen("CSXT,", "CSX,", 1);
    assert!(matches!(
        open(&format!("{line}\n{duplicate}")),
        Err(Fault::Ambiguous)
    ));
    println!(
        "Original Toledo gap and reporter mark retained. Changed name, submitted reporter, mark or colliding alias did not merge"
    );
}

#[test]
fn scale_is_not_assumed_from_the_displayed_number() {
    let mut a = edition(true, 1, 1);
    let (_, original) = a.readings.pop_first().unwrap();
    let mut key = original.key.clone();
    key.measure = "Average Terminal Dwell Time".into();
    let clock = Clock {
        filing: CivilDate::new(2026, 11, 4).unwrap(),
        explained: true,
    };
    key.revision = Revision::Portal {
        processed: frr_core::time::UtcMillis::new(10),
    };
    let raw = portal::PortalRow {
        key,
        value: original.value.clone(),
        gap: None,
        units: "hours".into(),
        filed: None,
        label: "TEST 00".into(),
    };
    let copy = rows::published(raw, clock, "1000", "average_terminal_dwell_time").1;
    assert_eq!(
        outcome(&original, Some(&copy), true, Rational::ZERO).unwrap(),
        (Status::Noncomparable, Some(Reason::Unit))
    );
    println!("Portal scale 1000 remained different at the same face value");
}
