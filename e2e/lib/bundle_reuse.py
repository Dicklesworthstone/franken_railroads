"""BDX-0067. Compare sealed replay with the native cold commands and independent Shortline oracles."""

import argparse
import json
import os
import platform
import subprocess
import sys
from copy import deepcopy
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))
import order_bundles as bundles
import order_timing as timing
from execute_bundles import SavedRuns
from freight_checks import Mismatch, check, decode, encode, fields, sha
from freight_journey import Execution, digest_file, executable, load, revision, write
from order_oracle import PIN, Divergence, fixture, native_rows
from order_oracle_checks import census_totals, check_arm

COMMANDS = {"grid": "compare-car-orders", "policies": "order-timing", "interactions": "order-bundles"}
MAX = 64 * 1024 * 1024
SCHEMA = "frr.shortline-reuse-request/v1"
MEMORY_PROBES = ("free_storage", "false_eviction", "premature_bypass")
BINDING = "capture_binding"
SEMANTIC_PROBES = (
    "report_epoch_key",
    "slot_fanout",
    "key_collision",
    "stable_iteration",
    "no_cross_actor_cache",
    "bounded_eviction",
    "stale_projection",
)
PROBES = (*SEMANTIC_PROBES, *MEMORY_PROBES, BINDING)
PLANT = os.environ.get("FRR_REUSE_PLANT", "")
INVALID = {
    "duplicate": "visit must be a permutation of the complete roster",
    "actor": "invalid reuse request",
    "permission": "invalid reuse request",
    "world": "invalid reuse request",
}
EXTRA = {
    "zero": {"retained_bytes": 0},
    "partial": {"retained_bytes": 100_000},
    "budget": {"max_arms": 17},
    "slice": {"masks_per_slice": 3},
}
JOBS = {
    f"{mode}-{view}": (view, mode, seed)
    for view in COMMANDS
    for mode, seed in (("validate", 42), ("reuse", 42), ("reverse", None))
}
STEPS = (
    "cold-grid",
    BINDING,
    "cold-policies",
    "cold-interactions",
    "disabled",
    "layout",
    *JOBS,
    *EXTRA,
    *INVALID,
    *SEMANTIC_PROBES,
    *MEMORY_PROBES,
    "restore",
    "coverage",
)
BUDGET_STOPS = {"layout": 2, "budget": 1, "slice": 1}


def cold(view):
    return Path(f"cold-{view}-runs/{view}.stdout")


def call(ex, name, verb, raw, expected=0, error=""):
    path = ex.save(name, raw)
    code, stdout, stderr = ex.invoke(name, [verb, "--scenario", path])
    if isinstance(ex, SavedRuns):
        index = ex.index - 1
        check(f"{ex.step}.{index}.expected_exit", expected, ex.log["runs"][index]["expected_exit"])
        if expected == 0:
            check(f"{ex.step}.{index}.refusal", None, ex.log["runs"][index].get("refusal"))
    else:
        ex.log["runs"][-1]["expected_exit"] = expected
    check(name + ".exit", expected, code)
    if error is not None:
        check(name + ".stderr", error, stderr)
    if error:
        check(name + ".stdout", 0, len(stdout))
    return stdout, stderr


def confirm_refusal(ex, reason):
    """Only count a refusal after checking its complete error or unresolved report."""
    if isinstance(ex, SavedRuns):
        index = ex.index - 1
        check(f"{ex.step}.{index}.refusal", reason, ex.log["runs"][index].get("refusal"))
    else:
        ex.log["runs"][-1]["refusal"] = reason


def reference(ex, view):
    raw, _ = call(ex, view, COMMANDS[view], fixture())
    actual = decode(raw)
    if view == "grid":
        rows = native_rows(actual)
        totals = census_totals({k: check_arm(k, r) for k, r in rows.items()})
        cases = actual["cases"]
        check("unique_inputs", 64, len({r["scenario_json"] for r in cases}))
        check("report_epochs", [1, 2], [rejection(cases[i])["reported_ms"] for i in (34, 66)])
        check(
            "short_order",
            ["101", "102"],
            [o["order"] for c in cases[:2] for o in c["report"]["orders"] if o["unfilled_cars"]],
        )
        return totals
    rows = native_rows(load(cold("grid")))
    if view == "policies":
        totals = timing.validate(timing.reference(rows), actual)
        return {"trajectories": len(totals["trajectories"]), "reached": totals["reached"]}
    fields(
        "interactions",
        actual,
        schema=bundles.SCHEMA,
        status="resolved",
        source_sha256=PIN,
        scope="evaluator_only",
        reality="no-claim",
    )
    cells = [
        bundles.check_cell(rows, key, cell)
        for key, cell in zip(bundles.CELLS.values(), actual["cells"], strict=True)
    ]
    check("timing", bundles.timing_changes(cells), actual["timing_changes"])
    return {"cells": len(cells), "terms": sum(len(c["terms"]) for c in cells)}


