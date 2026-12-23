"""Exercise real Shortline journeys, mid-event restart and causal refusals (BDX-0041)."""
import argparse
from copy import deepcopy
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_checks import (BOUNDARIES, FINISH, HORIZON, Mismatch, cash, check, comparison, decode,
                            encode, fields, handling, header, returns, revenue, sha, unique)
from freight_resources import crew, fuel, movements, power


ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "fixtures" / "shortline"
COMPARISONS = {"paired": HORIZON, "one-pair": 40_946_924, "no-pairs": 35_000_000}
REFUSALS = {"dry-tank": "fuel", "wrong-pad": "fuel", "dry-empty": "empty-fuel",
            "crew-rest": "empty-crew", "early-reuse": "empty-power", "invalid-terms": "terminal-handling",
            "changed-demand": "congested"}
CASES = (*BOUNDARIES, *COMPARISONS, "turnaround", "altered-clock", *REFUSALS)
NEGATIVE = ("queue-time", "cursor", "omit-car", "promise", "wrong-cause", "zero-delta")
PLANT = os.environ.get("FRR_FREIGHT_PLANT", "")
PROFILE = os.environ.get("FRR_JOURNEY_PROFILE", "standalone")
STEPS = (*CASES, *NEGATIVE, *(("workspace",) if PROFILE != "standalone" else ()), "coverage")


def fixture(key):
    return (FIXTURES / (key+"-journey.json")).read_bytes()


def write(path, raw):
    with Path(path).open("xb") as f:
        f.write(raw)


def load(path):
    return decode(Path(path).read_bytes())


def executable(name):
    file = Path(name)
    if not file.is_absolute() or not file.is_file() or not os.access(file, os.X_OK):
        raise argparse.ArgumentTypeError("expected absolute path to native executable")
    return file.resolve(strict=True)


def digest_file(path):
    import hashlib
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for block in iter(lambda: f.read(1_048_576), b""):
            h.update(block)
    return h.hexdigest()


class Execution:
    def __init__(self, binary, log):
        self.binary, self.log = binary, log
        self.root = Path(log["case_id"]+"-runs")
        self.root.mkdir()

    def save(self, name, raw):
        path = self.root / (name+".json")
        write(path, raw)
        self.log["inputs"][str(path)] = sha(raw)
        return str(path)

    def invoke(self, name, args):
        out, err = (str(self.root / (name+"."+ext)) for ext in ("stdout", "stderr"))
        record = dict(command=[str(self.binary), *args], stdout=out, stderr=err, raw_exit=None)
        self.log["runs"].append(record)
        start = time.monotonic_ns()
        with open(out, "xb") as stdout, open(err, "xb") as stderr:
            code = subprocess.run(record["command"], stdout=stdout, stderr=stderr, timeout=180).returncode
        data, diagnostic = Path(out).read_bytes(), Path(err).read_bytes()
        record.update(raw_exit=code, elapsed_ns=time.monotonic_ns()-start,
                      stdout_sha256=sha(data), stderr_sha256=sha(diagnostic))
        if diagnostic:
            sys.stderr.buffer.write(diagnostic)
            sys.stderr.flush()
        return code, data, diagnostic.decode()

    def trip(self, name, path, tick, resume=None, reason=None):
        output = self.root / (name+".checkpoint")
        check("exclusive_checkpoint", False, output.exists())
        args = ["run-freight", "--scenario", path, "--until-ms", str(tick), "--checkpoint", str(output)]
        if resume:
            original = resume.read_bytes()
            args.extend(["--resume", str(resume)])
        code, stdout, err = self.invoke(name, args)
        if resume:
            check("preserve."+str(resume), sha(original), digest_file(resume))
        if reason:
            reject(reason, code, stdout, err, output.exists())
            return
        check(name+".native", [0, ""], [code, err])
        report = decode(stdout)
        header(report, tick)
        snapshot = load(output)
        fields(name+".checkpoint", snapshot, schema="frr.boarding-recovery-snapshot/v3",
               until_ms=tick, input=report["input_digest"])
        self.log["runs"][-1].update(checkpoint=str(output), checkpoint_sha256=digest_file(output))
        return report, output

    def compare(self, left, right, tick, refuse=False):
        args = ["compare-freight", "--baseline", left, "--candidate", right, "--until-ms", str(tick)]
        code, stdout, err = self.invoke("mismatched" if refuse else "comparison", args)
        if refuse:
            reject(["compare-freight: comparison demand differs for car 1"], code, stdout, err, False)
            return
        check("comparison.native", [0, ""], [code, err])
        return decode(stdout)


