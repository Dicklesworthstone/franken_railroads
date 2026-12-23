"""BDX-0068. Real prebuilt Shortline processes, one immutable workload per reference host."""

import argparse
import json
import os
import platform
import resource
import subprocess
import sys
import time
from collections import OrderedDict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_bench_design as design
import bundle_bench_native as native
from freight_checks import Mismatch, check, decode, encode, fields, sha
from freight_journey import ROOT, digest_file, executable, load, revision, write
from order_oracle import PIN, Divergence, inspect, native_rows
from order_oracle_checks import census_totals, check_arm

PRESSURE = ("cancel", "saturated", "arrival", "resource")
MUTANTS = (
    "tail_quantiles",
    "stratum_balance",
    "equivalent_work",
    "cancellation_does_not_commit",
    "false_fast_path",
    "threshold_boundary",
    "timeout_retained",
)
STEPS = (
    "declare",
    "cold",
    *PRESSURE,
    "incremental",
    "mutants",
    "warmup",
    "measured",
    "decision",
)
PLANT = os.environ.get("FRR_BENCH_PLANT", "")
EMPTY = sha(b"")
TRIALS = ("warmup", "measured")
REUSE_CONTROLS = ("repeat", "bypass", "evict")


def host():
    return platform.system() + "-" + platform.machine()


def source_state():
    relevant = [
        "crates",
        "xtask",
        ".cargo",
        "rust-toolchain.toml",
        "Cargo.toml",
        "Cargo.lock",
        "fixtures/shortline",
        "e2e/lib",
        "e2e/m1_bundle_bench.sh",
    ]
    status = subprocess.check_output(
        ["git", "status", "--porcelain", "--", *relevant],
        cwd=ROOT,
        env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
        timeout=30,
    )
    return {"revision": revision(), "clean": not status, "status_sha256": sha(status)}


