//! BD-0032.1. These checks also run without any adapter feature.
use std::{collections::BTreeSet, process::Command};

use frr_core::{
    digest::ContentHash,
    money::{Currency, Money},
    quantity::{DurationMs, Kg, Mm, Rounding},
};
use frr_ingest::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, Interpretation, ParseRefusal, Parser,
    TableDigest,
    golden::{Golden, GoldenError},
    schema::{
        FieldFlag, FieldFlags, FreightField, FreightRow, MASS_ROUNDING, freight_contract,
        freight_schema,
    },
};

const ROWS: &str = include_str!("../../../fixtures/ingest/SRC-US-066/0.1/expected_rows.jsonl");
const ROOT: &str = include_str!("../../../fixtures/ingest/SRC-US-066/0.1/expected.digest");

fn rows() -> Vec<FreightRow> {
    let rows: Vec<_> = ROWS
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 50);
    rows
}

#[test]
fn digest_order_independent() {
    let mut rows = rows();
    let baseline = CanonicalTable::new(rows.clone());
    rows.reverse();
    rows.rotate_left(13);
    let shuffled = CanonicalTable::new(rows);
    assert_ne!(baseline.rows, shuffled.rows);
    assert_eq!(baseline.digest, shuffled.digest);
    let golden = Golden::load(ROOT, ROWS).unwrap();
    golden.check(&baseline).unwrap();
    golden.check(&shuffled).unwrap();
    eprintln!("50 permuted rows, independent root {}", baseline.digest.0);
}

#[test]
fn digest_row_sensitive() {
    let mut table = CanonicalTable::new(rows());
    let before = table.digest;
    table.rows[12].charge = Money::new(5, Currency::Usd);
    let golden = Golden::load(ROOT, ROWS).unwrap();
    assert_eq!(golden.check(&table), Err(GoldenError::StaleTable));
    let changed = CanonicalTable::new(table.rows);
    assert_ne!(before, changed.digest);
    assert_eq!(
        golden.check(&changed),
        Err(GoldenError::DigestChanged {
            pinned: before,
            observed: changed.digest
        })
    );
    let corrupt_rows = Golden::load(ROOT, &ROWS.replacen("9072", "9073", 1)).unwrap();
    assert_eq!(
        corrupt_rows.check(&CanonicalTable::new(rows())),
        Err(GoldenError::RowsChanged)
    );
    eprintln!(
        "One edited cell changed {} to {}. A forged row file also failed.",
        before.0, changed.digest.0
    );
}

#[test]
fn golden_repin_needs_reason() {
    let golden = Golden::load(ROOT, ROWS).unwrap();
    let mut rows = rows();
    rows[0].mass = Kg::new(9_073);
    let next = CanonicalTable::new(rows);
    for reason in ["", "  \t\n"] {
        assert_eq!(
            golden.repin(&next, reason),
            Err(GoldenError::ReasonRequired)
        );
    }
    let reason = "independent test of a corrected input mass";
    let proposal = golden.repin(&next, reason).unwrap();
    let change = proposal.change().unwrap();
    assert_eq!(change.reason, reason);
    assert_eq!(change.previous, golden.digest().0);
    assert_eq!(change.replacement, next.digest.0);
    proposal.check(&next).unwrap();
    assert!(golden.check(&next).is_err());
    assert_eq!(golden.rows(), ROWS);
    eprintln!("Repin proposal retained both roots and the reason. Original pin unchanged.");
}

#[test]
fn schema_builds_without_adapter() {
    let schema = freight_schema();
    let contract = freight_contract();
    assert_eq!(
        (schema.source.as_str(), schema.major, schema.minor),
        ("SRC-US-066", 0, 1)
    );
    assert_eq!(contract.keys[0].fields, ["id"]);
    assert_eq!(contract.keys[0].unique_within, "snapshot");
    assert_eq!(
        contract
            .columns
            .iter()
            .map(|c| c.unit.as_deref())
            .collect::<Vec<_>>(),
        [
            None,
            Some("mm"),
            Some("kg"),
            Some("ms"),
            Some("USD cents"),
            None
        ]
    );
    assert_eq!(MASS_ROUNDING, Rounding::HalfEven);
    let mut row = FreightRow {
        id: 1,
        distance: Mm::new(1_609_344),
        mass: Kg::new(9_072),
        elapsed: DurationMs::new(128_000),
        charge: Money::new(100, Currency::Usd),
        flags: FieldFlags::new(),
    };
    let key = row.key();
    let hash = row.row_hash();
    row.flags
        .insert(FreightField::Mass, BTreeSet::from([FieldFlag::Rounded]));
    assert_eq!(row.key(), key);
    assert_ne!(row.row_hash(), hash);
    assert_eq!(row, rows()[0]);
    eprintln!(
        "Schema and field-level flag binding. fixture-adapter={}",
        cfg!(feature = "fixture-adapter")
    );
}

