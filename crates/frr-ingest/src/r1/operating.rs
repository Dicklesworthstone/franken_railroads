//! Common filing identity and numeric rules for operating schedules.
//! Table keys bind both the instruction snapshot and the filed revision.
//! The same calendar year or the same respondent does not imply common scope.
use super::{Filing, at, workbook::R1Workbook};
use crate::{BlobStore, ParseRefusal, ParserVersion, Snapshot, SnapshotId, refusal, units};
use frr_core::{
    ContentHash,
    lane::LicenceLane,
    quantity::{Rational, Rounding},
};
use frr_src::custody::AcquisitionDisposition;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stamp {
    pub filing: Filing,
    pub instructions_snapshot: SnapshotId,
}

impl Stamp {
    pub(super) fn key(&self, schedule: u16, line: u16, column: char) -> Vec<u8> {
        let mut key = self.instructions_snapshot.0.0.to_vec();
        key.extend(self.filing.revision.to_bytes());
        key.extend(schedule.to_be_bytes());
        key.extend(line.to_be_bytes());
        key.extend((column as u32).to_be_bytes());
        key
    }
}

pub(super) fn version(code: &[&[u8]]) -> ParserVersion {
    let mut sources = Vec::new();
    for file in [
        include_bytes!("operating.rs").as_slice(),
        include_bytes!("workbook.rs"),
    ]
    .into_iter()
    .chain(code.iter().copied())
    {
        sources.extend(ContentHash::hash(file).to_bytes());
    }
    super::version(&sources, include_bytes!("../xlsx.rs"))
}

pub(super) fn stb<T>(
    snapshot: &Snapshot,
    blobs: &dyn BlobStore,
    instructions: &'static str,
    process: impl FnOnce(&R1Workbook<'_>, Stamp) -> Result<T, ParseRefusal>,
) -> Result<T, ParseRefusal> {
    let m = snapshot.manifest();
    let from = m.data_period.from;
    let to = m.data_period.to;
    if m.lane != LicenceLane::Open
        || !matches!(
            m.acquisition,
            AcquisitionDisposition::Complete { .. } | AcquisitionDisposition::CompleteUnpinned
        )
        || (from.year(), from.month(), from.day()) != (2025, 1, 1)
        || (to.year(), to.month(), to.day()) != (2025, 12, 31)
    {
        return Err(refusal(None, "R-1: expected a complete Open 2025 filing"));
    }
    let bytes = super::input(snapshot, blobs, super::schema())?;
    let book = R1Workbook::open(&bytes)?;
    let mut filing = book.filing().clone();
    filing.instructions = instructions;
    process(
        &book,
        Stamp {
            filing,
            instructions_snapshot: snapshot.id(),
        },
    )
}

/// Preserve the distinction between no reported amount and a blocked
/// cell. Numeric values are the exact filed lexemes, including any extra
/// Excel precision. Display rounding is a separate reporting operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Amount {
    Blank,
    NotApplicable,
    Number(Rational),
}

impl Amount {
    pub(super) fn parse(line: u16, text: &str, na: &str) -> Result<Self, ParseRefusal> {
        if text.is_empty() {
            return Ok(Self::Blank);
        }
        if text == na {
            return Ok(Self::NotApplicable);
        }
        let amount = units::decimal(text).map_err(|_| at(line, "R-1: invalid numeric cell"))?;
        if amount.num < 0 {
            return Err(at(line, "R-1: negative operating statistic"));
        }
        Ok(Self::Number(amount))
    }

    pub(super) fn required(self, line: u16) -> Result<Rational, ParseRefusal> {
        match self {
            Self::Number(x) if x.num >= 0 => Ok(x),
            _ => Err(at(line, "R-1: required amount missing or invalid")),
        }
    }
}

/// A reporting boundary returns both the scaled integer and its exact
/// pre-rounding value. HYPOTHESIS: nearest, ties to even when the form
/// specifies decimal places and no tie convention. Published whole-cell
/// products on the BNSF layout need no tie decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Reported {
    pub exact: Rational,
    pub scale: u32,
    pub rounded: i128,
    pub rounding: Rounding,
}

pub(super) fn report(exact: Rational, scale: u32) -> Result<Reported, ParseRefusal> {
    let rounding = Rounding::HalfEven;
    let (rounded, _) = exact
        .checked_mul(Rational::from_integer(i128::from(scale)))
        .and_then(|v| v.rounded(rounding))
        .map_err(|_| overflow())?;
    Ok(Reported {
        exact,
        scale,
        rounded,
        rounding,
    })
}

pub(super) fn overflow() -> ParseRefusal {
    refusal(
        None,
        "R-1: operating statistic outside exact arithmetic range",
    )
}

