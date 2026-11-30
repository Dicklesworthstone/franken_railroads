//! BD-0007.2: parent BD-0007 tests 2–9 and 11–13, and this bead's 14–20.
//!
//! Captures go over real HTTP to a loopback fixture server started by each
//! test (no fetcher is mocked); the server logs every request line and
//! User-Agent. Archive roots live under `CARGO_TARGET_TMPDIR`; nothing is
//! deleted.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use frr_archive::appj::TargetClass;
use frr_archive::capture::{
    self, EXIT_CONFLICT, EXIT_INTEGRITY, EXIT_OK, EXIT_REFUSED, EXIT_USAGE, Options, Report,
};
use frr_archive::fetch::{CLIENT, Http};
use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::Upstream;
use frr_archive::manifest::{self, AcquisitionDisposition, Disposition, Retrieval, Row};
use frr_archive::{sha256_hex, store};

// ------------------------------------------------------------ fixture server

type Handler = dyn Fn(&str) -> (u16, Vec<u8>) + Send + Sync;

/// Fixture-only handler status: answer 200 but close the connection 64
/// bytes short of the declared Content-Length (an interrupted export).
const TRUNCATED: u16 = 299;

struct Server {
    base: String,
    log: Arc<Mutex<Vec<(String, String)>>>,
}

impl Server {
    fn start(handler: impl Fn(&str) -> (u16, Vec<u8>) + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Vec::new()));
        let (log2, handler): (_, Arc<Handler>) = (log.clone(), Arc::new(handler));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (log, handler) = (log2.clone(), handler.clone());
                std::thread::spawn(move || serve(stream, &log, &*handler));
            }
        });
        Self { base, log }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn requests(&self) -> Vec<(String, String)> {
        self.log.lock().unwrap().clone()
    }
}

fn serve(stream: TcpStream, log: &Mutex<Vec<(String, String)>>, handler: &Handler) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let target = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_string();
    let mut ua = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("user-agent:") {
            ua = line[line.len() - v.len()..].trim().to_string();
        }
    }
    log.lock().unwrap().push((target.clone(), ua));
    let (status, body) = handler(&target);
    // A 3xx handler answer is the Location header's value, with no body.
    let (location, body) = if (300..400).contains(&status) {
        (
            format!("Location: {}\r\n", String::from_utf8_lossy(&body)),
            Vec::new(),
        )
    } else {
        (String::new(), body)
    };
    let (status, declared) = if status == TRUNCATED {
        (200, body.len() + 64)
    } else {
        (status, body.len())
    };
    let mut stream = stream;
    let head = format!(
        "HTTP/1.1 {status} X\r\nContent-Length: {declared}\r\nContent-Type: application/octet-stream\r\nLast-Modified: Wed, 25 Nov 2026 10:00:00 GMT\r\n{location}Connection: close\r\n\r\n"
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
    let mut sink = [0u8; 16];
    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
    let _ = stream.read(&mut sink);
}

// ------------------------------------------------------------ helpers

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0007-2-{name}-{}", std::process::id()));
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
            let secondary = parent.join(format!(
                "bd0007-capture-second-{name}-{}",
                std::process::id()
            ));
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