fn forbidden(name: &str) -> bool {
    matches!(
        name,
        "time"
            | "chrono"
            | "jiff"
            | "instant"
            | "web-time"
            | "clock"
            | "quanta"
            | "tokio"
            | "reqwest"
            | "ureq"
            | "surf"
            | "isahc"
            | "attohttpc"
            | "curl"
            | "mio"
            | "socket2"
            | "async-std"
            | "smol"
            | "frr-archive"
            | "frr-runtime"
            | "frr-net"
    ) || [
        "asupersync",
        "http",
        "hyper",
        "actix-web",
        "aws-sdk-",
        "rustls",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

#[test]
fn no_clock_no_net() {
    for planted in [
        "asupersync",
        "http-body",
        "hyper",
        "reqwest",
        "ureq",
        "chrono",
        "time",
        "jiff",
    ] {
        assert!(
            forbidden(planted),
            "failed to detect planted dependency {planted}"
        );
    }
    // Runs inside the same remote test job. Offline metadata only, no build.
    let mut tree = Command::new("cargo");
    tree.args([
        "tree",
        "--offline",
        "--locked",
        "-p",
        "frr-ingest",
        "--no-default-features",
        "-e",
        "normal,build",
        "--prefix",
        "none",
    ]);
    if cfg!(feature = "fixture-adapter") {
        tree.args(["--features", "fixture-adapter"]);
    }
    let result = tree
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    eprint!("{stderr}");
    assert!(
        result.status.success(),
        "offline tree failed: {}",
        result.status
    );
    let stdout = String::from_utf8(result.stdout).unwrap();
    let packages: BTreeSet<_> = stdout
        .lines()
        .filter_map(|s| s.split_whitespace().next())
        .collect();
    for required in ["frr-ingest", "frr-core", "frr-src", "frr-store"] {
        assert!(
            packages.contains(required),
            "incomplete dependency tree: {stdout}"
        );
    }
    for name in &packages {
        assert!(!forbidden(name), "impure dependency {name}: {stdout}");
    }
    eprintln!(
        "Checked {} normal and build dependencies including the root: {packages:?}",
        packages.len()
    );
}

#[test]
fn contract_types_single_home() {
    // Both the function arguments and return types are checked by rustc.
    fn accepts_parser<P: frr_src::parse::Parser + ?Sized>(_: &P) {}
    fn identical(p: &dyn Parser<Row = FreightRow>, b: &dyn BlobStore) {
        accepts_parser(p);
        let _: &dyn frr_store::object::BlobStore = b;
    }
    let _: fn(&dyn Parser<Row = FreightRow>, &dyn BlobStore) = identical;
    fn assert_row<R: frr_src::custody::CanonicalRow>() {}
    fn same_row<R: CanonicalRow>() {
        assert_row::<R>();
    }
    same_row::<FreightRow>();
    let _: CanonicalTable<FreightRow> = frr_src::custody::CanonicalTable::new(rows());
    let _: TableDigest = frr_src::custody::TableDigest(ContentHash::hash(b"contract"));
    let _: BlobRef = frr_store::object::BlobRef::for_bytes(b"address");
    let _: fn(ParseRefusal) -> frr_src::parse::ParseRefusal = std::convert::identity;
    let _: fn(Interpretation) -> frr_src::custody::Interpretation = std::convert::identity;
    eprintln!(
        "One Parser, BlobStore, BlobRef, row, table, refusal, digest and interpretation contract."
    );
}
