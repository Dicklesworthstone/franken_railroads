"""BDX-0059 native integration cases and declared artifact-step producers."""

import argparse
from copy import deepcopy
from itertools import product
import os
from pathlib import Path
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from order_oracle import (ARMS, EARLY, FEEDER, LATE, PIN, Divergence, World, arm_bytes,
                          decode, encode, facts, fixture, inspect, native_rows, same, sha)


def write(path, data):
    with Path(path).open("xb") as output:
        output.write(data)


def invoke(binary, label, raw, log, verb="assign-car-orders"):
    path = label + ".input.json"
    write(path, raw)
    args = [verb, "--scenario", path]
    run = dict(command=args, input_sha256=sha(raw), raw_exit=None,
               stdout=label + ".stdout", stderr=label + ".stderr")
    log["runs"].append(run)
    start = time.monotonic_ns()
    with Path(run["stdout"]).open("xb") as stdout, Path(run["stderr"]).open("xb") as stderr:
        child = subprocess.run([binary, *args], stdout=stdout, stderr=stderr, timeout=120)
    out, err = Path(run["stdout"]).read_bytes(), Path(run["stderr"]).read_bytes()
    run.update(raw_exit=child.returncode, elapsed_ns=time.monotonic_ns() - start,
               stdout_sha256=sha(out), stderr_sha256=sha(err))
    if err:
        print(err.decode(errors="replace"), file=sys.stderr, end="")
    same("native_exit", label, 0, child.returncode)
    same("native_diagnostics", label, 0, len(err))
    return decode(out)


def check_arm(key, row):
    return inspect(arm_bytes(key), row["report"], baseline=key, attempts=row["attempts"])


def permuted(raw):
    model = decode(raw)
    for batch in model["batches"]:
        batch["orders"].reverse()
    model["inventory"].reverse()
    return encode(model)


def replay(binary, key, row, log):
    raw = arm_bytes(key)
    result = check_arm(key, row)
    direct = invoke(binary, key, raw, log)
    same("standalone", key, row["report"], direct)
    other = permuted(raw)
    reverse = invoke(binary, key + "-reverse", other, log)
    same("order_permutation", key, facts(direct), facts(reverse))
    same("timetable", key, direct["timetable_digest"], reverse["timetable_digest"])
    check = inspect(other, reverse)
    for field in ("visited", "feasible", "best", "maximizers", "chosen", "gap"):
        same("order_permutation", key + "." + field, result[field], check[field])
    return result


def altered(name):
    model = decode(arm_bytes(list(ARMS)[6 if name == "greedy_gap" else 0]))
    first, last = (b["orders"] for b in model["batches"])
    cars = {c["car"]: c for c in model["inventory"]}
    if name == "unavailable":
        cars[2]["available_ms"] = 600_001
    elif name == "repair":
        cars[2]["mechanical"] = "repair_only"
    elif name == "permission":
        cars[2]["may_serve"] = [8]
    elif name == "different_type":
        cars[5]["car_type"] = 1
    elif name == "occupied":
        cars[2]["stock"] = "loaded"
    elif name in ("equal_cutoff", "missed_window"):
        for req in first + last:
            if req["id"] == 100:
                req["loading_ms"] = 1_800_000 + int(name == "missed_window")
    elif name == "failed_retry":
        last.append(deepcopy(first[1]))
    elif name == "greedy_gap":
        # The only car authorized at both sites is already on the spot.
        # The first order could instead use the feeder and leave it free.
        cars[3]["may_serve"] = [7, 8]
        first[1]["site"] = 8
    else:
        raise ValueError(name)
    return encode(model)


CHANGES = ("unavailable", "repair", "permission", "different_type", "occupied", "equal_cutoff",
           "missed_window", "failed_retry", "greedy_gap")


def change_check(binary, name, log):
    raw = altered(name)
    report = invoke(binary, name, raw, log)
    result = inspect(raw, report)
    if name == "greedy_gap":
        same("changed_optimum", name, [2, 3, 1], [result[k] for k in ("filled", "best", "gap")])
        witness = ((2, EARLY), (3, EARLY), (4, LATE))
        same("changed_optimum", name, True, witness in result["maximizers"])
    if name == "different_type":
        same("newly_eligible", name, [2, 3, 4, 5], result["eligible"])
        same("new_census", name, 729, result["visited"])
    if name in ("repair", "permission", "occupied"):
        same("eligibility", name, [3, 4], result["eligible"])
    if name == "failed_retry":
        same("failed_retry", name, ["accepted_shortfall", "replayed"],
             [a["state"] for a in result["attempts"] if a["order"] == "101"])
    return result