def reject(reason, code, stdout, err, published):
    check("refusal.exit", 2, code)
    check("refusal.stdout_bytes", 0, len(stdout))
    check("refusal.published_checkpoint", False, published)
    for token in reason:
        if token not in (err.split() if "=" in token else err):
            raise Mismatch("refusal.cause", token, err[:480])


def boundary(name, tick, report):
    at = BOUNDARIES[name]
    check("boundary.cursor", tick, report["until_ms"])
    now = tick == at
    c = report["commercial"]
    if name == "terminal-handling":
        rows = report["physical"]["terminal_completions"]
        check("handling.completed", 1+int(now), len(rows))
        check("handling.earned", 1_900*len(rows), c["terminal_handling"]["recognized_cents"])
        check("handling.last", at if now else at-900_000, rows[-1]["finished_by"]["t"])
    elif name == "fuel":
        f = report["fuel"]
        tank = unique(f["tanks"], "locomotive", "tanks")["101"]
        check("refuel.tank", str(100_000 if now else 0), tank["millilitres"])
        check("refuel.pad", str(0 if now else 100_000), f["pads"][0]["millilitres"])
        check("refuel.source", [at] if now else [], [e["committed_by"]["t"] for e in f["events"]
                                                     if e["kind"] == "refuelled"])
    elif name == "empty-fuel":
        fields("handoff", report["empty_resources"], completed=now)
        check("handoff.events", report["empty_resources"]["fuel"]["events"], report["fuel"]["events"])
        check("handoff.consumed", "1970", report["fuel"]["consumed_ml"])
    elif name == "empty-power":
        power_view = report["empty_resources"]["power"]
        unit = unique(power_view["fleet"], "locomotive", "fleet")["501"]
        fields("reuse", unit, train="52" if now else None, last_train="50",
               status="on_train" if now else "available")
        check("departures", 2+int(now), len(movements(report, "empty_departure_report")))
    elif name == "empty-crew":
        stage = report["empty_resources"]
        check("crew.handoff", now, stage["completed"])
        coverage = unique(stage["crews"]["coverage"], "train", "turns")["52"]
        fields("crew.handoff", coverage, status="released" if now else "administrative_handover",
               release_ms=at if now else None)
        pay = c["crew_pay"]
        check("crew.accrued", 15_722 if now else 10_104, pay["recognized_cents"])
        check("crew.paid_after_commit", 10 if now else 0, sum(l["duty"]["assignment"] == 52 for l in pay["charges"]))
    elif name == "customer-cycle":
        state = report["unloading"]
        check("empty.delivered", [1] if now else [], [r["car"] for r in state["inventory"]])
        check("empty.count", int(now), state["reported_empty_cars"])
        car = unique(state["cars"], "car", "unloading")["1"]
        fields("release", car, status="released_empty" if now else "empty_unreported", remaining_load_kg=0)
        check("release.at", at if now else None, car["reported_event"]["t"] if car["reported_event"] else None)
    else:
        raise ValueError(name)


def journey(ex, name):
    source = fixture(name)
    path = ex.save(name, source)
    scenario = decode(source)
    full, final = ex.trip("full", path, FINISH)
    result = cash(scenario, full, *revenue(scenario, full))
    if name == "terminal-handling":
        result.update(handling_cents=handling(scenario, full))
    if name in ("terminal-handling", "empty-crew"):
        result.update(crew(scenario, full))
    if name in ("fuel", "empty-fuel"):
        result.update(fuel(scenario, full))
    if name == "empty-power":
        result.update(power(scenario, full))
    if name == "customer-cycle":
        result.update(returns(scenario, full))
    when = BOUNDARIES[name]
    before, prev = ex.trip("before", path, when-1)
    after, cur = ex.trip("at-event", path, when)
    boundary(name, when-1, before)
    boundary(name, when, after)
    for label, saved, tick, direct, original in [
        ("cross", prev, when, after, cur), ("continue-before", prev, FINISH, full, final),
        ("continue-after", cur, FINISH, full, final),
    ]:
        resumed, new = ex.trip(label, path, tick, resume=saved)
        check(name+"."+label, direct, resumed)
        check("snapshot."+label, digest_file(original), digest_file(new))
    return dict(**result, boundary_ms=when, resumed=3, input_digest=full["input_digest"],
                original_checkpoint=digest_file(final))


