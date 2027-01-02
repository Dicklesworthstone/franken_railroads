//! Committed source fixtures, sealed as Archive snapshots so the
//! Cab can interpret them read-only: the nine AgTransport datasets (USDA AMS,
//! public domain), the two STB Open Data Portal EP 724 layouts, one
//! carrier's weekly EP 724 workbook (STB, public domain), 38 current Form 71
//! crossing records and every superseded version of eight crossings (FRA,
//! public domain), and 20 NARN arcs and 30 nodes as one query page each with
//! their layer description and object-id list (BTS / FRA, public domain),
//! the STB R-1 workbook and the FRA Form 55 excerpt. The publisher
//! known answer has a separate test reader and never enters this Open set.
//! Each excerpt's manifest is pinned in
//! `fixtures/ingest/<SRC>/<schema>/snapshots.json` (snapshot id and blob
//! address computed outside this crate). Its table must also match the
//! companion expected.digest. Nothing here fetches, admits or publishes.

use frr_core::time::{CivilDate, UtcMillis};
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
    ParserRegistration, ParserRegistry, SchemaVersion, Snapshot, SnapshotId, SrcId, TableDigest,
    agtransport::{self, AuctionBidParser, FuelSurchargeParser, MirrorParser},
    carrier,
    ep724::Ep724LegacyParser,
    form55::{self, Form55Parser},
    form71::{self, Form71CurrentParser, Form71HistoryParser},
    narn::{self, NarnLinesParser, NarnNodesParser},
    portal::{self, Ep724PortalParser, Layout},
    r1::{self, StbParser, publisher},
    refusal,
};

pub mod offline;
pub const STB_R1: &str = "r1.700_702.stb";
pub const R1_720: &str = "r1-720";
pub const R1_755: &str = "r1-755";
pub const BNSF_KNOWN_ANSWER: &str = "r1.700_702.bnsf_known_answer";
pub const FORM55: &str = "form55";

/// The parser id of the STB portal's railroad layout (SRC-US-042 schema 1.0).
pub const PORTAL: &str = "ep724.portal";
/// The parser id of the STB portal's Chicago gateway layout (SRC-US-042 schema 2.0).
pub const PORTAL_CHICAGO: &str = "ep724.portal.chicago";
/// The parser id of the EP 724 workbooks (SRC-US-041); the excerpt is a carrier
/// workbook (schema 2.0).
pub const LEGACY: &str = "ep724.legacy";
/// The parser id of the current Form 71 crossing records (SRC-US-021 schema 1.0).
pub const FORM71: &str = "form71.current";
/// The parser id of the superseded Form 71 versions (SRC-US-022 schema 1.0).
pub const FORM71_HISTORY: &str = "form71.history";
/// The parser id of the NARN lines layer (SRC-NA-001 schema 1.0).
pub const NARN_LINES: &str = "narn.lines";
/// The parser id of the NARN nodes layer (SRC-NA-002 schema 1.0).
pub const NARN_NODES: &str = "narn.nodes";

/// What reads an excerpt.
#[derive(Clone, Copy)]
enum Reader {
    Mirror,
    AuctionBids,
    FuelSurcharges,
    Portal(Layout),
    Carrier,
    SyntheticConsolidated,
    Form71,
    Form71History,
    Form55,
    StbR1,
    QuarantinedPublisher(Publisher),
    NarnLines,
    NarnNodes,
}

#[derive(Clone, Copy)]
enum Publisher {
    Mileage,
    Track,
    Statistics,
}

struct Excerpt<'a> {
    parser: &'static str,
    src: &'static str,
    schema: &'static str,
    reader: Reader,
    pins: &'static str,
    expected: &'static str,
    /// The raw blobs, in manifest order.
    inputs: &'a [&'a [u8]],
}

