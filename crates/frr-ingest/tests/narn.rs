//! BD-0032.2 tests 1, 2, 9 and 10: the NARN lines (SRC-NA-001) and nodes
//! (SRC-NA-002) parsers on excerpts of the Week-0 capture, plus the layout,
//! spatial-reference and coverage refusals.
//!
//! Fixtures: `fixtures/ingest/SRC-NA-00{1,2}/1.0/` hold the captured layer
//! description byte for byte, an object-id list and one query page of
//! features copied from the capture (20 arcs: a connected cluster plus arcs
//! with three owners, four trackage-rights holders, Canada, Mexico, the
//! shortest arc, a null `TRACKS` and a yard; 30 nodes: every end node of
//! those arcs except the from nodes of arcs 328175 and 315770, plus
//! nodes with each `BNDRY` code). Golden rows and digests were computed
//! by an independent Python reading of the same files.

use frr_ingest::{
    CanonicalRow, CanonicalTable,
    golden::Golden,
    narn::{self, Integrity, NarnArc, NarnNode},
};
use serde::Serialize;

macro_rules! fixture {
    ($src:literal, $file:literal) => {
        include_str!(concat!("../../../fixtures/ingest/", $src, "/1.0/", $file))
    };
}

const LINES_LAYER: &str = fixture!("SRC-NA-001", "layer.json");
const LINES_IDS: &str = fixture!("SRC-NA-001", "ids.json");
const LINES_PAGE: &str = fixture!("SRC-NA-001", "page-1.json");
const LINES_DIGEST: &str = fixture!("SRC-NA-001", "expected.digest");
const LINES_ROWS: &str = fixture!("SRC-NA-001", "expected_rows.jsonl");
const NODES_LAYER: &str = fixture!("SRC-NA-002", "layer.json");
const NODES_IDS: &str = fixture!("SRC-NA-002", "ids.json");
const NODES_PAGE: &str = fixture!("SRC-NA-002", "page-1.json");
const NODES_DIGEST: &str = fixture!("SRC-NA-002", "expected.digest");
const NODES_ROWS: &str = fixture!("SRC-NA-002", "expected_rows.jsonl");

fn lines() -> CanonicalTable<NarnArc> {
    narn::lines(
        LINES_LAYER.as_bytes(),
        LINES_IDS.as_bytes(),
        &[LINES_PAGE.as_bytes().to_vec()],
    )
    .unwrap()
}

fn nodes() -> CanonicalTable<NarnNode> {
    narn::nodes(
        NODES_LAYER.as_bytes(),
        NODES_IDS.as_bytes(),
        &[NODES_PAGE.as_bytes().to_vec()],
    )
    .unwrap()
}

/// Each row's JSON, in key order, against the golden lines.
fn same_lines<R: CanonicalRow + Serialize>(table: &CanonicalTable<R>, golden: &str) {
    let mut got: Vec<(Vec<u8>, String)> = table
        .rows
        .iter()
        .map(|r| (r.key(), serde_json::to_string(r).unwrap()))
        .collect();
    got.sort();
    assert_eq!(got.len(), golden.lines().count());
    for ((_, got), want) in got.iter().zip(golden.lines()) {
        assert_eq!(got, want);
    }
}

fn arc(table: &CanonicalTable<NarnArc>, id: i64) -> &NarnArc {
    table.rows.iter().find(|r| r.arc == id).unwrap()
}

/// Test 1.
#[test]
fn lines_golden() {
    let table = lines();
    assert_eq!(table.rows.len(), 20);
    same_lines(&table, LINES_ROWS);
    Golden::load(LINES_DIGEST, LINES_ROWS)
        .unwrap()
        .check(&table)
        .unwrap();
    let up = arc(&table, 300006);
    assert_eq!(up.owner_candidates, ["UP"]);
    assert_eq!(up.tracks, Some(1));
    assert_eq!(up.miles.as_deref(), Some("0.7004531239453642"));
    // 0.7004531239453642 mi × 1,609,344 mm/mi = 1,127,269.6… mm.
    assert_eq!(up.length_mm, Some(1_127_270));
    assert_eq!(up.km.as_deref(), Some("1.127272286847302"));
    assert_eq!(
        up.paths,
        [[
            ["-121.599164999216", "42.0180516003715"],
            ["-121.585555119318", "42.0180723841945"]
        ]]
    );
    let untracked = arc(&table, 533302);
    assert_eq!(untracked.tracks, None);
    assert!(untracked.owner_candidates.is_empty());
    let countries: std::collections::BTreeSet<&str> =
        table.rows.iter().map(|r| r.country.as_str()).collect();
    assert_eq!(
        countries.into_iter().collect::<Vec<_>>(),
        ["CA", "MX", "US"]
    );
}

