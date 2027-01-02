//! SRC-US-094 known-answer **test only**. The pinned fixture contains
//! numerical rows, line numbers and column labels, extracted independently
//! from printed pages 63 and 64 using pdftotext -layout. Instructions and
//! the original PDF stay outside the registered Open excerpts. No publisher
//! row is supplied to parity, estimator or public carrier consumers.

use super::{Cell, FiledLine, Filing, Scope, at, mileage, road, tracks};
use crate::{CanonicalTable, ParseRefusal, refusal};
use frr_core::ContentHash;

fn bad() -> ParseRefusal {
    refusal(None, "R-1: mismatched publisher table layout")
}

/// The byte offsets are specific to the registered ASCII extract. Blanks
/// occupy real columns. Splitting on whitespace would move trackage rights
/// into the ownership column for Kentucky, among others.
fn amounts<const N: usize>(line: u16, s: &str, edges: &[usize]) -> Result<[Cell; N], ParseRefusal> {
    let mut out = [None; N];
    for (value, pair) in out.iter_mut().zip(edges.windows(2)) {
        let raw = s.get(pair[0]..pair[1]).ok_or_else(bad)?.trim();
        if raw.contains(',') {
            let mut groups = raw.split(',');
            let first = groups.next().ok_or_else(bad)?;
            if !(1..=3).contains(&first.len())
                || groups.any(|g| g.len() != 3)
                || !raw.bytes().all(|c| c.is_ascii_digit() || c == b',')
            {
                return Err(at(line, "R-1: malformed digit grouping"));
            }
        }
        *value = mileage(&raw.replace(',', ""), line)?;
    }
    Ok(out)
}

fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn body(s: &str, width: usize, stop: usize, line: u16) -> Result<&str, ParseRefusal> {
    let n = line.to_string();
    if s.get(..width).is_none_or(|x| x.trim() != n) || s.get(stop..).is_none_or(|x| x.trim() != n) {
        return Err(at(line, "R-1: missing or displaced printed line"));
    }
    s.get(width..stop).ok_or_else(bad)
}

fn extract(raw: &[u8]) -> Result<CanonicalTable<FiledLine>, ParseRefusal> {
    if !raw.is_ascii() {
        return Err(bad());
    }
    let lines = std::str::from_utf8(raw)
        .map_err(|_| bad())?
        .lines()
        .collect::<Vec<_>>();
    const HEAD: &str = "(a) (b) (c) (d) (e) (f) (g) (h) (i)";
    if lines.len() != 63
        || compact(lines[0]) != "Road Initials: BNSF Year: 2025 63"
        || compact(lines[1]) != "700. MILEAGE OPERATED AT CLOSE OF YEAR"
        || compact(lines[21])
            != "700. CANADIAN MILEAGE OPERATED AT THE CLOSE OF YEAR (INCLUDED IN SCHEDULE 700 ABOVE)"
        || compact(lines[29])
            != "702. MILES OF ROAD AT CLOSE OF YEAR - BY STATES AND TERRITORIES (SINGLE TRACK) 64"
        || [2, 22, 30].into_iter().any(|i| compact(lines[i]) != HEAD)
    {
        return Err(bad());
    }
    let filing = Filing {
        source: "SRC-US-094",
        respondent: "BNSF".into(),
        fiscal_year_end: "2025-12-31".into(),
        revision: ContentHash::hash(raw),
        instructions: "published pp. 62, 64",
    };
    let mut rows = Vec::new();
    let mut push = |line, schedule| {
        rows.push(FiledLine {
            filing: filing.clone(),
            line,
            schedule,
        })
    };
    for (scope, entries) in [
        (Scope::System, &lines[3..21]),
        (Scope::IncludedCanada, &lines[23..29]),
    ] {
        for (i, &s) in entries.iter().enumerate() {
            let line = if i + 1 == entries.len() {
                57
            } else {
                i as u16 + 1
            };
            let row = body(s, 6, 153, line)?;
            if scope == Scope::System && matches!(line, 10 | 12 | 17) {
                if !row.trim().is_empty() {
                    return Err(at(line, "R-1: unexpected line content"));
                }
                continue;
            }
            let tag = compact(s.get(6..42).ok_or_else(bad)?);
            let (label, share) = if tag.ends_with('%') {
                tag.split_once(' ').ok_or_else(bad)?
            } else {
                (tag.as_str(), "")
            };
            let fields = amounts(line, s, &[42, 61, 78, 94, 111, 127, 141, 153])?;
            push(line, tracks(scope, line, label, share, fields)?);
        }
    }
    for (i, &s) in lines[31..].iter().enumerate() {
        let line = i as u16 + 1;
        body(s, 36, 237, line)?;
        let name = compact(s.get(36..80).ok_or_else(bad)?);
        push(
            line,
            road(
                line,
                &name,
                amounts(line, s, &[80, 99, 120, 141, 162, 183, 203, 224, 237])?,
            )?,
        );
    }
    Ok(CanonicalTable::new(rows))
}

#[cfg(feature = "fixture-adapter")]
mod adapter {
    use super::*;
    use crate::{BlobStore, Parser, ParserVersion, SchemaVersion, Snapshot, SrcId};
    use frr_core::lane::LicenceLane;
    use frr_src::custody::AcquisitionDisposition;

    pub(crate) struct KnownAnswer;
    pub(crate) fn schema() -> SchemaVersion {
        SchemaVersion {
            source: SrcId::new("SRC-US-094").expect("publisher test id"),
            major: 1,
            minor: 0,
        }
    }
    impl Parser for KnownAnswer {
        type Row = FiledLine;
        fn source(&self) -> SrcId {
            schema().source
        }
        fn version(&self) -> ParserVersion {
            super::super::version(
                include_bytes!("publisher.rs"),
                b"quarantined numeric excerpt, layout 1",
            )
        }
        fn parse(
            &self,
            snapshot: &Snapshot,
            blobs: &dyn BlobStore,
        ) -> Result<CanonicalTable<FiledLine>, ParseRefusal> {
            if snapshot.manifest().lane != LicenceLane::Private
                || snapshot.manifest().acquisition != AcquisitionDisposition::CompleteUnpinned
            {
                return Err(refusal(
                    None,
                    "R-1: publisher test requires internal quarantine",
                ));
            }
            extract(&super::super::input(snapshot, blobs, schema())?)
        }
    }
}
#[cfg(feature = "fixture-adapter")]
pub(crate) use adapter::{KnownAnswer, schema};

#[cfg(test)]
mod tests;