macro_rules! excerpt {
    ($parser:expr, $src:literal, $schema:literal, $reader:expr) => {
        excerpt!($parser, $src, $schema, $reader, ["input.csv"])
    };
    ($parser:expr, $src:literal, $schema:literal, $reader:expr, [$($input:literal),+]) => {
        Excerpt {
            parser: $parser,
            src: $src,
            schema: $schema,
            reader: $reader,
            pins: include_str!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/",
                $schema,
                "/snapshots.json"
            )),
            expected: include_str!(concat!(
                "../../../fixtures/ingest/", $src, "/", $schema, "/expected.digest"
            )),
            inputs: &[$(include_bytes!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/",
                $schema,
                "/",
                $input
            ))),+],
        }
    };
}

const EXCERPTS: [Excerpt<'static>; 18] = [
    excerpt!(STB_R1, "SRC-US-032", "1.0", Reader::StbR1, ["input.xlsx"]),
    excerpt!(FORM55, "SRC-US-028", "1.0", Reader::Form55),
    excerpt!(
        "agtransport.SRC-US-043",
        "SRC-US-043",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-044",
        "SRC-US-044",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-045",
        "SRC-US-045",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-046",
        "SRC-US-046",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-047",
        "SRC-US-047",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-048",
        "SRC-US-048",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-049",
        "SRC-US-049",
        "1.0",
        Reader::Mirror
    ),
    excerpt!(
        "agtransport.SRC-US-050",
        "SRC-US-050",
        "1.0",
        Reader::AuctionBids
    ),
    excerpt!(
        "agtransport.SRC-US-051",
        "SRC-US-051",
        "1.0",
        Reader::FuelSurcharges
    ),
    excerpt!(
        PORTAL,
        "SRC-US-042",
        "1.0",
        Reader::Portal(Layout::Railroad)
    ),
    excerpt!(
        PORTAL_CHICAGO,
        "SRC-US-042",
        "2.0",
        Reader::Portal(Layout::Chicago)
    ),
    excerpt!(LEGACY, "SRC-US-041", "2.0", Reader::Carrier, ["input.xlsx"]),
    excerpt!(FORM71, "SRC-US-021", "1.0", Reader::Form71),
    excerpt!(FORM71_HISTORY, "SRC-US-022", "1.0", Reader::Form71History),
    excerpt!(
        NARN_LINES,
        "SRC-NA-001",
        "1.0",
        Reader::NarnLines,
        ["layer.json", "ids.json", "page-1.json"]
    ),
    excerpt!(
        NARN_NODES,
        "SRC-NA-002",
        "1.0",
        Reader::NarnNodes,
        ["layer.json", "ids.json", "page-1.json"]
    ),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    origin: String,
    source: String,
    schema: String,
    retrieved_at_ms: i64,
    /// Socrata `rowsUpdatedAt`, for the AgTransport and Form 71 captures.
    #[serde(default)]
    rows_updated_at_ms: Option<i64>,
    /// The archive's pinned cut, verbatim, for the portal captures; the
    /// capture's HTTP `Last-Modified` for a carrier workbook.
    #[serde(default)]
    last_modified: Option<String>,
    /// The ArcGIS layer's `dataLastEditDate`, for the NARN captures.
    #[serde(default)]
    arcgis_edit_ms: Option<i64>,
    from: String,
    to: String,
    input: PinnedInput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinnedInput {
    snapshot: SnapshotId,
    /// The one raw blob of a single-file excerpt.
    #[serde(default)]
    blob: Option<BlobRef>,
    /// The raw blobs of a multi-file excerpt, in manifest order.
    #[serde(default)]
    blobs: Vec<BlobRef>,
}

impl PinnedInput {
    fn raw(&self) -> Vec<BlobRef> {
        self.blob.iter().chain(&self.blobs).copied().collect()
    }
}

struct Raw<'a>(&'a [&'a [u8]]);

impl BlobStore for Raw<'_> {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|bytes| *blob == BlobRef::for_bytes(bytes))
            .map(|bytes| bytes.to_vec())
    }
}