fn target(id: &str, endpoint: &str, method: AccessMode) -> Target {
    Target {
        target_id: id.to_string(),
        src: "SRC-US-041".to_string(),
        class: TargetClass::Ep724Workbook,
        role: Role::Data,
        expected_title: format!("{id}.xlsx"),
        endpoint: endpoint.to_string(),
        method,
        expected_support: format!("EP 724 weekly report {id}"),
        listing_evidence: "fixture listing#sha256:00".to_string(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

fn inv(targets: Vec<Target>) -> Inventory {
    inventory::freeze(targets, "2026-11-30T00:00:00Z", None)
}

struct Roots {
    dir: PathBuf,
    opt: Options,
}

fn roots(name: &str) -> Roots {
    let dir = scratch(name);
    let opt = Options {
        out: dir.join("primary"),
        second_copy: Some(independent_second_root(&dir, name)),
        second_copy_label: "second".to_string(),
        order: None,
        max_consecutive_failures: 0,
        manifest: dir.join("primary/week0_manifest.jsonl"),
        inbox: dir.join("inbox"),
        dry_run: false,
        targets: None,
        url: None,
        listed_titles: Default::default(),
        lost_after_ms: frr_archive::time::parse_utc("2027-01-01T00:00:00Z").unwrap(),
        recapture: false,
        delay: Duration::ZERO,
    };
    Roots { dir, opt }
}

fn clock(start: i64) -> impl Fn() -> i64 {
    let t = AtomicI64::new(start);
    move || t.fetch_add(1000, Ordering::SeqCst)
}

fn go(i: &Inventory, opt: &Options) -> Report {
    let r = capture::run(
        i,
        opt,
        &Http::new(Duration::from_secs(20)),
        &clock(1_796_000_000_000),
    );
    eprintln!("report: {}", serde_json::to_string(&r).unwrap());
    r
}

fn rows(opt: &Options) -> Vec<Row> {
    manifest::read_rows(&opt.manifest).unwrap()
}

fn bytes_1024() -> Vec<u8> {
    (0..1024u32).map(|i| (i * 7 % 251) as u8).collect()
}

// ------------------------------------------------------------ tests

/// Parent test 2: a 7-row inventory dry-runs to exactly 7 `Planned` rows; an
/// inventory with a duplicated `target_id` is refused (exit 3), no row.
#[test]
fn dry_run_one_row_per_file() {
    let r = roots("dry");
    let mut opt = r.opt;
    opt.dry_run = true;
    let seven: Vec<Target> = (1..=7)
        .map(|n| {
            target(
                &format!("t{n}"),
                &format!("http://127.0.0.1:9/{n}.xlsx"),
                AccessMode::HttpFile,
            )
        })
        .collect();
    let rep = go(&inv(seven.clone()), &opt);
    assert_eq!((rep.exit, rep.planned), (EXIT_OK, 7));
    let written = rows(&opt);
    assert_eq!(written.len(), 7);
    assert!(
        written
            .iter()
            .all(|w| w.disposition == Disposition::Planned && w.blobs.is_empty())
    );
    assert_eq!(rep.http_requests, 0, "a dry run fetches nothing");
    manifest::verify_chain(&written).unwrap();

    let mut dup = seven;
    dup.push(target(
        "t3",
        "http://127.0.0.1:9/other.xlsx",
        AccessMode::HttpFile,
    ));
    let mut opt2 = roots("dry-dup").opt;
    opt2.dry_run = true;
    let rep = go(&inv(dup), &opt2);
    assert_eq!(rep.exit, EXIT_REFUSED);
    assert!(rows(&opt2).is_empty());
}

/// Parent tests 3 and 9: a 1,024-byte file is stored under its sha256 with
/// the listed title; the second copy re-hashes; the request carried the
/// generic client string and nothing else identifying.
#[test]
fn capture_writes_sha256_and_listed_title() {
    let body = bytes_1024();
    let expect = sha256_hex(&body);
    let b2 = body.clone();
    let srv = Server::start(move |p| {
        if p == "/f.xlsx" {
            (200, b2.clone())
        } else {
            (404, Vec::new())
        }
    });
    let r = roots("capture");
    let mut opt = r.opt;
    let url = srv.url("/f.xlsx");
    opt.listed_titles
        .insert(url.clone(), "11-04-26.xlsx".to_string());
    let rep = go(&inv(vec![target("f", &url, AccessMode::HttpFile)]), &opt);
    assert_eq!((rep.exit, rep.captured), (EXIT_OK, 1));
    let row = &rows(&opt)[0];
    assert_eq!(row.blobs[0].sha256, expect);
    assert_eq!(row.blobs[0].bytes, 1024);
    assert_eq!(row.listed_title.as_deref(), Some("11-04-26.xlsx"));
    assert_eq!(row.second_copy[0].sha256, expect);
    assert_eq!(
        row.second_copy[0].location,
        format!("second:store/open/raw/{expect}"),
        "no host path"
    );
    assert!(store::rehash(&opt.out, &expect).unwrap());
    assert!(store::rehash(opt.second_copy.as_ref().unwrap(), &expect).unwrap());
    assert_eq!(
        row.retrieval,
        Some(Retrieval::Automated {
            client: CLIENT.to_string(),
            http_status: 200
        })
    );
    assert!(matches!(
        &row.upstream,
        manifest::Upstream::Http {
            last_modified: Some(_),
            ..
        }
    ));
    manifest::verify_chain(&rows(&opt)).unwrap();
}

#[test]
fn generic_client_string() {
    let srv = Server::start(|_| (200, b"x".to_vec()));
    let r = roots("ua");
    go(
        &inv(vec![target("u", &srv.url("/u.pdf"), AccessMode::HttpFile)]),
        &r.opt,
    );
    let reqs = srv.requests();
    assert_eq!(reqs.len(), 1);
    let ua = &reqs[0].1;
    eprintln!("User-Agent seen by the server: {ua:?}");
    assert_eq!(ua, CLIENT);
    assert!(!ua.starts_with("Mozilla/"));
    assert!(
        !ua.contains('@') && !ua.contains("http") && !ua.contains('('),
        "no contact or browser detail: {ua}"
    );
}

/// Parent test 4: a 403 is tried once with the generic client, the target
/// awaits `ManualAcquisition` (request note left), and a later attested drop
/// ingests as `Retrieval::Manual`.
#[test]
fn http_403_converts_to_manual() {
    let srv = Server::start(|_| (403, b"forbidden".to_vec()));
    let r = roots("403");
    let t = target("blocked", &srv.url("/blocked.xlsx"), AccessMode::HttpFile);
    let i = inv(vec![t.clone()]);
    let rep = go(&i, &r.opt);
    assert_eq!(rep.exit, EXIT_OK);
    assert_eq!(rep.awaiting_manual.len(), 1);
    assert!(
        rows(&r.opt).is_empty(),
        "no row while the target awaits a manual drop"
    );
    let reqs = srv.requests();
    assert_eq!(
        reqs.len(),
        1,
        "exactly one attempt, no retry with another client"
    );
    assert_eq!(reqs[0].1, CLIENT);
    assert!(
        r.opt
            .inbox
            .join("SRC-US-041/REQUEST-blocked.json")
            .is_file()
    );

    let drop = capture::drop_dir(&r.opt.inbox, &t);
    fs::create_dir_all(&drop).unwrap();
    fs::write(drop.join("blocked.xlsx"), b"bytes a human downloaded").unwrap();
    fs::write(
        drop.join("attestation.json"),
        r#"{"operator_role":"archive operator","attestation":"downloaded in a browser from the listed URL","retrieved_at":"2026-11-30T12:00:00Z"}"#,
    )
    .unwrap();
    let rep = go(&i, &r.opt);
    assert_eq!((rep.exit, rep.captured), (EXIT_OK, 1));
    let row = &rows(&r.opt)[0];
    assert!(
        matches!(&row.retrieval, Some(Retrieval::Manual { operator_role, .. }) if operator_role == "archive operator")
    );
    assert_eq!(
        row.retrieved_at,
        frr_archive::time::parse_utc("2026-11-30T12:00:00Z")
    );
    assert_eq!(
        srv.requests().len(),
        1,
        "the drop is ingested without fetching"
    );
}

/// Parent test 5: an unreachable target past the cutoff gets a complete
/// `Lost` row; a `Lost` row without `last_attempt` fails validation.
#[test]
fn lost_row_complete() {
    let dead = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap()
    };
    let r = roots("lost");
    let mut opt = r.opt;
    opt.lost_after_ms = 0;
    let rep = go(
        &inv(vec![target(
            "gone",
            &format!("http://{dead}/gone.xlsx"),
            AccessMode::HttpFile,
        )]),
        &opt,
    );
    assert_eq!(rep.lost, 1);
    let row = &rows(&opt)[0];
    let Disposition::Lost {
        expected_title,
        reason,
        last_attempt,
        expected_support,
    } = &row.disposition
    else {
        panic!("not Lost: {:?}", row.disposition)
    };
    eprintln!("Lost reason: {reason}");
    assert!(
        !expected_title.is_empty()
            && !reason.is_empty()
            && !expected_support.is_empty()
            && *last_attempt > 0
    );
    manifest::verify_chain(&rows(&opt)).unwrap();

    let mut bad = row.clone();
    if let Disposition::Lost { last_attempt, .. } = &mut bad.disposition {
        *last_attempt = 0;
    }
    assert!(manifest::validate_row(&bad).is_err());

    // Before the cutoff the same failure is only an attempt, never a row.
    let r2 = roots("lost-before");
    let rep = go(
        &inv(vec![target(
            "gone",
            &format!("http://{dead}/gone.xlsx"),
            AccessMode::HttpFile,
        )]),
        &r2.opt,
    );
    assert_eq!((rep.lost, rep.failed_attempts.len()), (0, 1));
    assert_eq!(
        rep.exit,
        capture::EXIT_ENV,
        "every request failed: environment"
    );
}

/// Parent tests 6 and 7: a re-listed file with new bytes is a second row with
/// `revision_of`, the first row and blob untouched; identical bytes fetched
/// twice keep one blob and two rows with distinct `retrieved_at`.
#[test]
fn revision_is_separate_acquisition() {
    let bytes = Arc::new(Mutex::new(b"version one".to_vec()));
    let b2 = bytes.clone();
    let srv = Server::start(move |_| (200, b2.lock().unwrap().clone()));
    let r = roots("revision");
    let mut opt = r.opt;
    let i = inv(vec![target("w", &srv.url("/w.xlsx"), AccessMode::HttpFile)]);
    go(&i, &opt);
    let first = rows(&opt)[0].clone();
    *bytes.lock().unwrap() = b"version two, restated".to_vec();
    let rep = go(&i, &opt);
    assert_eq!(rep.already_captured, 1, "no recapture without --recapture");
    opt.recapture = true;
    let rep = go(&i, &opt);
    assert_eq!(rep.revisions, 1);
    let all = rows(&opt);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0], first, "the first row is unchanged");
    assert_eq!(
        all[1].revision_of.as_deref(),
        Some(manifest::row_hash(&first).as_str())
    );
    assert!(
        store::rehash(&opt.out, &first.blobs[0].sha256).unwrap(),
        "the first blob is kept"
    );
}

#[test]
fn identical_bytes_two_retrievals() {
    let srv = Server::start(|_| (200, b"same bytes".to_vec()));
    let r = roots("identical");
    let mut opt = r.opt;
    opt.recapture = true;
    let i = inv(vec![target("s", &srv.url("/s.xlsx"), AccessMode::HttpFile)]);
    let a = go(&i, &opt);
    let b = capture::run(
        &i,
        &opt,
        &Http::new(Duration::from_secs(20)),
        &clock(1_796_500_000_000),
    );
    assert_eq!(
        (a.blobs_written, b.blobs_written, b.blobs_deduplicated),
        (1, 0, 1)
    );
    let all = rows(&opt);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].blobs, all[1].blobs);
    assert_ne!(all[0].retrieved_at, all[1].retrieved_at);
    assert!(all[1].revision_of.is_none());
}