def replace_car(report, order, car):
    for row in report["orders"] + [r for b in report["batches"] for r in b["orders"]]:
        if row["order"] == str(order):
            row["assignments"][0]["car"] = str(car)


# name -> baseline mask, changed control (if any), first expected rejection
MUTANTS = {
    "missing_tuple": (0, None, "census"),
    "repeated_tuple": (0, None, "census"),
    "priority_preserving_tie": (1, None, "selection"),
    "report_visibility": (2, None, "report_unavailable"),
    "path_has_capacity": (0, None, "capacity"),
    "cutoff_is_strict": (0, "equal_cutoff", "loaded_cutoff"),
    "failed_order_retry": (0, "failed_retry", "retry"),
    "failed_retry_capacity": (0, "failed_retry", "book"),
    "repair_car": (0, None, "mechanical"),
    "wrong_type": (0, None, "car_type"),
    "wrong_site": (0, "permission", "site_not_permitted"),
    "unavailable_feeder": (0, "unavailable", "empty_cutoff"),
    "changed_as_original": (0, "greedy_gap", "source"),
    "wrong_attempt_usage": (0, None, "attempts"),
    "wrong_reason": (0, None, "book"),
    "wrong_path": (0, None, "book"),
    "spent_on_replay": (0, None, "book"),
}


def negative(name, rows, changed=None, *, plant=False):
    mask, change, expected = MUTANTS[name]
    key = list(ARMS)[mask]
    if change:
        raw, report, kwargs = altered(change), deepcopy(changed), {}
    else:
        raw, report = arm_bytes(key), deepcopy(rows[key]["report"])
        kwargs = dict(baseline=key, attempts=deepcopy(rows[key]["attempts"]))
    control = inspect(raw, report, **kwargs)
    before = sha(encode([report, kwargs]))
    first, last = report["batches"]
    if name in ("missing_tuple", "repeated_tuple"):
        tuples = list(product(World(raw).choices, repeat=3))
        if name == "missing_tuple":
            tuples.pop()
        else:
            tuples[-1] = tuples[0]
        kwargs["candidates"] = tuples
    elif name == "priority_preserving_tie":
        replace_car(report, 100, 3)
        replace_car(report, 101, 2)
        same("control", name, True, ((3, EARLY), (2, LATE), None) in control["maximizers"])
    elif name in ("report_visibility", "repair_car", "wrong_type", "wrong_site", "unavailable_feeder"):
        replace_car(report, 100, {"report_visibility": 4, "repair_car": 1, "wrong_type": 5}.get(name, 2))
    elif name == "path_has_capacity":
        # Lift a real second feeder use from the two-place feeder case.
        report["orders"][1] = deepcopy(rows[list(ARMS)[1]]["report"]["orders"][1])
    elif name == "cutoff_is_strict":
        assignment = report["orders"][0]["assignments"][0]
        same("control", name, 3_600_000, assignment["loaded_ready_ms"])
        assignment["loaded"] = deepcopy(rows[key]["report"]["orders"][0]["assignments"][0]["loaded"])
    elif name in ("failed_order_retry", "failed_retry_capacity"):
        retry = next(row for row in last["orders"] if row["order"] == "101")
        same("control", name, [True, 1], [retry["replayed"], retry["unfilled_cars"]])
        if name == "failed_order_retry":
            retry["assignments"] = deepcopy(first["orders"][0]["assignments"])
            retry.update(assigned_cars=1, unfilled_cars=0)
        else:
            last["utilization"][0]["booked_cars"] += 1
    elif name == "changed_as_original":
        kwargs.update(baseline=key, attempts=rows[key]["attempts"])
    elif name == "wrong_attempt_usage":
        kwargs["attempts"][3]["remaining_after"][FEEDER] -= 1
    elif name == "wrong_reason":
        first["orders"][1]["rejected"][2]["full_section"]["service"] = EARLY
        report["orders"][1] = deepcopy(first["orders"][1])
    elif name == "wrong_path":
        for row in (first["orders"][0], last["orders"][0], report["orders"][0]):
            row["assignments"][0]["empty"]["legs"][0]["arrive_ms"] += 1
    elif name == "spent_on_replay":
        last["utilization"][0]["booked_cars"] += 1
    else:
        raise ValueError(name)
    after = sha(encode([report, kwargs]))
    same("activation", name, True, before != after)
    try:
        inspect(raw, report, **kwargs)
    except Divergence as exc:
        if plant:
            raise
        same("mutant", name, expected, exc.record["check"])
        if name == "priority_preserving_tie":
            same("first_reservation", name, "100", exc.record["where"])
        if name == "path_has_capacity":
            same("first_overdraw", name, (FEEDER, [100, 101]), exc.record["actual"])
        return dict(control=before, mutant=after, rejected_at=exc.record)
    raise Divergence("unexpected_pass", name, expected, "accepted")