def paired(ex, step):
    tick = COMPARISONS[step]
    left, right = ("physical", "congested") if step == "paired" else ("congested", "physical")
    a = ex.save("baseline", fixture(left))
    b = ex.save("candidate", fixture(right))
    before, _ = ex.trip("baseline", a, tick)
    after, _ = ex.trip("candidate", b, tick)
    result = comparison(load(a), before, after, ex.compare(a, b, tick))
    expected = {"paired": [9_053_557, 5_805_814], "one-pair": [-9_053_557], "no-pairs": []}[step]
    check("pairs", expected, result["paired"])
    check("without_pair", 4-len(expected), result["without_pair"])
    return result


def delay_power(source, original):
    wait = deepcopy(source)
    power_card = wait["physical"]["power"]
    movement = movements(original, "empty_departure_report")["52"]
    start = movement["committed_by"]["t"]
    clear = movements(original, "empty_arrival_report")["50"]["arrival_by"]["t"]
    ready = start+1_000_000
    unique(power_card["duties"], "train", "turnaround")["50"]["turnaround_ms"] = ready-clear
    return wait, ready


def turnaround(ex, _step):
    baseline = ex.save("normal", fixture("empty-power"))
    normal, _ = ex.trip("normal", baseline, FINISH)
    altered, ready = delay_power(load(baseline), normal)
    delayed = ex.save("delayed", encode(altered))
    held, prev = ex.trip("held", delayed, ready-1)
    fleet = unique(held["empty_resources"]["power"]["fleet"], "locomotive", "hold")
    fields("hold.501", fleet["501"], status="unavailable", train=None, last_train="50", available_ms=ready)
    check("hold.departures", ["50", "51"], sorted(movements(held, "empty_departure_report")))
    fresh, _ = ex.trip("depart", delayed, ready)
    entered, _ = ex.trip("depart-resume", delayed, ready, resume=prev)
    check("hold.restart", fresh, entered)
    admitted = movements(entered, "empty_departure_report")["52"]
    fields("hold.departure", admitted, power_hold_ms=1_000_000)
    check("hold.enter", ready, admitted["committed_by"]["t"])
    check("hold.train", "52", unique(entered["empty_resources"]["power"]["fleet"],
          "locomotive", "hold")["501"]["train"])
    complete, _ = ex.trip("after", delayed, FINISH, resume=prev)
    a, b = [unique(r["commercial"]["released_cars"], "car", "released") for r in (normal, complete)]
    check("hold.cars", sorted(a), sorted(b))
    extra = {k: b[k]["released_ms"]-a[k]["released_ms"] for k in a}
    check("hold.downstream", True, all(ms > 0 for ms in extra.values()))
    return dict(eligible_ms=ready, held_ms=admitted["power_hold_ms"], release_delta_ms=extra)


def altered_clock(ex):
    path = ex.save("normal", fixture("terminal-handling"))
    tick = BOUNDARIES["terminal-handling"]
    before, saved = ex.trip("before", path, tick-1)
    altered = load(saved)
    altered["until_ms"] = tick
    shifted = Path(ex.save("plus-one", encode(altered)))
    ex.trip("fault", path, FINISH, resume=shifted, reason=["checkpoint horizons disagree"])
    again, checkpoint = ex.trip("valid", path, tick-1, resume=saved)
    check("clock.prefix", before, again)
    check("clock.checkpoint", digest_file(saved), digest_file(checkpoint))
    return dict(cause="checkpoint horizons disagree", original_ms=tick-1, altered_ms=tick)


