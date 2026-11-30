//! BD-0008 (frr-35w.2): the committed Week-0 manifest against the frozen
//! inventory, for SRC-US-041 (EP 724) and SRC-US-054 (EP 787).
//!
//! These read the real `archive/week0_manifest.jsonl`, not a fixture: they
//! are red until every inventoried file of both sources has a custody row
//! (or a complete `Lost` row). Each check also runs on a planted copy to
//! show it can fail. Tests 4 and 8 are fixture tests in `capture.rs`
//! (`revision_is_separate_acquisition`, `http_403_converts_to_manual`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use frr_archive::appj::TargetClass;
use frr_archive::inventory::{self, Inventory, Role};
use frr_archive::manifest::{self, Disposition, Retrieval, Row};

const INVENTORY: &str = "registries/archive/week0_inventory.toml";
const MANIFEST: &str = "archive/week0_manifest.jsonl";
const SOURCES: [&str; 2] = ["SRC-US-041", "SRC-US-054"];

/// Every digest from the committed inventory back to the listing freeze,
/// following the re-enumeration log's `supersedes` links.
fn lineage(inv: &Inventory) -> Vec<String> {
    let log = fs::read_to_string(root().join("registries/archive/week0_reenumeration.jsonl"))
        .expect("re-enumeration log");
    let parent: BTreeMap<String, Option<String>> = log
        .lines()
        .map(|l| {
            let e: serde_json::Value = serde_json::from_str(l).expect("log entry");
            (
                e["new_digest"].as_str().expect("new_digest").to_string(),
                e["supersedes"].as_str().map(str::to_string),
            )
        })
        .collect();
    let (mut out, mut next) = (Vec::new(), Some(inv.inventory.digest.clone()));
    while let Some(d) = next {
        assert!(!out.contains(&d), "lineage cycle at {d}");
        next = parent
            .get(&d)
            .unwrap_or_else(|| panic!("{d} is not logged"))
            .clone();
        out.push(d);
    }
    out
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> (Inventory, Vec<Row>) {
    let text = fs::read_to_string(root().join(INVENTORY)).expect("read the committed inventory");
    let inv = inventory::parse(&text).expect("the committed inventory parses");
    let rows = manifest::read_rows(&root().join(MANIFEST)).expect("read the committed manifest");
    (inv, rows)
}

/// The latest custody row per target (dry-run `Planned` rows never count).
fn latest(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let mut m = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r.disposition != Disposition::Planned)
    {
        m.insert(r.target_id.as_str(), r);
    }
    m
}

fn settled(d: &Disposition) -> bool {
    matches!(
        d,
        Disposition::Captured { .. }
            | Disposition::CapturedUnpinned
            | Disposition::Partial { .. }
            | Disposition::Lost { .. }
    )
}

/// Inventory targets of `src` (optionally one role) with no settled custody
/// row, or whose captured row lacks a blob or a second copy of each blob.
fn unsettled<'a>(inv: &'a Inventory, rows: &[Row], src: &str, role: Option<Role>) -> Vec<&'a str> {
    let l = latest(rows);
    inv.target
        .iter()
        .filter(|t| t.src == src && role.as_ref().is_none_or(|r| &t.role == r))
        .filter(|t| match l.get(t.target_id.as_str()) {
            None => true,
            Some(r) if !settled(&r.disposition) => true,
            Some(r) if matches!(r.disposition, Disposition::Lost { .. }) => false,
            Some(r) => {
                r.blobs.is_empty()
                    || r.blobs
                        .iter()
                        .any(|b| !r.second_copy.iter().any(|c| c.sha256 == b.sha256))
            }
        })
        .map(|t| t.target_id.as_str())
        .collect()
}

fn preview(ids: &[&str]) -> String {
    format!(
        "{} unsettled, first: {:?}",
        ids.len(),
        &ids[..ids.len().min(5)]
    )
}

