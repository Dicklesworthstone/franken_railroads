//! BD-0032.3.3: the AgTransport mirror parsers (SRC-US-043…049) and the
//! Calibrate-series parsers (SRC-US-050, -051), tests 1–13.
//!
//! Each fixture `fixtures/ingest/<SRC>/1.0/input.csv` is the dataset's header
//! and a few records copied verbatim from the Week-0 capture (USDA AMS, public
//! domain). The golden rows and digests were computed from those bytes by an
//! independent Python implementation of the key, period, value and gap rules,
//! with BLAKE3 from b3sum.

use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, CommittedSnapshots, Parser,
    ParserRegistration, ParserRegistry, ParserVersion, SnapshotId,
    agtransport::{self, AuctionBidParser, FuelSurchargeParser, MirrorParser, Role},
    ep724::{self, Days, PeriodBasis, ReportKind, ValueState},
    golden::Golden,
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        Snapshot, UpstreamMeta,
    },
};
use serde::Serialize;

macro_rules! fixture {
    ($src:literal) => {
        (
            include_str!(concat!("../../../fixtures/ingest/", $src, "/1.0/input.csv")),
            include_str!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/1.0/expected.digest"
            )),
            include_str!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/1.0/expected_rows.jsonl"
            )),
        )
    };
}

fn day(y: i32, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}

fn check<R: CanonicalRow + Serialize>(table: &CanonicalTable<R>, digest: &str, rows: &str) {
    Golden::load(digest, rows).unwrap().check(table).unwrap();
}

fn mirror(src: &str, csv: &str) -> agtransport::MirrorInterpreted {
    agtransport::mirror(agtransport::dataset(src).unwrap(), csv.as_bytes(), None).unwrap()
}

fn mirror_golden(src: &'static str, (csv, digest, rows): (&str, &str, &str)) {
    check(&mirror(src, csv).table, digest, rows);
}

#[test]
fn agtransport_golden_043() {
    mirror_golden("SRC-US-043", fixture!("SRC-US-043"));
}

#[test]
fn agtransport_golden_044() {
    mirror_golden("SRC-US-044", fixture!("SRC-US-044"));
}

#[test]
fn agtransport_golden_045() {
    mirror_golden("SRC-US-045", fixture!("SRC-US-045"));
}

#[test]
fn agtransport_golden_046() {
    mirror_golden("SRC-US-046", fixture!("SRC-US-046"));
}

#[test]
fn agtransport_golden_047() {
    mirror_golden("SRC-US-047", fixture!("SRC-US-047"));
}

#[test]
fn agtransport_golden_048() {
    mirror_golden("SRC-US-048", fixture!("SRC-US-048"));
}

#[test]
fn agtransport_golden_049() {
    mirror_golden("SRC-US-049", fixture!("SRC-US-049"));
}

#[test]
fn agtransport_golden_050() {
    let (csv, digest, rows) = fixture!("SRC-US-050");
    let table = agtransport::auction_bids(csv.as_bytes()).unwrap();
    check(&table, digest, rows);
    let bid = &table.rows[0];
    assert_eq!((bid.company.as_str(), bid.near_month), ("BNSF", true));
    assert_eq!(bid.bid, ValueState::Value("-95".into()));
}

#[test]
fn agtransport_golden_051() {
    let (csv, digest, rows) = fixture!("SRC-US-051");
    let table = agtransport::fuel_surcharges(csv.as_bytes()).unwrap();
    check(&table, digest, rows);
    assert!(
        table
            .rows
            .iter()
            .any(|r| r.railroad == "BNSF ($3.25 strike price, 01-2022)")
    );
}

