//! The STB Open Data Portal EP 724 series (SRC-US-042, BD-0032.3.2), read from
//! the Opendatasoft CSV exports captured at Week 0. One schema version per
//! column layout:
//! - 1.0, the railroad layout (25 columns): `ep724-public-data`,
//!   `ep724-average-terminal-dwell-time` and `ep724-element-10`;
//! - 2.0, the Chicago gateway layout (23 columns, no railroad columns):
//!   `ctco_data`.
//!
//! Any other header is refused (CV-6), and so is a row outside EP 724 (OMB
//! 2140-0033, 49 CFR 1250), an unregistered item or measure, or an item
//! reported at another frequency. The weekly railroad service series of
//! OMB 2140-0046 (`ep-787-rail-service-data`) is a different report and is not
//! read here.
//!
//! Each row emits the shared cell key of [`crate::ep724`]:
//! - **Period.** The key carries the week the portal publishes in its
//!   `report_period_*_analytics` columns. At Week 0 every one of them is seven
//!   days from a Saturday or a Sunday, and the rule refuses anything else. The
//!   raw `report_period_start_date`/`_end_date` are the filer's own text: 9,452
//!   public-data rows differ from the published week (KCS typed 2017 for 2018,
//!   NS typed an end a year before its start, CSXT typed eight-day spans), and
//!   40 Chicago label groups typed one week twice. The typed dates are kept on
//!   the row as `filed` whenever they differ. The basis is the one the portal
//!   states: CP and the Chicago figures run Sunday to Saturday, the others
//!   Saturday to Friday for every item, carloads included. Grain shuttle turns
//!   (item 10) are a monthly report published against a week, and are keyed
//!   by that week with kind `Monthly`. A key is never moved onto an item's
//!   legal period; BD-0033 compares unlike periods as noncomparable.
//! - **Value.** The raw `fact_value`, never `fact_value_analytics`. The
//!   analytics column writes `0.0` for 325,792 public-data cells whose raw value
//!   is `nan` and blanks negative figures such as `-129`. `nan`, the export's
//!   null, is `Missing` with no marker; an empty field is `Blank`; any other
//!   non-number (`-`, `NR`, `11,392`, `0/7`) is `Missing` with its text as the
//!   marker. A comma is never read as a thousands separator, because `4,82`
//!   also occurs.
//! - **Series.** `["", sub_measure, ""]` with whitespace runs collapsed, the
//!   convention of the AgTransport mirrors. The portal's normalized
//!   `sub_measure_analytics` is kept as the row's `label`.
//! - **Reporter.** `railroad_mark` as stated, so CP, KCS and CPKC stay three;
//!   "Chicago" for the gateway layout.
//! - **Segment.** Item 6 follows the Sub-No. 5 rule of the legacy parser: a
//!   reporter's rows start segment 2 at its first week with a chemicals
//!   category. Every other row is segment 1.
//! - **Revision.** `Portal { processed }`, the dataset's `data_processed`
//!   time from the snapshot's upstream metadata. The EP 724 layouts expose no
//!   first-release or correction marker, so the receipt says so and no row is
//!   marked; capture time is never read as one.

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
        self, CHICAGO, CellKey, Days, KnownGap, Period, PeriodBasis, ReportKind, Revision,
        ValueCounts, ValueState,
    },
    refusal,
};

pub const SOURCE: &str = "SRC-US-042";

pub fn source() -> SrcId {
    SrcId::new(SOURCE).expect("registered source id")
}

/// A portal column layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Railroad,
    Chicago,
}

const RAILROAD_COLUMNS: [&str; 25] = [
    "railroad_mark",
    "railroad_name",
    "measure_name_analytics",
    "sub_measure",
    "sub_measure_analytics",
    "fact_value",
    "fact_value_analytics",
    "report_period_start_date_analytics",
    "report_period_end_date_analytics",
    "railroad_name_submitted",
    "agency_name",
    "omb_control_number",
    "report_regulation",
    "report_name_abbreviation",
    "report_name_full",
    "report_collection_frequency",
    "report_year",
    "report_year_analytics",
    "report_period_start_date",
    "report_period_end_date",
    "data_element_num",
    "measure_name_full",
    "measure_confidentiality",
    "measure_scale",
    "measure_units",
];

