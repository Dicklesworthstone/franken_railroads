//! BD-0032.2 tests 1, 2 and 4-11: the NARN lines (SRC-NA-001) and nodes
//! (SRC-NA-002) parsers on excerpts of the Week-0 capture, the layout,
//! spatial-reference and coverage refusals, and the release set's coherence
//! receipt, coherent-default gate and head compare-and-set.
//!
//! Fixtures: `fixtures/ingest/SRC-NA-00{1,2}/1.0/` hold the captured layer
//! description byte for byte, an object-id list and one query page of
//! features copied from the capture (20 arcs: a connected cluster plus arcs
//! with three owners, four trackage-rights holders, Canada, Mexico, the
//! shortest arc, a null `TRACKS` and a yard; 30 nodes: every end node of
//! those arcs except the from nodes of arcs 328175 and 315770, plus
//! nodes with each `BNDRY` code). Golden rows and digests were computed
//! by an independent Python reading of the same files.

use std::collections::BTreeSet;

use frr_core::{digest::ContentHash, ids::IdemKey, key::Sha256, time::UtcMillis};
use frr_ingest::{
    CanonicalRow, CanonicalTable, SnapshotId,
    golden::Golden,
    narn::{self, Integrity, NarnArc, NarnNode},
    narn_set::{self, Capture, Coherence, Fault, PublisherBundle, SetFault, Traversal},
};
use frr_src::{
    admission::AdmissionId,
    release::{DefaultScope, ReleaseFault, Roster, advance_head, read_head},
};
use frr_store::{cell::CellFault, memory::MemoryStore};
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

// Release set: tests 4-8 and 11.

const LINES_PINS: &str = fixture!("SRC-NA-001", "snapshots.json");
const NODES_PINS: &str = fixture!("SRC-NA-002", "snapshots.json");
/// The bootstrap control's receipt reference, computed by an independent
/// Python reading of the fixtures.
const BOOTSTRAP_RECEIPT: &str = "c1326e441a296da0bdb41a5babc648f75d158e09c2ef3442dc19080f88ac591c";

/// A member's snapshot id, retrieval and layer edit time from its pins.
fn pinned(pins: &str) -> (SnapshotId, UtcMillis, UtcMillis) {
    let pins: serde_json::Value = serde_json::from_str(pins).unwrap();
    (
        SnapshotId(pins["input"]["snapshot"].as_str().unwrap().parse().unwrap()),
        UtcMillis::new(pins["retrieved_at_ms"].as_i64().unwrap()),
        UtcMillis::new(pins["arcgis_edit_ms"].as_i64().unwrap()),
    )
}

/// The fixture arcs whose end nodes are all in the nodes fixture.
fn resolving_lines() -> CanonicalTable<NarnArc> {
    CanonicalTable::new(
        lines()
            .rows
            .into_iter()
            .filter(|a| a.arc != 328175 && a.arc != 315770)
            .collect(),
    )
}

fn capture<'a, R>(
    admission: AdmissionId,
    pins: &str,
    table: &'a CanonicalTable<R>,
) -> Capture<'a, R> {
    let (snapshot, retrieved_at, data_last_edit) = pinned(pins);
    Capture {
        admission,
        snapshot,
        retrieved_at,
        data_last_edit,
        table,
    }
}

fn label(text: &str) -> AdmissionId {
    AdmissionId(ContentHash::hash(text.as_bytes()))
}

fn bundle(names: [SnapshotId; 2]) -> PublisherBundle {
    PublisherBundle {
        evidence: SnapshotId(Sha256([7; 32])),
        names: BTreeSet::from(names),
    }
}

/// Real admissions of a member snapshot, as BD-0025.5's tests build them.
mod admit {
    use std::collections::BTreeSet;

    use frr_core::digest::{ContentHash, Digest};
    use frr_core::ids::AnchorRef;
    use frr_core::key::SnapshotId;
    use frr_core::time::UtcMillis;
    use frr_core::time::witness::RecordStamp;
    use frr_src::admission::*;
    use frr_src::check::*;
    use frr_src::custody::InterpretationId;

