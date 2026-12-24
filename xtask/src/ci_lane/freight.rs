//! The two reference lanes already run unfiltered libtest. Account for the
//! original freight cases from that output; never re-run a convenient subset.
use crate::ledger::sha256_hex;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) const SCRIPT: &str = "e2e/m1_freight_journey.sh";

const REQUIRED: [&str; 4] = [
    "test-debug",
    "test-release",
    "freight-journey-debug",
    "freight-journey-release",
];

/// Focused diagnostic reports can cover one check. Once a run includes the
/// workspace pair or any freight step, require both profiles on both hosts.
pub(super) fn enrolled(report: &super::LaneReport) -> bool {
    let has = |name: &str| report.steps.iter().any(|step| step.name == name);
    (has(REQUIRED[0]) && has(REQUIRED[1])) || has(REQUIRED[2]) || has(REQUIRED[3])
}

pub(super) fn check_profile_coverage(report: &super::LaneReport, blocking: &mut Vec<String>) {
    for name in REQUIRED {
        let mut found = report.steps.iter().filter(|step| step.name == name);
        if !found
            .next()
            .is_some_and(|s| s.status != super::StepStatus::SlotEmpty && s.exit_code.is_some())
            || found.next().is_some()
        {
            blocking.push(format!(
                "lane `{}` must execute `{name}` exactly once for freight coverage",
                report.lane
            ));
        }
    }
}

// Exact registry from 3cb3260. New tests are reported separately.
const ORIGINAL: &[(&str, &[&str])] = &[
    (
        "run_freight_handling_costs",
        &[
            "only_completed_work_earns_cost_and_incoming_jobs_are_not_counted_twice",
            "queue_capacity_changes_completion_but_only_work_time_enters_the_hourly_charge",
            "deferred_onward_terminal_work_is_included_once_after_its_actual_completion",
            "uncontracted_foreign_and_explicitly_free_work_have_distinct_scopes",
            "recorded_operating_costs_add_terminal_payables_to_actual_crew_pay",
            "terminal_payables_close_at_completion_and_settle_only_with_explicit_cash",
            "invalid_terminal_contracts_refuse_before_work_or_checkpoint_publication",
        ],
    ),
    (
        "freight_fuel",
        &[
            "named_power_burns_actual_head_time_and_reuses_one_conserved_tank",
            "fuel_shortage_refuses_the_actual_entry_without_poisoning_an_earlier_prefix",
            "refuelling_requires_the_actual_pad_and_an_unheld_locomotive",
            "buying_and_burning_fuel_do_not_move_cash_until_the_supplier_payment",
            "meter_partitions_preserve_fractional_stock_value_and_checkpoint_replay",
            "unknown_purchase_basis_keeps_quantities_and_exposes_an_incomplete_cost",
            "a_management_close_meters_moving_heads_and_assigns_each_issue_to_one_period",
            "fuel_crew_and_contracted_handling_share_one_operating_cost_projection",
            "empty_engine_cannot_refuel_at_its_future_loaded_origin",
        ],
    ),
    (
        "freight_empty_fuel",
        &[
            "original_lots_and_fractional_stock_span_empty_transfers_and_loaded_freight",
            "empty_prefix_hides_future_seed_stock_and_checkpoint_resume_matches_full_run",
            "future_empty_fuel_shortage_preserves_earlier_prefix_and_refuses_actual_entry",
            "refuel_between_phases_uses_actual_carried_location_and_empty_only_pad_is_real",
        ],
    ),
    (
        "run_freight_empty_crews",
        &[
            "empty_crews_continue_into_loaded_work_without_erasing_history_or_double_pay",
            "empty_crew_waiting_transport_and_independent_evidence_use_the_same_board",
        ],
    ),
    (
        "run_freight_empty_power",
        &["one_named_fleet_survives_empty_transfer_loading_waiting_and_resume"],
    ),
];

#[derive(Default)]
struct Group<'a> {
    results: Vec<(&'a str, &'a str)>,
    declared: Option<usize>,
    summary: Option<&'a str>,
}