def broken(step, s, control):
    if step == "dry-tank":
        s["physical"]["fuel"]["refuels"] = []
        return 25_800_000, ["onward physical execution: physical fuel: TankShortage", "locomotive=101",
                            "train=1", "unit=8", "available_ml=0", "required_ml=37", "at_ms=25800000",
                            "phase=Movement", "target=0200000000000001", "oseq=0"]
    if step == "dry-empty":
        s["physical"]["fuel"]["tanks"][0]["opening_ml"] = 0
        s["commercial"]["fuel"]["opening_values"][0]["total_cents"] = 0
        return 4_100_000, ["empty resource execution: physical fuel: TankShortage", "locomotive=501",
                           "train=50", "unit=1", "available_ml=0", "required_ml=25", "at_ms=4100000",
                           "phase=Movement", "target=0200000000000032", "oseq=0"]
    if step == "wrong-pad":
        s["physical"]["fuel"]["pads"][0]["yard"] = 2
        return 2_000_000, ["onward physical execution: physical fuel: RefuelLocation", "locomotive=101",
                           "pad=1", "at_ms=2000000", "phase=Grant", "target=0100000000000005", "oseq=1"]
    if step == "invalid-terms":
        s["commercial"]["terminal_handling"]["contracts"][0]["yard"] = 999
        return None, ["terminal handling contract has no physical yard mapping"]
    if step == "crew-rest":
        rest = 72_000_000
        s["physical"]["crew"]["roster"]["regimes"][0]["minimum_rest_ms"] = rest
        until = BOUNDARIES["empty-crew"] + rest
        parts = [f"crew dispatch: CrewHold {{ train: EntityKey({(2<<56)+1})"]
        for employee, role in ((701, "Engineer"), (702, "Conductor")):
            key = (8<<56)+employee
            parts.append(f"employee: EntityKey({key}), role: {role}, reason: Unavailable "
                         f"{{ employee: EntityKey({key}), until: Tick({until})")
        return None, parts
    if step == "early-reuse":
        card, ready = delay_power(s, control)
        s["physical"]["power"] = card["physical"]["power"]
        s["physical"]["power"]["wait_for_power"] = False
        return None, ["locomotive allocation: Unavailable", f"train: EntityKey({(2<<56)+52})",
                      f"locomotive: EntityKey({(7<<56)+501})", f"available_at: Tick({ready})",
                      f"requested_at: Tick({ready-1_000_000})", f"previous: Some(EntityKey({(2<<56)+50}))"]
    raise ValueError(step)


def refusal(ex, step):
    key = REFUSALS[step]
    control_path = ex.save("normal", fixture(key))
    changed = load(control_path)
    if step == "changed-demand":
        other = ex.save("baseline", fixture("physical"))
        good = ex.compare(other, control_path, HORIZON)
        check("control.released", 4, good["released_cars"])
        changed["batches"][0]["requests"][0]["promised_delivery_ms"] = 0
        ex.compare(other, ex.save("different", encode(changed)), HORIZON, refuse=True)
        return dict(cause="comparison demand differs for car 1", published=False)
    control, saved = ex.trip("normal", control_path, FINISH)
    tick, cause = broken(step, changed, control)
    fault = ex.save("fault", encode(changed))
    if tick is not None:
        # Dynamic fuel faults must keep the immediately preceding prefix
        # replayable under the very same input, including after failed resume.
        prefix, saved = ex.trip("prior", fault, tick-1)
        ex.trip("first-failure", fault, tick, reason=cause)
        ex.trip("resume-failure", fault, tick, resume=saved, reason=cause)
        check("refusal.same_cause", (ex.root/"first-failure.stderr").read_bytes().decode(),
              (ex.root/"resume-failure.stderr").read_bytes().decode())
        again, cp = ex.trip("still-valid", fault, tick-1, resume=saved)
        check("refusal.prefix", prefix, again)
    else:
        # Input-level failures have no valid prefix. Preserve the unmodified
        # control and verify it still replays. Never substitute a foreign
        # checkpoint when establishing a new refusal's cause.
        ex.trip("first-failure", fault, FINISH, reason=cause)
        again, cp = ex.trip("still-valid", control_path, FINISH, resume=saved)
        check("refusal.control", control, again)
    check("refusal.checkpoint", digest_file(saved), digest_file(cp))
    return dict(cause=cause, at_ms=tick, published=False, retained_checkpoint=digest_file(saved),
                same_input_prefix=tick is not None)


def expect_mismatch(name, where, fn):
    try:
        fn()
    except Mismatch as error:
        if not error.record["field"].startswith(where):
            raise
        return dict(plant=name, rejected_at=error.record["field"])
    raise Mismatch("unexpected_pass", name, "accepted")


