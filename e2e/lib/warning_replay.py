"""BDX-0063 artifact steps. Verify a native valuation without borrowing its scorer."""

import argparse
import os
import subprocess
import sys
from functools import partial
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_journey import Execution, digest_file, executable, write
from order_oracle import (
    ARMS,
    PIN,
    Divergence,
    arm_bytes,
    decode,
    encode,
    fixture,
    inspect,
    native_rows,
    same,
    sha,
)
from order_timing import replay_actor
from test_warning_oracle import CASES, branch_binding
from warning_oracle import (
    ACCURACY,
    ACTIONS,
    KEY,
    LAW,
    PARTITIONS,
    TIMELINE,
    Roster,
    act,
    channel,
    check_history,
    compare,
    expand,
    fraction,
    header,
    offer,
    policy,
    rule,
    search,
    stock,
    support_only,
)

STUDIES = {kind: offer(kind) for kind in PARTITIONS}
STUDIES.update({f"q{q}": offer(rates=(q, q), fees=(150, 150)) for q in ACCURACY})
CALIBRATION = tuple(STUDIES)
STUDIES.update(
    {
        "asymmetric": offer(rates=(16, 18), fees=(0, 400)),
        "inverted": offer(rates=(0, 0)),
        "constant": offer(rates=(20, 0), fees=(None, 0)),
        "uncorrelated": offer(rates=(3, 17)),
        "just-below": offer(rates=(16, 16), fees=(146, 146)),
        "break-even": offer(rates=(16, 16), fees=(147, 147)),
        "latency": offer(rates=(16, 16), fees=(146, 146), delay=2),
        "at-purchase": offer(delivered_ms=-1),
        "too-late": offer(delivered_ms=0, expires_ms=1),
        "unlicensed": offer(licensed=False),
        "absent": offer(delivered_ms=None),
        "expired": offer(expires_ms=-1),
        "support": offer(law=None, budget=64),
        "zero-late": offer(law=(10, 10, 0), fees=(0, None)),
        "unpriced": offer(fees=(0, None)),
        "budget": offer(budget=4095),
    }
)
INVALID = {
    "bad-rate": (
        offer(rates=(21, 12)),
        "warning rates must be twentieths from 0 to 20",
    ),
    "bad-clock": (offer(issued_ms=-1), "invalid synthetic signal clock"),
    "missing-price": (offer(fees=(0,)), "one price is required for each signal class"),
    "zero-law": (offer(law=(0, 0, 0)), "empty probability law"),
    "future-field": (
        dict(offer(), lag_ms=2),
        "expected the frozen Shortline scenario or a warning study",
    ),
}
STEPS = (
    "books",
    *ARMS,
    *CASES,
    "fresh-branches",
    "branch_binding",
    "calibration",
    *STUDIES,
    *INVALID,
    "public-only",
    "coverage",
)
PLANT = os.environ.get("FRR_WARNING_ORACLE_PLANT", "")
DETECTORS = {
    "blind_policy_pair": "investment",
    "binary_rule_counts": "enumeration",
    "split_invariance": "split",
    "accuracy_endpoints": "accuracy",
    "zero_mass_state": "support",
    "receipt_misbinding": "binding",
    "exhaustion_is_unresolved": "budget",
    "future_stock": "submission",
    "event_order": "signal_delivery",
    "branch_binding": "binding",
}


def read(path):
    return decode(Path(path).read_bytes())


def plan(predicate):
    if PLANT and PLANT not in DETECTORS:
        raise ValueError("unknown warning-oracle plant")
    return {
        "bead": "BDX-0063",
        "byte_budget": 8 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "source_sha256": PIN,
            "reality": "no-claim",
            "order": TIMELINE,
            "arms": {k: sha(arm_bytes(k)) for k in ARMS},
            "studies": STUDIES,
            "refused": INVALID,
            "controls": list(DETECTORS),
            "detectors": DETECTORS,
            "mappings": {"fixed": 64, "binary": 4096, "full": 262144},
            "history_count": 192,
            "replay": list(CALIBRATION),
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "fixture_id": PIN,
                "required": True,
                "predicate": predicate,
                "record": [
                    "case_id",
                    "inputs",
                    "expected",
                    "observed",
                    "runs",
                    "first_mismatch",
                    "counts",
                ],
            }
            for n in STEPS
        ],
    }


def checked_reply(label, command, code, out, err, refusal):
    if refusal is not None:
        same("refusal", label, [2, 0, f"{command}: {refusal}\n"], [code, len(out), err])
        return {"refused": refusal}
    same("process", label, [0, ""], [code, err])
    return decode(out)