/// Test 10: CP, KCS and CPKC dwell rows stay three reporters.
#[test]
fn cp_kcs_cpkc_distinct() {
    let m = mirror("SRC-US-043", fixture!("SRC-US-043").0);
    for reporter in ["CP", "KCS", "CPKC"] {
        assert!(m.receipt.reporters.contains(reporter), "{reporter}");
        assert!(m.table.rows.iter().any(|r| r.key.reporter == reporter));
    }
    // A yard label with a comma is one field.
    assert!(
        m.table
            .rows
            .iter()
            .any(|r| r.key.series[1] == "Rocky Mount, NC")
    );
}

/// Test 11: a mirror keeps the period it states, even where the legal item period differs.
#[test]
fn mirror_period_as_stated() {
    let turns = mirror("SRC-US-047", fixture!("SRC-US-047").0);
    let row = &turns.table.rows[0];
    assert_eq!(row.key.item, 10);
    assert_eq!(row.key.kind, ReportKind::Weekly);
    assert_eq!(row.key.period.basis, PeriodBasis::SaturdayFriday);
    let legal = ep724::period(PeriodBasis::PreviousMonth, day(2017, 4, 12)).unwrap();
    assert_ne!(row.key.period, legal);
    // Carloads weeks end on Saturday.
    let carloads = mirror("SRC-US-049", fixture!("SRC-US-049").0);
    let row = &carloads.table.rows[0];
    assert_eq!(row.key.period.basis, PeriodBasis::SundaySaturday);
    assert_eq!(
        row.key.period.days,
        Days {
            start: day(2017, 3, 19),
            end: day(2017, 3, 26)
        }
    );
    // CSXT's partial week reaches the mirror's Saturday-ended week too.
    let csx = carloads
        .table
        .rows
        .iter()
        .find(|r| r.key.reporter == "CSX")
        .unwrap();
    assert_eq!(
        csx.gap,
        Some(Days {
            start: day(2026, 10, 27),
            end: day(2026, 10, 30)
        })
    );
}

/// Test 12: blank, zero and a missing-value marker stay three states.
#[test]
fn mirror_blank_zero_missing() {
    let csv = "Week Ending Date,Submission Date,Week,Month,Year,Railroad,Type,Cars\n\
               10/30/2026,11/04/2026,43,10,2026,NS,Box,\n\
               10/30/2026,11/04/2026,43,10,2026,NS,Tank,0.0\n\
               10/30/2026,11/04/2026,43,10,2026,NS,Gondola,N/A\n";
    let m = mirror("SRC-US-046", csv);
    let state = |series: &str| {
        m.table
            .rows
            .iter()
            .find(|r| r.key.series[1] == series)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(state("Box"), ValueState::Blank);
    assert_eq!(state("Tank"), ValueState::Zero);
    assert_eq!(
        state("Gondola"),
        ValueState::Missing {
            marker: Some("N/A".into())
        }
    );
    assert_eq!(
        (
            m.receipt.counts.blank,
            m.receipt.counts.zero,
            m.receipt.counts.missing
        ),
        (1, 1, 1)
    );
}

/// Test 13: the Calibrate series are registered, but not as EP 724 mirrors.
#[test]
fn calibrate_series_not_mirror() {
    for src in ["SRC-US-050", "SRC-US-051"] {
        let d = agtransport::dataset(src).unwrap();
        assert_eq!(d.role, Role::Calibrate);
        assert!(agtransport::mirrors().all(|m| m.src != src));
        assert!(agtransport::mirror(d, b"x\n1\n", None).is_err());
    }
    assert_eq!(agtransport::mirrors().count(), 7);
}

#[test]
fn unregistered_header_refused() {
    let csv = "Week Ending Date,Submission Date,Week,Month,Year,Railroad,Type,Cars,Extra\n\
               10/30/2026,11/04/2026,43,10,2026,NS,Box,1,2\n";
    let refused = agtransport::mirror(
        agtransport::dataset("SRC-US-046").unwrap(),
        csv.as_bytes(),
        None,
    )
    .unwrap_err();
    assert!(refused.detail.starts_with("layout: column map"));
    let wednesday = "Week Ending Date,Submission Date,Week,Month,Year,Railroad,Type,Cars\n\
                     10/28/2026,11/04/2026,43,10,2026,NS,Box,1\n";
    assert!(
        agtransport::mirror(
            agtransport::dataset("SRC-US-046").unwrap(),
            wednesday.as_bytes(),
            None
        )
        .unwrap_err()
        .detail
        .starts_with("period:")
    );
}

struct Raw(Vec<u8>);

impl BlobStore for Raw {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == BlobRef::for_bytes(&self.0)).then(|| self.0.clone())
    }
}

