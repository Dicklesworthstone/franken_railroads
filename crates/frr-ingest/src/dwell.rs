//! BD-0032.3. Align EP 724 item 2 readings on a pinned set of revisions.
//! A carrier workbook, a portal process time and a mirror submission are
//! different clocks. Keep each source's CellKey and value intact. The
//! common key locates candidates for BD-0033, without certifying an alias,
//! agreement within rounding or eligibility for historical substitution.
use std::collections::BTreeMap;

use frr_core::time::{CivilDate, UtcMillis};

use crate::{
    BlobRef, TableDigest,
    agtransport::{self, MirrorInterpreted},
    carrier::CarrierInterpreted,
    ep724::{CellKey, Days, Ep724Row, Period, ReportKind, Revision},
    portal::{Layout, PortalInterpreted, PortalRow, TypedDates},
};

/// Bind the actual interpreted datasets. Submission dates alone recur
/// across corrected exports, as do processing times across portal feeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cut {
    pub workbook: BlobRef,
    pub portal_input: BlobRef,
    pub processed: UtcMillis,
    pub mirror_table: TableDigest,
    pub updated_at_ms: i64,
    pub submitted: CivilDate,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Series {
    Terminal(String),
    System,
}

/// Weekly terminal dwell in hours. Keep a differing period typed by
/// the filer visible even if the portal's analytics week would match.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub cut: Cut,
    pub reporter: String,
    pub series: Series,
    pub occurrence: u16,
    pub segment: u16,
    pub period: Period,
    pub filed: Option<TypedDates>,
    pub gap: Option<Days>,
}

#[derive(Debug, Default)]
pub struct Readings<'a> {
    pub carrier: Option<&'a Ep724Row>,
    pub portal: Option<&'a PortalRow>,
    pub mirror: Option<&'a Ep724Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Table,
    Dataset,
    Revision,
    Definition,
    AmbiguousLabel,
}

pub(crate) const WORKBOOK_HOURS: &str = "Weekly Average Terminal Dwell Time Excluding Cars on Run-Through Trains Measured in Hours for 10 Largest Terminals and Overall System in Terms of Railcars Processed";

impl Cut {
    fn key(
        self,
        raw: &CellKey,
        gap: Option<Days>,
        filed: Option<TypedDates>,
        system: &str,
    ) -> Result<Key, Fault> {
        let [category, terminal, detail] = &raw.series;
        if raw.kind != ReportKind::Weekly
            || raw.item != 2
            || !category.is_empty()
            || !detail.is_empty()
            || terminal.trim().is_empty()
        {
            return Err(Fault::Definition);
        }
        let series = if terminal == system {
            Series::System
        } else {
            // Preserve punctuation, yard suffixes and reporting perimeters.
            // Two labels in one file that would fold together are ambiguous.
            Series::Terminal(terminal.to_ascii_uppercase())
        };
        Ok(Key {
            cut: self,
            reporter: raw.reporter.clone(),
            series,
            occurrence: raw.occurrence,
            segment: raw.segment,
            period: raw.period,
            filed,
            gap,
        })
    }
}

/// Outer join of all three readings. The caller selects a submission
/// explicitly, so a later correction cannot overwrite an earlier cell.
/// An absent reading remains distinct from a present blank or missing value.
pub fn index<'a>(
    carrier: &'a CarrierInterpreted,
    portal: &'a PortalInterpreted,
    mirror: &'a MirrorInterpreted,
    submitted: CivilDate,
) -> Result<BTreeMap<Key, Readings<'a>>, Fault> {
    if portal.receipt.layout != Layout::Railroad
        || Some(&mirror.receipt.dataset) != agtransport::dataset("SRC-US-043")
        || mirror.receipt.item != 2
    {
        return Err(Fault::Dataset);
    }
    if !carrier.table.verify() || !portal.table.verify() || !mirror.table.verify() {
        return Err(Fault::Table);
    }
    let cut = Cut {
        workbook: carrier.receipt.workbook,
        portal_input: portal.receipt.input,
        processed: portal.receipt.processed,
        mirror_table: mirror.table.digest,
        updated_at_ms: mirror.receipt.rows_updated_at.ok_or(Fault::Revision)?,
        submitted,
    };
    let mut rows = BTreeMap::<Key, Readings<'a>>::new();
    for row in carrier.table.rows.iter().filter(|r| r.key.item == 2) {
        if row.key.revision
            != (Revision::Carrier {
                workbook: cut.workbook,
            })
        {
            return Err(Fault::Revision);
        }
        if row.key.measure != WORKBOOK_HOURS {
            return Err(Fault::Definition);
        }
        let key = cut.key(&row.key, row.gap, None, "System")?;
        if rows.entry(key).or_default().carrier.replace(row).is_some() {
            return Err(Fault::AmbiguousLabel);
        }
    }
    for row in portal.table.rows.iter().filter(|r| r.key.item == 2) {
        if row.key.revision
            != (Revision::Portal {
                processed: cut.processed,
            })
        {
            return Err(Fault::Revision);
        }
        if row.key.measure != "Average Terminal Dwell Time" || row.units != "hours" {
            return Err(Fault::Definition);
        }
        let key = cut.key(&row.key, row.gap, row.filed, "System")?;
        if rows.entry(key).or_default().portal.replace(row).is_some() {
            return Err(Fault::AmbiguousLabel);
        }
    }
    for row in &mirror.table.rows {
        let Revision::Mirror { submitted: date } = row.key.revision else {
            return Err(Fault::Revision);
        };
        if date != submitted {
            continue;
        }
        if row.key.measure != "Value" {
            return Err(Fault::Definition);
        }
        let key = cut.key(&row.key, row.gap, None, "System Average")?;
        if rows.entry(key).or_default().mirror.replace(row).is_some() {
            return Err(Fault::AmbiguousLabel);
        }
    }
    Ok(rows)
}
