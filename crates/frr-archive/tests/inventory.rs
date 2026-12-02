//! BD-0007.1 tests 1–7 against the committed inventory, plus the rebuild of
//! that inventory from the committed listing capture and the CLI exits.
//!
//! Scratch files live under `CARGO_TARGET_TMPDIR`; nothing in the source tree
//! is written and nothing is deleted.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use frr_archive::appj::{self, TargetClass};
use frr_archive::inventory::{self, Inventory, InventoryError, Role, Target};
use frr_archive::listing::{self, ListingCapture};
use frr_archive::{catalog, sha256_hex};

const LISTING: &str = "archive/listings/stb-rail-service-data/2026-11-30T030431Z.html";
const INVENTORY: &str = "registries/archive/week0_inventory.toml";
const LOG: &str = "registries/archive/week0_reenumeration.jsonl";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> Inventory {
    let text = fs::read_to_string(root().join(INVENTORY)).expect("read the committed inventory");
    inventory::parse(&text).expect("the committed inventory parses")
}

fn find<'a>(inv: &'a Inventory, endpoint_part: &str) -> &'a Target {
    let hits: Vec<&Target> = inv
        .target
        .iter()
        .filter(|t| t.endpoint.contains(endpoint_part))
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "expected one row for {endpoint_part}, got {}",
        hits.len()
    );
    hits[0]
}

/// The committed copy of a listing capture, found by its sha256 among the
/// listings kept beside the first one.
fn committed_listing(sha: &str) -> PathBuf {
    let dir = root().join(LISTING).parent().unwrap().to_path_buf();
    let hits: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "html"))
        .filter(|p| sha256_hex(&fs::read(p).unwrap()) == sha)
        .collect();
    assert_eq!(hits.len(), 1, "one committed listing with sha256 {sha}");
    hits.into_iter().next().unwrap()
}

/// The last log entry that read a listing (the first freeze or a weekly
/// re-enumeration).
fn latest_listing_entry() -> serde_json::Value {
    let log = fs::read_to_string(root().join(LOG)).unwrap();
    log.lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|e| e.get("listing_sha256").is_some())
        .last()
        .expect("a logged listing")
}

fn rules(inv: &Inventory) -> BTreeSet<&'static str> {
    let v = inventory::validate(inv);
    for x in &v {
        eprintln!("violation: {x}");
    }
    v.into_iter().map(|x| x.rule).collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0007-1-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// Test 1: every row has all fields, a BD-0025 `AccessMode`, and an App. J
/// endpoint; planted rows that break each rule are caught.
#[test]
fn inventory_schema_valid() {
    let inv = committed();
    eprintln!(
        "rows: {}, digest {}",
        inv.target.len(),
        inv.inventory.digest
    );
    assert!(
        rules(&inv).is_empty(),
        "the committed inventory must be valid"
    );

    let mut off_app_j = inv.clone();
    off_app_j.target[0].endpoint = "https://example.org/not-registered.xlsx".to_string();
    assert!(rules(&off_app_j).contains("endpoint_app_j"));

    let mut no_capture = inv.clone();
    let listed = no_capture
        .target
        .iter_mut()
        .find(|t| t.endpoint.contains("/files/rsir/"))
        .unwrap();
    listed.listing_evidence = "trust me".to_string();
    assert!(rules(&no_capture).contains("listing_capture"));

    let mut bad_dataset = inv.clone();
    let soda = bad_dataset
        .target
        .iter_mut()
        .find(|t| t.target_id == "us043-9z94-b4fw-data")
        .unwrap();
    soda.method = inventory::AccessMode::Soda {
        dataset: "zzzz-zzzz".to_string(),
    };
    assert!(rules(&bad_dataset).contains("dataset_app_j"));

    let mut empty_title = inv.clone();
    empty_title.target[3].expected_title = " ".to_string();
    assert!(rules(&empty_title).contains("field_present"));

    // An AccessMode outside BD-0025's names does not even parse.
    let text = fs::read_to_string(root().join(INVENTORY)).unwrap();
    let bad = text.replacen("kind = \"HttpFile\"", "kind = \"Ftp\"", 1);
    assert!(matches!(
        inventory::parse(&bad),
        Err(InventoryError::Parse(_))
    ));
}

