//! BDX-0129. Small, local EP 787 fixtures. The bound two-store replay is
//! e2e/week0_service_periods.sh, separate from these synthetic controls.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::{self, BlobRef, Disposition, Retrieval, Row, SecondCopy, Upstream};
use frr_archive::service::{self, Comparison, Problem, ValueKind, observe_csv};
use frr_archive::{capture, gate, listing, sha256_hex, store};

const LONG: &str = "pk_compilation_line_number,agency_name_abbreviation,omb_control_number,report_collection_frequency,railroad_aar_reporting_mark,report_period_start_date,report_period_end_date,measure_name_abbreviation,sub_measure,report_amended_boolean,fact_value\r\n";
const WIDE: &str = "wide_format_line_number,agency_name_abbreviation,omb_control_number,report_collection_frequency,railroad_aar_reporting_mark,report_period_start_date,report_period_end_date,system_percentage_manifest_delivered_24_hours,midwest_percentage_successful_local_planned_service\r\n";
const OLD: &str = "1,STB,2140-0044,weekly,CSXT,2024-09-07,2024-09-13,0.40,0.18\r\n2,STB,2140-0044,weekly,CSXT,2024-09-14,2024-09-20,0.01,0.19\r\n";
const AFFECTED: &str = "2026-10-24,2026-10-30";
const BEFORE: &str = "2026-10-17,2026-10-23";
const AFTER: &str = "2026-10-31,2026-11-06";

fn fact(line: u32, reporter: &str, week: &str, value: &str) -> String {
    format!(
        "{line},STB,2140-0046,weekly,{reporter},{week},percentage_successful_local_planned_service,\"North, {line}\",0,{value}\r\n"
    )
}