ROSTER_DEFECTS = ("missing_case", "duplicate_case")
STEPS = ("native-grid", *ARMS, *CHANGES, *MUTANTS, *ROSTER_DEFECTS, "coverage")
PLANT = os.environ.get("E2E_PLANT", "")


def roster_defect(grid, name):
    native_rows(grid)
    mutant = deepcopy(grid)
    if name == "missing_case":
        mutant["cases"].pop(32)
    else:
        mutant["cases"][32] = deepcopy(mutant["cases"][0])
    before, after = sha(encode(grid)), sha(encode(mutant))
    same("activation", name, True, before != after)
    try:
        native_rows(mutant)
    except Divergence as exc:
        if PLANT == name:
            raise
        same("mutant", name, "roster", exc.record["check"])
        return dict(control=before, mutant=after, rejected_at=exc.record)
    raise Divergence("unexpected_pass", name, "roster", "accepted")


def plan(predicate):
    if PLANT and PLANT not in (*MUTANTS, *ROSTER_DEFECTS):
        raise ValueError("unknown BDX-0059 plant")
    return dict(
        bead="BDX-0059", byte_budget=8 * 1024 * 1024, plant=PLANT or None,
        breakdown=dict(input_sha256=PIN, reality="no-claim", baseline=len(ARMS),
                       changed=list(CHANGES), negatives=[*MUTANTS, *ROSTER_DEFECTS], permutations=len(ARMS)),
        steps=[dict(step=name, object=name + ".json", kind="artifact_step", required=True,
                    fixture_id=PIN, predicate=predicate,
                    record=["case_id", "input_sha256", "expected", "observed", "runs", "first_mismatch", "counts"])
               for name in STEPS])


def census_totals(cases):
    same("coverage", "original keys", list(ARMS), list(cases))
    result = {field: sum(c[field] for c in cases.values())
              for field in ("visited", "feasible", "tied", "filled", "best", "gap")}
    same("coverage", "baseline tuples", 32_928, result["visited"])
    result["arms"] = len(cases)
    return result


def load(name):
    return decode(Path(name).read_bytes())


def coverage():
    observed = {}
    for step in STEPS[:-1]:
        log = load(step + ".json")
        same("coverage", step, [step, True], [log["case_id"], log["ok"]])
        for run in log["runs"]:
            for field in ("stdout", "stderr"):
                same("capture", run[field], run[field + "_sha256"], sha(Path(run[field]).read_bytes()))
        observed[step] = log["observed"]
    result = census_totals({key: observed[key] for key in ARMS})
    result["permutations"] = sum(observed[key]["reversed"] for key in ARMS)
    result["changed"] = len(CHANGES)
    result["changed_gaps"] = {k: observed[k]["gap"] for k in CHANGES}
    targets = {k: v[2] for k, v in MUTANTS.items()}
    targets.update(dict.fromkeys(ROSTER_DEFECTS, "roster"))
    result["mutants_rejected"] = sum(observed[k]["rejected_at"]["check"] == reason
                                     for k, reason in targets.items())
    same("coverage", "rejected mutants", len(targets), result["mutants_rejected"])
    same("coverage", "permutations", 96, result["permutations"])
    return result


