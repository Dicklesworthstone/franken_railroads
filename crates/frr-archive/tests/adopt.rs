//! BD-0007.4: adoption of raw captures taken outside the snapshot tool
//! (tests 1–4), plus parent BD-0007 test 10 `adoption_preserves_bytes`.
//! Scratch under `CARGO_TARGET_TMPDIR`; nothing is deleted.

use std::fs;
use std::path::{Path, PathBuf};

use frr_archive::adopt::{AdoptOptions, AdoptReport, adopt};
use frr_archive::appj::TargetClass;
use frr_archive::capture::{EXIT_INTEGRITY, EXIT_OK, EXIT_REFUSED, EXIT_USAGE};
use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::{self, Disposition, Retrieval, Row, Upstream};
use frr_archive::{sha256_hex, store};

const ORIGIN: &str = "day-one capture before the snapshot tool (fixture)";
const T0: &str = "2026-11-30T03:04:31Z";

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0007-4-{name}-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

#[cfg(unix)]
fn independent_second_root(primary: &Path, name: &str) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let primary_device = fs::metadata(primary).unwrap().dev();
    let configured = std::env::var_os("FRR_TEST_SECOND_COPY_ROOT");
    let candidates: Vec<PathBuf> = match configured {
        Some(path) => vec![PathBuf::from(path)],
        None => vec![PathBuf::from("/dev/shm"), std::env::temp_dir()],
    };
    for parent in candidates {
        if let Ok(metadata) = fs::metadata(&parent)
            && metadata.is_dir()
            && metadata.dev() != primary_device
        {
            let secondary =
                parent.join(format!("bd0007-adopt-second-{name}-{}", std::process::id()));
            fs::create_dir_all(&secondary).unwrap();
            return secondary;
        }
    }
    panic!(
        "tests require an independent filesystem; set FRR_TEST_SECOND_COPY_ROOT to a different device"
    );
}

#[cfg(not(unix))]
fn independent_second_root(_primary: &Path, _name: &str) -> PathBuf {
    panic!("independent archive device verification requires a supported Unix platform");
}