fn scratch(label: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "service-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn listing_target(name: &str, retrieved: &str) -> Target {
    let page = format!(r#"<a href="/wp-content/uploads/{name}">{name}</a>"#);
    let listing = listing::ListingCapture {
        url: frr_archive::appj::STB_RAIL_SERVICE_DATA.into(),
        retrieved_at: retrieved.into(),
        sha256: sha256_hex(page.as_bytes()),
    };
    listing::enumerate(&page, &listing).targets.pop().unwrap()
}

fn inventory_for(name: &str) -> Inventory {
    let when = "2026-11-30T03:04:31Z";
    inventory::freeze(vec![listing_target(name, when)], when, None)
}

fn fixture(root: &Path, inv: &Inventory, csv: &str) -> Row {
    let t = inv
        .target
        .iter()
        .find(|t| t.src == "SRC-US-054" && t.role == Role::Data)
        .unwrap();
    let (hex, _) = store::put(root, csv.as_bytes()).unwrap();
    let old = frr_archive::observe::observe_csv(csv.as_bytes());
    let coverage = old.coverage.map(|range| match &t.known_gap {
        Some(gap) => format!("{range}; partial: {gap}"),
        None => range,
    });
    Row {
        src: t.src.clone(),
        target_id: t.target_id.clone(),
        role: "Data".into(),
        expected_title: t.expected_title.clone(),
        endpoint: t.endpoint.clone(),
        listed_title: None,
        retrieved_at: Some(1_795_000_000_000),
        retrieval: Some(Retrieval::Archive {
            origin: "synthetic service CSV".into(),
        }),
        blobs: vec![BlobRef {
            sha256: hex.clone(),
            bytes: csv.len() as u64,
            media_type: "text/csv".into(),
        }],
        upstream: Upstream::Absent,
        published: None,
        observed_coverage: coverage,
        schema_observed: Some(old.header),
        disposition: Disposition::Captured { pinned_cut: None },
        second_copy: vec![SecondCopy {
            location: capture::second_copy_location("fixture", &hex),
            sha256: hex,
        }],
        inventory_digest: inv.inventory.digest.clone(),
        revision_of: None,
        prev: manifest::GENESIS.into(),
    }
}

#[test]
fn service_periods_from_rows() {
    let wide = observe_csv(format!("{WIDE}{OLD}").as_bytes());
    eprintln!(
        "wide expected 2024-09-07..2024-09-20, got {}",
        wide.coverage()
    );
    assert_eq!(wide.first_start.as_deref(), Some("2024-09-07"));
    assert_eq!(wide.last_end.as_deref(), Some("2024-09-20"));
    assert_eq!(wide.rows[1].readings[1].sub_measure, "midwest");
    assert_eq!(wide.rows[1].readings[1].raw, "0.19");
    assert_eq!(wide.rows[0].amended, None);
    assert!(wide.unresolved.is_empty());

    let data = LONG.to_owned()
        + &fact(922, "CSXT", AFFECTED, "0.5100")
        + &fact(923, "CSXT", AFFECTED, "0.62");
    let long = observe_csv(data.as_bytes());
    eprintln!(
        "long expected two submeasures on 2026-10-24..30, got {}",
        long.coverage()
    );
    assert_eq!(long.rows.len(), 2);
    assert_eq!(long.first_start.as_deref(), Some("2026-10-24"));
    assert_eq!(long.last_end.as_deref(), Some("2026-10-30"));
    assert_eq!(long.rows[0].readings[0].raw, "0.5100");
    assert_eq!(long.rows[1].readings[0].sub_measure, "North, 923");
    assert_eq!(long.rows[1].amended, Some(false));
    assert_eq!(long.rows[1].record, 2);

    let name = "STB-1145-CSXT.csv";
    let old = inventory_for(name);
    let mut fresh = listing_target(name, "2026-12-23T12:00:00Z");
    assert!(old.target[0].expected_support.contains("since 2026-07-08"));
    assert!(!fresh.expected_support.contains("2026-07-08"));
    assert_eq!(old.target[0].target_id, fresh.target_id);
    assert!(
        inventory::reenumeration_additions(&old, vec![fresh.clone()])
            .unwrap()
            .is_empty()
    );
    fresh.expected_title.push_str(" restated");
    let revision = inventory::reenumeration_additions(&old, vec![fresh]).unwrap();
    assert_eq!(
        revision[0].revision_of.as_ref(),
        Some(&old.target[0].target_id)
    );
    assert!(!revision[0].expected_support.contains("since 2026"));
}

#[test]
fn historical_csxt_excludes_future_outage() {
    let root = scratch("historical");
    let week = "2025-08-16,2025-08-22";
    for (name, csv) in [
        (
            "STB-1145-CSXT.csv",
            format!("{WIDE}1,STB,2140-0044,weekly,CSXT,{week},0.4,0.8\n"),
        ),
        (
            "STB-1145-ALL-CARRIERS.csv",
            (LONG.to_owned() + &fact(9, "CSXT", week, "0.4") + &fact(10, "BNSF", week, "0.5"))
                .replace("2140-0046", "2140-0044"),
        ),
    ] {
        let inv = inventory_for(name);
        let r = fixture(&root, &inv, &csv);
        let view = service::project(&inv, std::slice::from_ref(&r), &root).unwrap();
        let target = &view.targets[&r.target_id];
        eprintln!(
            "{name} expected OutOfPeriod, got {:?} {}",
            target.comparison, target.effective_coverage
        );
        assert!(
            target
                .listing_notice
                .as_ref()
                .unwrap()
                .contains("2026-10-29")
        );
        assert!(
            target
                .recorded_coverage
                .as_ref()
                .unwrap()
                .contains("2025-08-16 (report_period_start_date); partial: CSXT")
        );
        assert_eq!(target.comparison, Comparison::OutOfPeriod);
        assert!(
            target
                .effective_coverage
                .starts_with("2025-08-16..2025-08-22")
        );
        assert!(!target.effective_coverage.contains("2026"));
        assert_eq!(target.periods.partial_rows(), 0);
        assert!(view.resolved());
    }
}

#[test]
fn service_outage_hits_only_affected_slice() {
    let mut csv = LONG.to_owned() + &fact(921, "CSXT", BEFORE, "0");
    for n in 922..=928 {
        csv += &fact(n, "CSXT", AFFECTED, "0.724");
    }
    csv += &fact(929, "BNSF", AFFECTED, "0.98");
    csv += &fact(930, "CSXT", AFTER, "1");
    let p = observe_csv(csv.as_bytes());
    let lines: Vec<_> = p
        .rows
        .iter()
        .filter(|r| r.outage.is_some())
        .map(|r| r.line.as_str())
        .collect();
    eprintln!("expected 922 through 928 only, got {lines:?}");
    assert_eq!(lines, ["922", "923", "924", "925", "926", "927", "928"]);
    assert_eq!(p.rows.len(), 10);
    assert!(p.unresolved.is_empty());
    for r in &p.rows[1..8] {
        assert_eq!(r.reporter, "CSXT");
        assert!(r.outage.unwrap().contains("omit 2026-10-27 to 2026-10-29"));
        assert_eq!(r.readings[0].raw, "0.724");
    }
    assert!(p.coverage().contains("CSXT 2026-10-24..2026-10-30"));
}

#[test]
fn service_week_hole_is_unknown() {
    let csv = LONG.to_owned()
        + &fact(1, "CSXT", BEFORE, "0")
        + &fact(2, "BNSF", AFFECTED, "0.1")
        + &fact(3, "CSXT", AFTER, "");
    let p = observe_csv(csv.as_bytes());
    eprintln!(
        "expected CSXT hole with zero then blank, got {:?} {:?}",
        p.holes, p.unresolved
    );
    assert_eq!(p.partial_rows(), 0);
    assert_eq!(p.holes.len(), 1);
    assert_eq!(p.holes[0].reporter, "CSXT");
    assert_eq!(p.holes[0].start, "2026-10-24");
    assert_eq!(p.holes[0].end, "2026-10-30");
    assert_eq!(p.unresolved[0].problem, Problem::MissingWeek);
    assert_eq!(p.rows[0].readings[0].kind, ValueKind::Number);
    assert_eq!(p.rows[0].readings[0].raw, "0");
    assert_eq!(p.rows[2].readings[0].kind, ValueKind::Blank);
    assert_eq!(p.rows[2].readings[0].raw, "");

    for other in [BEFORE, AFTER] {
        let edge =
            LONG.to_owned() + &fact(17, "BNSF", AFFECTED, "1") + &fact(18, "CSXT", other, "0");
        let missing = observe_csv(edge.as_bytes());
        eprintln!("one-sided {other} expected an unresolved week, got {missing:?}");
        assert_eq!(missing.holes, p.holes);
        assert_eq!(missing.unresolved, p.unresolved);
        assert_eq!(missing.rows[0].outage, None);
        assert_eq!(missing.rows[1].outage, None);
    }

    let root = scratch("absent-reporter");
    let inv = inventory_for("STB-1251-ALL-CARRIERS.csv");
    let lone = LONG.to_owned() + &fact(17, "BNSF", AFFECTED, "1");
    let row = fixture(&root, &inv, &lone);
    let view = service::project(&inv, std::slice::from_ref(&row), &root).unwrap();
    let t = &view.targets[&row.target_id];
    assert_eq!(t.comparison, Comparison::Unresolved);
    assert_eq!(t.periods.unresolved[0].problem, Problem::MissingReporter);
    assert_eq!(t.periods.rows[0].outage, None);
    assert_eq!(t.periods.rows[0].readings[0].raw, "1");
}

#[test]
fn service_revision_preserves_as_of() {
    let root = scratch("revision");
    let inv = inventory_for("STB-1251-ALL-CARRIERS.csv");
    let first = fixture(
        &root,
        &inv,
        &(LONG.to_owned() + &fact(922, "CSXT", AFFECTED, "0.4")),
    );
    let head = manifest::row_hash(&first);
    let earlier = service::project(&inv, std::slice::from_ref(&first), &root).unwrap();
    let mut later = fixture(
        &root,
        &inv,
        &(LONG.to_owned() + &fact(922, "CSXT", AFFECTED, "0.2").replace(",0,0.2", ",1,0.2")),
    );
    later.revision_of = Some(head.clone());
    later.prev = head.clone();
    let rows = [first, later];
    let prefix = service::at_head(&rows, &head).unwrap();
    let replay = service::project(&inv, prefix, &root).unwrap();
    assert_eq!(
        serde_json::to_value(earlier).unwrap(),
        serde_json::to_value(&replay).unwrap()
    );
    let last = service::project(&inv, &rows, &root).unwrap();
    let id = &rows[0].target_id;
    let current = &last.targets[id];
    eprintln!(
        "old expected 0.4, new amended 0.2 still partial, got {:?} {:?}",
        replay.targets[id].periods.rows, current.periods.rows
    );
    assert_eq!(current.revision_of.as_ref(), Some(&head));
    assert_ne!(current.row_digest, replay.targets[id].row_digest);
    assert_eq!(replay.targets[id].periods.rows[0].readings[0].raw, "0.4");
    assert_eq!(current.periods.rows[0].readings[0].raw, "0.2");
    assert_eq!(current.periods.rows[0].amended, Some(true));
    assert_eq!(current.periods.partial_rows(), 1);
    assert!(service::at_head(&rows, "sha256:unknown").is_err());
}

#[test]
fn service_bad_support_stays_unresolved() {
    let valid = LONG.to_owned() + &fact(1, "CSXT", AFFECTED, "0.4");
    for (data, expected) in [
        (valid.replace("CSXT", ""), Problem::InvalidReporter),
        (
            valid.replace("2026-10-24", "2026-02-29"),
            Problem::InvalidDate,
        ),
        (
            valid.replace("2026-10-30", "2026-10-23"),
            Problem::InvalidWeek,
        ),
        (
            valid.replace("2026-10-30", "2026-10-31"),
            Problem::InvalidWeek,
        ),
        (
            valid.replace("report_period_end_date", "publication_date"),
            Problem::UnsupportedLayout,
        ),
        (
            valid.replace("2140-0046", "unrelated"),
            Problem::InvalidSeries,
        ),
        (
            valid.replace(",0,0.4", ",yes,0.4"),
            Problem::InvalidAmendment,
        ),
        (
            valid.replace("report_amended_boolean", "unknown_flag"),
            Problem::InvalidAmendment,
        ),
        (
            valid.replace(
                "sub_measure",
                "system_percentage_manifest_delivered_24_hours",
            ),
            Problem::UnsupportedLayout,
        ),
        (LONG.into(), Problem::NoRows),
        (
            valid.replace("\"North, 1\"", "\"North, 1"),
            Problem::MalformedCsv,
        ),
        (valid.replace(",0.4", ""), Problem::RowWidth),
        (valid.replace("0.4", "NaN"), Problem::MalformedValue),
    ] {
        let p = observe_csv(data.as_bytes());
        eprintln!(
            "expected {expected:?}, got {:?} {}",
            p.unresolved,
            p.coverage()
        );
        assert_eq!(p.unresolved.len(), 1);
        assert_eq!(p.unresolved[0].problem, expected);
        assert!(p.coverage().contains("unresolved"));
        if expected == Problem::MalformedValue {
            assert_eq!(p.rows[0].readings[0].kind, ValueKind::Malformed);
            assert_eq!(p.rows[0].readings[0].raw, "NaN");
            assert_eq!(p.partial_rows(), 1);
        } else {
            assert_eq!(p.partial_rows(), 0);
        }
    }
}

fn render(inv: &Inventory, rows: &[Row], root: &Path) -> (String, String) {
    let run = gate::Run {
        run_id: "synthetic".into(),
        runner: "week0-minimal".into(),
        script: "week0_archive_verify".into(),
        summary: serde_json::json!({
            "inventory_denominator": gate::counts(inv, rows),
            "inventory_digest": inv.inventory.digest,
            "manifest_sha256": service::manifest_sha256(rows),
            "denominator": 5, "passed": 4, "failed": 1, "skipped": 0, "unexecuted": 0, "faults": 0
        }),
    };
    let input = gate::Build {
        inventory: inv,
        inventory_path: "fixture.toml",
        rows,
        manifest_path: "fixture.jsonl",
        run: &run,
        run_receipt: ("receipt.json", "sha256:fixture"),
        links: &[],
        reenumeration: "",
        date: "2026-12-02",
        commit: "fixture",
        measured_by: "fixture",
        reviewer: "fixture",
    };
    let old = gate::build(&input).unwrap();
    let new = gate::build_with_store(&input, root).unwrap();
    assert_eq!(
        gate::front_matter(&old).unwrap(),
        gate::front_matter(&new).unwrap()
    );
    assert!(
        new.contains("Verdict **Fail**"),
        "a failed verification must stay failed"
    );
    assert!(new.ends_with(&gate::preview_table(inv, rows, root).unwrap().0));
    (old, new)
}

#[test]
fn service_capture_and_view_agree() {
    use std::process::Command;
    let root = scratch("capture");
    // The CLI requires all source classes and their licence rows. Exercise
    // that actual boundary with a small, valid, synthetic listing.
    let when = "2026-11-30T03:04:31Z";
    let target = listing_target("STB-1145-CSXT.csv", when);
    let mut targets = frr_archive::catalog::static_targets(&target.listing_evidence);
    targets.push(listing_target(
        "files/rsir/CSX/CSX%20Data%202026-11-04.xlsx",
        when,
    ));
    targets.push(target);
    let inv = inventory::freeze(targets, when, None);
    assert_eq!(inventory::validate(&inv), vec![]);
    let csv = format!("{WIDE}{OLD}");
    let row = fixture(&root, &inv, &csv);
    let before = manifest::canonical(&row);
    let rows = std::slice::from_ref(&row);
    let view = service::project(&inv, rows, &root).unwrap();
    let current = &view.targets[&row.target_id];
    let fresh = capture::observe_service(&row.blobs, Some(csv.as_bytes()));
    eprintln!(
        "expected old warning only in recorded cell, got {:?}",
        current.effective_coverage
    );
    assert_eq!(fresh, current.periods);
    assert_eq!(fresh.coverage(), current.effective_coverage);
    assert_eq!(current.comparison, Comparison::OutOfPeriod);
    let (old, new) = render(&inv, rows, &root);
    assert!(old.contains(row.observed_coverage.as_ref().unwrap()));
    assert!(!old.contains("Effective:"));
    assert!(new.contains(&format!(
        "Recorded: {}",
        row.observed_coverage.as_ref().unwrap()
    )));
    assert!(new.contains("Effective: 2024-09-07..2024-09-20 (inclusive reporting periods, 2 rows). recorded outage outside observed CSXT periods"));
    assert!(new.contains(&manifest::row_hash(&row)));
    assert!(new.contains(&row.blobs[0].sha256));
    assert_eq!(before, manifest::canonical(&row));
    assert_eq!(
        view.manifest_sha256,
        format!("sha256:{}", sha256_hex(format!("{before}\n").as_bytes()))
    );
    assert_eq!(
        fs::read(store::blob_path(&root, &row.blobs[0].sha256)).unwrap(),
        csv.as_bytes()
    );

    let inventory_path = root.join("fixture.toml");
    let manifest_path = root.join("fixture.jsonl");
    fs::write(&inventory_path, inventory::to_toml(&inv)).unwrap();
    fs::write(&manifest_path, format!("{before}\n")).unwrap();
    let reply = Command::new(env!("CARGO_BIN_EXE_frr-archive"))
        .args(["archive", "observe-service"])
        .arg(store::blob_path(&root, &row.blobs[0].sha256))
        .args(["--sha256", &row.blobs[0].sha256])
        .output()
        .unwrap();
    assert!(
        reply.status.success(),
        "observer failed: {}",
        String::from_utf8_lossy(&reply.stderr)
    );
    assert!(reply.stderr.is_empty());
    let observed: serde_json::Value = serde_json::from_slice(&reply.stdout).unwrap();
    assert_eq!(
        observed,
        serde_json::json!({
            "blob": row.blobs[0], "observed_coverage": current.effective_coverage, "periods": current.periods,
        })
    );
    let mut export = Command::new(env!("CARGO_BIN_EXE_frr-archive"));
    export
        .args(["archive", "service-periods"])
        .arg(&inventory_path)
        .arg("--manifest")
        .arg(&manifest_path)
        .arg("--store")
        .arg(&root)
        .args([
            "--inventory-digest",
            &inv.inventory.digest,
            "--manifest-sha256",
            &view.manifest_sha256,
            "--head",
            &view.manifest_head,
        ]);
    let reply = export.output().unwrap();
    assert!(
        reply.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&reply.stderr)
    );
    assert!(reply.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&reply.stdout).unwrap(),
        serde_json::to_value(&view).unwrap()
    );
    let reply = export.arg("--table").output().unwrap();
    assert!(
        reply.status.success(),
        "preview failed: {}",
        String::from_utf8_lossy(&reply.stderr)
    );
    assert!(reply.stderr.is_empty());
    assert!(new.ends_with(std::str::from_utf8(&reply.stdout).unwrap()));
    assert!(
        reply
            .stdout
            .windows(row.target_id.len())
            .any(|s| s == row.target_id.as_bytes())
    );
    assert_eq!(
        fs::read_to_string(manifest_path).unwrap(),
        format!("{before}\n")
    );
    assert_eq!(
        fs::read_to_string(inventory_path).unwrap(),
        inventory::to_toml(&inv)
    );

    let absent = root.join("not-captured");
    let (_, unavailable) = render(&inv, rows, &absent);
    assert!(unavailable.contains("unresolved: Unavailable"));
    assert!(!absent.exists());
    assert_eq!(before, manifest::canonical(&row));
}