def declare(binary):
    native.ROOT.mkdir(mode=0o700)
    orders = {phase: design.schedule(phase) for phase in TRIALS}
    stored = set()
    for specs in orders.values():
        for spec in specs:
            for name, data in design.inputs(spec).items():
                if data not in stored:
                    check("input", spec["inputs"][name], native.preserve("input", data))
                    stored.add(data)
    write("roster.json", encode(orders))
    context = [s for s in orders["measured"] if s["stratum"] == "first"]
    check("first_seen", 200, len({s["inputs"][design.FOREGROUND] for s in context}))
    affinity = (
        sorted(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else None
    )
    return {
        "schema": "frr.bundle-measurement/v1",
        "host": host(),
        "os_release": platform.release(),
        "source": source_state(),
        "built_revision": os.environ.get("FRR_BENCH_BUILD_REVISION"),
        "profile": binary.parent.name,
        "binary": str(binary),
        "binary_sha256": digest_file(binary),
        "toolchain": subprocess.check_output(
            ["rustc", "--version"], cwd=ROOT, text=True, timeout=20
        ).strip(),
        "workload_sha256": digest_file("roster.json"),
        "warmup": design.WARM,
        "measured": design.MEASURE,
        "conditions": list(design.MODES),
        "strata": list(design.STRATA),
        "timeout_ns": design.TIMEOUT_NS,
        "method": "monotonic_ns_spawn_to_exit_and_pipe_eof",
        "quantile": "nearest_rank",
        "limits": {
            "cpu_count": os.cpu_count(),
            "affinity": affinity,
            "foreground_jobs": 1,
            "advisory_jobs": 1,
            "queue_capacity": 0,
            "threads_per_job": 1,
            "retention_bytes": design.MAX_BYTES,
            "reduced_bytes": design.REDUCED,
            "address_space": list(resource.getrlimit(resource.RLIMIT_AS)),
            "cpu_seconds": list(resource.getrlimit(resource.RLIMIT_CPU)),
        },
        "load_before": list(os.getloadavg()),
        "targets": {
            "foreground_percent": 105,
            "complete_p95_percent": 90,
            "complete_p99_percent": 100,
        },
    }


def cold_report(report):
    rows = native_rows(report)
    totals = census_totals({k: check_arm(k, r) for k, r in rows.items()})
    check(
        "grid.assignments",
        [96, 228, 228],
        [totals[k] for k in ("arms", "filled", "best")],
    )
    return totals


def one(binary, verb, digest, log):
    run = native.save(native.collect(native.launch(binary, verb, digest)))
    log["runs"].append(run)
    fields(verb, run, state="ok", raw_exit=0, stderr=EMPTY)
    return run


def projection_charge(case):
    # protected_grid stores only the sealed projection and its exact input.
    # Experiment labels are attached after lookup, never charged to a slot.
    body = {k: case[k] for k in ("scenario_sha256", "report", "attempts")}
    compact = json.dumps(
        body, ensure_ascii=False, separators=(",", ":"), allow_nan=False
    )
    return len(case["scenario_json"].encode()) + len(compact.encode())


def cache_trace(cases, cap, table_bytes):
    """Reconstruct FIFO occupancy without consulting the native event reasons."""
    live = OrderedDict()
    used = peak = table_bytes
    evictions = 0
    events = []
    for ordinal, case in enumerate(cases):
        key = (case["wait_ms"], case["scenario_json"])
        if not cap:
            outcome, reason = "cold", "not_retained"
        elif key in live:
            outcome, reason = "hit", "exact_input"
        else:
            outcome, reason = "rebuild", "changed_input" if live else "empty"
            charge = projection_charge(case)
            check("entry.fits", True, charge + table_bytes <= cap)
            while used + charge > cap:
                used -= live.popitem(last=False)[1]
                evictions += 1
                reason = "evicted_oldest"
            live[key] = charge
            used += charge
            peak = max(peak, used)
        events.append({"ordinal": ordinal, "outcome": outcome, "reason": reason})
    return {
        "events": events,
        "evicted": evictions,
        "peak_bytes": peak,
        "retained_bytes": used,
    }


def validate_work(stratum, result, grid, table_bytes=None):
    cap = design.retention(stratum)
    fields(
        "shadow",
        result,
        status="resolved",
        reason=None,
        schema="frr.shortline-reuse/v1",
        source_sha256=PIN,
        scope="evaluator_only",
        reality="no-claim",
        incumbent_changed=False,
        mode="reuse",
        view="grid",
        budget={"arms": 96, "masks_per_slice": 16, "retained_bytes": cap},
        coverage={"enrolled": 96, "completed": 96, "missing": 0, "slices": [16] * 6},
    )
    check("shadow.grid", grid, result["result"])
    work = result["work"]
    check(
        "peak",
        True,
        type(work["peak_bytes"]) is int
        and type(work["retained_bytes"]) is int
        and 0 <= work["retained_bytes"] <= work["peak_bytes"] <= cap,
    )
    check("order", list(range(96)), [e["ordinal"] for e in work["events"]])
    if stratum == "repeat":
        # At full capacity all distinct payloads stay resident. Infer the
        # platform's fixed 96-slot allocation once, then hold it fixed when
        # checking the reduced-capacity run. Never fit it to the evictions.
        payload = cache_trace(grid["cases"], cap, 0)["retained_bytes"]
        table_bytes = work["retained_bytes"] - payload
    if cap:
        check(
            "table.bytes",
            True,
            type(table_bytes) is int
            and 0 < table_bytes < cap
            and table_bytes % 96 == 0,
        )
    else:
        table_bytes = 0
    expected = cache_trace(grid["cases"], cap, table_bytes)
    fields("trace", work, **expected)
    hits = 0 if stratum in ("bypass", "evict") else 32
    fields(
        "work",
        work,
        compared=0,
        reused=hits,
        rebuilt=96 - hits,
        bypassed=96 if stratum == "bypass" else 0,
        first_difference=None,
    )
    check("hits", hits, sum(e["outcome"] == "hit" for e in work["events"]))
    if stratum == "evict":
        check("evict.count", True, 0 < work["evicted"] < 96)
        check("evict.repeat", "evicted_oldest", work["events"][32]["reason"])
    else:
        check("evictions", 0, work["evicted"])
    return {"table_bytes": table_bytes} | {
        k: work[k] for k in ("rebuilt", "reused", "evicted", "bypassed", "peak_bytes")
    }


def cold_grid():
    return decode(native.read("stdout", load("cold.json")["observed"]["stdout"]))


def preflight(binary, log):
    grid = cold_grid()
    answers = {}
    table_bytes = None
    for stratum in REUSE_CONTROLS:
        digest = sha(design.shadow_input(stratum))
        control = one(binary, design.SHADOW, digest, log)
        outcome = decode(native.read("stdout", control["stdout"]))
        work = validate_work(stratum, outcome, grid, table_bytes)
        if stratum == "repeat":
            table_bytes = work["table_bytes"]
        answers[digest] = {"stdout": control["stdout"], "work": work}
    return answers


def cancellation_check(fronts, control, shadow):
    check("foreground.count", 1, len(fronts))
    fields(
        "foreground", fronts[0], raw_exit=0, state="ok", stdout=control, stderr=EMPTY
    )
    fields("cancel", shadow, state="cancelled", interrupted_pid=shadow["pid"])
    check("cancel.no_publication", True, shadow["raw_exit"] < 0)


def pressure_spec(step):
    # At 120000 the fourth car and order 102 arrive together. Also test
    # both jobs seeing the same last feeder place and an edit of that place.
    return design.schedule("measured")[1 if step == "saturated" else 0]


def pressure(binary, step, log):
    spec = pressure_spec(step)
    control = one(binary, design.FOREGROUND, spec["inputs"][design.FOREGROUND], log)
    inspect(
        design.foreground_input(spec), decode(native.read("stdout", control["stdout"]))
    )
    journal = native.ROOT / "children.tsv"
    before = journal.stat().st_size
    pair = native.pressure(binary, spec, step)
    with journal.open("rb") as stream:
        stream.seek(before)
        launches = [line.decode().strip().split("\t") for line in stream]
    front, advice = pair["foreground"], pair["shadow"]
    log["runs"].extend([front, advice])
    check(
        "launched",
        [(advice["pid"], design.GRID), (front["pid"], design.FOREGROUND)],
        [(int(row[0]), row[3]) for row in launches],
    )
    return pressure_result(step, spec, log["runs"])


def pressure_result(step, spec, runs):
    """Use the same physical and cancellation assertions on live and saved runs."""
    check(step + ".children", 3, len(runs))
    control, front, advice = runs
    for label, run in (("control", control), ("foreground", front)):
        fields(
            label,
            run,
            verb=design.FOREGROUND,
            input_sha256=spec["inputs"][design.FOREGROUND],
            raw_exit=0,
            state="ok",
            stderr=EMPTY,
        )
    fields("advice", advice, verb=design.GRID, input_sha256=spec["inputs"][design.GRID])
    original = decode(native.read("stdout", control["stdout"]))
    inspect(design.foreground_input(spec), original)
    fields(
        "unchanged",
        front,
        raw_exit=0,
        state="ok",
        stdout=control["stdout"],
        stderr=EMPTY,
    )
    check(
        "single_book", ["100", "101", "102"], [o["order"] for o in original["orders"]]
    )
    if step == "cancel":
        cancellation_check([front], control["stdout"], advice)
    else:
        fields(
            "shadow",
            advice,
            state="ok",
            raw_exit=0,
            stderr=EMPTY,
            stdout=load("cold.json")["observed"]["stdout"],
        )
        check(
            "overlap", True, advice["start_ns"] <= front["start_ns"] < advice["end_ns"]
        )
    if step == "resource":
        feeder = next(
            r for r in original["utilization"] if r["service"] == "empty-feeder"
        )
        fields("feeder", feeder, capacity_cars=1, booked_cars=1, available_cars=0)
        check("resource.conflict", original, cold_grid()["cases"][0]["report"])
    if step == "arrival":
        inventory = decode(design.foreground_input(spec))["inventory"]
        check(
            "report_clock",
            [120000],
            [c["reported_ms"] for c in inventory if c["car"] == 4],
        )
        check("report_batch", 120000, original["batches"][-1]["at_ms"])
        order = next(o for o in original["orders"] if o["order"] == "102")
        check("simultaneous", ["4"], [a["car"] for a in order["assignments"]])
    return {
        "foreground": front["stdout"],
        "submitted": 1,
        "advice": advice["state"],
        "second_submission": "queue_full" if step == "saturated" else None,
    }


def exact_shadow(lane, anchors, record):
    check(
        lane + ".semantic_parity",
        anchors[record["input_sha256"]]["stdout"],
        record["stdout"],
    )


def verify_semantics(row, anchors, checked):
    # Never use latency as evidence of equivalence. Bind all complete
    # comparisons to independently checked native streams, including the
    # trials where a different member of the pair failed.
    spec, runs = row["spec"], row["runs"]
    fronts = set()
    for lane in design.LANES:
        r = runs[lane]
        if r["state"] in ("missing", "skipped"):
            continue
        name = design.verb(lane)
        digest = spec["inputs"][name]
        check(
            lane + ".argv",
            [name, "--scenario", str(native.ROOT / "input" / digest)],
            r["command"][1:],
        )
        check(lane + ".clock", r["elapsed_ns"], r["end_ns"] - r["start_ns"])
        check(lane + ".peak", True, type(r["rss_bytes"]) is int and r["rss_bytes"] > 0)
        for kind, key in (
            ("stdout", "stdout"),
            ("stderr", "stderr"),
            ("input", "input_sha256"),
        ):
            ref = (kind, r[key])
            if ref not in checked:
                native.read(*ref)
                checked.add(ref)
        if r["state"] == "timeout":
            continue
        check(lane + ".completion", "ok", r["state"])
        fields(lane, r, raw_exit=0, stderr=EMPTY)
        if lane in design.MODES:
            fronts.add(r["stdout"])
            ref = ("book", r["input_sha256"], r["stdout"])
            if ref not in checked:
                inspect(
                    design.foreground_input(spec),
                    decode(native.read("stdout", r["stdout"])),
                )
                checked.add(ref)
        else:
            exact_shadow(lane, anchors, r)
    check("foreground.parity", True, len(fronts) <= 1)
    previous = 0
    for lane in spec["order"] + spec["complete"]:
        pair = [runs[lane]]
        if lane in ("cold", "reuse"):
            pair.append(runs[lane + "_advice"])
        if any(r["state"] in ("skipped", "missing") for r in pair):
            continue
        check(lane + ".sequence", True, min(r["start_ns"] for r in pair) >= previous)
        previous = max(r["end_ns"] for r in pair)
        if len(pair) == 2 and all(r["state"] == "ok" for r in pair):
            check(
                lane + ".overlap",
                True,
                pair[1]["start_ns"] <= pair[0]["start_ns"] < pair[1]["end_ns"],
            )


def skip(spec):
    return {
        "spec": spec,
        "runs": {
            k: {
                "state": "skipped",
                "elapsed_ns": None,
                "verb": design.verb(k),
                "input_sha256": spec["inputs"][design.verb(k)],
            }
            for k in design.LANES
        },
    }


def bind_controls(cold, incremental):
    # Only the three predeclared reuse requests can contribute shadow
    # controls. An extra key must never replace the pinned 96-case grid.
    expected = [sha(design.shadow_input(s)) for s in REUSE_CONTROLS]
    check("controls.distinct", 4, len({PIN, *expected}))
    check("controls.inputs", sorted(expected), sorted(incremental))
    return {PIN: cold, **incremental}


def controls():
    return bind_controls(
        load("cold.json")["observed"], load("incremental.json")["observed"]
    )


def refused(run):
    # Exit 2 also covers misspelled commands or a binary without bundle-reuse.
    # Only an explicit unresolved shadow result is a refusal in this workload.
    if run["raw_exit"] != 2 or run["verb"] != design.SHADOW or run["stderr"] != EMPTY:
        return False
    return unresolved_shadow(native.read("stdout", run["stdout"]))


def unresolved_shadow(raw):
    try:
        report = decode(raw)
    except ValueError:
        return False
    return (
        isinstance(report, dict)
        and report.get("schema") == "frr.shortline-reuse/v1"
        and report.get("scope") == "evaluator_only"
        and report.get("reality") == "no-claim"
        and report.get("mode") == "reuse"
        and report.get("view") == "grid"
        and report.get("status") == "unresolved"
        and report.get("source_sha256") == PIN
        and report.get("reason") in ("work_budget", "semantic_mismatch")
        and report.get("incumbent_changed") is False
        and "result" not in report
    )


def summarize(phase, rows, anchors):
    result = design.evaluate(phase, rows)
    work = [
        anchors[r["input_sha256"]]["work"]
        for row in rows
        for r in (row["runs"]["reuse_advice"], row["runs"]["reuse_full"])
        if r["state"] == "ok"
    ]
    fallback = sum(w["bypassed"] for w in work)
    elapsed_jobs = [
        r
        for row in rows
        for r in row["runs"].values()
        if r.get("elapsed_ns") is not None
    ]
    result.update(
        native_children=len(elapsed_jobs),
        enrolled_children=len(rows) * len(design.LANES),
        skipped=sum(
            r["state"] == "skipped" for row in rows for r in row["runs"].values()
        ),
        missing=sum(
            r["state"] == "missing" for row in rows for r in row["runs"].values()
        ),
        failed=sum(r["state"] == "failed" for r in elapsed_jobs),
        timeouts=sum(r["state"] == "timeout" for r in elapsed_jobs),
        raw_exit_2=sum(r["raw_exit"] == 2 for r in elapsed_jobs),
        refused=sum(refused(r) for r in elapsed_jobs),
        rss_max_bytes=max((r["rss_bytes"] for r in elapsed_jobs), default=None),
        retained_peak_bytes=max((w["peak_bytes"] for w in work), default=None),
        operations={
            k: sum(w[k] for w in work)
            for k in ("rebuilt", "reused", "evicted", "bypassed")
        },
        fallback_rate={"numerator": fallback, "denominator": 96 * len(work)},
    )
    return result


def trial(binary, phase, log):
    specs = load("roster.json")[phase]
    check("roster", design.schedule(phase), specs)
    anchors, checked, rows = controls(), set(), []
    journal = phase + "-draws.jsonl"
    failure = None
    with ThreadPoolExecutor(max_workers=1) as pool, open(journal, "xb") as out:
        for spec in specs:
            row = skip(spec) if failure else native.measure(pool, binary, spec)
            if failure is None:
                try:
                    verify_semantics(row, anchors, checked)
                except (Mismatch, Divergence) as error:
                    failure = {"request": spec["request"], "mismatch": error.record}
                    row["first_difference"] = failure
            rows.append(row)
            out.write(encode(row) + b"\n")
            out.flush()
            if len(rows) % 50 == 0 or len(rows) == len(specs):
                print(
                    f"{phase}: {len(rows)}/{len(specs)} dispositions",
                    file=sys.stderr,
                    flush=True,
                )
    log["draws_sha256"] = digest_file(journal)
    log["observed"] = summarize(phase, rows, anchors)
    if failure is not None:
        log["observed"]["timed_recommendation"] = "disable_shadow"
        log["observed"]["complete"] = False
        raise Mismatch("parity", "identical ordered work", failure)
    check("all_measured", True, log["observed"]["complete"])
    return log["observed"]


class LaunchJournal:
    """Consume the actual spawn sequence once, including concurrent pairs."""

    def __init__(self, binary, lines):
        self.binary = binary
        self.lines = iter(lines)
        self.last_start = -1
        self.last_end = 0

    def group(self, label, parent, *runs):
        # A pair may overlap internally. The next pair or standalone job
        # cannot start until both processes have exited and drained.
        for index, run in enumerate(runs):
            where = f"{label}[{index}]"
            pid, start, end = run["pid"], run["start_ns"], run["end_ns"]
            verb, digest = run["verb"], run["input_sha256"]
            check(
                where + ".identity",
                True,
                all(type(n) is int and n > 0 for n in (pid, parent)),
            )
            check(
                where + ".launch",
                f"{pid}\t{parent}\t{start}\t{verb}\t{digest}",
                next(self.lines, None),
            )
            check(
                where + ".command",
                [self.binary, verb, "--scenario", str(native.ROOT / "input" / digest)],
                run["command"],
            )
            check(
                where + ".sequence",
                True,
                type(start) is int
                and type(end) is int
                and self.last_start < start
                and self.last_end <= start < end,
            )
            check(where + ".elapsed", end - start, run["elapsed_ns"])
            if run["state"] == "ok":
                check(where + ".deadline", True, end - start < design.TIMEOUT_NS)
            self.last_start = start
        self.last_end = max(r["end_ns"] for r in runs)

    def draw(self, parent, row):
        spec, runs = row["spec"], row["runs"]
        for lane in spec["order"] + spec["complete"]:
            key = f"{spec['phase']}.{spec['request']}.{lane}"
            if lane in ("cold", "reuse"):
                self.group(key, parent, runs[lane + "_advice"], runs[lane])
            else:
                self.group(key, parent, runs[lane])

    def read_draws(self, phase, report, raw, planned):
        """Consume one trial's children from the same ordered log as its controls."""
        check("journal." + phase, report["draws_sha256"], sha(raw))
        rows = [decode(line) for line in raw.splitlines()]
        check("draws." + phase, len(planned), len(rows))
        for spec, row in zip(planned, rows, strict=True):
            check(f"{phase}.{spec['request']}.spec", spec, row["spec"])
            self.draw(report["producer_pid"], row)
        return rows

    def finish(self):
        check("launch.extra", None, next(self.lines, None))


def challenge_results(plant=""):
    from test_bundle_bench import challenge_cancellation_record, prove

    results = {name: prove(name, propagate=name == plant) for name in MUTANTS}
    results["cancellation_record"] = challenge_cancellation_record()
    return results


def expectation(step):
    expected = {
        "inputs": "same 96 native cases and independently checked assignments",
        "exact": True,
    }
    if step in TRIALS:
        expected.update(
            paired=design.MEASURE if step == "measured" else design.WARM,
            timeout_ns=design.TIMEOUT_NS,
            lanes=list(design.LANES),
        )
    return expected


def completed_counts(step):
    """An eligible prefix has one cold, four triples, three reuse controls, then seven jobs per draw."""
    done = STEPS[: STEPS.index(step) + 1]
    jobs = {"cold": 1, "incremental": 3, **dict.fromkeys(PRESSURE, 3)}
    jobs.update(
        warmup=design.WARM * len(design.LANES),
        measured=design.MEASURE * len(design.LANES),
    )
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "unexecuted": len(STEPS) - len(done),
        "missing": 0,
        "skipped": 0,
        "failed": 0,
        "unexpected_pass": 0,
        "raw_exit_2": 0,
        "refused": 0,
        "timeouts": 0,
        "native_runs": sum(jobs.get(s, 0) for s in done),
    }


