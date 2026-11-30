//! Manifest custody regressions use only the public manifest API. Fixture
//! files, including deliberately damaged evidence, are retained for inspection.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use frr_archive::manifest::{self, Disposition, ManifestError, Row, Upstream};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "manifest-integrity-{name}-{stamp}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
    ));
    fs::create_dir_all(&root).unwrap();
    root
}

fn planned(id: &str) -> Row {
    Row {
        target_id: id.into(),
        src: "SRC-US-041".into(),
        role: "Week0Archive".into(),
        expected_title: format!("Fixture {id} — planned acquisition"),
        listed_title: None,
        endpoint: format!("https://example.invalid/{id}.csv"),
        retrieved_at: None,
        retrieval: None,
        blobs: Vec::new(),
        upstream: Upstream::Absent,
        published: None,
        observed_coverage: None,
        schema_observed: None,
        disposition: Disposition::Planned,
        second_copy: Vec::new(),
        inventory_digest: format!("sha256:{}", "a".repeat(64)),
        revision_of: None,
        prev: manifest::GENESIS.into(),
    }
}

fn integrity<T: std::fmt::Debug>(result: Result<T, ManifestError>, line: usize) -> String {
    match result {
        Err(ManifestError::Integrity {
            line: actual,
            reason,
        }) => {
            assert_eq!(actual, line, "wrong integrity failure location: {reason}");
            reason
        }
        other => panic!("expected an integrity failure at line {line}, got {other:?}"),
    }
}

#[test]
fn canonical_rows_and_valid_revisions_round_trip_without_rewriting_prior_bytes() {
    let path = scratch("canonical").join("manifest.jsonl");
    assert!(manifest::read_rows(&path).unwrap().is_empty());
    assert!(
        !path.exists(),
        "reading a missing manifest must not create it"
    );
    let first = planned("first");
    let first_head = manifest::append(&path, manifest::GENESIS, &first).unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(
        before,
        format!("{}\n", manifest::canonical(&first)).as_bytes()
    );

    let mut revision = planned("revision");
    revision.revision_of = Some(first_head.clone());
    let final_head = manifest::append(&path, &first_head, &revision).unwrap();
    revision.prev = first_head;
    let rows = manifest::read_rows(&path).unwrap();
    assert_eq!(rows, vec![first, revision]);
    assert_eq!(manifest::verify_chain(&rows).unwrap(), 2);
    assert_eq!(manifest::head(&rows), final_head);
    assert!(fs::read(&path).unwrap().starts_with(&before));
    eprintln!("verified canonical UTF-8 rows, valid revision links, and unchanged existing bytes");
}

#[test]
fn reads_refuse_noncanonical_and_incomplete_physical_rows() {
    let root = scratch("strict-lines");
    let row = planned("strict");
    let canonical = manifest::canonical(&row);
    let reordered = format!(
        "{{\"target_id\":\"strict\",{}",
        canonical
            .strip_prefix('{')
            .unwrap()
            .replace("\"target_id\":\"strict\",", "")
    );
    let cases = [
        ("leading-space", format!(" {canonical}\n"), 1),
        ("trailing-space", format!("{canonical} \n"), 1),
        ("reordered-fields", format!("{reordered}\n"), 1),
        ("crlf", format!("{canonical}\r\n"), 1),
        ("empty-row", format!("{canonical}\n\n"), 2),
        ("missing-newline", canonical.clone(), 1),
        (
            "unknown-field",
            format!("{{\"unknown\":1,{}\n", canonical.strip_prefix('{').unwrap()),
            1,
        ),
    ];
    for (name, text, line) in cases {
        let path = root.join(format!("{name}.jsonl"));
        fs::write(&path, text.as_bytes()).unwrap();
        integrity(manifest::read_rows(&path), line);
        assert_eq!(
            fs::read(&path).unwrap(),
            text.as_bytes(),
            "{name} was changed"
        );
        eprintln!("verified strict manifest reading refuses {name} and retains its bytes");
    }
}

