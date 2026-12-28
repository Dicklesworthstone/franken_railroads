//! USDA AMS AgTransport datasets (BD-0032.3.3): seven EP 724 mirrors
//! (SRC-US-043…049) and two Calibrate series (SRC-US-050 secondary railcar
//! auction bids, SRC-US-051 fuel surcharges). Each dataset's Socrata CSV
//! export is one schema version over its exact column set; any other header is
//! refused (CV-6).
//!
//! A mirror row emits the shared EP 724 cell key of [`crate::ep724`], one cell
//! per value column. Its period is the week the mirror states: the seven days
//! ending on its "Week Ending Date", Saturday to Friday when that date is a
//! Friday and Sunday to Saturday when it is a Saturday; any other weekday is
//! refused. The key is never moved onto the legal period of the matching
//! EP 724 item, so a mirror whose basis differs (grain shuttle turns are
//! monthly in the filing, weekly here) stays a distinct, noncomparable cell
//! for BD-0033. Reporters are kept as stated: CP, KCS and CPKC stay three.
//! The "Week", "Month" and "Year" columns repeat the week-ending date and are
//! not read; the location columns of the dwell mirror are not part of the key.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    digest::ContentHash,
    time::{CivilDate, UtcMillis},
};
use frr_src::custody::UpstreamMeta;
use serde::Serialize;

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId,
    ep724::{
        self, CellKey, Days, Ep724Row, Period, PeriodBasis, ReportKind, Revision, ValueCounts,
        ValueState,
    },
    refusal,
};

/// Whether a dataset mirrors an EP 724 item or is a separate Calibrate series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Mirrors the given EP 724 item (49 CFR §1250.2(a)).
    Mirror { item: u8 },
    /// Not an EP 724 mirror; excluded from overlap denominators.
    Calibrate,
}

/// One registered AgTransport dataset and its schema 1.0 column map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Dataset {
    pub src: &'static str,
    /// The Socrata four-by-four identifier.
    pub dataset: &'static str,
    pub title: &'static str,
    pub role: Role,
    /// The exact header, in order.
    pub columns: &'static [&'static str],
    /// Mirror columns forming the variable and sub-variable of the cell key.
    pub labels: &'static [&'static str],
    /// Mirror columns holding figures; each becomes its own cell, its header the measure.
    pub values: &'static [&'static str],
}

const WEEKLY: [&str; 6] = [
    "Week Ending Date",
    "Submission Date",
    "Week",
    "Month",
    "Year",
    "Railroad",
];

/// The nine datasets, in SRC order.
pub static DATASETS: [Dataset; 9] = [
    Dataset {
        src: "SRC-US-043",
        dataset: "9z94-b4fw",
        title: "Rail terminal dwell (EP 724 mirror)",
        role: Role::Mirror { item: 2 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Yard",
            "Location",
            "Latitude",
            "Longitude",
            "Value",
            "Point",
        ],
        labels: &["Yard"],
        values: &["Value"],
    },
    Dataset {
        src: "SRC-US-044",
        dataset: "2wy9-nmz4",
        title: "Rail train speeds (EP 724 mirror)",
        role: Role::Mirror { item: 1 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Commodity",
            "MPH",
        ],
        labels: &["Commodity"],
        values: &["MPH"],
    },
    Dataset {
        src: "SRC-US-045",
        dataset: "iacs-9uck",
        title: "Trains held short (EP 724 mirror)",
        role: Role::Mirror { item: 5 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Train Type",
            "Cause",
            "Trains",
        ],
        labels: &["Train Type", "Cause"],
        values: &["Trains"],
    },
    Dataset {
        src: "SRC-US-046",
        dataset: "grdc-x6yk",
        title: "Rail cars on line (EP 724 mirror)",
        role: Role::Mirror { item: 3 },
        columns: &[
            WEEKLY[0], WEEKLY[1], WEEKLY[2], WEEKLY[3], WEEKLY[4], WEEKLY[5], "Type", "Cars",
        ],
        labels: &["Type"],
        values: &["Cars"],
    },
    Dataset {
        src: "SRC-US-047",
        dataset: "nwye-ushu",
        title: "Grain shuttle turns (EP 724 mirror)",
        role: Role::Mirror { item: 10 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Region",
            "Average Turns",
            "Planned",
        ],
        labels: &["Region"],
        values: &["Average Turns", "Planned"],
    },
    Dataset {
        src: "SRC-US-048",
        dataset: "5pbv-pd4d",
        title: "Coal unit train loadings (EP 724 mirror)",
        role: Role::Mirror { item: 9 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Region",
            "Loadings_Plan",
            "Loadings_Average",
        ],
        labels: &["Region"],
        values: &["Loadings_Plan", "Loadings_Average"],
    },
    Dataset {
        src: "SRC-US-049",
        dataset: "tb7q-kn5i",
        title: "Rail carloadings (EP 724 mirror)",
        role: Role::Mirror { item: 11 },
        columns: &[
            WEEKLY[0],
            WEEKLY[1],
            WEEKLY[2],
            WEEKLY[3],
            WEEKLY[4],
            WEEKLY[5],
            "Commodity",
            "Type",
            "Carloads",
        ],
        labels: &["Commodity", "Type"],
        values: &["Carloads"],
    },
    Dataset {
        src: "SRC-US-050",
        dataset: "cvu8-kpyk",
        title: "Secondary railcar auction bids (Calibrate series)",
        role: Role::Calibrate,
        columns: &[
            "Date",
            "Week",
            "Month",
            "Year",
            "Company",
            "Month Bid For",
            "Year Bid For",
            "Near-Month Indicator",
            "Train_Type",
            "Bid",
            "Year-Month Bid For",
        ],
        labels: &[],
        values: &["Bid"],
    },
    Dataset {
        src: "SRC-US-051",
        dataset: "f883-g4tq",
        title: "Railroad fuel surcharges (Calibrate series)",
        role: Role::Calibrate,
        columns: &["Date", "Month", "Year", "Railroad", "Fuel_Surcharge"],
        labels: &[],
        values: &["Fuel_Surcharge"],
    },
];