def mutations(step, activate=False):
    # Re-read completed control artifacts and change exactly the observation
    # under test. Requiring the diagnostic path distinguishes causal rejection
    # from an unrelated failure.
    if step in ("queue-time", "cursor"):
        base = Path("terminal-handling-runs")
        if step == "queue-time":
            data = load(base/"full.stdout")
            change = next(r for r in data["physical"]["terminal_completions"] if r["queue_ms"] != "0")
            change["work_ms"] = str(int(change["work_ms"])+int(change["queue_ms"]))
            def test():
                handling(load(base/"terminal-handling.json"), data)
            where = "handling.2.work_ms"
        else:
            data = load(base/"at-event.stdout")
            data["until_ms"] -= 1
            def test():
                boundary("terminal-handling", BOUNDARIES["terminal-handling"], data)
            where = "boundary.cursor"
    elif step == "wrong-cause":
        bad = next(r for r in load("wrong-pad.json")["runs"] if r["stderr"].endswith("/first-failure.stderr"))
        def test():
            reject(["TankShortage"], bad["raw_exit"], Path(bad["stdout"]).read_bytes(),
                   Path(bad["stderr"]).read_text(), Path("wrong-pad-runs/first-failure.checkpoint").exists())
        where = "refusal.cause"
    else:
        base = Path("one-pair-runs")
        delta = load(base/"comparison.stdout")
        if step == "omit-car":
            delta["cars"].pop(1)
            where = "matched.cars.length"
        elif step == "promise":
            delta["cars"][0]["promise"] = "altered"
            where = "matched.cars[0].promise"
        elif step == "zero-delta":
            delta["cars"][1]["candidate_minus_baseline_ms"] = "0"
            where = "matched.cars[1].candidate_minus_baseline_ms"
        else:
            raise ValueError(step)
        def test():
            comparison(load(base/"baseline.json"), load(base/"baseline.stdout"), load(base/"candidate.stdout"), delta)
    if activate:
        test()
        raise Mismatch("unexpected_pass", step, "accepted")
    return expect_mismatch(step, where, test)


def workspace(binary, log):
    import shlex
    summary = decode(os.environ.get("FRR_JOURNEY_CARGO") or "{}")
    log["workspace"] = summary
    host = platform.system(), platform.machine()
    lane = {("Linux", "x86_64"): "lane-x86_64-linux",
            ("Darwin", "arm64"): "lane-aarch64-macos"}.get(host)
    if not lane:
        raise Mismatch("unsupported_host", "reference ISA", host)
    head = revision()
    check("workspace.revision_present", True, bool(head))
    fields("workspace", summary, commit=head, lane=lane, profile=PROFILE)
    args = shlex.split(summary["command"])
    expected = ["test", "--workspace", "--locked"] + (["--release"] if PROFILE == "release" else []) + ["--no-fail-fast"]
    check("unfiltered", expected, args[args.index("test"):])
    check("profile.xtask", (PROFILE, "xtask"), (binary.parent.name, binary.name))
    target = binary.parent
    driver = executable(os.environ["FRR_HARNESS_BIN"])
    check("profile.harness", str(target), str(driver.parent))
    suites = summary["originals"]["suites"]
    check("roster.denominators", [7, 9, 4, 2, 1], [len(s["original"]) for s in suites])
    check("roster.identity", ["run_freight_handling_costs", "freight_fuel", "freight_empty_fuel",
          "run_freight_empty_crews", "run_freight_empty_power"], [s["suite"] for s in suites])
    for s in suites:
        fields(s["suite"], s, passed=len(s["original"]), missing=[], duplicate=[], ignored=[], failed=[],
               filtered=0, met=True, sections=1, outcomes={name: ["ok"] for name in s["original"]})
        check("roster.binaries", 1, len(s["binaries"]))
    fields("originals", summary["originals"], met=True, passed=23)
    return dict(lane=lane, profile=PROFILE, passed=23, added=sum(len(s["added"]) for s in suites),
                workspace_exit=summary["workspace_exit"], harness_sha256=digest_file(driver))


def revision():
    if not (ROOT/".git").exists():
        return None
    return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True, timeout=15).strip()


def plan(predicate):
    if PLANT and PLANT not in NEGATIVE:
        raise ValueError("unknown freight plant")
    if PROFILE not in ("standalone", "debug", "release"):
        raise ValueError("unknown profile")
    return dict(bead="BDX-0041", byte_budget=8*1024*1024, plant=PLANT or None,
                breakdown=dict(profile=PROFILE, boundary_ms=BOUNDARIES, refusals=REFUSALS,
                               main_examples=6, comparisons=COMPARISONS, controls=list(NEGATIVE)),
                steps=[dict(step=n, object=n+".json", kind="artifact_step", required=True,
                            predicate=predicate, fixture_id="synthetic-shortline-"+n,
                            record=["case_id", "profile", "expected", "observed", "inputs", "runs",
                                    "first_mismatch", "counts"]) for n in STEPS])


