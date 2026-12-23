"""BDX-0053. Replay reviewed native simulation examples, each in a fresh directory."""
import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_checks import Mismatch, check, decode, encode, fields, sha
from freight_journey import Execution, digest_file, executable, load, revision, write
from readme_commands import BY_NAME, EXAMPLES, ROOT, inventory, validate

PROFILE = os.environ.get("FRR_README_PROFILE", "standalone")
PLANT = os.environ.get("FRR_README_PLANT", "")
ARCHIVE = {
    "owner-baseline.json": "db7a47716b88a43ea598c07849f5b871f491ed077bca0aac6a5150a9abd087eb",
    "central-input.json": "135adb0387553698af01e76c741ee6005bf1fc95e5d46a3d21bc39e9ea3dde54",
    "no-work-input.json": "ff9e98ddfdfa15fe75808882f6cacfafcd11b34735a6d1021c8b21e9ea2e0b06",
}
INPUTS = {"--scenario", "--baseline", "--candidate", "--crew", "--equipment", "--power",
          "--freight", "--fuel", "--crew-pay", "--possessions", "--resume"}
OUTPUTS = {"--report", "--train-sheet", "--checkpoint", "--checkpoint-dir"}
CANCELLED = "run-physical-batch: cancelled; latest safe checkpoints are reported without a successful aggregate\n"


def fixture(path):
    src = ROOT / path
    check("bounded_arguments.fixture", True, src.resolve(strict=True).is_relative_to(ROOT / "fixtures"))
    raw = src.read_bytes()
    if src.name in ARCHIVE:
        check("stored_input." + src.name, ARCHIVE[src.name], sha(raw))
    return raw


def prepared(path):
    if path.startswith("fixtures/"):
        return fixture(path)
    if path == "meet-duties.json":
        roster = decode(fixture("fixtures/shortline/replay-crews.json"))
        return encode(dict(roster, execute_duties=True)) + b"\n"
    if path not in ("collections.json", "reserve.json"):
        raise Mismatch("bounded_arguments.recipe", "reviewed input", path)
    source = decode(fixture("fixtures/shortline/commercial-journey.json"))
    terms = source["commercial"]
    terms["collections"] = [dict(leg="1:17:8:2:linehaul", cents=100000, pay_after_ms=60000,
                                 apply_after_ms=30000)]
    if path == "reserve.json":
        terms["cash_floor_cents"] = 2000
        terms["management"]["settlements"].append(dict(kind="cash_moved", transfer="supplier",
                                                        party="vendor", at_ms=33000000, cents=-60000))
    return (json.dumps(source, indent=2, ensure_ascii=False) + "\n").encode()


def published(case, flag):
    if flag not in case.args:
        return None
    name = case.args[case.args.index(flag) + 1]
    path = Path(case.name + "-runs") / name
    if flag == "--checkpoint-dir":
        path = path / "seed-42.checkpoint"
    return path


def from_previous(name, flag="--report"):
    """Read a specific producer's output, after rechecking the captured digest."""
    case = BY_NAME[name]
    saved = load(name + ".json")
    fields(name + ".prerequisite", saved, case_id=name, ok=True, profile=PROFILE)
    path = published(case, flag)
    if path is None and flag == "--report":
        path = Path(name + "-runs/native.stdout")
    check(name + ".bound_path", True, path is not None and not path.is_symlink()
          and path.resolve(strict=True).is_relative_to(Path.cwd() / (name + "-runs")))
    raw = path.read_bytes()
    check(name + ".output_digest", saved["outputs"][str(path)], sha(raw))
    return raw


def reference(name):
    return decode(from_previous(name))


def streams(ex, case, diagnostic):
    if "--compute" in case.args:
        observed = decode(diagnostic)
        count = len(case.args[case.args.index("--seeds") + 1].split(","))
        fields("batch.compute", observed, compute="scoped-cpu", enrolled=count,
               finished=count, workers=int(case.args[case.args.index("--workers") + 1]))
        check("batch.elapsed_ns", True, observed["elapsed_ns"] >= 0)
        ex.log["compute"] = observed
    else:
        check("process.stderr", CANCELLED if case.code == 4 else "", diagnostic)


