"""BD-0083. Collect real libtest case receipts and bind the four PO groups."""
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
# Empty tuples are positive cases, never an excuse for a missing receipt.
DISCLOSURES = {
    "span_split_toy_filing": (),
    "r1_720_one_year_keeps_bin": (),
    "r1_720_two_years_changes_bin": (),
    "r1_720_passenger_increment_no_change": (),
    "r1_720_outside_scope_no_change": (),
    "r1_755_trackage_rights_720_fixed": ("unit_swap_same_population",),
    "ep724_16_2_3": ("average_of_means",),
    "ep724_run_through_excluded": ("include_run_through",),
    "ep724_partial_week_restatement": ("partial_is_complete",),
    "form71_combined_18_three_records": ("double_count_combined",),
    "form71_attribute_18_to_one_refused": ("attribute_combined_to_primary",),
    "form71_shared_track_reporter": (),
    "form71_weekly_count_empty_daily": (),
    "form71_revision_7_to_9_old_cut_new_cut": ("stale_sum",),
    "form71_mixed_crossing_16": ("freight_only_shortcut",),
    "planted_route_substitution": ("route_for_track",),
    "planted_form55_county": ("county_allocation",),
    "planted_private_price": ("private_price",),
    "byte_identical_real_synthetic_eligibility": ("cache_grants_origin",),
    "rewrap_monitor_outcome_fails": ("real_origin_rewrap",),
    "traces_cover_operator_inputs": (),
}
DRAW_CASES = {
    "PO-GEN-4": ("unrelated_draw_insertion_stable", "slot_recycle_stable"),
    "PO-GEN-5": ("candidate_equation_substitution_refused", "reseeded_renamed_family_refused",
                 "missing_sign_contrast_refused"),
    "PO-GEN-6": ("retry_after_interruption_same_cluster", "duplicate_cluster_material_rejected",
                 "inconclusive_advance_spends", "suppress_difficult_cases_fails",
                 "vacuous_wide_intervals_fails", "replacement_after_failure_rejected",
                 "retired_replay_verifies", "alpha_spending_formula", "replays_add_no_worlds"),
}
CASES = {
    "disclosures": {name: "PO-GEN-3" for name in DISCLOSURES},
    "draws": {name: po for po, names in DRAW_CASES.items() for name in names},
}
HEX = re.compile("[0-9a-f]{64}")
MARKERS = {"disclosures": "BD00831 ", "draws": "BD00832 "}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def closure():
    # Use plan-check's exact ledger, traversal and policy without changing
    # its six registered root beads or invoking any workspace build.
    api = runpy.run_path(str(ROOT / "tools/plan-check/plan_check.py"))
    plan = ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"
    model = api["parse"](plan.read_text(encoding="utf-8"))
    graph = api["bead_graph"](model)
    ancestors = api["ancestors"]
    ids = ancestors(graph, 83, {})
    require({82, 328} <= ids and 83 in ancestors(graph, 330, {}), "missing generator chain")
    forbidden = {k for k, v in model["bead"].items() if v["wp"] in api["RULE34_FORBIDDEN_WPS"]}
    parser = min(forbidden)
    forbidden.update(api["RULE34_FORBIDDEN_BEADS"])
    blocked = []
    for label, bad in (("WP-07", parser), ("BD-0036", 36), ("BD-0305", 305)):
        # Mutate the upstream world producer in memory to test transitivity.
        changed = {**graph, 82: graph[82] | {bad}}
        # Each planted bead can bring its own forbidden predecessors.
        if bad in (forbidden & ancestors(changed, 83, {})):
            blocked.append(label)
    return {"predecessors": sorted(ids), "forbidden": sorted(ids & forbidden),
            "blocked_controls": blocked}


def digest(value):
    return isinstance(value, str) and HEX.fullmatch(value) and value != "0" * 64


def canonical(data):
    return (json.dumps(data, sort_keys=True, ensure_ascii=False, separators=(",", ":")) + "\n").encode()


def write(path, data):
    with path.open("xb") as stream:
        stream.write(canonical(data))


