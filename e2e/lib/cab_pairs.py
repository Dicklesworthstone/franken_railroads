"""BDX-0057. Exhaustive whole-envelope exchanges and paired verification cost.

Use only the controls captured by this parent. The reference stays in memory
while every view goes through the complete BDX-0056 verifier.
"""

import itertools
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import tracemalloc

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cab_replay as replay

cab = replay.cab
PAIRS = tuple(itertools.combinations(replay.STEPS, 2))
RUNS = ("primary", "distinct")
WARMUPS = 10
TRIALS = 200
VARIANTS = ("p15", "guarded")
EDGES = ("duplicate", "unexpected", "mixed", "extra_lf", "crlf", "empty", "symlink",
         "at_cap", "over_cap", "incomplete_stderr")
PERCENTILES = (50, 95, 99)


def schedule():
    for phase, count in (("warmup", WARMUPS), ("trial", TRIALS)):
        for index in range(count):
            for variant in VARIANTS if index % 2 == 0 else reversed(VARIANTS):
                yield phase, index, variant


def expected_scope(ref, variant):
    names = set(replay.META) if variant == "guarded" else set(replay.META) - set(replay.EXTRA)
    size = sum(len(raw) for key, raw in ref["files"].items() if key in names or key not in replay.META)
    return dict(stdout=14, stderr=14, metadata=len(names), bytes=size)