def invoke(ex, label, command, raw, refusal=None):
    code, out, err = ex.invoke(label, [command, "--scenario", ex.save(label, raw)])
    return checked_reply(label, command, code, out, err, refusal)


def check_arm(fetch, key, grid):
    row = native_rows(grid)[key]
    raw = arm_bytes(key)
    direct = fetch("book", "assign-car-orders", raw)
    same("native_identity", key, row["report"], direct)
    proof = inspect(raw, direct, baseline=key, attempts=row["attempts"])
    return {
        "input_digest": direct["input_digest"],
        "scenario_sha256": sha(raw),
        "chosen": proof["chosen"],
        "visited": proof["visited"],
        "feasible": proof["feasible"],
        "filled": proof["filled"],
        "attempts": proof["attempts"],
    }


def branches(study, instructions, label):
    traces = expand(study, instructions)
    check_history(study, instructions, traces)
    for (message, lag), entry in traces.items():
        yield f"{label}-{message}-{lag}", message, lag, entry


def replay(fetch, roster, study, instructions, label):
    """Open a new book even for identical masks under different public messages."""
    results = []
    for stem, message, lag, entry in branches(study, instructions, label):
        key = entry["receipt"]
        raw = arm_bytes(key)
        observed = fetch(stem, "assign-car-orders", raw)
        roster.bind(key, raw, observed)
        first = next(r for r in observed["orders"] if r["order"] == "101")
        same(
            "submission",
            key,
            ACTIONS.index(entry["events"][-1]["action"]),
            first["evaluated_at_ms"],
        )
        results.append(
            {
                "message": message,
                "regime": lag,
                "events": entry["events"],
                "book": key,
                "fills": observed["assigned_cars"],
                "input_digest": observed["input_digest"],
            }
        )
    return results


def fresh_branches(fetch, roster):
    # Replay every maximizing class of the evaluated offer even when it is
    # too expensive to buy. Keep the actual no-purchase instruction separate.
    results = {}
    for name in CALIBRATION:
        study = STUDIES[name]
        result, evidence = compare(roster, study)
        branches = replay(fetch, roster, study, evidence["instructions"], name)
        results[name] = {
            "mapping": evidence,
            "gross": result["gross_gain"],
            "net": result["net_gain"],
            "advisory": result["recommendation"],
            "frequency": result["frequency"],
            "offered_branches": branches,
        }
    return results


def calibration(fetch, roster):
    report = fetch("control", "report-warning", fixture())
    header(roster, report)
    c = report["calibration"]
    same("source", "law", list(LAW), c["law"])
    same("source", "partitions", 5, len(c["partitions"]))
    same("source", "accuracy", 7, len(c["warnings"]))
    coarsest = []
    for name, actual in zip(CALIBRATION, c["partitions"] + c["warnings"], strict=True):
        study = STUDIES[name]
        expected, _ = compare(roster, study)
        if name in PARTITIONS:
            same("driver", name, study["driver"], actual["driver"])
            if expected["value"] == expected["full_information"]:
                coarsest.append((len(expected["classes"]), study["driver"]["forecast"]))
        else:
            same("study", name, study, actual["study"])
        same("valuation", name, expected, actual["result"])
    fewest = min(k for k, _ in coarsest)
    same("sufficiency", "messages", fewest, c["least_classes"])
    same(
        "sufficiency",
        "partitions",
        [signal for k, signal in coarsest if k == fewest],
        c["least_informative"],
    )
    same(
        "support", "without prior", support_only(roster)["fallback"], c["support_only"]
    )
    same("sensitivity", "weights", 11, len(c["late_mass"]))
    changes = []
    for k, actual in enumerate(c["late_mass"]):
        weights = [10, 10 - k, k]
        fixed = search(roster, channel("blind"), tuple(enumerate(weights)))
        optimum = fixed["classes"][0]
        same(
            "sensitivity",
            str(k),
            {"weights": weights, "value": fixed["value"], "optimum": optimum},
            actual,
        )
        if len(optimum["ties"]) > 1:
            # The crossing uses twice the state weights to avoid half units.
            doubled = search(
                roster,
                channel("blind"),
                tuple((s, 2 * m) for s, m in enumerate(weights)),
            )
            changes.append(
                {
                    "p2": fraction(k, 20),
                    "optimum": doubled["classes"][0],
                    "value": doubled["value"],
                }
            )
    same("sensitivity", "crossings", changes, c["switches"])
    return {
        "partitions": len(PARTITIONS),
        "noise": len(ACCURACY),
        "minimum": c["least_informative"],
        "changes": changes,
        "envelope": roster.envelope,
    }