/// The registered dataset of `src`.
pub fn dataset(src: &str) -> Option<&'static Dataset> {
    DATASETS.iter().find(|d| d.src == src)
}

/// The EP 724 mirrors only: the datasets whose cells may enter an overlap comparison.
pub fn mirrors() -> impl Iterator<Item = &'static Dataset> {
    DATASETS
        .iter()
        .filter(|d| matches!(d.role, Role::Mirror { .. }))
}

impl Dataset {
    pub fn source(&self) -> SrcId {
        SrcId::new(self.src).expect("registered source id")
    }

    /// Schema 1.0: the column set read at Week 0.
    pub fn schema(&self) -> SchemaVersion {
        SchemaVersion {
            source: self.source(),
            major: 1,
            minor: 0,
        }
    }
}

/// A parsed CSV: the header checked against the dataset, then the data records.
fn table(d: &Dataset, bytes: &[u8]) -> Result<Vec<Vec<String>>, ParseRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal(None, "csv: not UTF-8"))?;
    let mut records = crate::csv::records(text).map_err(|e| refusal(Some(e.record), e.detail))?;
    if records[0] != d.columns {
        return Err(refusal(
            Some(1),
            "layout: column map matches no registered AgTransport layout",
        ));
    }
    records.remove(0);
    if records.is_empty() {
        return Err(refusal(None, "layout: no data records"));
    }
    Ok(records)
}

fn column(d: &Dataset, name: &str) -> usize {
    d.columns
        .iter()
        .position(|c| *c == name)
        .expect("a registered column")
}

/// `MM/DD/YYYY`.
fn us_date(text: &str, at: Option<u64>) -> Result<CivilDate, ParseRefusal> {
    let bad = || refusal(at, "date: expected MM/DD/YYYY");
    let mut parts = text.split('/');
    let (Some(m), Some(d), Some(y), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(bad());
    };
    if m.len() != 2 || d.len() != 2 || y.len() != 4 {
        return Err(bad());
    }
    let (Ok(m), Ok(d), Ok(y)) = (m.parse::<u8>(), d.parse::<u8>(), y.parse::<i32>()) else {
        return Err(bad());
    };
    CivilDate::new(y, m, d).map_err(|_| bad())
}

/// The week a mirror states, ending on `end` inclusive.
fn stated_week(end: CivilDate, at: Option<u64>) -> Result<Period, ParseRefusal> {
    let basis = match (end.days_since_unix_epoch() + 4).rem_euclid(7) {
        5 => PeriodBasis::SaturdayFriday,
        6 => PeriodBasis::SundaySaturday,
        _ => {
            return Err(refusal(
                at,
                "period: week ending on a day no registered week ends on",
            ));
        }
    };
    let shift = |days| {
        end.checked_add_days(days)
            .map_err(|_| refusal(at, "period: date out of range"))
    };
    Ok(Period {
        basis,
        days: Days {
            start: shift(-6)?,
            end: shift(1)?,
        },
    })
}