fn groups(text: &str) -> Vec<Group<'_>> {
    let mut sections = Vec::new();
    let mut active = None;
    for line in text.lines().map(str::trim) {
        if let Some(count) = line
            .strip_prefix("running ")
            .and_then(|s| s.strip_suffix(" tests").or_else(|| s.strip_suffix(" test")))
            .and_then(|n| n.parse().ok())
        {
            sections.push(Group {
                declared: Some(count),
                ..Group::default()
            });
            active = sections.last_mut();
        } else if let Some(group) = &mut active {
            if let Some(result) = line.strip_prefix("test result: ") {
                group.summary = Some(result);
                active = None;
            } else if let Some((name, status)) = line
                .strip_prefix("test ")
                .and_then(|s| s.rsplit_once(" ... "))
            {
                group.results.push((name, status));
            }
        }
    }
    sections
}

fn account(profile: &str, stdout: &str, stderr: &str) -> Value {
    let mut sections = groups(stdout);
    sections.extend(groups(stderr));
    let mut suites = Vec::new();
    let mut passed = 0;
    let mut complete = true;
    for &(suite, required) in ORIGINAL {
        let source = format!("tests/{suite}.rs (");
        // Cargo prints the integration-test binary either in the classic
        // `<profile>/deps/<suite>-<hash>` layout or, with the build-dir layout
        // the 1.100 toolchain uses, as `<profile>/build/xtask/<hash>/out/<suite>-<hash>`.
        let deps = format!("/{profile}/deps/{suite}-");
        let built = format!("/{profile}/build/xtask/");
        let out = format!("/out/{suite}-");
        let binaries: Vec<_> = stderr
            .lines()
            .chain(stdout.lines())
            .map(str::trim)
            .filter(|line| {
                line.starts_with("Running ")
                    && line.contains(&source)
                    && (line.contains(&deps) || (line.contains(&built) && line.contains(&out)))
            })
            .collect();
        let matching: Vec<_> = sections
            .iter()
            .filter(|g| g.results.iter().any(|(name, _)| required.contains(name)))
            .collect();
        let mut outcomes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut additions = Vec::new();
        for group in &matching {
            for &(name, status) in &group.results {
                if required.contains(&name) {
                    outcomes.entry(name).or_default().push(status);
                } else {
                    additions.push((name, status));
                }
            }
        }
        let mut missing = Vec::new();
        let mut duplicate = Vec::new();
        let mut failed = Vec::new();
        let mut ignored = Vec::new();
        let mut ok = 0;
        for &name in required {
            match outcomes.get(name).map(Vec::as_slice) {
                None => missing.push(name),
                Some(["ok"]) => ok += 1,
                Some([value]) if value.starts_with("ignored") => ignored.push(name),
                Some([_]) => failed.push(name),
                _ => duplicate.push(name),
            }
        }
        let summary = matching.first().and_then(|g| g.summary);
        let filtered = summary.and_then(|s| {
            s.split(';').find_map(|item| {
                item.trim()
                    .strip_suffix(" filtered out")?
                    .parse::<usize>()
                    .ok()
            })
        });
        let counts_match = matching
            .first()
            .is_some_and(|g| g.declared == Some(g.results.len()));
        let met = binaries.len() == 1
            && matching.len() == 1
            && counts_match
            && ok == required.len()
            && filtered == Some(0);
        complete &= met;
        passed += ok;
        suites.push(json!({
            "suite":suite, "original":required, "passed":ok, "outcomes":outcomes,
            "missing":missing, "duplicate":duplicate, "failed":failed, "ignored":ignored,
            "added":additions, "binaries":binaries, "sections":matching.len(), "summary":summary,
            "filtered":filtered,"met":met
        }));
    }
    json!({"met":complete && passed == 23, "passed":passed, "suites":suites,
           "stdout_sha256":sha256_hex(stdout.as_bytes()),"stderr_sha256":sha256_hex(stderr.as_bytes())})
}

/// Bind each operator run to the workspace command that just executed in
/// this process. No filesystem search for earlier green reports.
pub(super) struct Profiles<'a> {
    commit: &'a str,
    lane: &'a str,
    results: BTreeMap<&'static str, String>,
}

impl<'a> Profiles<'a> {
    pub(super) fn new(commit: &'a str, lane: &'a str) -> Self {
        Self {
            commit,
            lane,
            results: BTreeMap::new(),
        }
    }