/// Test 2.
#[test]
fn nodes_golden() {
    let table = nodes();
    assert_eq!(table.rows.len(), 30);
    same_lines(&table, NODES_ROWS);
    Golden::load(NODES_DIGEST, NODES_ROWS)
        .unwrap()
        .check(&table)
        .unwrap();
    let boundary = |id: i64| table.rows.iter().find(|r| r.node == id).unwrap().boundary;
    assert_eq!(boundary(304539), Some(1), "state");
    assert_eq!(boundary(301081), Some(2), "international");
    assert_eq!(boundary(300265), Some(3), "county");
    assert_eq!(boundary(497053), None, "published null");
    let international = table.rows.iter().find(|r| r.node == 301081).unwrap();
    assert_eq!(
        international.point,
        ["-123.28366764797724", "49.00222782705146"]
    );
}

/// Test 9: owners are role candidates in published order; the row has no
/// operating claim.
#[test]
fn rrowner_role_candidates() {
    let table = lines();
    assert_eq!(
        arc(&table, 328175).owner_candidates,
        ["SDNR", "BNSF", "NCTD"]
    );
    let shared = arc(&table, 315770);
    assert_eq!(shared.owner_candidates, ["CORP", "UP"]);
    assert_eq!(shared.trackage_rights, ["BNSF", "CBR", "CORP", "PNWR"]);
    for row in &table.rows {
        let json = serde_json::to_value(row).unwrap();
        let keys: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert!(keys.contains(&"owner_candidates"));
        assert!(
            keys.iter().all(|k| !k.contains("operat")),
            "{}: {keys:?}",
            row.arc
        );
    }
}

/// Test 10: two arcs' from nodes are left out of the nodes fixture.
#[test]
fn referential_integrity_counts() {
    let counts = narn::integrity(&lines().rows, &nodes().rows);
    assert_eq!(
        counts,
        Integrity {
            arcs: 20,
            resolved: 18,
            dangling_from: 2,
            dangling_to: 0,
            dangling: 2,
        }
    );
}

fn refused_lines(layer: &str, ids: &str, pages: &[&str]) -> String {
    let pages: Vec<Vec<u8>> = pages.iter().map(|p| p.as_bytes().to_vec()).collect();
    narn::lines(layer.as_bytes(), ids.as_bytes(), &pages)
        .unwrap_err()
        .detail
}

#[test]
fn narn_layout_drift_refused() {
    let renamed = LINES_LAYER.replacen("\"TRACKS\"", "\"MAINTRACKS\"", 1);
    assert_ne!(renamed, LINES_LAYER);
    assert_eq!(
        refused_lines(&renamed, LINES_IDS, &[LINES_PAGE]),
        "layout: the layer's fields match no registered NARN schema"
    );
    let page = LINES_PAGE.replacen("\"TRACKS\"", "\"MAINTRACKS\"", 1);
    assert_eq!(
        refused_lines(LINES_LAYER, LINES_IDS, &[&page]),
        "layout: a page's fields match no registered NARN schema"
    );
    // A nodes page is not a lines page.
    assert_eq!(
        refused_lines(LINES_LAYER, NODES_IDS, &[NODES_PAGE]),
        "layout: a page's fields match no registered NARN schema"
    );
    let mercator = LINES_PAGE.replacen("\"wkid\":4326", "\"wkid\":3857", 1);
    assert_ne!(mercator, LINES_PAGE);
    assert_eq!(
        refused_lines(LINES_LAYER, LINES_IDS, &[&mercator]),
        "layout: a page is not in EPSG:4326"
    );
}

#[test]
fn narn_incomplete_capture_refused() {
    let extra = LINES_IDS.replacen("\"objectIds\":[", "\"objectIds\":[999999999,", 1);
    assert_ne!(extra, LINES_IDS);
    assert_eq!(
        refused_lines(LINES_LAYER, &extra, &[LINES_PAGE]),
        "coverage: the pages do not hold exactly the listed object ids"
    );
    assert_eq!(
        refused_lines(LINES_LAYER, LINES_IDS, &[LINES_PAGE, LINES_PAGE]),
        "coverage: two pages hold one object id"
    );
    let truncated = LINES_PAGE.replacen('{', "{\"exceededTransferLimit\":true,", 1);
    assert_eq!(
        refused_lines(LINES_LAYER, LINES_IDS, &[&truncated]),
        "coverage: a page was truncated"
    );
    assert_eq!(
        refused_lines(LINES_LAYER, LINES_IDS, &[]),
        "coverage: the pages do not hold exactly the listed object ids"
    );
}