/// Test 2: a re-freeze that reuses an existing `target_id` is refused, and a
/// duplicated ID inside one inventory is a violation.
#[test]
fn target_id_unique_never_reused() {
    let inv = committed();
    let mut reuse = inv.target[10].clone();
    reuse.endpoint = "https://www.stb.gov/wp-content/uploads/files/rsir/CSX/new.xlsx".to_string();
    let err = inventory::refreeze(&inv, vec![reuse.clone()], "2026-12-07T00:00:00Z").unwrap_err();
    eprintln!("{err}");
    assert_eq!(err, InventoryError::TargetIdReused(reuse.target_id.clone()));

    let mut dup = inv.clone();
    dup.target.push(reuse);
    dup.inventory.digest = inventory::digest(&dup.target);
    assert!(rules(&dup).contains("target_id_unique"));
}

/// Test 3: the digest is reproducible, independent of row order in the
/// source file, and changes when any field changes.
#[test]
fn freeze_digest_reproducible() {
    let inv = committed();
    let d1 = inventory::digest(&inv.target);
    let d2 = inventory::digest(&inv.target);
    assert_eq!(d1, d2);
    assert_eq!(d1, inv.inventory.digest);

    // Reverse the rows in the TOML itself, re-parse, re-digest.
    let mut reversed = inv.clone();
    reversed.target.reverse();
    let reversed_text = toml::to_string(&reversed).unwrap();
    let reparsed = inventory::parse(&reversed_text).unwrap();
    assert_ne!(
        reparsed.target[0].target_id, inv.target[0].target_id,
        "rows really were reordered"
    );
    assert_eq!(inventory::digest(&reparsed.target), d1);

    // Mutant: one edited field moves the digest.
    let mut edited = inv.clone();
    edited.target[5].expected_support.push('!');
    assert_ne!(inventory::digest(&edited.target), d1);
    assert!(rules(&edited).contains("digest"));
}

/// Test 4: a re-enumeration appends one row, records `supersedes`, and keeps
/// every old row byte-equal; a re-freeze that edits or drops a row fails.
#[test]
fn refreeze_appends_only() {
    let old = committed();
    let original = find(&old, "rsir/CSX/CSX%20Data%202026-11-04.xlsx").clone();
    let mut restated = original.clone();
    restated.endpoint =
        "https://www.stb.gov/wp-content/uploads/files/rsir/CSX/CSX%20Data%202026-11-04%20Restated.xlsx".to_string();
    restated.target_id = listing::target_id("SRC-US-041", &restated.endpoint);
    restated.revision_of = Some(original.target_id.clone());
    restated.known_gap = None;

    let new = inventory::refreeze(&old, vec![restated], "2026-12-07T00:00:00Z").unwrap();
    assert_eq!(
        new.inventory.supersedes.as_deref(),
        Some(old.inventory.digest.as_str())
    );
    assert_ne!(new.inventory.digest, old.inventory.digest);
    assert_eq!(new.target.len(), old.target.len() + 1);
    inventory::check_appends_only(&old, &new).unwrap();
    assert!(
        rules(&new).is_empty(),
        "the appended restatement row is valid"
    );

    let mut edited = new.clone();
    let row = edited
        .target
        .iter_mut()
        .find(|t| t.target_id == original.target_id)
        .unwrap();
    row.expected_title = "rewritten".to_string();
    assert_eq!(
        inventory::check_appends_only(&old, &edited),
        Err(InventoryError::NotAppendOnly(original.target_id.clone()))
    );

    let mut dropped = new.clone();
    dropped.target.retain(|t| t.target_id != original.target_id);
    assert!(matches!(
        inventory::check_appends_only(&old, &dropped),
        Err(InventoryError::NotAppendOnly(_))
    ));

    let mut unlinked = new.clone();
    unlinked.inventory.supersedes = None;
    assert!(matches!(
        inventory::check_appends_only(&old, &unlinked),
        Err(InventoryError::WrongSupersedes { .. })
    ));
}

