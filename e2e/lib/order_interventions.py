"""BDX-0058. Independently transform the fixture and replay every native case."""

import hashlib
import itertools
import json
import os
from pathlib import Path
import subprocess
import sys
import time

FIXTURE = Path(__file__).resolve().parents[2] / "fixtures/shortline/car-orders.json"
PIN = "18d803261fdaa649d9a50fdac19718db6a0c707f8cd0a519a906f1fe5197ab5e"
ARMS = {f"shortline-v1-lag{lag}-wait{wait}-mask{mask:02}": (lag, wait, mask)
        for lag, wait, mask in itertools.product(range(3), range(2), range(16))}
FAULTS = {"conflict": "OrderConflict(100)", "backdated": "Backdated",
          "cloned-car": "DuplicateCar", "incomplete": PIN, "malformed": "EOF"}
PLANT = os.getenv("E2E_PLANT", "")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def plan(predicate):
    steps = [dict(step=name, object=name + ".json", kind="artifact_step", required=True,
                  fixture_id=PIN, predicate=predicate,
                  record=["case_id", "input_sha256", "raw_exit", "observed", "expected", "first_mismatch"])
             for name in ["grid", "repeat", *ARMS, *FAULTS]]
    return dict(bead="BDX-0058", steps=steps, byte_budget=8 * 1024 * 1024,
                breakdown=dict(input_sha256=PIN, arms=len(ARMS), negative_inputs=list(FAULTS),
                               bits=dict(F=1, S=2, E=4, L=8), reality="no-claim",
                               ordering=["lag_ms", "wait_ms", "mask"]))


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)


def same(label, actual, expected):
    if canonical(actual) != canonical(expected):
        if isinstance(actual, dict) and isinstance(expected, dict):
            same(label + ".keys", sorted(actual), sorted(expected))
            for key in sorted(expected):
                same(f"{label}.{key}", actual[key], expected[key])
        if isinstance(actual, list) and isinstance(expected, list):
            same(label + ".length", len(actual), len(expected))
            for i, (left, right) in enumerate(zip(actual, expected)):
                same(f"{label}[{i}]", left, right)
        raise ValueError(f"{label}: expected {canonical(expected)[:300]}, got {canonical(actual)[:300]}")


def scenario(lag, wait, mask):
    source = json.loads(FIXTURE.read_bytes())
    for i, bit in enumerate([1, 4, 8]):
        source["capacities"][i]["cars"] += int(bool(mask & bit))
    if mask & 2:
        source["inventory"][2].update(yard=2, reported_ms=lag)
    if wait:
        request = source["batches"][0]["orders"].pop(1)
        source["batches"].insert(1, dict(at_ms=1, orders=[request]))
    return source


def negative(name):
    source = json.loads(FIXTURE.read_bytes())
    first, last = source["batches"]
    if name == "conflict":
        last["orders"][0]["priority"] += 1
    elif name == "backdated":
        last["at_ms"] = -1
    elif name == "cloned-car":
        source["inventory"].append(dict(source["inventory"][2], yard=2))
    elif name == "incomplete":
        first["orders"].pop(1)
    elif name == "malformed":
        return b'{"inventory":'
    return canonical(source).encode()


def invoke(binary, name, verb, data, result):
    path = Path(name + ".input.json")
    path.write_bytes(data)
    result.update(input_sha256=sha(data), command=[verb, "--scenario", str(path)])
    start = time.monotonic_ns()
    with Path(name + ".stdout").open("wb") as stdout, Path(name + ".stderr").open("wb") as stderr:
        child = subprocess.run([binary, *result["command"]], stdout=stdout, stderr=stderr, timeout=120)
    out = Path(name + ".stdout").read_bytes()
    err = Path(name + ".stderr").read_bytes()
    result.update(raw_exit=child.returncode, elapsed_ns=time.monotonic_ns() - start,
                  stdout_sha256=sha(out), stderr_sha256=sha(err))
    same("exit", child.returncode, result["expected"]["exit"])
    if name in FAULTS:
        result["observed"] = err.decode().strip()
        same("no partial output", out == b"", True)
        same("specific refusal", FAULTS[name] in result["observed"], True)
        return None
    return json.loads(out)


def check_roster(rows):
    same("ordered cohort", [r["context_id"] for r in rows], list(ARMS))
    for r, (lag, wait, mask) in zip(rows, ARMS.values()):
        same("factors", [r["lag_ms"], r["wait_ms"], r["mask"]], [lag, wait, mask])


