"""BDX-0060. Recompute the subset results from independently checked native plans."""

import argparse
import os
import subprocess
import sys
import time
from copy import deepcopy
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_journey import digest_file
from order_oracle import (
    ARMS,
    EARLY,
    LATE,
    PIN,
    Divergence,
    decode,
    encode,
    fixture,
    native_rows,
    same,
    sha,
)
from order_oracle_checks import (
    census_totals,
    check_arm,
    executable,
    invoke,
    load,
    write,
)

BITS = (1, 2, 4, 8)
MASKS = range(16)
CELLS = {f"lag{lag}-wait{wait}": (lag, wait) for lag, wait in product(range(3), range(2))}
KEYS = {arm: key for key, arm in ARMS.items()}
SETS = [frozenset(i for i in BITS if mask & i) for mask in MASKS]
SCHEMA = "frr.shortline-order-bundles/v1"


def plan_of(case):
    scenario = decode(case["scenario_json"])
    cars = {str(c["car"]): c for c in scenario["inventory"]}
    decisions = {a["order"]: a for a in case["attempts"] if a["state"] in ("filled", "accepted_shortfall")}
    orders, trains = [], []
    for row in case["report"]["orders"]:
        order = {k: row[k] for k in ("order", "shipment", "promise", "evaluated_at_ms", "rejected")}
        order.update(
            filled=bool(row["assignments"]), remaining_before=decisions[row["order"]]["remaining_before"]
        )
        orders.append(order)
        for a in row["assignments"]:
            car = cars[a["car"]]
            movement = a["loaded"]["legs"][0]
            trains.append(movement["name"])
            order["supply"] = {
                "car": a["car"],
                "yard": car["yard"],
                "reported_ms": car["reported_ms"],
                "available_ms": car["available_ms"],
                "supplied_ms": a["supplied_ms"],
                "positioning": a["empty"]["legs"][0]["name"] if a["empty"] else None,
                "loading_start_ms": a["loading_start_ms"],
                "loaded_ready_ms": a["loaded_ready_ms"],
                "service": movement["name"],
                "cutoff_ms": movement["cutoff_ms"],
                "depart_ms": movement["depart_ms"],
                "arrive_ms": movement["arrive_ms"],
            }
    return {
        "context_id": case["context_id"],
        "mask": case["mask"],
        "scenario_sha256": case["scenario_sha256"],
        "filled": len(trains),
        "early": trains.count(EARLY),
        "late": trains.count(LATE),
        "orders": orders,
    }


def difference(left, right):
    def served(plan):
        return {o["order"]: o["supply"] for o in plan["orders"] if o["filled"]}

    before, after = served(left), served(right)
    both = before.keys() & after.keys()
    a, b = SETS[left["mask"]], SETS[right["mask"]]
    return {
        "from": left["context_id"],
        "to": right["context_id"],
        "target_mask": right["mask"],
        "add": sum(b - a),
        "remove": sum(a - b),
        "toggles": len(a ^ b),
        "net": len(after) - len(before),
        "early_delta": right["early"] - left["early"],
        "late_delta": right["late"] - left["late"],
        "gained": sorted(after.keys() - before.keys()),
        "displaced": sorted(before.keys() - after.keys()),
        "reassigned": sorted(o for o in both if before[o]["car"] != after[o]["car"]),
        "changed_arrival": sorted(o for o in both if before[o]["arrive_ms"] != after[o]["arrive_ms"]),
    }