def public_turns(roster, native):
    same("timing", "source", PIN, native["source_sha256"])
    schedule = {}
    for t in native["trajectories"]:
        w = t["world"]
        key = (w["mask"], w["encoding"], w["lag_ms"])
        if key in schedule:
            raise Divergence("timing", "duplicate", "one per history", key)
        schedule[key] = t
    same("timing", "trajectories", 192, len(schedule))
    turns = []
    for i in range(64):
        p = policy(i)
        for lag in range(3):
            t = schedule[p["mask"], p["encoding"], lag]
            payload = {"rule": rule(i), "observation": stock(p["mask"], lag)}
            expected = act(payload["rule"], payload["observation"])
            wait = ACTIONS.index(expected["action"])
            receipt = roster.books[KEY[lag, wait, p["mask"]]]
            actor = {
                "input": payload,
                "decision": expected,
                "subsequent": [stock(p["mask"], lag, tick) for tick in (1, 2)],
            }
            same("timing", "public history", actor, t["actor"])
            same(
                "timing",
                "receipt",
                [wait, receipt["scenario_sha256"], receipt["report"]["batches"]],
                [t["submitted_ms"], t["scenario_sha256"], t["batches"]],
            )
            turns.append((encode(payload), encode(expected)))
    return sorted(turns)


def public_only(ex, roster):
    """Rerun in an empty directory with public stdin and no environment."""
    turns = public_turns(roster, invoke(ex, "timing", "order-timing", fixture()))
    empty = Path("empty")
    empty.mkdir(mode=0o700)
    previous = {}
    # The actor receives no path, evaluator key, seed, signal or protected
    # clock. Ordering depends on the public bytes alone.
    for ordinal, (raw, expected) in enumerate(turns):
        name = str(ex.root / f"input-{ordinal:03}")
        path = name + ".input.json"
        ex.log["inputs"][path] = sha(raw)
        # Use the same isolated invocation protocol as the desk tests.
        # Expected actions above come from the independently generated prefix.
        output = replay_actor(ex.binary, raw, name, ex.log, decode(expected))
        ex.log["runs"][-1]["stdin"] = path
        same("twins", name, previous.setdefault(raw, sha(output)), sha(output))
        same("private_channel", name, [], [p.name for p in empty.iterdir()])
    return public_summary(len(turns), len(previous))


def public_summary(turns, distinct):
    same("public_only", "prefixes", 12, distinct)
    same("public_only", "decisions", 192, turns)
    return {
        "replays": turns,
        "distinct_inputs": distinct,
        "duplicate_prefixes": turns - distinct,
    }


def study_check(fetch, roster, name):
    study = STUDIES[name]
    expected, witness = compare(roster, study)
    report = fetch("offer", "report-warning", encode(study))
    header(roster, report)
    same("request", name, study, report["study"])
    result = report["result"]
    same("valuation", name, expected, result)
    fresh = []
    if "recommendation" in result:
        fresh = replay(fetch, roster, study, result["recommendation"], "selected")
    return {"result": result, "mappings": witness, "selected": fresh}


def expected_runs(name, roster):
    """Derive ordered requests from the study and checked grid, never from the log."""
    if name == "books":
        yield "grid", "compare-car-orders", fixture(), None
    elif name in ARMS:
        yield "book", "assign-car-orders", arm_bytes(name), name
    elif name == "public-only":
        yield "timing", "order-timing", fixture(), None
        turns = public_turns(roster, read("public-only-runs/timing.stdout"))
        for ordinal, (raw, decision) in enumerate(turns):
            yield f"input-{ordinal:03}", "decide-order", raw, decision
    elif name == "calibration":
        yield "control", "report-warning", fixture(), None
    elif name in INVALID:
        yield "bad", "report-warning", encode(INVALID[name][0]), None
    elif name == "fresh-branches" or name in STUDIES:
        for key in CALIBRATION if name == "fresh-branches" else (name,):
            study = STUDIES[key]
            result, witness = compare(roster, study)
            if name == "fresh-branches":
                label, rules = key, witness["instructions"]
            else:
                yield "offer", "report-warning", encode(study), None
                if "recommendation" not in result:
                    continue
                label, rules = "selected", result["recommendation"]
            for stem, _, _, entry in branches(study, rules, label):
                receipt = entry["receipt"]
                yield stem, "assign-car-orders", arm_bytes(receipt), receipt
    elif name not in DETECTORS:
        raise Divergence("coverage", name, "known step", name)