def disclosure(row):
    name, body = row["case"], row["receipt"]
    require(digest(body["seed"]), f"{name}: missing seed")
    require(body["mutants"] == list(DISCLOSURES[name]), f"{name}: planted controls changed")
    require(body["predicate"] and len(body["reports"]) == row["denominator"], f"{name}: support")
    for r in body["reports"]:
        require(r["rows"] and all(digest(r[k]) for k in ("decoder", "table", "batch", "card",
                                                        "admission", "trace_digest")), f"{name}: custody")
        manifest = r["manifest"]
        require(digest(manifest["world"]) and manifest["purpose"] == "Discovery"
                and manifest["unverified"], f"{name}: discovery")
    if name == "traces_cover_operator_inputs":
        traces = body["predicate"]["traces"]
        require(len({t["schema"] for t in traces}) == len(traces) == 13, "missing operator")
        for trace, report in zip(traces, body["reports"], strict=True):
            require(trace["table"] == report["table"] and trace["card"] == report["card"]
                    and trace["trace"] == report["trace_digest"], "trace and decoded report disagree")
    if name == "ep724_16_2_3":
        observed = [[r["hours_x1000"] for r in release["rows"]
                     if "terminal" in r and r["terminal"] is None] for release in body["reports"]]
        require(observed == [[16667], [15000]], "unweighted system dwell survived")


def draws(row):
    name, po, body = row["case"], row["po"], row["receipt"]
    if po in ("PO-GEN-4", "PO-GEN-5"):
        require(body["seed"] == 42 and digest(body["world"]), f"{name}: discovery world")
    if po == "PO-GEN-4":
        pair = body["correlation"]
        num = int(pair["pearson"]["numerator"])
        require(body["customers"] == 12 and pair["paired"] == row["denominator"] == 36
                and num == int(pair["pearson"]["denominator"])
                and num > 0 and digest(pair["before"]) and pair["before"] == pair["after"], name)
        require(body["slot_reused"] is (name == "slot_recycle_stable") and len(body["extra"]) == 1, name)
    elif po == "PO-GEN-5":
        expected = {
            "candidate_equation_substitution_refused":
                (["equation", "parameters", "implementation", "review", "use"], 1),
            "reseeded_renamed_family_refused": (["repeat", "rename", "refit", "reseed"], 1),
            "missing_sign_contrast_refused":
                (["no response", "same sign", "different task", "different disclosure"], 2),
        }
        controls, count = expected[name]
        rejected = body["refused_eligible"]
        require(row["denominator"] == 2 and sorted(rejected) == sorted([c, count] for c in controls),
                f"{name}: eligible family counts")
        if name == "missing_sign_contrast_refused":
            require(body["omitted_eligible"] == 1, f"{name}: omitted sign")
    elif name in ("suppress_difficult_cases_fails", "vacuous_wide_intervals_fails"):
        control, fault = body["control"], body["fault"]
        require(control["issuance_ok"] is True and control["useful"] is True
                and control["support"]["worlds"] == row["denominator"] == 32
                and control["support"] == fault["support"], f"{name}: unpaired control")
        suppression = name == "suppress_difficult_cases_fails"
        require(fault["issuance_ok"] is (not suppression) and fault["useful"] is suppression
                and fault["issued"] == (16 if suppression else 32), name)
        require(fault["conditional"] == [fault["hits"], fault["issued"]]
                and fault["eligible_coverage"] == [fault["hits"], row["denominator"]], name)
    else:
        if name == "replays_add_no_worlds":
            require(body["seeds"] == [42, 43] and row["denominator"] == 1
                    and body["replays"] == {"episodes": 3, "worlds": 1, "groups": 1}
                    and body["lineage"] == {"episodes": 4, "worlds": 2, "groups": 1}, name)
        else:
            require(body["seed_byte"] == 47 and body["rotation_byte"] == 23, name)
        require(digest(body["before"]) and digest(body["after"]), f"{name}: missing anchors")
        fixed = name in ("retry_after_interruption_same_cluster", "replacement_after_failure_rejected",
                         "retired_replay_verifies")
        require((body["before"] == body["after"]) == fixed, f"{name}: ledger transition")
        if name == "alpha_spending_formula":
            require(body["requests"] == row["denominator"] == 1000 and body["spent"] == [50, 1001], name)