/// The parser id of an AgTransport dataset: `agtransport.<SRC>`.
pub fn parser_id(src: &str) -> String {
    format!("agtransport.{src}")
}

/// Whether `parser` names one of the committed excerpts' parsers.
pub fn handles(parser: &str) -> bool {
    matches!(parser, R1_720 | R1_755) || EXCERPTS.iter().any(|e| e.parser == parser)
}

impl Excerpt<'_> {
    fn seal(&self, pins: &Pins) -> Result<Snapshot, ParseRefusal> {
        let schema = self.schema()?;
        if pins.source != self.src || pins.schema != self.schema {
            return Err(refusal(None, "excerpt pins: unexpected registration"));
        }
        let source = SrcId::new(self.src)
            .map_err(|_| refusal(None, "excerpt pins: unregistered dataset"))?;
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema: schema.clone(),
            retrieved_at: UtcMillis::new(pins.retrieved_at_ms),
            retrieval: Retrieval::Archive {
                origin: pins.origin.clone(),
            },
            raw: pins.input.raw(),
            upstream: self.upstream(pins)?,
            published: None,
            data_period: DataPeriod {
                from: iso(&pins.from)?,
                to: iso(&pins.to)?,
            },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: if matches!(self.reader, Reader::QuarantinedPublisher(_)) {
                quarantined_taint(&source)?
            } else {
                LicenceLane::Open
            },
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        if snapshot.id() != pins.input.snapshot {
            return Err(refusal(None, "excerpt manifest digest mismatch"));
        }
        Ok(snapshot)
    }

    fn schema(&self) -> Result<SchemaVersion, ParseRefusal> {
        match self.reader {
            Reader::Portal(layout) => Ok(layout.schema()),
            Reader::Carrier => Ok(carrier::carrier_schema()),
            Reader::SyntheticConsolidated => Ok(crate::ep724::consolidated_schema()),
            Reader::StbR1 => Ok(r1::schema()),
            Reader::QuarantinedPublisher(_) => Ok(publisher::schema()),
            Reader::Form55 => Ok(form55::schema()),
            Reader::Form71 => Ok(form71::form71_schema()),
            Reader::Form71History => Ok(form71::form71_history_schema()),
            Reader::NarnLines => Ok(narn::lines_schema()),
            Reader::NarnNodes => Ok(narn::nodes_schema()),
            _ => agtransport::dataset(self.src)
                .map(|d| d.schema())
                .ok_or_else(|| refusal(None, "excerpt pins: unregistered dataset")),
        }
    }

    fn upstream(&self, pins: &Pins) -> Result<UpstreamMeta, ParseRefusal> {
        let (rows, cut, edit) = (
            pins.rows_updated_at_ms,
            &pins.last_modified,
            pins.arcgis_edit_ms,
        );
        match (self.reader, rows, cut, edit) {
            (Reader::SyntheticConsolidated, None, None, None) => Ok(UpstreamMeta::Absent),
            (Reader::SyntheticConsolidated, ..) => {
                Err(refusal(None, "unexpected upstream for synthetic workbook"))
            }
            (Reader::NarnLines | Reader::NarnNodes, None, None, Some(ms)) => {
                Ok(UpstreamMeta::ArcGisEditDate(UtcMillis::new(ms)))
            }
            (Reader::NarnLines | Reader::NarnNodes, ..) => Err(refusal(
                None,
                "excerpt pins: a NARN excerpt records its arcgis_edit_ms",
            )),
            (
                Reader::Portal(_)
                | Reader::Carrier
                | Reader::StbR1
                | Reader::QuarantinedPublisher(_),
                None,
                Some(cut),
                None,
            ) => Ok(UpstreamMeta::LastModified(cut.clone())),
            (
                Reader::Portal(_)
                | Reader::Carrier
                | Reader::StbR1
                | Reader::QuarantinedPublisher(_),
                ..,
            ) => Err(refusal(
                None,
                "excerpt pins: STB and publisher fixtures record last_modified",
            )),
            (_, Some(ms), None, None) => Ok(UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(ms))),
            _ => Err(refusal(
                None,
                "excerpt pins: a Socrata excerpt records its rows_updated_at_ms",
            )),
        }
    }

    fn version(&self) -> Result<crate::ParserVersion, ParseRefusal> {
        let dataset = || {
            agtransport::dataset(self.src)
                .ok_or_else(|| refusal(None, "excerpt pins: unregistered dataset"))
        };
        Ok(match self.reader {
            Reader::Mirror => MirrorParser(dataset()?).version(),
            Reader::AuctionBids => AuctionBidParser.version(),
            Reader::FuelSurcharges => FuelSurchargeParser.version(),
            Reader::Portal(layout) => Ep724PortalParser(layout).version(),
            Reader::Carrier | Reader::SyntheticConsolidated => Ep724LegacyParser.version(),
            Reader::Form55 => Form55Parser.version(),
            Reader::StbR1 => StbParser.version(),
            Reader::QuarantinedPublisher(Publisher::Mileage) => publisher::KnownAnswer.version(),
            Reader::QuarantinedPublisher(Publisher::Track) => r1::schedule720::adapter().version(),
            Reader::QuarantinedPublisher(Publisher::Statistics) => {
                r1::schedule755::adapter().version()
            }
            Reader::Form71 => Form71CurrentParser.version(),
            Reader::Form71History => Form71HistoryParser.version(),
            Reader::NarnLines => NarnLinesParser.version(),
            Reader::NarnNodes => NarnNodesParser.version(),
        })
    }

    fn register(
        &self,
        registry: &mut ParserRegistry,
        registration: ParserRegistration,
    ) -> Result<(), ParseRefusal> {
        let dataset = || {
            agtransport::dataset(self.src)
                .ok_or_else(|| refusal(None, "excerpt pins: unregistered dataset"))
        };
        match self.reader {
            Reader::Mirror => registry.register(registration, MirrorParser(dataset()?)),
            Reader::AuctionBids => registry.register(registration, AuctionBidParser),
            Reader::FuelSurcharges => registry.register(registration, FuelSurchargeParser),
            Reader::Portal(layout) => registry.register(registration, Ep724PortalParser(layout)),
            Reader::Carrier | Reader::SyntheticConsolidated => {
                registry.register(registration, Ep724LegacyParser)
            }
            Reader::Form55 => registry.register(registration, Form55Parser),
            Reader::StbR1 => registry.register(registration, StbParser),
            Reader::QuarantinedPublisher(Publisher::Mileage) => {
                registry.register(registration, publisher::KnownAnswer)
            }
            Reader::QuarantinedPublisher(Publisher::Track) => {
                registry.register(registration, r1::schedule720::adapter())
            }
            Reader::QuarantinedPublisher(Publisher::Statistics) => {
                registry.register(registration, r1::schedule755::adapter())
            }
            Reader::Form71 => registry.register(registration, Form71CurrentParser),
            Reader::Form71History => registry.register(registration, Form71HistoryParser),
            Reader::NarnLines => registry.register(registration, NarnLinesParser),
            Reader::NarnNodes => registry.register(registration, NarnNodesParser),
        }
    }
}