const CHICAGO_COLUMNS: [&str; 23] = [
    "measure_name_analytics",
    "sub_measure",
    "sub_measure_analytics",
    "fact_value",
    "fact_value_analytics",
    "report_period_start_date_analytics",
    "report_period_end_date_analytics",
    "agency_name",
    "omb_control_number",
    "report_docket_number_regulation",
    "report_name_abbreviation",
    "report_name_full",
    "report_collection_frequency",
    "report_year",
    "report_year_analytics",
    "report_period_start_date",
    "report_period_end_date",
    "data_element_num",
    "measure_name_full",
    "measure_confidentiality",
    "measure_data_type",
    "measure_scale",
    "measure_units",
];

/// Registered measures (`measure_name_analytics`) of each 49 CFR 1250.2(a) item.
const RAILROAD_MEASURES: [(u8, &[&str]); 11] = [
    (1, &["average_train_speed"]),
    (2, &["average_terminal_dwell_time"]),
    (3, &["average_cars_on_line"]),
    (4, &["average_dwell_time_at_origin"]),
    (
        5,
        &[
            "average_trains_holding_crew",
            "average_trains_holding_locomotive",
            "average_trains_holding_other",
            "average_trains_holding_total",
        ],
    ),
    (
        6,
        &[
            "average_count_empty_cars_not_moved_48hrs",
            "average_count_loaded_cars_not_moved_48hrs",
        ],
    ),
    (
        7,
        &[
            "grain_cars_loaded_billed_all_ordering_systems",
            "grain_cars_loaded_billed_non_shuttle",
            "grain_cars_loaded_billed_shuttle",
        ],
    ),
    (
        8,
        &[
            "grain_car_orders_placed",
            "grain_car_orders_filled",
            "grain_car_orders_1_10_days_past",
            "grain_car_orders_11_plus_days_past",
        ],
    ),
    (
        9,
        &[
            "coal_unit_train_carloadings_actual",
            "coal_unit_train_carloadings_planned",
        ],
    ),
    (
        10,
        &["grain_shuttle_turns_actual", "grain_shuttle_turns_planned"],
    ),
    (11, &["carloads_originated", "carloads_received"]),
];

/// Registered measures of the Chicago gateway figures, by the portal's element number.
const CHICAGO_MEASURES: [(u8, &[&str]); 7] = [
    (1, &["average_car_counts"]),
    (2, &["average_trains_held_chicago"]),
    (3, &["average_yard_dwell_time"]),
    (4, &["average_terminal_forecast_indicator_cars_enroute"]),
    (
        5,
        &["average_terminal_historical_indicator_actualcars_processed"],
    ),
    (6, &["average_interchange_events"]),
    (7, &["average_freight_transit"]),
];

impl Layout {
    /// 1.0 for the railroad layout, 2.0 for the Chicago layout.
    pub fn schema(self) -> SchemaVersion {
        SchemaVersion {
            source: source(),
            major: match self {
                Self::Railroad => 1,
                Self::Chicago => 2,
            },
            minor: 0,
        }
    }

    fn columns(self) -> &'static [&'static str] {
        match self {
            Self::Railroad => &RAILROAD_COLUMNS,
            Self::Chicago => &CHICAGO_COLUMNS,
        }
    }

    fn measures(self, item: u8) -> Option<&'static [&'static str]> {
        let table: &[(u8, &[&str])] = match self {
            Self::Railroad => &RAILROAD_MEASURES,
            Self::Chicago => &CHICAGO_MEASURES,
        };
        table.iter().find(|(i, _)| *i == item).map(|(_, m)| *m)
    }

    fn column(self, name: &str) -> usize {
        self.columns()
            .iter()
            .position(|c| *c == name)
            .expect("a registered column")
    }
}

/// Dates as the filer typed them, first and last day inclusive; they need not
/// form a week, or even be in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct TypedDates {
    pub first: CivilDate,
    pub last: CivilDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PortalRow {
    pub key: CellKey,
    pub value: ValueState,
    /// Days inside the period that the reporter's figure does not cover.
    pub gap: Option<Days>,
    /// The portal's normalized sub-measure (`sub_measure_analytics`).
    pub label: String,
    pub units: String,
    /// The filer's typed period, when it differs from the published week.
    pub filed: Option<TypedDates>,
}

impl CanonicalRow for PortalRow {
    fn key(&self) -> Vec<u8> {
        serde_json::to_vec(&self.key).expect("an EP 724 key has only JSON scalars and named fields")
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(
            &serde_json::to_vec(self).expect("a portal row has only JSON scalars and named fields"),
        )
    }
}

/// Whether the layout says which rows are first releases and which are corrections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Corrections {
    /// No column marks a correction; every row is read as published.
    NotExposed,
}