/// The interpretation receipt of one mirror snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MirrorReceipt {
    pub dataset: Dataset,
    pub schema: (u16, u16),
    /// The snapshot's Socrata `rowsUpdatedAt`, in UTC milliseconds, when recorded.
    pub rows_updated_at: Option<i64>,
    pub records: usize,
    pub item: u8,
    pub period_bases: BTreeSet<PeriodBasis>,
    pub first_week_end: CivilDate,
    pub last_week_end: CivilDate,
    pub reporters: BTreeSet<String>,
    pub counts: ValueCounts,
    pub repeated_labels: u64,
    pub gaps: Vec<ep724::KnownGap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirrorInterpreted {
    pub table: CanonicalTable<Ep724Row>,
    pub receipt: MirrorReceipt,
}

/// Interpret a mirror dataset's CSV export into shared-key rows and a receipt.
pub fn mirror(
    d: &'static Dataset,
    bytes: &[u8],
    rows_updated_at: Option<UtcMillis>,
) -> Result<MirrorInterpreted, ParseRefusal> {
    let Role::Mirror { item } = d.role else {
        return Err(refusal(
            None,
            "layout: a Calibrate series is not an EP 724 mirror",
        ));
    };
    let records = table(d, bytes)?;
    let (end_at, submitted_at, railroad_at) = (
        column(d, WEEKLY[0]),
        column(d, WEEKLY[1]),
        column(d, WEEKLY[5]),
    );
    let label_at: Vec<usize> = d.labels.iter().map(|l| column(d, l)).collect();
    let gaps = ep724::known_gaps();
    let mut occurrences = BTreeMap::new();
    let mut counts = ValueCounts::default();
    let mut bases = BTreeSet::new();
    let mut reporters = BTreeSet::new();
    let mut weeks: Option<(CivilDate, CivilDate)> = None;
    let mut repeated_labels = 0_u64;
    let mut rows = Vec::with_capacity(records.len() * d.values.len());
    for (n, record) in (2_u64..).zip(&records) {
        let at = Some(n);
        let end = us_date(&record[end_at], at)?;
        let submitted = us_date(&record[submitted_at], at)?;
        if submitted <= end {
            return Err(refusal(at, "period: submitted on or before its week ended"));
        }
        let period = stated_week(end, at)?;
        let reporter = record[railroad_at].trim().to_owned();
        if reporter.is_empty() {
            return Err(refusal(at, "labels: a record without its railroad"));
        }
        let mut series: [String; 3] = Default::default();
        for (slot, &i) in series[1..].iter_mut().zip(&label_at) {
            *slot = record[i].trim().to_owned();
        }
        bases.insert(period.basis);
        reporters.insert(reporter.clone());
        weeks = Some(match weeks {
            None => (end, end),
            Some((first, last)) => (first.min(end), last.max(end)),
        });
        for measure in d.values {
            let value = ep724::text_state(&record[column(d, measure)]);
            counts.add(&value);
            let occurrence = occurrences
                .entry((
                    reporter.clone(),
                    (*measure).to_owned(),
                    series.clone(),
                    end,
                    submitted,
                ))
                .or_insert(0_u16);
            *occurrence = occurrence
                .checked_add(1)
                .ok_or_else(|| refusal(at, "labels: too many repeated label rows"))?;
            if *occurrence > 1 {
                repeated_labels += 1;
            }
            rows.push(Ep724Row {
                gap: ep724::gap_in(&gaps, &reporter, period.days),
                key: CellKey {
                    reporter: reporter.clone(),
                    item,
                    measure: (*measure).to_owned(),
                    series: series.clone(),
                    occurrence: *occurrence,
                    segment: 1,
                    period,
                    kind: ReportKind::Weekly,
                    revision: Revision::Mirror { submitted },
                },
                value,
            });
        }
    }
    let (first_week_end, last_week_end) =
        weeks.ok_or_else(|| refusal(None, "layout: no data records"))?;
    let receipt = MirrorReceipt {
        dataset: *d,
        schema: (1, 0),
        rows_updated_at: rows_updated_at.map(UtcMillis::get),
        records: records.len(),
        item,
        period_bases: bases,
        first_week_end,
        last_week_end,
        reporters,
        counts,
        repeated_labels,
        gaps,
    };
    Ok(MirrorInterpreted {
        table: CanonicalTable::new(rows),
        receipt,
    })
}

/// A year and month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct YearMonth {
    pub year: i32,
    pub month: u8,
}

fn year_month(year: &str, month: &str, at: Option<u64>) -> Result<YearMonth, ParseRefusal> {
    let (Ok(year), Ok(month)) = (year.trim().parse::<i32>(), month.trim().parse::<u8>()) else {
        return Err(refusal(at, "date: expected a numeric year and month"));
    };
    if !(1..=12).contains(&month) {
        return Err(refusal(at, "date: month out of range"));
    }
    Ok(YearMonth { year, month })
}