/// Test 1: every SRC-US-041 inventory row has exactly one current
/// disposition, every row belongs to the frozen inventory, and the chain
/// verifies. Planted: dropping one target's rows is detected.
#[test]
fn ep724_inventory_coverage() {
    let (inv, rows) = committed();
    manifest::verify_chain(&rows).expect("manifest chain verifies");
    // Rows name the inventory they were captured against: the committed one
    // or an ancestor on its logged lineage (re-freeze appends only, so their
    // targets are still present byte-equal; inventory.rs replays the log).
    let lineage = lineage(&inv);
    for r in &rows {
        assert!(
            lineage.contains(&r.inventory_digest),
            "{} names another inventory",
            r.target_id
        );
        assert!(
            inv.target.iter().any(|t| t.target_id == r.target_id),
            "{} is not inventoried",
            r.target_id
        );
    }
    let gaps = unsettled(&inv, &rows, "SRC-US-041", None);
    assert!(gaps.is_empty(), "SRC-US-041: {}", preview(&gaps));

    let victim = rows
        .iter()
        .find(|r| r.src == "SRC-US-041" && r.role == "Data")
        .map(|r| r.target_id.clone());
    if let Some(v) = victim {
        let planted: Vec<Row> = rows.iter().filter(|r| r.target_id != v).cloned().collect();
        assert_eq!(unsettled(&inv, &planted, "SRC-US-041", None), [v.as_str()]);
    }
}

/// Test 2: SRC-US-054 rows are EP 787 service metrics, covered like
/// SRC-US-041, and the EP 724 overlap selector picks none of them.
/// Planted: a 054 row relabelled as an EP 724 mirror is picked.
#[test]
fn ep787_outside_overlap() {
    let (inv, rows) = committed();
    let ep787: Vec<_> = inv
        .target
        .iter()
        .filter(|t| t.src == "SRC-US-054")
        .collect();
    assert!(!ep787.is_empty());
    assert!(
        ep787
            .iter()
            .all(|t| t.class == TargetClass::Ep787ServiceMetrics)
    );
    assert!(
        inventory::ep724_overlap(&inv.target)
            .iter()
            .all(|t| t.src != "SRC-US-054")
    );
    let gaps = unsettled(&inv, &rows, "SRC-US-054", None);
    assert!(gaps.is_empty(), "SRC-US-054: {}", preview(&gaps));

    let mut planted = inv.clone();
    let t = planted
        .target
        .iter_mut()
        .find(|t| t.src == "SRC-US-054" && t.role == Role::Data)
        .unwrap();
    t.class = TargetClass::AgTransportEp724Mirror;
    assert!(
        inventory::ep724_overlap(&planted.target)
            .iter()
            .any(|t| t.src == "SRC-US-054")
    );
}

fn partial_marked(r: &Row) -> bool {
    r.observed_coverage.as_deref().is_some_and(|c| {
        c.contains("; partial: ") && c.contains("CSXT") && c.contains("2026-10-27")
    })
}

/// Test 3: every target the inventory marks with the CSXT outage gap has
/// a captured row whose observed coverage says partial with the cause; the
/// CSX filing of the week before is not marked (control). Planted: the
/// mark stripped is detected.
#[test]
fn csxt_partial_week_recorded() {
    let (inv, rows) = committed();
    let l = latest(&rows);
    let gapped: Vec<_> = inv
        .target
        .iter()
        .filter(|t| SOURCES.contains(&t.src.as_str()) && t.known_gap.is_some())
        .collect();
    assert!(
        gapped.len() >= 3,
        "consolidated, CSX 2026-11-04 and EP 787 CSXT rows carry the gap"
    );
    for t in &gapped {
        let r = l
            .get(t.target_id.as_str())
            .unwrap_or_else(|| panic!("{} has no row", t.target_id));
        assert!(
            partial_marked(r),
            "{}: {:?}",
            t.target_id,
            r.observed_coverage
        );
    }
    let before = inv
        .target
        .iter()
        .find(|t| {
            t.src == "SRC-US-041"
                && t.expected_support.contains("folder CSX,")
                && t.expected_support.contains("2026-10-28")
        })
        .expect("the CSX filing of 2026-10-28 is inventoried");
    let r = l
        .get(before.target_id.as_str())
        .expect("the 2026-10-28 CSX filing is captured");
    assert!(
        !partial_marked(r),
        "control week is not marked: {:?}",
        r.observed_coverage
    );

    let mut planted = (*l[gapped[0].target_id.as_str()]).clone();
    planted.observed_coverage = planted
        .observed_coverage
        .map(|c| c.split("; partial: ").next().unwrap().to_string());
    assert!(!partial_marked(&planted));
}

