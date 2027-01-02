//! BD-0039. Exercise both granted uses on captured features with test
//! admissions. No live reader, publication permission or release gate.
use super::{
    cases::{Grant, pinned, prior, request},
    structural,
};
use frr_cli::{Context, CoverageRead, data_digest, run_with_coverage};
use frr_core::{lane::Taint, quantity::Mm};
use frr_ingest::narn_replay::NarnMirror;
use frr_net::{
    coverage::{self, Attribution, COUNTRIES, NET_CLASSES, RespondentState, country_code},
    parity::{NarnProjector, READ_SCOPE},
    schema::{Level, NativeKey, ProjectionRequest, SourceKey, SourceMeasureRange},
};
use serde_json::{Value, json};
use std::cell::Cell;

const USES: &[&str] = &[READ_SCOPE, coverage::READ_SCOPE];
const ALL: &[&str] = &["net", "coverage", "--countries", "US,CA,MX"];

fn invoke(
    p: &NarnProjector<'_>,
    req: &ProjectionRequest,
    allocations: &[Attribution],
    words: &[&str],
    expected: u16,
) -> Value {
    let ledger = prior();
    let before = ledger.version();
    let result = run_with_coverage(
        &words.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &Context {
            cwd: std::env::current_dir().unwrap(),
            state_home: None,
            stdout_tty: false,
            frr_robot: None,
        },
        CoverageRead {
            projector: p,
            ledger: &ledger,
            record: req,
            parents: &[],
            assignments: allocations,
        },
    );
    assert_eq!(before, ledger.version());
    assert_eq!(result.stdout.lines().count(), 1);
    assert!(!result.stdout.contains("store/staging"));
    assert!(!result.stderr.contains("store/staging"));
    let env: Value = serde_json::from_str(&result.stdout).unwrap();
    let data = &env["data"];
    assert_eq!(env["data_digest"], data_digest(data));
    assert_eq!(env["reality"], "no-claim", "{words:?} {env}");
    assert_eq!(env["read_scope"], "record", "{words:?} {env}");
    if expected == 0 {
        assert_eq!(result.exit, 0, "{env}");
        assert_eq!(env["event"], "frr.net.coverage/1");
        assert_eq!(env["claim_type"], "Parity");
        assert_eq!(
            env["artifact_digest"],
            format!("blake3:{}", data_digest(data))
        );
        assert_eq!(data["before"], json!({"root":before.root,"seq":before.seq}));
        assert_eq!(data["after"], data["before"]);
        let anchor = format!("{}:{}", before.seq, before.root);
        assert_eq!(env["anchor_before"], anchor);
        assert_eq!(env["anchor_after"], anchor);
        let projection = data["projection_receipt"].as_str().unwrap();
        let parity = data["parity"]["receipt"].as_str().unwrap();
        assert_ne!(projection, parity);
        assert_eq!(
            env["receipt_refs"],
            json!([format!("blake3:{projection}"), format!("blake3:{parity}")])
        );
        assert!(
            !env["receipt_refs"]
                .as_array()
                .unwrap()
                .contains(&env["artifact_digest"])
        );
        assert_eq!(data["served"], true);
        assert_eq!(data["admitted"], true);
    } else {
        assert_eq!(
            env["refusal"]["code"],
            format!("RC-{expected}"),
            "{words:?} {env}"
        );
        assert_eq!(
            result.exit,
            if (300..400).contains(&expected) { 7 } else { 3 }
        );
        assert!(env["artifact_digest"].is_null() && env["claim_type"].is_null());
        for field in ["anchor_before", "anchor_after", "receipt_refs"] {
            assert!(env.get(field).is_none(), "{words:?} exposed {field}");
        }
        for field in [
            "rows",
            "residuals",
            "manifest",
            "projection_receipt",
            "parity",
        ] {
            assert!(data[field].is_null(), "{env}");
        }
    }
    env
}