/// Test 5: the EP 724 overlap selector returns exactly the SRC-US-043 … 049
/// data rows; a mislabelled class is caught by validation.
#[test]
fn overlap_class_selector() {
    let inv = committed();
    let picked: BTreeSet<&str> = inventory::ep724_overlap(&inv.target)
        .iter()
        .map(|t| t.src.as_str())
        .collect();
    eprintln!("overlap selector: {picked:?}");
    let want: BTreeSet<&str> = [
        "SRC-US-043",
        "SRC-US-044",
        "SRC-US-045",
        "SRC-US-046",
        "SRC-US-047",
        "SRC-US-048",
        "SRC-US-049",
    ]
    .into_iter()
    .collect();
    assert_eq!(picked, want);
    assert_eq!(inventory::ep724_overlap(&inv.target).len(), 7);

    let mut mislabelled = inv.clone();
    let row = mislabelled
        .target
        .iter_mut()
        .find(|t| t.src == "SRC-US-050" && t.role == Role::Data)
        .unwrap();
    row.class = TargetClass::AgTransportEp724Mirror;
    mislabelled.inventory.digest = inventory::digest(&mislabelled.target);
    assert!(rules(&mislabelled).contains("class_matches_src"));
}

/// Test 6: the week-ending-2026-10-30 rows for SRC-US-041 and SRC-US-054
/// carry `known_gap`; the week before does not (control).
#[test]
fn csxt_known_gap_present() {
    let inv = committed();
    for part in [
        "rsir/CSX/CSX%20Data%202026-11-04.xlsx",
        "All%20Class%201%20Railroads/",
        "STB-1145-CSXT.csv",
        "STB-1145-ALL-CARRIERS.csv",
        "STB-1251-ALL-CARRIERS.csv",
    ] {
        // The consolidated workbook is re-issued weekly ("through <date>"),
        // and a re-enumeration keeps the earlier issue as an unlisted row.
        // Every issue through a date on or after the gap week spans that
        // week, so every such row carries the gap.
        let rows: Vec<&Target> = if part == "All%20Class%201%20Railroads/" {
            let all: Vec<&Target> = inv
                .target
                .iter()
                .filter(|t| t.endpoint.contains(part))
                .collect();
            assert!(!all.is_empty(), "no row for {part}");
            for t in &all {
                let through = t
                    .endpoint
                    .split("through%20")
                    .nth(1)
                    .and_then(|s| s.get(..10))
                    .unwrap_or_else(|| panic!("{} names no through-date", t.endpoint));
                assert!(through >= "2026-10-30", "{}: {through}", t.endpoint);
            }
            all
        } else {
            vec![find(&inv, part)]
        };
        for t in rows {
            let gap = t
                .known_gap
                .as_deref()
                .unwrap_or_else(|| panic!("{part} has no known_gap"));
            eprintln!("{part}: {} {} {gap}", t.target_id, t.src);
            assert!(
                gap.contains("2026-10-30") && gap.contains("2026-10-27"),
                "{part}: {gap}"
            );
        }
    }
    assert_eq!(find(&inv, "STB-1145-CSXT.csv").src, "SRC-US-054");
    assert_eq!(
        find(&inv, "rsir/CSX/CSX%20Data%202026-11-04.xlsx").src,
        "SRC-US-041"
    );
    assert!(
        find(&inv, "rsir/CSX/CSX%20Data%202026-10-28.xlsx")
            .known_gap
            .is_none()
    );
    assert!(find(&inv, "STB-1145-BNSF.csv").known_gap.is_none());
}

/// Test 7: every SRC has a `LicenceEvidence` row; removing one source's is a
/// violation.
#[test]
fn licence_evidence_rows_present() {
    let inv = committed();
    for s in appj::SOURCES {
        assert!(
            inv.target
                .iter()
                .any(|t| t.src == s.src && t.role == Role::LicenceEvidence),
            "{} has no LicenceEvidence row",
            s.src
        );
    }
    let mut stripped = inv.clone();
    stripped
        .target
        .retain(|t| !(t.src == "SRC-US-043" && t.role == Role::LicenceEvidence));
    stripped.inventory.digest = inventory::digest(&stripped.target);
    assert!(rules(&stripped).contains("licence_evidence"));
}

