"""BDX-0061. Check public-only decisions against privileged, replayed order histories."""
import argparse
from copy import deepcopy
from itertools import product
import os
from pathlib import Path
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from order_oracle import ARMS, PIN, Divergence, decode, encode, fixture, native_rows, same, sha
from order_oracle_checks import census_totals, check_arm, executable, invoke, load, write


INDICES = {val: key for key, val in ARMS.items()}
ACTIONS = ("submit_now", "defer_once")
POLICIES = tuple(product(range(16), range(4)))
CASES = tuple(product(range(16), range(4), range(3)))
WORLD = dict(mask=7, encoding=2, lag_ms=1)
PLANTS = ("forecast", "branch", "refresh", "duplicate", "alias", "premature")
PLANT = os.environ.get("FRR_TIMING_PLANT", "")
REFUSALS = ("expired", "changed-action", "foreign", "future", "hidden-count", "digest", "stale")
STEPS = ("baseline", "timing", "public", "orders", "restart", *REFUSALS, "coverage")


def projection(source, tick):
    rows = [x for x in source["inventory"] if x["reported_ms"] <= tick and x["car"] == 3]
    if len(rows) > 1:
        raise Divergence("identity", tick, "at most one car 3", rows)
    return dict(cursor_ms=tick, car_3=("yard" + str(rows[0]["yard"]) if rows else "unreported"))