def step_header(step, log, declared):
    fields(
        "step",
        log,
        case_id=step,
        ok=True,
        first_mismatch=None,
        source_sha256=PIN,
        binary_sha256=declared["binary_sha256"],
        revision=declared["source"]["revision"],
        expected=expectation(step),
        counts=completed_counts(step),
    )
    for key in ("duration_ns", "producer_pid"):
        check(step + "." + key, True, type(log[key]) is int and log[key] > 0)


def replay_step(step, log, declared, journal):
    step_header(step, log, declared)
    runs, parent = log["runs"], log["producer_pid"]
    if step in PRESSURE:
        check(step + ".children", 3, len(runs))
        control, front, advice = runs
        journal.group(step + ".control", parent, control)
        journal.group(step + ".paired", parent, advice, front)
        check(
            step + ".result",
            pressure_result(step, pressure_spec(step), runs),
            log["observed"],
        )
    elif step in ("cold", "incremental"):
        verb = design.GRID if step == "cold" else design.SHADOW
        digests = (
            [PIN]
            if step == "cold"
            else [sha(design.shadow_input(s)) for s in REUSE_CONTROLS]
        )
        check(step + ".children", len(digests), len(runs))
        for run, key in zip(runs, digests, strict=True):
            anchor = log["observed"] if step == "cold" else log["observed"][key]
            fields(
                step,
                run,
                verb=verb,
                input_sha256=key,
                state="ok",
                raw_exit=0,
                stdout=anchor["stdout"],
                stderr=EMPTY,
            )
            journal.group(step, parent, run)
    else:
        # Trials record children in the ordered draws, never as unpaired jobs.
        check(step + ".children", [], runs)
        if step == "mutants":
            check("mutants", challenge_results(), log["observed"])
    for r in runs:
        for kind, key in (
            ("input", "input_sha256"),
            ("stdout", "stdout"),
            ("stderr", "stderr"),
        ):
            native.read(kind, r[key])