/// The committed inventory is exactly what the committed listing capture
/// enumerates to (built from the publisher inventory, not typed by hand),
/// plus rows appended by re-freeze only: the listing rows reproduce the
/// first freeze's digest, and the committed inventory keeps every one of
/// them byte-equal. Appended rows (BD-0009.1's portal series) cite the
/// OPEN-SRC-1 probe, never the listing. Weekly re-enumerations (BD-0011)
/// replay from the committed copy of each later listing.
#[test]
fn inventory_rebuilds_from_committed_listing() {
    let bytes = fs::read(root().join(LISTING)).expect("read the listing capture");
    let sha = sha256_hex(&bytes);
    assert_eq!(
        sha,
        "331ded561d7e0b2e6ae590116d71c152d98577a18f183db78f1937a6f048516f"
    );
    let inv = committed();
    let log = fs::read_to_string(root().join(LOG)).unwrap();
    let first: serde_json::Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    let capture = ListingCapture {
        url: appj::STB_RAIL_SERVICE_DATA.to_string(),
        retrieved_at: first["listing_retrieved_at"].as_str().unwrap().to_string(),
        sha256: sha.clone(),
    };
    let en = listing::enumerate(&String::from_utf8_lossy(&bytes), &capture);
    eprintln!(
        "anchors {} unique {} rows {} excluded {:?}",
        en.anchors,
        en.unique_files,
        en.targets.len(),
        en.excluded
    );
    assert_eq!(
        en.unique_files,
        en.targets.len() + en.excluded.len(),
        "every listed file is a row or an exclusion"
    );
    let mut rows = catalog::static_targets(&capture.evidence());
    rows.extend(en.targets);
    let base = inventory::freeze(rows, first["frozen_at"].as_str().unwrap(), None);
    assert_eq!(first["listing_sha256"], sha.as_str());
    assert_eq!(first["new_digest"], base.inventory.digest.as_str());
    assert_eq!(first["unique_listed_files"], en.unique_files);
    // Replay every logged append from its committed rows file: each must
    // re-freeze to its logged digest, and the last must be the committed
    // inventory byte for byte.
    #[derive(serde::Deserialize)]
    struct Rows {
        target: Vec<Target>,
    }
    let mut cur = base;
    for line in log.lines().skip(1) {
        let e: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(e["supersedes"], cur.inventory.digest.as_str());
        if e.get("kind").is_none() {
            // A weekly re-enumeration (`inventory build --base`), replayed
            // from the committed copy of the listing it read: the same
            // additions, the same unlisted rows, the same digest.
            let lsha = e["listing_sha256"]
                .as_str()
                .expect("a re-enumeration names its listing");
            assert_eq!(e["listing_url"], appj::STB_RAIL_SERVICE_DATA);
            let lbytes = fs::read(committed_listing(lsha)).unwrap();
            let cap = ListingCapture {
                url: appj::STB_RAIL_SERVICE_DATA.to_string(),
                retrieved_at: e["listing_retrieved_at"].as_str().unwrap().to_string(),
                sha256: lsha.to_string(),
            };
            let en = listing::enumerate(&String::from_utf8_lossy(&lbytes), &cap);
            assert_eq!(e["unique_listed_files"], en.unique_files);
            assert_eq!(
                en.unique_files,
                en.targets.len() + en.excluded.len(),
                "every listed file is a row or an exclusion"
            );
            let mut rows = catalog::static_targets(&cap.evidence());
            rows.extend(en.targets);
            let listed: BTreeSet<&str> = rows.iter().map(|t| t.endpoint.as_str()).collect();
            let unlisted: Vec<&str> = cur
                .target
                .iter()
                .filter(|o| {
                    o.listing_evidence.contains("#sha256:") && !listed.contains(o.endpoint.as_str())
                })
                .map(|o| o.target_id.as_str())
                .collect();
            assert_eq!(e["rows_unlisted"], serde_json::json!(unlisted));
            let additions =
                inventory::reenumeration_additions(&cur, rows).expect("re-enumeration additions");
            assert_eq!(e["rows_added"], additions.len());
            let next = inventory::refreeze(&cur, additions, e["frozen_at"].as_str().unwrap())
                .expect("logged re-enumeration re-freezes");
            inventory::check_appends_only(&cur, &next).expect("appends only");
            assert_eq!(e["new_digest"], next.inventory.digest.as_str());
            cur = next;
            continue;
        }
        assert_eq!(
            e["kind"], "append",
            "an entry after the first freeze is an append or a re-enumeration"
        );
        let file = e["rows_file"].as_str().unwrap();
        let rows: Rows = toml::from_str(&fs::read_to_string(root().join(file)).unwrap()).unwrap();
        let ids: Vec<&str> = rows.target.iter().map(|t| t.target_id.as_str()).collect();
        assert_eq!(e["rows_added"], serde_json::json!(ids));
        if file.ends_with("portal_rows_2026-11-30.toml") {
            for t in &rows.target {
                assert_eq!(
                    t.src, "SRC-US-042",
                    "{} was appended outside the portal source",
                    t.target_id
                );
                assert!(
                    t.listing_evidence.contains("BD-0009.1"),
                    "{} does not cite the probe",
                    t.target_id
                );
            }
        }
        let next = inventory::refreeze(&cur, rows.target, e["frozen_at"].as_str().unwrap())
            .expect("logged append re-freezes");
        inventory::check_appends_only(&cur, &next).expect("appends only");
        assert_eq!(e["new_digest"], next.inventory.digest.as_str());
        cur = next;
    }
    assert_eq!(
        cur.inventory.digest, inv.inventory.digest,
        "the log replays to the committed inventory"
    );
    assert_eq!(inventory::to_toml(&cur), inventory::to_toml(&inv));
}