def replay(ex, case):
    validate(case)
    args = list(case.argv)
    inputs = {}
    for index, flag in enumerate(case.argv[:-1]):
        token = case.argv[index + 1]
        if flag in INPUTS:
            if flag == "--resume":
                previous = BY_NAME[case.previous]
                kind = "--checkpoint" if "--checkpoint" in previous.args else "--checkpoint-dir"
                check("snapshot_equivalence.origin", Path(token), published(previous, kind).relative_to(case.previous + "-runs"))
                raw = from_previous(case.previous, kind)
            else:
                raw = prepared(token)
                inputs[flag] = decode(raw)
            output = ex.root / Path(token).name
            write(output, raw)
            ex.log["inputs"][str(output)] = sha(raw)
            args[index + 1] = str(output)
        elif flag in OUTPUTS:
            dest = ex.root / token
            check("bounded_arguments.fresh", False, dest.exists() or dest.is_symlink())
            args[index + 1] = str(dest)
    code, stdout, err = ex.invoke("native", args)
    run = ex.log["runs"][-1]
    run.update(argv_sha256=sha(encode(run["command"])), expected_exit=case.code)
    check("process.exit", case.code, code)
    streams(ex, case, err)
    for src, digest in ex.log["inputs"].items():
        check("immutable." + src, digest, digest_file(src))
    for flag in sorted(OUTPUTS):
        path = published(case, flag)
        if path is not None:
            check("publish." + flag, True, path.is_file() and not path.is_symlink() and path.stat().st_size > 0)
            ex.log["outputs"][str(path)] = digest_file(path)
    ex.log["outputs"][str(ex.root / "native.stdout")] = sha(stdout)
    output = published(case, "--report")
    if output:
        check("process.stdout", b"", stdout)
        stdout = output.read_bytes()
    payload = stdout.decode() if case.binary == "shortline_meet" else decode(stdout)
    return inputs, payload


# Additional documented interventions. These use literal argv and independent
# roots, just as the occurrences do. Negative cases must publish no report.
VARIANTS = {
    "changed-retry": ("orders", 2),
    "yard-turnover": ("yard", 0),
    "exact-cutoff": ("trip", 0),
    "isolated-spot": ("cycle-spot", 0),
    "reshuffle": ("ensemble", 0),
    "wrong-seed": ("paused", 1),
    "wrong-role": ("paused", 1),
    "corrupt": ("paused", 1),
}


def checked_child(ex, args, status=0, message=""):
    code, out, err = ex.invoke("native", args)
    check("process.exit", status, code)
    check("process.stderr", message, err)
    if status:
        check("refusal.stdout_bytes", 0, len(out))
        return None
    return decode(out)