def check_declaration(declared):
    source = declared["source"]
    check("source.clean", source["status_sha256"] == EMPTY, source["clean"])
    check("profile", Path(declared["binary"]).parent.name, declared["profile"])
    fields(
        "limits",
        declared["limits"],
        foreground_jobs=1,
        advisory_jobs=1,
        queue_capacity=0,
        threads_per_job=1,
        retention_bytes=design.MAX_BYTES,
        reduced_bytes=design.REDUCED,
    )
    fields(
        "workload",
        declared,
        schema="frr.bundle-measurement/v1",
        method="monotonic_ns_spawn_to_exit_and_pipe_eof",
        quantile="nearest_rank",
        warmup=design.WARM,
        measured=design.MEASURE,
        timeout_ns=design.TIMEOUT_NS,
        conditions=list(design.MODES),
        strata=list(design.STRATA),
        targets={
            "foreground_percent": 105,
            "complete_p95_percent": 90,
            "complete_p99_percent": 100,
        },
    )


def audit():
    # Replay the evidence from disk. Each distinct binary stream is hashed
    # and checked once even if repeated across thousands of fresh processes.
    declaration = load("declare.json")
    declared = declaration["observed"]
    step_header("declare", declaration, declared)
    check("declare.children", [], declaration["runs"])
    check_declaration(declared)
    journal = LaunchJournal(
        declared["binary"], (native.ROOT / "children.tsv").read_text().splitlines()
    )
    roster = Path("roster.json").read_bytes()
    check("roster_digest", declared["workload_sha256"], sha(roster))
    planned = {phase: design.schedule(phase) for phase in TRIALS}
    check("roster", planned, decode(roster))
    anchors, checked = controls(), set()
    grid = cold_grid()
    check("cold_oracle", anchors[PIN]["totals"], cold_report(grid))
    table_bytes = None
    for stratum in REUSE_CONTROLS:
        key = sha(design.shadow_input(stratum))
        result = decode(native.read("stdout", anchors[key]["stdout"]))
        work = validate_work(stratum, result, grid, table_bytes)
        check(stratum, anchors[key]["work"], work)
        if stratum == "repeat":
            table_bytes = work["table_bytes"]
    for step in STEPS[1:-1]:
        report = load(step + ".json")
        replay_step(step, report, declared, journal)
        if step not in TRIALS:
            continue
        raw = Path(step + "-draws.jsonl").read_bytes()
        rows = journal.read_draws(step, report, raw, planned[step])
        result = summarize(step, rows, anchors)
        check("summary." + step, report["observed"], result)
        check("complete." + step, True, result["complete"])
        for row in rows:
            verify_semantics(row, anchors, checked)
    journal.finish()
    return declared, result