/// Test 5: the listing, migration notice, metric definitions, final rule
/// and methodology notes of both sources are each captured or `Lost`.
#[test]
fn documentation_captured() {
    let (inv, rows) = committed();
    for src in SOURCES {
        for role in [
            Role::Documentation,
            Role::ListingEvidence,
            Role::LicenceEvidence,
        ] {
            let gaps = unsettled(&inv, &rows, src, Some(role));
            assert!(gaps.is_empty(), "{src} {role:?}: {}", preview(&gaps));
        }
    }
    assert!(
        inv.target
            .iter()
            .any(|t| t.src == "SRC-US-054" && t.endpoint.contains("govinfo.gov")),
        "FR 2026-09189 is inventoried"
    );
}

/// Test 6: at least one captured `LicenceEvidence` row with bytes for each
/// source, so BD-0026 can cite it. Planted: without them the check fails.
#[test]
fn licence_evidence_rows() {
    let (_, rows) = committed();
    let has = |rows: &[Row], src: &str| {
        latest(rows).values().any(|r| {
            r.src == src
                && r.role == "LicenceEvidence"
                && matches!(r.disposition, Disposition::Captured { .. })
                && !r.blobs.is_empty()
        })
    };
    for src in SOURCES {
        assert!(has(&rows, src), "{src} has no captured licence evidence");
    }
    let planted: Vec<Row> = rows
        .iter()
        .filter(|r| r.role != "LicenceEvidence")
        .cloned()
        .collect();
    assert!(!has(&planted, "SRC-US-041"));
}

fn consolidated_precedes(rows: &[Row]) -> Result<(), String> {
    let is_cons = |r: &Row| {
        r.target_id
            .starts_with("us041-all-class-1-railroads-ep724-consolidated")
    };
    let cons = rows
        .iter()
        .filter(|r| is_cons(r))
        .filter_map(|r| r.retrieved_at)
        .min()
        .ok_or("the consolidated workbook has no capture")?;
    match rows
        .iter()
        .filter(|r| r.src == "SRC-US-041" && r.role == "Data" && !is_cons(r))
        .filter_map(|r| r.retrieved_at.map(|at| (at, &r.target_id)))
        .min()
    {
        Some((at, id)) if at <= cons => Err(format!(
            "{id} was retrieved at {at}, before the consolidated workbook ({cons})"
        )),
        _ => Ok(()),
    }
}

/// Test 7: the consolidated workbook's first retrieval precedes every
/// per-carrier file's. Planted: a per-carrier row dated earlier fails.
#[test]
fn consolidated_first() {
    let (_, rows) = committed();
    consolidated_precedes(&rows).unwrap();
    let mut planted = rows.clone();
    let mut early = planted
        .iter()
        .find(|r| r.src == "SRC-US-041" && r.role == "Data" && r.retrieved_at.is_some())
        .unwrap()
        .clone();
    early.target_id = "us041-planted-per-carrier".to_string();
    early.retrieved_at = Some(0);
    planted.push(early);
    assert!(consolidated_precedes(&planted).is_err());
}

// ---- BD-0009.2 (frr-35w.3.2): the AgTransport Socrata mirrors ----------

const AGT: [&str; 10] = [
    "SRC-US-043",
    "SRC-US-044",
    "SRC-US-045",
    "SRC-US-046",
    "SRC-US-047",
    "SRC-US-048",
    "SRC-US-049",
    "SRC-US-050",
    "SRC-US-051",
    "SRC-US-052",
];