def verify_runs(binary, name, log, roster):
    """Match each command and both captures to one specific expected invocation."""
    inputs, actors, replies = {}, {}, {}
    for i, (label, command, raw, target) in enumerate(expected_runs(name, roster)):
        where = f"{name}.{i}"
        if i >= len(log["runs"]):
            raise Divergence("binding", where, label, "missing run")
        record = log["runs"][i]
        stem = f"{name}-runs/{label}"
        actor = command == "decide-order"
        path = stem + (".input.json" if actor else ".json")
        if path in inputs:
            raise Divergence("binding", where, "unique input", path)
        inputs[path] = sha(raw)
        args = (
            [command, "--stdin"]
            if actor
            else [str(binary), command, "--scenario", path]
        )
        same("binding", where + ".command", args, record["command"])
        same("binding", where + ".stdin", actor, "stdin" in record)
        elapsed = record.get("elapsed_ns")
        same("binding", where + ".duration", True, type(elapsed) is int and elapsed > 0)
        if actor:
            same("binding", where + ".stdin", path, record["stdin"])
            same("actor", where + ".digest", inputs[path], record["input_sha256"])
        same("input", path, inputs[path], digest_file(path))
        same("exit", where, 2 if name in INVALID else 0, record["raw_exit"])
        streams = {}
        for field in ("stdout", "stderr"):
            capture = stem + "." + field
            same("binding", where + "." + field, capture, record[field])
            streams[field] = Path(capture).read_bytes()
            same(
                "digest",
                where + "." + field,
                record[field + "_sha256"],
                sha(streams[field]),
            )
        refusal = INVALID[name][1] if name in INVALID else None
        reply = checked_reply(
            where,
            command,
            record["raw_exit"],
            streams["stdout"],
            streams["stderr"].decode(),
            refusal,
        )
        if command == "assign-car-orders":
            roster.bind(target, raw, reply)
        if actor:
            same("actor", where + ".decision", decode(target), reply)
            digest = record["stdout_sha256"]
            same("twins", where, actors.setdefault(raw, digest), digest)
        else:
            replies[label] = (command, inputs[path], refusal, reply)
    same("coverage", name + ".children", len(inputs), len(log["runs"]))
    same("coverage", name + ".inputs", inputs, log["inputs"])

    # Rebuild the decision and its supporting evidence from the checked bytes.
    # The summary stored alongside them is itself an assertion to test.
    def fetch(label, command, raw, refusal=None):
        verb, digest, reason, reply = replies.pop(label)
        same("binding", label, [command, sha(raw), refusal], [verb, digest, reason])
        return reply

    if name == "public-only":
        turns = public_turns(roster, fetch("timing", "order-timing", fixture()))
        observed = public_summary(len(turns), len(actors))
    else:
        observed = evaluate(fetch, binary, name, log, roster)
    same("binding", name + ".unused", [], sorted(replies))
    same("binding", name + ".observed", decode(encode(observed)), log["observed"])


def coverage(ex):
    cases = {}
    roster = Roster(read("books-runs/grid.stdout"))
    for name in STEPS[:-1]:
        log = read(name + ".json")
        same(
            "coverage",
            name,
            [name, ex.log["binary_sha256"], expectation(name), True, None],
            [
                log[k]
                for k in (
                    "case_id",
                    "binary_sha256",
                    "expected",
                    "ok",
                    "first_mismatch",
                )
            ],
        )
        verify_runs(ex.binary, name, log, roster)
        cases[name] = log
        same(
            "coverage",
            name + ".counts",
            counts(name, list(cases.values())),
            log["counts"],
        )
    for name in INVALID:
        same("coverage", name, 1, len(cases[name]["runs"]))
        same("refusal", name, INVALID[name][1], cases[name]["observed"]["refused"])
    for name, detector in DETECTORS.items():
        same(
            "detector",
            name,
            detector,
            cases[name]["observed"]["first_divergence"]["check"],
        )
    same("public_only", "children", 193, len(cases["public-only"]["runs"]))
    same("coverage", "offered branches", 54, len(cases["fresh-branches"]["runs"]))
    return {
        "arms": len(ARMS),
        "cases": len(STEPS),
        "visited": roster.visited,
        "feasible": roster.feasible,
        "native_children": sum(len(log["runs"]) for log in cases.values()),
        "refused": len(INVALID),
        "studies": len(STUDIES),
        "actors": 192,
        "controls": len(DETECTORS),
    }