def produce(binary, step, log):
    if step == "native-grid":
        grid = invoke(binary, step, fixture(), log, "compare-car-orders")
        rows = native_rows(grid)
        return dict(arms=len(rows), sha256=log["runs"][0]["stdout_sha256"])
    if step == "coverage":
        return coverage()
    if step in CHANGES:
        return change_check(binary, step, log)
    grid = load("native-grid.stdout")
    if step in ROSTER_DEFECTS:
        return roster_defect(grid, step)
    rows = native_rows(grid)
    if step in ARMS:
        return dict(**replay(binary, step, rows[step], log), reversed=True)
    change = MUTANTS[step][1]
    return negative(step, rows, load(change + ".stdout") if change else None, plant=step == PLANT)


def counts(step, log):
    """Report pending steps separately even if this failure stops the runner."""
    index = STEPS.index(step)
    done = [load(s + ".json") for s in STEPS[:index] if Path(s + ".json").is_file()]
    done.append(log)
    return dict(enrolled=len(STEPS), executed=len(done), failed=sum(not x["ok"] for x in done),
                unexpected_pass=sum((x["first_mismatch"] or {}).get("check") == "unexpected_pass"
                                    for x in done),
                native_refusals=sum(r["raw_exit"] == 2 for x in done for r in x["runs"]),
                skipped=sum(x.get("skipped", False) for x in done),
                missing=index + 1 - len(done), unexecuted=len(STEPS) - 1 - index)


def step_log(binary, step):
    if step not in STEPS:
        raise ValueError(step)
    if step in ARMS:
        expected = dict(feasible_selection=True, selection_matches=True, gap=0, visited=343, reversed=True)
    elif step in MUTANTS or step in ROSTER_DEFECTS:
        check = MUTANTS[step][2] if step in MUTANTS else "roster"
        expected = dict(rejected_at=check) if step != PLANT else dict(valid_control=True)
    elif step in CHANGES:
        expected = dict(feasible_selection=True, selection_matches=True, baseline=False)
    else:
        expected = dict(arms=len(ARMS))
    input_id = sha(arm_bytes(step)) if step in ARMS else PIN
    if step in CHANGES:
        input_id = sha(altered(step))
    if step in MUTANTS:
        mask, change, _ = MUTANTS[step]
        input_id = sha(altered(change) if change else arm_bytes(list(ARMS)[mask]))
    log = dict(case_id=step, input_sha256=input_id, expected=expected, observed=None,
               ok=False, runs=[], first_mismatch=None)
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except Divergence as exc:
        log["first_mismatch"] = exc.record
        print(f"{step}: {exc}", file=sys.stderr)
    except (KeyError, TypeError, IndexError, ValueError) as exc:
        log["first_mismatch"] = dict(check="schema", error=str(exc))
        print(f"{step}: {exc}", file=sys.stderr)
    log["counts"] = counts(step, log)
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else 2


def integration(binary, name, grid):
    """Rust supplies fresh compare-car-orders stdout and checks its input digests."""
    rows = native_rows(grid)
    if name == "full_tuple_census":
        return dict(**census_totals({k: check_arm(k, row) for k, row in rows.items()}),
                    missing=negative("missing_tuple", rows), repeated=negative("repeated_tuple", rows))
    if name in ROSTER_DEFECTS:
        return roster_defect(grid, name)
    if name in CHANGES:
        return change_check(binary, name, dict(runs=[]))
    change = MUTANTS[name][1]
    control = invoke(binary, change, altered(change), dict(runs=[])) if change else None
    return negative(name, rows, control)


def executable(value):
    path = Path(value)
    if not path.is_absolute() or not path.is_file() or not os.access(path, os.X_OK):
        raise argparse.ArgumentTypeError("expected an absolute path to an executable xtask")
    return path.resolve(strict=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    for action, names in (("step", STEPS), ("integration", ("full_tuple_census", *CHANGES,
                                                            *MUTANTS, *ROSTER_DEFECTS))):
        command = commands.add_parser(action)
        command.add_argument("binary", type=executable)
        command.add_argument("name", choices=names)
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
    elif args.action == "integration":
        result = integration(args.binary, args.name, decode(sys.stdin.buffer.read()))
        print(encode(result).decode())
    else:
        return step_log(args.binary, args.name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