fn iso(text: &str) -> Result<CivilDate, ParseRefusal> {
    portal::iso_date(text).ok_or_else(|| refusal(None, "excerpt pins: expected a YYYY-MM-DD date"))
}

/// A source with no admitted licence evidence carries the internal
/// Private taint under LIC-3. This does not assign it a publishing lane.
fn quarantined_taint(source: &SrcId) -> Result<LicenceLane, ParseRefusal> {
    use frr_src::taint::{InputManifest, Principal, ReadSet, Readable, taint_of};
    let reads = ReadSet::for_principal(&Principal::Recipe {
        lane: LicenceLane::Private,
        manifest: InputManifest {
            inputs: vec![Readable::Source(source.clone())],
        },
    })
    .map_err(|_| refusal(None, "R-1: publisher test scope denied"))?;
    Ok(taint_of(&reads, &frr_src::Registry::default()).lane())
}

/// Closed, digest-only known-answer exercise. Neither this registry nor
/// its snapshot, bytes or rows escape into the general excerpt API.
/// The actual input is a repository test file, never compiled into Cab.
pub fn bnsf_known_answer(
    snapshot: &str,
    read: impl FnOnce() -> Option<Vec<u8>>,
) -> Result<Interpretation, ParseRefusal> {
    publisher_test(snapshot, BNSF_KNOWN_ANSWER, |_| read())
        .ok_or_else(|| refusal(None, "R-1: expected the pinned publisher test snapshot"))?
}