#[cfg(unix)]
fn second_copy(dir: &Path) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let dev = fs::metadata(dir).unwrap().dev();
    let other = std::env::var_os("FRR_TEST_SECOND_COPY_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .chain([PathBuf::from("/dev/shm"), std::env::temp_dir()])
        .find(|p| p.is_dir() && fs::metadata(p).unwrap().dev() != dev)
        .expect("set FRR_TEST_SECOND_COPY_ROOT to an independent filesystem");
    other.join(dir.file_name().unwrap())
}

// Exercise actual custody on the two devices required by BD-0007.2. A
// manual fixture needs no network. Any attempted fetch fails the test.
#[cfg(unix)]
#[test]
fn service_manual_capture_checks_reporter_before_annotating() {
    use frr_archive::fetch::{NetError, Response, Transport};
    struct Offline;
    impl Transport for Offline {
        fn get(&self, url: &str) -> Result<Response, NetError> {
            panic!("unexpected HTTP for a manual drop: {url}")
        }
    }
    let dir = scratch("manual");
    let second = second_copy(&dir);
    let opt = capture::Options {
        out: dir.join("primary"),
        second_copy: Some(second.clone()),
        second_copy_label: "fixture".into(),
        manifest: dir.join("primary/manifest.jsonl"),
        inbox: dir.join("input"),
        dry_run: false,
        targets: None,
        order: None,
        max_consecutive_failures: 0,
        url: None,
        listed_titles: Default::default(),
        lost_after_ms: i64::MAX,
        recapture: false,
        delay: Duration::ZERO,
    };
    let mut targets = vec![];
    for (name, csv) in [
        ("STB-1145-CSXT.csv", format!("{WIDE}{OLD}")),
        (
            "STB-1251-ALL-CARRIERS.csv",
            LONG.to_owned() + &fact(922, "CSXT", AFFECTED, "0.6"),
        ),
    ] {
        let mut t = listing_target(name, "2026-12-23T00:00:00Z");
        t.method = AccessMode::ManualAcquisition {
            instructions: "synthetic drop".into(),
        };
        let input = capture::drop_dir(&opt.inbox, &t);
        fs::create_dir_all(&input).unwrap();
        fs::write(input.join(name), csv).unwrap();
        fs::write(input.join("attestation.json"), r#"{"operator_role":"test","attestation":"synthetic EP 787 data","retrieved_at":"2026-12-23T00:00:00Z"}"#).unwrap();
        targets.push(t);
    }
    let inv = inventory::freeze(targets, "2026-12-23T00:00:00Z", None);
    let report = capture::run(&inv, &opt, &Offline, &|| 1_800_000_000_000);
    eprintln!("expect two manual captures and zero requests, got {report:?}");
    assert_eq!(
        (report.exit, report.captured, report.http_requests),
        (0, 2, 0)
    );
    let rows = manifest::read_rows(&opt.manifest).unwrap();
    let view = service::project(&inv, &rows, &opt.out).unwrap();
    let other = service::project(&inv, &rows, &second).unwrap();
    assert!(view.resolved());
    for row in rows {
        let id = &row.target_id;
        let coverage = row.observed_coverage.unwrap();
        assert_eq!(coverage, view.targets[id].effective_coverage);
        assert_eq!(coverage, other.targets[id].effective_coverage);
        assert_eq!(
            coverage.contains("; partial: CSXT"),
            row.expected_title.starts_with("STB-1251")
        );
    }
}

#[cfg(unix)]
#[test]
fn service_adoption_links_revisions_and_ignores_http_head_as_data() {
    use frr_archive::adopt::{AdoptOptions, adopt};
    let dir = scratch("adoption");
    let inv = inventory_for("STB-1251-ALL-CARRIERS.csv");
    let opt = AdoptOptions {
        raw_dir: dir.join("incoming"),
        log: dir.join("capture.jsonl"),
        origin: "two synthetic local drops".into(),
        out: dir.join("primary"),
        second_copy: second_copy(&dir),
        second_copy_label: "fixture".into(),
        manifest: dir.join("primary/manifest.jsonl"),
    };
    fs::create_dir_all(&opt.raw_dir).unwrap();
    fs::write(opt.raw_dir.join("page.headers"), "HTTP/2 200 OK\r\n\r\n").unwrap();
    let mut log = String::new();
    for (file, day, value) in [("a.csv", 22, "0.04"), ("b.csv", 23, "0.31")] {
        let bytes = LONG.to_owned() + &fact(922, "CSXT", AFFECTED, value);
        fs::write(opt.raw_dir.join(file), &bytes).unwrap();
        let entry = serde_json::json!({
            "url": inv.target[0].endpoint, "retrieved_at": format!("2026-12-{day}T13:00:00Z"),
            "files": [{"path":"page.headers"}, {"path":file,"sha256":sha256_hex(bytes.as_bytes())}],
        });
        log.push_str(&format!("{entry}\n"));
    }
    fs::write(&opt.log, log).unwrap();
    let report = adopt(&inv, &opt, 1_800_000_000_000);
    eprintln!("expect two adoptions in one chain, got {report:?}");
    assert_eq!((report.exit, report.rows_written), (0, 2));
    let rows = manifest::read_rows(&opt.manifest).unwrap();
    assert_eq!(rows[1].revision_of, Some(manifest::row_hash(&rows[0])));
    for (cut, value) in [(1, "0.04"), (2, "0.31")] {
        let view = service::project(&inv, &rows[..cut], &opt.second_copy).unwrap();
        let target = &view.targets[&inv.target[0].target_id];
        assert!(view.resolved());
        assert_eq!(target.blobs.len(), 2);
        assert_eq!(target.blobs[0].media_type, "message/http");
        assert_eq!(target.periods.partial_rows(), 1);
        assert_eq!(target.periods.rows[0].readings[0].raw, value);
        assert_eq!(
            target.recorded_coverage.as_ref(),
            Some(&target.effective_coverage)
        );
    }
    let replay = adopt(&inv, &opt, 1_800_000_001_000);
    assert_eq!(
        (
            replay.exit,
            replay.rows_written,
            replay.already_adopted.len()
        ),
        (0, 0, 2)
    );
    assert_eq!(manifest::read_rows(&opt.manifest).unwrap(), rows);
}

#[test]
fn service_digest_mismatch_refuses() {
    let root = scratch("identity");
    let inv = inventory_for("STB-1145-CSXT.csv");
    let csv = format!("{WIDE}{OLD}");
    let row = fixture(&root, &inv, &csv);
    let refuse = |rows: &[Row], problem| {
        let view = service::project(&inv, rows, &root).unwrap();
        let t = &view.targets[&row.target_id];
        eprintln!(
            "{} expected {problem:?}, got {:?}",
            row.target_id, t.periods.unresolved
        );
        assert_eq!(t.comparison, Comparison::Unresolved);
        assert_eq!(t.periods.unresolved[0].problem, problem);
        assert!(t.periods.rows.is_empty());
        assert!(!view.resolved());
    };
    let mut bad = row.clone();
    bad.blobs[0].bytes += 1;
    refuse(&[bad], Problem::LengthMismatch);
    let mut bad = row.clone();
    let wrong = sha256_hex(csv.replace("0.40", "0.41").as_bytes());
    fs::write(store::blob_path(&root, &wrong), csv.as_bytes()).unwrap();
    bad.blobs[0].sha256 = wrong.clone();
    bad.second_copy[0] = SecondCopy {
        location: capture::second_copy_location("fixture", &wrong),
        sha256: wrong,
    };
    refuse(&[bad], Problem::DigestMismatch);
    let mut bad = row.clone();
    bad.blobs[0].media_type = "application/pdf".into();
    refuse(&[bad], Problem::WrongMedia);
    let mut bad = row.clone();
    bad.blobs.push(row.blobs[0].clone());
    bad.second_copy.push(row.second_copy[0].clone());
    refuse(&[bad], Problem::AmbiguousBlobs);
    let mut bad = row.clone();
    bad.endpoint.push_str("?swapped");
    refuse(&[bad], Problem::IdentityMismatch);

    let mut unrelated = row.clone();
    unrelated.target_id = "unrelated".into();
    unrelated.src = "SRC-US-041".into();
    let mut swapped = row.clone();
    swapped.prev = manifest::row_hash(&unrelated);
    swapped.revision_of = Some(swapped.prev.clone());
    refuse(
        &[unrelated.clone(), swapped.clone()],
        Problem::RevisionMismatch,
    );
    let mut successor = fixture(&root, &inv, &csv.replace("0.40", "0.42"));
    successor.prev = manifest::row_hash(&swapped);
    successor.revision_of = Some(successor.prev.clone());
    refuse(
        &[unrelated.clone(), swapped, successor],
        Problem::RevisionMismatch,
    );
    let mut target = inv.target[0].clone();
    target.src = unrelated.src.clone();
    target.target_id = unrelated.target_id.clone();
    target.class = frr_archive::appj::TargetClass::Ep724Workbook;
    let other = inventory::freeze(vec![target], "2026-12-02T00:00:00Z", None);
    unrelated.inventory_digest = other.inventory.digest.clone();
    let (raw, effective) = render(&other, &[unrelated], &root);
    assert_eq!(raw, effective, "EP 724 interpretation changed");
}
