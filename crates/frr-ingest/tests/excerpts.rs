//! BD-0032.3.1, BD-0032.3.2, BD-0032.3.3, BD-0032.5.1 and BD-0032.2: the
//! committed AgTransport, STB portal, EP 724 carrier, Form 71 (current and
//! history) and NARN (lines and nodes, three blobs each) excerpts load as pinned Archive snapshots and interpret through the
//! registry to their golden digests (the path `frr src interpret` takes).
#![cfg(feature = "fixture-adapter")]

use frr_ingest::excerpts::{
    self, Excerpts, FORM71, FORM71_HISTORY, LEGACY, NARN_LINES, NARN_NODES, PORTAL, PORTAL_CHICAGO,
};
use frr_ingest::{
    BlobStore, CanonicalTable, ParseRefusal, Parser, ParserVersion, Snapshot, SrcId,
    narn::{NarnArc, NarnLinesParser},
};
use serde_json::Value;

macro_rules! pinned {
    ($parser:expr, $src:literal, $schema:literal) => {
        (
            $parser,
            $src,
            $schema,
            include_str!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/",
                $schema,
                "/snapshots.json"
            )),
            include_str!(concat!(
                "../../../fixtures/ingest/",
                $src,
                "/",
                $schema,
                "/expected.digest"
            )),
        )
    };
}

const PINNED: [(&str, &str, &str, &str, &str); 16] = [
    pinned!("agtransport.SRC-US-043", "SRC-US-043", "1.0"),
    pinned!("agtransport.SRC-US-044", "SRC-US-044", "1.0"),
    pinned!("agtransport.SRC-US-045", "SRC-US-045", "1.0"),
    pinned!("agtransport.SRC-US-046", "SRC-US-046", "1.0"),
    pinned!("agtransport.SRC-US-047", "SRC-US-047", "1.0"),
    pinned!("agtransport.SRC-US-048", "SRC-US-048", "1.0"),
    pinned!("agtransport.SRC-US-049", "SRC-US-049", "1.0"),
    pinned!("agtransport.SRC-US-050", "SRC-US-050", "1.0"),
    pinned!("agtransport.SRC-US-051", "SRC-US-051", "1.0"),
    pinned!(PORTAL, "SRC-US-042", "1.0"),
    pinned!(PORTAL_CHICAGO, "SRC-US-042", "2.0"),
    pinned!(LEGACY, "SRC-US-041", "2.0"),
    pinned!(FORM71, "SRC-US-021", "1.0"),
    pinned!(FORM71_HISTORY, "SRC-US-022", "1.0"),
    pinned!(NARN_LINES, "SRC-NA-001", "1.0"),
    pinned!(NARN_NODES, "SRC-NA-002", "1.0"),
];

#[test]
fn excerpts_interpret_to_their_goldens() {
    let mut loaded = Excerpts::load().unwrap();
    for (parser, src, schema, pins, digest) in PINNED {
        assert!(excerpts::handles(parser), "{parser}");
        let pins: Value = serde_json::from_str(pins).unwrap();
        let id = loaded.snapshot_of(parser).unwrap();
        assert_eq!(id.0.to_string(), pins["input"]["snapshot"], "{parser}");
        let record = loaded.interpret(&id.0.to_string(), parser).unwrap();
        assert_eq!(record.snapshot, id);
        assert_eq!(record.schema.source.as_str(), src);
        assert_eq!(
            format!("{}.{}", record.schema.major, record.schema.minor),
            schema
        );
        assert_eq!(record.canonical.0.to_string(), digest.trim(), "{parser}");
    }
}

#[test]
fn excerpts_refuse_unregistered_requests() {
    let mut loaded = Excerpts::load().unwrap();
    assert!(!excerpts::handles("agtransport.SRC-US-099"));
    assert!(!excerpts::handles("fixture.freight.v1"));
    let dwell = loaded
        .snapshot_of(&excerpts::parser_id("SRC-US-043"))
        .unwrap()
        .0
        .to_string();
    assert!(loaded.interpret(&dwell, "agtransport.SRC-US-099").is_err());
    assert!(
        loaded
            .interpret(&dwell, &excerpts::parser_id("SRC-US-044"))
            .is_err()
    );
    // A portal snapshot read with the other portal layout is refused.
    let railroad = loaded.snapshot_of(PORTAL).unwrap().0.to_string();
    assert!(loaded.interpret(&railroad, PORTAL_CHICAGO).is_err());
    // A lines snapshot read as nodes is refused.
    let lines = loaded.snapshot_of(NARN_LINES).unwrap().0.to_string();
    assert!(loaded.interpret(&lines, NARN_NODES).is_err());
    assert!(
        loaded
            .interpret("../input.csv", &excerpts::parser_id("SRC-US-043"))
            .is_err()
    );
    assert!(
        loaded
            .interpret(&"0".repeat(64), &excerpts::parser_id("SRC-US-043"))
            .is_err()
    );
}

#[test]
fn typed_layer_requires_the_pinned_result_even_for_a_valid_table() {
    // Keep the genuine parser identity, input and row hashes. A subset
    // has a valid root of its own, but it is not the registered excerpt.
    struct Reordered {
        drop_arc: bool,
    }
    impl Parser for Reordered {
        type Row = NarnArc;
        fn source(&self) -> SrcId {
            NarnLinesParser.source()
        }
        fn version(&self) -> ParserVersion {
            NarnLinesParser.version()
        }
        fn parse(
            &self,
            snapshot: &Snapshot,
            blobs: &dyn BlobStore,
        ) -> Result<CanonicalTable<Self::Row>, ParseRefusal> {
            let mut rows = NarnLinesParser.parse(snapshot, blobs)?.rows;
            assert_eq!(rows.len(), 20);
            rows.reverse();
            if self.drop_arc {
                rows.pop().unwrap();
            }
            let table = CanonicalTable::new(rows);
            assert!(table.verify());
            Ok(table)
        }
    }
    let mut loaded = Excerpts::load().unwrap();
    let layer = loaded
        .layer(NARN_LINES, &Reordered { drop_arc: false })
        .unwrap();
    let record = loaded
        .interpret(&layer.snapshot.0.to_string(), NARN_LINES)
        .unwrap();
    assert_eq!(layer.table.digest, record.canonical);
    let Err(err) = loaded.layer(NARN_LINES, &Reordered { drop_arc: true }) else {
        panic!("published a valid 19-arc subset as the 20-arc NARN excerpt");
    };
    assert_eq!(err.code.raw(), 275);
    assert_eq!(err.detail, "interpretation does not match pinned excerpt");
    assert_eq!(loaded.narn().unwrap().0.table.digest, record.canonical);
    eprintln!(
        "NARN: Cab and typed roots agree on all 20 arcs in reverse order, rehashed 19-arc subset refused"
    );
}