fn publisher(parser: &str) -> Option<(Excerpt<'static>, &'static str)> {
    let (name, reader, file, pins, expected) = match parser {
        BNSF_KNOWN_ANSWER => (
            BNSF_KNOWN_ANSWER,
            Publisher::Mileage,
            "700-702.txt",
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/snapshots.json"),
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/expected.digest"),
        ),
        R1_720 => (
            R1_720,
            Publisher::Track,
            "720.txt",
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule720.json"),
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule720.digest"),
        ),
        R1_755 => (
            R1_755,
            Publisher::Statistics,
            "755.txt",
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule755.json"),
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule755.digest"),
        ),
        _ => return None,
    };
    Some((
        Excerpt {
            parser: name,
            src: "SRC-US-094",
            schema: "1.0",
            reader: Reader::QuarantinedPublisher(reader),
            pins,
            expected,
            inputs: &[],
        },
        file,
    ))
}

/// Select the private reader by **both** parser and snapshot before any
/// file access. Only the checked-in basename goes to the test harness.
/// A nonmatching selector stays on the ordinary Open path.
pub fn publisher_test(
    snapshot: &str,
    parser: &str,
    read: impl FnOnce(&'static str) -> Option<Vec<u8>>,
) -> Option<Result<Interpretation, ParseRefusal>> {
    let (excerpt, file) = publisher(parser)?;
    let Ok(pin) = serde_json::from_str::<Pins>(excerpt.pins) else {
        return Some(Err(refusal(None, "R-1: invalid publisher pin")));
    };
    if snapshot != pin.input.snapshot.0.to_string() {
        return (parser == BNSF_KNOWN_ANSWER).then(|| {
            Err(refusal(
                None,
                "R-1: expected the pinned publisher test snapshot",
            ))
        });
    }
    let Some(raw) = read(file) else {
        return Some(Err(refusal(
            None,
            "R-1: quarantined test input unavailable",
        )));
    };
    let isolated = Excerpt {
        inputs: &[&raw],
        ..excerpt
    };
    Some(Excerpts::from_excerpts(&[isolated]).and_then(|mut set| set.interpret(snapshot, parser)))
}

struct Entry {
    name: &'static str,
    snapshot: SnapshotId,
    registration: ParserRegistration,
    expected: TableDigest,
}

/// The committed excerpts, each registered with its parser.
pub struct Excerpts {
    snapshots: CommittedSnapshots,
    registry: ParserRegistry,
    entries: Vec<Entry>,
}

impl Excerpts {
    pub fn load() -> Result<Self, ParseRefusal> {
        let mut out = Self::from_excerpts(&EXCERPTS)?;
        // One acquisition, several disjoint parser versions and goldens.
        let workbook = out
            .snapshot_of(STB_R1)
            .ok_or_else(|| refusal(None, "R-1: missing STB pin"))?;
        out.schedule(
            workbook,
            R1_720,
            r1::R1Schedule720Interpreter,
            include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule720.digest"),
        )?;
        out.schedule(
            workbook,
            R1_755,
            r1::R1Schedule755Interpreter,
            include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule755.digest"),
        )?;
        Ok(out)
    }

    fn schedule<P: Parser + 'static>(
        &mut self,
        snapshot: SnapshotId,
        name: &'static str,
        parser: P,
        expected: &str,
    ) -> Result<(), ParseRefusal> {
        let registration = ParserRegistration {
            source: parser.source(),
            schema: r1::schema(),
            parser: parser.version(),
        };
        self.registry.register(registration.clone(), parser)?;
        self.entries.push(Entry {
            name,
            snapshot,
            registration,
            expected: TableDigest(
                expected
                    .trim_end_matches('\n')
                    .parse()
                    .map_err(|_| refusal(None, "R-1: invalid schedule digest"))?,
            ),
        });
        Ok(())
    }

    fn from_excerpts(inputs: &[Excerpt<'_>]) -> Result<Self, ParseRefusal> {
        Self::from_store(inputs, None)
    }

    fn from_store(
        inputs: &[Excerpt<'_>],
        store: Option<&dyn offline::Store>,
    ) -> Result<Self, ParseRefusal> {
        let mut out = Self {
            snapshots: CommittedSnapshots::default(),
            registry: ParserRegistry::default(),
            entries: Vec::new(),
        };
        for excerpt in inputs {
            let pins: Pins = serde_json::from_str(excerpt.pins)
                .map_err(|_| refusal(None, "excerpt pins: invalid JSON"))?;
            let snapshot = excerpt.seal(&pins)?;
            let schema = snapshot.manifest().schema.clone();
            let source = schema.source.clone();
            let id = match store {
                Some(s) => offline::commit(
                    &mut out.snapshots,
                    snapshot,
                    s,
                    matches!(excerpt.reader, Reader::QuarantinedPublisher(_)),
                )?,
                None => out.snapshots.commit(snapshot, &Raw(excerpt.inputs))?,
            };
            let registration = ParserRegistration {
                source,
                schema,
                parser: excerpt.version()?,
            };
            // The CP and NS goldens use exactly the already registered
            // carrier reader, with distinct immutable snapshots.
            let same_reader = matches!(excerpt.reader, Reader::Carrier)
                && out.entries.iter().any(|e| {
                    e.name == LEGACY && e.registration == registration && e.snapshot != id
                });
            if !same_reader {
                excerpt.register(&mut out.registry, registration.clone())?;
            }
            let expected = excerpt
                .expected
                .strip_suffix('\n')
                .unwrap_or(excerpt.expected);
            out.entries.push(Entry {
                name: excerpt.parser,
                snapshot: id,
                registration,
                expected: TableDigest(
                    expected
                        .parse()
                        .map_err(|_| refusal(None, "excerpt pins: invalid table digest"))?,
                ),
            });
        }
        Ok(out)
    }

    /// The pinned snapshot read by the parser named `parser`.
    pub fn snapshot_of(&self, parser: &str) -> Option<SnapshotId> {
        self.entries
            .iter()
            .find(|e| e.name == parser)
            .map(|e| e.snapshot)
    }

    /// Interpret a committed excerpt with the parser named `parser`.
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
        let entry = self
            .entries
            .iter()
            .find(|e| e.name == parser)
            .ok_or_else(|| refusal(None, "unregistered excerpt parser"))?;
        self.registry.interpret_checked(
            &self.snapshots,
            id,
            &entry.registration,
            Some((entry.snapshot, entry.expected)),
        )
    }

    /// The NARN lines and nodes excerpts, parsed, for a carrier build over
    /// them (BD-0036). Neither is an admitted release.
    pub fn narn(&self) -> Result<(Layer<narn::NarnArc>, Layer<narn::NarnNode>), ParseRefusal> {
        Ok((
            self.layer(NARN_LINES, &NarnLinesParser)?,
            self.layer(NARN_NODES, &NarnNodesParser)?,
        ))
    }

    /// Original line features from the same pinned, unadmitted excerpt as
    /// [`Self::narn`]. The registered parser and table pin still apply.
    pub fn narn_mirror(&self) -> Result<crate::narn_replay::NarnMirror, ParseRefusal> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.name == NARN_LINES)
            .ok_or_else(|| refusal(None, "unregistered NARN lines excerpt"))?;
        let mirror = crate::narn_replay::NarnMirror::read(&self.snapshots, entry.snapshot)?;
        if entry.registration.parser != NarnLinesParser.version()
            || mirror.table() != entry.expected
        {
            return Err(refusal(
                None,
                "interpretation does not match pinned excerpt",
            ));
        }
        Ok(mirror)
    }

    /// Read the typed rows of a pinned public fixture. Match the named
    /// registration before exposing the sealed input to its parser.
    /// Like `interpret`, this never admits the resulting table.
    pub fn layer<P: Parser>(&self, name: &str, parser: &P) -> Result<Layer<P::Row>, ParseRefusal> {
        let (layer, expected) = self.measured_layer(name, parser)?;
        if layer.table.digest != expected {
            return Err(refusal(
                None,
                "interpretation does not match pinned excerpt",
            ));
        }
        Ok(layer)
    }

    // A rebuild must distinguish unequal output from unreadable input.
    // Only a checked layer may leave this module.
    fn measured_layer<P: Parser>(
        &self,
        name: &str,
        parser: &P,
    ) -> Result<(Layer<P::Row>, TableDigest), ParseRefusal> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.name == name)
            .ok_or_else(|| refusal(None, "unregistered excerpt parser"))?;
        let key = &entry.registration;
        if key.source != parser.source() || key.parser != parser.version() {
            return Err(refusal(None, "excerpt parser does not match registration"));
        }
        let snapshot = entry.snapshot;
        self.snapshots.read(snapshot, |sealed, blobs| {
            let edit = match &sealed.manifest().upstream {
                UpstreamMeta::ArcGisEditDate(ms) => Some(*ms),
                _ => None,
            };
            let table = parser.parse(sealed, blobs)?;
            key.verify_output(parser, &table)?;
            Ok((
                Layer {
                    snapshot,
                    edit,
                    table,
                },
                entry.expected,
            ))
        })
    }
}

