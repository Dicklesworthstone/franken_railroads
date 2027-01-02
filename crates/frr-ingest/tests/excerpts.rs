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

const PINNED: [(&str, &str, &str, &str, &str); 18] = [
    pinned!(excerpts::STB_R1, "SRC-US-032", "1.0"),
    pinned!(excerpts::FORM55, "SRC-US-028", "1.0"),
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
fn publisher_test_is_isolated_and_checked_before_read() {
    use excerpts::{BNSF_KNOWN_ANSWER, bnsf_known_answer};
    let pins: Value = serde_json::from_str(include_str!(
        "../../../fixtures/ingest/SRC-US-094/1.0/snapshots.json"
    ))
    .unwrap();
    let id = pins["input"]["snapshot"].as_str().unwrap();
    let mut open = Excerpts::load().unwrap();
    assert!(!excerpts::handles(BNSF_KNOWN_ANSWER));
    assert_eq!(open.snapshot_of(BNSF_KNOWN_ANSWER), None);
    assert!(open.interpret(id, BNSF_KNOWN_ANSWER).is_err());
    let other = open.snapshot_of(excerpts::STB_R1).unwrap();
    assert!(bnsf_known_answer(&other.0.to_string(), || panic!("read before pin check")).is_err());
    assert!(bnsf_known_answer(id, || None).is_err());
    let raw = include_bytes!("../../../fixtures/ingest/SRC-US-094/1.0/quarantine/700-702.txt");
    let mut changed = raw.to_vec();
    changed[0] ^= 1;
    assert!(bnsf_known_answer(id, || Some(changed)).is_err());
    let result = bnsf_known_answer(id, || Some(raw.to_vec())).unwrap();
    assert_eq!(result.schema.source.as_str(), "SRC-US-094");
    assert_eq!(
        result.canonical.0.to_string(),
        include_str!("../../../fixtures/ingest/SRC-US-094/1.0/expected.digest").trim()
    );
    eprintln!(
        "isolated SRC-US-094 test returned only pinned interpretation {}",
        result.canonical.0
    );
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

#[test]
fn operating_schedule_versions_share_the_workbook_but_never_publisher_bytes() {
    use excerpts::{R1_720, R1_755, STB_R1, publisher_test};
    let mut open = Excerpts::load().unwrap();
    let workbook = open.snapshot_of(STB_R1).unwrap();
    let miles = open.interpret(&workbook.0.to_string(), STB_R1).unwrap();
    let mut versions = std::collections::BTreeSet::from([miles.parser]);
    for (name, file, pins, bytes, gold) in [
        (
            R1_720,
            "720.txt",
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule720.json"),
            include_bytes!("../../../fixtures/ingest/SRC-US-094/1.0/quarantine/720.txt").as_slice(),
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule720.digest"),
        ),
        (
            R1_755,
            "755.txt",
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule755.json"),
            include_bytes!("../../../fixtures/ingest/SRC-US-094/1.0/quarantine/755.txt").as_slice(),
            include_str!("../../../fixtures/ingest/SRC-US-094/1.0/schedule755.digest"),
        ),
    ] {
        assert!(excerpts::handles(name));
        assert_eq!(open.snapshot_of(name), Some(workbook));
        let id = workbook.0.to_string();
        assert!(
            publisher_test(&id, name, |_| panic!(
                "Open STB selection touched quarantine"
            ))
            .is_none()
        );
        let public = open.interpret(&id, name).unwrap();
        assert!(versions.insert(public.parser));
        assert_eq!(public.schema, miles.schema);
        let pins: Value = serde_json::from_str(pins).unwrap();
        let private = pins["input"]["snapshot"].as_str().unwrap();
        let other = if name == R1_720 { R1_755 } else { R1_720 };
        assert!(
            publisher_test(private, other, |_| panic!("wrong selector opened the file")).is_none()
        );
        assert!(open.interpret(private, name).is_err());
        assert!(publisher_test(private, name, |_| None).unwrap().is_err());
        let mut changed = bytes.to_vec();
        changed[0] ^= 1;
        assert!(
            publisher_test(private, name, |_| Some(changed))
                .unwrap()
                .is_err()
        );
        let test = publisher_test(private, name, |path| {
            assert_eq!(path, file);
            Some(bytes.to_vec())
        })
        .unwrap()
        .unwrap();
        assert_eq!(test.canonical.0.to_string(), gold.trim());
        assert_eq!(test.schema.source.as_str(), "SRC-US-094");
        assert!(versions.insert(test.parser));
        assert_eq!(open.interpret(&id, name).unwrap(), public);
        eprintln!("{name} Open, isolated and post-refusal replay checked");
    }
}