def disposition(declared, result):
    revision = declared["source"]["revision"]
    eligible = (
        declared["source"]["clean"] is True
        and declared["source"]["status_sha256"] == EMPTY
        and bool(revision)
        and declared["built_revision"] == revision
        and declared["host"] in design.HOSTS
        and declared["profile"] in ("release", "debug")
    )
    return {
        "host": declared["host"],
        "revision": revision,
        "profile": declared["profile"],
        "workload_sha256": declared["workload_sha256"],
        "toolchain": declared["toolchain"],
        "eligible": eligible,
        "complete": result["complete"],
        "targets": result["targets"],
        "recommendation": result["timed_recommendation"]
        if eligible
        else "disable_shadow",
        "measured": result["overall"],
        "reuse_enabled": False,
    }


def pair(paths):
    original, reports = Path.cwd(), []
    for root in paths:
        try:
            os.chdir(root)
            declared, result = audit()
            report = disposition(declared, result)
            receipt = load("decision.json")
            step_header("decision", receipt, declared)
            fields("decision", receipt, runs=[], observed=report)
            reports.append(report)
        finally:
            os.chdir(original)
    return dict(design.paired_hosts(reports), reports=reports)


def produce(binary, step, log):
    if step == "declare":
        return declare(binary)
    origin = load("declare.json")["observed"]
    check("binary", origin["binary_sha256"], log["binary_sha256"])
    check("source", origin["source"], source_state())
    check("host", origin["host"], host())
    if step == "cold":
        run = one(binary, design.GRID, PIN, log)
        return {
            "stdout": run["stdout"],
            "totals": cold_report(decode(native.read("stdout", run["stdout"]))),
        }
    if step in PRESSURE:
        return pressure(binary, step, log)
    if step == "incremental":
        return preflight(binary, log)
    if step == "mutants":
        return challenge_results(PLANT)
    if step in TRIALS:
        return trial(binary, step, log)
    if step == "decision":
        return disposition(*audit())
    raise ValueError(step)