def check_history(case, source, report):
    remaining = {x["service"]: x["cars"] for x in source["capacities"]}
    expected = []
    seen = set()
    same("batch count", len(report["batches"]), len(source["batches"]))
    for batch, observed in zip(source["batches"], report["batches"]):
        requests = sorted(batch["orders"], key=lambda x: (x["priority"], x["id"]))
        same("request count", len(observed["orders"]), len(requests))
        for req, order in zip(requests, observed["orders"]):
            before = remaining.copy()
            oid, tick = req["id"], batch["at_ms"]
            state = ("pending" if req["reported_ms"] > tick else "replayed" if oid in seen
                     else "filled" if order["unfilled_cars"] == 0 else "accepted_shortfall")
            if state not in ("pending", "replayed"):
                seen.add(oid)
                for car in order["assignments"]:
                    for route in (car["empty"], car["loaded"]):
                        for leg in route["legs"] if route else []:
                            remaining[leg["name"]] -= 1
            same("replay bit", order["replayed"], state == "replayed")
            same("order", order["order"], str(oid))
            expected.append(dict(order=str(oid), site=str(req["site"]), shipment=str(req["shipment"]),
                                 promise=str(req["promise"]), reported_ms=req["reported_ms"],
                                 submitted_ms=tick, evaluated_at_ms=0 if state == "replayed" else tick,
                                 state=state, remaining_before=before, remaining_after=remaining.copy()))
        same("section conservation", {u["service"]: u["available_cars"] for u in observed["utilization"]}, remaining)
    same("attempt history", case["attempts"], expected)
    same("unique orders", [o["order"] for o in report["orders"]], ["100", "101", "102"])
    same("unique demand", report["requested_cars"], 3)


def check_case(binary, name, result):
    lag, wait, mask = ARMS[name]
    row = json.loads(Path("grid.stdout").read_bytes())["cases"][lag * 32 + wait * 16 + mask]
    same("context", row["context_id"], name)
    data = row["scenario_json"].encode()
    result["expected"]["input_sha256"] = row["scenario_sha256"]
    same("input SHA-256", sha(data), row["scenario_sha256"])
    source = scenario(lag, wait, mask)
    same("intervention", json.loads(data), source)
    if mask == wait == 0:
        same("baseline bytes", sha(data), PIN)
    report = invoke(binary, name, "assign-car-orders", data, result)
    if name == next(iter(ARMS)):
        if PLANT == "wrong-car":
            row["report"]["orders"][0]["assignments"][0]["car"] = "3"
        elif PLANT == "moved-pending":
            row["attempts"][2]["submitted_ms"] = 1
        elif PLANT == "double-replay":
            row["report"]["orders"].append(row["report"]["orders"][0])
        elif PLANT == "spent-twice":
            row["attempts"][3]["remaining_after"]["empty-feeder"] -= 1
    selected = [(o["assignments"][0]["car"], o["assignments"][0]["loaded"]["legs"][0]["name"])
                if o["assignments"] else None for o in report["orders"]]
    result["observed"] = dict(lag_ms=lag, wait_ms=wait, mask=mask, attempts=row["attempts"],
                              orders=report["orders"], utilization=report["utilization"])
    result["expected"]["direct_report_sha256"] = sha(canonical(report).encode())
    same("direct book", row["report"], report)
    same("direct report digest", sha(canonical(row["report"]).encode()), result["expected"]["direct_report_sha256"])
    check_history(row, source, report)
    early, late = "mill-loaded", "mill-late-loaded"
    controls = {0: [("2", early), None, ("4", late)],
                1: [("2", early), ("3", late), None],
                5: [("2", early), ("3", early), ("4", late)]}
    if mask in controls:
        result["expected"]["named_assignments"] = controls[mask]
        same("named displacement", selected, controls[mask])


def execute(binary, name):
    result = dict(case_id=name, expected=dict(exit=2 if name in FAULTS else 0),
                  ok=False, first_mismatch=None)
    try:
        same("fixture", sha(FIXTURE.read_bytes()), PIN)
        if name in ("grid", "repeat"):
            grid = invoke(binary, name, "compare-car-orders", FIXTURE.read_bytes(), result)
            rows = grid["cases"]
            result["observed"] = dict(count=len(rows), sha256=result["stdout_sha256"])
            result["expected"].update(count=96, source_sha256=PIN)
            same("pinned source", grid["source_sha256"], PIN)
            same("reality", grid["reality"], "no-claim")
            if PLANT == "drop-arm":
                rows.pop(32)
            elif PLANT == "duplicate-arm":
                rows[32] = rows[0]
            check_roster(rows)
            if name == "repeat":
                same("byte-identical replay", result["stdout_sha256"], sha(Path("grid.stdout").read_bytes()))
        elif name in FAULTS:
            result["expected"]["reason"] = FAULTS[name]
            verb = "compare-car-orders" if name == "incomplete" else "assign-car-orders"
            invoke(binary, name, verb, negative(name), result)
        else:
            check_case(binary, name, result)
        result["ok"] = True
    except (ValueError, KeyError, TypeError, IndexError) as error:
        result["first_mismatch"] = str(error)
        print(f"{name}: {error}", file=sys.stderr)
    Path(name + ".json").write_text(canonical(result) + "\n")
    return 0 if result["ok"] else 2


if __name__ == "__main__":
    action, arg = sys.argv[1:]
    if action == "plan":
        print(canonical(plan(arg)))
    else:
        sys.exit(execute(arg, action))