/// What one interpretation read (scope 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PortalReceipt {
    pub layout: Layout,
    pub schema: (u16, u16),
    /// The CSV's blob address. The series ID (which portal feed) is the
    /// snapshot's, not the bytes': several feeds share one layout.
    pub input: BlobRef,
    /// The field map: the registered columns, in order, that the header matched.
    pub columns: Vec<String>,
    pub processed: UtcMillis,
    pub records: usize,
    /// Each item's period bases as the portal states them.
    pub items: BTreeMap<u8, BTreeSet<PeriodBasis>>,
    pub reporters: BTreeSet<String>,
    pub first_week: CivilDate,
    pub last_week: CivilDate,
    pub counts: ValueCounts,
    /// Rows whose typed period differs from the published week.
    pub restated_periods: u64,
    /// Rows with no raw figure that `fact_value_analytics` publishes as zero.
    pub analytics_zero_fill: u64,
    /// Rows that repeat an earlier row's labels and week (occurrence 2 or more).
    pub repeated_labels: u64,
    /// Each reporter's first week in definition segment 2 of item 6.
    pub segment_starts: BTreeMap<String, CivilDate>,
    pub corrections: Corrections,
    pub gaps: Vec<KnownGap>,
}

pub struct PortalInterpreted {
    pub table: CanonicalTable<PortalRow>,
    pub receipt: PortalReceipt,
}

/// `YYYY-MM-DD`.
pub(crate) fn iso_date(text: &str) -> Option<CivilDate> {
    let b = text.as_bytes();
    let shaped = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        });
    if !shaped {
        return None;
    }
    CivilDate::new(
        text[..4].parse().ok()?,
        text[5..7].parse().ok()?,
        text[8..].parse().ok()?,
    )
    .ok()
}

/// The `data_processed` time a snapshot recorded: the archive's pinned cut
/// `data_processed=YYYY-MM-DDTHH:MM:SS+00:00`, held as `LastModified`.
pub fn processed(upstream: &UpstreamMeta) -> Option<UtcMillis> {
    let UpstreamMeta::LastModified(cut) = upstream else {
        return None;
    };
    let stamp = cut.strip_prefix("data_processed=")?;
    let (date, time) = stamp.split_once('T')?;
    let time = time.strip_suffix("+00:00")?;
    let date = iso_date(date)?;
    let mut hms = time.split(':');
    let (Some(h), Some(m), Some(s), None) = (hms.next(), hms.next(), hms.next(), hms.next()) else {
        return None;
    };
    let field = |t: &str, max: i64| -> Option<i64> {
        if t.len() != 2 || !t.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        t.parse().ok().filter(|v| *v <= max)
    };
    let seconds = field(h, 23)? * 3600 + field(m, 59)? * 60 + field(s, 59)?;
    let millis = date
        .days_since_unix_epoch()
        .checked_mul(86_400_000)?
        .checked_add(seconds * 1000)?;
    Some(UtcMillis::new(millis))
}

fn is_chemicals(label: &str) -> bool {
    label.to_ascii_lowercase().starts_with("chemical")
}

/// One record, read and checked, before occurrences and segments are assigned.
struct Staged {
    line: u64,
    reporter: String,
    item: u8,
    measure: String,
    series: [String; 3],
    period: Period,
    kind: ReportKind,
    value: ValueState,
    label: String,
    units: String,
    filed: Option<TypedDates>,
}

fn layout_of(header: &[String]) -> Option<Layout> {
    [Layout::Railroad, Layout::Chicago].into_iter().find(|l| {
        header
            .iter()
            .map(String::as_str)
            .eq(l.columns().iter().copied())
    })
}