/// A Socrata data row is complete: captured with equal metadata and observed
/// row counts, `rowsUpdatedAt` recorded before and after, columns observed,
/// and a second copy of each blob; or `Partial`/`Lost` with its reason.
fn soda_settled(r: &Row) -> Result<(), String> {
    use frr_archive::manifest::Upstream;
    match (&r.disposition, &r.upstream) {
        (Disposition::Lost { .. } | Disposition::Partial { .. }, _) => Ok(()),
        (
            Disposition::Captured {
                pinned_cut: Some(_),
            },
            Upstream::Socrata {
                rows_updated_at_before: Some(b),
                rows_updated_at_after: Some(a),
                metadata_rows: Some(m),
                observed_rows,
            },
        ) if b == a && m == observed_rows => {
            let cols = r.schema_observed.as_ref().map_or(0, Vec::len);
            let copies = r
                .blobs
                .iter()
                .all(|b| r.second_copy.iter().any(|c| c.sha256 == b.sha256));
            // The export and its dataset metadata are both kept (the SODA3
            // path of 46c8181 also keeps the second metadata snapshot).
            let has = |media: &str| r.blobs.iter().any(|b| b.media_type.starts_with(media));
            let (csv, meta) = (has("text/csv"), has("application/json"));
            if cols > 0 && csv && meta && copies {
                Ok(())
            } else {
                Err(format!(
                    "{}: {cols} columns, csv {csv}, metadata {meta}, second copies {copies}",
                    r.target_id
                ))
            }
        }
        (d, u) => Err(format!("{}: {d:?} with {u:?}", r.target_id)),
    }
}

/// BD-0009.2 test 3: all ten datasets have a disposition with their
/// metadata recorded, and a captured licence-evidence row. Planted: a
/// short export (observed below metadata) reads as unsettled.
#[test]
fn all_ten_datasets_disposed() {
    let (inv, rows) = committed();
    let l = latest(&rows);
    for src in AGT {
        let data = inv
            .target
            .iter()
            .find(|t| t.src == src && t.role == Role::Data)
            .unwrap();
        let r = l
            .get(data.target_id.as_str())
            .unwrap_or_else(|| panic!("{src} has no data row"));
        soda_settled(r).unwrap();
        let lic = inv
            .target
            .iter()
            .find(|t| t.src == src && t.role == Role::LicenceEvidence)
            .unwrap();
        let lr = l
            .get(lic.target_id.as_str())
            .unwrap_or_else(|| panic!("{src} has no licence row"));
        assert!(matches!(lr.disposition, Disposition::Captured { .. }) && !lr.blobs.is_empty());
    }
    let mut short = (*l["us043-9z94-b4fw-data"]).clone();
    if let frr_archive::manifest::Upstream::Socrata { observed_rows, .. } = &mut short.upstream {
        *observed_rows -= 1;
    }
    assert!(soda_settled(&short).is_err());
}

/// BD-0009.2 test 4: -043…-049 are EP 724 mirrors (the overlap selector
/// picks exactly their data rows, each with a manifest row); -050…-052 are
/// archive-only.
#[test]
fn overlap_role_recorded() {
    let (inv, rows) = committed();
    let l = latest(&rows);
    let picked: Vec<&str> = inventory::ep724_overlap(&inv.target)
        .iter()
        .map(|t| t.src.as_str())
        .collect();
    assert_eq!(picked, &AGT[..7]);
    for t in inventory::ep724_overlap(&inv.target) {
        assert!(
            l.contains_key(t.target_id.as_str()),
            "{} has no manifest row",
            t.target_id
        );
    }
    for src in &AGT[7..] {
        assert!(
            inv.target
                .iter()
                .filter(|t| t.src == *src)
                .all(|t| t.class != TargetClass::AgTransportEp724Mirror)
        );
    }
}

