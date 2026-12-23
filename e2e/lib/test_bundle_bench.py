"""BDX-0068. Unit controls and negative checks against captured native runs."""

import io
import os
import sys
import unittest
from collections import Counter
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_bench as bench
import bundle_bench_design as design
from freight_checks import Mismatch, check, encode, sha


def sample_rows():
    rows = []
    for spec in design.schedule("measured"):
        runs = {}
        for lane in design.LANES:
            name = design.verb(lane)
            runs[lane] = {
                "verb": name,
                "input_sha256": spec["inputs"][name],
                "elapsed_ns": spec["request"] + 1,
                "state": "ok",
            }
        rows.append({"spec": spec, "runs": runs})
    return rows


def tail_quantiles():
    control = sample_rows()
    summary = design.evaluate("measured", control)
    check(
        "nearest",
        {"p50": 500, "p95": 950, "p99": 990},
        summary["overall"]["latency"]["solo"]["ns"],
    )
    check(
        "pairing",
        {"p50": 0, "p95": 0, "p99": 0},
        summary["overall"]["paired"]["reuse_minus_solo"]["ns"],
    )
    return "sample_count", lambda: design.evaluate("measured", control[:-10])


def stratum_balance():
    control = sample_rows()
    check(
        "balanced",
        {k: 200 for k in design.STRATA},
        design.validate_roster("measured", control),
    )
    orders = Counter(tuple(r["spec"]["order"]) for r in control)
    check("cyclic", [333, 333, 334], sorted(orders.values()))
    for r in control:
        if r["spec"]["stratum"] == "edit":
            r["spec"]["stratum"] = "repeat"
    return "schedule[1].stratum", lambda: design.validate_roster("measured", control)


def equivalent_work():
    control = sample_rows()
    design.validate_roster("measured", control)
    control[0]["runs"]["reuse_full"]["verb"] = "hit-only"
    return "draw[0].reuse_full.work[0]", lambda: design.validate_roster(
        "measured", control
    )


def cancellation_does_not_commit():
    foreground = {
        "state": "ok",
        "raw_exit": 0,
        "stdout": sha(b"one assignment"),
        "stderr": bench.EMPTY,
    }
    shadow = {"state": "cancelled", "raw_exit": -9, "pid": 7, "interrupted_pid": 7}
    bench.cancellation_check([foreground], foreground["stdout"], shadow)
    return "foreground.count", lambda: bench.cancellation_check(
        [foreground] * 2, foreground["stdout"], shadow
    )


def false_fast_path():
    data = {"schema": "test-only", "order": "101", "unfilled_cars": 1}
    ref = sha(encode(data))
    lookup = {"key": {"stdout": ref}}
    row = {"input_sha256": "key", "stdout": ref, "elapsed_ns": 100}
    bench.exact_shadow("reuse_full", lookup, row)
    row.update(stdout=sha(encode(dict(data, unfilled_cars=0))), elapsed_ns=1)
    return "reuse_full.semantic_parity", lambda: bench.exact_shadow(
        "reuse_full", lookup, row
    )


def threshold_boundary():
    def phases(value):
        return {"ns": {"p50": value, "p95": value, "p99": value}}

    control = {
        "solo": phases(100),
        "cold": phases(105),
        "reuse": phases(105),
        "cold_full": phases(100),
        "reuse_full": phases(90),
    }
    decision = design.thresholds(control)
    check(
        "inclusive",
        {
            "benefit": True,
            "p99_no_regression": True,
            "interference": {"cold": [], "reuse": []},
        },
        decision,
    )
    above = deepcopy(control)
    above["reuse_full"]["ns"].update(p95=91, p99=101)
    check("benefit", False, design.thresholds(above)["benefit"])
    check("regression", False, design.thresholds(above)["p99_no_regression"])
    above["reuse"]["ns"].update(p95=106, p99=106)
    return "foreground.target.length", lambda: check(
        "foreground.target", [], design.thresholds(above)["interference"]["reuse"]
    )


