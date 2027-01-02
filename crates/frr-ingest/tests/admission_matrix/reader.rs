//! One frozen consumer on the registered snapshots. The release races
//! use a closed subgraph of the same NARN fixtures, with new fixture
//! custody IDs for each acquisition. These are not publisher bundles.

use frr_core::Digest;
use frr_ingest::{
    CanonicalTable, Interpretation, Parser, SnapshotId,
    agtransport::{self, AuctionBidParser, FuelSurchargeParser, MirrorParser},
    ep724::Ep724LegacyParser,
    excerpts::{
        BNSF_KNOWN_ANSWER, Excerpts, FORM55, FORM71, FORM71_HISTORY, LEGACY, NARN_LINES,
        NARN_NODES, PORTAL, PORTAL_CHICAGO, R1_720, R1_755, STB_R1, publisher_test,
    },
    fixture::{Fixtures, PARSER_ID},
    form55::Form55Parser,
    form71::{Form71CurrentParser, Form71HistoryParser},
    golden::Golden,
    narn::{self, NarnArc, NarnLinesParser, NarnNode, NarnNodesParser},
    portal::{Ep724PortalParser, Layout},
    r1::{R1Schedule720Interpreter, R1Schedule755Interpreter, StbParser},
};
use frr_src::admission::ReleaseSetId;
use frr_src::check::{CandidateRef, CodeVersion, ReaderOutcome, ReaderRunRef, ReaderScope};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn expected(source: &str, schema: &str) -> Golden {
    table_pin(source, schema, "expected")
}

fn table_pin(source: &str, schema: &str, table: &str) -> Golden {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/ingest")
        .join(source)
        .join(schema);
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
    Golden::load(
        &read(&format!("{table}.digest")),
        &read(&format!("{table}_rows.jsonl")),
    )
    .unwrap()
}

// Keep this dispatch independent of the registry. Check the complete
// typed rows, including blanks and unit labels, as well as their root.
fn check_rows(registry: &Excerpts, name: &str, source: &str, pin: &Golden) {
    fn check<P: Parser>(registry: &Excerpts, name: &str, parser: P, pin: &Golden)
    where
        P::Row: serde::Serialize,
    {
        let layer = registry.layer(name, &parser).unwrap();
        assert_eq!(Some(layer.snapshot), registry.snapshot_of(name));
        pin.check(&layer.table)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }
    match name {
        NARN_LINES => check(registry, name, NarnLinesParser, pin),
        NARN_NODES => check(registry, name, NarnNodesParser, pin),
        FORM71 => check(registry, name, Form71CurrentParser, pin),
        FORM71_HISTORY => check(registry, name, Form71HistoryParser, pin),
        FORM55 => check(registry, name, Form55Parser, pin),
        STB_R1 => check(registry, name, StbParser, pin),
        R1_720 => check(registry, name, R1Schedule720Interpreter, pin),
        R1_755 => check(registry, name, R1Schedule755Interpreter, pin),
        LEGACY => check(registry, name, Ep724LegacyParser, pin),
        PORTAL => check(registry, name, Ep724PortalParser(Layout::Railroad), pin),
        PORTAL_CHICAGO => check(registry, name, Ep724PortalParser(Layout::Chicago), pin),
        "agtransport.SRC-US-050" => check(registry, name, AuctionBidParser, pin),
        "agtransport.SRC-US-051" => check(registry, name, FuelSurchargeParser, pin),
        _ => {
            assert_eq!(name, format!("agtransport.{source}"));
            check(
                registry,
                name,
                MirrorParser(agtransport::dataset(source).unwrap()),
                pin,
            )
        }
    }
}

type Readers = BTreeMap<String, [String; 2]>;

