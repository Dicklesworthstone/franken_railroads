//! Synthetic freight rows for the framework exercise. This module ships no
//! network connector and provides no authority to admit or publish a table.
use std::collections::BTreeSet;

use frr_core::{
    digest::ContentHash,
    money::Currency,
    quantity::{DurationMs, Mm, Rational},
    time::{CivilDate, UtcMillis},
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};
use serde::Deserialize;

use crate::{
    BlobRef, BlobStore, CanonicalTable, CommittedSnapshots, Interpretation, ParseRefusal, Parser,
    ParserRegistration, ParserRegistry, ParserVersion, Snapshot, SnapshotId, SrcId, refusal,
    schema::{FieldFlag, FieldFlags, FreightField, FreightRow, MASS_ROUNDING, freight_schema},
    units,
};

const INPUT: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-066/0.1/input.csv");
const MALFORMED: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-066/0.1/malformed.csv");
const PINS: &str = include_str!("../../../fixtures/ingest/SRC-US-066/0.1/snapshots.json");
pub const PARSER_ID: &str = "fixture.freight.v1";

pub struct FreightParser;

impl Parser for FreightParser {
    type Row = FreightRow;
    fn source(&self) -> SrcId {
        freight_schema().source
    }
    fn version(&self) -> ParserVersion {
        // The adapter, its schema and its conversion rules all affect identity.
        let mut bytes = Vec::new();
        for source in [
            include_bytes!("fixture.rs").as_slice(),
            include_bytes!("schema.rs"),
            include_bytes!("units.rs"),
        ] {
            bytes.extend_from_slice(ContentHash::hash(source).as_bytes());
        }
        ParserVersion(ContentHash::hash(&bytes))
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<FreightRow>, ParseRefusal> {
        let manifest = snapshot.manifest();
        let [blob] = manifest.raw.as_slice() else {
            return Err(refusal(None, "expected one freight blob"));
        };
        if manifest.schema != freight_schema() || manifest.source != self.source() {
            return Err(refusal(None, "expected freight fixture schema 0.1"));
        }
        let bytes = blobs
            .read(blob)
            .ok_or_else(|| refusal(None, "freight blob unavailable"))?;
        // Parser::parse can also be called by the source admission boundary,
        // without going through CommittedSnapshots.
        if BlobRef::for_bytes(&bytes) != *blob {
            return Err(refusal(None, "freight blob hash mismatch"));
        }
        let mut lines = std::str::from_utf8(&bytes)
            .map_err(|_| refusal(None, "expected UTF-8"))?
            .lines();
        if lines.next() != Some("id,statute_miles,short_tons,seconds,usd") {
            return Err(refusal(None, "unexpected freight header or units"));
        }
        let mut rows = Vec::new();
        let mut keys = BTreeSet::new();
        for (offset, line) in (1u64..).zip(lines) {
            let row = parse_row(offset, line)?;
            if !keys.insert(row.id) {
                return Err(refusal(Some(offset), "id: duplicate freight key"));
            }
            rows.push(row);
        }
        if rows.is_empty() {
            return Err(refusal(None, "empty freight table"));
        }
        Ok(CanonicalTable::new(rows))
    }
}

/// This schema accepts only bare numeric fields. It has no quoted fields or
/// implicit nulls. Diagnostics name trusted fields and never echo raw bytes.
fn parse_row(n: u64, line: &str) -> Result<FreightRow, ParseRefusal> {
    let mut fields = line.split(',');
    let (Some(id), Some(miles), Some(tons), Some(seconds), Some(usd), None) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ) else {
        return Err(refusal(Some(n), "expected five freight fields"));
    };
    let field = |name: &'static str| {
        move |mut err: ParseRefusal| {
            err.row = Some(n);
            err.detail = format!("{name}: {}", err.detail);
            err
        }
    };
    let id = id
        .parse()
        .map_err(|_| refusal(Some(n), "id: expected an unsigned integer"))?;
    let distance = units::decimal(miles)
        .and_then(|v| units::distance(v, "statute_mile"))
        .map_err(field("statute_miles"))?;
    let (mass, residual) = units::decimal(tons)
        .and_then(|v| units::mass(v, "short_ton", MASS_ROUNDING))
        .map_err(field("short_tons"))?;
    let elapsed = units::decimal(seconds)
        .and_then(|v| units::duration(v, "s"))
        .map_err(field("seconds"))?;
    let charge = units::decimal(usd)
        .and_then(|v| units::money(v, Currency::Usd))
        .map_err(field("usd"))?;
    let mut flags = FieldFlags::new();
    if residual != Rational::ZERO {
        flags
            .entry(FreightField::Mass)
            .or_default()
            .insert(FieldFlag::Rounded);
    }
    if elapsed == DurationMs::ZERO && distance != Mm::ZERO {
        flags
            .entry(FreightField::Elapsed)
            .or_default()
            .insert(FieldFlag::Suspect);
    }
    Ok(FreightRow {
        id,
        distance,
        mass,
        elapsed,
        charge,
        flags,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    origin: String,
    source: SrcId,
    schema: String,
    retrieved_at_ms: i64,
    period: String,
    input: SnapshotPin,
    malformed: SnapshotPin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotPin {
    snapshot: SnapshotId,
    blob: BlobRef,
}

struct Raw(&'static [u8]);
impl BlobStore for Raw {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == BlobRef::for_bytes(self.0)).then(|| self.0.to_vec())
    }
}

/// Bind a fixture to its independent manifest and blob addresses. Only
/// registered addresses can be passed to the interpreter, never a path.
pub struct Fixtures {
    snapshots: CommittedSnapshots,
    pub input: SnapshotId,
    pub malformed: SnapshotId,
    registration: ParserRegistration,
    registry: ParserRegistry,
}

/// Seal the same two manifests for both the bundled demonstration and
/// the external snapshot store. Only the latter supplies rebuild bytes.
pub(crate) fn manifests() -> Result<[Snapshot; 2], ParseRefusal> {
    let pins: Pins =
        serde_json::from_str(PINS).map_err(|_| refusal(None, "invalid fixture pins"))?;
    let schema = freight_schema();
    if pins.source != schema.source || pins.schema != "0.1" || pins.period != "2026-01-01" {
        return Err(refusal(None, "unexpected freight fixture registration"));
    }
    let day = CivilDate::new(2026, 1, 1).expect("fixed fixture date");
    let seal = |pin: &SnapshotPin| {
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source: schema.source.clone(),
            entry_version: 1,
            schema: schema.clone(),
            retrieved_at: UtcMillis::new(pins.retrieved_at_ms),
            retrieval: Retrieval::Archive {
                origin: pins.origin.clone(),
            },
            raw: vec![pin.blob],
            upstream: UpstreamMeta::Absent,
            published: None,
            data_period: DataPeriod { from: day, to: day },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        if snapshot.id() != pin.snapshot {
            return Err(refusal(None, "fixture manifest digest mismatch"));
        }
        Ok(snapshot)
    };
    Ok([seal(&pins.input)?, seal(&pins.malformed)?])
}

impl Fixtures {
    pub fn load() -> Result<Self, ParseRefusal> {
        let [good, bad] = manifests()?;
        let mut snapshots = CommittedSnapshots::default();
        let input = snapshots.commit(good, &Raw(INPUT))?;
        let malformed = snapshots.commit(bad, &Raw(MALFORMED))?;
        let schema = freight_schema();
        let registration = ParserRegistration {
            source: schema.source.clone(),
            schema,
            parser: FreightParser.version(),
        };
        let mut registry = ParserRegistry::default();
        registry.register(registration.clone(), FreightParser)?;
        Ok(Self {
            snapshots,
            input,
            malformed,
            registration,
            registry,
        })
    }

    pub fn registration(&self) -> &ParserRegistration {
        &self.registration
    }

    pub fn snapshots(&self) -> &CommittedSnapshots {
        &self.snapshots
    }

    pub fn interpret(
        &mut self,
        snapshot: &str,
        parser: &str,
    ) -> Result<Interpretation, ParseRefusal> {
        let id = SnapshotId(
            snapshot
                .parse()
                .map_err(|_| refusal(None, "expected a snapshot id"))?,
        );
        if parser != PARSER_ID && parser != self.registration.parser.0.to_string() {
            return Err(refusal(None, "unregistered fixture parser"));
        }
        self.registry
            .interpret(&self.snapshots, id, &self.registration)
    }
}