def reference(rows, lag, wait):
    plans = [plan_of(rows[KEYS[lag, wait, mask]]) for mask in MASKS]
    f = [p["filled"] for p in plans]
    # Inclusion-exclusion, independently of the evaluator's triangular solve.
    coeff = [sum((-1) ** len(a - b) * f[j] for j, b in enumerate(SETS) if b <= a) for a in SETS]

    def partial(chosen, degree):
        return sum(coeff[j] for j, b in enumerate(SETS) if b <= chosen and len(b) <= degree)

    terms = []
    for i, a in enumerate(SETS):
        same("inversion", plans[i]["context_id"], f[i], partial(a, 4))
        single, pair = partial(a, 1), partial(a, 2)
        terms.append(
            {
                "mask": i,
                "rank": len(a),
                "coefficient": coeff[i],
                "reconstructed": f[i],
                "single_estimate": single,
                "single_excess": single - f[i],
                "pair_estimate": pair,
                "pair_excess": pair - f[i],
            }
        )
    winners = [i for i in MASKS if all(o["filled"] for o in plans[i]["orders"])]
    minimal = [i for i in winners if not any(SETS[j] < SETS[i] for j in winners)]
    repairs, changes = [], []
    for i, mask in enumerate(SETS):
        if i not in winners:
            distances = {j: len(mask ^ SETS[j]) for j in winners}
            edits = [
                difference(plans[i], plans[j]) for j in winners if distances[j] == min(distances.values())
            ]
            repairs.append({"mask": i, "nearest": edits})
        changes.extend(difference(plans[i], plans[i + bit]) for bit in BITS if bit not in mask)
    comparisons = []
    for bit, b, a in product(BITS, MASKS, MASKS):
        if bit not in SETS[b] and SETS[a] < SETS[b]:
            small, large = f[a + bit] - f[a], f[b + bit] - f[b]
            comparisons.append(
                {
                    "a": a,
                    "b": b,
                    "bit": bit,
                    "gain_at_a": small,
                    "gain_at_b": large,
                    "violation": small < large,
                }
            )
    same("strict_marginals", str((lag, wait)), 76, len(comparisons))
    violations = sum(c["violation"] for c in comparisons)
    return {
        "lag_ms": lag,
        "wait_ms": wait,
        "baseline": plans[0]["context_id"],
        "winners": winners,
        "minimal": minimal,
        "repairs": repairs,
        "terms": terms,
        "marginals": comparisons,
        "violations": violations,
        "changes": changes,
        "plans": plans,
    }


def check_cell(rows, clock, actual):
    lag, wait = clock
    expected = reference(rows, lag, wait)
    same("cell", expected["baseline"], expected, actual)
    # Explicitly exercise the reversal at the visibility boundary.
    timely = lag <= wait
    for plan in actual["plans"]:
        f, s, e, late = (bit in SETS[plan["mask"]] for bit in BITS)
        supply = (f or s) if timely else (f and not s)
        same("visibility", plan["context_id"], 2 + int(supply and (e or late)), plan["filled"])
    same("violations", actual["baseline"], 12 if timely else 5, actual["violations"])
    return expected


def replay_edits(binary, rows, cell, log, call=invoke):
    attempted = []
    suggestions = [(0, mask, "minimal") for mask in cell["minimal"]]
    suggestions.extend(
        (r["mask"], edit["target_mask"], "nearest") for r in cell["repairs"] for edit in r["nearest"]
    )
    for index, (start, target, kind) in enumerate(suggestions):
        left, right = (cell["plans"][i] for i in (start, target))
        change = difference(left, right)
        same("toggle", left["context_id"], target, (start | change["add"]) & ~change["remove"])
        key = right["context_id"]
        raw = rows[key]["scenario_json"].encode()
        native = call(binary, cell["baseline"] + f"-edit-{index}", raw, log)
        same("native_edit", key, rows[key]["report"], native)
        same(
            "complete",
            key,
            ["100", "101", "102"],
            [r["order"] for r in native["orders"] if r["assigned_cars"] == 1],
        )
        attempted.append(dict(kind=kind, **change))
    return attempted


def timing_changes(cells):
    plans = {(cell["lag_ms"], cell["wait_ms"]): cell["plans"] for cell in cells}
    rows = []
    for lag, wait in CELLS.values():
        for previous in [(lag - 1, wait), (lag, wait - 1)]:
            if previous in plans:
                rows.extend(
                    difference(a, b) for a, b in zip(plans[previous], plans[lag, wait], strict=True)
                )
    return rows


def incomplete(name, grid):
    cases = grid["cases"]
    if name == "missing-context":
        cases.pop(32)
    elif name == "duplicate-context":
        cases[32] = deepcopy(cases[0])
    elif name == "mixed-clock":
        key = cases[7]["context_id"]
        cases[7] = deepcopy(cases[39])
        cases[7].update(context_id=key, lag_ms=0)
    elif name == "altered-path":
        cases[0]["report"]["orders"][0]["assignments"][0]["loaded"]["delivery_ms"] += 1
    else:
        raise ValueError(name)
    return encode(grid)


REFUSALS = {
    "missing-context": f"missing context {KEYS[1, 0, 0]}",
    "duplicate-context": f"duplicate context {KEYS[0, 0, 0]}",
    "mixed-clock": f"replay mismatch for context {KEYS[0, 0, 7]}",
    "altered-path": f"replay mismatch for context {KEYS[0, 0, 0]}",
}


def checked_output(name, code, out, err):
    same("native_exit", name, 2 if name in REFUSALS else 0, code)
    same("native_diagnostics", name, 0, len(err))
    verdict = decode(out)
    if name not in REFUSALS:
        return verdict
    same(
        "unresolved",
        name,
        {
            "schema": SCHEMA,
            "scope": "evaluator_only",
            "reality": "no-claim",
            "status": "unresolved",
            "reason": REFUSALS[name],
            "cells": [],
        },
        verdict,
    )
    return {"reason": verdict["reason"], "status": verdict["status"], "estimates": 0}