    fn h(label: &str) -> ContentHash {
        Digest::hash(label.as_bytes())
    }

    pub fn real(label: &str, custody: SnapshotId) -> AdmissionReceipt {
        let stat = DriftStat {
            value: DriftValue::Count(0),
            threshold: DriftValue::Count(1),
            reference: None,
        };
        AdmissionReceipt::admit(AdmissionParts {
            interpretation: InterpretationId(h(&format!("interp/{label}"))),
            drift: DriftVerdict {
                checks: DriftKind::ALL
                    .iter()
                    .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
                    .collect(),
                detectors: DetectorSetVersion(h("detectors")),
                semantic_mode: SemanticMonitorMode::Heuristic {
                    sensitivity_label: "default".into(),
                },
            },
            completeness: CompletenessVerdict {
                expected: ExtentDigest(h("extent")),
                observed: ExtentDigest(h("extent")),
                disposition: Completeness::Complete,
            },
            frozen_readers: vec![],
            roster: ReaderRosterVersion(h("roster")),
            read_policy: ReadPolicyRef(h("policy")),
            anchor: RecordStamp::new_checked(
                UtcMillis::new(1_796_464_800_000),
                AnchorRef::from_digest(h("anchor")),
            ),
            origin: OriginBinding::Real { custody },
            prev: None,
            uses: BTreeSet::from(["default".to_owned()]),
        })
        .expect("all eight drift kinds")
    }
}

/// Test 4: stable, fully resolving captures with no publisher joint-cut
/// evidence file the exact StructuralOnly receipt.
#[test]
fn bootstrap_control_structural_only() {
    let (lines, nodes) = (resolving_lines(), nodes());
    let receipt = narn_set::receipt(
        &capture(label("narn-lines-admission"), LINES_PINS, &lines),
        &capture(label("narn-nodes-admission"), NODES_PINS, &nodes),
        None,
    );
    assert_eq!(receipt.coherence, Coherence::StructuralOnly);
    assert_eq!(receipt.integrity.dangling, 0);
    assert_eq!(receipt.integrity.resolved, 18);
    assert_eq!(receipt.incidence_mismatches, 0);
    assert_eq!((receipt.lines.rows, receipt.nodes.rows), (18, 30));
    assert_eq!(
        (receipt.lines.key, receipt.nodes.key),
        ("FRAARCID", "FRANODEID")
    );
    assert_eq!(
        receipt.capture_interval,
        [1_796_017_834_944, 1_796_018_230_215]
    );
    // The two layers' edit dates differ, as on the live service.
    assert_ne!(
        receipt.lines.data_last_edit_ms,
        receipt.nodes.data_last_edit_ms
    );
    assert_eq!(receipt.reference().0.to_string(), BOOTSTRAP_RECEIPT);
    assert_eq!(
        narn_set::traversal(&receipt),
        Traversal::NeedsIndependentSupport
    );
}

/// Test 5: the bootstrap receipt cannot back a coherent default, and a
/// manifest cannot borrow another receipt's verdict.
#[test]
fn bootstrap_cannot_advance_coherent() {
    let (lines, nodes) = (resolving_lines(), nodes());
    let (l, n) = (
        capture(label("narn-lines-admission"), LINES_PINS, &lines),
        capture(label("narn-nodes-admission"), NODES_PINS, &nodes),
    );
    let structural = narn_set::receipt(&l, &n, None);
    let roster = Roster::default().version();
    let manifest = structural.manifest(None, roster);
    assert_eq!(
        narn_set::coherent_default(&manifest, &structural, &[]),
        Err(SetFault::NotCoherent)
    );
    let coherent = narn_set::receipt(&l, &n, Some(&bundle([l.snapshot, n.snapshot])));
    let borrowed = coherent.manifest(None, roster);
    assert_eq!(
        narn_set::coherent_default(&borrowed, &structural, &[]),
        Err(SetFault::ReceiptMismatch)
    );
}