def coverage(binary):
    total, refused = 0, 0
    digest = digest_file(binary)
    for name in STEPS[:-1]:
        log = load(name+".json")
        fields(name, log, case_id=name, ok=True, profile=PROFILE, binary_sha256=digest)
        for path, expected in log["inputs"].items():
            check("input."+path, expected, digest_file(path))
        for run in log["runs"]:
            total += 1
            refused += run["raw_exit"] == 2
            for field in ("stdout", "stderr", "checkpoint"):
                if field in run:
                    check("digest."+run[field], run[field+"_sha256"], digest_file(run[field]))
    # Six trips with three replays each, three comparison triples, one hold,
    # one damaged snapshot, three fuel refusals, three static and one demand.
    check("coverage.child_count", 6*6+3*3+5+3+3*5+3*3+2, total)
    check("coverage.native_refusals", 11, refused)
    return dict(native_children=total, native_refusals=refused, replayed=18,
                planted_rejections=len(NEGATIVE), workspace_profile=PROFILE != "standalone")


def produce(binary, step, log):
    if step == "coverage":
        return coverage(binary)
    if step == "workspace":
        return workspace(binary, log)
    if step in NEGATIVE:
        return mutations(step, step == PLANT)
    execute = Execution(binary, log)
    if step in BOUNDARIES:
        return journey(execute, step)
    if step in COMPARISONS:
        return paired(execute, step)
    if step == "turnaround":
        return turnaround(execute, step)
    if step == "altered-clock":
        return altered_clock(execute)
    if step in REFUSALS:
        return refusal(execute, step)
    raise ValueError(step)


def expected(step):
    if step in BOUNDARIES:
        return dict(until_ms=FINISH, boundary_ms=BOUNDARIES[step], replayed=3, status="completed")
    if step in COMPARISONS:
        return dict(until_ms=COMPARISONS[step], released=4, paired={"paired": 2, "one-pair": 1, "no-pairs": 0}[step])
    if step in REFUSALS or step == "altered-clock":
        return dict(refusal_exit=2, output_bytes=0, published=False, cause=step)
    if step in NEGATIVE:
        return dict(plant=step, rejected=True)
    if step == "turnaround":
        return dict(engine=501, train=52, held_ms=1_000_000)
    if step == "workspace":
        return dict(suites=5, original=23, missing=0, ignored=0, filtered=0)
    return dict(executed=len(STEPS), native_refusals=11)


def run(binary, step):
    log = dict(case_id=step, profile=PROFILE, host=[platform.system(), platform.machine()], seed=42,
               source_head=revision(), binary_sha256=digest_file(binary), runs=[], inputs={},
               expected=expected(step), observed=None, first_mismatch=None, ok=False)
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except Mismatch as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (KeyError, IndexError, TypeError, ValueError) as error:
        log["first_mismatch"] = dict(field="schema", error=str(error))
        print(f"{step}: {error}", file=sys.stderr)
    index = STEPS.index(step)
    prior = [load(k+".json") for k in STEPS[:index] if Path(k+".json").is_file()] + [log]
    log["counts"] = dict(enrolled=len(STEPS), executed=len(prior), failed=sum(not s["ok"] for s in prior),
                         unexpected_pass=sum((s["first_mismatch"] or {}).get("field") in
                                             ("unexpected_pass", "refusal.exit") and
                                             s["first_mismatch"].get("actual") in (0, "accepted") for s in prior),
                         refusals=sum(r["raw_exit"] == 2 for s in prior for r in s["runs"]),
                         skipped=0, missing=index+1-len(prior), unexecuted=len(STEPS)-index-1)
    write(step+".json", encode(log)+b"\n")
    return 0 if log["ok"] else 2


GROUPS = {"event_basis_is_observed": ("terminal-handling", "altered-clock", "queue-time", "cursor"),
          "delayed_is_not_delivered": ("paired", "one-pair", "no-pairs", "changed-demand",
                                       "omit-car", "promise", "zero-delta"),
          "wrong_cause_is_red": ("dry-tank", "wrong-pad", "wrong-cause")}


def integration(binary, group):
    for step in GROUPS[group]:
        if run(binary, step):
            return 2
        result = load(step+".json")
        print(group, step, "native exits", [r["raw_exit"] for r in result["runs"]],
              "checked", result["observed"].get("rejected_at", "control"))
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    for verb, names in (("step", STEPS), ("integration", GROUPS)):
        action = commands.add_parser(verb)
        action.add_argument("binary", type=executable)
        action.add_argument("name", choices=names)
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
    elif args.action == "integration":
        sys.exit(integration(args.binary, args.name))
    else:
        sys.exit(run(args.binary, args.name))