def native(binary, name, raw, log, verb="assign-car-orders"):
    if name not in REFUSALS:
        return invoke(binary, name, raw, log, verb)
    write(name + ".input.json", raw)
    args = [verb, "--scenario", name + ".input.json"]
    run = {
        "command": args,
        "raw_exit": None,
        "input_sha256": sha(raw),
        "stdout": name + ".stdout",
        "stderr": name + ".stderr",
    }
    log["runs"].append(run)
    start = time.monotonic_ns()
    child = subprocess.run([binary, *args], capture_output=True, timeout=120, check=False)
    run.update(
        raw_exit=child.returncode,
        elapsed_ns=time.monotonic_ns() - start,
        stdout_sha256=sha(child.stdout),
        stderr_sha256=sha(child.stderr),
    )
    write(run["stdout"], child.stdout)
    write(run["stderr"], child.stderr)
    if child.stderr:
        print(child.stderr.decode(errors="replace"), file=sys.stderr)
    return checked_output(name, child.returncode, child.stdout, child.stderr)


class SavedCalls:
    """Read exactly the child required by the next edit, including repeated targets."""

    def __init__(self, runs, read_bytes=Path.read_bytes):
        self.runs = runs
        self.index = 0
        self.read_bytes = read_bytes

    def __call__(self, _binary, name, raw, _log, verb="assign-car-orders"):
        if self.index >= len(self.runs):
            raise Divergence("binding", name, "required command", "missing")
        run = self.runs[self.index]
        self.index += 1
        scenario = name + ".input.json"
        same("binding", name + ".command", [verb, "--scenario", scenario], run["command"])
        elapsed = run["elapsed_ns"]
        same("binding", name + ".duration", True, type(elapsed) is int and elapsed > 0)
        same("binding", name + ".input_sha256", sha(raw), run["input_sha256"])
        same("binding", name + ".source", sha(raw), sha(self.read_bytes(Path(scenario))))
        streams = {}
        for stream in ("stdout", "stderr"):
            path = name + "." + stream
            same("binding", path, path, run[stream])
            streams[stream] = self.read_bytes(Path(path))
            same("digest", path, sha(streams[stream]), run[stream + "_sha256"])
        return checked_output(name, run["raw_exit"], streams["stdout"], streams["stderr"])

    def finish(self):
        same("binding", "children", self.index, len(self.runs))


PLANTS = {
    "drop-triple": (0, "terms[7].coefficient"),
    "prune-pairs": (0, "minimal.length"),
    "add-only": (2, "repairs[6].nearest.length"),
    "hide-displacement": (0, "changes[0].net"),
    "count-equal": (0, "marginals.length"),
    "splice-clock": (0, "plans[7].context_id"),
    "price-fill": (None, "bundles.costs"),
}
STEPS = ("grid", "bundles", *CELLS, "timing", *REFUSALS, *PLANTS, "coverage")
PLANT = os.environ.get("E2E_PLANT", "")


def header(report):
    metadata = {k: v for k, v in report.items() if k not in ("cells", "timing_changes")}
    same(
        "header",
        "bundles",
        {
            "schema": SCHEMA,
            "source_sha256": PIN,
            "scope": "evaluator_only",
            "reality": "no-claim",
            "status": "resolved",
            "bits": {"F": 1, "S": 2, "E": 4, "L": 8},
            "interventions": {
                "F": "one more empty-feeder place",
                "S": "stage car 3 at the mill before opening",
                "E": "one more early loaded place",
                "L": "one more late loaded place",
            },
            "success": "all three original orders planned once",
            "minimal": "no proper successful subset",
            "nearest": "fewest toggled bits, including removals, with all ties in mask order",
            "costs": "unobserved, no cheapest alternative inferred",
        },
        metadata,
    )
    same(
        "roster",
        "bundles",
        [list(pair) for pair in CELLS.values()],
        [[c["lag_ms"], c["wait_ms"]] for c in report["cells"]],
    )