/// The publisher's terms are unresolved. Bind the private acquisition
/// and its page locator independently. No public parser registers it.
#[cfg(test)]
pub(super) fn quarantined(
    raw: &[u8],
    pins: &str,
    instructions: &'static str,
) -> Result<Stamp, ParseRefusal> {
    use crate::{BlobRef, CommittedSnapshots, SchemaVersion, SrcId};
    use frr_core::time::{CivilDate, UtcMillis};
    use frr_src::custody::{
        AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval, UpstreamMeta,
    };
    use serde::Deserialize;
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PublisherPin {
        origin: String,
        source: String,
        schema: String,
        retrieved_at_ms: i64,
        last_modified: String,
        from: String,
        to: String,
        input: Input,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Input {
        blob: BlobRef,
        snapshot: SnapshotId,
    }
    struct Local<'a>(&'a [u8]);
    impl BlobStore for Local<'_> {
        fn read(&self, key: &BlobRef) -> Option<Vec<u8>> {
            (BlobRef::for_bytes(self.0) == *key).then(|| self.0.to_vec())
        }
    }
    let bad = || refusal(None, "R-1: publisher test snapshot or layout mismatch");
    let p: PublisherPin = serde_json::from_str(pins).map_err(|_| bad())?;
    if p.source != "SRC-US-094"
        || p.schema != "1.0"
        || p.from != "2025-01-01"
        || p.to != "2025-12-31"
    {
        return Err(bad());
    }
    let source = SrcId::new(p.source).map_err(|_| bad())?;
    let snapshot = Snapshot::seal(AcquisitionManifest {
        source: source.clone(),
        entry_version: 1,
        schema: SchemaVersion {
            source,
            major: 1,
            minor: 0,
        },
        retrieved_at: UtcMillis::new(p.retrieved_at_ms),
        retrieval: Retrieval::Archive { origin: p.origin },
        raw: vec![p.input.blob],
        upstream: UpstreamMeta::LastModified(p.last_modified),
        published: None,
        data_period: DataPeriod {
            from: CivilDate::new(2025, 1, 1).expect("filing start"),
            to: CivilDate::new(2025, 12, 31).expect("filing close"),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Private,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    });
    if snapshot.id() != p.input.snapshot {
        return Err(bad());
    }
    let mut store = CommittedSnapshots::default();
    let id = store.commit(snapshot, &Local(raw))?;
    Ok(Stamp {
        filing: Filing {
            source: "SRC-US-094",
            respondent: "BNSF".into(),
            fiscal_year_end: p.to,
            revision: ContentHash::hash(raw),
            instructions,
        },
        instructions_snapshot: id,
    })
}

/// The closed excerpt adapter receives a committed private snapshot. It
/// cannot be installed by an external caller or return rows through Cab.
#[cfg(feature = "fixture-adapter")]
pub(crate) struct Publisher<R> {
    pub(super) instructions: &'static str,
    pub(super) version: ParserVersion,
    pub(super) read: fn(&[u8], Stamp) -> Result<crate::CanonicalTable<R>, ParseRefusal>,
}

#[cfg(feature = "fixture-adapter")]
impl<R: crate::CanonicalRow> crate::Parser for Publisher<R> {
    type Row = R;
    fn source(&self) -> crate::SrcId {
        super::publisher::schema().source
    }
    fn version(&self) -> ParserVersion {
        self.version
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<crate::CanonicalTable<R>, ParseRefusal> {
        let m = snapshot.manifest();
        if m.lane != LicenceLane::Private
            || m.acquisition != AcquisitionDisposition::CompleteUnpinned
            || (
                m.data_period.from.year(),
                m.data_period.from.month(),
                m.data_period.from.day(),
            ) != (2025, 1, 1)
            || (
                m.data_period.to.year(),
                m.data_period.to.month(),
                m.data_period.to.day(),
            ) != (2025, 12, 31)
        {
            return Err(refusal(
                None,
                "R-1: expected private publisher test for 2025",
            ));
        }
        let raw = super::input(snapshot, blobs, super::publisher::schema())?;
        let stamp = Stamp {
            filing: Filing {
                source: "SRC-US-094",
                respondent: "BNSF".into(),
                fiscal_year_end: "2025-12-31".into(),
                revision: ContentHash::hash(&raw),
                instructions: self.instructions,
            },
            instructions_snapshot: snapshot.id(),
        };
        (self.read)(&raw, stamp)
    }
}

/// Reject malformed thousands separators before removing them.
#[cfg(any(test, feature = "fixture-adapter"))]
pub(super) fn printed(line: u16, text: &str, na: &str) -> Result<Amount, ParseRefusal> {
    if text.contains(',') {
        let mut groups = text.split(',');
        let leading = groups.next().unwrap_or_default();
        if !(1..=3).contains(&leading.len())
            || groups.any(|g| g.len() != 3)
            || !text.bytes().all(|c| c.is_ascii_digit() || c == b',')
        {
            return Err(at(line, "R-1: malformed digit grouping"));
        }
    }
    Amount::parse(line, &text.replace(',', ""), na)
}