    pub(super) fn observe(
        &mut self,
        step: &str,
        command: &str,
        exit: i32,
        stdout: &str,
        stderr: &str,
    ) {
        let profile = match step {
            "test-debug" => "debug",
            "test-release" => "release",
            _ => return,
        };
        let data = json!({
            "commit":self.commit,"lane":self.lane,"profile":profile, "command":command,
            "workspace_exit":exit,"originals":account(profile, stdout, stderr)
        });
        self.results.insert(profile, data.to_string());
    }

    pub(super) fn take(&mut self, profile: &str) -> String {
        self.results.remove(profile).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(profile: &str) -> (String, String) {
        let mut out = String::new();
        let mut err = String::new();
        for &(suite, names) in ORIGINAL {
            err.push_str(&format!(
                "     Running tests/{suite}.rs (target/{profile}/deps/{suite}-abcd)\n"
            ));
            out.push_str(&format!("running {} tests\n", names.len() + 1));
            for name in names {
                out.push_str(&format!("test {name} ... ok\n"));
            }
            out.push_str("test additional ... ok\n");
            out.push_str(&format!("test result: ok. {} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s\n", names.len()+1));
        }
        (out, err)
    }

    #[test]
    fn roster_missing_is_red() {
        let (out, err) = control("debug");
        let reference = account("debug", &out, &err);
        assert_eq!(reference["met"], true);
        assert_eq!(reference["passed"], 23);
        assert_eq!(
            reference["suites"][0]["added"],
            json!([["additional", "ok"]])
        );
        let names = ORIGINAL[0].1;
        let row = format!("test {} ... ok\n", names[0]);
        for (text, diagnosis) in [
            (out.replace(&row, ""), "missing"),
            (out.replace(names[0], names[1]), "duplicate"),
            (
                out.replace(&row, &format!("test {} ... ignored\n", names[0])),
                "ignored",
            ),
            (
                out.replace(&row, &format!("test {} ... FAILED\n", names[0])),
                "failed",
            ),
        ] {
            let altered = account("debug", &text, &err);
            eprintln!(
                "roster diagnosis {diagnosis}: {}",
                altered["suites"][0][diagnosis]
            );
            assert_eq!(altered["met"], false);
            assert_eq!(altered["suites"][0][diagnosis].as_array().unwrap().len(), 1);
        }
        let filtered = account("debug", &out.replacen("0 filtered", "1 filtered", 1), &err);
        assert_eq!(filtered["suites"][0]["filtered"], 1);
        assert_eq!(filtered["met"], false);
        assert_eq!(account("debug", &out, "")["met"], false);
        assert_eq!(account("release", &out, &err)["met"], false);
        assert_eq!(account("debug", &out, &err.repeat(2))["met"], false);
        assert_eq!(account("debug", &out.repeat(2), &err)["met"], false);
    }

    /// The lane's real cargo output (CI run 51629359823, toolchain 1.100.0) names
    /// `target/debug/build/xtask/<hash>/out/freight_fuel-<hash>`; the deps-only
    /// match left every suite with zero binaries, so freight-journey was red on
    /// both profiles even with all 23 originals passing.
    #[test]
    fn build_dir_layout_binds_to_its_profile() {
        for profile in ["debug", "release"] {
            let (out, err) = control(profile);
            let mut built = err;
            for &(suite, _) in ORIGINAL {
                built = built.replace(
                    &format!("target/{profile}/deps/{suite}-abcd"),
                    &format!("target/{profile}/build/xtask/abcd/out/{suite}-abcd"),
                );
            }
            assert!(
                !built.contains("/deps/"),
                "fixture still uses deps: {built}"
            );
            let reference = account(profile, &out, &built);
            eprintln!(
                "build-dir layout {profile}: {}",
                reference["suites"][0]["binaries"]
            );
            assert_eq!(reference["met"], true);
            assert_eq!(reference["passed"], 23);
            let other = if profile == "debug" {
                "release"
            } else {
                "debug"
            };
            assert_eq!(account(other, &out, &built)["met"], false);
            let foreign = built.replace("/build/xtask/", "/build/frr-kernel/");
            assert_eq!(account(profile, &out, &foreign)["met"], false);
            assert_eq!(account(profile, &out, &built.repeat(2))["met"], false);
        }
    }
}