fn target(id: &str, endpoint: &str) -> Target {
    Target {
        target_id: id.to_string(),
        src: "SRC-US-041".to_string(),
        class: TargetClass::Ep724Workbook,
        role: Role::Data,
        expected_title: format!("{id} title"),
        endpoint: endpoint.to_string(),
        method: AccessMode::HttpFile,
        expected_support: format!("{id} support"),
        listing_evidence: "fixture".to_string(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

fn inv() -> Inventory {
    inventory::freeze(
        vec![
            target("a", "https://www.stb.gov/a.xlsx"),
            target("b", "https://www.stb.gov/b.csv"),
            target(
                "listing",
                "https://www.stb.gov/reports-data/rail-service-data/",
            ),
        ],
        "2026-11-30T03:04:31Z",
        None,
    )
}

struct Fx {
    opt: AdoptOptions,
    files: Vec<(&'static str, Vec<u8>)>,
}

/// A raw dir with three day-one files (one an HTML page with its response
/// head) and a log naming all of them with their sha256.
fn fixture(name: &str) -> Fx {
    let dir = scratch(name);
    let raw = dir.join("raw");
    fs::create_dir_all(raw.join("listings")).unwrap();
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("a.xlsx", b"PK\x03\x04 not really a workbook".to_vec()),
        ("b.csv", b"Week Ending,Value\n11/21/2026,1\n".to_vec()),
        ("listings/page.html", b"<html><a href=\"/a.xlsx\">a</a></html>".to_vec()),
        (
            "listings/page.headers",
            b"HTTP/2 200 \r\ndate: Mon, 30 Nov 2026 03:04:31 GMT\r\nlast-modified: Wed, 25 Nov 2026 10:00:00 GMT\r\netag: \"e1\"\r\n\r\n".to_vec(),
        ),
    ];
    for (p, b) in &files {
        fs::write(raw.join(p), b).unwrap();
    }
    let sha = |p: &str| sha256_hex(&files.iter().find(|(q, _)| *q == p).unwrap().1);
    let log = [
        format!(
            r#"{{"url":"https://www.stb.gov/a.xlsx","retrieved_at":"{T0}","files":[{{"path":"a.xlsx","sha256":"{}"}}],"http_status":200,"title":"11-21-26.xlsx"}}"#,
            sha("a.xlsx")
        ),
        format!(
            r#"{{"url":"https://www.stb.gov/b.csv","retrieved_at":"2026-11-30T03:05:00Z","files":[{{"path":"b.csv","sha256":"{}"}}]}}"#,
            sha("b.csv")
        ),
        format!(
            r#"{{"url":"https://www.stb.gov/reports-data/rail-service-data/","retrieved_at":"{T0}","files":[{{"path":"listings/page.html","sha256":"{}"}},{{"path":"listings/page.headers"}}],"note":"fixture"}}"#,
            sha("listings/page.html")
        ),
    ];
    fs::write(dir.join("log.jsonl"), log.join("\n") + "\n").unwrap();
    Fx {
        opt: AdoptOptions {
            raw_dir: raw,
            log: dir.join("log.jsonl"),
            origin: ORIGIN.to_string(),
            out: dir.join("archive"),
            second_copy: independent_second_root(&dir, name),
            second_copy_label: "second".to_string(),
            manifest: dir.join("archive/week0_manifest.jsonl"),
        },
        files,
    }
}

fn run(opt: &AdoptOptions) -> AdoptReport {
    let r = adopt(
        &inv(),
        opt,
        frr_archive::time::parse_utc("2026-12-01T00:00:00Z").unwrap(),
    );
    eprintln!("report: {}", serde_json::to_string(&r).unwrap());
    r
}

fn rows(opt: &AdoptOptions) -> Vec<Row> {
    manifest::read_rows(&opt.manifest).unwrap()
}

/// Test 1 (and parent test 10): original sha256 and `retrieved_at`,
/// `Archive{origin}`, the response head kept as a blob, the second copy
/// re-hashes, the chain verifies; the adoption time is only in the report.
#[test]
fn adopt_preserves_hash_and_time() {
    let fx = fixture("preserve");
    let r = run(&fx.opt);
    assert_eq!((r.exit, r.rows_written, r.unmapped.len()), (EXIT_OK, 3, 0));
    assert_eq!(r.adopted_at, "2026-12-01T00:00:00.000Z");
    let all = rows(&fx.opt);
    manifest::verify_chain(&all).unwrap();
    let by = |id: &str| all.iter().find(|x| x.target_id == id).unwrap();
    let a = by("a");
    assert_eq!(a.retrieved_at, frr_archive::time::parse_utc(T0));
    assert_eq!(
        a.retrieval,
        Some(Retrieval::Archive {
            origin: ORIGIN.to_string()
        })
    );
    assert_eq!(a.blobs[0].sha256, sha256_hex(&fx.files[0].1));
    assert_eq!(a.listed_title.as_deref(), Some("11-21-26.xlsx"));
    assert_eq!(a.disposition, Disposition::Captured { pinned_cut: None });
    let page = by("listing");
    assert_eq!(page.blobs.len(), 2);
    assert_eq!(page.blobs[1].media_type, "message/http");
    assert_eq!(
        page.upstream,
        Upstream::Http {
            last_modified: Some("Wed, 25 Nov 2026 10:00:00 GMT".into()),
            etag: Some("\"e1\"".into())
        }
    );
    for row in &all {
        for b in &row.blobs {
            assert!(store::rehash(&fx.opt.out, &b.sha256).unwrap());
            assert!(store::rehash(&fx.opt.second_copy, &b.sha256).unwrap());
            // No byte rewritten: the stored blob equals the raw file.
            let raw = fx
                .files
                .iter()
                .find(|(_, bytes)| sha256_hex(bytes) == b.sha256)
                .unwrap();
            assert_eq!(
                fs::read(store::blob_path(&fx.opt.out, &b.sha256)).unwrap(),
                raw.1
            );
        }
        assert!(
            row.second_copy
                .iter()
                .all(|c| c.location.starts_with("second:store/open/raw/"))
        );
    }
    assert_eq!(
        by("b").observed_coverage.as_deref(),
        Some("2026-11-21..2026-11-21 (Week Ending)")
    );
}

/// Test 2: bytes that differ from the logged sha256 are refused (exit 8),
/// recorded, and get no row; the other files are still adopted.
#[test]
fn adopt_hash_mismatch_refused() {
    let fx = fixture("mismatch");
    fs::write(
        fx.opt.raw_dir.join("a.xlsx"),
        b"PK\x03\x04 bytes changed after the log",
    )
    .unwrap();
    let r = run(&fx.opt);
    assert_eq!(r.exit, EXIT_INTEGRITY);
    assert_eq!(r.hash_mismatches.len(), 1);
    assert_eq!(r.hash_mismatches[0].target_id, "a");
    assert!(r.hash_mismatches[0].reason.contains("the capture log says"));
    let ids: Vec<String> = rows(&fx.opt).into_iter().map(|x| x.target_id).collect();
    assert_eq!(ids, ["b", "listing"]);
}

/// Test 3: a log row for a URL outside the inventory and a file no row names
/// are both listed unmapped; neither gets a row.
#[test]
fn adopt_unmapped_recorded() {
    let fx = fixture("unmapped");
    fs::write(fx.opt.raw_dir.join("stray.pdf"), b"%PDF stray").unwrap();
    fs::write(fx.opt.raw_dir.join("other.xlsx"), b"other").unwrap();
    let mut log = fs::read_to_string(&fx.opt.log).unwrap();
    log.push_str(r#"{"url":"https://www.stb.gov/not-inventoried.xlsx","retrieved_at":"2026-11-30T03:06:00Z","files":[{"path":"other.xlsx"}]}"#);
    log.push('\n');
    fs::write(&fx.opt.log, log).unwrap();
    let r = run(&fx.opt);
    assert_eq!((r.exit, r.rows_written), (EXIT_OK, 3));
    let mut unmapped: Vec<(Vec<String>, Option<String>)> = r
        .unmapped
        .iter()
        .map(|u| (u.paths.clone(), u.url.clone()))
        .collect();
    unmapped.sort();
    assert_eq!(
        unmapped,
        vec![
            (
                vec!["other.xlsx".to_string()],
                Some("https://www.stb.gov/not-inventoried.xlsx".to_string())
            ),
            (vec!["stray.pdf".to_string()], None),
        ]
    );
    assert_eq!(r.files_seen, 6);
    assert!(rows(&fx.opt).iter().all(
        |x| x.target_id != "stray" && x.endpoint != "https://www.stb.gov/not-inventoried.xlsx"
    ));
}

/// Test 4: a second run appends nothing.
#[test]
fn adopt_idempotent() {
    let fx = fixture("idempotent");
    assert_eq!(run(&fx.opt).rows_written, 3);
    let before = fs::read(&fx.opt.manifest).unwrap();
    let r = run(&fx.opt);
    assert_eq!(
        (r.exit, r.rows_written, r.already_adopted.len()),
        (EXIT_OK, 0, 3)
    );
    assert_eq!(
        fs::read(&fx.opt.manifest).unwrap(),
        before,
        "the manifest is byte-identical"
    );
}

/// The second copy must be an independent root; an empty origin is refused.
#[test]
fn adopt_refuses_bad_roots_and_origin() {
    let mut fx = fixture("roots");
    fx.opt.second_copy = fx.opt.out.join("nested");
    assert_eq!(run(&fx.opt).exit, EXIT_USAGE);
    let mut fx = fixture("origin");
    fx.opt.origin = " ".to_string();
    assert_eq!(run(&fx.opt).exit, EXIT_USAGE);
    assert!(!fx.opt.manifest.exists());
}

/// One URL that several targets share (the STB page is both the listing
/// and the licence evidence): without `target_ids` the row is refused and
/// nothing is written; naming a target with another endpoint is refused;
/// naming both writes one row per target sharing the blobs.
#[test]
fn adopt_shared_endpoint_needs_target_ids() {
    let page = "https://www.stb.gov/reports-data/rail-service-data/";
    let shared = inventory::freeze(
        vec![
            target("listing", page),
            target("licence", page),
            target("a", "https://www.stb.gov/a.xlsx"),
        ],
        "2026-11-30T03:04:31Z",
        None,
    );
    let fx = fixture("shared");
    let now = frr_archive::time::parse_utc("2026-12-01T00:00:00Z").unwrap();
    let log_line = |ids: &str| {
        let html = sha256_hex(&fx.files[2].1);
        format!(
            r#"{{"url":"{page}","retrieved_at":"{T0}","files":[{{"path":"listings/page.html","sha256":"{html}"}},{{"path":"listings/page.headers"}}]{ids}}}"#
        )
    };
    fs::write(&fx.opt.log, log_line("") + "\n").unwrap();
    let r = adopt(&shared, &fx.opt, now);
    assert_eq!(
        (r.exit, r.rows_written),
        (frr_archive::capture::EXIT_REFUSED, 0)
    );
    assert!(
        r.refused[0].reason.contains("several targets"),
        "{:?}",
        r.refused
    );
    assert!(!fx.opt.manifest.exists() || rows(&fx.opt).is_empty());

    fs::write(
        &fx.opt.log,
        log_line(r#","target_ids":["listing","a"]"#) + "\n",
    )
    .unwrap();
    let r = adopt(&shared, &fx.opt, now);
    assert_eq!(
        (r.exit, r.rows_written),
        (frr_archive::capture::EXIT_REFUSED, 0)
    );

    fs::write(
        &fx.opt.log,
        log_line(r#","target_ids":["listing","licence"]"#) + "\n",
    )
    .unwrap();
    let r = adopt(&shared, &fx.opt, now);
    assert_eq!((r.exit, r.rows_written), (EXIT_OK, 2));
    let all = rows(&fx.opt);
    let mut ids: Vec<&str> = all.iter().map(|x| x.target_id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["licence", "listing"]);
    assert_eq!(all[0].blobs, all[1].blobs);
    assert_eq!(
        adopt(&shared, &fx.opt, now).rows_written,
        0,
        "idempotent per target"
    );
}

fn replace_first_file_path(opt: &AdoptOptions, path: &str) {
    let mut log: Vec<serde_json::Value> = fs::read_to_string(&opt.log)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    log[0]["files"][0]["path"] = serde_json::Value::String(path.to_string());
    let text = log
        .iter()
        .map(serde_json::Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&opt.log, text + "\n").unwrap();
}

fn assert_first_file_refused(fx: &Fx, report: &AdoptReport) {
    assert_eq!((report.exit, report.rows_written), (EXIT_REFUSED, 2));
    assert_eq!(report.refused.len(), 1, "{:?}", report.refused);
    assert_eq!(report.refused[0].target_id, "a");
    assert!(
        report.refused[0].reason.contains("raw capture path"),
        "{:?}",
        report.refused
    );
    let ids: Vec<_> = rows(&fx.opt).into_iter().map(|row| row.target_id).collect();
    assert_eq!(ids, ["b", "listing"], "valid rows remain adoptable");
    let rejected_hash = sha256_hex(&fx.files[0].1);
    assert!(!store::blob_path(&fx.opt.out, &rejected_hash).exists());
    assert!(!store::blob_path(&fx.opt.second_copy, &rejected_hash).exists());
}

/// A valid logged hash does not authorize reading outside the selected raw
/// directory. Parent components are rejected even if they return inside it.
#[test]
fn adopt_refuses_absolute_and_parent_file_paths() {
    eprintln!(
        "checking absolute paths and parent traversal cannot adopt bytes from outside the raw directory"
    );
    for case in [
        "absolute",
        "parent",
        "nested-parent",
        "reentry",
        "inside-parent",
    ] {
        let fx = fixture(&format!("confine-{case}"));
        let outside = fx.opt.raw_dir.parent().unwrap().join("outside.xlsx");
        fs::write(&outside, &fx.files[0].1).unwrap();
        let absolute = outside.canonicalize().unwrap();
        let path = match case {
            "absolute" => absolute.to_str().unwrap(),
            "parent" => "../outside.xlsx",
            "nested-parent" => "listings/../../outside.xlsx",
            "reentry" => "../raw/a.xlsx",
            "inside-parent" => "listings/../a.xlsx",
            _ => unreachable!(),
        };
        replace_first_file_path(&fx.opt, path);
        assert_first_file_refused(&fx, &run(&fx.opt));
    }
}

/// Empty paths and directory paths cannot stand in for captured file bytes.
#[test]
fn adopt_refuses_non_file_paths() {
    eprintln!(
        "checking empty and directory paths are refused while regular nested files remain adoptable"
    );
    for (name, path) in [("empty", ""), ("root", "."), ("directory", "listings")] {
        let fx = fixture(&format!("confine-{name}"));
        replace_first_file_path(&fx.opt, path);
        assert_first_file_refused(&fx, &run(&fx.opt));
    }
}

/// Reject links at every path component, including dangling links and cycles.
/// No outside or aliased file receives a blob or manifest row.
#[cfg(unix)]
#[test]
fn adopt_refuses_file_and_directory_symlinks() {
    use std::os::unix::fs::symlink;

    eprintln!(
        "checking file links, directory links, internal aliases, dangling links and directory cycles"
    );
    for case in ["file", "directory", "internal", "dangling", "cycle"] {
        let fx = fixture(&format!("confine-link-{case}"));
        let outside = fx.opt.raw_dir.parent().unwrap().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("a.xlsx"), &fx.files[0].1).unwrap();
        let path = match case {
            "file" => {
                symlink("../outside/a.xlsx", fx.opt.raw_dir.join("linked.xlsx")).unwrap();
                "linked.xlsx"
            }
            "directory" => {
                symlink("../outside", fx.opt.raw_dir.join("linked")).unwrap();
                "linked/a.xlsx"
            }
            "internal" => {
                symlink("a.xlsx", fx.opt.raw_dir.join("linked.xlsx")).unwrap();
                "linked.xlsx"
            }
            "dangling" => {
                symlink(
                    "../outside/missing.xlsx",
                    fx.opt.raw_dir.join("linked.xlsx"),
                )
                .unwrap();
                "linked.xlsx"
            }
            "cycle" => {
                symlink(".", fx.opt.raw_dir.join("cycle")).unwrap();
                "cycle/a.xlsx"
            }
            _ => unreachable!(),
        };
        replace_first_file_path(&fx.opt, path);
        let report = run(&fx.opt);
        assert_first_file_refused(&fx, &report);
        assert!(report.refused[0].reason.contains("symbolic link"));
    }
}

/// An unreferenced link remains visible as one unmapped entry; discovery does
/// not enumerate the outside tree or prevent ordinary files from being adopted.
#[cfg(unix)]
#[test]
fn adopt_discovery_does_not_follow_unreferenced_directory_links() {
    use std::os::unix::fs::symlink;

    eprintln!("checking discovery reports an unreferenced link without traversing its target");
    let fx = fixture("confine-unreferenced-link");
    let outside = fx.opt.raw_dir.parent().unwrap().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("foreign.csv"), b"outside the raw directory").unwrap();
    symlink("../outside", fx.opt.raw_dir.join("linked")).unwrap();

    let report = run(&fx.opt);
    assert_eq!(
        (report.exit, report.rows_written, report.files_seen),
        (EXIT_OK, 3, 5)
    );
    assert_eq!(report.unmapped.len(), 1);
    assert_eq!(report.unmapped[0].paths, ["linked"]);
    assert_eq!(report.unmapped[0].url, None);
    assert!(report.refused.is_empty());
}
