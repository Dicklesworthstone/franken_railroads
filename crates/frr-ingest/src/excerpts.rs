//! Committed excerpts of Week-0 captures, sealed as Archive snapshots so the
//! Cab can interpret them read-only: the nine AgTransport datasets (USDA AMS,
//! public domain), the two STB Open Data Portal EP 724 layouts, one
//! carrier's weekly EP 724 workbook (STB, public domain), 38 current Form 71
//! crossing records and every superseded version of eight crossings (FRA,
//! public domain), and 20 NARN arcs and 30 nodes as one query page each with
//! their layer description and object-id list (BTS / FRA, public domain).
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
    form71::{self, Form71CurrentParser, Form71HistoryParser},
    narn::{self, NarnLinesParser, NarnNodesParser},
    portal::{self, Ep724PortalParser, Layout},
    refusal,
};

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
    Form71,
    Form71History,
    NarnLines,
    NarnNodes,
}

struct Excerpt {
    parser: &'static str,
    src: &'static str,
    schema: &'static str,
    reader: Reader,
    pins: &'static str,
    expected: &'static str,
    /// The raw blobs, in manifest order.
    inputs: &'static [&'static [u8]],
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

const EXCERPTS: [Excerpt; 16] = [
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

struct Raw(&'static [&'static [u8]]);

impl BlobStore for Raw {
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
    EXCERPTS.iter().any(|e| e.parser == parser)
}

impl Excerpt {
    fn schema(&self) -> Result<SchemaVersion, ParseRefusal> {
        match self.reader {
            Reader::Portal(layout) => Ok(layout.schema()),
            Reader::Carrier => Ok(carrier::carrier_schema()),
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
            (Reader::NarnLines | Reader::NarnNodes, None, None, Some(ms)) => {
                Ok(UpstreamMeta::ArcGisEditDate(UtcMillis::new(ms)))
            }
            (Reader::NarnLines | Reader::NarnNodes, ..) => Err(refusal(
                None,
                "excerpt pins: a NARN excerpt records its arcgis_edit_ms",
            )),
            (Reader::Portal(_) | Reader::Carrier, None, Some(cut), None) => {
                Ok(UpstreamMeta::LastModified(cut.clone()))
            }
            (Reader::Portal(_) | Reader::Carrier, ..) => Err(refusal(
                None,
                "excerpt pins: an STB excerpt records its last_modified",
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
            Reader::Carrier => Ep724LegacyParser.version(),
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
            Reader::Carrier => registry.register(registration, Ep724LegacyParser),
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
        let mut out = Self {
            snapshots: CommittedSnapshots::default(),
            registry: ParserRegistry::default(),
            entries: Vec::new(),
        };
        for excerpt in &EXCERPTS {
            let pins: Pins = serde_json::from_str(excerpt.pins)
                .map_err(|_| refusal(None, "excerpt pins: invalid JSON"))?;
            let schema = excerpt.schema()?;
            if pins.source != excerpt.src || pins.schema != excerpt.schema {
                return Err(refusal(None, "excerpt pins: unexpected registration"));
            }
            let source = SrcId::new(excerpt.src)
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
                upstream: excerpt.upstream(&pins)?,
                published: None,
                data_period: DataPeriod {
                    from: iso(&pins.from)?,
                    to: iso(&pins.to)?,
                },
                licence_evidence: LicenceEvidenceRef::IsEvidence,
                lane: LicenceLane::Open,
                acquisition: AcquisitionDisposition::CompleteUnpinned,
            });
            if snapshot.id() != pins.input.snapshot {
                return Err(refusal(None, "excerpt manifest digest mismatch"));
            }
            let id = out.snapshots.commit(snapshot, &Raw(excerpt.inputs))?;
            let registration = ParserRegistration {
                source,
                schema,
                parser: excerpt.version()?,
            };
            excerpt.register(&mut out.registry, registration.clone())?;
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
            if table.digest != entry.expected {
                return Err(refusal(
                    None,
                    "interpretation does not match pinned excerpt",
                ));
            }
            Ok(Layer {
                snapshot,
                edit,
                table,
            })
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