def reference(rows):
    """Choose from the delivered prefix of the original, unretimed inventory."""
    policies, traces = [], []
    for mask, encoding in POLICIES:
        rule = dict(if_reported=ACTIONS[encoding % 2], if_missing=ACTIONS[encoding // 2])
        waits = []
        for lag in range(3):
            source = decode(rows[INDICES[lag, 0, mask]]["scenario_json"])
            at_zero, one, two = (projection(source, t) for t in (0, 1, 2))
            action = rule["if_missing" if at_zero["car_3"] == "unreported" else "if_reported"]
            wait = ACTIONS.index(action)
            waits.append(wait)
            row = rows[INDICES[lag, wait, mask]]
            attempts = row["attempts"]
            orders = row["report"]["orders"]
            original = next(r for r in orders if r["order"] == "101")
            batches = row["report"]["batches"]
            decision = dict(key="shortline/order/101/opening", policy_version=1, cursor_ms=0, action=action)
            actor = dict(input=dict(rule=rule, observation=at_zero), decision=decision, subsequent=[one, two])
            same("pending", row["context_id"], ["pending", "filled" if orders[2]["assignments"]
                 else "accepted_shortfall"], [a["state"] for a in attempts if a["order"] == "102"])
            traces.append(dict(
                world=dict(mask=mask, encoding=encoding, lag_ms=lag), scenario_sha256=row["scenario_sha256"],
                actor=actor, submitted_ms=wait, distinct_fills=sum(bool(r["assignments"]) for r in orders),
                batches=batches, retry=dict(at_ms=2, order=dict(original, replayed=True),
                                             utilization=batches[wait]["utilization"])))
        alias = next((p["encoding"] for p in policies if p["mask"] == mask
                      and p["submitted_ms"] == waits), encoding)
        policies.append(dict(mask=mask, encoding=encoding, rule=rule, submitted_ms=waits, representative=alias))
    return dict(schema="frr.shortline-order-timing/v1", source_sha256=PIN, reality="no-claim",
                scope="evaluator_only", policies=policies, trajectories=traces)


def check_actor(expected, actual, where):
    # Record the first injected key only on the protected side.
    for name in ("input", "decision", "subsequent"):
        if name not in actual:
            raise Divergence("public", where, name, "missing")
    for section in [(), ("input",), ("input", "rule"), ("input", "observation"), ("decision",)]:
        a, b = expected, actual
        for field in section:
            a, b = a[field], b[field]
        for field in sorted(set(b) - set(a)):
            raise Divergence("leak", ".".join((where, *section, field)), "absent", "present")
    same("public", where, expected, actual)


def distinctions(left, right):
    def history(a):
        return [dict(input=a["input"], decision=a["decision"]), *a["subsequent"]]
    for tick, (a, b) in enumerate(zip(history(left), history(right), strict=True)):
        if encode(a) != encode(b):
            return tick
    return None


def validate(expected, actual):
    same("timing", "header and policies", {k: v for k, v in expected.items() if k != "trajectories"},
         {k: v for k, v in actual.items() if k != "trajectories"})
    trajectories = actual["trajectories"]
    same("coverage", "state count", 192, len(trajectories))
    summaries, openings = [], {}
    for key, ref, row in zip(CASES, expected["trajectories"], trajectories, strict=True):
        actor = row["actor"]
        check_actor(ref["actor"], actor, str(key))
        raw = encode(actor["input"])
        same("branch", str(key), openings.setdefault(raw, encode(actor["decision"])).decode(),
             encode(actor["decision"]).decode())
        same("native_book", str(key), ref, row)
        summaries.append(dict(world=row["world"], cursor_ms=actor["decision"]["cursor_ms"],
                              action=actor["decision"]["action"], filled=row["distinct_fills"],
                              retried_short=row["retry"]["order"]["unfilled_cars"]))
    pairs = []
    for i, (mask, encoding) in enumerate(POLICIES):
        a, b, c = (trajectories[3*i + j]["actor"] for j in range(3))
        starts = [distinctions(x, y) for x, y in ((a, b), (a, c), (b, c))]
        same("first_distinction", str((mask, encoding)), [0, 0, 1] if mask & 2 else [None]*3, starts)
        pairs.append(dict(mask=mask, encoding=encoding, first_ms_01_02_12=starts))
    same("coverage", "unique inputs", 12, len(openings))
    representatives = sum(p["encoding"] == p["representative"] for p in actual["policies"])
    same("coverage", "reached policies", 48, representatives)
    return dict(trajectories=summaries, distinctions=pairs, unique_inputs=len(openings),
                raw=len(actual["policies"]), reached=representatives)


def plant(output, name):
    traces = output["trajectories"]
    if name == "forecast":
        traces[7*12 + 7]["actor"]["input"]["observation"]["reported_ms"] = 1
    elif name == "branch":
        traces[7*12 + 8]["actor"]["decision"]["action"] = "submit_now"
    elif name == "refresh":
        traces[7*12 + 1]["retry"] = traces[7*12 + 7]["retry"]
    elif name == "duplicate":
        item = traces[7*12 + 7]["batches"]
        item.insert(1, deepcopy(item[1]))
    elif name == "alias":
        output["policies"][2]["representative"] = 2
    elif name == "premature":
        traces[7*12 + 7]["batches"][0]["orders"][1]["status"] = "planned"


def replay_actor(binary, raw, prefix, log, expected=None):
    args = ["decide-order", "--stdin"]
    run = dict(command=args, input_sha256=sha(raw), raw_exit=None, stdout=prefix+".stdout",
               stderr=prefix+".stderr")
    log["runs"].append(run)
    started = time.monotonic_ns()
    child = subprocess.run([binary, *args], cwd="empty", env={}, input=raw, capture_output=True, timeout=15)
    run.update(raw_exit=child.returncode, elapsed_ns=time.monotonic_ns() - started,
               stdout_sha256=sha(child.stdout), stderr_sha256=sha(child.stderr))
    if child.stderr:
        print(child.stderr.decode(errors="replace"), end="", file=sys.stderr)
    write(prefix+".input.json", raw)
    write(run["stdout"], child.stdout)
    write(run["stderr"], child.stderr)
    if expected is None:
        same("leak_refusal", prefix, [2, "", "invalid public decision input\n"],
             [child.returncode, child.stdout.decode(), child.stderr.decode()])
        return
    same("public_exit", prefix, [0, ""], [child.returncode, child.stderr.decode()])
    same("public_only", prefix, expected, decode(child.stdout))
    return child.stdout


def replay_public(binary, actual, log):
    # Neutral filenames sorted by public input only. No protected filename,
    # environment, cwd contents, clock or file handle enters the decision.
    Path("actor").mkdir(mode=0o700)
    Path("empty").mkdir(mode=0o700)
    payloads = sorted((encode(r["actor"]["input"]), encode(r["actor"]["decision"]))
                      for r in actual["trajectories"])
    outputs = {}
    for i, (raw, decision) in enumerate(payloads):
        out = replay_actor(binary, raw, f"actor/{i:03}", log, decode(decision))
        same("determinism", i, outputs.setdefault(raw, out).decode(), out.decode())
    same("coverage", "public replays", [192, 12], [len(payloads), len(outputs)])
    return dict(replayed=len(payloads), unique=len(outputs))


def restart(binary, actual, log):
    restored, pending = 0, 0
    for i, row in enumerate(actual["trajectories"]):
        world = row["world"]
        saved = invoke(binary, f"protected/pause{i}", encode(dict(op="pause", world=world)), log,
                       "order-timing")
        checkpoint = dict(world=world, scenario_sha256=row["scenario_sha256"], input=row["actor"]["input"],
                          decision=row["actor"]["decision"], opening=row["batches"][0])
        same("checkpoint", i, dict(scope="evaluator_only", checkpoint=checkpoint), saved)
        request = dict(op="resume", world=world, at_ms=1, checkpoint=saved["checkpoint"])
        result = invoke(binary, f"protected/resume{i}", encode(request), log, "order-timing")
        same("resume", i, row, result)
        restored += 1
        pending += row["submitted_ms"]
    same("coverage", "restart", [192, 96], [restored, pending])
    return dict(restored=restored, deferred=pending)


def refusal(binary, step, log):
    prefix = "protected/" + step
    saved = load("protected/pause91.stdout")["checkpoint"]
    same("enrollment", step, WORLD, saved["world"])
    if step in ("future", "hidden-count", "digest", "stale"):
        raw = deepcopy(saved["input"])
        target, field, value = {
            "future": ("observation", "reported_ms", 1), "hidden-count": ("observation", "count", 5),
            "digest": ("rule", "scenario_sha256", saved["scenario_sha256"]),
            "stale": ("observation", "cursor_ms", 1)}[step]
        raw[target][field] = value
        replay_actor(binary, encode(raw), prefix, log)
        return dict(refused=True, first_rejected_field=target+"."+field)
    request = dict(op="resume", at_ms=1, world=WORLD, checkpoint=saved)
    reason = "stale or altered timing checkpoint"
    if step == "expired":
        request["at_ms"] = 2
        reason = "expired or premature submission cursor"
    elif step == "changed-action":
        saved["decision"]["action"] = "submit_now"
    elif step == "foreign":
        saved["world"]["lag_ms"] = 2
    else:
        raise ValueError("unknown negative request")
    raw = encode(request)
    write(prefix+".json", raw)
    args = ["order-timing", "--scenario", prefix+".json"]
    start = time.monotonic_ns()
    child = subprocess.run([binary, *args], capture_output=True, timeout=30)
    log["runs"].append(dict(command=args, input_sha256=sha(raw), raw_exit=child.returncode,
                            elapsed_ns=time.monotonic_ns()-start, stdout=prefix+".stdout",
                            stderr=prefix+".stderr", stdout_sha256=sha(child.stdout),
                            stderr_sha256=sha(child.stderr)))
    write(prefix+".stdout", child.stdout)
    write(prefix+".stderr", child.stderr)
    if child.stderr:
        print(child.stderr.decode(errors="replace"), end="", file=sys.stderr)
    same("reject", step, [2, "", f"order-timing: {reason}\n"],
         [child.returncode, child.stdout.decode(), child.stderr.decode()])
    return dict(refused=True, reason=reason)


def produce(binary, step, log):
    if step == "baseline":
        Path("protected").mkdir(mode=0o700)
        rows = native_rows(invoke(binary, "protected/baseline", fixture(), log, "compare-car-orders"))
        return census_totals({k: check_arm(k, r) for k, r in rows.items()})
    if step == "timing":
        result = invoke(binary, "protected/timing", fixture(), log, "order-timing")
        expected = reference(native_rows(load("protected/baseline.stdout")))
        return validate(expected, result)
    if step in REFUSALS:
        return refusal(binary, step, log)
    if step == "coverage":
        total = 0
        for k in STEPS[:-1]:
            prior = load(k+".json")
            same("coverage", k, [k, True], [prior["case_id"], prior["ok"]])
            for run in prior["runs"]:
                total += 1
                for field in ("stdout", "stderr"):
                    same("digest", run[field], run[field+"_sha256"], sha(Path(run[field]).read_bytes()))
        same("coverage", "all children", 2+192+2*192+len(REFUSALS), total)
        return dict(raw_children=total, cases=len(STEPS), expected_refusals=len(REFUSALS))
    result = load("protected/timing.stdout")
    if step == "public":
        return replay_public(binary, result, log)
    if step == "restart":
        return restart(binary, result, log)
    if step != "orders":
        raise ValueError(step)
    expected = reference(native_rows(load("protected/baseline.stdout")))
    plant(result, PLANT)
    summary = validate(expected, result)
    totals = dict(filled=sum(t["filled"] for t in summary["trajectories"]),
                  deferred=sum(t["action"] == "defer_once" for t in summary["trajectories"]),
                  cached_short=sum(t["retried_short"] for t in summary["trajectories"]))
    same("known_answer", "orders", [456, 96, 96], list(totals.values()))
    return totals


def plan(predicate):
    if PLANT and PLANT not in PLANTS:
        raise ValueError("unknown timing plant")
    return dict(bead="BDX-0061", byte_budget=8*1024*1024, plant=PLANT or None,
                breakdown=dict(reality="no-claim", source_sha256=PIN, trajectories=192,
                               encodings=64, states=[0, 1, 2], refusals=list(REFUSALS)),
                steps=[dict(step=name, object=name+".json", kind="artifact_step", predicate=predicate,
                            fixture_id=PIN, required=True,
                            record=["case_id", "input_sha256", "expected", "observed", "runs",
                                    "first_mismatch", "counts"]) for name in STEPS])


def run(binary, step):
    expected = dict(source_sha256=PIN, trajectories=192, encodings=64, reached=48)
    if step in REFUSALS:
        expected = dict(raw_exit=2, refused=True)
    log = dict(case_id=step, input_sha256=PIN, expected=expected, observed=None,
               runs=[], ok=False, first_mismatch=None)
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except Divergence as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (KeyError, ValueError, IndexError, TypeError) as error:
        log["first_mismatch"] = dict(check="schema", error=str(error))
        print(f"{step}: {error}", file=sys.stderr)
    index = STEPS.index(step)
    done = [load(k+".json") for k in STEPS[:index] if Path(k+".json").is_file()] + [log]
    log["counts"] = dict(enrolled=len(STEPS), executed=len(done), failed=sum(not x["ok"] for x in done),
                         unexpected_pass=sum(x["case_id"] in REFUSALS and any(r["raw_exit"] == 0
                                             for r in x["runs"]) for x in done),
                         native_refusals=sum(r["raw_exit"] == 2 for x in done for r in x["runs"]),
                         missing=index+1-len(done), skipped=sum(x.get("skipped", False) for x in done),
                         unexecuted=len(STEPS)-index-1)
    write(step+".json", encode(log)+b"\n")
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