/// One secondary-market railcar auction bid (SRC-US-050).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuctionBidRow {
    pub company: String,
    pub train_type: String,
    /// The date the bid was observed.
    pub observed: CivilDate,
    /// The month of service the bid is for.
    pub delivery: YearMonth,
    pub occurrence: u16,
    pub near_month: bool,
    /// Dollars per car above (or below) tariff, as its source lexeme.
    pub bid: ValueState,
}

impl CanonicalRow for AuctionBidRow {
    fn key(&self) -> Vec<u8> {
        serde_json::to_vec(&(
            &self.company,
            &self.train_type,
            self.observed,
            self.delivery,
            self.occurrence,
        ))
        .expect("an auction bid key has only JSON scalars and named fields")
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("an auction bid row serializes"))
    }
}

/// One monthly fuel surcharge (SRC-US-051). `railroad` is the program as
/// stated, such as "BNSF ($2.50 strike price)": programs are not merged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FuelSurchargeRow {
    pub railroad: String,
    pub month: YearMonth,
    pub occurrence: u16,
    pub surcharge: ValueState,
}

impl CanonicalRow for FuelSurchargeRow {
    fn key(&self) -> Vec<u8> {
        serde_json::to_vec(&(&self.railroad, self.month, self.occurrence))
            .expect("a fuel surcharge key has only JSON scalars and named fields")
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("a fuel surcharge row serializes"))
    }
}

fn next_occurrence<K: Ord>(
    seen: &mut BTreeMap<K, u16>,
    key: K,
    at: Option<u64>,
) -> Result<u16, ParseRefusal> {
    let n = seen.entry(key).or_insert(0);
    *n = n
        .checked_add(1)
        .ok_or_else(|| refusal(at, "labels: too many repeated label rows"))?;
    Ok(*n)
}