fn tool(args: &[&str]) -> std::process::Output {
    let out = Command::new(env!("CARGO_BIN_EXE_frr-archive"))
        .args(args)
        .output()
        .expect("spawn frr-archive");
    eprintln!(
        "[frr-archive {args:?}] status={:?}\nstdout: {}\nstderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// CLI exits: verify passes on the committed inventory, reports an integrity
/// failure (8) on a tampered copy, refuses garbage (3), and usage is 2.
#[test]
fn cli_verify_exit_codes() {
    let path = root().join(INVENTORY);
    assert_eq!(
        tool(&["inventory", "verify", path.to_str().unwrap()])
            .status
            .code(),
        Some(0)
    );

    let dir = scratch("verify");
    let text = fs::read_to_string(&path).unwrap();
    let tampered = dir.join("tampered.toml");
    fs::write(
        &tampered,
        text.replacen(
            "NARN Lines data dictionary",
            "NARN Lines data dictionary (edited)",
            1,
        ),
    )
    .unwrap();
    assert_eq!(
        tool(&["inventory", "verify", tampered.to_str().unwrap()])
            .status
            .code(),
        Some(8)
    );

    let garbage = dir.join("garbage.toml");
    fs::write(&garbage, "[inventory]\nschema = 1\n").unwrap();
    assert_eq!(
        tool(&["inventory", "verify", garbage.to_str().unwrap()])
            .status
            .code(),
        Some(3)
    );

    assert_eq!(tool(&[]).status.code(), Some(2));
    assert_eq!(
        tool(&["inventory", "build", "--listing"]).status.code(),
        Some(2)
    );
}

/// CLI re-enumeration over the latest logged listing appends nothing, keeps
/// the digest, logs zero added rows, and reports the same unlisted rows as
/// the logged entry that read that listing.
#[test]
fn cli_reenumeration_same_listing_adds_nothing() {
    let dir = scratch("reenum");
    let out = dir.join("inv.toml");
    let log = dir.join("log.jsonl");
    let base = root().join(INVENTORY);
    let latest = latest_listing_entry();
    let listing_path = committed_listing(latest["listing_sha256"].as_str().unwrap());
    let o = tool(&[
        "inventory",
        "build",
        "--listing",
        listing_path.to_str().unwrap(),
        "--retrieved-at",
        latest["listing_retrieved_at"].as_str().unwrap(),
        "--frozen-at",
        "2027-01-31T00:00:00Z",
        "--out",
        out.to_str().unwrap(),
        "--log",
        log.to_str().unwrap(),
        "--base",
        base.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(0));
    let entry: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(entry["rows_added"], 0);
    let logged_unlisted = latest
        .get("rows_unlisted")
        .cloned()
        .unwrap_or(serde_json::json!([]));
    assert_eq!(entry["rows_unlisted"], logged_unlisted);
    let old = committed();
    let new = inventory::parse(&fs::read_to_string(&out).unwrap()).unwrap();
    inventory::check_appends_only(&old, &new).unwrap();
    assert_eq!(new.inventory.digest, old.inventory.digest);
}

/// In-place corrections create a new obligation without rewriting history.
/// Re-reading that revision is idempotent, while a later reversion to the
/// original title is another revision rather than an old row being reused.
#[test]
fn reenumeration_revisions_preserve_history() {
    let old = committed();
    let original = find(&old, "rsir/CSX/CSX%20Data%202026-11-04.xlsx").clone();
    let mut observed = original.clone();
    observed.expected_title.push_str(" (restated)");
    observed.listing_evidence.push_str("; later listing");
    let additions = inventory::reenumeration_additions(&old, vec![observed.clone()]).unwrap();
    assert_eq!(additions.len(), 1, "the revised title is an obligation");
    let revision = additions[0].clone();
    assert_ne!(revision.target_id, original.target_id);
    assert_eq!(revision.revision_of.as_ref(), Some(&original.target_id));
    let new = inventory::refreeze(&old, additions, "2026-12-07T00:00:00Z").unwrap();
    inventory::check_appends_only(&old, &new).unwrap();
    assert!(rules(&new).is_empty());

    observed.listing_evidence.push_str("; next day's listing");
    assert!(
        inventory::reenumeration_additions(&new, vec![observed.clone()])
            .unwrap()
            .is_empty(),
        "a changed custody timestamp alone must not invent a revision"
    );

    let reverted = inventory::reenumeration_additions(&new, vec![original.clone()]).unwrap();
    assert_eq!(reverted.len(), 1);
    assert_eq!(reverted[0].revision_of.as_ref(), Some(&revision.target_id));
    assert_ne!(reverted[0].target_id, original.target_id);
    assert_ne!(reverted[0].target_id, revision.target_id);
    let reverted = inventory::refreeze(&new, reverted, "2026-12-08T00:00:00Z").unwrap();
    inventory::check_appends_only(&new, &reverted).unwrap();
    assert!(rules(&reverted).is_empty());

    // Publisher correction notes matter even when the anchor title is unchanged.
    observed.publisher_note = Some("corrected values at the existing URL".to_string());
    let notes = inventory::reenumeration_additions(&new, vec![observed]).unwrap();
    assert_eq!(notes.len(), 1, "in-place corrections must not disappear");
    eprintln!(
        "checked title revisions, custody-only re-enumeration, reversions and correction notes"
    );
}

#[test]
fn revision_lineage_rejects_unrelated_duplicates_and_cycles() {
    let old = committed();
    let original = find(&old, "rsir/CSX/CSX%20Data%202026-11-04.xlsx").clone();
    let mut revision = original.clone();
    revision.target_id.push_str("-revision");
    revision.expected_title.push_str(" (revised)");
    let unrelated = inventory::refreeze(&old, vec![revision.clone()], "later").unwrap();
    assert!(rules(&unrelated).contains("target_unique"));
    assert!(matches!(
        inventory::reenumeration_additions(&unrelated, vec![original.clone()]),
        Err(InventoryError::AmbiguousRevision(_))
    ));

    revision.revision_of = Some(original.target_id.clone());
    let good = inventory::refreeze(&old, vec![revision.clone()], "later").unwrap();
    assert!(rules(&good).is_empty());

    let mut sibling = revision.clone();
    sibling.target_id.push_str("-sibling");
    let forked = inventory::refreeze(&good, vec![sibling], "later still").unwrap();
    assert!(rules(&forked).contains("target_unique"));

    let mut cycle = good.clone();
    cycle
        .target
        .iter_mut()
        .find(|t| t.target_id == original.target_id)
        .unwrap()
        .revision_of = Some(revision.target_id.clone());
    cycle.inventory.digest = inventory::digest(&cycle.target);
    assert!(rules(&cycle).contains("revision_of"));

    let mut wrong_source = good;
    let other = wrong_source
        .target
        .iter()
        .find(|t| t.src != original.src && t.role == original.role)
        .unwrap()
        .target_id
        .clone();
    wrong_source
        .target
        .iter_mut()
        .find(|t| t.target_id == revision.target_id)
        .unwrap()
        .revision_of = Some(other);
    wrong_source.inventory.digest = inventory::digest(&wrong_source.target);
    assert!(rules(&wrong_source).contains("revision_of"));
    eprintln!("checked unlinked duplicates, branched revisions, cycles and cross-source lineage");
}

/// Exercise the actual publisher HTML -> inventory -> re-freeze CLI path.
#[test]
fn cli_reenumeration_retains_revised_targets() {
    let dir = scratch("revised-listing");
    let old = committed();
    let original = find(&old, "rsir/CSX/CSX%20Data%202026-11-04.xlsx");
    let mut html = fs::read_to_string(root().join(LISTING)).unwrap();
    let start = html
        .find(&original.endpoint)
        .expect("fixture contains the file link");
    let end = start + html[start..].find("</a>").unwrap();
    html.insert_str(end, " (restated)");
    let listing_path = dir.join("revised.html");
    fs::write(&listing_path, html).unwrap();
    let output = dir.join("revised.toml");
    let log = dir.join("revised.jsonl");
    let base = root().join(INVENTORY);
    let run = |base: &Path, output: &Path| {
        tool(&[
            "inventory",
            "build",
            "--listing",
            listing_path.to_str().unwrap(),
            "--retrieved-at",
            "2026-12-07T00:00:00Z",
            "--frozen-at",
            "2026-12-07T00:00:00Z",
            "--out",
            output.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
            "--base",
            base.to_str().unwrap(),
        ])
    };
    let first = run(&base, &output);
    assert_eq!(first.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(report["rows_revised_title"], 1);
    assert_eq!(report["rows_added"], 1);
    let new = inventory::parse(&fs::read_to_string(&output).unwrap()).unwrap();
    inventory::check_appends_only(&old, &new).unwrap();
    let revision = new
        .target
        .iter()
        .find(|t| t.revision_of.as_ref() == Some(&original.target_id))
        .expect("the revised obligation is retained");
    assert_eq!(
        revision.expected_title,
        format!("{} (restated)", original.expected_title)
    );

    let again = dir.join("again.toml");
    let second = run(&output, &again);
    assert_eq!(second.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(report["rows_added"], 0);
    assert_eq!(report["rows_revised_title"], 0);

    let mut tampered = new;
    tampered.target[0]
        .expected_title
        .push_str(" unrecorded edit");
    let bad_base = dir.join("tampered.toml");
    fs::write(&bad_base, inventory::to_toml(&tampered)).unwrap();
    let refused_output = dir.join("refused.toml");
    assert_eq!(run(&bad_base, &refused_output).status.code(), Some(8));
    assert!(
        !refused_output.exists(),
        "re-freezing cannot bless a corrupt base"
    );
}

fn assert_invalid_base_refused(old: &Inventory, rule: &str) {
    let error = inventory::refreeze(old, Vec::new(), "2026-12-07T00:00:00Z")
        .expect_err("an invalid base must not be re-sealed");
    eprintln!("refreeze rejected {rule}: {error}");
    assert!(matches!(&error, InventoryError::InvalidBase(violations)
        if violations.iter().any(|v| v.rule == rule)));

    // This is the former laundering path: recompute a valid successor over
    // the invalid base's rows while still citing its claimed old digest.
    let resealed = inventory::freeze(
        old.target.clone(),
        "2026-12-07T00:00:00Z",
        Some(old.inventory.digest.clone()),
    );
    assert!(rules(&resealed).is_empty());
    let error = inventory::check_appends_only(old, &resealed)
        .expect_err("append-only equality cannot legitimize an invalid ancestor");
    eprintln!("lineage rejected {rule}: {error}");
    assert!(matches!(&error, InventoryError::InvalidBase(violations)
        if violations.iter().any(|v| v.rule == rule)));
}

#[test]
fn refreeze_rejects_tampered_base_digest() {
    let mut tampered = committed();
    tampered.target[0]
        .expected_title
        .push_str(" (unrecorded edit)");
    assert_ne!(
        inventory::digest(&tampered.target),
        tampered.inventory.digest
    );
    assert_invalid_base_refused(&tampered, "digest");
}

#[test]
fn refreeze_rejects_invalid_base_schema() {
    let mut unsupported = committed();
    unsupported.inventory.schema = "frr-week0-inventory/unsupported".to_string();
    assert_eq!(
        inventory::digest(&unsupported.target),
        unsupported.inventory.digest
    );
    assert_invalid_base_refused(&unsupported, "schema");
}

fn assert_cli_invalid_base_preserves_files(inv: &Inventory, rule: &str, exit: i32) {
    let dir = scratch(&format!("invalid-base-{rule}"));
    let base = dir.join("base.toml");
    let out = dir.join("out.toml");
    let log = dir.join("log.jsonl");
    let original_base = inventory::to_toml(inv);
    fs::write(&base, &original_base).unwrap();
    let listing_path = root().join(LISTING);

    // Check both newly requested output files and already existing ones.
    for existing in [false, true] {
        if existing {
            fs::write(&out, "previous inventory bytes\n").unwrap();
            fs::write(&log, "previous log bytes\n").unwrap();
        }
        let result = tool(&[
            "inventory",
            "build",
            "--listing",
            listing_path.to_str().unwrap(),
            "--retrieved-at",
            "2026-11-30T03:04:31Z",
            "--frozen-at",
            "2026-12-07T00:00:00Z",
            "--out",
            out.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
            "--base",
            base.to_str().unwrap(),
        ]);
        assert_eq!(result.status.code(), Some(exit), "invalid base: {rule}");
        assert!(result.stdout.is_empty(), "no successful re-freeze report");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains("base inventory"), "{stderr}");
        assert!(stderr.contains(&format!("[{rule}]")), "{stderr}");
        assert_eq!(fs::read_to_string(&base).unwrap(), original_base);
        if existing {
            assert_eq!(
                fs::read_to_string(&out).unwrap(),
                "previous inventory bytes\n"
            );
            assert_eq!(fs::read_to_string(&log).unwrap(), "previous log bytes\n");
        } else {
            assert!(
                !out.exists(),
                "a refused re-freeze must not create an inventory"
            );
            assert!(!log.exists(), "a refused re-freeze must not create a log");
        }
    }
}

#[test]
fn cli_reenumeration_rejects_tampered_base_before_writing() {
    let mut tampered = committed();
    tampered.target[0]
        .expected_title
        .push_str(" (unrecorded edit)");
    assert_cli_invalid_base_preserves_files(&tampered, "digest", 8);
}

#[test]
fn cli_reenumeration_rejects_invalid_base_schema_before_writing() {
    let mut unsupported = committed();
    unsupported.inventory.schema = "frr-week0-inventory/unsupported".to_string();
    assert_cli_invalid_base_preserves_files(&unsupported, "schema", 3);
}

/// `inventory append` (BD-0009.1's portal rows): new rows re-freeze under a
/// new digest that supersedes the base, old rows byte-equal; a reused ID or
/// an off-App-J endpoint is refused (exit 3) and nothing is written.
#[test]
fn cli_append_refreezes_new_rows_only() {
    let dir = scratch("append");
    let base = committed();
    let row = |id: &str, endpoint: &str| {
        format!(
            "[[target]]\ntarget_id = \"{id}\"\nsrc = \"SRC-US-042\"\nclass = \"StbOpenDataPortal\"\nrole = \"Data\"\nexpected_title = \"EP 724 Rail Service Data\"\nendpoint = \"{endpoint}\"\nexpected_support = \"portal series\"\nlisting_evidence = \"us042-portal-catalog\"\n\n[target.method]\nkind = \"Portal\"\n"
        )
    };
    let base_path = root().join(INVENTORY);
    let (rows, out, log) = (
        dir.join("rows.toml"),
        dir.join("out.toml"),
        dir.join("log.jsonl"),
    );
    let run = |rows_text: &str| {
        fs::write(&rows, rows_text).unwrap();
        tool(&[
            "inventory",
            "append",
            base_path.to_str().unwrap(),
            "--rows",
            rows.to_str().unwrap(),
            "--frozen-at",
            "2026-11-30T06:00:00Z",
            "--out",
            out.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
        ])
    };
    let ok = run(&row(
        "us042-test-series",
        "https://opendata.stb.gov/api/explore/v2.1/catalog/datasets/x",
    ));
    assert_eq!(ok.status.code(), Some(0));
    let new = inventory::parse(&fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(new.target.len(), base.target.len() + 1);
    assert_eq!(
        new.inventory.supersedes.as_deref(),
        Some(base.inventory.digest.as_str())
    );
    inventory::check_appends_only(&base, &new).unwrap();
    assert!(inventory::validate(&new).is_empty());
    let logged = fs::read_to_string(&log).unwrap();
    assert_eq!(logged.lines().count(), 1, "one lineage entry per append");
    let entry: serde_json::Value = serde_json::from_str(logged.trim_end()).unwrap();
    assert_eq!(entry["kind"], "append");
    assert_eq!(entry["new_digest"], new.inventory.digest.as_str());
    assert_eq!(entry["supersedes"], base.inventory.digest.as_str());
    assert_eq!(
        entry["rows_added"],
        serde_json::json!(["us042-test-series"])
    );
    assert_eq!(entry["rows_file"], rows.to_str().unwrap());

    let written = fs::read(&out).unwrap();
    let reused = run(&row(
        &base.target[0].target_id,
        "https://opendata.stb.gov/api/x",
    ));
    assert_eq!(reused.status.code(), Some(3));
    let off = run(&row("us042-off", "https://example.org/data"));
    assert_eq!(off.status.code(), Some(3));
    assert_eq!(
        fs::read(&out).unwrap(),
        written,
        "a refused append writes nothing"
    );
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        logged,
        "nor logs anything"
    );
}