// The publisher tables are separate acquisitions. A shared parser name
// must never let the private reader open a file for an STB request, or
// let the Open registry resolve a publisher snapshot.
fn publisher(registry: &mut Excerpts, readers: &Readers) -> (String, String) {
    let (source, schema) = ("SRC-US-094", "1.0");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/ingest")
        .join(source)
        .join(schema);
    let workbook = registry.snapshot_of(STB_R1).unwrap().0.to_string();
    let mut snapshots = BTreeSet::new();
    assert_eq!(readers.len(), 3);
    assert_eq!(registry.snapshot_of(BNSF_KNOWN_ANSWER), None);
    for (name, manifest, table, file) in [
        (
            BNSF_KNOWN_ANSWER,
            "snapshots.json",
            "expected",
            "700-702.txt",
        ),
        (R1_720, "schedule720.json", "schedule720", "720.txt"),
        (R1_755, "schedule755.json", "schedule755", "755.txt"),
    ] {
        let [src, version] = &readers[name];
        assert_eq!((src.as_str(), version.as_str()), (source, schema));
        let metadata: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join(manifest)).unwrap()).unwrap();
        assert_eq!(metadata["source"], source);
        assert_eq!(metadata["schema"], schema);
        let id = metadata["input"]["snapshot"].as_str().unwrap();
        assert!(snapshots.insert(id.to_owned()));
        assert_ne!(id, workbook);
        let other = publisher_test(&workbook, name, |_| panic!("private read for STB"));
        if name == BNSF_KNOWN_ANSWER {
            assert_eq!(other.unwrap().unwrap_err().code.raw(), 275);
        } else {
            assert!(other.is_none(), "intercepted Open {name}");
        }
        let result = publisher_test(id, name, |basename| {
            assert_eq!(basename, file);
            Some(fs::read(dir.join("quarantine").join(file)).unwrap())
        })
        .unwrap()
        .unwrap();
        assert_eq!(result.snapshot.0.to_string(), id);
        assert_eq!(result.schema.source.as_str(), source);
        assert_eq!(
            format!("{}.{}", result.schema.major, result.schema.minor),
            schema
        );
        let digest = fs::read_to_string(dir.join(format!("{table}.digest"))).unwrap();
        assert_eq!(format!("{}\n", result.canonical.0), digest, "{name}");
        for open in [name, STB_R1] {
            assert_eq!(registry.interpret(id, open).unwrap_err().code.raw(), 275);
        }
        eprintln!("quarantined {source} {schema}: {name} digest matched, Open lookup refused");
    }
    (source.to_owned(), schema.to_owned())
}

pub fn archive(readers: &Readers, quarantined: &Readers) {
    let mut registry = Excerpts::load().unwrap();
    let mut sources = BTreeSet::new();
    let mut schemas = BTreeSet::new();
    let mut workbook_parsers = BTreeSet::new();
    let mut workbook_tables = BTreeSet::new();
    let workbook = registry.snapshot_of(STB_R1).unwrap();
    for (name, [source, schema]) in readers {
        let id = registry.snapshot_of(name).expect("registered excerpt");
        let i = registry.interpret(&id.0.to_string(), name).unwrap();
        assert_eq!(i.snapshot, id);
        assert_eq!(i.schema.source.as_str(), source);
        assert_eq!(&format!("{}.{}", i.schema.major, i.schema.minor), schema);
        let table = match name.as_str() {
            R1_720 => "schedule720",
            R1_755 => "schedule755",
            _ => "expected",
        };
        let pin = table_pin(source, schema, table);
        check_rows(&registry, name, source, &pin);
        assert_eq!(i.canonical, pin.digest(), "{name}");
        assert!(!pin.rows().is_empty());
        sources.insert(source);
        if matches!(name.as_str(), STB_R1 | R1_720 | R1_755) {
            assert_eq!(id, workbook);
            assert!(workbook_parsers.insert(i.parser));
            assert!(workbook_tables.insert(i.canonical));
        }
        if !matches!(name.as_str(), R1_720 | R1_755) {
            assert!(schemas.insert((source.clone(), schema.clone())));
        }
        let other = if name == NARN_LINES {
            NARN_NODES
        } else {
            NARN_LINES
        };
        let wrong = registry.snapshot_of(other).unwrap();
        let error = registry.interpret(&wrong.0.to_string(), name).unwrap_err();
        assert_eq!(error.code.raw(), 275);
        assert_eq!(error.detail, "snapshot schema incompatible with parser");
        assert_eq!(registry.interpret(&id.0.to_string(), name).unwrap(), i);
        eprintln!(
            "archive {source} {schema}: {name} {} rows, {}, wrong source RC-275",
            pin.rows().lines().count(),
            i.canonical.0
        );
    }
    assert_eq!((workbook_parsers.len(), workbook_tables.len()), (3, 3));
    assert_eq!((sources.len(), schemas.len(), readers.len()), (17, 18, 20));
    assert!(schemas.insert(publisher(&mut registry, quarantined)));
    let Err(other) = registry.layer(NARN_LINES, &NarnNodesParser) else {
        panic!("accepted the node reader for the lines layer")
    };
    assert_eq!(other.detail, "excerpt parser does not match registration");
    // The portal layouts share a source and code version. The unchanged
    // typed parser still has to enforce the acquisition's schema.
    let Err(mismatch) = registry.layer(PORTAL, &Ep724PortalParser(Layout::Chicago)) else {
        panic!("accepted the Chicago reader for the railroad layout")
    };
    assert_eq!(
        mismatch.detail,
        "layout: schema version matches no registered portal layout"
    );
    // Discover the independent snapshot pins too. Omitting an excerpt
    // from both the parser list and matrix must not turn into a pass.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/ingest");
    let mut pinned = BTreeSet::new();
    for src in fs::read_dir(root).unwrap() {
        let path = src.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        for version in fs::read_dir(path).unwrap() {
            let file = version.unwrap().path().join("snapshots.json");
            if !file.is_file() {
                continue;
            }
            let metadata: serde_json::Value =
                serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
            if metadata["origin"]
                .as_str()
                .unwrap()
                .starts_with("synthetic/")
            {
                continue;
            }
            assert!(pinned.insert((
                metadata["source"].as_str().unwrap().to_owned(),
                metadata["schema"].as_str().unwrap().to_owned()
            )));
        }
    }
    assert_eq!(pinned, schemas);
    let mut fixture = Fixtures::load().unwrap();
    let input = fixture.input.0.to_string();
    let bad = fixture.malformed.0.to_string();
    let i = fixture.interpret(&input, PARSER_ID).unwrap();
    let pin = expected("SRC-US-066", "0.1");
    assert_eq!(i.canonical, pin.digest());
    assert_eq!(
        fixture.interpret(&bad, PARSER_ID).unwrap_err().code.raw(),
        275
    );
    eprintln!("separate synthetic SRC-US-066 fixture, malformed input refused");
}

