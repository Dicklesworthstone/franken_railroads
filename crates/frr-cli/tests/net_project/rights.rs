//! BD-0040. Compare the checked workbook against deliberately inadequate network coverage.
use super::{
    admission,
    cases::{self, Grant, hash, pinned},
    filing::{Book, USES, register, source},
    structural::structural_for,
};
use frr_cli::{Context, run_with_rights_parity};
use frr_core::{lane::Taint, quantity::Mm};
use frr_ingest::{BlobRef, CommittedSnapshots, Interpretation, Snapshot, TableDigest};
use frr_net::{
    coverage::{Attribution, RespondentState},
    parity::READ_SCOPE,
    rights::parity::{self, Allocation, FilingPin, ParityRead, Release},
    schema::{NativeKey, SourceKey, SourceMeasureRange},
};
use frr_src::admission::ReadGate;
use serde_json::{Value, json};
use std::cell::Cell;

fn invoke(reader: ParityRead<'_>, args: &[&str], code: u16) -> Value {
    let result = run_with_rights_parity(
        &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &Context {
            cwd: std::env::current_dir().unwrap(),
            state_home: None,
            stdout_tty: false,
            frr_robot: None,
        },
        reader,
    );
    assert_eq!(result.stdout.lines().count(), 1);
    let env: Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(env["event"], "frr.net.rights/1");
    assert_eq!(env["read_scope"], "record");
    assert_eq!(env["reality"], "no-claim");
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert!(!result.stdout.contains("store/staging") && !result.stderr.contains("store/staging"));
    if code == 0 {
        assert_eq!(result.exit, 0, "{env}");
        assert_eq!(env["claim_type"], "Parity");
        assert_eq!(
            env["artifact_digest"],
            format!("blake3:{}", frr_cli::data_digest(&env["data"]))
        );
    } else {
        assert_eq!(env["refusal"]["code"], format!("RC-{code}"), "{env}");
        assert_eq!(result.exit, if (300..400).contains(&code) { 7 } else { 3 });
        for key in [
            "receipt_refs",
            "anchor_before",
            "anchor_after",
            "artifact_digest",
            "claim_type",
        ] {
            assert!(env[key].is_null(), "{key} exposed");
        }
        for key in [
            "report",
            "roster_digest",
            "filing_admission",
            "manifest",
            "projection_receipt",
        ] {
            assert!(env["data"][key].is_null(), "{key} exposed");
        }
    }
    env
}

fn compare(reader: ParityRead<'_>, code: u16) -> Value {
    invoke(
        reader,
        &[
            "net",
            "rights",
            "parity",
            "--r1",
            &reader.filing.snapshot.0.to_string(),
        ],
        code,
    )
}