fn stage(layout: Layout, record: &[String], line: u64) -> Result<Staged, ParseRefusal> {
    let at = Some(line);
    let f = |name: &str| record[layout.column(name)].as_str();
    let regulation = match layout {
        Layout::Railroad => f("report_regulation"),
        Layout::Chicago => f("report_docket_number_regulation"),
    };
    if (f("agency_name"), f("omb_control_number"), regulation)
        != ("STB", "2140-0033", "49_CFR_1250")
    {
        return Err(refusal(
            at,
            "report: not an EP 724 row (STB, OMB 2140-0033, 49 CFR 1250)",
        ));
    }
    let element = f("data_element_num");
    let item: u8 = (matches!(element.len(), 1 | 2) && element.bytes().all(|b| b.is_ascii_digit()))
        .then(|| element.parse().ok())
        .flatten()
        .ok_or_else(|| refusal(at, "item: unregistered EP 724 item"))?;
    let measures = layout
        .measures(item)
        .ok_or_else(|| refusal(at, "item: unregistered EP 724 item"))?;
    if !measures.contains(&f("measure_name_analytics")) {
        return Err(refusal(
            at,
            "measure: unregistered portal measure for its item",
        ));
    }
    let kind = if layout == Layout::Railroad && item == 10 {
        ReportKind::Monthly
    } else {
        ReportKind::Weekly
    };
    let frequency = match kind {
        ReportKind::Monthly => "monthly",
        ReportKind::Weekly => "weekly",
    };
    if f("report_collection_frequency") != frequency {
        return Err(refusal(
            at,
            "frequency: an item reported at an unregistered frequency",
        ));
    }
    let date = |name: &str| {
        iso_date(f(name)).ok_or_else(|| refusal(at, "period: expected YYYY-MM-DD dates"))
    };
    let (start, end) = (
        date("report_period_start_date_analytics")?,
        date("report_period_end_date_analytics")?,
    );
    let basis = match (start.days_since_unix_epoch() + 4).rem_euclid(7) {
        6 => PeriodBasis::SaturdayFriday,
        0 => PeriodBasis::SundaySaturday,
        _ => {
            return Err(refusal(
                at,
                "period: a published week starting on a day no registered week starts on",
            ));
        }
    };
    if end.days_since_unix_epoch() - start.days_since_unix_epoch() != 6 {
        return Err(refusal(
            at,
            "period: a published week that is not seven days",
        ));
    }
    let stop = end
        .checked_add_days(1)
        .map_err(|_| refusal(at, "period: date out of range"))?;
    let typed = TypedDates {
        first: date("report_period_start_date")?,
        last: date("report_period_end_date")?,
    };
    let reporter = match layout {
        Layout::Railroad => f("railroad_mark").trim().to_owned(),
        Layout::Chicago => CHICAGO.to_owned(),
    };
    if reporter.is_empty() {
        return Err(refusal(at, "reporter: a record without its railroad mark"));
    }
    let raw = f("fact_value");
    let value = if raw == "nan" {
        ValueState::Missing { marker: None }
    } else {
        ep724::text_state(raw)
    };
    Ok(Staged {
        line,
        reporter,
        item,
        measure: ep724::clean(f("measure_name_full")),
        series: [String::new(), ep724::clean(f("sub_measure")), String::new()],
        period: Period {
            basis,
            days: Days { start, end: stop },
        },
        kind,
        value,
        label: ep724::clean(f("sub_measure_analytics")),
        units: f("measure_units").trim().to_owned(),
        filed: (typed.first != start || typed.last != end).then_some(typed),
    })
}

/// Interpret one portal export whose dataset was processed at `processed`.
pub fn portal(bytes: &[u8], processed: UtcMillis) -> Result<PortalInterpreted, ParseRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal(None, "csv: not UTF-8"))?;
    let mut records = crate::csv::records(text).map_err(|e| refusal(Some(e.record), e.detail))?;
    let layout = layout_of(&records[0]).ok_or_else(|| {
        refusal(
            Some(1),
            "layout: column map matches no registered portal layout",
        )
    })?;
    records.remove(0);
    if records.is_empty() {
        return Err(refusal(None, "layout: no data records"));
    }
    let analytics_at = layout.column("fact_value_analytics");
    let mut staged = Vec::with_capacity(records.len());
    let mut segment_starts: BTreeMap<String, CivilDate> = BTreeMap::new();
    let mut analytics_zero_fill = 0_u64;
    for (line, record) in (2_u64..).zip(&records) {
        let s = stage(layout, record, line)?;
        if layout == Layout::Railroad && s.item == 6 && is_chemicals(&s.series[1]) {
            let first = segment_starts
                .entry(s.reporter.clone())
                .or_insert(s.period.days.start);
            *first = (*first).min(s.period.days.start);
        }
        let no_figure = matches!(s.value, ValueState::Blank | ValueState::Missing { .. });
        if no_figure && ep724::text_state(&record[analytics_at]) == ValueState::Zero {
            analytics_zero_fill += 1;
        }
        staged.push(s);
    }
    let gaps = ep724::known_gaps();
    let revision = Revision::Portal { processed };
    let mut occurrences: BTreeMap<(String, u8, String, [String; 3], Period), u16> = BTreeMap::new();
    let mut items: BTreeMap<u8, BTreeSet<PeriodBasis>> = BTreeMap::new();
    let mut reporters = BTreeSet::new();
    let mut counts = ValueCounts::default();
    let (mut restated_periods, mut repeated_labels) = (0_u64, 0_u64);
    let mut weeks: Option<(CivilDate, CivilDate)> = None;
    let mut rows = Vec::with_capacity(staged.len());
    for s in staged {
        let occurrence = occurrences
            .entry((
                s.reporter.clone(),
                s.item,
                s.measure.clone(),
                s.series.clone(),
                s.period,
            ))
            .or_insert(0);
        *occurrence = occurrence
            .checked_add(1)
            .ok_or_else(|| refusal(Some(s.line), "labels: too many repeated label rows"))?;
        if *occurrence > 1 {
            repeated_labels += 1;
        }
        let segment = match segment_starts.get(&s.reporter) {
            Some(first) if s.item == 6 && s.period.days.start >= *first => 2,
            _ => 1,
        };
        let start = s.period.days.start;
        weeks = Some(weeks.map_or((start, start), |(a, b)| (a.min(start), b.max(start))));
        items.entry(s.item).or_default().insert(s.period.basis);
        reporters.insert(s.reporter.clone());
        counts.add(&s.value);
        restated_periods += u64::from(s.filed.is_some());
        rows.push(PortalRow {
            gap: ep724::gap_in(&gaps, &s.reporter, s.period.days),
            key: CellKey {
                reporter: s.reporter,
                item: s.item,
                measure: s.measure,
                series: s.series,
                occurrence: *occurrence,
                segment,
                period: s.period,
                kind: s.kind,
                revision,
            },
            value: s.value,
            label: s.label,
            units: s.units,
            filed: s.filed,
        });
    }
    let (first_week, last_week) = weeks.expect("at least one record");
    let schema = layout.schema();
    Ok(PortalInterpreted {
        table: CanonicalTable::new(rows),
        receipt: PortalReceipt {
            layout,
            schema: (schema.major, schema.minor),
            input: BlobRef::for_bytes(bytes),
            columns: layout.columns().iter().map(|c| (*c).to_owned()).collect(),
            processed,
            records: records.len(),
            items,
            reporters,
            first_week,
            last_week,
            counts,
            restated_periods,
            analytics_zero_fill,
            repeated_labels,
            segment_starts,
            corrections: Corrections::NotExposed,
            gaps,
        },
    })
}

