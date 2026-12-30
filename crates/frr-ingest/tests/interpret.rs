//! BD-0032.1 adapter and cross-boundary negatives. Each test uses committed
//! synthetic bytes, never the network or a publisher snapshot.
#![cfg(feature = "fixture-adapter")]

use std::cell::Cell;

use frr_core::{
    digest::ContentHash,
    money::{Currency, Money},
    quantity::{DurationMs, Kg, Mm, Rational, Rounding},
};
use frr_ingest::{
    BlobRef, BlobStore, CanonicalTable, CommittedSnapshots, ParseRefusal, Parser,
    ParserRegistration, ParserRegistry, ParserVersion, SchemaVersion, Snapshot, SrcId,
    fixture::{Fixtures, FreightParser, PARSER_ID},
    golden::Golden,
    schema::{FieldFlag, FreightField, FreightRow, MASS_ROUNDING, freight_schema},
    units,
};
use frr_src::custody::AcquisitionDisposition;

const INPUT: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-066/0.1/input.csv");
const MALFORMED: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-066/0.1/malformed.csv");
struct Bytes(&'static [u8]);
impl BlobStore for Bytes {
    fn read(&self, _: &BlobRef) -> Option<Vec<u8>> {
        Some(self.0.to_vec())
    }
}

#[test]
fn fixture_parser() {
    let mut fixtures = Fixtures::load().unwrap();
    let snapshot = fixtures.snapshots().snapshot(fixtures.input).unwrap();
    let table = FreightParser.parse(snapshot, &Bytes(INPUT)).unwrap();
    let golden = Golden::load(
        include_str!("../../../fixtures/ingest/SRC-US-066/0.1/expected.digest"),
        include_str!("../../../fixtures/ingest/SRC-US-066/0.1/expected_rows.jsonl"),
    )
    .unwrap();
    assert_eq!(table.rows.len(), 50);
    golden.check(&table).unwrap();
    let flagged = table.rows.iter().find(|r| r.id == 23).unwrap();
    assert!(flagged.flags[&FreightField::Elapsed].contains(&FieldFlag::Suspect));
    assert!(!flagged.flags.contains_key(&FreightField::Charge));
    let input = fixtures.input.0.to_string();
    let record = fixtures.interpret(&input, PARSER_ID).unwrap();
    assert_eq!(record.snapshot, fixtures.input);
    assert_eq!(record.parser, FreightParser.version());
    assert_eq!(record.schema, freight_schema());
    assert_eq!(record.canonical, golden.digest());
    assert_eq!(
        fixtures
            .interpret(&input, &record.parser.0.to_string())
            .unwrap(),
        record
    );
    let bad = fixtures
        .interpret(&fixtures.malformed.0.to_string(), PARSER_ID)
        .unwrap_err();
    assert_eq!(bad.row, Some(2));
    assert!(bad.detail.starts_with("usd:"));
    assert!(!bad.detail.contains("1.123"));
    assert!(fixtures.interpret(&input, "unknown").is_err());
    assert!(fixtures.interpret("../input.csv", PARSER_ID).is_err());
    assert!(fixtures.interpret(&"0".repeat(64), PARSER_ID).is_err());
    eprintln!(
        "INGEST_D0 {} {} {} {}",
        record.snapshot.0,
        record.parser.0,
        record.canonical.0,
        record.id().0
    );
}

fn source(s: &str) -> SrcId {
    SrcId::new(s).unwrap()
}

#[derive(Clone, Copy)]
enum Plant {
    None,
    ForeignRead,
    ChangeOnRepeat,
    ChangeSource,
    ChangeVersion,
    ForgedDigest,
}

struct Probe {
    source: SrcId,
    version: ParserVersion,
    plant: Plant,
    read: Cell<bool>,
}

impl Probe {
    fn for_key(key: &ParserRegistration, plant: Plant) -> Self {
        Self {
            source: key.source.clone(),
            version: key.parser,
            plant,
            read: Cell::new(false),
        }
    }
}

impl Parser for Probe {
    type Row = FreightRow;
    fn source(&self) -> SrcId {
        if matches!(self.plant, Plant::ChangeSource) && self.read.get() {
            return source("SRC-US-028");
        }
        self.source.clone()
    }
    fn version(&self) -> ParserVersion {
        if matches!(self.plant, Plant::ChangeVersion) && self.read.get() {
            return ParserVersion(ContentHash::hash(b"next revision"));
        }
        self.version
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Self::Row>, ParseRefusal> {
        let mut table = FreightParser.parse(snapshot, blobs)?;
        match self.plant {
            Plant::ChangeSource | Plant::ChangeVersion => self.read.set(true),
            Plant::ForeignRead => {
                for foreign in [MALFORMED, b"../another/snapshot.csv".as_slice()] {
                    assert_eq!(blobs.read(&BlobRef::for_bytes(foreign)), None);
                }
                // Deliberately swallow the denial.
                return Ok(table);
            }
            Plant::ForgedDigest => {
                table.rows.pop();
            }
            Plant::ChangeOnRepeat if self.read.replace(true) => {
                table.rows.pop();
                return Ok(CanonicalTable::new(table.rows));
            }
            _ => {}
        }
        Ok(table)
    }
}

#[test]
fn parser_identity_must_survive_the_first_read() {
    let fixtures = Fixtures::load().unwrap();
    let key = registration("SRC-US-066", 1);
    for plant in [Plant::ChangeSource, Plant::ChangeVersion] {
        let mut registry = ParserRegistry::default();
        registry
            .register(key.clone(), Probe::for_key(&key, plant))
            .unwrap();
        let err = registry
            .interpret(fixtures.snapshots(), fixtures.input, &key)
            .unwrap_err();
        assert_eq!(err.code.raw(), 275);
        assert_eq!(err.detail, "parser identity changed during interpretation");
        assert_eq!(registry.interpretations().len(), 0);
    }
    eprintln!("Source drift and version drift during parse both refused before the first record");
}

fn registration(id: &str, revision: u8) -> ParserRegistration {
    let source = source(id);
    ParserRegistration {
        schema: SchemaVersion {
            source: source.clone(),
            major: 0,
            minor: 1,
        },
        source,
        parser: ParserVersion(ContentHash::hash(&[revision])),
    }
}

#[test]
fn interpretation_immutable() {
    let input = Fixtures::load().unwrap();
    let mut registry = ParserRegistry::default();
    let key = registration("SRC-US-066", 1);
    registry
        .register(key.clone(), Probe::for_key(&key, Plant::ChangeOnRepeat))
        .unwrap();
    let first = registry
        .interpret(input.snapshots(), input.input, &key)
        .unwrap();
    let err = registry
        .interpret(input.snapshots(), input.input, &key)
        .unwrap_err();
    assert!(err.detail.contains("different digest"));
    assert_eq!(registry.interpretations().collect::<Vec<_>>(), [&first]);
    assert!(
        registry
            .register(key.clone(), Probe::for_key(&key, Plant::None))
            .is_err()
    );

    let mut minor = key.clone();
    minor.schema.minor += 1;
    let revision = registration("SRC-US-066", 2);
    for next in [minor, revision] {
        registry
            .register(next.clone(), Probe::for_key(&next, Plant::None))
            .unwrap();
        let record = registry
            .interpret(input.snapshots(), input.input, &next)
            .unwrap();
        assert_eq!(record.canonical, first.canonical);
        assert_ne!(record.id(), first.id());
        assert_eq!(
            registry
                .interpret(input.snapshots(), input.input, &next)
                .unwrap(),
            record
        );
    }
    assert_eq!(registry.interpretations().len(), 3);
    assert_eq!(
        input
            .snapshots()
            .snapshot(input.input)
            .unwrap()
            .manifest()
            .schema,
        first.schema
    );
    eprintln!(
        "Original {}, one parser upgrade, one schema upgrade, refused silent rewrite.",
        first.id().0
    );
}

#[test]
fn snapshot_only_read_violation() {
    let input = Fixtures::load().unwrap();
    assert!(
        input.snapshots().snapshot(input.malformed).is_some(),
        "foreign blob must exist"
    );
    let mut registry = ParserRegistry::default();
    for (rev, plant, diagnostic) in [
        (1, Plant::ForeignRead, "outside committed snapshot"),
        (2, Plant::ForgedDigest, "does not match its rows"),
    ] {
        let key = registration("SRC-US-066", rev);
        registry
            .register(key.clone(), Probe::for_key(&key, plant))
            .unwrap();
        let err = registry
            .interpret(input.snapshots(), input.input, &key)
            .unwrap_err();
        assert!(err.detail.contains(diagnostic), "{err:?}");
    }
    assert_eq!(registry.interpretations().len(), 0);
    eprintln!(
        "Foreign read, pathname-shaped reference and forged table rejected before recording."
    );
}

#[test]
fn snapshot_commit_is_atomic() {
    struct Missing;
    impl BlobStore for Missing {
        fn read(&self, _: &BlobRef) -> Option<Vec<u8>> {
            None
        }
    }
    let f = Fixtures::load().unwrap();
    let mut vault = CommittedSnapshots::default();
    let snap = f.snapshots().snapshot(f.input).unwrap().clone();
    let err = vault.commit(snap.clone(), &Missing).unwrap_err();
    assert!(err.detail.contains("unavailable"));
    assert!(vault.snapshot(f.input).is_none());
    let err = FreightParser.parse(&snap, &Bytes(MALFORMED)).unwrap_err();
    assert!(err.detail.contains("hash mismatch"));
    let mut multi = snap.manifest().clone();
    multi.raw.push(BlobRef::for_bytes(MALFORMED));
    let multi = Snapshot::seal(multi);
    let error = vault.commit(multi.clone(), &Bytes(INPUT)).unwrap_err();
    assert!(error.detail.contains("hash mismatch"));
    assert!(vault.snapshot(multi.id()).is_none());
    let mut incomplete = snap.manifest().clone();
    incomplete.acquisition = AcquisitionDisposition::Partial {
        reason: "page missing".into(),
    };
    assert!(
        vault
            .commit(Snapshot::seal(incomplete), &Bytes(INPUT))
            .is_err()
    );
    let mut wrong = snap.manifest().clone();
    wrong.source = source("SRC-US-028");
    assert!(vault.commit(Snapshot::seal(wrong), &Bytes(INPUT)).is_err());
    let mut empty = snap.manifest().clone();
    empty.raw.clear();
    assert!(vault.commit(Snapshot::seal(empty), &Bytes(INPUT)).is_err());
    for _ in 0..2 {
        assert_eq!(vault.commit(snap.clone(), &Bytes(INPUT)).unwrap(), f.input);
    }
    assert!(vault.commit(snap.clone(), &Bytes(MALFORMED)).is_err());
    assert_eq!(vault.snapshot(f.input), Some(&snap));
    eprintln!(
        "Missing pages, wrong source, empty inventory and substituted bytes cannot alter a commit."
    );
}

#[test]
fn snapshot_registration_is_exact() {
    let f = Fixtures::load().unwrap();
    let mut registry = ParserRegistry::default();
    let key = f.registration().clone();
    registry.register(key.clone(), FreightParser).unwrap();
    let missing = CommittedSnapshots::default();
    assert!(
        registry
            .interpret(&missing, f.input, &key)
            .unwrap_err()
            .detail
            .contains("not committed")
    );

    let mut earlier = key.clone();
    earlier.schema.minor = 0;
    let mut breaking = key.clone();
    breaking.schema.major = 1;
    let outside = registration("SRC-US-028", 1);
    for other in [earlier, breaking, outside] {
        let err = registry
            .interpret(f.snapshots(), f.input, &other)
            .unwrap_err();
        assert!(err.detail.contains("unregistered"));
        registry
            .register(other.clone(), Probe::for_key(&other, Plant::None))
            .unwrap();
        let err = registry
            .interpret(f.snapshots(), f.input, &other)
            .unwrap_err();
        assert!(err.detail.contains("incompatible"), "{err:?}");
        assert_eq!(err.code.raw(), 275);
    }
    assert_eq!(registry.interpretations().len(), 0);
    assert_eq!(
        registry
            .interpret(f.snapshots(), f.input, &key)
            .unwrap()
            .snapshot,
        f.input
    );
    eprintln!(
        "Refused an uncommitted snapshot, a downgrade, a breaking schema and a foreign source before parsing."
    );
}

#[test]
fn malformed_rows_are_not_partially_recorded() {
    let f = Fixtures::load().unwrap();
    let snap = f.snapshots().snapshot(f.input).unwrap();
    let mut vault = CommittedSnapshots::default();
    let mut registry = ParserRegistry::default();
    let key = f.registration();
    registry.register(key.clone(), FreightParser).unwrap();
    for (raw, row, diagnostic) in [
        (b"\xff".as_slice(), None, "UTF-8"),
        (b"id,km,short_tons,seconds,usd\n1,1,1,1,1\n", None, "header"),
        (b"id,statute_miles,short_tons,seconds,usd\n", None, "empty"),
        (
            b"id,statute_miles,short_tons,seconds,usd\n1,1,1,1,1\n1,1,1,1,1\n",
            Some(2),
            "duplicate",
        ),
        (
            b"id,statute_miles,short_tons,seconds,usd\n1,1,1,1,1\n2,1,1,1,1,private-cell\n",
            Some(2),
            "five",
        ),
        (
            b"id,statute_miles,short_tons,seconds,usd\n1,1,private-cell,1,1\n",
            Some(1),
            "short_tons:",
        ),
    ] {
        let mut manifest = snap.manifest().clone();
        manifest.raw = vec![BlobRef::for_bytes(raw)];
        let id = vault.commit(Snapshot::seal(manifest), &Bytes(raw)).unwrap();
        let error = registry.interpret(&vault, id, key).unwrap_err();
        assert_eq!(error.code.raw(), 275);
        assert_eq!(error.row, row);
        assert!(error.detail.contains(diagnostic), "{error:?}");
        assert!(!error.detail.contains("private-cell"));
    }
    assert_eq!(registry.interpretations().len(), 0);
    eprintln!(
        "Invalid encoding, units, empty input, duplicate key, extra column and private cell produced no record."
    );
}

#[test]
fn uncovered_source_refused() {
    let key = registration("SRC-NA-999", 1);
    let mut registry = ParserRegistry::default();
    let err = registry
        .register(key.clone(), Probe::for_key(&key, Plant::None))
        .unwrap_err();
    assert!(err.detail.contains("coverage"));
    assert_eq!(registry.registrations().len(), 0);
    eprintln!("Uncovered source {} rejected", key.source);
}

#[test]
fn registration_source_mismatch() {
    let mut registry = ParserRegistry::default();
    let claimed = registration("SRC-US-021", 1);
    let actual = registration("SRC-US-028", 1);
    let err = registry
        .register(claimed.clone(), Probe::for_key(&actual, Plant::None))
        .unwrap_err();
    assert!(err.detail.contains("source"));
    let mut wrong = claimed.clone();
    wrong.schema = actual.schema;
    assert!(
        registry
            .register(wrong, Probe::for_key(&claimed, Plant::None))
            .is_err()
    );
    let other = registration("SRC-US-021", 2);
    assert!(
        registry
            .register(other, Probe::for_key(&claimed, Plant::None))
            .is_err()
    );
    assert_eq!(registry.registrations().len(), 0);
    eprintln!("Source 028 as 021, foreign schema and foreign parser version all rejected.");
}

fn check_units(convert: impl Fn(Rational, &str) -> Result<Mm, ParseRefusal>) {
    assert_eq!(
        convert(Rational::ONE, "statute_mile").unwrap(),
        Mm::new(1_609_344),
        "statute mile scale"
    );
    let (kg, remainder) =
        units::mass(Rational::from_integer(10), "short_ton", MASS_ROUNDING).unwrap();
    assert_eq!(kg, Kg::new(9_072));
    assert_eq!(remainder, Rational::new(-1_526, 10_000).unwrap());
    assert_eq!(
        units::duration(units::decimal("1.025").unwrap(), "s").unwrap(),
        DurationMs::new(1_025)
    );
    assert_eq!(
        units::money(units::decimal("1.00").unwrap(), Currency::Usd).unwrap(),
        Money::new(100, Currency::Usd)
    );
    assert!(convert(Rational::from_integer(i128::from(u64::MAX)), "statute_mile").is_err());
}

#[test]
fn units_checked() {
    check_units(units::distance);
    assert!(units::mass(Rational::ONE, "tons", Rounding::HalfEven).is_err());
    assert!(units::mass(Rational::new(-1, 8).unwrap(), "kg", Rounding::HalfEven).is_err());
    assert!(units::distance(Rational::ONE, "mile").is_err());
    assert!(units::duration(Rational::new(1, 10).unwrap(), "ms").is_err());
    assert!(units::money(Rational::from_integer(i128::MAX), Currency::Cad).is_err());
    assert!(units::money(units::decimal("0.001").unwrap(), Currency::Usd).is_err());
    for invalid in [
        "",
        ".",
        "-.",
        "1.",
        "1.2.3",
        "1e2",
        "NaN",
        "+1",
        " 1",
        "1,2",
        "١",
        "9999999999999999999999999999999999999999",
    ] {
        assert!(
            units::decimal(invalid).is_err(),
            "unexpected decimal {invalid}"
        );
    }
    eprintln!(
        "1 mi = 1609344 mm, 10 short tons = 9072 kg once rounded, 1.025 s = 1025 ms, USD 1 = 100 cents."
    );
}

#[test]
#[should_panic(expected = "statute mile scale")]
fn unit_mutant_x1000() {
    check_units(|value, unit| {
        let expected = units::distance(value, unit)?;
        eprintln!("MUTANT_ACTIVATED: unit_mutant_x1000 (multiplied millimetres by 1000)");
        Ok(Mm::new(expected.get().checked_mul(1000).unwrap()))
    });
}