#[test]
fn three_countries_bind_the_issued_pair_and_preserve_structural_ceiling() {
    let (set, store) = structural::structural_for(USES);
    let mirror = NarnMirror::read(&store, set.lines.snapshot).unwrap();
    let grant = Grant(Cell::new(true));
    let mut p = pinned(&set, &grant);
    p.mirror = Some(&mirror);
    let req = request();
    let (report, replay) = p.coverage(&prior(), &req, &[], &[]).unwrap();
    let env = invoke(&p, &req, &[], ALL, 0);
    let data = &env["data"];
    assert_eq!(data["manifest"]["digest"], json!(set.manifest.id().0));
    assert_eq!(
        data["manifest"]["coherence"],
        json!(set.manifest.coherence.0)
    );
    for (role, binding) in &set.admitted.members {
        let member = &data["manifest"]["members"][format!("{role:?}")];
        assert_eq!(member["admission"], json!(binding.admission.0));
        assert_eq!(member["interpretation"], json!(binding.interpretation.0));
        assert_eq!(member["snapshot"], binding.snapshot.unwrap().0.to_string());
    }
    let receipt = report.projection.unwrap();
    assert_eq!(data["projection_receipt"], json!(receipt.digest()));
    assert_eq!(data["parity"]["receipt"], json!(replay.receipt().digest()));
    assert_eq!(data["parity"]["feature_root"], json!(mirror.digest()));
    assert_eq!(data["parity"]["features"], 18);
    assert_eq!(data["rows"].as_object().unwrap().len(), 3);
    let mut total = 0;
    for country in COUNTRIES {
        let row = &data["rows"][country_code(country)];
        let expected = &report.rows[&country];
        assert_eq!(row["support"], "BoundReleaseSet");
        assert_eq!(row["manifest"], data["manifest"]["digest"]);
        assert_eq!(row["coherence"], "StructuralOnly");
        assert_eq!(row["ceiling"], "M0ExactPin");
        assert_eq!(row["admitted_inputs"], json!(set.admitted.digest().0));
        assert_eq!(row["lengths"]["arcs"], expected.lengths.arcs);
        assert_eq!(row["coverage"]["covered_mm"], expected.coverage.covered_mm);
        assert_eq!(row["narn_parity"], "Pass");
        let classes: u64 = NET_CLASSES
            .iter()
            .map(|c| row["by_net"][*c]["covered_mm"].as_u64().unwrap())
            .sum();
        assert_eq!(classes, expected.coverage.source_arc_mm);
        total += classes;
    }
    assert_eq!(total, receipt.coverage.source_arc_mm);
    assert_eq!(total, 25_047_936);
    assert_eq!(data["residuals"], json!([]));
    assert_eq!(data["respondent_assignments"], "Unavailable");
    assert_eq!(data["coverage_scope"], "All");
    assert_eq!(data["rows"]["MX"]["provisional_identity"], true);
    let reordered = ["net", "coverage", "--countries", "MX,US,CA"];
    assert_eq!(
        invoke(&p, &req, &[], &reordered, 0)["artifact_digest"],
        env["artifact_digest"]
    );
    eprintln!(
        "18 captured features, three structural rows, {total} projected mm and separate parity"
    );
}