def rejection(case):
    return next(r for r in case["report"]["batches"][0]["orders"][0]["rejected"] if r["car"] == "3")


def restore(ex, disabled):
    for view, verb in COMMANDS.items():
        if disabled:
            verb = "bundle-reuse"
            source = encode(
                {"schema": SCHEMA, "view": view, "mode": "off", "retained_bytes": 0, "max_arms": 0}
            )
        else:
            source = fixture()
        raw, _ = call(ex, view, verb, source)
        check(view + ".exact_bytes", True, cold(view).read_bytes() == raw)
    if disabled:
        raw, _ = call(ex, "direct", "bundle-reuse", fixture())
        check("direct.exact_bytes", True, cold("grid").read_bytes() == raw)
    return {"commands": len(ex.log["runs"]), "byte_identical": True}


def projections(view, rows):
    """Rebuild an entry's key and byte count from the checked cold grid alone."""

    def entry(submission, raw, body):
        encoded = json.dumps(body, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
        return (submission, raw), len(raw.encode()) + len(encoded.encode())

    if view != "policies":
        # Labels and scenario_json are attached after protected_grid returns.
        keys = ("scenario_sha256", "report", "attempts")
        return [
            entry(row["wait_ms"], row["scenario_json"], {k: row[k] for k in keys}) for row in rows.values()
        ]
    result = []
    for row in timing.reference(rows)["trajectories"]:
        w = row["world"]
        # Re-derive the action from delivered stock. The actor and experiment
        # identity are rebuilt every time and never occupy a retained slot.
        raw = rows[timing.INDICES[w["lag_ms"], row["submitted_ms"], w["mask"]]]["scenario_json"]
        result.append(
            entry(row["submitted_ms"], raw, {k: v for k, v in row.items() if k not in ("actor", "world")})
        )
    return result


def empty_table(view, report):
    """Before visiting any arms, measure just the reserved Vec on this host."""
    count = 192 if view == "policies" else 96
    fields(
        "layout",
        report,
        schema="frr.shortline-reuse/v1",
        reality="no-claim",
        scope="evaluator_only",
        source_sha256=PIN,
        incumbent_changed=False,
        view=view,
        mode="validate",
        budget={"arms": 0, "masks_per_slice": 16, "retained_bytes": MAX},
        coverage={"enrolled": count, "completed": 0, "missing": count, "slices": [0] * (count // 16)},
        status="unresolved",
        reason="work_budget",
    )
    check("layout.no_publication", False, "result" in report)
    reserved = report["work"]["retained_bytes"]
    check(
        "layout.slot_bytes", True, type(reserved) is int and 0 < reserved <= MAX and reserved % count == 0
    )
    check(
        "layout.work",
        {
            "events": [],
            "rebuilt": 0,
            "reused": 0,
            "compared": 0,
            "bypassed": 0,
            "evicted": 0,
            "peak_bytes": reserved,
            "retained_bytes": reserved,
            "first_difference": None,
        },
        report["work"],
    )
    return reserved


def layout(ex):
    sizes = {}
    for view in ("grid", "policies"):
        request = {"schema": SCHEMA, "view": view, "mode": "validate", "max_arms": 0}
        ex.log["configuration"][view] = request
        raw, _ = call(ex, view, "bundle-reuse", encode(request), 2)
        sizes[view] = empty_table(view, decode(raw))
        confirm_refusal(ex, "work_budget")
    check("layout.equal_slot_cost", 2 * sizes["grid"], sizes["policies"])
    return sizes


def predict_work(request, inputs, table):
    """Run the non-evicting retention policy without reading the reported events."""
    view, order = request["view"], request["visit"]
    size = len(inputs)
    check("visit", list(range(size)), sorted(order))
    check("no_eviction", False, request.get("evict_oldest", False))
    arms = min(request.get("max_arms", size), size)
    masks = min(request.get("masks_per_slice", 16), 16)
    limit = min(request.get("retained_bytes", MAX), MAX)
    slices = [0] * (size // 16)
    used = table if table <= limit else 0
    stored, events = set(), []
    hits = bypass = 0
    for ordinal in order:
        index = ordinal % 12 if view == "policies" else ordinal // 16
        if len(events) == arms or slices[index] == masks:
            break
        key, charge = inputs[ordinal]
        if key in stored:
            outcome, why = "hit", "exact_input"
            hits += 1
        elif table > limit or used + charge > limit:
            outcome, why = "cold", "not_retained"
            bypass += 1
        else:
            outcome, why = "rebuild", "changed_input" if stored else "empty"
            stored.add(key)
            used += charge
        events.append({"ordinal": ordinal, "outcome": outcome, "reason": why})
        slices[index] += 1
    done = len(events)
    return {
        "budget": {"arms": arms, "masks_per_slice": masks, "retained_bytes": limit},
        "coverage": {"enrolled": size, "completed": done, "missing": size - done, "slices": slices},
        "work": {
            "events": events,
            "first_difference": None,
            "rebuilt": done - hits,
            "reused": hits,
            "compared": hits if request["mode"] == "validate" else 0,
            "bypassed": bypass,
            "evicted": 0,
            "retained_bytes": used,
            "peak_bytes": used,
        },
    }


def verify_work(expected, report):
    # Locate the first wrong insertion before comparing the summary counters.
    check("events", expected["work"]["events"], report["work"]["events"])
    fields("trace", report, **expected)


def audit_work(request, report, kind):
    view = request["view"]
    inputs = projections(view, native_rows(load(cold("grid"))))
    table_view = "policies" if view == "policies" else "grid"
    table = empty_table(table_view, load(f"layout-runs/{table_view}.stdout"))
    expected = predict_work(request, inputs, table)
    fields(
        "summary",
        report,
        schema="frr.shortline-reuse/v1",
        reality="no-claim",
        scope="evaluator_only",
        source_sha256=PIN,
        incumbent_changed=False,
        view=view,
        mode=request["mode"],
    )
    verify_work(expected, report)
    work = report["work"]
    done = report["coverage"]["completed"]
    if kind == "partial":
        check("mid_fill_failure", True, 0 < work["bypassed"] < done and work["reused"] > 0)
    elif done == len(inputs) and report["budget"]["retained_bytes"]:
        check("distinct_rebuilds", 64, work["rebuilt"])
    if done != len(inputs):
        fields("stopped", report, status="unresolved", reason="work_budget")
        check("no_publication", False, "result" in report)
    else:
        fields("complete", report, status="resolved", reason=None)
        check("result", load(cold(view)), report["result"])
    return {
        "coverage": report["coverage"],
        "budget": report["budget"],
        "work": work,
        "assignments_avoided": work["reused"] - work["compared"],
        "status": report["status"],
    }


def comparison_request(step):
    view, kind, seed = JOBS.get(step, ("interactions", step, 20261222))
    order = list(range(192 if view == "policies" else 96))
    if seed is None:
        order.reverse()
    else:
        Random(seed).shuffle(order)
    profile = view != "policies" and kind not in ("budget", "slice")
    req = dict(
        schema=SCHEMA,
        view=view,
        mode="reuse" if kind in ("reuse", "reverse") else "validate",
        visit=order,
        profile=profile,
        **EXTRA.get(kind, {}),
    )
    return kind, seed, req


def compare(ex, step):
    kind, seed, req = comparison_request(step)
    view, profile = req["view"], req["profile"]
    ex.log.update(seed=seed, configuration=req)
    code = 2 if kind in ("budget", "slice") else 0
    raw, stderr = call(ex, "comparison", "bundle-reuse", encode(req), code, None if profile else "")
    report = decode(raw)
    observed = audit_work(req, report, kind)
    if code == 2:
        confirm_refusal(ex, "work_budget")
    if profile:
        times = decode(stderr)
        fields("profile", times, schema="frr.shortline-reuse-profile/v1", view=view)
        phases = times["phases"]
        check("measured", 96 - observed["assignments_avoided"], phases["measured_arms"])
        for phase in (
            "parse_ns",
            "prepare_ns",
            "submit_ns",
            "project_ns",
            "interaction_ns",
            "serialize_ns",
        ):
            n = phases[phase]
            if phase == "interaction_ns" and view == "grid":
                check(phase, 0, n)
            else:
                check(phase, True, type(n) is int and n > 0)
        observed["phases"] = phases
    return observed


def damage(name, candidate):
    # Deliberately corrupt a checked native result in memory. Actual forced
    # digest collisions, failed insertions and scope misses are Rust tests.
    if name == "no_cross_actor_cache":
        row = candidate["trajectories"][25]
        row["actor"]["input"]["batches"] = row["batches"]
        return "result.trajectories[25].actor.input.keys.length"
    cases = candidate["cases"]
    if name == "report_epoch_key":
        rejection(cases[66])["reported_ms"] = rejection(cases[34])["reported_ms"]
        return "result.cases[66].report.batches[0].orders[0].rejected[1].reported_ms"
    if name == "slot_fanout":
        cases[1]["report"]["orders"][2]["unfilled_cars"] = cases[0]["report"]["orders"][2]["unfilled_cars"]
        return "result.cases[1].report.orders[2].unfilled_cars"
    if name == "key_collision":
        cases[66]["scenario_json"] = cases[34]["scenario_json"]
        return "result.cases[66].scenario_json"
    if name == "stable_iteration":
        cases[0]["context_id"] = cases[-1]["context_id"]
        return "result.cases[0].context_id"
    if name == "bounded_eviction":
        cases[-1]["report"]["batches"][0]["utilization"][0]["booked_cars"] += 1
        return "result.cases[95].report.batches[0].utilization[0].booked_cars"
    if name == "stale_projection":
        cases[32]["attempts"][0]["remaining_after"]["empty-feeder"] += 1
        return "result.cases[32].attempts[0].remaining_after.empty-feeder"
    raise ValueError(name)


def detect(name, expected, candidate, log):
    check("result", expected, candidate)
    broken = deepcopy(candidate)
    where = damage(name, broken)
    return reject_change(
        name, candidate, broken, where, lambda value: check("result", expected, value), log
    )


def reject_change(name, control, broken, where, verify, log):
    check(name + ".changed", True, control != broken)
    log["activated"] = True
    try:
        verify(broken)
    except Mismatch as error:
        check("plant.path", where, error.record["field"])
        if name == PLANT:
            raise
        return {"control": sha(encode(control)), "changed": sha(encode(broken)), "rejected_at": where}
    raise Mismatch("unexpected_pass", where, "accepted")


def damage_work(name, work):
    if name == "free_storage":
        work["retained_bytes"] = work["peak_bytes"] = 0
        return "trace.work.retained_bytes"
    if name == "false_eviction":
        work["evicted"] = 1
        return "trace.work.evicted"
    if name == "premature_bypass":
        first = work["events"][0]
        check("first_insertion", "rebuild", first["outcome"])
        first.update(outcome="cold", reason="not_retained")
        work["bypassed"] += 1
        return "events[0].outcome"
    raise ValueError(name)


def audit_memory(name, log):
    kind, seed, request = comparison_request("partial")
    path = Path("partial-runs/comparison.stdout")
    sources = (cold("grid"), cold(request["view"]), Path("layout-runs/grid.stdout"), path)
    log.update(seed=seed, configuration=request, inputs={str(p): digest_file(p) for p in sources})
    control = load(path)
    audit_work(request, control, kind)
    broken = deepcopy(control)
    where = damage_work(name, broken["work"])
    return reject_change(name, control, broken, where, lambda value: audit_work(request, value, kind), log)


def prefix_counts(step):
    """The declared workload through this step if every control succeeded."""
    done = STEPS[: STEPS.index(step) + 1]
    commands = {"disabled": 4, "restore": 3, "layout": 2, "coverage": 0}
    budget = sum(BUDGET_STOPS.get(s, 0) for s in done)
    invalid = sum(s in INVALID for s in done)
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "passed": len(done),
        "failed": 0,
        "missing": 0,
        "skipped": 0,
        "unexpected_pass": 0,
        "unexecuted": len(STEPS) - len(done),
        "activated": sum(s in PROBES for s in done),
        "native_children": sum(commands.get(s, 1) for s in done if s not in PROBES),
        "raw_exit_2": budget + invalid,
        "refusals": budget + invalid,
        "work_budget": budget,
        "invalid": invalid,
    }


def reopen(binary, context, step, saved):
    """Rebuild the caller's request and repeat the independent checks on its captured streams."""
    fields(
        step,
        saved,
        case_id=step,
        expected=expected(step),
        ok=True,
        first_mismatch=None,
        host=context["host"],
        source_head=context["source_head"],
        source_sha256=PIN,
        binary_sha256=context["binary_sha256"],
    )
    check(step + ".counts", prefix_counts(step), saved["counts"])
    fresh = {
        "case_id": step,
        "runs": saved["runs"],
        "configuration": {},
        "seed": None,
        "activated": False,
        "host": context["host"],
        "source_head": context["source_head"],
        "binary_sha256": context["binary_sha256"],
    }
    reader = SavedRuns(binary, fresh)
    fresh["inputs"] = reader.inputs
    observed = produce(binary, step, fresh, reader)
    check(step + ".children", reader.index, len(saved["runs"]))
    for key in ("inputs", "configuration", "seed", "activated"):
        check(step + "." + key, fresh[key], saved[key])
    check(step + ".observed", decode(encode(observed)), saved["observed"])
    return observed


def capture_binding(binary, log):
    """Even a matching stream digest is insufficient for a different command or case."""
    step = "cold-grid"
    path = step + ".json"
    log["inputs"][path] = digest_file(path)
    clean = load(path)
    reopen(binary, log, step, clean)
    failures = {}
    for defect, target in (
        ("omitted", "0"),
        ("extra", "children"),
        ("verb", "0.command[1]"),
        ("expected_exit", "0.expected_exit"),
        ("time", "0.duration"),
        ("stream", "0.stderr"),
        ("input", "inputs.keys.length"),
        ("result", "observed.filled"),
        ("counts", "counts.executed"),
    ):
        changed = deepcopy(clean)
        runs = changed["runs"]
        first = runs[0]
        if defect == "omitted":
            runs.pop()
        elif defect == "extra":
            runs.append(deepcopy(first))
        elif defect == "verb":
            first["command"][1] = "order-timing"
        elif defect == "expected_exit":
            first["expected_exit"] = 2
        elif defect == "time":
            first["elapsed_ns"] = 0
        elif defect == "stream":
            first.update(stderr=first["stdout"], stderr_sha256=first["stdout_sha256"])
        elif defect == "input":
            changed["inputs"] = {}
        elif defect == "result":
            changed["observed"]["filled"] -= 1
        else:
            changed["counts"]["executed"] += 1
        check(defect + ".changed", True, changed != clean)
        log["activated"] = True
        try:
            reopen(binary, log, step, changed)
        except (Divergence, Mismatch) as error:
            where = error.record.get("where", error.record.get("field"))
            check(defect + ".detector", step + "." + target, where)
            if PLANT == BINDING:
                raise
            failures[defect] = where
        else:
            raise Mismatch("unexpected_pass", defect, "accepted")
    return {"control": log["inputs"][path], "rejected_at": failures}


def coverage(binary, context):
    runs, refused, sums = 0, 0, {}
    for step in STEPS[:-1]:
        log = load(step + ".json")
        result = reopen(binary, context, step, log)
        runs += len(log["runs"])
        refused += sum(run["raw_exit"] == 2 for run in log["runs"])
        if step in JOBS or step in ("zero", "partial"):
            sums[step] = {
                "reused": result["work"]["reused"],
                "rebuilt": result["work"]["rebuilt"],
                "validated": result["work"]["compared"],
                "avoided": result["assignments_avoided"],
                "peak_bytes": result["work"]["peak_bytes"],
                "elapsed_ns": log["runs"][0]["elapsed_ns"],
            }
    check("native_total", 29, runs)
    check("refused", 8, refused)
    return {
        "commands": runs,
        "refused": refused,
        "rejected_mutants": len(PROBES),
        "work": sums,
        "performance_qualified": False,
    }


def produce(binary, step, log, reader=None):
    if step == "coverage":
        return coverage(binary, log)
    if step == BINDING:
        return capture_binding(binary, log)
    if step in MEMORY_PROBES:
        return audit_memory(step, log)
    if step in SEMANTIC_PROBES:
        view = "policies" if step == "no_cross_actor_cache" else "grid"
        path = Path(f"validate-{view}-runs/comparison.stdout")
        log["inputs"] = {str(p): digest_file(p) for p in (cold(view), path)}
        return detect(step, load(cold(view)), load(path)["result"], log)
    ex = reader if reader is not None else Execution(binary, log)
    if step.startswith("cold-"):
        return reference(ex, step[5:])
    if step == "layout":
        return layout(ex)
    if step in ("disabled", "restore"):
        return restore(ex, step == "disabled")
    if step in INVALID:
        request = {"schema": SCHEMA, "view": "policies", "mode": "reuse"}
        if step == "duplicate":
            request["visit"] = [0] * 192
        else:
            request[step] = "operator"
        call(ex, step, "bundle-reuse", encode(request), 2, "bundle-reuse: " + INVALID[step] + "\n")
        confirm_refusal(ex, "invalid")
        return {"rejected": INVALID[step], "disclosed_bytes": 0}
    return compare(ex, step)


def expected(step):
    if step == "layout":
        return "zero arms publish no result and reserve an equal cost per slot for both rosters"
    if step in PROBES:
        return "passing native control followed by an exact field rejection"
    if step in INVALID:
        return INVALID[step]
    if step in ("budget", "slice"):
        return "work_budget, missing arms declared and no partial result"
    if step in ("restore", "disabled"):
        return "byte-identical outputs for all native commands"
    if step.startswith("cold-"):
        return "pinned independent Shortline oracle"
    if step == "coverage":
        return {"native_children": 29, "native_refusals": 8, "detected": len(PROBES)}
    return "every cold field, hit, fallback, slice, byte limit and work count agrees"


def plan(predicate):
    if PLANT and PLANT not in PROBES:
        raise ValueError("unknown reuse plant")
    full = prefix_counts("coverage")
    return {
        "bead": "BDX-0067",
        "byte_budget": 8 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "views": COMMANDS,
            "seeds": [42, 20261222],
            "controls": PROBES,
            "evaluator_only": True,
            "incremental_max_bytes": MAX,
            "expected_children": full["native_children"],
            "expected_invalid": full["invalid"],
            "expected_budget_stops": full["work_budget"],
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "required": True,
                "predicate": predicate,
                "fixture_id": "shortline-reuse-" + n,
                "record": [
                    "case_id",
                    "seed",
                    "configuration",
                    "expected",
                    "observed",
                    "inputs",
                    "runs",
                    "activated",
                    "first_mismatch",
                    "counts",
                ],
            }
            for n in STEPS
        ],
    }


def child_counts(done):
    runs = [r for x in done for r in x["runs"]]
    rejected = [r for r in runs if r.get("raw_exit") == 2]
    verified = [r.get("refusal") for r in rejected if r.get("expected_exit") == 2]
    budget, invalid = verified.count("work_budget"), verified.count("invalid")
    return {
        "native_children": len(runs),
        "raw_exit_2": len(rejected),
        "refusals": budget + invalid,
        "work_budget": budget,
        "invalid": invalid,
    }


def counts(step, log):
    i = STEPS.index(step)
    done = []
    for prior in STEPS[:i]:
        try:
            previous = load(prior + ".json")
            if (
                isinstance(previous, dict)
                and previous.get("case_id") == prior
                and isinstance(previous.get("runs"), list)
                and all(isinstance(r, dict) for r in previous["runs"])
            ):
                done.append(previous)
        except (OSError, ValueError):
            # Missing or unreadable records cannot be credited. Coverage
            # reopens every required case and reports the first bad one.
            continue
    done.append(log)
    passed = sum(x.get("ok") is True for x in done)
    unexpected = sum(
        isinstance(x.get("first_mismatch"), dict)
        and x["first_mismatch"].get("field") == "unexpected_pass"
        or any(r.get("expected_exit") == 2 and r.get("raw_exit") == 0 for r in x["runs"])
        for x in done
    )
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "passed": passed,
        "failed": len(done) - passed,
        "missing": i + 1 - len(done),
        "skipped": 0,
        "unexecuted": len(STEPS) - i - 1,
        "unexpected_pass": unexpected,
        "activated": sum(x.get("activated") is True for x in done),
        **child_counts(done),
    }


def run(binary, step):
    log = {
        "case_id": step,
        "source_head": revision(),
        "source_sha256": PIN,
        "binary_sha256": digest_file(binary),
        "host": [platform.system(), platform.machine()],
        "seed": None,
        "configuration": {},
        "inputs": {},
        "runs": [],
        "expected": expected(step),
        "observed": None,
        "ok": False,
        "activated": False,
        "first_mismatch": None,
    }
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except (Divergence, Mismatch) as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (
        ValueError,
        IndexError,
        KeyError,
        StopIteration,
        TypeError,
        OSError,
        subprocess.SubprocessError,
    ) as error:
        log["first_mismatch"] = {"field": type(error).__name__, "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    log["counts"] = counts(step, log)
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else 2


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