#[test]
fn exact_filing_and_selected_projection_survive_a_failed_mileage_verdict() {
    let book = Book::new();
    let grant = Grant(Cell::new(true));
    let (set, _) = structural_for(USES);
    let projector = pinned(&set, &grant);
    let ledger = cases::prior();
    let req = book.at(0);
    let release = Release {
        projector: &projector,
        ledger: &ledger,
        request: &req,
        assignments: &[],
    };
    let reader = ParityRead {
        filing: book.pin(),
        roster: &book.roster,
        allocation: &Allocation::default(),
        releases: std::slice::from_ref(&release),
        taint: &Taint::default(),
    };
    let typed = reader.read().unwrap();
    let result = compare(reader, 0);
    let data = &result["data"];
    let digest = typed.projection.digest();
    let version = ledger.version();
    assert_eq!(
        result["anchor_before"],
        format!("{}:{}", version.seq, version.root)
    );
    assert_eq!(result["anchor_before"], result["anchor_after"]);
    assert_eq!(
        result["receipt_refs"],
        json!([format!("blake3:{digest}"), format!("blake3:{}", book.id.0)])
    );
    assert_eq!(data["manifest"]["digest"], json!(set.manifest.id().0));
    assert_eq!(data["manifest"]["verdict"], "StructuralOnly");
    assert_eq!(data["admitted_inputs"], json!(set.admitted.digest().0));
    assert_eq!(data["projection_receipt"], json!(digest));
    assert_eq!(data["filing_admission"], json!(book.id.0));
    assert_eq!(data["filing_interpretation"], json!(book.reading.id().0));
    assert_eq!(data["source_table"], json!(book.reading.canonical.0));
    assert_eq!(data["source_table"], data["compared_table"]);
    assert_eq!(data["roster_digest"], json!(book.roster.authority.digest()));
    assert_eq!(data["admitted"], true);
    let report = &data["report"];
    assert_eq!(report["admitted_narn"], true);
    assert_eq!(report["verdict"], "Fail");
    assert_eq!(
        report["vintage_gap_ms"],
        admission::ADMITTED_AT - 10 - cases::T0
    );
    assert_eq!(report["cells"].as_array().unwrap().len(), 403);
    for (address, cell) in &typed.report.cells {
        let area = match &address.area {
            parity::Area::State(s) => s.clone(),
            other => format!("{other:?}"),
        };
        let found = report["cells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                r["area"] == area
                    && r["line"] == address.line
                    && r["column"] == address.column.to_string()
            })
            .unwrap();
        assert_eq!(found["filed"], json!(cell.filed));
        assert_eq!(
            found["threshold"],
            json!(cell.threshold.map(|v| format!("{v:?}")))
        );
    }
    let missing = Attribution {
        to: RespondentState {
            respondent: "BNSF".into(),
            state: "MT".into(),
        },
        key: SourceKey {
            release: set.lines.clone(),
            key: NativeKey::FraArc(301550),
        },
        range: SourceMeasureRange::new(Mm::new(0), Mm::new(74340)).unwrap(),
        unavailable: true,
    };
    let changed = Release {
        assignments: &[missing],
        ..release
    };
    let adjusted = compare(
        ParityRead {
            releases: &[changed],
            ..reader
        },
        0,
    );
    assert_ne!(adjusted["artifact_digest"], result["artifact_digest"]);
    assert_eq!(adjusted["receipt_refs"], result["receipt_refs"]);
    assert_eq!(
        adjusted["data"]["report"]["unavailable_intervals"],
        json!([{"arc":"FraArc(301550)","from_mm":0,"to_mm":74340}])
    );
    assert_eq!(compare(reader, 0), result);
    grant.0.set(false);
    compare(reader, 302);
    eprintln!(
        "403 filed cells, a failed parity verdict, one 74340 mm coverage residual, exact release receipts and current authorization checked"
    );
}