def compare_trials(samples, scopes):
    """Missing, reordered, partial and read-free samples cannot support a ratio."""
    rows = {v: [] for v in VARIANTS}
    for key, sample in itertools.zip_longest(schedule(), samples):
        if (not sample or not key or (sample["phase"], sample["index"], sample["variant"]) != key
                or sample["ok"] is not True or sample["scope"] != scopes[key[2]]
                or type(sample["ns"]) is not int or sample["ns"] <= 0):
            return dict(complete=False, target="unverified", collected=len(samples))
        if key[0] == "trial":
            rows[key[2]].append(sample["ns"])
    ranks = {}
    for variant, times in rows.items():
        times.sort()
        ranks[variant] = {f"p{p}": times[(p * len(times) + 99) // 100 - 1] for p in PERCENTILES}
    ratios = {k: ns / ranks["p15"][k] for k, ns in ranks["guarded"].items()}
    met = all(10 * ns <= 11 * ranks["p15"][k] for k, ns in ranks["guarded"].items())
    return dict(complete=True, collected=len(samples), per_variant=TRIALS, warmups_per_variant=WARMUPS,
                nearest_rank_ns=ranks, ratios=ratios, target="met" if met else "missed")


def measure(ref, variant, profile=None):
    run = ref["run"]
    start = time.perf_counter_ns()
    if variant == "p15":
        observed = {}
        result = cab.audit(run, run / "work/state/frr", observed, ref["budget"])
        ok, scope = result == ref["p15"], replay.read_scope(observed)
    else:
        result = replay.verify(run, ref, profile)
        ok, scope = result["ok"], result["scope"]
    return dict(variant=variant, ns=time.perf_counter_ns() - start, scope=scope, ok=ok)


def benchmark(ref):
    scopes = {variant: expected_scope(ref, variant) for variant in VARIANTS}
    samples = [dict(phase=phase, index=i, **measure(ref, variant)) for phase, i, variant in schedule()]
    summary = compare_trials(samples, scopes)
    # Instrument separately so tracking Python allocations does not distort
    # the paired latency comparison. The native bridge is timed in both arms.
    peaks = {}
    for variant in VARIANTS:
        tracemalloc.start()
        try:
            sample = measure(ref, variant)
            peaks[variant] = tracemalloc.get_traced_memory()[1]
        finally:
            tracemalloc.stop()
        replay.require(sample["ok"] and sample["scope"] == scopes[variant], "memory profile scope")
    profile = []
    if summary["target"] == "missed":
        for _ in range(WARMUPS):
            parts = {}
            sample = measure(ref, "guarded", parts)
            replay.require(sample["ok"] and sample["scope"] == scopes["guarded"], "latency profile scope")
            profile.append(parts)
    return dict(summary=summary, samples=samples, run_id=ref["id"], expected_scope=scopes,
                python_peak_bytes=peaks, guarded_profile=profile)


def pair_expectation(left, right, a, b):
    if a == b:
        return dict(equality="equivalent", bad_stdout=[], exit=0)
    return dict(equality="distinct", bad_stdout=[left, right], exit=2)


def exchange(parent, ref, left, right):
    a, b = replay.capture(left), replay.capture(right)
    files = ref["files"]
    expected = pair_expectation(left, right, files[a], files[b])
    name = left + "--" + right
    run = replay.view(parent / name, ref, {a: files[b], b: files[a]})
    start = time.perf_counter_ns()
    actual = replay.verify(run, ref)
    elapsed = time.perf_counter_ns() - start
    # The independent answer comes from the clean rows in the opposite
    # slots. Require the exact new digest at each name, even if P15 failed.
    digests = ref["control"]["stdout"].copy()
    digests[left], digests[right] = digests[right], digests[left]
    ok = (actual["exit"] == expected["exit"] and actual["bad_stdout"] == expected["bad_stdout"]
          and actual["stdout"] == digests and actual["stderr"] == ref["control"]["stderr"]
          and not (actual["wrong_row"] or actual["changed"] or actual["missing"] or actual["bad_stderr"]))
    return dict(case=name, pair=[left, right], run_id=ref["id"], ok=ok, expected=expected,
                observed=actual, duration_ns=elapsed, first_changed_byte=replay.difference(files[a], files[b]))


def exchanges(parent, ref):
    pairs = [exchange(parent, ref, *pair) for pair in PAIRS]
    omissions = []
    for step, name in replay.FILES:
        key = replay.capture(step, name)
        omissions.append(replay.run_case(parent, ref, "omit-" + step + "-" + name,
                                         {key: None}, dict(missing=[key])))
    cases = pairs + omissions
    failed = [c["case"] for c in cases if not c["ok"]]
    actual = [c for c in pairs if c["expected"]["equality"] == "distinct"]
    return dict(run_id=ref["id"], pairs=pairs, omissions=omissions, failed=failed, executed=len(cases),
                distinct=len(actual), equivalent=len(pairs)-len(actual), caught=sum(c["ok"] for c in actual),
                false_successes=sum(c["observed"]["ok"] for c in actual + omissions),
                false_rejections=sum(c["observed"]["exit"] != 0 for c in pairs if not c["expected"]["exit"]),
                refusals=len(ref["control"]["refusals"]))


def edge_inputs(ref, other):
    files = ref["files"]
    name = replay.SETUP
    key = replay.capture(name)
    raw = files[key]
    log = files["log.jsonl"].splitlines(keepends=True)
    unexpected = cab.decode_json(log[0])
    unexpected["step"] = "unplanned"
    extra = (json.dumps(unexpected) + "\n").encode()
    foreign = other["files"]["log.jsonl"].splitlines(keepends=True)[0]
    # No control is padded to claim distinctness. These are negative
    # views. Even an exactly-at-cap frame needs the original logged digest.
    full = raw[:-1].ljust(replay.CAP - 1) + b"\n"
    yield {"log.jsonl": log[0] + files["log.jsonl"]}, dict(changed=["log.jsonl"]), "duplicate Cab row: " + name
    yield {"log.jsonl": extra + files["log.jsonl"]}, dict(changed=["log.jsonl"]), "undeclared Cab row"
    yield {"log.jsonl": foreign + b"".join(log[1:])}, dict(
        changed=["log.jsonl"], wrong_row=[name]), "wrong run: " + name
    for frame, cause in ((raw + b"\n", "invalid terminator"), (raw[:-1] + b"\r\n", "digest"),
                         (b"", "empty capture"), (None, "symlink"), (full, "digest"),
                         (full + b"\n", "oversized capture")):
        error = "output digest mismatch: " + name if cause == "digest" else cause + ": " + name + "/envelope.json"
        expected = dict(missing=[key]) if frame is None else dict(bad_stdout=[name])
        yield {key: frame}, expected, error
    state = cab.decode_json(files["runner_state.json"])
    state["cab_stderr_sha256"][name] = None
    yield {"runner_state.json": json.dumps(state).encode()}, dict(changed=["runner_state.json"]), "truncated stderr: " + name


def edges(parent, ref, other):
    results = []
    for case, (changes, expected, cause) in zip(EDGES, edge_inputs(ref, other), strict=True):
        if case == "symlink":
            # Link to an identical private copy inside the view only.
            key = replay.capture(replay.SETUP)
            path = replay.view(parent / "views" / case, ref, changes) / key
            target = path.with_name("copy")
            with target.open("xb") as stream:
                stream.write(ref["files"][key])
            path.symlink_to(target.name)
            start = time.perf_counter_ns()
            actual = replay.verify(parent / "views" / case, ref)
            result = dict(case=case, run_id=ref["id"], ok=actual["exit"] == 2 and actual["missing"] == [key],
                          expected=dict(exit=2, **expected), observed=actual, duration_ns=time.perf_counter_ns()-start)
        else:
            result = replay.run_case(parent, ref, case, changes, expected)
        result["expected"]["error"] = cause
        result["ok"] &= cause in result["observed"]["errors"]
        results.append(result)
    return results


def enrollment():
    return dict(inputs=list(replay.STEPS), runs=list(RUNS), pairs=[list(pair) for pair in PAIRS],
                omissions=[replay.capture(*pair) for pair in replay.FILES], boundaries=list(EDGES),
                equivalent_control=replay.SETUP, warmups=WARMUPS, samples=TRIALS,
                order="alternating starting with p15", variants=list(VARIANTS),
                clock="perf_counter_ns", target="p50,p95,p99 <= 1.10x",
                host=os.uname().sysname + " " + os.uname().machine)


def matrix(parent):
    declared = cab.decode_json(cab.regular_bytes(parent / "plan.json", replay.CAP))["breakdown"]
    replay.require(declared == enrollment() and len(PAIRS) == 91 and len(replay.FILES) == 28, "enrollment")
    refs = [replay.control(parent, name) for name in RUNS]
    first, second = refs
    replay.require(first["id"] != second["id"], "reused run")
    # An identical real repetition tests equivalence without granting a kill.
    key = replay.capture(replay.SETUP)
    a, b = (ref["files"][key] for ref in refs)
    same = pair_expectation(first["id"], second["id"], a, b)
    repeated = replay.view(parent / "views" / "repeated", first, {key: b})
    equal = replay.verify(repeated, first)
    equal_ok = same["equality"] == "equivalent" and equal["ok"] and not equal["bad_stdout"]
    changes = {key: a + b"\n"} if os.environ.get("E2E_PLANT") == "extra_terminator" else {}
    candidate = replay.verify(replay.view(parent / "candidate", first, changes), first)
    runs = [exchanges(parent / "views" / name, ref) for name, ref in zip(RUNS, refs)]
    bounds = edges(parent, first, second)
    timing = benchmark(first)
    immutable = all(replay.unchanged(ref) for ref in refs)
    failed = [f"{name}/{case}" for name, run in zip(RUNS, runs) for case in run["failed"]]
    failed.extend(result["case"] for result in bounds if not result["ok"])
    actual = sum(run["executed"] for run in runs) + len(bounds)
    enrolled = len(RUNS) * (len(PAIRS) + len(replay.FILES)) + len(EDGES)
    false_successes = sum(r["false_successes"] for r in runs) + sum(c["observed"]["ok"] for c in bounds)
    checks = dict(candidate=candidate["ok"], genuine_equal=equal_ok, immutable=immutable,
                  all_executed=actual == enrolled, no_failed_cases=not failed,
                  distinct_control=runs[1]["distinct"] == runs[1]["caught"] == 91,
                  complete_timing=timing["summary"]["complete"])
    return dict(ok=all(checks.values()), checks=checks, controls=[replay.describe(ref) for ref in refs],
                enrolled=enrolled, executed=actual, unexecuted=enrolled-actual, skipped=0, failed=failed,
                false_successes=false_successes, candidate=candidate, runs=runs, boundaries=bounds,
                repeated=dict(expected=same, observed=equal, caught=False), timing=timing,
                first_mismatch=next((k for k, v in checks.items() if not v), None))


def main(command):
    if command == "plan":
        predicate = "executed == 248 && false_successes == 0 && checks.distinct_control == true"
        print(json.dumps(dict(bead="BDX-0057", reruns="BD-0053", breakdown=enrollment(),
                              steps=[replay.artifact("pairs", predicate)])))
        return 0
    if command != "pairs":
        return 4
    result = matrix(Path.cwd())
    replay.save(Path("pairs.json"), result)
    print("Cab replay", result["executed"], "cases, first mismatch", result["first_mismatch"],
          "timing target", result["timing"]["summary"]["target"], file=sys.stderr)
    return 0 if result["ok"] else 2


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1]) if len(sys.argv) == 2 else 4)
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as error:
        print("Cab pair runner fault:", error, file=sys.stderr)
        sys.exit(3)