#[test]
fn lost_link_changes_coverage_and_residuals_even_when_the_raw_replay_passes() {
    let (mut set, store) = structural::structural_for(USES);
    let mirror = NarnMirror::read(&store, set.lines.snapshot).unwrap();
    let grant = Grant(Cell::new(true));
    let req = request();
    let observe = |s: &super::narn_fixture::NarnSet, a: &[Attribution], code| {
        let mut p = pinned(s, &grant);
        p.mirror = Some(&mirror);
        invoke(&p, &req, a, ALL, code)
    };
    let end = set
        .narn
        .arcs
        .iter()
        .find(|a| a.key == 900034)
        .unwrap()
        .length;
    let mut assignment = Attribution {
        to: RespondentState {
            respondent: "fixture-b".into(),
            state: "BJ".into(),
        },
        key: SourceKey {
            release: set.lines.clone(),
            key: NativeKey::FraArc(900034),
        },
        range: SourceMeasureRange::new(Mm::new(0), end).unwrap(),
        unavailable: false,
    };
    let full = observe(&set, std::slice::from_ref(&assignment), 0);
    assert_eq!(end.get(), 439_296);
    assert_eq!(full["data"]["residuals"][0]["unavailable_mm"], 0);
    set.narn
        .carrier
        .links
        .retain(|l| !l.arcs.iter().any(|(k, _)| *k == 900034));
    let omitted = observe(&set, &[assignment.clone(), assignment.clone()], 0);
    let data = &omitted["data"];
    let mx = &data["rows"]["MX"];
    assert_eq!(mx["verdict"], "Fail");
    assert_eq!(mx["narn_parity"], "Pass");
    assert_eq!(mx["disposition"]["fallback"], "UsOnly");
    assert_eq!(data["rows"]["CA"]["disposition"]["kind"], "Omitted");
    assert_eq!(data["coverage_scope"], "UsOnly");
    assert_eq!(
        data["parity"]["feature_root"],
        full["data"]["parity"]["feature_root"]
    );
    assert_eq!(
        data["parity"]["graph_digest"],
        full["data"]["parity"]["graph_digest"]
    );
    assert_ne!(omitted["artifact_digest"], full["artifact_digest"]);
    assert_eq!(omitted["anchor_before"], full["anchor_before"]);
    assert_ne!(omitted["receipt_refs"][0], full["receipt_refs"][0]);
    assert_eq!(data["residuals"].as_array().unwrap().len(), 1);
    let residual = &data["residuals"][0];
    assert_eq!(residual["state"], "BJ");
    assert_eq!(residual["unavailable_mm"], end.get());
    assert_eq!(residual["intervals"], mx["coverage"]["uncovered"]);
    assignment.key.release = set.nodes.clone();
    observe(&set, &[assignment], 250);
    eprintln!(
        "MX 900034 omitted, exact source replay and {} unavailable mm counted once",
        end.get()
    );
}

#[test]
fn coverage_never_falls_back_to_an_excerpt_or_widens_one_grant() {
    let grant = Grant(Cell::new(true));
    let mut req = request();
    for one in [READ_SCOPE, coverage::READ_SCOPE] {
        let (set, mirror) = structural::fixture(&[one], false);
        let mut p = pinned(&set, &grant);
        p.mirror = Some(&mirror);
        invoke(&p, &req, &[], ALL, 306);
    }
    let (set, mirror) = structural::fixture(USES, false);
    let mut p = pinned(&set, &grant);
    invoke(&p, &req, &[], ALL, 250);
    p.mirror = Some(&mirror);
    let full = invoke(&p, &req, &[], ALL, 0);
    assert_eq!(full["data"]["rows"]["US"]["coherence"], "Mixed");
    assert_eq!(full["data"]["rows"]["US"]["narn_parity"], "Pass");
    assert_eq!(full["data"]["coverage_scope"], "Blocked");
    for selection in ["US", "US,CA,MX,US", "US,MX,XX", "fixture:mx-omission"] {
        invoke(
            &p,
            &req,
            &[],
            &["net", "coverage", "--countries", selection],
            620,
        );
    }
    invoke(&p, &req, &[], &["net", "project", "--level", "meso"], 302);
    req.level = Level::Macro;
    invoke(&p, &req, &[], ALL, 620);
    req.level = Level::Meso;
    grant.0.set(false);
    invoke(&p, &req, &[], ALL, 302);
    grant.0.set(true);
    p.pin.lines_path = "store/staging/lines";
    invoke(&p, &req, &[], ALL, 306);
    p.pin.lines_path = "open/narn/lines";
    p.carrier.carrier_taint = Taint::new(Default::default(), true, Default::default());
    invoke(&p, &req, &[], ALL, 330);
    eprintln!(
        "both uses, explicit full set, scope, revocation, staging, exact mirror and lane checked"
    );
}
