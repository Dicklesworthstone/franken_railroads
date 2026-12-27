//! Synthetic merge inputs only. Real runs derive both host fields and every
//! checker field from the lane. Never submit a fixture to an exit review.
use xtask::ci_lane::{self, LaneReport, LaneVerdict, REPORT_SCHEMA, StepRecord, StepStatus, claim};

pub(crate) fn project_host(report: &mut LaneReport) {
    let (os, arch) = match report.lane.as_str() {
        ci_lane::LANE_X86_64_LINUX => ("linux", "x86_64"),
        ci_lane::LANE_AARCH64_MACOS => ("macos", "aarch64"),
        other => panic!("unexpected test lane {other}"),
    };
    report.host.os = os.into();
    report.host.arch = arch.into();
}

pub(crate) fn synthetic_report(
    lane_id: &str,
    commit: &str,
    mut steps: Vec<StepRecord>,
) -> LaneReport {
    let any_red = steps.iter().any(|s| s.status == StepStatus::Red);
    // The required claim step is always appended below.
    let (status, verdict) = if any_red {
        ("red".to_string(), LaneVerdict::Red)
    } else {
        ("green".to_string(), LaneVerdict::Green)
    };
    let args = claim::ARGS
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let command = ci_lane::build_cargo_argv(&args, false).2;
    let evidence = claim::Evidence {
        criterion: "M0.standing.GATE-EPI-7".into(),
        check: "claim_lint".into(),
        lint: "frr-claim::lint/1".into(),
        allowlist: "registries/claim_lint_allowlist.toml".into(),
        allowlist_sha256: xtask::ledger::sha256_hex(include_bytes!(
            "../../../registries/claim_lint_allowlist.toml"
        )),
        manifest_sha256: xtask::ledger::sha256_hex(include_bytes!(
            "../../../fixtures/claim_lint/cases.json"
        )),
        controls: [
            "case1", "case2", "case3", "case6", "case7", "case8", "case10", "case11",
        ]
        .map(str::to_owned)
        .to_vec(),
        files_scanned: 7,
        occurrences: 2,
        findings: 0,
        unused_rows: Vec::new(),
        details: Vec::new(),
    };
    steps.push(StepRecord {
        name: claim::STEP.name.into(),
        command: command.clone(),
        status: StepStatus::Green,
        exit_code: Some(0),
        duration_ms: 10,
        rule_names: vec![],
        failed_tests: vec![],
        owner: None,
    });
    let mut report = LaneReport {
        schema: REPORT_SCHEMA.to_string(),
        commit: commit.to_string(),
        lane: lane_id.to_string(),
        status,
        owners: vec!["BD-0004".to_string()],
        toolchain: ci_lane::ToolchainInfo {
            rustc: "rustc 1.100.0".to_string(),
            cargo: "cargo 1.100.0".to_string(),
        },
        host: ci_lane::HostInfo {
            hostname: "ci-host".to_string(),
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
        },
        allocation: ci_lane::AllocationInfo {
            scheduled_cores: 4,
            source: "available_parallelism".to_string(),
            observed_load_1m: Some(1.0),
            recorded_at: "2026-12-01T00:00:00Z".to_string(),
        },
        steps,
        executions: vec![ci_lane::ExecutionRecord {
            claim_lint: Some(evidence),
            step: claim::STEP.name.into(),
            command,
            started_at: "2026-12-01T00:00:00.000Z".into(),
            ended_at: "2026-12-01T00:00:00.010Z".into(),
            duration_ms: 10,
            exit_code: 0,
            status: StepStatus::Green,
        }],
        infrastructure: ci_lane::InfrastructureInfo {
            runner: "github-actions".to_string(),
            run_id: Some(17),
            run_attempt: Some(1),
            runner_name: None,
            runner_os: None,
            image_os: None,
            via_rch: false,
            rch_version: None,
        },
        verdict,
    };
    project_host(&mut report);
    report
}