def timeout_retained():
    control = sample_rows()
    check("complete_control", True, design.evaluate("measured", control)["complete"])
    control[-1]["runs"]["reuse_full"].update(
        elapsed_ns=design.TIMEOUT_NS + 12345, state="timeout"
    )
    report = design.evaluate("measured", control)
    check("retained", 1000, report["overall"]["latency"]["reuse_full"]["enrolled"])
    check(
        "censored", 1, report["overall"]["latency"]["reuse_full"]["counts"]["timeout"]
    )
    check(
        "withhold",
        [False, None, "disable_shadow"],
        [report[k] for k in ("complete", "targets", "timed_recommendation")],
    )
    return "timeout.eligibility", lambda: check(
        "timeout.eligibility", True, report["complete"]
    )


def prove(name, propagate=False):
    if name not in bench.MUTANTS:
        raise ValueError(name)
    field, violate = globals()[name]()
    try:
        violate()
    except Mismatch as error:
        check("activation", field, error.record["field"])
        if propagate:
            raise
        return {"control": "passed", "rejected_at": field}
    raise Mismatch("unexpected_pass", field, "accepted")


def challenge_cancellation_record():
    """Run during the benchmark, on the real cold and cancellation captures."""
    declared = bench.load("declare.json")["observed"]
    cold, cancel = bench.load("cold.json"), bench.load("cancel.json")
    # The campaign starts with one grid process followed by a standalone
    # foreground, a cancelled advisory child and a foreground response.
    prefix = (bench.native.ROOT / "children.tsv").read_text().splitlines()[:4]

    def verify(log):
        journal = bench.LaunchJournal(declared["binary"], prefix)
        bench.replay_step("cold", cold, declared, journal)
        bench.replay_step("cancel", log, declared, journal)
        journal.finish()

    verify(cancel)
    rejected = {}
    for mutation, field in (
        ("empty", "cancel.children"),
        ("duplicate", "cancel.paired[1].launch"),
        ("finished", "cancel.state"),
        ("wrong_pid", "cancel.paired[0].launch"),
        ("wrong_binary", "cancel.control[0].command[0]"),
        ("clock", "cancel.control[0].elapsed"),
        ("duration", "cancel.duration_ns"),
        ("invented_launch", "step.counts.native_runs"),
        ("relaxed_comparison", "step.expected.exact"),
    ):
        altered = deepcopy(cancel)
        control, front, shadow = altered["runs"]
        if mutation == "empty":
            altered["runs"] = []
        elif mutation == "duplicate":
            altered["runs"][1] = shadow
        elif mutation == "finished":
            shadow.update(state="ok", raw_exit=0)
        elif mutation == "wrong_pid":
            shadow["pid"] = front["pid"]
        elif mutation == "wrong_binary":
            control["command"][0] += ".wrong"
        elif mutation == "clock":
            control["elapsed_ns"] += 1
        elif mutation == "duration":
            altered["duration_ns"] = 0
        elif mutation == "invented_launch":
            altered["counts"]["native_runs"] += 1
        else:
            altered["expected"]["exact"] = False
        try:
            verify(altered)
        except Mismatch as error:
            check("activation", field, error.record["field"])
            rejected[mutation] = field
        else:
            raise Mismatch("unexpected_pass", field, "accepted")
    return rejected