fn snapshot(src: &str, bytes: &[u8], upstream: UpstreamMeta) -> Snapshot {
    let d = agtransport::dataset(src).unwrap();
    Snapshot::seal(AcquisitionManifest {
        source: d.source(),
        entry_version: 1,
        schema: d.schema(),
        retrieved_at: UtcMillis::new(1_795_100_000_000),
        retrieval: Retrieval::Archive {
            origin: "fixtures/ingest".into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream,
        published: None,
        data_period: DataPeriod {
            from: day(2014, 10, 17),
            to: day(2026, 11, 13),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}

fn commit(snapshots: &mut CommittedSnapshots, src: &str, csv: &str) -> SnapshotId {
    let cut = UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(1_795_098_246_000));
    snapshots
        .commit(
            snapshot(src, csv.as_bytes(), cut),
            &Raw(csv.as_bytes().to_vec()),
        )
        .unwrap()
}

fn registration(src: &str, parser: ParserVersion) -> ParserRegistration {
    let d = agtransport::dataset(src).unwrap();
    ParserRegistration {
        source: d.source(),
        schema: d.schema(),
        parser,
    }
}

/// Each parser kind interprets a committed snapshot through the registry and
/// reaches the same table digest as the direct call.
#[test]
fn parsers_through_the_registry() {
    let mut registry = ParserRegistry::default();
    let mut snapshots = CommittedSnapshots::default();

    let speeds = fixture!("SRC-US-044").0;
    let d = agtransport::dataset("SRC-US-044").unwrap();
    let key = registration("SRC-US-044", MirrorParser(d).version());
    registry.register(key.clone(), MirrorParser(d)).unwrap();
    let id = commit(&mut snapshots, "SRC-US-044", speeds);
    let got = registry.interpret(&snapshots, id, &key).unwrap().canonical;
    assert_eq!(got, mirror("SRC-US-044", speeds).table.digest);

    let bids = fixture!("SRC-US-050").0;
    let key = registration("SRC-US-050", AuctionBidParser.version());
    registry.register(key.clone(), AuctionBidParser).unwrap();
    let id = commit(&mut snapshots, "SRC-US-050", bids);
    let got = registry.interpret(&snapshots, id, &key).unwrap().canonical;
    assert_eq!(
        got,
        agtransport::auction_bids(bids.as_bytes()).unwrap().digest
    );

    let fuel = fixture!("SRC-US-051").0;
    let key = registration("SRC-US-051", FuelSurchargeParser.version());
    registry.register(key.clone(), FuelSurchargeParser).unwrap();
    let id = commit(&mut snapshots, "SRC-US-051", fuel);
    let got = registry.interpret(&snapshots, id, &key).unwrap().canonical;
    assert_eq!(
        got,
        agtransport::fuel_surcharges(fuel.as_bytes())
            .unwrap()
            .digest
    );
}

#[test]
fn receipt_records_the_upstream_cut() {
    let (csv, _, _) = fixture!("SRC-US-048");
    let d = agtransport::dataset("SRC-US-048").unwrap();
    let m = agtransport::mirror(d, csv.as_bytes(), Some(UtcMillis::new(42))).unwrap();
    assert_eq!(m.receipt.rows_updated_at, Some(42));
    assert_eq!(m.receipt.records, 3);
    assert_eq!(m.table.rows.len(), 6);
    assert_eq!(m.receipt.item, 9);
}