/// One parsed excerpt: its pinned snapshot, upstream edit time and rows.
pub struct Layer<R> {
    pub snapshot: SnapshotId,
    pub edit: Option<UtcMillis>,
    pub table: CanonicalTable<R>,
}

#[test]
fn excerpt_pin_precedes_the_first_interpretation() {
    let mut loaded = Excerpts::load().unwrap();
    let lines = loaded
        .entries
        .iter()
        .find(|e| e.name == NARN_LINES)
        .unwrap();
    let nodes = loaded
        .entries
        .iter()
        .find(|e| e.name == NARN_NODES)
        .unwrap();
    let key = &lines.registration;
    for wrong in [
        (nodes.snapshot, lines.expected),
        (lines.snapshot, nodes.expected),
    ] {
        let err = loaded
            .registry
            .interpret_checked(&loaded.snapshots, lines.snapshot, key, Some(wrong))
            .unwrap_err();
        assert_eq!(err.code.raw(), 275);
        assert_eq!(err.detail, "interpretation does not match pinned excerpt");
        assert_eq!(loaded.registry.interpretations().len(), 0);
    }
    let expected = lines.expected;
    let id = lines.snapshot.0.to_string();
    let accepted = loaded.interpret(&id, NARN_LINES).unwrap();
    assert_eq!(accepted.canonical, expected);
    assert_eq!(loaded.interpret(&id, NARN_LINES).unwrap(), accepted);
    assert_eq!(loaded.registry.interpretations().len(), 1);
    eprintln!(
        "NARN: wrong snapshot and wrong result refused before insertion, one pinned record on replay"
    );
}