/// Parent test 8: editing a row breaks the chain at the next row; editing a
/// row's `prev` breaks it at that row.
#[test]
fn hash_chain_detects_edit() {
    let srv = Server::start(|p| (200, p.as_bytes().to_vec()));
    let r = roots("chain");
    let ts: Vec<Target> = (1..=3)
        .map(|n| {
            target(
                &format!("c{n}"),
                &srv.url(&format!("/c{n}.xlsx")),
                AccessMode::HttpFile,
            )
        })
        .collect();
    go(&inv(ts), &r.opt);
    let text = fs::read_to_string(&r.opt.manifest).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    manifest::verify_chain(&rows(&r.opt)).unwrap();

    let edited = text.replacen("c2.xlsx", "c2.xlsX", 1);
    let parsed: Vec<Row> = edited
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let err = manifest::verify_chain(&parsed).unwrap_err();
    eprintln!("{err}");
    assert!(matches!(
        err,
        manifest::ManifestError::Integrity { line: 3, .. }
    ));

    let mut parsed: Vec<Row> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    parsed[1].prev = manifest::GENESIS.to_string();
    assert!(matches!(
        manifest::verify_chain(&parsed),
        Err(manifest::ManifestError::Integrity { line: 2, .. })
    ));

    let v = capture::verify(
        &r.opt.manifest,
        Some(&r.opt.out),
        r.opt.second_copy.as_deref(),
    );
    assert_eq!(
        (v.exit, v.blobs_total, v.blobs_rehash_ok, v.second_copy_ok),
        (EXIT_OK, 3, 3, 3)
    );
    let blob = &parsed[0].blobs[0].sha256;
    fs::write(store::blob_path(&r.opt.out, blob), b"flipped").unwrap();
    let v = capture::verify(&r.opt.manifest, Some(&r.opt.out), None);
    assert_eq!(
        v.exit, EXIT_INTEGRITY,
        "a blob that no longer re-hashes is an integrity failure"
    );
}

/// `manifest replicate` (BD-0008 custody): every blob reaches a root on
/// another device and re-hashes there, so `verify` passes against it; a root
/// on the primary's device is refused by both; a primary blob that no
/// longer re-hashes is reported and never copied.
#[test]
fn replicate_to_independent_device() {
    let srv = Server::start(|p| (200, p.as_bytes().to_vec()));
    let r = roots("replicate");
    let ts: Vec<Target> = (1..=3)
        .map(|n| {
            target(
                &format!("r{n}"),
                &srv.url(&format!("/r{n}.xlsx")),
                AccessMode::HttpFile,
            )
        })
        .collect();
    go(&inv(ts), &r.opt);
    let replica = independent_second_root(&r.dir, "replica");
    let v = capture::replicate(&r.opt.manifest, &r.opt.out, &replica);
    assert_eq!(
        (v.exit, v.rows, v.blobs_total, v.blobs_replicated),
        (EXIT_OK, 3, 3, 3),
        "{:?}",
        v.failures
    );
    let retained = replica.join("week0_manifest.jsonl");
    assert_eq!(v.retained_rows, 3);
    assert_eq!(
        fs::read(&retained).unwrap(),
        fs::read(&r.opt.manifest).unwrap(),
        "the manifest is retained beside the replica (BD-0010)"
    );
    let again = capture::replicate(&r.opt.manifest, &r.opt.out, &replica);
    assert_eq!(
        (again.exit, again.blobs_replicated, again.retained_rows),
        (EXIT_OK, 3, 3),
        "idempotent"
    );

    // A retained copy that is not a prefix of the primary is evidence of
    // divergence: refused, and kept byte for byte.
    let diverged = independent_second_root(&r.dir, "replica-diverged");
    let mut planted = fs::read(&r.opt.manifest).unwrap();
    planted[10] ^= 1;
    fs::write(diverged.join("week0_manifest.jsonl"), &planted).unwrap();
    let refused_retain = capture::replicate(&r.opt.manifest, &r.opt.out, &diverged);
    eprintln!("divergent retained copy: {:?}", refused_retain.failures);
    assert_ne!(refused_retain.exit, EXIT_OK);
    assert_eq!(refused_retain.retained_rows, 0);
    assert!(
        refused_retain
            .failures
            .iter()
            .any(|f| f.contains("retained manifest"))
    );
    assert_eq!(
        fs::read(diverged.join("week0_manifest.jsonl")).unwrap(),
        planted,
        "the divergent copy is kept"
    );
    let ok = capture::verify(&r.opt.manifest, Some(&r.opt.out), Some(&replica));
    assert_eq!(
        (ok.exit, ok.second_copy_ok),
        (EXIT_OK, 3),
        "{:?}",
        ok.failures
    );

    let same = r.dir.join("same-device");
    let refused = capture::replicate(&r.opt.manifest, &r.opt.out, &same);
    assert_eq!((refused.exit, refused.blobs_replicated), (EXIT_USAGE, 0));
    fs::create_dir_all(same.join("store/open/raw")).unwrap();
    let not_independent = capture::verify(&r.opt.manifest, Some(&r.opt.out), Some(&same));
    assert_eq!(not_independent.exit, EXIT_INTEGRITY);
    assert!(
        not_independent
            .failures
            .iter()
            .any(|f| f.contains("not an independent device"))
    );

    let blob = rows(&r.opt)[0].blobs[0].sha256.clone();
    fs::write(store::blob_path(&r.opt.out, &blob), b"flipped").unwrap();
    let fresh = independent_second_root(&r.dir, "replica-2");
    let bad = capture::replicate(&r.opt.manifest, &r.opt.out, &fresh);
    assert_eq!((bad.exit, bad.blobs_replicated), (EXIT_INTEGRITY, 2));
    assert!(
        !store::blob_path(&fresh, &blob).exists(),
        "a blob that no longer re-hashes is not copied"
    );
}

/// Parent test 11: every disposition maps onto BD-0025's `AcquisitionDisposition`.
#[test]
fn disposition_maps_to_acquisition() {
    assert_eq!(
        manifest::acquisition_disposition(&Disposition::Planned),
        None
    );
    assert_eq!(
        manifest::acquisition_disposition(&Disposition::Captured {
            pinned_cut: Some("c".into())
        }),
        Some(AcquisitionDisposition::Complete {
            pinned_cut: Some("c".into())
        })
    );
    assert_eq!(
        manifest::acquisition_disposition(&Disposition::CapturedUnpinned),
        Some(AcquisitionDisposition::CompleteUnpinned)
    );
    assert_eq!(
        manifest::acquisition_disposition(&Disposition::Partial { reason: "r".into() }),
        Some(AcquisitionDisposition::Partial { reason: "r".into() })
    );
    assert_eq!(
        manifest::acquisition_disposition(&Disposition::Lost {
            expected_title: "t".into(),
            reason: "r".into(),
            last_attempt: 5,
            expected_support: "s".into()
        }),
        Some(AcquisitionDisposition::Failed {
            reason: "r".into(),
            expected_title: "t".into(),
            last_attempt: 5,
            expected_support: "s".into()
        })
    );
}

/// Parent test 12: a URL outside the inventory is refused (exit 3), nothing written.
#[test]
fn endpoint_not_in_inventory_refused() {
    let srv = Server::start(|_| (200, b"should never be fetched".to_vec()));
    let r = roots("refuse");
    let mut opt = r.opt;
    opt.url = Some(srv.url("/not-inventoried.xlsx"));
    let rep = go(
        &inv(vec![target("a", &srv.url("/a.xlsx"), AccessMode::HttpFile)]),
        &opt,
    );
    assert_eq!(rep.exit, EXIT_REFUSED);
    assert!(srv.requests().is_empty());
    assert!(!opt.out.join("store").exists());
    assert!(rows(&opt).is_empty());
}