def evaluate(step, log, exit_code):
    expected = CASES[step]
    lines = log.decode("utf-8", errors="replace").splitlines()
    marker = MARKERS[step]
    rows = []
    summary = re.compile(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;.*")
    totals = [int(m[1]) for line in lines if (m := summary.fullmatch(line))]
    errors = []
    names = set()
    for number, line in enumerate(lines, 1):
        if not line.startswith(marker):
            continue
        name = f"line {number}"
        try:
            row = json.loads(line[len(marker):])
            name = row["case"]
            require(name in expected and name not in names, f"unregistered or duplicate case {name}")
            require(row["po"] == expected[name] and digest(row["digest"]), f"{name}: wrong PO or digest")
            require(type(row["denominator"]) is int and row["denominator"] > 0, f"{name}: denominator")
            require(isinstance(row["receipt"], dict), "missing receipt")
            require(not row.get("survivors") and not row["receipt"].get("survivors"), f"{name}: survivor")
            (disclosure if step == "disclosures" else draws)(row)
            names.add(name)
            rows.append(row)
        except (KeyError, TypeError, ValueError, IndexError, OverflowError) as error:
            errors.append(f"{name}: {error}")
    if exit_code or totals != [len(expected)] or sum(s.startswith("test result:") for s in lines) != 1:
        errors.append(f"required {len(expected)} unfiltered passes, summaries={totals}, exit={exit_code}")
    errors.extend(f"missing {name}" for name in sorted(set(expected) - names))
    return sorted(rows, key=lambda row: row["case"]), errors


def binary(step):
    variable, package, target = {
        "disclosures": ("FRR_GEN_DISCLOSURES_BIN", "xtask", "gen_disclosures"),
        "draws": ("FRR_GEN_DRAWS_BIN", "frr-gen", "draws"),
    }[step]
    if os.environ.get(variable):
        path = Path(os.environ[variable]).resolve(strict=True)
        require(path.is_file() and os.access(path, os.X_OK), f"{variable} is not executable")
        return path
    debug = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug"
    # Cargo can place the executable in the per-package build directory.
    # A hard link to the same inode is one build, two feature sets are not.
    files = []
    for pattern in (f"deps/{target}-*", f"build/{package}/*/out/{target}-*"):
        for path in debug.glob(pattern):
            if (re.fullmatch(target + "-[0-9a-f]+", path.name) and path.is_file()
                    and os.access(path, os.X_OK) and not any(path.samefile(f) for f in files)):
                files.append(path)
    require(len(files) == 1, f"set {variable} to the single built {target} test executable")
    return files[0].resolve(strict=True)


def anchors(rows):
    return {r["case"]: [r["receipt"]["before"], r["receipt"]["after"]]
            for r in rows if r["receipt"].get("before")}


def average_plant(log, exit_code, rows):
    return (exit_code == 101 and set(DISCLOSURES) - {r["case"] for r in rows} == {"ep724_16_2_3"}
            and log.count(b"MUTANT_ACTIVATED: average_of_means (system 15000 ") == 1
            and b"system dwell must weight eligible visits" in log
            and b"left: 15000" in log and b"right: 16667" in log
            and b"test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;" in log)


def executable_digest(program):
    hasher = sha256()
    with program.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1 << 20), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def battery(step):
    program = binary(step)
    binary_hash = executable_digest(program)
    run = subprocess.run([program, "--test-threads=1", "--nocapture"], cwd=ROOT,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
    log = run.stdout
    with Path(f"{step}.log").open("xb") as capture:
        capture.write(log)
    rows, errors = evaluate(step, log, run.returncode)
    payload = Path(f"{step}-cases.json")
    write(payload, rows)
    report = {
        "reality": "no-claim", "binary_exit": run.returncode, "cases": len(rows),
        "binary_sha256": binary_hash,
        "log_sha256": sha256(log).hexdigest(), "case_file": payload.name,
        "case_sha256": sha256(payload.read_bytes()).hexdigest(), "errors": errors,
        "receipts": {row["case"]: row["digest"] for row in rows},
    }
    if step == "disclosures":
        report["claim_type"] = "disclosure"
        report["average_plant"] = average_plant(log, run.returncode, rows)
    else:
        report["ledger"] = anchors(rows)
    write(Path(f"{step}.json"), report)
    if errors:
        print(errors, file=sys.stderr)
        print(log.decode("utf-8", errors="replace")[-3000:], file=sys.stderr)


def replay(step, directory):
    raw = (directory / f"{step}.json").read_bytes()
    report = json.loads(raw)
    payload = (directory / f"{step}-cases.json").read_bytes()
    log = (directory / f"{step}.log").read_bytes()
    rows, errors = evaluate(step, log, report["binary_exit"])
    require(errors == report["errors"] and len(rows) == report["cases"], f"{step}: inconsistent results")
    require(report["log_sha256"] == sha256(log).hexdigest() and canonical(rows) == payload
            and sha256(payload).hexdigest() == report["case_sha256"], f"{step}: evidence changed")
    require(report["receipts"] == {row["case"]: row["digest"] for row in rows}, "changed receipt")
    require(digest(report["binary_sha256"]) and report["reality"] == "no-claim"
            and report["case_file"] == f"{step}-cases.json", f"{step}: metadata")
    return report, rows, log, "sha256:" + sha256(raw).hexdigest()


def checked_rows(step):
    report, rows, _, _ = replay(step, Path("."))
    require(not report["errors"], f"{step}: failed cases")
    if step == "disclosures":
        require(report["claim_type"] == "disclosure" and report["average_plant"] is False, step)
    else:
        require(report["ledger"] == anchors(rows) and len(report["ledger"]) == 7, "ledger mismatch")
    return report["case_sha256"], rows


def verify_average(directory, binary_hash):
    """The producer exits normally. Only the weighted-mean assertion should fail."""
    report, rows, log, pin = replay("disclosures", directory)
    require(report["claim_type"] == "disclosure" and report["binary_sha256"] == binary_hash
            and report["average_plant"] is True and average_plant(log, report["binary_exit"], rows),
            "wrong EP 724 failure or executable")
    require(report["errors"] == ["required 21 unfiltered passes, summaries=[], exit=101",
                                 "missing ep724_16_2_3"] and len(rows) == 20
            and log.count(b"test result:") == 1 and b"service::ep724_16_2_3" in log,
            "unexpected disclosure failures")
    check = json.loads((directory / "validate_log.json").read_bytes())
    require(check["plan_bead"] == "BD-0083" and check["plan_self_test"] is False
            and check["plan_plant"] == "average_of_means" and check["exit_code"] == 2
            and check["verdict"]["verdict"] == "Valid" and check["verdict"]["met"] is False,
            "wrong validation result")
    failed, draws_step, bundle, summary = check["records"]
    require(summary["bead"] == "BD-0083" and summary["denominator"] == 3 and summary["passed"] == 0
            and summary["unexecuted"] == 2 and summary["first_failing"] == "disclosures"
            and summary["failed"] == 1 and summary["faults"] == summary["skipped"] == 0,
            "wrong runner summary")
    for rec, name, verdict, code in ((failed, "disclosures", "fail", 0),
                                     (draws_step, "draws", "unexecuted", None),
                                     (bundle, "bundle", "unexecuted", None)):
        require(rec["tag"] == "artifact_step" and rec["step"] == name and rec["object"] == name + ".json"
                and rec["verdict"] == verdict and rec["child_exit"] == code, f"wrong step {name}")
    require(failed["digest"] == pin and all(failed[k] == v for k, v in report.items()
                                             if k not in ("claim_type", "reality")),
            "disclosure report and runner disagree")


def bundle_groups(inputs):
    groups = {}
    for step, (fixture, rows) in inputs.items():
        require(digest(fixture), "missing fixture digest")
        for row in rows:
            name, po = row["case"], row["po"]
            require(CASES[step].get(name) == po, f"{name}: wrong proof group")
            group = groups.setdefault(po, {"fixture_sha256": fixture, "seeds": [], "cases": {}})
            require(name not in group["cases"], f"duplicate {name}")
            group["cases"][name] = {"denominator": row["denominator"], "receipt": row["digest"]}
            receipt = row["receipt"]
            for key in ("seed", "seed_byte", "rotation_byte", "seeds"):
                if key in receipt:
                    seed = {key: receipt[key]}
                    if seed not in group["seeds"]:
                        group["seeds"].append(seed)
            if "movement_seed" in receipt.get("predicate", {}):
                group["seeds"].append({"movement_seed": receipt["predicate"]["movement_seed"]})
    for po, names in {"PO-GEN-3": DISCLOSURES, **DRAW_CASES}.items():
        require(po in groups and set(groups[po]["cases"]) == set(names)
                and groups[po]["seeds"], f"{po}: missing cases or seeds")
    return groups


def main(step):
    if step == "closure":
        print(json.dumps(closure()))
    elif step in CASES:
        battery(step)
    elif step == "bundle":
        try:
            groups = bundle_groups({step: checked_rows(step) for step in CASES})
            graph = closure()
            require(not graph["forbidden"] and graph["blocked_controls"] == ["WP-07", "BD-0036", "BD-0305"],
                    f"rule 34 violated: {graph}")
            record = {"groups": groups, "closure": graph, "errors": []}
        except (OSError, KeyError, TypeError, ValueError) as error:
            record = {"groups": {}, "closure": {}, "errors": [str(error)]}
        write(Path("bundle.json"), record)
    else:
        raise ValueError(f"unknown disclosure step {step}")


if __name__ == "__main__":
    if sys.argv[1:] and sys.argv[1] == "verify-average":
        try:
            verify_average(Path(sys.argv[2]), executable_digest(binary("disclosures")))
        except (OSError, KeyError, ValueError, TypeError, IndexError) as error:
            sys.exit(f"average_of_means: {error}")
    else:
        main(sys.argv[1])