#[test]
fn no_fallback_for_an_unreadable_filing_or_a_mixed_comparison() {
    let book = Book::new();
    let grant = Grant(Cell::new(true));
    let (set, _) = structural_for(USES);
    let projector = pinned(&set, &grant);
    let ledger = cases::prior();
    let req = book.at(1);
    let candidate = |request| Release {
        projector: &projector,
        ledger: &ledger,
        request,
        assignments: &[],
    };
    let reader = ParityRead {
        filing: book.pin(),
        roster: &book.roster,
        allocation: &Allocation::default(),
        releases: &[candidate(&req)],
        taint: &Taint::default(),
    };
    for key in [
        "fixture:bnsf-2025-v1",
        "fixture:bnsf-2025-double-canada",
        &set.lines.snapshot.0.to_string(),
    ] {
        invoke(reader, &["net", "rights", "parity", "--r1", key], 302);
    }
    invoke(reader, &["net", "rights", "query"], 302);
    compare(
        ParityRead {
            releases: &[],
            ..reader
        },
        250,
    );
    let early = book.at(-1);
    compare(
        ParityRead {
            releases: &[candidate(&early)],
            ..reader
        },
        250,
    );
    compare(
        ParityRead {
            releases: &[candidate(&req), candidate(&req)],
            ..reader
        },
        250,
    );
    let later = book.at(2);
    assert!(matches!(
        ParityRead {
            releases: &[candidate(&req), candidate(&later)],
            ..reader
        }
        .read(),
        Err(parity::ReadFault::Project(
            frr_net::project::ProjectFault::ReleaseMismatch
        ))
    ));
    let another = frr_net::schema::Ledger::empty(hash(b"other twin"));
    compare(
        ParityRead {
            releases: &[
                candidate(&req),
                Release {
                    ledger: &another,
                    ..candidate(&req)
                },
            ],
            ..reader
        },
        250,
    );
    let mut different = pinned(&set, &grant);
    different.carrier.cut = frr_core::ids::EvidenceCutId::from_digest(hash(b"other cut"));
    compare(
        ParityRead {
            releases: &[
                candidate(&req),
                Release {
                    projector: &different,
                    ..candidate(&req)
                },
            ],
            ..reader
        },
        250,
    );
    let taint = Taint::new(Default::default(), true, Default::default());
    compare(
        ParityRead {
            taint: &taint,
            ..reader
        },
        330,
    );
    let test_filing = |filing, code| {
        compare(ParityRead { filing, ..reader }, code);
    };
    test_filing(
        FilingPin {
            path: "store/staging/r1",
            ..book.pin()
        },
        306,
    );
    let absent = CommittedSnapshots::default();
    test_filing(
        FilingPin {
            store: &absent,
            ..book.pin()
        },
        250,
    );
    let mut gate = ReadGate::default();
    let wrong_scope = register(&mut gate, book.reading.clone(), &[READ_SCOPE], book.known);
    let late = register(
        &mut gate,
        book.reading.clone(),
        &[parity::READ_SCOPE],
        later.as_of.cutoff(),
    );
    let premature = register(
        &mut gate,
        book.reading.clone(),
        &[parity::READ_SCOPE],
        book.at(-2).as_of.cutoff(),
    );
    let mut bad = book.reading.clone();
    bad.canonical = TableDigest(hash(b"sibling bytes"));
    let sibling = register(&mut gate, bad, &[parity::READ_SCOPE], book.known);
    for (id, code) in [
        (wrong_scope, 306),
        (late, 250),
        (premature, 250),
        (sibling, 250),
    ] {
        compare(
            ParityRead {
                filing: FilingPin {
                    gate: &gate,
                    admission: id,
                    ..book.pin()
                },
                ..reader
            },
            code,
        );
    }
    for missing in USES {
        let remaining: Vec<_> = USES.iter().copied().filter(|s| s != missing).collect();
        let (one, _) = structural_for(&remaining);
        let restricted = pinned(&one, &grant);
        compare(
            ParityRead {
                releases: &[Release {
                    projector: &restricted,
                    ..candidate(&req)
                }],
                ..reader
            },
            306,
        );
    }
    let mut stale = Book::new().roster;
    stale.revision = hash(b"superseded");
    compare(
        ParityRead {
            roster: &stale,
            ..reader
        },
        250,
    );
    eprintln!(
        "denied aliases, query, staging, changed grant, table, clock, twin, roster, cut, ambiguous capture and each missing network use"
    );
}

#[test]
fn committed_but_unparseable_r1_fails_before_comparison() {
    let book = Book::new();
    let mut manifest = source::filing().manifest().clone();
    let broken = b"broken workbook fixture";
    manifest.raw = vec![BlobRef::for_bytes(broken)];
    let mut store = CommittedSnapshots::default();
    let snapshot = store
        .commit(Snapshot::seal(manifest), &source::Raw(broken))
        .unwrap();
    let mut gate = ReadGate::default();
    let admission = register(
        &mut gate,
        Interpretation {
            snapshot,
            ..book.reading.clone()
        },
        &[parity::READ_SCOPE],
        book.known,
    );
    let grant = Grant(Cell::new(true));
    let (set, _) = structural_for(USES);
    let reader = ParityRead {
        filing: FilingPin {
            store: &store,
            gate: &gate,
            snapshot,
            admission,
            ..book.pin()
        },
        roster: &book.roster,
        allocation: &Allocation::default(),
        taint: &Taint::default(),
        releases: &[Release {
            projector: &pinned(&set, &grant),
            ledger: &cases::prior(),
            request: &book.at(0),
            assignments: &[],
        }],
    };
    let env = compare(reader, 275);
    assert!(!env.to_string().contains("broken workbook"));
    grant.0.set(false);
    compare(reader, 302);
    eprintln!(
        "only authorized malformed filing reached the parser, no raw bytes in either refusal"
    );
}