def evaluate(fetch, binary, name, log, roster):
    if name == "books":
        grid = fetch("grid", "compare-car-orders", fixture())
        roster = Roster(grid)
        return {
            "arms": len(roster.books),
            "visited": roster.visited,
            "feasible": roster.feasible,
            "distinct": len({roster.canonical(i) for i in range(64)}),
            "envelope": roster.envelope,
        }
    if name in INVALID:
        study, diagnostic = INVALID[name]
        return fetch("bad", "report-warning", encode(study), refusal=diagnostic)
    if name in ARMS:
        return check_arm(fetch, name, read("books-runs/grid.stdout"))
    if name in DETECTORS:
        if name == "branch_binding":
            source = read("fresh-branches.json")
            same(
                "coverage",
                "branch_binding",
                [True, log["binary_sha256"]],
                [source["ok"], source["binary_sha256"]],
            )
            result = branch_binding(
                source, lambda log: verify_runs(binary, "fresh-branches", log, roster)
            )
        else:
            result = CASES[name](roster)
        if PLANT == name:
            raise Divergence(**result["first_divergence"])
        return result
    if name == "fresh-branches":
        return fresh_branches(fetch, roster)
    if name == "calibration":
        return calibration(fetch, roster)
    return study_check(fetch, roster, name)


def produce(binary, name, log):
    ex = Execution(binary, log)
    if name == "coverage":
        return coverage(ex)
    roster = None
    if name != "books" and name not in ARMS and name not in INVALID:
        roster = Roster(read("books-runs/grid.stdout"))
    if name == "public-only":
        return public_only(ex, roster)
    return evaluate(partial(invoke, ex), binary, name, log, roster)


def expectation(step):
    return {
        "raw_exit": 2 if step in INVALID else 0,
        "detector": DETECTORS.get(step),
    }


def exited(run, code):
    return type(run.get("raw_exit")) is int and run["raw_exit"] == code


def confirmed_refusal(entry):
    name = entry["case_id"]
    return (
        name in INVALID
        and entry["ok"] is True
        and entry["first_mismatch"] is None
        and len(entry["runs"]) == 1
        and exited(entry["runs"][0], 2)
        and entry["observed"] == {"refused": INVALID[name][1]}
    )


def counts(step, done):
    index = STEPS.index(step)
    runs = [run for entry in done for run in entry["runs"]]
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "failed": sum(s["ok"] is not True for s in done),
        "skipped": 0,
        "missing": index + 1 - len(done),
        "unexecuted": len(STEPS) - index - 1,
        "refusals": sum(confirmed_refusal(s) for s in done),
        "raw_exit_2": sum(exited(r, 2) for r in runs),
        "native_children": len(runs),
        "activated": sum(s["ok"] is True and s["case_id"] in DETECTORS for s in done),
        "unexpected_pass": sum(
            (s["first_mismatch"] or {}).get("check") == "unexpected_pass"
            or (s["case_id"] in INVALID and any(exited(r, 0) for r in s["runs"]))
            for s in done
        ),
    }


def previous(name):
    entry = read(name + ".json")
    same("binding", name + ".record", True, isinstance(entry, dict))
    same("binding", name + ".case", name, entry["case_id"])
    same("binding", name + ".skipped", False, entry.get("skipped", False))
    same("binding", name + ".ok", True, isinstance(entry["ok"], bool))
    fault = entry["first_mismatch"]
    same("binding", name + ".fault", True, fault is None or isinstance(fault, dict))
    runs = entry["runs"]
    same(
        "binding",
        name + ".runs",
        True,
        isinstance(runs, list) and all(isinstance(r, dict) for r in runs),
    )
    if name in INVALID:
        same("binding", name + ".reply", True, "observed" in entry)
    return entry


def run(binary, step):
    log = {
        "case_id": step,
        "inputs": {},
        "runs": [],
        "expected": expectation(step),
        "binary_sha256": digest_file(binary),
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
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except Divergence as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (IndexError, KeyError, TypeError, ValueError) as error:
        log["first_mismatch"] = {"check": "schema", "where": step, "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as error:
        log["first_mismatch"] = {
            "check": "infrastructure",
            "where": step,
            "error": str(error),
        }
        print(f"{step}: {error}", file=sys.stderr)
        failure_exit = 3
    log["counts"] = counts(step, [*prior, log])
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else failure_exit


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    step = commands.add_parser("step")
    step.add_argument("binary", type=executable)
    step.add_argument("name", choices=STEPS)
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
        return 0
    return run(args.binary, args.name)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (
        argparse.ArgumentTypeError,
        OSError,
        subprocess.SubprocessError,
        ValueError,
    ) as error:
        print(f"warning oracle setup: {error}", file=sys.stderr)
        sys.exit(3)