pub fn duplicate() {
    let layer = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/layer.json");
    let ids = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/ids.json");
    let page = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/page-1.json").to_vec();
    let pages = std::slice::from_ref(&page);
    let original = narn::lines(layer, ids, pages).unwrap();
    expected("SRC-NA-001", "1.0").check(&original).unwrap();
    let swapped = narn::lines(ids, layer, pages).unwrap_err();
    assert_eq!(swapped.code.raw(), 275);
    assert_eq!(
        swapped.detail,
        "layout: the layer description is not ArcGIS JSON"
    );
    eprintln!("SRC-NA-001 pinned rows reproduced, swapped layer and object IDs refused");
    let error = narn::lines(layer, ids, &[page.clone(), page]).unwrap_err();
    assert_eq!(error.code.raw(), 275);
    assert_eq!(error.detail, "coverage: two pages hold one object id");
}

pub struct Tables {
    pub lines: CanonicalTable<NarnArc>,
    pub nodes: CanonicalTable<NarnNode>,
}

impl Tables {
    pub fn load() -> Self {
        let (lines, nodes) = Excerpts::load().unwrap().narn().unwrap();
        expected("SRC-NA-001", "1.0").check(&lines.table).unwrap();
        expected("SRC-NA-002", "1.0").check(&nodes.table).unwrap();
        // Two excerpt arcs deliberately lack their from nodes. The
        // cross-cut control must have *no* structural join errors.
        let lines = CanonicalTable::new(
            lines
                .table
                .rows
                .into_iter()
                .filter(|a| a.arc != 328175 && a.arc != 315770)
                .collect(),
        );
        let nodes = nodes.table;
        assert_eq!((lines.rows.len(), nodes.rows.len()), (18, 30));
        assert_eq!(narn::integrity(&lines.rows, &nodes.rows).dangling, 0);
        Self { lines, nodes }
    }

    pub fn interpretations(&self, ids: [SnapshotId; 2]) -> [Interpretation; 2] {
        [
            Interpretation {
                snapshot: ids[0],
                parser: NarnLinesParser.version(),
                schema: narn::lines_schema(),
                canonical: self.lines.digest,
            },
            Interpretation {
                snapshot: ids[1],
                parser: NarnNodesParser.version(),
                schema: narn::nodes_schema(),
                canonical: self.nodes.digest,
            },
        ]
    }

    pub fn run(
        &self,
        reader: Digest,
        set: ReleaseSetId,
        members: &[Interpretation; 2],
    ) -> ReaderRunRef {
        let mut input = Vec::new();
        for i in members {
            input.extend(i.id().0.as_bytes());
        }
        let fixture = Digest::hash(&input);
        let version = CodeVersion(Digest::hash(include_bytes!("reader.rs")));
        let reference = Self::load();
        let mut bytes = Vec::new();
        for value in [reader, version.0, fixture, set.0] {
            bytes.extend(value.as_bytes());
        }
        let expected = reference.interpretations([members[0].snapshot, members[1].snapshot]);
        let outcome = if members == &expected
            && self.lines == reference.lines
            && self.nodes == reference.nodes
        {
            ReaderOutcome::Pass
        } else {
            ReaderOutcome::Fail {
                diff: Digest::hash(&bytes),
            }
        };
        bytes.extend(serde_json::to_vec(&outcome).unwrap());
        ReaderRunRef {
            reader,
            version,
            fixture,
            outcome,
            applicability: ReaderScope {
                sources: members
                    .iter()
                    .map(|i| i.schema.source.as_str().to_owned())
                    .collect(),
                release_sets: vec![set.0],
            },
            candidate: CandidateRef::ReleaseSet(set.0),
            receipt: Digest::hash(&bytes),
        }
    }
}
