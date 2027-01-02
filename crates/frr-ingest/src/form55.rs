//! FRA operational data (SRC-US-028, Socrata 8wvp-gjhh, Form 55).
//!
//! The reporting railroad identifies the system even where several codes
//! share a parent. Keep the raw location labels for audit. In particular,
//! mileage cannot be assigned to the county of a Class I headquarters.

use std::collections::BTreeSet;

use frr_core::ContentHash;
use frr_src::custody::UpstreamMeta;
use serde::{Deserialize, Serialize};

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId, csv, refusal,
};

/// Ordered fields in version 1.0 of the six-year view.
pub const HEADER: [&str; 34] = [
    "Railroad Code",
    "Railroad Name",
    "Report Month",
    "Year",
    "State Code",
    "State Name",
    "County Code",
    "County Name",
    "Freight Train Miles",
    "Passenger Train Miles",
    "Yard Switching Miles",
    "Other Train Miles",
    "Total Miles",
    "Employee Man Hours",
    "Passenger Miles",
    "Passengers Transported",
    "Locomotive Train Miles",
    "Motor Train Miles",
    "Railroad Type",
    "District",
    "Narrative",
    "Reporting Railroad SMT Grouping",
    "Reporting Railroad Class",
    "Reporting Parent Railroad Code",
    "Reporting Parent Railroad Name",
    "Reporting Railroad Holding Company",
    "Reporting Railroad Individual Class",
    "Reporting Railroad Passenger",
    "Reporting Railroad Commuter",
    "Reporting Railroad Switching Terminal",
    "Reporting Railroad Tourist",
    "Reporting Railroad Freight",
    "Reporting Railroad Short Line",
    "Report Key",
];

pub fn schema() -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new("SRC-US-028").expect("static source id"),
        major: 1,
        minor: 0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ReportingSystemMonth {
    pub railroad: String,
    pub year: u16,
    pub month: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestedSupport<'a> {
    ReportingSystemMonth(&'a ReportingSystemMonth),
    State,
    County,
    Corridor,
}

/// The reporting class and individual class may differ. In particular,
/// an affiliate need not be in the same class as its reporting parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Class {
    I,
    II,
    III,
    NotAssigned,
    Unassigned,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Provenance {
    pub state_code: String,
    pub state: String,
    pub county_code: Option<String>,
    pub county: String,
}

/// Whole miles, passenger-miles, passengers and employee hours as filed.
/// The reported total is preserved even if it disagrees with the parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Measures {
    pub freight_train_miles: u64,
    pub passenger_train_miles: u64,
    pub yard_switching_miles: u64,
    pub other_train_miles: u64,
    pub total_miles: u64,
    pub employee_hours: u64,
    pub passenger_miles: u64,
    pub passengers: u64,
    pub locomotive_train_miles: u64,
    pub motor_train_miles: u64,
}

impl Measures {
    pub fn total_minus_parts(&self) -> i128 {
        i128::from(self.total_miles)
            - i128::from(self.freight_train_miles)
            - i128::from(self.passenger_train_miles)
            - i128::from(self.yard_switching_miles)
            - i128::from(self.other_train_miles)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Monthly {
    pub support: ReportingSystemMonth,
    pub railroad_name: Option<String>,
    pub parent_code: Option<String>,
    pub parent_name: Option<String>,
    pub holding_company: Option<String>,
    pub reporting_class: Option<Class>,
    pub individual_class: Option<Class>,
    pub provenance: Provenance,
    measures: Measures,
}

impl Monthly {
    pub fn at_support(&self, request: RequestedSupport<'_>) -> Result<&Measures, ParseRefusal> {
        match request {
            RequestedSupport::ReportingSystemMonth(s) if s == &self.support => Ok(&self.measures),
            _ => Err(refusal(
                None,
                "Form 55: requires the reported system and month",
            )),
        }
    }
}

impl CanonicalRow for Monthly {
    fn key(&self) -> Vec<u8> {
        let mut key = self.support.railroad.as_bytes().to_vec();
        key.push(0);
        key.extend(self.support.year.to_be_bytes());
        key.push(self.support.month);
        key
    }
    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("Form 55 row serializes"))
    }
}

