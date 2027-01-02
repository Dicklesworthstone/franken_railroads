//! E-SRC step 1. Reuse Waybill's sealed manifests, parser registrations
//! and canonical rows. Only the location of the input bytes changes.
//! A missing store object must never fall back to the bundled examples.
use super::{
    BNSF_KNOWN_ANSWER, BlobRef, BlobStore, CommittedSnapshots, EXCERPTS, Entry, Excerpts,
    Interpretation, ParseRefusal, Parser, ParserRegistration, Snapshot, SnapshotId, TableDigest,
    publisher, refusal,
};
use crate::{fixture, schema::freight_schema};

mod iowa;
pub use iowa::{Iowa, iowa};

#[derive(Debug)]
pub enum R1Error {
    Input(ParseRefusal),
    Different,
}

impl From<ParseRefusal> for R1Error {
    fn from(e: ParseRefusal) -> Self {
        Self::Input(e)
    }
}

#[derive(Debug)]
pub struct R1Rebuild {
    pub products: crate::r1::compare::Products,
    pub expected: [TableDigest; 2],
}

/// Read exactly the two sealed publisher snapshots. Quarantined rows
/// never escape to the public excerpt registry, cache or caller.
pub fn r1(store: &dyn Store) -> Result<R1Rebuild, R1Error> {
    use super::{R1_720, R1_755};
    use crate::r1::{compare::Products, schedule720, schedule755};
    let entry = |name| {
        publisher(name)
            .map(|(e, _)| e)
            .ok_or_else(|| refusal(None, "R-1: missing publisher test registration"))
    };
    let set = Excerpts::from_store(&[entry(R1_720)?, entry(R1_755)?], Some(store))?;
    let (track, a) = set.measured_layer(R1_720, &schedule720::adapter())?;
    let (train, b) = set.measured_layer(R1_755, &schedule755::adapter())?;
    if track.table.digest != a || train.table.digest != b {
        return Err(R1Error::Different);
    }
    Ok(R1Rebuild {
        products: Products::read(&track.table, &train.table)?,
        expected: [a, b],
    })
}

/// Resolve only the publisher test basenames. An offline rebuild uses
/// the object store directly and has no access to this file reader.
pub fn r1_fixture(read: impl Fn(&'static str) -> Option<Vec<u8>>) -> Result<R1Rebuild, R1Error> {
    r1(&|address: Address| {
        if !address.quarantine {
            return None;
        }
        for parser in [super::R1_720, super::R1_755] {
            let (entry, name) = publisher(parser)?;
            let pins: super::Pins = serde_json::from_str(entry.pins).ok()?;
            if address.snapshot == pins.input.snapshot {
                return read(name);
            }
        }
        None
    })
}

const CONSOLIDATED: &str = "ep724.synthetic-consolidated";

macro_rules! workbook {
    ($name:expr, $layout:literal, $dir:literal, $reader:ident) => {
        super::Excerpt {
            parser: $name,
            src: "SRC-US-041",
            schema: $layout,
            reader: super::Reader::$reader,
            pins: include_str!(concat!(
                "../../../../fixtures/ingest/SRC-US-041/",
                $dir,
                "/snapshots.json"
            )),
            expected: include_str!(concat!(
                "../../../../fixtures/ingest/SRC-US-041/",
                $dir,
                "/expected.digest"
            )),
            inputs: &[],
        }
    };
}

/// The only capability used to supply a raw object to the rebuild.
/// The test-only publisher compartment is separate from Open inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address {
    pub snapshot: SnapshotId,
    pub blob: BlobRef,
    pub quarantine: bool,
}

pub trait Store {
    fn read(&self, address: Address) -> Option<Vec<u8>>;
}

impl<F: Fn(Address) -> Option<Vec<u8>>> Store for F {
    fn read(&self, address: Address) -> Option<Vec<u8>> {
        self(address)
    }
}

struct Input<'a> {
    store: &'a dyn Store,
    id: SnapshotId,
    quarantine: bool,
}

impl BlobStore for Input<'_> {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.store.read(Address {
            snapshot: self.id,
            blob: *blob,
            quarantine: self.quarantine,
        })
    }
}

pub(super) fn commit(
    snapshots: &mut CommittedSnapshots,
    snapshot: Snapshot,
    store: &dyn Store,
    quarantine: bool,
) -> Result<SnapshotId, ParseRefusal> {
    let input = Input {
        store,
        id: snapshot.id(),
        quarantine,
    };
    snapshots.commit(snapshot, &input)
}

/// Measured and expected digests remain separate. A mismatch is evidence
/// for the caller, never a new golden and never an admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub parser: &'static str,
    pub result: Interpretation,
    pub expected: TableDigest,
    pub synthetic: bool,
    pub quarantined_test_only: bool,
}

impl Comparison {
    pub fn equal(&self) -> bool {
        self.result.canonical == self.expected
    }
}

fn compare(set: &Excerpts) -> Result<Vec<Comparison>, ParseRefusal> {
    set.entries
        .iter()
        .map(|e| {
            let result = set
                .registry
                .recompute(&set.snapshots, e.snapshot, &e.registration)?;
            Ok(Comparison {
                parser: e.name,
                quarantined_test_only: result.schema.source.as_str() == "SRC-US-094",
                synthetic: matches!(e.name, fixture::PARSER_ID | CONSOLIDATED),
                result,
                expected: e.expected,
            })
        })
        .collect()
}

/// Every BD-0032 registration, including both Form 71 tables. The history
/// parser hashes each version's count vintage. Schedule 720 and 755 are
/// intentionally separate under CA-007. The private reader exposes only
/// the known answer's identity, never its table, source bytes or store.
pub fn golden(store: &dyn Store) -> Result<Vec<Comparison>, ParseRefusal> {
    let mut inputs = Vec::from(EXCERPTS);
    inputs.extend([
        workbook!(CONSOLIDATED, "1.0", "1.0", SyntheticConsolidated),
        workbook!("ep724.cp-2025-05-14", "2.0", "2.0/cp-2025-05-14", Carrier),
        workbook!("ep724.ns-2026-11-18", "2.0", "2.0/ns-2026-11-18", Carrier),
    ]);
    let (private, _) = publisher(BNSF_KNOWN_ANSWER)
        .ok_or_else(|| refusal(None, "missing publisher test registration"))?;
    inputs.push(private);
    let mut set = Excerpts::from_store(&inputs, Some(store))?;
    let [freight, _] = fixture::manifests()?;
    let snapshot = commit(&mut set.snapshots, freight, store, false)?;
    let registration = ParserRegistration {
        source: fixture::FreightParser.source(),
        schema: freight_schema(),
        parser: fixture::FreightParser.version(),
    };
    set.registry
        .register(registration.clone(), fixture::FreightParser)?;
    let expected = include_str!("../../../../fixtures/ingest/SRC-US-066/0.1/expected.digest")
        .trim_end_matches('\n')
        .parse()
        .map_err(|_| refusal(None, "invalid synthetic table pin"))?;
    set.entries.push(Entry {
        name: fixture::PARSER_ID,
        snapshot,
        registration,
        expected: TableDigest(expected),
    });
    compare(&set)
}