/// BD-0009.3 test 4 (`form71_history_captured`): SRC-US-022's data target has
/// a full export (metadata count equal to the rows read, stamp unmoved, with
/// second copies) or a `Lost` row; `Partial` does not count. Planted: the
/// same row one row short is refused.
#[test]
fn form71_history_captured() {
    let (_, rows) = committed();
    let l = latest(&rows);
    let r = l
        .get("us022-vhwz-raag-data")
        .expect("SRC-US-022 has no data row");
    if !matches!(r.disposition, Disposition::Lost { .. }) {
        assert!(
            !matches!(r.disposition, Disposition::Partial { .. }),
            "{:?}",
            r.disposition
        );
        soda_settled(r).unwrap();
        let mut short = (*r).clone();
        if let frr_archive::manifest::Upstream::Socrata { observed_rows, .. } = &mut short.upstream
        {
            *observed_rows -= 1;
        }
        assert!(soda_settled(&short).is_err());
    }
}

/// BD-0009.3 test 5 (`form55_six_year_window`): the Form 55 six-year view's
/// latest row records the window it held (from January 2021 to a 2026
/// month, read from `Year` and `Report Month`), so its rolling loss can be
/// measured later; the export itself is complete.
#[test]
fn form55_six_year_window() {
    let (_, rows) = committed();
    let l = latest(&rows);
    let r = l
        .get("us028-8wvp-gjhh-data")
        .expect("SRC-US-028 has no data row");
    soda_settled(r).unwrap();
    let cov = r.observed_coverage.as_deref().expect("coverage observed");
    let (span, cols) = cov.split_once(' ').unwrap();
    assert_eq!(cols, "(Year, Report Month)");
    let (lo, hi) = span.split_once("..").unwrap();
    assert_eq!(lo, "2021-01", "{cov}");
    assert!(hi.starts_with("2026-") && hi.len() == 7, "{cov}");
}

/// BD-0009.3: SRC-NA-001 and SRC-NA-002 each have captured licence evidence.
/// Their four data-dictionary rows were reached through the endpoint's
/// redirect chain, and record each hop with no query, fragment or
/// credentials. Planted: without the redirected rows, SRC-NA-002 has no
/// licence evidence.
#[test]
fn narn_dictionaries_and_licence_captured() {
    let (_, rows) = committed();
    let licensed = |rows: &[Row], src: &str| {
        latest(rows).values().any(|r| {
            r.src == src
                && r.role == "LicenceEvidence"
                && matches!(r.disposition, Disposition::Captured { .. })
                && !r.blobs.is_empty()
                && r.second_copy.len() == r.blobs.len()
        })
    };
    for src in ["SRC-NA-001", "SRC-NA-002"] {
        assert!(
            licensed(&rows, src),
            "{src} has no captured licence evidence"
        );
    }
    let l = latest(&rows);
    for id in frr_archive::capture::REDIRECT_TARGETS {
        let r = l
            .get(id)
            .unwrap_or_else(|| panic!("{id} has no custody row"));
        assert!(
            matches!(r.disposition, Disposition::Captured { .. }),
            "{id}"
        );
        let Some(Retrieval::Redirected {
            via,
            http_status: 200,
            ..
        }) = &r.retrieval
        else {
            panic!("{id}: {:?}", r.retrieval);
        };
        assert!(!via.is_empty(), "{id}");
        for hop in via {
            assert!(!hop.contains(['?', '#', '@']), "{id}: {hop}");
        }
    }
    let planted: Vec<Row> = rows
        .iter()
        .filter(|r| !matches!(r.retrieval, Some(Retrieval::Redirected { .. })))
        .cloned()
        .collect();
    assert!(!licensed(&planted, "SRC-NA-002"));
}

// ------------------------------------------------ BD-0009 (frr-35w.3) tests 1-4

/// The 16 sources BD-0009 archives: the portal, the ten AgTransport series,
/// Form 55, the NARN lines and nodes, and Form 71 current and history.
const BD0009_SOURCES: [&str; 16] = [
    "SRC-US-042",
    "SRC-US-043",
    "SRC-US-044",
    "SRC-US-045",
    "SRC-US-046",
    "SRC-US-047",
    "SRC-US-048",
    "SRC-US-049",
    "SRC-US-050",
    "SRC-US-051",
    "SRC-US-052",
    "SRC-US-028",
    "SRC-NA-001",
    "SRC-NA-002",
    "SRC-US-021",
    "SRC-US-022",
];