#[test]
fn edited_verdict_cannot_issue_its_own_manifest() {
    let (mut lines, nodes) = (resolving_lines(), nodes());
    let (ls, ns) = (pinned(LINES_PINS).0, pinned(NODES_PINS).0);
    let (la, na) = (admit::real("lines", ls), admit::real("nodes", ns));
    let n = capture(na.id(), NODES_PINS, &nodes);
    let l = capture(la.id(), LINES_PINS, &lines);
    let mut upgraded = narn_set::receipt(&l, &n, None);
    assert!(upgraded.verify());
    let real = narn_set::receipt(&l, &n, Some(&bundle([ls, ns])));
    upgraded.coherence = real.coherence.clone();
    // A recomputed content address alone cannot distinguish these two.
    assert_eq!(upgraded.reference(), real.reference());
    assert!(real.verify());
    let mut shifted = real.clone();
    shifted.lines.retrieved_at_ms -= 1;
    lines.rows[0].division = Some("uncommitted edit".into());
    let stale = narn_set::receipt(
        &capture(la.id(), LINES_PINS, &lines),
        &n,
        Some(&bundle([ls, ns])),
    );
    for changed in [upgraded, shifted, stale] {
        assert!(!changed.verify());
        let manifest = changed.manifest(None, Roster::default().version());
        assert_eq!(
            narn_set::coherent_default(&manifest, &changed, &[&la, &na]),
            Err(SetFault::ReceiptMismatch)
        );
        assert_eq!(narn_set::traversal(&changed), Traversal::Excluded);
    }
    eprintln!(
        "edited verdict, moved capture time and stale canonical digest rejected despite regenerated manifests"
    );
}

/// Test 6: a publisher bundle naming both members makes the set Coherent, and
/// it backs a coherent default with admissions of exactly those snapshots.
#[test]
fn publisher_bundle_coherent() {
    let (lines, nodes) = (resolving_lines(), nodes());
    let (ls, ns) = (pinned(LINES_PINS).0, pinned(NODES_PINS).0);
    let (la, na) = (admit::real("lines", ls), admit::real("nodes", ns));
    let receipt = narn_set::receipt(
        &capture(la.id(), LINES_PINS, &lines),
        &capture(na.id(), NODES_PINS, &nodes),
        Some(&bundle([ls, ns])),
    );
    assert_eq!(
        receipt.coherence,
        Coherence::Coherent {
            publisher_evidence: "07".repeat(32)
        }
    );
    assert_eq!(narn_set::traversal(&receipt), Traversal::Usable);
    let manifest = receipt.manifest(None, Roster::default().version());
    let eligible = narn_set::coherent_default(&manifest, &receipt, &[&la, &na]).unwrap();
    assert_eq!(eligible.id(), manifest.id());
    // An admission of another snapshot under a member's id cannot stand in.
    let other = admit::real("lines", ns);
    assert_eq!(
        narn_set::coherent_default(&manifest, &receipt, &[&other, &na]),
        Err(SetFault::CustodyMismatch)
    );
}

/// Test 7: nodes from another cut with one node moved, the lines bytes
/// unchanged, make an explicitly Mixed set that dated traversal excludes,
/// publisher bundle or not.
#[test]
fn mixed_incidence_excluded() {
    let resolving = resolving_lines();
    let mut moved = nodes().rows;
    let node = moved.iter_mut().find(|n| n.node == 312341).unwrap();
    node.point[1] = "42.0190516003715".into();
    let moved = CanonicalTable::new(moved);
    let (l, n) = (
        capture(label("narn-lines-admission"), LINES_PINS, &resolving),
        capture(label("narn-nodes-admission-2"), NODES_PINS, &moved),
    );
    let mixed = narn_set::receipt(&l, &n, Some(&bundle([l.snapshot, n.snapshot])));
    // Arcs 300006, 304972 and 304977 meet node 312341.
    assert_eq!(
        mixed.coherence,
        Coherence::Mixed {
            faults: vec![Fault::IncidenceMismatch { arcs: 3 }]
        }
    );
    assert_eq!(mixed.integrity.dangling, 0, "every key still resolves");
    let original = nodes();
    let base = narn_set::receipt(&l, &capture(label("n"), NODES_PINS, &original), None);
    assert_eq!(mixed.lines.table, base.lines.table, "line-byte parity");
    assert_eq!(narn_set::traversal(&mixed), Traversal::Excluded);
    let manifest = mixed.manifest(None, Roster::default().version());
    assert_eq!(
        narn_set::coherent_default(&manifest, &mixed, &[]),
        Err(SetFault::NotCoherent)
    );
    // The full fixture's two dangling arcs are a structural fault as well.
    let all = lines();
    let dangling = narn_set::receipt(
        &capture(label("a"), LINES_PINS, &all),
        &capture(label("b"), NODES_PINS, &original),
        None,
    );
    assert_eq!(
        dangling.coherence,
        Coherence::Mixed {
            faults: vec![Fault::DanglingArcs { arcs: 2 }]
        }
    );
}