def variant(ex, step):
    name, status = VARIANTS[step]
    case = BY_NAME[name]
    validate(case)
    prior = reference(name)
    if step == "reshuffle":
        args = ["run-physical-batch", "--card", "shortline-mini/v1", "--seeds", "44,42,43", "--workers", "1",
                "--max-events", "100000", "--slice-events", "256"]
        row = checked_child(ex, args)
        fields("reshuffle", row, status="completed", successful_manifest=True, errors=[])
        check("reshuffle.seeds", ["42", "43", "44"], [w["seed"] for w in row["worlds"]])
        check("reshuffle.worlds", prior["worlds"], row["worlds"])
        check("reshuffle.aggregate", prior["aggregate"], row["aggregate"])
        return dict(workers=1, ordered_events=[w["physical"]["events"] for w in row["worlds"]],
                    distances=[w["physical"]["totals"] for w in row["worlds"]])
    if name == "paused":
        raw = from_previous(name, "--checkpoint")
        seed = "43" if step == "wrong-seed" else "42"
        operation = "haulage" if step == "wrong-role" else "owner"
        fields("control", prior, events=7, seed="42", status="paused")
        check("control.operation", "owner", prior["admission"]["operation"])
        cause = "replay configuration mismatch"
        if step == "corrupt":
            raw = raw[:len(raw)//2]
            cause = "count exceeds checkpoint length"
        snap = ex.root / "owner.checkpoint"
        dest = ex.root / "report.json"
        write(snap, raw)
        ex.log["inputs"][str(snap)] = sha(raw)
        checked_child(ex, ["run-physical", "--card", "shortline-mini/v1", "--seed", seed, "--operation", operation,
                           "--resume", str(snap), "--report", str(dest)], status,
                      f'run-physical: physical movement replay: Kernel(InvalidSnapshot("{cause}"))\n')
        check("refusal.published", False, dest.exists() or dest.is_symlink())
        return dict(refusal=cause, original_operation="owner", operation=operation, seed=int(seed),
                    checkpoint_bytes=len(raw), published=False)
    source = decode(prepared(case.args[1]))
    if step == "changed-retry":
        a, b = source["batches"]
        check("retry.control", a["orders"][0], b["orders"][0])
        b["orders"][0]["count"] = 2
        checked_child(ex, [case.command, "--scenario", ex.save("changed", encode(source))], status,
                      "assign-car-orders: car orders at 120000: OrderConflict(100)\n")
        return dict(order=100, requested=2, refused=True)
    if step == "yard-turnover":
        first, second = source["jobs"]
        second["from_ms"] = first["to_ms"]
        result = checked_child(ex, [case.command, "--scenario", ex.save("changed", encode(source))])
        fields("yard.turnover", result, status="fits", conflicts=[], reality="no-claim")
        peak, = result["peaks"]
        fields("yard.peak", peak, required_slots="1", track=8)
        return dict(turnover_ms=first["to_ms"], peak=1)
    if step == "exact-cutoff":
        timetable = source["timetable"]
        cutoff = timetable["services"][1]["cutoff_ms"]
        check("cutoff.ms", 30000000, cutoff)
        timetable["connections"][0]["handoff"]["eligible_ms"] = cutoff
        result = checked_child(ex, [case.command, "--scenario", ex.save("changed", encode(source))])
        fields("trip.direct", result, status="planned", planned_delivery_ms=36600000)
        leg, = result["legs"]
        check("trip.service", "mill-direct", leg["name"])
        check("trip.penalty_ms", 30*60000, result["planned_delivery_ms"]-prior["planned_delivery_ms"])
        return dict(direct_ms=result["planned_delivery_ms"], eligible_ms=cutoff)
    check("variant", "isolated-spot", step)
    yard = source["physical"]["yards"][1]
    fields("yard", yard, yard=2, servers=1)
    yard["servers"] = 2
    car = source["unloading"]["inventory"][0]
    check("return.car", 2, car["car"])
    car.update(mechanical="repair_only", available_ms=105000000, may_serve=[19])
    result = checked_child(ex, [case.command, "--baseline", ex.save("changed", encode(source)),
                                "--add-spot-at-site", "19", "--until-ms", "100000000"])
    fields("capacity", result, unchanged_arrival=2)
    work = result["cars"][1]
    fields("queue", work, car="2", candidate_minus_baseline_ms="0")
    jobs = work["unloading"]
    fields("spot", jobs["candidate_minus_baseline_ms"], placement="-1499999", physical_empty="-1499999",
           empty_report="-1499999")
    for arm, tick in (("candidate", 33454682), ("baseline", 34954681)):
        unload = jobs[arm]
        check("spot."+arm+".actual_ms", tick, unload["completed_event"]["t"])
        check("spot."+arm+".observed_ms", tick+600000, unload["reported_event"]["t"])
        fields("inventory."+arm, unload["inventory"], car=2, reported_ms=tick+600000,
               mechanical="repair_only", may_serve=[19], available_ms=105000000)
    return dict(empty_ms=33454682, reported_ms=34054682, earlier_ms=1499999, mechanical="repair_only")


def verify(case, inputs, report):
    if case.command in ("run-freight", "compare-freight", "replay-corridor"):
        from readme_freight import check_freight
        return check_freight(case, inputs, report)
    if case.command in ("gen-topology", "shortline_meet", "run-physical", "run-physical-batch"):
        from readme_physical import check_physical
        return check_physical(case, inputs, report)
    if case.binary == "frr-bench":
        from kernel_spike import check_cards
        fields("cards", report, schema="frr.t-kern-1.spike/1", label="HYPOTHESIS", reality="no-claim",
               debug_assertions=False, host_contended=True)
        fields("allocation", report["host"], declared="unpinned", pinning="None")
        workloads = report["result"]["workloads"]
        for row in workloads:
            fields("workload."+row["card"]["name"], row["card"], version=report["schema"], stream=57,
                   seconds=24*3600, active_seconds=6*3600, phase_weights=[1, 1, 2, 5, 2, 2, 1, 1, 1],
                   same_tick_every=16)
        return dict(workloads=check_cards(workloads), pinned=False)
    from readme_planning import check_plan
    return check_plan(case, inputs, report)


def schedule():
    from test_readme_simulations import NEGATIVE
    if PLANT and PLANT not in NEGATIVE:
        raise ValueError(f"unknown README plant {PLANT}")
    if PROFILE not in ("debug", "standalone"):
        raise ValueError(f"unknown README profile {PROFILE}")
    steps = ("inventory", *BY_NAME, *VARIANTS, *NEGATIVE, "coverage")
    check("schedule.unique", len(steps), len(set(steps)))
    return steps


def input_hashes():
    names = {case.args[i+1] for case in EXAMPLES for i, key in enumerate(case.args)
             if key in INPUTS and key != "--resume"}
    return {name: sha(prepared(name)) for name in sorted(names)}


def plan(predicate):
    from test_readme_simulations import NEGATIVE
    steps = schedule()
    return dict(bead="BDX-0053", byte_budget=8*1024*1024, plant=PLANT or None,
                breakdown=dict(profile=PROFILE, readme_sha256=digest_file(ROOT/"README.md"),
                               original=72, occurrences=len(EXAMPLES), controls=list(NEGATIVE), variants=VARIANTS,
                               inputs=input_hashes(), exits={e.name: e.code for e in EXAMPLES}),
                steps=[dict(step=name, kind="artifact_step", required=True, object=name+".json",
                            predicate=predicate, fixture_id="readme-"+name,
                            record=["source_line", "case_id", "profile", "seed", "expected_exit", "runs",
                                    "inputs", "outputs", "first_mismatch", "counts"]) for name in steps])


def binary_path(name):
    variable = {"xtask": "XTASK_BIN", "shortline_meet": "SHORTLINE_MEET_BIN", "frr-bench": "FRR_BENCH_BIN"}[name]
    try:
        file = executable(os.environ[variable])
    except (KeyError, argparse.ArgumentTypeError) as error:
        raise FileNotFoundError(f"{name} unavailable, {variable} must identify an absolute executable") from error
    if PROFILE == "debug":
        root = Path(os.environ["CARGO_TARGET_DIR"]).resolve(strict=True)
        expected = {"xtask": "debug/xtask", "shortline_meet": "debug/examples/shortline_meet",
                    "frr-bench": "release/frr-bench"}
        check("candidate."+name, root/expected[name], file)
    return file


def enrollment(log):
    doc = ROOT/"README.md"
    locations = inventory(doc.read_text(encoding="utf-8"))
    check("occurrences", len(EXAMPLES), len(locations))
    enrolled = input_hashes()
    if Path("plan.json").is_file():
        spec = load("plan.json")["breakdown"]
        fields("plan", spec, inputs=enrolled, readme_sha256=log["readme_sha256"], profile=PROFILE,
               occurrences=len(EXAMPLES), exits={e.name: e.code for e in EXAMPLES})
    if PROFILE == "debug":
        harness = executable(os.environ["FRR_HARNESS_BIN"])
        check("candidate.harness", Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "debug/frr-harness", harness)
        check("candidate.head", True, bool(log["source_head"]))
        check("candidate.host", True, tuple(log["host"]) in (("Linux", "x86_64"), ("Darwin", "arm64")))
        log["harness_sha256"] = digest_file(harness)
    return dict(locations=locations, original=72, added=len(locations)-72, inputs=enrolled)


def describe(step, log):
    from readme_physical import value
    if step in VARIANTS:
        parent, code = VARIANTS[step]
        case = BY_NAME[parent]
    elif step in BY_NAME:
        case = BY_NAME[step]
        code = case.code
    else:
        return
    initial = load("inventory.json")
    fields("inventory", initial, ok=True, profile=PROFILE, source_head=log["source_head"],
           readme_sha256=log["readme_sha256"], host=log["host"])
    seeds = value(case, "--seeds") or value(case, "--seed")
    if case.binary == "shortline_meet":
        seeds = case.args[-1]
    if step in ("wrong-seed", "reshuffle"):
        seeds = "43" if step == "wrong-seed" else "44,42,43"
    log.update(source_line=initial["observed"]["locations"][case.name], source_case=case.name,
               binary=case.binary, expected_exit=code, command=case.command, previous=case.previous or None,
               seed=[int(seed) for seed in seeds.split(",")] if seeds else [])
    log["binary_profile"] = "release" if case.binary == "frr-bench" else PROFILE
    if case.binary == "frr-bench":
        log["seed"] = [5701633]
    for i, arg in enumerate(case.args[:-1]):
        if arg in INPUTS and arg != "--resume":
            name = case.args[i+1]
            raw = prepared(name)
            check("fixture."+name, initial["observed"]["inputs"][name], sha(raw))
            if arg in ("--scenario", "--baseline") and not seeds:
                data = decode(raw)
                seed = data.get("physical", data).get("seed")
                if seed is not None:
                    log["seed"] = [int(seed)]


def coverage(log):
    from test_readme_simulations import NEGATIVE
    missing = [key for key in schedule()[:-1] if not Path(key+".json").is_file()]
    if missing:
        raise FileNotFoundError("coverage needs successful producer objects for " + ", ".join(missing))
    binaries = {key: digest_file(binary_path(key)) for key in sorted({c.binary for c in EXAMPLES})}
    children, refusals, cancelled = 0, 0, 0
    for key in schedule()[:-1]:
        item = load(key+".json")
        fields(key, item, case_id=key, ok=True, profile=PROFILE, source_head=log["source_head"],
               readme_sha256=log["readme_sha256"], host=log["host"])
        for path, expected in {**item["inputs"], **item["outputs"]}.items():
            check("hash."+path, expected, digest_file(path))
        if key in NEGATIVE:
            fields("plant."+key, item["observed"], clean=True, activated=True, plant=key)
            check("plant."+key+".rejected", True, bool(item["observed"]["rejected_at"]))
        native = key in BY_NAME or key in VARIANTS
        check(key+".children", int(native), len(item["runs"]))
        for run in item["runs"]:
            children += 1
            expected = BY_NAME[key].code if key in BY_NAME else VARIANTS[key][1]
            check(key+".binary", binaries[item["binary"]], item["binary_sha256"])
            fields(key, run, raw_exit=expected, expected_exit=expected, argv_sha256=sha(encode(run["command"])))
            for stream in ("stdout", "stderr"):
                check(key+"."+stream, run[stream+"_sha256"], digest_file(run[stream]))
            refusals += int(key in VARIANTS and expected != 0)
            cancelled += int(expected == 4)
    check("coverage", (len(EXAMPLES)+len(VARIANTS), 4, 4), (children, refusals, cancelled))
    return dict(native_children=children, occurrences=len(EXAMPLES), additionally_refused=refusals,
                intended_cancellations=cancelled, detected=len(NEGATIVE), binaries=binaries)


def execute(step, log):
    from test_readme_simulations import NEGATIVE, exercise
    if step == "inventory":
        return enrollment(log)
    if step == "coverage":
        return coverage(log)
    if step in NEGATIVE:
        return exercise(step, step == PLANT)
    describe(step, log)
    path = binary_path(log["binary"])
    log["binary_sha256"] = digest_file(path)
    ex = Execution(path, log)
    if step in VARIANTS:
        result = variant(ex, step)
        for src, digest in log["inputs"].items():
            check("immutable."+src, digest, digest_file(src))
        return result
    case = BY_NAME[step]
    inputs, report = replay(ex, case)
    return verify(case, inputs, report)


def counts(steps, index, log):
    records = []
    for name in steps[:index]:
        path = Path(name+".json")
        if not path.exists():
            path = Path(name+".fault.json")
        if path.is_file():
            records.append(load(path))
    records.append(log)
    runs = [r for item in records for r in item["runs"]]
    return dict(enrolled=len(steps), executed=len(records), native_children=len(runs),
                failed=sum(not item["ok"] and not item["fault"] for item in records),
                faults=sum(item["fault"] for item in records),
                unexpected_pass=sum((s["first_mismatch"] or {}).get("field") == "unexpected_pass"
                                    for s in records) + sum(r["expected_exit"] != 0 and r["raw_exit"] == 0 for r in runs),
                refusals=sum(item["case_id"] in VARIANTS and r["raw_exit"] in (1, 2)
                             for item in records for r in item["runs"]),
                cancellations=sum(r["raw_exit"] == 4 for r in runs), skipped=0,
                missing=index+1-len(records), unexecuted=len(steps)-len(records))


def brief(value):
    # Some predicates compare bytes, Path instances or entire arrays. Avoid
    # embedding a scenario or a checkpoint in a diagnostic.
    if isinstance(value, bytes):
        return dict(bytes=len(value), sha256=sha(value))
    if value is None or isinstance(value, (int, bool, float)):
        return value
    return str(value)[:240]


def run(step):
    steps = schedule()
    index = steps.index(step)
    log = dict(case_id=step, profile=PROFILE, host=[platform.system(), platform.machine()],
               source_head=revision(), readme_sha256=digest_file(ROOT/"README.md"),
               runs=[], inputs={}, outputs={}, ok=False, observed=None, first_mismatch=None, fault=False)
    try:
        log["observed"] = execute(step, log)
        log["ok"] = True
    except Mismatch as err:
        log["first_mismatch"] = {k: brief(v) for k, v in err.record.items()}
    except (OSError, argparse.ArgumentTypeError, subprocess.SubprocessError) as err:
        log["fault"] = True
        log["first_mismatch"] = dict(field="infrastructure", error=str(err)[:240])
    except (KeyError, IndexError, TypeError, ValueError) as err:
        log["first_mismatch"] = dict(field="schema", error=str(err)[:240])
    if not log["ok"]:
        print(step, log["first_mismatch"], file=sys.stderr)
    for child in log["runs"]:
        child.update(expected_exit=log["expected_exit"], argv_sha256=sha(encode(child["command"])))
    log["counts"] = counts(steps, index, log)
    # Leave the planned object missing on an infrastructure failure so the
    # shared runner records runner_fault and the untouched tail of the plan.
    write(step+(".fault.json" if log["fault"] else ".json"), encode(log)+b"\n")
    return 3 if log["fault"] else 0 if log["ok"] else 2


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    commands.add_parser("step").add_argument("name", choices=schedule())
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
    else:
        sys.exit(run(args.name))