const PROBE: &str = "docs/delivery/receipts/BD-0009.1/2026-11-30-open_src_1_probe.json";

/// Inventory targets of the BD-0009 sources whose latest row is not a
/// settled disposition (`Captured`, `CapturedUnpinned`, `Partial`, `Lost`),
/// including targets with no row at all.
fn undisposed<'a>(inv: &'a Inventory, rows: &[Row]) -> Vec<&'a str> {
    let l = latest(rows);
    inv.target
        .iter()
        .filter(|t| BD0009_SOURCES.contains(&t.src.as_str()))
        .filter(
            |t| match l.get(t.target_id.as_str()).map(|r| &r.disposition) {
                // A resolved placeholder counts only while every resolver holds
                // captured bytes of its own source (frr_archive::supersede).
                Some(Disposition::Superseded { by, .. }) => {
                    frr_archive::supersede::unresolved(inv, &l, t, by).is_some()
                }
                Some(d) => !settled(d),
                None => true,
            },
        )
        .map(|t| t.target_id.as_str())
        .collect()
}

/// BD-0009 test 1 (`every_target_disposed`): every inventory target of the
/// 16 sources has one current disposition; a provisional placeholder's is a
/// `Superseded` row whose resolvers hold captured bytes. Planted: dropping
/// one target's rows makes it missing, and dropping a resolver's rows
/// un-resolves the placeholder it supersedes.
#[test]
fn every_target_disposed() {
    let (inv, rows) = committed();
    let resolver_dropped: Vec<Row> = rows
        .iter()
        .filter(|r| r.target_id != "na002-nodes-layer-data")
        .cloned()
        .collect();
    let un = undisposed(&inv, &resolver_dropped);
    assert!(
        un.contains(&"na002-nodes-data") && un.contains(&"na002-nodes-layer-data"),
        "a placeholder whose resolver has no captured row must be reported: {un:?}"
    );
    let planted: Vec<Row> = rows
        .iter()
        .filter(|r| r.target_id != "us043-9z94-b4fw-data")
        .cloned()
        .collect();
    let base = undisposed(&inv, &rows);
    let with_plant = undisposed(&inv, &planted);
    assert!(!base.contains(&"us043-9z94-b4fw-data"));
    assert!(
        with_plant.contains(&"us043-9z94-b4fw-data") && with_plant.len() == base.len() + 1,
        "a dropped target must be reported"
    );
    assert!(
        base.is_empty(),
        "{} BD-0009 targets without a disposition: {}",
        base.len(),
        preview(&base)
    );
}

/// The first portal export (a SRC-US-042 `Data` row) must follow the
/// OPEN-SRC-1 probe: the probe receipt's date and the start of its probe
/// window are no later than the export, and every evidence capture the probe
/// cites has a manifest row retrieved before it.
fn probe_precedes(probe: &serde_json::Value, rows: &[Row]) -> Result<(), String> {
    let first = rows
        .iter()
        .filter(|r| {
            r.src == "SRC-US-042" && r.role == "Data" && r.disposition != Disposition::Planned
        })
        .filter_map(|r| r.retrieved_at)
        .min()
        .ok_or("no SRC-US-042 Data row")?;
    let day = |ms: i64| frr_archive::time::format_utc(ms)[..10].to_string();
    let date = probe["date"].as_str().ok_or("probe receipt has no date")?;
    if date > day(first).as_str() {
        return Err(format!(
            "probe receipt dated {date}, after the first export ({})",
            day(first)
        ));
    }
    let window = probe["probed_at"]
        .as_str()
        .ok_or("probe receipt has no probed_at")?;
    let start = window.split("..").next().unwrap_or("");
    let start = match start.strip_suffix('Z') {
        Some(s) if s.len() == 16 => format!("{s}:00Z"),
        _ => start.to_string(),
    };
    let start =
        frr_archive::time::parse_utc(&start).ok_or(format!("probed_at {window:?} has no start"))?;
    if start > first {
        return Err(format!("probe started after the first export: {window}"));
    }
    let evidence = probe["evidence"]
        .as_array()
        .ok_or("probe receipt cites no evidence")?;
    if evidence.is_empty() {
        return Err("probe receipt cites no evidence".into());
    }
    for e in evidence {
        let (id, sha) = (
            e["target_id"].as_str().unwrap_or(""),
            e["sha256"].as_str().unwrap_or(""),
        );
        let ok = rows.iter().any(|r| {
            r.target_id == id
                && r.blobs.iter().any(|b| b.sha256 == sha)
                && r.retrieved_at.is_some_and(|t| t < first)
        });
        if !ok {
            return Err(format!(
                "probe evidence {id} ({sha}) has no row retrieved before the first export"
            ));
        }
    }
    Ok(())
}