fn version() -> ParserVersion {
    let mut bytes = Vec::new();
    for code in [
        include_bytes!("portal.rs").as_slice(),
        include_bytes!("csv.rs"),
        include_bytes!("ep724.rs"),
    ] {
        bytes.extend_from_slice(ContentHash::hash(code).as_bytes());
    }
    ParserVersion(ContentHash::hash(&bytes))
}

/// The parser of one portal layout.
pub struct Ep724PortalParser(pub Layout);

impl Parser for Ep724PortalParser {
    type Row = PortalRow;

    fn source(&self) -> SrcId {
        source()
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<PortalRow>, ParseRefusal> {
        let manifest = snapshot.manifest();
        if manifest.source != source() {
            return Err(refusal(None, "snapshot source is not the STB portal"));
        }
        if manifest.schema != self.0.schema() {
            return Err(refusal(
                None,
                "layout: schema version matches no registered portal layout",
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
        let at = processed(&manifest.upstream).ok_or_else(|| {
            refusal(
                None,
                "revision: snapshot records no portal data_processed time",
            )
        })?;
        let read = portal(&bytes, at)?;
        if read.receipt.layout != self.0 {
            return Err(refusal(
                Some(1),
                "layout: column map is not this registration's layout",
            ));
        }
        Ok(read.table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processed_cut() {
        let cut = UpstreamMeta::LastModified("data_processed=2026-11-20T01:12:54+00:00".into());
        assert_eq!(processed(&cut), Some(UtcMillis::new(1_795_137_174_000)));
        for bad in [
            "data_processed=2026-11-20T01:12:54Z",
            "data_processed=2026-11-20 01:12:54+00:00",
            "data_processed=2026-11-20T24:00:00+00:00",
            "2026-11-20T01:12:54+00:00",
        ] {
            assert_eq!(processed(&UpstreamMeta::LastModified(bad.into())), None);
        }
        assert_eq!(processed(&UpstreamMeta::Absent), None);
    }

    #[test]
    fn layouts_are_distinct() {
        assert_ne!(Layout::Railroad.schema(), Layout::Chicago.schema());
        assert_eq!(RAILROAD_COLUMNS.iter().collect::<BTreeSet<_>>().len(), 25);
        assert_eq!(CHICAGO_COLUMNS.iter().collect::<BTreeSet<_>>().len(), 23);
        assert!(Layout::Railroad.measures(12).is_none());
        assert!(Layout::Chicago.measures(8).is_none());
        assert_eq!(iso_date("2026-02-29"), None);
        assert_eq!(iso_date("2026-2-28"), None);
        assert!(iso_date("2024-02-29").is_some());
    }
}