fn decode(row: &[String], n: u64) -> Result<Monthly, ParseRefusal> {
    let fail = |field| refusal(Some(n), field);
    let value = |i: usize| (!row[i].trim().is_empty()).then(|| row[i].clone());
    let class = |i: usize| {
        Ok(match row[i].as_str() {
            "" => None,
            "Class I" => Some(Class::I),
            "Class II" => Some(Class::II),
            "Class III" => Some(Class::III),
            "Not Assigned" => Some(Class::NotAssigned),
            "Unassigned" => Some(Class::Unassigned),
            _ => return Err(fail(HEADER[i])),
        })
    };
    let number = |i: usize| {
        let s = &row[i];
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(fail(HEADER[i]));
        }
        s.parse::<u64>().map_err(|_| fail(HEADER[i]))
    };
    let railroad = &row[0];
    if railroad.is_empty()
        || !railroad
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err(fail(HEADER[0]));
    }
    let month = number(2)?;
    if row[2].len() != 2 || !(1..=12).contains(&month) {
        return Err(fail(HEADER[2]));
    }
    let year = number(3)?;
    if row[3].len() != 4 || !(1000..=9999).contains(&year) {
        return Err(fail(HEADER[3]));
    }
    Ok(Monthly {
        support: ReportingSystemMonth {
            railroad: railroad.clone(),
            year: year as u16,
            month: month as u8,
        },
        railroad_name: value(1),
        parent_code: value(23),
        parent_name: value(24),
        holding_company: value(25),
        reporting_class: class(22)?,
        individual_class: class(26)?,
        provenance: Provenance {
            state_code: row[4].clone(),
            state: row[5].clone(),
            county_code: value(6),
            county: row[7].clone(),
        },
        measures: Measures {
            freight_train_miles: number(8)?,
            passenger_train_miles: number(9)?,
            yard_switching_miles: number(10)?,
            other_train_miles: number(11)?,
            total_miles: number(12)?,
            employee_hours: number(13)?,
            passenger_miles: number(14)?,
            passengers: number(15)?,
            locomotive_train_miles: number(16)?,
            motor_train_miles: number(17)?,
        },
    })
}

/// Read the unmodified CSV export, including quoted multi-line narratives.
/// Never aggregate by a parent, a county or the free-text report key.
pub fn interpret(bytes: &[u8]) -> Result<CanonicalTable<Monthly>, ParseRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal(None, "Form 55: invalid UTF-8"))?;
    let mut records = csv::iter(text).map(|r| r.map_err(|e| refusal(Some(e.record), e.detail)));
    if records.next().transpose()?.is_none_or(|h| h != HEADER) {
        return Err(refusal(Some(1), "Form 55: unexpected header"));
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for (i, record) in records.enumerate() {
        let n = i as u64 + 2;
        let row = decode(&record?, n)?;
        if !seen.insert(row.support.clone()) {
            return Err(refusal(
                Some(n),
                "Form 55: repeated reporting system and month",
            ));
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err(refusal(None, "Form 55: empty export"));
    }
    rows.sort_unstable_by(|a, b| a.support.cmp(&b.support));
    Ok(CanonicalTable::new(rows))
}

#[derive(Deserialize)]
struct Metadata {
    id: String,
    #[serde(rename = "rowsUpdatedAt")]
    rows_updated_at: i64,
    columns: Vec<Column>,
}
#[derive(Deserialize)]
struct Column {
    name: String,
}

pub struct Form55Parser;

impl Parser for Form55Parser {
    type Row = Monthly;

    fn source(&self) -> SrcId {
        schema().source
    }

    fn version(&self) -> ParserVersion {
        let mut bytes = Vec::new();
        for code in [
            include_bytes!("form55.rs").as_slice(),
            include_bytes!("csv.rs"),
        ] {
            bytes.extend_from_slice(ContentHash::hash(code).as_bytes());
        }
        ParserVersion(ContentHash::hash(&bytes))
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Self::Row>, ParseRefusal> {
        let m = snapshot.manifest();
        if m.source != self.source() || m.schema != schema() {
            return Err(refusal(None, "Form 55: unexpected source or schema"));
        }
        let read = |id: &BlobRef| {
            blobs
                .read(id)
                .filter(|b| BlobRef::for_bytes(b) == *id)
                .ok_or_else(|| refusal(None, "Form 55: blob missing or hash mismatch"))
        };
        let csv = match m.raw.as_slice() {
            [one] => one,
            // The Week-0 capture retains its dataset response before the CSV.
            [metadata, data] => {
                let parsed: Metadata = serde_json::from_slice(&read(metadata)?)
                    .map_err(|_| refusal(None, "Form 55: invalid metadata"))?;
                if parsed.id != "8wvp-gjhh"
                    || parsed.columns.iter().map(|c| c.name.as_str()).ne(HEADER)
                    || !matches!(m.upstream, UpstreamMeta::SocrataRowsUpdatedAt(at)
                        if Some(at.get()) == parsed.rows_updated_at.checked_mul(1000))
                {
                    return Err(refusal(None, "Form 55: mismatched dataset, columns or cut"));
                }
                data
            }
            _ => return Err(refusal(None, "Form 55: expected CSV and optional metadata")),
        };
        interpret(&read(csv)?)
    }
}