def detect(name, rows, report):
    index, field = PLANTS[name]
    header(report)
    target = field
    if index is not None:
        clock = list(CELLS.values())[index]
        control = check_cell(rows, clock, report["cells"][index])
        target = control["baseline"] + "." + field
    altered = deepcopy(report)
    cells = altered["cells"]
    if name == "drop-triple":
        cells[0]["terms"][7]["coefficient"] = 0
    elif name == "prune-pairs":
        cells[0]["minimal"] = []
    elif name == "add-only":
        edit = next(r for r in cells[2]["repairs"] if r["mask"] == 7)
        edit["nearest"] = []
    elif name == "hide-displacement":
        cells[0]["changes"][0].update(displaced=[], net=1)
    elif name == "count-equal":
        cells[0]["marginals"].append(
            {"a": 0, "b": 0, "bit": 1, "gain_at_a": 0, "gain_at_b": 0, "violation": False}
        )
    elif name == "splice-clock":
        cells[0]["plans"][7] = deepcopy(cells[2]["plans"][7])
    elif name == "price-fill":
        altered["costs"] = {"cents_per_fill": 100}
    clean, changed = sha(encode(report)), sha(encode(altered))
    same("activation", name, True, clean != changed)
    try:
        header(altered)
        if index is not None:
            check_cell(rows, clock, cells[index])
    except Divergence as e:
        same(
            "detector",
            name,
            ["header" if index is None else "cell", target],
            [e.record["check"], e.record["where"]],
        )
        if PLANT == name:
            raise
        return {"activated": True, "where": target, "control": clean, "changed": changed}
    raise Divergence("unexpected_pass", name, target, "accepted")


def plan(predicate):
    if PLANT and PLANT not in PLANTS:
        raise ValueError("unknown BDX-0060 plant")
    return {
        "bead": "BDX-0060",
        "byte_budget": 8 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "source_sha256": PIN,
            "cells": list(CELLS),
            "masks": 16,
            "reality": "no-claim",
            "strict_marginals": 456,
            "unresolved": REFUSALS,
            "mutants": PLANTS,
            "native_children": 124,
        },
        "steps": [
            {
                "step": k,
                "object": k + ".json",
                "kind": "artifact_step",
                "predicate": predicate,
                "fixture_id": PIN,
                "required": True,
                "record": [
                    "case_id",
                    "input_sha256",
                    "binary_sha256",
                    "expected",
                    "observed",
                    "runs",
                    "first_mismatch",
                    "counts",
                ],
            }
            for k in STEPS
        ],
    }


def produce(binary, step, log, call=native):
    if step == "grid":
        grid = call(binary, step, fixture(), log, "compare-car-orders")
        rows = native_rows(grid)
        return census_totals({k: check_arm(k, r) for k, r in rows.items()})
    grid = load("grid.stdout")
    if step == "bundles":
        direct = call(binary, step, fixture(), log, "order-bundles")
        grid["cases"].reverse()
        replay = call(binary, "reordered", encode(grid), log, "order-bundles")
        same("invariant", "permuted native comparison", direct, replay)
        header(direct)
        return {
            "cells": len(direct["cells"]),
            "verdict": direct["status"],
            "replay_sha256": sha(encode(replay)),
        }
    if step in REFUSALS:
        return call(binary, step, incomplete(step, grid), log, "order-bundles")
    rows = native_rows(grid)
    result = load("bundles.stdout")
    if step in PLANTS:
        return detect(step, rows, result)
    if step in CELLS:
        actual = result["cells"][list(CELLS).index(step)]
        check_cell(rows, CELLS[step], actual)
        edits = replay_edits(binary, rows, actual, log, call)
        return {
            "terms": actual["terms"],
            "edits": edits,
            "winners": actual["winners"],
            "minimal": actual["minimal"],
            "comparisons": len(actual["marginals"]),
            "violations": actual["violations"],
            "plans": [{k: p[k] for k in ("mask", "filled", "early", "late")} for p in actual["plans"]],
            "changes": actual["changes"],
        }
    if step == "timing":
        expected = timing_changes([reference(rows, *clock) for clock in CELLS.values()])
        same("timing", "adjacent clock changes", expected, result["timing_changes"])
        return {
            "compared": len(expected),
            "reversals": [r for r in expected if r["gained"] or r["displaced"]],
        }
    raise ValueError(step)


def expectation(step):
    expected = {"source": PIN}
    if step in CELLS:
        expected.update(lag_ms=CELLS[step][0], wait_ms=CELLS[step][1], masks=16, strict_marginals=76)
    if step in REFUSALS:
        expected.update(status="unresolved", raw_exit=2, estimates=0, reason=REFUSALS[step])
    if step in PLANTS:
        expected.update(detector=PLANTS[step][1])
    return expected


def exited(run, code):
    return type(run.get("raw_exit")) is int and run["raw_exit"] == code