/// Parent test 13: the second copy must be an independent root.
#[test]
fn second_copy_distinct_root() {
    let i = inv(vec![target(
        "a",
        "http://127.0.0.1:9/a.xlsx",
        AccessMode::HttpFile,
    )]);
    let r = roots("same-root");
    let mut opt = r.opt;
    opt.second_copy = Some(opt.out.clone());
    assert_eq!(go(&i, &opt).exit, EXIT_USAGE);
    opt.second_copy = Some(opt.out.join("nested"));
    assert_eq!(go(&i, &opt).exit, EXIT_USAGE);
    opt.second_copy = None;
    assert_eq!(go(&i, &opt).exit, EXIT_USAGE);
}

fn socrata_server(metadata_rows: u64, csv_rows: u64, moving: bool) -> Server {
    let calls = Arc::new(AtomicUsize::new(0));
    Server::start(move |p| {
        if p.starts_with("/api/views/ds1.json") {
            let n = calls.fetch_add(1, Ordering::SeqCst);
            let ts = if moving { 100 + n } else { 100 };
            (200, format!("{{\"id\":\"ds1\",\"rowsUpdatedAt\":{ts},\"license\":{{\"name\":\"Public Domain\"}}}}").into_bytes())
        } else if p.starts_with("/resource/ds1.json") {
            (
                200,
                format!("[{{\"count\":\"{metadata_rows}\"}}]").into_bytes(),
            )
        } else if p.starts_with("/api/v3/views/ds1/export.csv") {
            let mut csv = String::from("week,yard,\"dwell, hours\"\n");
            for i in 0..csv_rows {
                csv.push_str(&format!(
                    "2026-11-{:02},\"Yard \"\"{i}\"\"\",{}\n",
                    i % 28 + 1,
                    i % 40
                ));
            }
            (200, csv.into_bytes())
        } else {
            (404, Vec::new())
        }
    })
}

fn soda_target(srv: &Server) -> Target {
    let mut t = target(
        "ds1-data",
        &srv.base,
        AccessMode::Soda {
            dataset: "ds1".to_string(),
        },
    );
    t.src = "SRC-US-043".to_string();
    t.class = TargetClass::AgTransportEp724Mirror;
    t
}

/// Test 14: 1,000 observed rows against metadata 1,001 is `Partial`.
#[test]
fn soda_rowcount_mismatch_partial() {
    let srv = socrata_server(1001, 1000, false);
    let r = roots("soda-mismatch");
    let rep = go(&inv(vec![soda_target(&srv)]), &r.opt);
    assert_eq!(
        (rep.partial, rep.retries_attempted),
        (2, 1),
        "retain each mismatched acquisition after one bounded retry"
    );
    let row = &rows(&r.opt)[0];
    assert!(
        matches!(&row.disposition, Disposition::Partial { reason } if reason.contains("1000") && reason.contains("1001")),
        "{:?}",
        row.disposition
    );
    assert_eq!(
        row.schema_observed.as_deref(),
        Some(
            &[
                "week".to_string(),
                "yard".to_string(),
                "dwell, hours".to_string()
            ][..]
        )
    );

    assert_eq!(
        row.observed_coverage.as_deref(),
        Some("2026-11-01..2026-11-28 (week)"),
        "the export's date range is observed"
    );
    let ok_srv = socrata_server(1000, 1000, false);
    let r2 = roots("soda-ok");
    let rep = go(&inv(vec![soda_target(&ok_srv)]), &r2.opt);
    assert_eq!(
        rep.captured, 1,
        "control: equal counts and a still rowsUpdatedAt capture completely"
    );
    assert!(
        matches!(&rows(&r2.opt)[0].disposition, Disposition::Captured { pinned_cut: Some(c) } if c == "rowsUpdatedAt=100")
    );
}