/// Interpret the SRC-US-050 export.
pub fn auction_bids(bytes: &[u8]) -> Result<CanonicalTable<AuctionBidRow>, ParseRefusal> {
    let d = dataset("SRC-US-050").expect("registered dataset");
    let records = table(d, bytes)?;
    let mut seen = BTreeMap::new();
    let mut rows = Vec::with_capacity(records.len());
    for (n, r) in (2_u64..).zip(&records) {
        let at = Some(n);
        let delivery = year_month(
            &r[column(d, "Year Bid For")],
            &r[column(d, "Month Bid For")],
            at,
        )?;
        let stated = format!("{:04}-{:02}", delivery.year, delivery.month);
        if r[column(d, "Year-Month Bid For")].trim() != stated {
            return Err(refusal(at, "date: delivery month columns disagree"));
        }
        let near_month = match r[column(d, "Near-Month Indicator")].trim() {
            "true" => true,
            "false" => false,
            _ => {
                return Err(refusal(
                    at,
                    "labels: near-month indicator is not true or false",
                ));
            }
        };
        let company = r[column(d, "Company")].trim().to_owned();
        let train_type = r[column(d, "Train_Type")].trim().to_owned();
        let observed = us_date(r[column(d, "Date")].trim(), at)?;
        let occurrence = next_occurrence(
            &mut seen,
            (company.clone(), train_type.clone(), observed, delivery),
            at,
        )?;
        rows.push(AuctionBidRow {
            company,
            train_type,
            observed,
            delivery,
            occurrence,
            near_month,
            bid: ep724::text_state(&r[column(d, "Bid")]),
        });
    }
    Ok(CanonicalTable::new(rows))
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Interpret the SRC-US-051 export.
pub fn fuel_surcharges(bytes: &[u8]) -> Result<CanonicalTable<FuelSurchargeRow>, ParseRefusal> {
    let d = dataset("SRC-US-051").expect("registered dataset");
    let records = table(d, bytes)?;
    let mut seen = BTreeMap::new();
    let mut rows = Vec::with_capacity(records.len());
    for (n, r) in (2_u64..).zip(&records) {
        let at = Some(n);
        let month = year_month(&r[column(d, "Year")], &r[column(d, "Month")], at)?;
        let stated = format!("{} {:04}", MONTHS[usize::from(month.month - 1)], month.year);
        if r[column(d, "Date")].trim() != stated {
            return Err(refusal(at, "date: month columns disagree"));
        }
        let railroad = r[column(d, "Railroad")].trim().to_owned();
        if railroad.is_empty() {
            return Err(refusal(at, "labels: a record without its railroad"));
        }
        let occurrence = next_occurrence(&mut seen, (railroad.clone(), month), at)?;
        rows.push(FuelSurchargeRow {
            railroad,
            month,
            occurrence,
            surcharge: ep724::text_state(&r[column(d, "Fuel_Surcharge")]),
        });
    }
    Ok(CanonicalTable::new(rows))
}

/// The Socrata `rowsUpdatedAt` a snapshot recorded, if any.
fn rows_updated_at(upstream: &UpstreamMeta) -> Option<UtcMillis> {
    match upstream {
        UpstreamMeta::SocrataRowsUpdatedAt(at) => Some(*at),
        _ => None,
    }
}

/// The bytes of a snapshot's single blob, checked against its address.
fn single_blob(
    snapshot: &Snapshot,
    blobs: &dyn BlobStore,
    source: &SrcId,
    schema: &SchemaVersion,
) -> Result<Vec<u8>, ParseRefusal> {
    let manifest = snapshot.manifest();
    if manifest.source != *source {
        return Err(refusal(None, "snapshot source is not this dataset's"));
    }
    if manifest.schema != *schema {
        return Err(refusal(
            None,
            "layout: schema version matches no registered AgTransport layout",
        ));
    }
    let [blob] = manifest.raw.as_slice() else {
        return Err(refusal(None, "expected one CSV blob"));
    };
    let bytes = blobs
        .read(blob)
        .ok_or_else(|| refusal(None, "CSV blob unavailable"))?;
    if BlobRef::for_bytes(&bytes) != *blob {
        return Err(refusal(None, "CSV blob hash mismatch"));
    }
    Ok(bytes)
}

fn version() -> ParserVersion {
    let mut bytes = Vec::new();
    for code in [
        include_bytes!("agtransport.rs").as_slice(),
        include_bytes!("csv.rs"),
        include_bytes!("ep724.rs"),
    ] {
        bytes.extend_from_slice(ContentHash::hash(code).as_bytes());
    }
    ParserVersion(ContentHash::hash(&bytes))
}

/// The parser of one EP 724 mirror dataset.
pub struct MirrorParser(pub &'static Dataset);

impl Parser for MirrorParser {
    type Row = Ep724Row;

    fn source(&self) -> SrcId {
        self.0.source()
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Ep724Row>, ParseRefusal> {
        let bytes = single_blob(snapshot, blobs, &self.source(), &self.0.schema())?;
        let cut = rows_updated_at(&snapshot.manifest().upstream);
        mirror(self.0, &bytes, cut).map(|m| m.table)
    }
}

/// The SRC-US-050 parser.
pub struct AuctionBidParser;

impl Parser for AuctionBidParser {
    type Row = AuctionBidRow;

    fn source(&self) -> SrcId {
        dataset("SRC-US-050").expect("registered").source()
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<AuctionBidRow>, ParseRefusal> {
        let d = dataset("SRC-US-050").expect("registered");
        auction_bids(&single_blob(snapshot, blobs, &d.source(), &d.schema())?)
    }
}

/// The SRC-US-051 parser.
pub struct FuelSurchargeParser;

impl Parser for FuelSurchargeParser {
    type Row = FuelSurchargeRow;

    fn source(&self) -> SrcId {
        dataset("SRC-US-051").expect("registered").source()
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<FuelSurchargeRow>, ParseRefusal> {
        let d = dataset("SRC-US-051").expect("registered");
        fuel_surcharges(&single_blob(snapshot, blobs, &d.source(), &d.schema())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_consistent() {
        for d in &DATASETS {
            for c in d.labels.iter().chain(d.values) {
                assert!(d.columns.contains(c), "{} lacks {c}", d.src);
            }
            assert_eq!(d.source().as_str(), d.src);
        }
        assert_eq!(mirrors().count(), 7);
    }

    #[test]
    fn stated_weeks() {
        let friday = CivilDate::new(2026, 10, 30).unwrap();
        let p = stated_week(friday, None).unwrap();
        assert_eq!(p.basis, PeriodBasis::SaturdayFriday);
        assert_eq!(p.days.start, CivilDate::new(2026, 10, 24).unwrap());
        assert_eq!(p.days.end, CivilDate::new(2026, 10, 31).unwrap());
        let saturday = CivilDate::new(2017, 3, 25).unwrap();
        assert_eq!(
            stated_week(saturday, None).unwrap().basis,
            PeriodBasis::SundaySaturday
        );
        assert!(stated_week(CivilDate::new(2026, 10, 28).unwrap(), None).is_err());
        assert!(us_date("10/30/2026", None).is_ok());
        assert!(us_date("2026-10-30", None).is_err());
        assert!(us_date("1/30/2026", None).is_err());
    }
}