def confirmed_refusal(entry):
    name = entry["case_id"]
    return (
        name in REFUSALS
        and entry["ok"] is True
        and entry["first_mismatch"] is None
        and len(entry["runs"]) == 1
        and exited(entry["runs"][0], 2)
        and entry.get("observed") == {"status": "unresolved", "reason": REFUSALS[name], "estimates": 0}
    )


def counts(step, done):
    index = STEPS.index(step)
    passed = sum(entry["ok"] is True for entry in done)
    runs = [run for entry in done for run in entry["runs"]]
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "passed": passed,
        "failed": len(done) - passed,
        "unexpected_pass": sum(
            (entry["first_mismatch"] or {}).get("check") == "unexpected_pass"
            or (entry["case_id"] in REFUSALS and any(exited(r, 0) for r in entry["runs"]))
            for entry in done
        ),
        "native_children": len(runs),
        "raw_exit_2": sum(exited(r, 2) for r in runs),
        "native_refusals": sum(confirmed_refusal(entry) for entry in done),
        "activated": sum(entry["ok"] is True and entry["case_id"] in PLANTS for entry in done),
        "missing": index + 1 - len(done),
        "skipped": 0,
        "unexecuted": len(STEPS) - index - 1,
    }


def previous(name):
    entry = load(name + ".json")
    same("binding", name + ".record", True, isinstance(entry, dict))
    same("binding", name + ".case", name, entry["case_id"])
    same("binding", name + ".skipped", False, entry.get("skipped", False))
    same("binding", name + ".ok", True, isinstance(entry["ok"], bool))
    fault = entry["first_mismatch"]
    same("binding", name + ".fault", True, fault is None or isinstance(fault, dict))
    runs = entry["runs"]
    same("binding", name + ".runs", True, isinstance(runs, list) and all(isinstance(r, dict) for r in runs))
    return entry


def replay(binary, digest, step, entry):
    same(
        "coverage",
        step,
        [step, PIN, digest, expectation(step), True, None],
        [
            entry[k]
            for k in ("case_id", "input_sha256", "binary_sha256", "expected", "ok", "first_mismatch")
        ],
    )
    saved = SavedCalls(entry["runs"])
    observed = produce(binary, step, entry, saved)
    saved.finish()
    same("binding", step + ".observed", observed, entry["observed"])
    return observed


def coverage(binary, digest, prior):
    same("coverage", "steps", list(STEPS[:-1]), [entry["case_id"] for entry in prior])
    results = {}
    for index, (name, entry) in enumerate(zip(STEPS[:-1], prior, strict=True)):
        results[name] = replay(binary, digest, name, entry)
        same("coverage", name + ".counts", counts(name, prior[: index + 1]), entry["counts"])
    final = prior[-1]["counts"]
    same(
        "coverage",
        "native population",
        [124, 4, 4, len(PLANTS)],
        [final[k] for k in ("native_children", "raw_exit_2", "native_refusals", "activated")],
    )
    cells = [results[k] for k in CELLS]
    totals = {
        "reconstructed": sum(len(c["terms"]) for c in cells),
        "comparisons": sum(c["comparisons"] for c in cells),
        "violations": sum(c["violations"] for c in cells),
        "minimal": sum(len(c["minimal"]) for c in cells),
        "native_replays": sum(len(c["edits"]) for c in cells),
        "removals": sum(bool(e["remove"]) for c in cells for e in c["edits"]),
        "unresolved": sum(results[k]["status"] == "unresolved" for k in REFUSALS),
    }
    same("coverage", "resolved cells", [96, 456, 51, 18, 117, 30, len(REFUSALS)], list(totals.values()))
    return totals


def run(binary, step):
    log = {
        "case_id": step,
        "input_sha256": PIN,
        "binary_sha256": digest_file(binary),
        "runs": [],
        "expected": expectation(step),
        "observed": None,
        "first_mismatch": None,
        "ok": False,
    }
    prior = []
    failure_exit = 2
    try:
        for name in STEPS[: STEPS.index(step)]:
            if Path(name + ".json").is_file():
                prior.append(previous(name))
        if step == "coverage":
            log["observed"] = coverage(binary, log["binary_sha256"], prior)
        else:
            log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except Divergence as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (ValueError, KeyError, IndexError, TypeError) as error:
        log["first_mismatch"] = {"check": "schema", "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as error:
        log["first_mismatch"] = {"check": "infrastructure", "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
        failure_exit = 3
    log["counts"] = counts(step, [*prior, log])
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else failure_exit


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    action = commands.add_parser("step")
    action.add_argument("binary", type=executable)
    action.add_argument("name", choices=STEPS)
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
    else:
        sys.exit(run(args.binary, args.name))