/// Test 8: two valid members of equal cardinality from different cuts, every
/// key resolving, are not Coherent, even with equal edit dates or a bundle
/// that names another pair.
#[test]
fn equal_cardinality_different_cuts() {
    let (lines, nodes) = (resolving_lines(), nodes());
    let l = capture(label("narn-lines-admission"), LINES_PINS, &lines);
    let mut later = capture(label("narn-nodes-later"), NODES_PINS, &nodes);
    later.snapshot = SnapshotId(Sha256([9; 32]));
    later.data_last_edit = l.data_last_edit;
    let receipt = narn_set::receipt(&l, &later, None);
    assert_eq!(receipt.nodes.rows, 30);
    assert_eq!(receipt.integrity.dangling, 0);
    assert_eq!(
        receipt.lines.data_last_edit_ms,
        receipt.nodes.data_last_edit_ms
    );
    assert_eq!(receipt.coherence, Coherence::StructuralOnly);
    // The bundle names the captured nodes snapshot, not this one.
    let captured = pinned(NODES_PINS).0;
    let elsewhere = narn_set::receipt(&l, &later, Some(&bundle([l.snapshot, captured])));
    assert_eq!(elsewhere.coherence, Coherence::StructuralOnly);
}

/// Test 11: a coherent set committed against a stale expected predecessor
/// is refused and the head is unchanged.
#[test]
fn head_advance_cas() {
    let (lines, nodes) = (resolving_lines(), nodes());
    let (ls, ns) = (pinned(LINES_PINS).0, pinned(NODES_PINS).0);
    let scope = DefaultScope("narn/coherent".into());
    let roster = Roster::default().version();
    let mut store = MemoryStore::new();
    let set = |tag: &str| {
        let (la, na) = (
            admit::real(&format!("lines/{tag}"), ls),
            admit::real(&format!("nodes/{tag}"), ns),
        );
        let receipt = narn_set::receipt(
            &capture(la.id(), LINES_PINS, &lines),
            &capture(na.id(), NODES_PINS, &nodes),
            Some(&bundle([ls, ns])),
        );
        let manifest = receipt.manifest(None, roster);
        let eligible = narn_set::coherent_default(&manifest, &receipt, &[&la, &na]).unwrap();
        (manifest, eligible)
    };
    let (first, h1) = set("h1");
    let done = advance_head(
        &mut store,
        &scope,
        h1,
        None,
        roster,
        &[],
        IdemKey::from_digest(ContentHash::hash(b"narn/h1")),
    )
    .unwrap();
    assert_eq!(done.head, first.id());
    let before = read_head(&store, &scope).unwrap();
    // Prepared against the empty head, after H1 was committed.
    let (_, h2) = set("h2");
    let refused = advance_head(
        &mut store,
        &scope,
        h2,
        None,
        roster,
        &[],
        IdemKey::from_digest(ContentHash::hash(b"narn/h2")),
    );
    assert!(
        matches!(
            refused,
            Err(ReleaseFault::Cell(CellFault::StaleExpected { .. }))
        ),
        "{refused:?}"
    );
    assert_eq!(read_head(&store, &scope).unwrap(), before);
    assert_eq!(before.state.head, Some(first.id()));
}