def plan(predicate):
    if PLANT and PLANT not in MUTANTS:
        raise ValueError("unknown benchmark plant")
    return {
        "bead": "BDX-0068",
        "byte_budget": 8 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "strata": design.STRATA,
            "measured": design.MEASURE,
            "warmup": design.WARM,
            "timeout_ns": design.TIMEOUT_NS,
            "controls": MUTANTS,
            "faults": PRESSURE,
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "required": True,
                "predicate": predicate,
                "fixture_id": "shortline-bench-" + n,
                "record": [
                    "case_id",
                    "revision",
                    "binary_sha256",
                    "expected",
                    "observed",
                    "source_sha256",
                    "runs",
                    "first_mismatch",
                    "counts",
                ],
            }
            for n in STEPS
        ],
    }


def run(binary, step):
    start = time.monotonic_ns()
    log = {
        "case_id": step,
        "source_sha256": PIN,
        "binary_sha256": digest_file(binary),
        "revision": revision(),
        "producer_pid": os.getpid(),
        "expected": expectation(step),
        "observed": None,
        "first_mismatch": None,
        "runs": [],
        "ok": False,
        "load": list(os.getloadavg()),
    }
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"] = True
    except (Mismatch, Divergence) as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (
        KeyError,
        IndexError,
        ValueError,
        TypeError,
        StopIteration,
        OSError,
        subprocess.SubprocessError,
    ) as error:
        log["first_mismatch"] = {"field": type(error).__name__, "message": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    log.update(
        duration_ns=time.monotonic_ns() - start, load_after=list(os.getloadavg())
    )
    i = STEPS.index(step)
    prior = [load(k + ".json") for k in STEPS[:i] if Path(k + ".json").is_file()] + [
        log
    ]
    samples = [s["observed"] for s in prior if s["case_id"] in TRIALS and s["observed"]]
    log["counts"] = {
        "enrolled": len(STEPS),
        "executed": len(prior),
        "unexecuted": len(STEPS) - i - 1,
        "missing": i + 1 - len(prior),
        "skipped": 0,
        "failed": sum(not s["ok"] for s in prior),
        "unexpected_pass": sum(
            (s["first_mismatch"] or {}).get("field") == "unexpected_pass" for s in prior
        ),
        "raw_exit_2": sum(r["raw_exit"] == 2 for s in prior for r in s["runs"])
        + sum(s["raw_exit_2"] for s in samples),
        "refused": sum(refused(r) for s in prior for r in s["runs"])
        + sum(s["refused"] for s in samples),
        "timeouts": sum(s["timeouts"] for s in samples),
        "native_runs": sum(len(s["runs"]) for s in prior)
        + sum(s["native_children"] for s in samples),
    }
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else 2


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("predicate")
    action = commands.add_parser("step")
    action.add_argument("binary", type=executable)
    action.add_argument("name", choices=STEPS)
    commands.add_parser("pair").add_argument(
        "runs", nargs=2, type=lambda p: Path(p).resolve(strict=True)
    )
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
    elif args.action == "pair":
        try:
            print(encode(pair(args.runs)).decode())
        except (
            Mismatch,
            Divergence,
            KeyError,
            IndexError,
            ValueError,
            TypeError,
            OSError,
        ) as err:
            print(f"unqualified comparison: {err}", file=sys.stderr)
            sys.exit(2)
    else:
        sys.exit(run(args.binary, args.name))