/// An export cut off mid-body is `Partial` and its reason names the retained
/// staging file relative to the archive root, never by host path: the reason
/// is committed with the manifest (regression: the Form 71 history row of
/// 2026-11-30 recorded an absolute path).
#[test]
fn interrupted_export_reason_is_archive_relative() {
    let srv = Server::start(|p| {
        if p.starts_with("/api/views/ds1.json") {
            (200, br#"{"id":"ds1","rowsUpdatedAt":100}"#.to_vec())
        } else if p.starts_with("/resource/ds1.json") {
            (200, br#"[{"count":"2"}]"#.to_vec())
        } else if p.starts_with("/api/v3/views/ds1/export.csv") {
            (
                TRUNCATED,
                b"week,yard\n2026-11-01,A\n2026-11-02,B\n".to_vec(),
            )
        } else {
            (404, Vec::new())
        }
    });
    let r = roots("soda-truncated");
    let rep = go(&inv(vec![soda_target(&srv)]), &r.opt);
    assert!(rep.partial >= 1, "{rep:?}");
    let rows = rows(&r.opt);
    let Disposition::Partial { reason } = &rows[0].disposition else {
        panic!("not Partial: {:?}", rows[0].disposition)
    };
    eprintln!("interrupted export reason: {reason}");
    let root = r.opt.out.to_str().unwrap();
    assert!(
        !reason.contains(root),
        "host path in a manifest reason: {reason}"
    );
    let staged = reason
        .split("staged prefix retained at ")
        .nth(1)
        .unwrap_or_else(|| panic!("no staging file named: {reason}"));
    assert!(staged.starts_with("store/open/raw/.incoming-"), "{staged}");
    assert!(
        r.opt.out.join(staged).is_file(),
        "the named prefix exists under the archive root"
    );
}

/// Test 15: `rowsUpdatedAt` moving during the pull is `Partial` and schedules a retry.
#[test]
fn soda_updated_during_pull() {
    let srv = socrata_server(10, 10, true);
    let r = roots("soda-moving");
    let rep = go(&inv(vec![soda_target(&srv)]), &r.opt);
    assert_eq!(rep.retry_scheduled, vec!["ds1-data".to_string()]);
    assert_eq!(
        (rep.partial, rep.retries_attempted),
        (2, 1),
        "a scheduled retry is actually performed and both attempts remain"
    );
    assert!(
        matches!(&rows(&r.opt)[0].disposition, Disposition::Partial { reason } if reason == "dataset updated during export")
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Plant {
    None,
    Duplicate,
    Missing,
    /// `dataLastEditDate` moves between the two metadata reads.
    EditMoved,
}

fn arcgis_server(n: i64, historic: bool, plant: Plant) -> (Server, Arc<AtomicUsize>) {
    let chunks = Arc::new(AtomicUsize::new(0));
    let c2 = chunks.clone();
    let metas = AtomicUsize::new(0);
    let srv = Server::start(move |p| {
        if p.starts_with("/layer?f=json") {
            let n_meta = metas.fetch_add(1, Ordering::SeqCst);
            let edit = if matches!(plant, Plant::EditMoved) && n_meta > 0 {
                1_760_918_400_000_i64
            } else {
                1_760_832_000_000
            };
            (200, format!("{{\"maxRecordCount\":2000,\"objectIdField\":\"OBJECTID\",\"supportsQueryWithHistoricMoment\":{historic},\"editingInfo\":{{\"dataLastEditDate\":{edit}}}}}").into_bytes())
        } else if p.contains("returnIdsOnly=true") {
            let ids: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
            (
                200,
                format!(
                    "{{\"objectIdFieldName\":\"OBJECTID\",\"objectIds\":[{}]}}",
                    ids.join(",")
                )
                .into_bytes(),
            )
        } else if p.contains("objectIds=") {
            // The real service rejects long objectIds GET queries.
            (400, br#"{"error":{"code":400}}"#.to_vec())
        } else if let Some(q) = p.split("where=OBJECTID%3E%3D").nth(1) {
            c2.fetch_add(1, Ordering::SeqCst);
            let range = q.split('&').next().unwrap();
            let (lo, hi) = range.split_once("%20AND%20OBJECTID%3C%3D").unwrap();
            let (lo, hi): (i64, i64) = (lo.parse().unwrap(), hi.parse().unwrap());
            let mut ids: Vec<i64> = (lo.max(1)..=hi.min(n)).collect();
            match plant {
                Plant::Duplicate if ids.contains(&2001) => ids.push(2001),
                Plant::Missing if ids.contains(&4500) => {
                    ids.pop();
                }
                _ => {}
            }
            let feats: Vec<String> = ids
                .iter()
                .map(|i| format!("{{\"attributes\":{{\"OBJECTID\":{i}}}}}"))
                .collect();
            (
                200,
                format!("{{\"features\":[{}]}}", feats.join(",")).into_bytes(),
            )
        } else {
            (404, Vec::new())
        }
    });
    (srv, chunks)
}

fn arcgis_target(srv: &Server) -> Target {
    let mut t = target(
        "lines",
        &srv.url("/layer"),
        AccessMode::ArcGisRest { page_size: 2000 },
    );
    t.src = "SRC-NA-001".to_string();
    t.class = TargetClass::SameWeekLowerUrgency;
    t
}

/// Test 16: 4,500 IDs in 2,000-ID chunks: the exact set passes (3 chunks); a
/// duplicated or a missing feature fails.
#[test]
fn arcgis_id_set_exact() {
    let (srv, chunks) = arcgis_server(4500, false, Plant::None);
    let r = roots("arcgis-exact");
    let rep = go(&inv(vec![arcgis_target(&srv)]), &r.opt);
    assert_eq!(
        (rep.captured_unpinned, chunks.load(Ordering::SeqCst)),
        (1, 3)
    );
    let chunk_requests: Vec<String> = srv
        .requests()
        .into_iter()
        .filter(|(path, _)| path.contains("where=OBJECTID"))
        .map(|(path, _)| path)
        .collect();
    let expected_ranges: Vec<String> = [(1, 2000), (2001, 4000), (4001, 4500)]
        .into_iter()
        .map(|(lo, hi)| {
            format!(
                "/layer/query?where=OBJECTID%3E%3D{lo}%20AND%20OBJECTID%3C%3D{hi}&outFields=*&orderByFields=OBJECTID&f=json"
            )
        })
        .collect();
    assert_eq!(
        chunk_requests, expected_ranges,
        "three exact non-overlapping ranges must request deterministic OBJECTID ordering"
    );
    let row = &rows(&r.opt)[0];
    assert_eq!(
        row.blobs.len(),
        3 + 3,
        "both layer metadata observations, the ID list and three chunks"
    );
    assert!(matches!(
        row.upstream,
        manifest::Upstream::ArcGis {
            object_ids: 4500,
            ..
        }
    ));

    for (plant, name) in [
        (Plant::Duplicate, "arcgis-dup"),
        (Plant::Missing, "arcgis-missing"),
    ] {
        let (srv, _) = arcgis_server(4500, false, plant);
        let r = roots(name);
        let rep = go(&inv(vec![arcgis_target(&srv)]), &r.opt);
        assert_eq!(rep.partial, 1, "{name}");
        let d = &rows(&r.opt)[0].disposition;
        eprintln!("{name}: {d:?}");
        assert!(
            matches!(d, Disposition::Partial { reason } if reason.contains("chunk starting at ID"))
        );
    }
}

/// Test 17: a layer without historic-moment support is `CapturedUnpinned`
/// with both edit dates; one with it pins its cut (control).
#[test]
fn arcgis_unpinned_marked() {
    let (srv, _) = arcgis_server(10, false, Plant::None);
    let r = roots("arcgis-unpinned");
    go(&inv(vec![arcgis_target(&srv)]), &r.opt);
    let row = &rows(&r.opt)[0];
    assert_eq!(row.disposition, Disposition::CapturedUnpinned);
    assert!(matches!(
        row.upstream,
        manifest::Upstream::ArcGis { data_last_edit_before: Some(b), data_last_edit_after: Some(a), supports_historic_moment: false, .. } if a == b
    ));
    let (srv, _) = arcgis_server(10, true, Plant::None);
    let r2 = roots("arcgis-pinned");
    go(&inv(vec![arcgis_target(&srv)]), &r2.opt);
    assert!(
        matches!(&rows(&r2.opt)[0].disposition, Disposition::Captured { pinned_cut: Some(c) } if c.starts_with("historicMoment="))
    );
    assert!(
        srv.requests()
            .iter()
            .any(|(p, _)| p.contains("historicMoment="))
    );
}

/// BD-0009.3 test 3 (`narn_edit_date_moved`): the layer's dataLastEditDate
/// moves between the metadata reads before and after the chunks, so the read
/// is `Partial` with that reason, both stamps are kept, and a retry is
/// scheduled; the unmoved control is admitted with no retry.
#[test]
fn narn_edit_date_moved() {
    let (srv, _) = arcgis_server(4500, false, Plant::EditMoved);
    let r = roots("arcgis-edit-moved");
    let rep = go(&inv(vec![arcgis_target(&srv)]), &r.opt);
    let row = &rows(&r.opt)[0];
    assert!(
        matches!(&row.disposition, Disposition::Partial { reason } if reason.contains("dataLastEditDate moved")),
        "{:?}",
        row.disposition
    );
    assert!(matches!(
        row.upstream,
        manifest::Upstream::ArcGis {
            data_last_edit_before: Some(1_760_832_000_000),
            data_last_edit_after: Some(1_760_918_400_000),
            ..
        }
    ));
    assert_eq!(rep.retry_scheduled, vec!["lines".to_string()]);

    let (srv, _) = arcgis_server(4500, false, Plant::None);
    let r2 = roots("arcgis-edit-still");
    let rep2 = go(&inv(vec![arcgis_target(&srv)]), &r2.opt);
    assert_eq!(rows(&r2.opt)[0].disposition, Disposition::CapturedUnpinned);
    assert!(rep2.retry_scheduled.is_empty());
}

/// Test 18: a manual drop without `operator_role` or attestation is refused.
#[test]
fn manual_drop_needs_attestation() {
    let r = roots("manual");
    let t = target(
        "m",
        "https://www.stb.gov/x.xlsx",
        AccessMode::ManualAcquisition {
            instructions: "download in a browser".to_string(),
        },
    );
    let i = inv(vec![t.clone()]);
    let rep = go(&i, &r.opt);
    assert_eq!(
        (rep.exit, rep.awaiting_manual.len(), rep.http_requests),
        (EXIT_OK, 1, 0)
    );

    let drop = capture::drop_dir(&r.opt.inbox, &t);
    fs::create_dir_all(&drop).unwrap();
    fs::write(drop.join("x.xlsx"), b"manual bytes").unwrap();
    let rep = go(&i, &r.opt);
    assert_eq!(rep.exit, EXIT_REFUSED, "no attestation.json");
    fs::write(
        drop.join("attestation.json"),
        r#"{"attestation":"downloaded","retrieved_at":"2026-11-30T12:00:00Z"}"#,
    )
    .unwrap();
    let rep = go(&i, &r.opt);
    assert_eq!(rep.exit, EXIT_REFUSED, "no operator_role");
    assert!(rep.refused[0].reason.contains("operator_role"));
    assert!(rows(&r.opt).is_empty());
    fs::write(
        drop.join("attestation.json"),
        r#"{"operator_role":"archive operator","attestation":"downloaded","retrieved_at":"2026-11-30T12:00:00Z"}"#,
    )
    .unwrap();
    assert_eq!(go(&i, &r.opt).captured, 1);
}

/// Test 19: two appends against the same head: one succeeds, the other
/// conflicts; with one attempt the caller gets exit 6, with a retry it lands.
#[test]
fn append_conflict_exit6() {
    let r = roots("conflict");
    let path = r.dir.join("m.jsonl");
    let srv = Server::start(|_| (200, b"x".to_vec()));
    go(
        &inv(vec![target(
            "seed",
            &srv.url("/seed.xlsx"),
            AccessMode::HttpFile,
        )]),
        &r.opt,
    );
    let template = rows(&r.opt)[0].clone();
    let head0 = manifest::GENESIS.to_string();

    // Two writers race from the same expected head.
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|n| {
            let (path, head0, mut row, barrier) = (
                path.clone(),
                head0.clone(),
                template.clone(),
                barrier.clone(),
            );
            row.target_id = format!("w{n}");
            std::thread::spawn(move || {
                barrier.wait();
                manifest::append(&path, &head0, &row).is_ok()
            })
        })
        .collect();
    let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(
        results.iter().filter(|ok| **ok).count(),
        1,
        "exactly one writer wins: {results:?}"
    );

    let mut report = Report::default();
    let mut stale = head0.clone();
    assert_eq!(
        capture::append_retrying(&path, &mut stale, &template, &mut report, 1),
        Err(EXIT_CONFLICT)
    );
    assert_eq!(report.conflicts, 1);
    let mut stale = head0;
    assert_eq!(
        capture::append_retrying(&path, &mut stale, &template, &mut report, 2),
        Ok(())
    );
    let all = manifest::read_rows(&path).unwrap();
    assert_eq!(all.len(), 2);
    manifest::verify_chain(&all).unwrap();
}

/// Test 20: canonical row bytes are fixed (sorted keys, no whitespace) and
/// survive a parse round trip.
#[test]
fn canonical_row_bytes() {
    let row = Row {
        target_id: "t".into(),
        src: "SRC-US-041".into(),
        role: "Data".into(),
        expected_title: "e".into(),
        listed_title: Some("l".into()),
        endpoint: "https://www.stb.gov/x.xlsx".into(),
        retrieved_at: Some(1_796_007_871_000),
        retrieval: Some(Retrieval::Automated {
            client: CLIENT.into(),
            http_status: 200,
        }),
        blobs: vec![manifest::BlobRef {
            sha256: "ab".into(),
            bytes: 2,
            media_type: "text/csv".into(),
        }],
        upstream: manifest::Upstream::Http {
            last_modified: None,
            etag: Some("\"e1\"".into()),
        },
        published: None,
        observed_coverage: None,
        schema_observed: None,
        disposition: Disposition::Captured { pinned_cut: None },
        second_copy: vec![manifest::SecondCopy {
            sha256: "ab".into(),
            location: "/c/ab".into(),
        }],
        inventory_digest: "sha256:00".into(),
        revision_of: None,
        prev: manifest::GENESIS.into(),
    };
    let want = concat!(
        r#"{"blobs":[{"bytes":2,"media_type":"text/csv","sha256":"ab"}],"disposition":{"Captured":{"pinned_cut":null}},"#,
        r#""endpoint":"https://www.stb.gov/x.xlsx","expected_title":"e","inventory_digest":"sha256:00","listed_title":"l","#,
        r#""observed_coverage":null,"prev":"sha256:0000000000000000000000000000000000000000000000000000000000000000","#,
        r#""published":null,"retrieval":{"Automated":{"client":"frr-archive/0.1","http_status":200}},"#,
        r#""retrieved_at":1796007871000,"revision_of":null,"role":"Data","schema_observed":null,"#,
        r#""second_copy":[{"location":"/c/ab","sha256":"ab"}],"src":"SRC-US-041","target_id":"t","#,
        r#""upstream":{"Http":{"etag":"\"e1\"","last_modified":null}}}"#
    );
    assert_eq!(manifest::canonical(&row), want);
    let back: Row = serde_json::from_str(want).unwrap();
    assert_eq!(manifest::canonical(&back), want);
}

/// Stored-only zip for the xlsx fixture (the reader under test also handles
/// deflate; its unit tests cover that).
fn stored_zip(members: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut cd) = (Vec::new(), Vec::new());
    for (name, data) in members {
        let (offset, n, len) = (out.len() as u32, name.len() as u16, data.len() as u32);
        let mut common = vec![20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        common.extend_from_slice(&len.to_le_bytes());
        common.extend_from_slice(&len.to_le_bytes());
        common.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&common);
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 0]);
        cd.extend_from_slice(&common);
        cd.extend_from_slice(&[0; 12]);
        cd.extend_from_slice(&offset.to_le_bytes());
        cd.extend_from_slice(name.as_bytes());
    }
    let (cd_offset, cd_len, count) = (out.len() as u32, cd.len() as u32, members.len() as u16);
    out.extend_from_slice(&cd);
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

/// Workbook sheet names are observed into `schema_observed`; a workbook with
/// no date cell has no coverage and is listed as `coverage_unobserved`; a CSV
/// file's date range is observed.
#[test]
fn observed_schema_and_coverage() {
    let workbook = stored_zip(&[(
        "xl/workbook.xml",
        br#"<workbook><sheets><sheet name="Terminal Dwell" sheetId="1"/><sheet name="Cars Online" sheetId="2"/></sheets></workbook>"#,
    )]);
    let srv = Server::start(move |p| match p {
        "/ep724.xlsx" => (200, workbook.clone()),
        "/weekly.csv" => (
            200,
            b"Week Ending,Value\n11/21/2026,1\n11/7/2026,2\n".to_vec(),
        ),
        _ => (404, Vec::new()),
    });
    let r = roots("observe");
    let rep = go(
        &inv(vec![
            target("wb", &srv.url("/ep724.xlsx"), AccessMode::HttpFile),
            target("csv", &srv.url("/weekly.csv"), AccessMode::HttpFile),
        ]),
        &r.opt,
    );
    assert_eq!(rep.captured, 2);
    let all = rows(&r.opt);
    let by_id = |id: &str| all.iter().find(|w| w.target_id == id).unwrap();
    assert_eq!(
        by_id("wb").schema_observed.as_deref(),
        Some(&["Terminal Dwell".to_string(), "Cars Online".to_string()][..])
    );
    assert_eq!(by_id("wb").observed_coverage, None);
    assert_eq!(
        by_id("csv").observed_coverage.as_deref(),
        Some("2026-11-07..2026-11-21 (Week Ending)")
    );
    assert_eq!(
        rep.coverage_unobserved,
        vec!["wb".to_string()],
        "a workbook without date cells is reported, not hidden"
    );
    assert_eq!(
        rep.listed_title_missing,
        vec!["csv".to_string(), "wb".to_string()],
        "rows with listing evidence captured without --listing are reported"
    );
}

/// `--targets-file` order is the capture order (the bead's newest-first rule
/// depends on it), not inventory order.
#[test]
fn targets_file_order_is_capture_order() {
    let srv = Server::start(|p| (200, p.as_bytes().to_vec()));
    let r = roots("order");
    let mut opt = r.opt;
    let ts: Vec<Target> = ["a", "b", "c"]
        .iter()
        .map(|n| target(n, &srv.url(&format!("/{n}.xlsx")), AccessMode::HttpFile))
        .collect();
    let order = vec!["c".to_string(), "a".to_string(), "b".to_string()];
    opt.targets = Some(order.iter().cloned().collect());
    opt.order = Some(order);
    go(&inv(ts), &opt);
    let paths: Vec<String> = srv.requests().into_iter().map(|(p, _)| p).collect();
    assert_eq!(paths, ["/c.xlsx", "/a.xlsx", "/b.xlsx"]);
    let ids: Vec<String> = rows(&opt).into_iter().map(|x| x.target_id).collect();
    assert_eq!(ids, ["c", "a", "b"]);
}

/// A server that refuses everything stops the run after the configured
/// number of consecutive failures (exit 4), leaving the rest unattempted.
#[test]
fn consecutive_failures_stop_the_run() {
    let srv = Server::start(|_| (503, b"busy".to_vec()));
    let r = roots("breaker");
    let mut opt = r.opt;
    opt.max_consecutive_failures = 2;
    let ts: Vec<Target> = (1..=5)
        .map(|n| {
            target(
                &format!("t{n}"),
                &srv.url(&format!("/{n}.xlsx")),
                AccessMode::HttpFile,
            )
        })
        .collect();
    let rep = go(&inv(ts), &opt);
    assert_eq!(rep.exit, capture::EXIT_ENV);
    assert_eq!(
        (
            srv.requests().len(),
            rep.failed_attempts.len(),
            rep.not_attempted
        ),
        (2, 2, 3)
    );
    assert!(rep.stopped_early.is_some());
    assert!(rows(&opt).is_empty());

    // Control: a success between failures resets the count.
    let flip = Arc::new(AtomicUsize::new(0));
    let f2 = flip.clone();
    let srv = Server::start(move |_| {
        if f2.fetch_add(1, Ordering::SeqCst).is_multiple_of(2) {
            (503, Vec::new())
        } else {
            (200, b"ok".to_vec())
        }
    });
    let r = roots("breaker-reset");
    let mut opt = r.opt;
    opt.max_consecutive_failures = 2;
    let ts: Vec<Target> = (1..=6)
        .map(|n| {
            target(
                &format!("t{n}"),
                &srv.url(&format!("/{n}.xlsx")),
                AccessMode::HttpFile,
            )
        })
        .collect();
    let rep = go(&inv(ts), &opt);
    assert_eq!(
        (rep.stopped_early, rep.captured, rep.failed_attempts.len()),
        (None, 3, 3)
    );
}

/// A target with a known gap (CSXT outage week) is captured, and its
/// observed coverage says partial with the inventory's cause; a target
/// without one is not marked.
#[test]
fn known_gap_marks_coverage_partial() {
    let srv = Server::start(|_| (200, b"week,v\n2026-10-30,1\n".to_vec()));
    let r = roots("gap");
    let mut gap = target("gap", &srv.url("/gap.csv"), AccessMode::HttpFile);
    gap.known_gap = Some("CSXT outage 2026-10-27 to 10-29".to_string());
    let plain = target("plain", &srv.url("/plain.csv"), AccessMode::HttpFile);
    let rep = go(&inv(vec![gap, plain]), &r.opt);
    assert_eq!((rep.exit, rep.captured), (EXIT_OK, 2));
    let all = rows(&r.opt);
    let by = |id: &str| {
        all.iter()
            .find(|x| x.target_id == id)
            .unwrap()
            .observed_coverage
            .clone()
    };
    assert_eq!(
        by("gap").as_deref(),
        Some("2026-10-30..2026-10-30 (week); partial: CSXT outage 2026-10-27 to 10-29")
    );
    assert_eq!(
        by("plain").as_deref(),
        Some("2026-10-30..2026-10-30 (week)")
    );
    assert!(matches!(all[0].disposition, Disposition::Captured { .. }));
}

/// A fixture Opendatasoft dataset `ep724`: metadata with `records_count`
/// and `data_processed` (moving on each call when `moving`), and its CSV
/// export, which must be requested comma-delimited and without a BOM.
fn ods_server(records_count: u64, csv_rows: u64, moving: bool) -> Server {
    let calls = Arc::new(AtomicUsize::new(0));
    Server::start(move |p| {
        let base = "/api/explore/v2.1/catalog/datasets/ep724";
        if p == base {
            let n = calls.fetch_add(1, Ordering::SeqCst);
            let ts = if moving { n } else { 0 };
            let body = format!(
                r#"{{"dataset_id":"ep724","metas":{{"default":{{"records_count":{records_count},"data_processed":"2026-11-20T01:0{ts}:38+00:00","license":null}}}}}}"#
            );
            (200, body.into_bytes())
        } else if p == format!("{base}/exports/csv?delimiter=%2C&with_bom=false") {
            let mut csv =
                String::from("railroad_mark,report_period_end_date_analytics,fact_value\n");
            for i in 0..csv_rows {
                csv.push_str(&format!("CSXT,2026-11-{:02},\"{i}\"\n", i % 13 + 1));
            }
            (200, csv.into_bytes())
        } else {
            (404, Vec::new())
        }
    })
}

fn ods_target(srv: &Server) -> Target {
    let mut t = target(
        "us042-ep724",
        &srv.url("/api/explore/v2.1/catalog/datasets/ep724"),
        AccessMode::Portal,
    );
    t.src = "SRC-US-042".to_string();
    t.class = TargetClass::StbOpenDataPortal;
    t
}

/// BD-0009.1: a portal dataset is one full export with its metadata; equal
/// counts and a still `data_processed` are `Captured` and pinned; a short
/// export is `Partial`; a moving stamp is `Partial` with a retry; a bare
/// portal URL stays the landing-page `Partial`.
#[test]
fn portal_ods_full_export() {
    let srv = ods_server(500, 500, false);
    let r = roots("ods-ok");
    let rep = go(&inv(vec![ods_target(&srv)]), &r.opt);
    assert_eq!((rep.exit, rep.captured, rep.http_requests), (EXIT_OK, 1, 3));
    let row = &rows(&r.opt)[0];
    assert!(
        matches!(&row.disposition, Disposition::Captured { pinned_cut: Some(c) } if c == "data_processed=2026-11-20T01:00:38+00:00"),
        "{:?}",
        row.disposition
    );
    assert!(matches!(
        row.upstream,
        Upstream::Opendatasoft {
            metadata_rows: Some(500),
            observed_rows: 500,
            ..
        }
    ));
    assert_eq!(
        row.blobs
            .iter()
            .map(|b| b.media_type.as_str())
            .collect::<Vec<_>>(),
        ["application/json", "application/json", "text/csv"]
    );
    assert_eq!(
        row.observed_coverage.as_deref(),
        Some("2026-11-01..2026-11-13 (report_period_end_date_analytics)")
    );
    assert_eq!(
        row.second_copy.len(),
        3,
        "both metadata observations and the export are retained"
    );
    let csv = fs::read(frr_archive::store::blob_path(
        &r.opt.out,
        &row.blobs[2].sha256,
    ))
    .unwrap();
    assert!(
        csv.starts_with(b"railroad_mark,"),
        "no BOM, comma-delimited"
    );

    let short = ods_server(501, 500, false);
    let r = roots("ods-short");
    let rep = go(&inv(vec![ods_target(&short)]), &r.opt);
    assert_eq!((rep.partial, rep.retries_attempted), (2, 1));
    assert!(
        matches!(&rows(&r.opt)[0].disposition, Disposition::Partial { reason } if reason.contains("500") && reason.contains("501"))
    );

    let moving = ods_server(500, 500, true);
    let r = roots("ods-moving");
    let rep = go(&inv(vec![ods_target(&moving)]), &r.opt);
    assert_eq!(
        (
            rep.partial,
            rep.retry_scheduled.len(),
            rep.retries_attempted
        ),
        (2, 1, 1)
    );

    let landing = Server::start(|_| (200, b"<html>portal</html>".to_vec()));
    let mut t = ods_target(&landing);
    t.endpoint = landing.url("/pages/homepage/");
    let r = roots("ods-landing");
    let rep = go(&inv(vec![t]), &r.opt);
    assert!(
        matches!(&rows(&r.opt)[0].disposition, Disposition::Partial { reason } if reason.contains("landing page"))
    );
    assert_eq!(rep.http_requests, 1);
}

// ------------------------------------------------------------ redirects (BD-0009.3)

/// A DOI that answers 302 to an item URL, which answers 302 to signed
/// storage, as the NARN data dictionaries do. `hops` extra item redirects
/// lengthen the chain; `last` answers the signed URL.
fn redirect_server(body: Vec<u8>, hops: usize, last: u16) -> Server {
    let base = Arc::new(Mutex::new(String::new()));
    let b2 = base.clone();
    let srv = Server::start(move |p| {
        let base = b2.lock().unwrap().clone();
        if p == "/doi" {
            return (302, format!("{base}/item0").into_bytes());
        }
        if let Some(n) = p
            .strip_prefix("/item")
            .and_then(|n| n.parse::<usize>().ok())
        {
            return if n < hops {
                (302, format!("{base}/item{}", n + 1).into_bytes())
            } else {
                (
                    302,
                    format!("{base}/signed/dict.pdf?X-Amz-Security-Token=SECRET&Expires=1")
                        .into_bytes(),
                )
            };
        }
        if p.starts_with("/signed/dict.pdf?") {
            return (last, body.clone());
        }
        (404, Vec::new())
    });
    *base.lock().unwrap() = srv.base.clone();
    srv
}

/// A named target follows its chain: the bytes are captured, each hop is
/// recorded without its query, and the signed query appears nowhere in the
/// manifest or the report.
#[test]
fn redirect_chain_followed_for_named_target() {
    let body = bytes_1024();
    let srv = redirect_server(body.clone(), 0, 200);
    let r = roots("redirect");
    let opt = r.opt;
    let id = "na002-dictionary-licence";
    let rep = go(
        &inv(vec![target(id, &srv.url("/doi"), AccessMode::HttpFile)]),
        &opt,
    );
    assert_eq!((rep.exit, rep.captured), (EXIT_OK, 1));
    let row = &rows(&opt)[0];
    assert_eq!(row.blobs[0].sha256, sha256_hex(&body));
    assert_eq!(row.endpoint, srv.url("/doi"));
    assert_eq!(
        row.retrieval,
        Some(Retrieval::Redirected {
            client: CLIENT.to_string(),
            http_status: 200,
            via: vec![
                format!("302 {}", srv.url("/item0")),
                format!("302 {} (query omitted)", srv.url("/signed/dict.pdf")),
            ],
        })
    );
    manifest::verify_chain(&rows(&opt)).unwrap();
    let manifest_text = fs::read_to_string(&opt.manifest).unwrap();
    assert!(!manifest_text.contains("SECRET") && !manifest_text.contains("X-Amz"));
    assert!(!serde_json::to_string(&rep).unwrap().contains("SECRET"));
    let reqs = srv.requests();
    assert_eq!(reqs.len(), 3);
    assert!(reqs.iter().all(|(_, ua)| ua == CLIENT));
    // A row claiming a recorded query is incomplete evidence.
    let mut bad = row.clone();
    bad.retrieval = Some(Retrieval::Redirected {
        client: CLIENT.to_string(),
        http_status: 200,
        via: vec![format!(
            "302 {}?X-Amz-Security-Token=SECRET",
            srv.url("/signed/dict.pdf")
        )],
    });
    assert!(manifest::validate_row(&bad).is_err());
}

/// Every other target keeps the rule that a redirect is a failure; a named
/// target's chain is refused past three hops, across a scheme change or to a
/// URL carrying credentials; a 403 at signed storage is noted without the
/// query.
#[test]
fn redirect_chain_limits() {
    let srv = redirect_server(bytes_1024(), 0, 200);
    let r = roots("redirect-other");
    let rep = go(
        &inv(vec![target("f", &srv.url("/doi"), AccessMode::HttpFile)]),
        &r.opt,
    );
    assert_eq!(rep.captured, 0);
    assert_eq!(srv.requests().len(), 1, "an unnamed target never follows");
    let why = serde_json::to_string(&rep.failed_attempts).unwrap();
    assert!(why.contains("HTTP 302"), "{why}");

    let id = "na001-dictionary";
    let srv = redirect_server(bytes_1024(), 3, 200);
    let r = roots("redirect-long");
    let rep = go(
        &inv(vec![target(id, &srv.url("/doi"), AccessMode::HttpFile)]),
        &r.opt,
    );
    assert_eq!(rep.captured, 0);
    assert_eq!(
        srv.requests().len(),
        4,
        "three hops followed, the fourth refused"
    );
    let why = serde_json::to_string(&rep.failed_attempts).unwrap();
    assert!(why.contains("not followed"), "{why}");

    for (name, loc) in [
        ("scheme", "https://127.0.0.1:9/x".to_string()),
        ("credentials", "http://user:pw@127.0.0.1:9/x".to_string()),
    ] {
        let srv = Server::start(move |p| {
            if p == "/doi" {
                (302, loc.clone().into_bytes())
            } else {
                (404, Vec::new())
            }
        });
        let r = roots(&format!("redirect-{name}"));
        let rep = go(
            &inv(vec![target(id, &srv.url("/doi"), AccessMode::HttpFile)]),
            &r.opt,
        );
        assert_eq!(rep.captured, 0, "{name}");
        assert_eq!(srv.requests().len(), 1, "{name}");
        let why = serde_json::to_string(&rep.failed_attempts).unwrap();
        assert!(
            why.contains("not followed") && !why.contains("pw@"),
            "{name}: {why}"
        );
    }

    let srv = redirect_server(Vec::new(), 0, 403);
    let r = roots("redirect-403");
    let rep = go(
        &inv(vec![target(id, &srv.url("/doi"), AccessMode::HttpFile)]),
        &r.opt,
    );
    assert_eq!(rep.captured, 0);
    let all = serde_json::to_string(&rep).unwrap();
    assert!(all.contains("HTTP 403"), "{all}");
    assert!(!all.contains("SECRET"), "{all}");
    // The operator request note left in the inbox names the 403 hop without
    // its signed query.
    let note = fs::read_to_string(
        r.opt
            .inbox
            .join("SRC-US-041")
            .join(format!("REQUEST-{id}.json")),
    )
    .unwrap();
    assert!(
        note.contains("HTTP 403") && note.contains("(query omitted)"),
        "{note}"
    );
    assert!(
        !note.contains("SECRET") && !note.contains("X-Amz"),
        "{note}"
    );
}

/// BD-0009: a provisional placeholder resolved by a `Superseded` row is not
/// requested again, even with `--recapture`, and its resolver is. Planted:
/// the same placeholder without that row is requested.
#[test]
fn superseded_placeholder_not_fetched() {
    let srv = Server::start(|_| (200, b"week,cars\n1,10\n".to_vec()));
    let r = roots("superseded");
    let mut opt = r.opt;
    let mut p = target("p", &srv.url("/p.csv"), AccessMode::HttpFile);
    p.provisional = true;
    let i = inv(vec![
        p,
        target("w", &srv.url("/w.csv"), AccessMode::HttpFile),
    ]);
    let hits = |path: &str| {
        srv.requests()
            .iter()
            .filter(|(t, _)| t.contains(path))
            .count()
    };

    opt.targets = Some(["w".to_string()].into());
    go(&i, &opt);
    assert_eq!((hits("/w.csv"), hits("/p.csv")), (1, 0));
    let all = rows(&opt);
    let row =
        frr_archive::supersede::row(&i, &all, "p", &["w".to_string()], "resolved by w").unwrap();
    manifest::append(&opt.manifest, &manifest::head(&all), &row).unwrap();

    opt.targets = None;
    opt.recapture = true;
    let rep = go(&i, &opt);
    assert_eq!(rep.superseded, 1, "the resolved placeholder is skipped");
    assert_eq!(
        hits("/p.csv"),
        0,
        "a superseded placeholder is never requested"
    );
    assert_eq!(hits("/w.csv"), 2, "its resolver is still recaptured");

    let r2 = roots("superseded-plant");
    let rep = go(&i, &r2.opt);
    assert_eq!(rep.superseded, 0);
    assert_eq!(
        hits("/p.csv"),
        1,
        "planted: without the row the placeholder is requested"
    );
}