/// BD-0009 test 2 (`probe_before_portal`). Planted: the probe's evidence
/// rows re-stamped after the first export, and a receipt dated the next day.
#[test]
fn probe_before_portal() {
    let (_, rows) = committed();
    let probe: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root().join(PROBE)).expect("read the probe receipt"),
    )
    .unwrap();
    probe_precedes(&probe, &rows).unwrap();
    let late: Vec<Row> = rows
        .iter()
        .cloned()
        .map(|mut r| {
            if r.src == "SRC-US-042" && r.role != "Data" {
                r.retrieved_at = r.retrieved_at.map(|t| t + 86_400_000);
            }
            r
        })
        .collect();
    assert!(probe_precedes(&probe, &late).is_err());
    let mut next_day = probe.clone();
    next_day["date"] = "2026-12-01".into();
    assert!(probe_precedes(&next_day, &rows).is_err());
}

/// Sources whose disposed manifest rows the EP 724 overlap selector picks.
fn overlap_sources(inv: &Inventory, rows: &[Row]) -> Vec<String> {
    let l = latest(rows);
    let mut out: Vec<String> = inventory::ep724_overlap(&inv.target)
        .iter()
        .filter(|t| {
            l.get(t.target_id.as_str())
                .is_some_and(|r| settled(&r.disposition))
        })
        .map(|t| t.src.clone())
        .collect();
    out.dedup();
    out
}

/// BD-0009 test 3 (`overlap_denominator_selector`): over the manifest joined
/// to the inventory classes, the selector picks SRC-US-043…049 and never
/// -050, -051 or -052. Planted: SRC-US-050 reclassified as an EP 724 mirror
/// is picked.
#[test]
fn overlap_denominator_selector() {
    let (inv, rows) = committed();
    assert_eq!(overlap_sources(&inv, &rows), &AGT[..7]);
    let mut planted = inv.clone();
    for t in planted.target.iter_mut().filter(|t| t.src == "SRC-US-050") {
        t.class = TargetClass::AgTransportEp724Mirror;
    }
    assert!(
        overlap_sources(&planted, &rows)
            .iter()
            .any(|s| s == "SRC-US-050")
    );
}

/// BD-0009 test 4 (`licence_evidence_per_source`): each of the 16 sources has
/// a captured `LicenceEvidence` row with blobs and a second copy of each.
/// Planted: without SRC-US-050's licence rows, it has none.
#[test]
fn licence_evidence_per_source() {
    let (_, rows) = committed();
    let has = |rows: &[Row], src: &str| {
        latest(rows).values().any(|r| {
            r.src == src
                && r.role == "LicenceEvidence"
                && matches!(r.disposition, Disposition::Captured { .. })
                && !r.blobs.is_empty()
                && r.second_copy.len() == r.blobs.len()
        })
    };
    let missing: Vec<&str> = BD0009_SOURCES
        .iter()
        .copied()
        .filter(|s| !has(&rows, s))
        .collect();
    assert!(
        missing.is_empty(),
        "no captured licence evidence: {missing:?}"
    );
    let planted: Vec<Row> = rows
        .iter()
        .filter(|r| !(r.src == "SRC-US-050" && r.role == "LicenceEvidence"))
        .cloned()
        .collect();
    assert!(!has(&planted, "SRC-US-050"));
}