#[test]
fn earlier_chain_corruption_is_refused_before_append_even_when_the_tail_hash_matches() {
    let path = scratch("whole-chain").join("manifest.jsonl");
    let original = [planned("first"), planned("second"), planned("third")];
    let head = manifest::append_batch(&path, manifest::GENESIS, &original).unwrap();
    let mut rows = manifest::read_rows(&path).unwrap();
    rows[0].expected_title = "Tampered historical evidence".into();
    let corrupted: String = rows
        .iter()
        .map(|row| format!("{}\n", manifest::canonical(row)))
        .collect();
    fs::write(&path, corrupted.as_bytes()).unwrap();
    assert_eq!(
        manifest::head(&rows),
        head,
        "fixture must retain the old tail hash"
    );

    let reason = integrity(manifest::read_rows(&path), 2);
    assert!(reason.contains("prev"), "unexpected failure: {reason}");
    integrity(manifest::append(&path, &head, &planned("fourth")), 2);
    assert_eq!(fs::read(&path).unwrap(), corrupted.as_bytes());
    eprintln!("verified a damaged earlier chain link blocks append despite an unchanged tail hash");
}

#[test]
fn invalid_late_batch_row_preserves_existing_manifest_and_does_not_create_a_new_one() {
    let root = scratch("invalid-batch");
    let path = root.join("existing.jsonl");
    let head = manifest::append(&path, manifest::GENESIS, &planned("existing")).unwrap();
    let before = fs::read(&path).unwrap();
    let good = planned("good-first-in-batch");
    let mut bad = planned("bad-second-in-batch");
    bad.target_id = " ".into();
    let batch = [good, bad];

    integrity(manifest::append_batch(&path, &head, &batch), 2);
    assert_eq!(fs::read(&path).unwrap(), before);
    let missing_parent = root.join("not-created");
    let missing = missing_parent.join("manifest.jsonl");
    integrity(
        manifest::append_batch(&missing, manifest::GENESIS, &batch),
        2,
    );
    assert!(
        !missing_parent.exists(),
        "invalid input created filesystem state"
    );
    eprintln!("verified the whole batch is validated before creating or appending any bytes");
}

#[test]
fn invalid_late_revision_does_not_commit_earlier_rows_in_the_batch() {
    let path = scratch("invalid-revision").join("manifest.jsonl");
    let head = manifest::append(&path, manifest::GENESIS, &planned("existing")).unwrap();
    let before = fs::read(&path).unwrap();
    let good = planned("good-first-in-batch");
    let mut bad = planned("bad-revision");
    bad.revision_of = Some(format!("sha256:{}", "f".repeat(64)));
    let reason = integrity(manifest::append_batch(&path, &head, &[good, bad]), 3);
    assert!(
        reason.contains("revision_of"),
        "unexpected failure: {reason}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(manifest::read_rows(&path).unwrap().len(), 1);
    eprintln!("verified an unresolved revision rejects the full batch without a partial append");
}

#[test]
fn malformed_utf8_is_an_integrity_failure_and_is_retained_on_read_and_append() {
    let path = scratch("utf8").join("manifest.jsonl");
    let head = manifest::append(&path, manifest::GENESIS, &planned("existing")).unwrap();
    let mut damaged = fs::read(&path).unwrap();
    damaged.extend_from_slice(&[0xff, 0xfe, b'\n']);
    fs::write(&path, &damaged).unwrap();

    let reason = integrity(manifest::read_rows(&path), 0);
    assert!(reason.contains("UTF-8"), "unexpected failure: {reason}");
    integrity(manifest::append(&path, &head, &planned("next")), 0);
    assert_eq!(fs::read(&path).unwrap(), damaged);
    eprintln!("verified malformed UTF-8 is classified as integrity failure and never overwritten");
}

#[test]
fn interrupted_final_row_blocks_append_and_retains_the_complete_prefix() {
    let path = scratch("interrupted-row").join("manifest.jsonl");
    let head = manifest::append(&path, manifest::GENESIS, &planned("existing")).unwrap();
    let prefix = fs::read(&path).unwrap();
    let mut damaged = prefix.clone();
    damaged.extend_from_slice(b"{\"target_id\":\"interrupted");
    fs::write(&path, &damaged).unwrap();

    let reason = integrity(manifest::append(&path, &head, &planned("next")), 2);
    assert!(
        reason.contains("missing newline"),
        "unexpected failure: {reason}"
    );
    let retained = fs::read(&path).unwrap();
    assert_eq!(retained, damaged);
    assert!(retained.starts_with(&prefix));
    eprintln!("verified interrupted trailing JSON is preserved and no append hides the damage");
}
