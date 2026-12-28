"""BD-0101 group producers. Only the shared harness writes the log."""
import hashlib
import json
import math
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
BEAD = "BD-0101"
GROUPS = {
    "stage-sums": ["stages::po_yard_1_stage_sums_property"],
    "clear-length-reservation": [
        "receiving::po_yard_2_clear_length_every_commit",
        "receiving::po_yard_2_race_one_assigned_held_length_cause",
        "receiving::po_yard_2_grant_valid",
        "receiving::po_yard_2_grant_missing",
        "receiving::po_yard_2_grant_mismatched",
        "po_yard_2_subcut_opposite_sides",
        "po_yard_2_lead_outage_between",
    ],
    "conservation": ["conservation::po_yard_3_" + case for case in (
        "balance", "clipped_car_time", "long_carry_in", "open_arrival",
        "empty_window", "leak_1e5_caught")],
    "block-assignment": ["po_yard_4_assigned_or_overflow_with_cause"],
    "queue-references": ["queues::po_yard_5_" + case for case in (
        "erlang_c_mmc", "pk_mg1", "mgc_reference_margin", "one_fewer_server_flagged",
        "equal_server_control", "reference_links_no_frr_yard",
    )] + ["queues::queue_capacity_order_and_error_atomicity"],
    "ta4-endpoint-filter": [
        "queues::ta4_endpoint_filter_plant_refused",
        "queues::endpoint_inventory_includes_carry_in_and_respects_half_open_edges",
    ],
    "ordered-access": ["access::access_" + case for case in (
        "buried_y_fails", "stage_x_then_y", "opposite_lead_y")],
    "boarding-yard-half": ["boarding::boarding_yard_half_same_tick_order_and_replan"],
}
PHYSICAL = "mut_backdated_trace_only_killed"
MUTATIONS = {
    "mutant-all-at-cut-end": ("mut-all-at-cut-end", ["mut_all_at_cut_end_killed", PHYSICAL]),
    "mutant-backdated-trace": ("mut-backdated-trace-only", [PHYSICAL]),
}
STEPS = [*GROUPS, *MUTATIONS]
TRIALS = {
    "queue-references": ["mm8", "mg1", "flat-receiving", "hump-inspection",
                         "hump-air", "hump-sort", "missing-receiving", "control"],
    "ta4-endpoint-filter": ["endpoint"],
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return "sha256:" + h.hexdigest()


def plan():
    steps = []
    for name in STEPS:
        predicate = "child_exit == 0 && passed == true && len(yard_specs) == 2"
        if name in GROUPS:
            predicate += f" && len(succeeded) == {len(GROUPS[name])} && len(failed) == 0"
        else:
            predicate += ' && mutation.verdict == "Killed" && mutation.activation > 0'
        steps.append(dict(step=name, required=True, kind="artifact_step", object=name + ".json",
                          predicate=predicate, record=["yard_specs", "failed", "trials", "mutation"]))
    return dict(bead=BEAD, steps=steps, breakdown={"tests": GROUPS, "mutants": MUTATIONS})


def check_run(stdout, expected):
    rows = re.findall(r"^test (\S+) \.\.\. (ok|FAILED)$", stdout, re.M)
    require(sorted(n for n, _ in rows) == sorted(expected), "wrong or incomplete libtest roster")
    passed = sorted(n for n, status in rows if status == "ok")
    failed = sorted(n for n, status in rows if status == "FAILED")
    result = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", stdout, re.M)
    require(result == [("FAILED" if failed else "ok", str(len(passed)), str(len(failed)), "0")],
            "inconsistent libtest totals")
    return passed, failed


def check_arm(roster, arm, rows, seed):
    count = roster["count"]
    require(count == 256 and arm["n"] == len(rows) == count, "incomplete TA-4 arm")
    for i, row in enumerate(rows):
        require(row["address"] == (seed | (i << 32)), "wrong replication address")
        require(row["arrivals"] == row["followed"] > 0, "censored or empty cohort")
        require(0 <= row["waiting_at_close"] <= row["unfinished_at_close"] <= row["arrivals"]
                and 0 <= row["positive"] <= row["arrivals"] and row["total_wait"] >= row["positive"],
                "impossible queue counts")
    for output, field in (("arrivals", "arrivals"), ("followed", "followed"),
                          ("open_waits", "waiting_at_close"), ("unfinished", "unfinished_at_close")):
        require(arm[output] == sum(row[field] for row in rows), "inconsistent " + output)
    for name, field, scale in (("wait_seconds", "total_wait", 1000), ("p_wait", "positive", 1)):
        sample = [r[field] / (scale * r["arrivals"]) for r in rows]
        for key, value in (("mean", statistics.mean(sample)), ("se", statistics.stdev(sample) / math.sqrt(count))):
            require(math.isclose(arm[name][key], value, rel_tol=1e-10, abs_tol=1e-12),
                    f"{name} {key} disagrees with retained rows")


def exact_case(label, design, plant):
    """Compute the two closed forms separately from the queue simulation."""
    if label == "mg1":
        require(design == dict(name="flat-inspection", servers=1, per_day=6, law="TwoPoint"),
                "different M/G/1 design")
        # Service is equiprobable at 1.2 and 3.6 hours.
        rate = 6 / 86400
        rho = rate * 8640
        second = (4320**2 + 12960**2) / 2
        return "Pollaczek-Khinchine", rate * second / (2 * (1 - rho)), rho
    if label == "mm8" or (label == "control" and plant != "one_fewer_receiving"):
        require(design == dict(name="hump-receiving", servers=8, per_day=48, law="Exponential"),
                "different M/M/8 design")
        # Normalize the stationary weights directly, independently of the
        # Erlang B recursion in the test binary.
        a = 4.8
        tail = (a**8 / math.factorial(8)) / (1 - a / 8)
        p = tail / (sum(a**k / math.factorial(k) for k in range(8)) + tail)
        return "Erlang-C", p * 8640 / (8 - a), p
    return None


def check_comparison(summary, plant):
    theory = exact_case(summary["arm"], summary["roster"]["design"], plant)
    arms = summary["yard"], summary["reference"]
    observed = summary["theory"]

    def same(actual, expected):
        return math.isclose(actual, expected, rel_tol=1e-10, abs_tol=1e-12)

    def check_pair(actual, left, right):
        require(len(actual) == 2 and same(actual[0], left) and same(actual[1], right),
                "TA-4 interval disagrees with observations")

    sampled = max(120, 0.05 * arms[1]["wait_seconds"]["mean"])
    margin = sampled
    if theory is None:
        require(observed is None, "unexpected closed form on sampled comparison")
    else:
        law, seconds, p = theory
        require(observed is not None and observed["law"] == law
                and same(observed["wait_seconds"], seconds) and same(observed["p_wait"], p),
                "incorrect analytic reference")
        require(observed["checked_starts"] == [arm["arrivals"] for arm in arms],
                "incomplete per-arrival comparisons")
        margin = max(120, 0.05 * seconds)
    require(same(summary["sampled_margin_seconds"], sampled) and same(summary["margin_seconds"], margin),
            "changed TA-4 denominator")
    intervals = []
    covered = True
    for i, (field, key) in enumerate((("wait_seconds", "seconds"), ("p_wait", "probability")), 1):
        a, b = (arm[field] for arm in arms)
        delta = a["mean"] - b["mean"]
        half = 1.66 * math.hypot(a["se"], b["se"])
        lo, hi = delta - half, delta + half
        check_pair(summary[key + "_interval"], lo, hi)
        intervals.append(max(-lo, hi))
        for arm in arms:
            estimate = arm[field]
            half = 3.5 * estimate["se"]
            low, high = estimate["mean"] - half, estimate["mean"] + half
            check_pair(arm[key + "_band"], low, high)
            if theory is not None and not low <= theory[i] <= high:
                covered = False
    seconds_bound, probability_bound = intervals
    probability_ok = probability_bound <= 0.02
    require(summary["sampled_equivalent"] is (probability_ok and seconds_bound <= sampled),
            "incorrect sampled TA-4 verdict")
    require(summary["equivalent"] is (probability_ok and seconds_bound <= margin and covered),
            "incorrect TA-4 verdict")


def check_screen(rows, screen, duration):
    require(len(rows) == len(screen), "missing endpoint samples")
    matched = 0
    def within(x):
        change = abs(x["initial"] - x["final_count"])
        return change <= 2 or change * duration * 50 <= x["car_ms"]

    for row, item in zip(rows, screen):
        require(item["address"] == row["address"], "unmatched endpoint")
        seven = item["seven"]
        require(item["eligible"] == within(seven), "wrong inventory screen")
        if not within(seven) and within(item["eight"]) and seven["final_count"] > seven["initial"]:
            matched += 1
    require(matched > 0, "no growing backlog with an eligible control")
    return matched


def trials(directory, expected, stderr):
    printed = [json.loads(line[4:]) for line in stderr.splitlines() if line.startswith("TA4 ")]
    require(sorted(t["arm"] for t in printed) == sorted(expected), "missing or repeated trial")
    result = {}
    for label in expected:
        path = directory / (label + ".json")
        data = json.loads(path.read_bytes())
        summary = data["summary"]
        require(summary in printed and summary["arm"] == label, "trial does not match test output")
        roster = summary["roster"]
        require(re.fullmatch("[a-f0-9]{64}", summary["roster_digest"]), "no roster digest")
        require(len(roster["seeds"]) == len(set(roster["seeds"])) == 2
                and all(seed & ((1 << 40) - 1) == 0 for seed in roster["seeds"]), "overlapping streams")
        for i, name in enumerate(("yard", "reference")):
            check_arm(roster, summary[name], data[name], roster["seeds"][i])
        check_comparison(summary, os.environ.get("FRR_YARD_PLANT"))
        if label == "endpoint":
            screen = directory / "screen.json"
            summary["matched_growth"] = check_screen(
                data["yard"], json.loads(screen.read_bytes()), roster["duration"])
            summary["screen_sha256"] = digest(screen)
        result[label] = dict(summary, rows_sha256=digest(path), file=str(path))
    return result


def mutation(report, step, revision):
    mid, expected = MUTATIONS[step]
    require(report["schema"] == "frr-mutation-report/1" and report["commit"] == revision,
            "wrong mutation report version or revision")
    def correct_suite(row):
        return (row["package"], row["test"]) == ("xtask", "yard_subcuts")
    baseline, = [b for b in report["baselines"] if correct_suite(b)]
    require(baseline["ok"] is True and baseline["exit_code"] == 0 and baseline["reason"] is None,
            "yard subcut baseline failed")
    row, = [m for m in report["mutants"] if m["id"] == mid]
    require(correct_suite(row) and row["bead"] == BEAD, "wrong mutation target")
    require(row["verdict"] == "Killed" and row["reason"] is None and
            row["exit_code"] == 101 and type(row["activation"]) is int and row["activation"] > 0,
            "no activated test failure")
    require(sorted(row["failed"]) == sorted(row["kills"]) == sorted(expected),
            "wrong discriminating failures")
    return dict(baseline=baseline, mutation=row, host=report["host"])


def produce(step):
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    binary = Path(os.environ["FRR_YARD_TEST_BIN"])
    report = Path(os.environ["FRR_YARD_MUTATION_REPORT"])
    receipt = dict(step=step, commit=revision, binary=digest(binary), passed=False)
    first = None
    if step != STEPS[0]:
        first = json.loads(Path(STEPS[0] + ".json").read_bytes())
        require((first["commit"], first["binary"]) == (revision, receipt["binary"]),
                "source revision or battery changed mid-run")
        receipt["yard_specs"] = first["yard_specs"]
    if step in MUTATIONS:
        receipt["report_sha256"] = digest(report)
        receipt.update(mutation(json.loads(report.read_bytes()), step, revision))
        receipt["passed"] = True
        return receipt

    directory = Path("runs") / step
    directory.mkdir(parents=True)
    cmd = [str(binary), "--exact", "--nocapture", "--test-threads=1",
           "--format", "pretty", "--color", "never", *GROUPS[step]]
    run = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True,
                         env=dict(os.environ, FRR_YARD_OBSERVATIONS=str(directory.resolve())))
    for stream in ("stdout", "stderr"):
        content = getattr(run, stream)
        print(content, end="", file=getattr(sys, stream))
        path = directory / stream
        path.write_text(content)
        receipt[stream] = digest(path)
    receipt["test_exit"] = run.returncode
    succeeded, failed = check_run(run.stdout, GROUPS[step])
    receipt.update(succeeded=succeeded, failed=failed)
    specs = re.findall(r"^YARD_SPEC (\S+) ([a-f0-9]{64})$", run.stderr, re.M)
    require(sorted(k for k, _ in specs) == ["fx-flat-1", "fx-hump-1"], "missing yard identities")
    require(first is None or dict(specs) == first["yard_specs"], "yard specs changed mid-run")
    receipt["yard_specs"] = dict(specs)
    if step in TRIALS:
        receipt["trials"] = trials(directory, TRIALS[step], run.stderr)
    if step == "ta4-endpoint-filter":
        receipt["missing_enrolment"] = (
            'TA-4 missing enrolled replication after observation: "incomplete roster"' in run.stderr)
    receipt["passed"] = run.returncode == 0 and not failed
    return receipt


def main(step):
    if step == "steps":
        print(*STEPS, sep="\n")
    elif step == "plan":
        print(json.dumps(plan()))
    else:
        require(step in STEPS, "unknown group")
        try:
            result = produce(step)
        except (KeyError, ValueError, TypeError) as err:
            result = dict(step=step, passed=False, error=str(err))
            print(f"{step} rejected: {err}", file=sys.stderr)
        with Path(step + ".json").open("x") as f:
            json.dump(result, f, indent=2, allow_nan=False)
        return 0 if result["passed"] else 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