class TestBenchmark(unittest.TestCase):
    def test_reuse_controls_cannot_replace_the_full_cold_reference(self):
        cold = {"stdout": sha(b"grid")}
        inputs = {
            sha(design.shadow_input(s)): {"stdout": sha(s.encode())}
            for s in ("repeat", "bypass", "evict")
        }
        complete = bench.bind_controls(cold, inputs)
        comparison = {"input_sha256": bench.PIN, "stdout": cold["stdout"]}
        bench.exact_shadow("cold_full", complete, comparison)
        wrong = {"stdout": sha(b"single foreground assignment")}
        with self.assertRaisesRegex(Mismatch, "cold_full.semantic_parity"):
            bench.exact_shadow("cold_full", complete, {**comparison, **wrong})
        with self.assertRaisesRegex(Mismatch, r"controls\.inputs\.length"):
            bench.bind_controls(cold, {**inputs, bench.PIN: wrong})
        inputs.pop(sha(design.shadow_input("evict")))
        with self.assertRaisesRegex(Mismatch, r"controls\.inputs\[\d+\]"):
            bench.bind_controls(cold, {**inputs, bench.PIN: wrong})

    def test_trial_files_consume_one_continuous_launch_journal(self):
        # Unit clocks and synthetic process identities exercise parsing, order
        # and file boundaries only. They never enter a performance decision.
        binary = "/test/debug/xtask"
        lines, trials = [], {}
        for parent, phase in enumerate(("warmup", "measured"), start=11):
            planned = design.schedule(phase)
            raw = bytearray()
            for spec in planned:
                runs = {}
                for condition in spec["order"] + spec["complete"]:
                    if condition in ("cold", "reuse"):
                        lanes = (condition + "_advice", condition)
                    else:
                        lanes = (condition,)
                    for lane in lanes:
                        pid = 100 + len(lines)
                        start = 10 * len(lines) + 1
                        elapsed = 12 if lane.endswith("_advice") else 5
                        name = design.verb(lane)
                        digest = spec["inputs"][name]
                        lines.append(f"{pid}\t{parent}\t{start}\t{name}\t{digest}")
                        runs[lane] = {
                            "pid": pid,
                            "start_ns": start,
                            "end_ns": start + elapsed,
                            "elapsed_ns": elapsed,
                            "state": "ok",
                            "input_sha256": digest,
                            "verb": name,
                            "command": [
                                binary,
                                name,
                                "--scenario",
                                str(bench.native.ROOT / "input" / digest),
                            ],
                        }
                raw.extend(encode({"spec": spec, "runs": runs}) + b"\n")
            header = {"producer_pid": parent, "draws_sha256": sha(raw)}
            trials[phase] = (header, bytes(raw), planned)

        self.assertEqual(len(lines), 7140)
        journal = bench.LaunchJournal(binary, lines)
        for phase, count in (("warmup", 20), ("measured", 1000)):
            parsed = journal.read_draws(phase, *trials[phase])
            self.assertEqual(len(parsed), count)
            self.assertEqual(
                journal.last_start,
                10 * (7 * (20 if phase == "warmup" else 1020) - 1) + 1,
            )
        journal.finish()
        # Lose just the first measured launch across the file boundary.
        journal = bench.LaunchJournal(binary, lines[:140] + lines[141:])
        journal.read_draws("warmup", *trials["warmup"])
        with self.assertRaisesRegex(Mismatch, r"measured\.0\.solo\[0\]\.launch"):
            journal.read_draws("measured", *trials["measured"])

        header, raw, planned = trials["warmup"]
        for defect, target in (
            ("changed", "journal.warmup"),
            ("omitted", "draws.warmup"),
            ("reordered", "warmup.0.spec.request"),
        ):
            with self.subTest(defect=defect):
                records = raw.splitlines(keepends=True)
                if defect == "reordered":
                    records[0], records[1] = records[1], records[0]
                else:
                    records.pop()
                edited = b"".join(records)
                altered = (
                    header
                    if defect == "changed"
                    else dict(header, draws_sha256=sha(edited))
                )
                journal = bench.LaunchJournal(binary, lines)
                with self.assertRaises(Mismatch) as failure:
                    journal.read_draws("warmup", altered, edited, planned)
                self.assertEqual(failure.exception.record["field"], target)

    def test_success_requires_all_children_and_exact_comparison(self):
        declared = {"binary_sha256": "test", "source": {"revision": "fixture"}}
        for step, total in (
            ("cold", 1),
            ("resource", 13),
            ("incremental", 16),
            ("warmup", 156),
            ("measured", 7156),
            ("decision", 7156),
        ):
            with self.subTest(step=step):
                counts = bench.completed_counts(step)
                self.assertEqual(counts["native_runs"], total)
                log = {
                    "case_id": step,
                    "ok": True,
                    "first_mismatch": None,
                    "source_sha256": bench.PIN,
                    "binary_sha256": "test",
                    "revision": "fixture",
                    "duration_ns": 1,
                    "producer_pid": 7,
                    "expected": bench.expectation(step),
                    "counts": counts,
                }
                bench.step_header(step, log, declared)
                for key, change, field in (
                    (
                        "counts",
                        dict(counts, native_runs=total - 1),
                        "step.counts.native_runs",
                    ),
                    (
                        "expected",
                        dict(log["expected"], exact=False),
                        "step.expected.exact",
                    ),
                    ("duration_ns", 0, step + ".duration_ns"),
                    ("producer_pid", True, step + ".producer_pid"),
                ):
                    with self.assertRaises(Mismatch) as failure:
                        bench.step_header(step, {**log, key: change}, declared)
                    self.assertEqual(failure.exception.record["field"], field)

    def test_clean_flag_must_agree_with_status_digest_and_revision(self):
        declared = {
            "source": {"clean": True, "revision": "test", "status_sha256": bench.EMPTY},
            "built_revision": "test",
            "profile": "release",
            "host": design.HOSTS[0],
            "toolchain": "test",
            "workload_sha256": "test",
        }
        result = {
            "complete": True,
            "targets": {},
            "timed_recommendation": "reuse_candidate",
            "overall": {},
        }
        self.assertTrue(bench.disposition(declared, result)["eligible"])
        declared["source"]["status_sha256"] = sha(b" M xtask/src/lib.rs\n")
        with self.assertRaisesRegex(Mismatch, "source.clean"):
            bench.check_declaration(declared)
        self.assertFalse(bench.disposition(declared, result)["eligible"])
        declared["source"].update(status_sha256=bench.EMPTY, revision=None)
        declared["built_revision"] = None
        self.assertEqual(
            bench.disposition(declared, result)["recommendation"], "disable_shadow"
        )

    def test_projection_fifo_rebuilds_and_charges_exact_bytes(self):
        # Two slots. The hit on A must not promote it ahead of B.
        cases = [
            {
                "scenario_json": key,
                "wait_ms": 0,
                "scenario_sha256": "a",
                "report": {},
                "attempts": [],
            }
            for key in ("aa", "bb", "aa", "cc", "aa")
        ]
        charge = len(b'aa{"scenario_sha256":"a","report":{},"attempts":[]}')
        table = 24
        limit = table + 2 * charge
        trace = bench.cache_trace(cases, limit, table)
        self.assertEqual(trace["evicted"], 2)
        self.assertEqual(trace["peak_bytes"], limit)
        self.assertEqual(trace["retained_bytes"], limit)
        self.assertEqual(
            [event["reason"] for event in trace["events"]],
            [
                "empty",
                "changed_input",
                "exact_input",
                "evicted_oldest",
                "evicted_oldest",
            ],
        )
        # One byte less now forces a replacement at each step.
        tight = bench.cache_trace(cases, limit - 1, table)
        self.assertEqual(tight["evicted"], 4)
        self.assertEqual(tight["peak_bytes"], table + charge)
        self.assertEqual(tight["retained_bytes"], table + charge)
        # A larger request must remove two entries, then charge UTF-8 bytes.
        larger = dict(cases[0], scenario_json="éx")
        double = bench.cache_trace([*cases[:2], larger], limit, table)
        self.assertEqual(double["evicted"], 2)
        self.assertEqual(double["peak_bytes"], limit)
        self.assertEqual(double["retained_bytes"], table + charge + 1)
        bypass = bench.cache_trace(cases, 0, 0)
        self.assertEqual(bypass["retained_bytes"], 0)
        self.assertTrue(all(e["reason"] == "not_retained" for e in bypass["events"]))
        with self.assertRaisesRegex(Mismatch, "entry.fits"):
            bench.cache_trace([larger], table + charge, table)

    def test_exit_two_needs_an_unresolved_shadow(self):
        usage = {"raw_exit": 2, "verb": design.SHADOW, "stderr": sha(b"unknown check")}
        self.assertFalse(bench.refused(usage))
        outcome = {
            "schema": "frr.shortline-reuse/v1",
            "status": "unresolved",
            "scope": "evaluator_only",
            "source_sha256": bench.PIN,
            "mode": "reuse",
            "view": "grid",
            "reality": "no-claim",
            "incumbent_changed": False,
            "reason": "work_budget",
        }
        for reason in ("work_budget", "semantic_mismatch"):
            self.assertTrue(
                bench.unresolved_shadow(encode(dict(outcome, reason=reason)))
            )
        for bad in (
            b"",
            b"usage",
            b"null",
            b"{}",
            encode(dict(outcome, status="resolved")),
            encode(dict(outcome, result={})),
            encode(dict(outcome, source_sha256="wrong")),
            encode(dict(outcome, reason="unknown")),
            encode(dict(outcome, incumbent_changed=True)),
        ):
            self.assertFalse(bench.unresolved_shadow(bad))

    def test_launch_journal_binds_every_draw_once(self):
        # Synthetic clocks exercise ordering and reuse of evidence only.
        parent = 7
        binary = "/test/debug/xtask"
        spec = design.schedule("warmup")[0]
        lines, runs = [], {}
        for i, lane in enumerate(
            (
                "solo",
                "cold_advice",
                "cold",
                "reuse_advice",
                "reuse",
                "cold_full",
                "reuse_full",
            )
        ):
            name = design.verb(lane)
            digest = spec["inputs"][name]
            start = 10 * i + 1
            elapsed = 12 if lane.endswith("_advice") else 5
            pid = i + 100
            lines.append(f"{pid}\t{parent}\t{start}\t{name}\t{digest}")
            runs[lane] = {
                "pid": pid,
                "start_ns": start,
                "end_ns": start + elapsed,
                "elapsed_ns": elapsed,
                "state": "ok",
                "input_sha256": digest,
                "verb": name,
                "command": [
                    binary,
                    name,
                    "--scenario",
                    str(bench.native.ROOT / "input" / digest),
                ],
            }
        row = {"spec": spec, "runs": runs}
        journal = bench.LaunchJournal(binary, lines)
        journal.draw(parent, row)
        journal.finish()
        for bad in (lines[:-1], lines[1:], lines[::-1], lines + [lines[-1]]):
            with self.assertRaises(Mismatch):
                journal = bench.LaunchJournal(binary, bad)
                journal.draw(parent, row)
                journal.finish()
        journal = bench.LaunchJournal(binary, lines + lines)
        journal.draw(parent, row)
        with self.assertRaisesRegex(Mismatch, "sequence"):
            journal.draw(parent, row)
        with self.assertRaisesRegex(Mismatch, "launch"):
            bench.LaunchJournal(binary, lines).draw(parent + 1, row)

    def test_broken_pid_journal_reaps_child(self):
        # An actual pipe with its reader closed fails when the buffered PID
        # is flushed. A short real process suffices to check exit ownership.
        class Journal(io.TextIOWrapper):
            def write(self, line):
                self.pid = int(line.split("\t")[0])
                return super().write(line)

        reader, writer = os.pipe()
        os.close(reader)
        journal = Journal(os.fdopen(writer, "wb"))
        with self.assertRaises(BrokenPipeError):
            bench.native.launch(sys.executable, "-V", "unused", journal=journal)
        with self.assertRaises(ChildProcessError):
            os.waitpid(journal.pid, os.WNOHANG)

    def test_all_controls_and_explicit_red_paths(self):
        for name in bench.MUTANTS:
            with self.subTest(name=name):
                result = prove(name)
                with self.assertRaises(Mismatch) as error:
                    prove(name, propagate=True)
                self.assertEqual(error.exception.record["field"], result["rejected_at"])
                print(name, result, file=sys.stderr)

    def test_right_censoring_and_skipped_rows(self):
        states = [{"state": "ok", "elapsed_ns": i + 1} for i in range(100)]
        for r in states[-6:]:
            r.update(state="timeout", elapsed_ns=design.TIMEOUT_NS + 5)
        tail = design.tail(states)
        self.assertEqual(tail["censored"], ["p95", "p99"])
        self.assertEqual(tail["ns"]["p95"], design.TIMEOUT_NS)
        states[0] = {"state": "skipped"}
        self.assertEqual(design.tail(states)["ns"], {})

    def test_two_hosts_at_one_revision(self):
        a, b = [
            {
                "host": host,
                "revision": "test-only",
                "toolchain": "1.100.0",
                "profile": "release",
                "workload_sha256": "same",
                "complete": True,
                "eligible": True,
                "recommendation": "reuse_candidate",
            }
            for host in design.HOSTS
        ]
        self.assertTrue(design.paired_hosts([a, b])["reuse_permitted"])
        self.assertFalse(
            design.paired_hosts([a, dict(b, eligible=False)])["reuse_permitted"]
        )
        with self.assertRaises(Mismatch):
            design.paired_hosts([a, a])
        for key in ("revision", "profile", "toolchain", "workload_sha256"):
            with self.assertRaises(Mismatch):
                design.paired_hosts([a, dict(b, **{key: "changed"})])


if __name__ == "__main__":
    unittest.main(verbosity=2)
