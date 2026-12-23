"""BDX-0062. Unit controls for the warning CLI's saved child records."""

import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report_warning as warning
import warning_oracle as oracle
from freight_checks import Mismatch, sha

DIAGNOSTICS = {
    "bad-law": "report-warning: empty probability law\n",
    "changed-input": "report-warning: study requires original Shortline scenario digest\n",
    "bad-frequency": "report-warning: warning rates must be twentieths from 0 to 20\n",
}


def refusal_record():
    """A unit input with one rejected request. No native execution is claimed."""
    data = {
        "bad-law-runs/source.json": warning.source("bad-law"),
        "bad-law-runs/report.stdout": b"",
        "bad-law-runs/report.stderr": DIAGNOSTICS["bad-law"].encode(),
    }
    attempt = {
        "command": ["/unit/xtask", "report-warning", "--scenario", "bad-law-runs/source.json"],
        "elapsed_ns": 1,
        "raw_exit": 2,
        "stdout": "bad-law-runs/report.stdout",
        "stderr": "bad-law-runs/report.stderr",
        "stdout_sha256": sha(data["bad-law-runs/report.stdout"]),
        "stderr_sha256": sha(data["bad-law-runs/report.stderr"]),
    }
    log = {
        "case_id": "bad-law",
        "binary_sha256": "a" * 64,
        "expected": {"exit": 2, "detector": None},
        "inputs": {"bad-law-runs/source.json": sha(data["bad-law-runs/source.json"])},
        "runs": [attempt],
        "observed": warning.verify("bad-law", 2, b"", DIAGNOSTICS["bad-law"]),
        "first_mismatch": None,
        "ok": True,
    }
    return log, data


class WarningCalibrationTests(unittest.TestCase):
    def test_partition_and_noisy_study_require_the_correct_licensed_forecast(self):
        control = {
            "law": list(oracle.LAW),
            "partitions": [{"driver": oracle.offer(kind)["driver"]} for kind in oracle.PARTITIONS],
            "warnings": [{"study": oracle.offer(rates=(q, q), fees=(150, 150))} for q in oracle.ACCURACY],
        }
        warning.check_sources(control)
        for mutation in ("late-driver", "wrong-partition", "unlicensed", "law-stripped"):
            c = deepcopy(control)
            driver = c["partitions"][3]["driver"]
            study = c["warnings"][3]["study"]
            if mutation == "late-driver":
                driver["delivered_ms"] = 1
            elif mutation == "wrong-partition":
                driver["forecast"]["kind"] = "isolate_next"
            elif mutation == "unlicensed":
                study["driver"]["licensed"] = False
            else:
                study["law"] = None
            with self.subTest(mutation=mutation), self.assertRaises(Mismatch) as fault:
                warning.check_sources(c)
            self.assertEqual(fault.exception.record["field"], warning.MUTANTS[mutation][1])

    def test_expected_value_tie_differs_from_support_only_choice(self):
        # Both rules earn 1600 / 40 at the switch, but only the feeder
        # limits worst regret to 40 across all three states.
        weights = [20, 6, 14]
        reliable = [40, 40, 40]
        staged = [80, 70, -30]
        self.assertEqual(oracle.dot(weights, reliable), oracle.dot(weights, staged))
        feeder, stage = oracle.policy(20), oracle.policy(26)
        optimum = {
            "class": "none",
            "mass": sum(weights),
            "state_weights": weights,
            "choice": feeder,
            "ties": [feeder, stage],
            "rule": oracle.rule(20),
            "submitted_ms": [0, 0, 0],
            "regret": [top - v for top, v in zip([80, 70, 40], reliable, strict=True)],
            "contribution": oracle.dot(weights, reliable),
        }
        crossing = {"p2": oracle.fraction(7, 20), "value": oracle.fraction(1600, 40), "optimum": optimum}
        support = {"choice": feeder, "ties": [feeder], "worst_regret": max(optimum["regret"])}
        control = {"switches": [crossing], "support_only": support}
        warning.check_crossing(control)
        for mutation in ("support-regret", "missing-switch-tie"):
            c = deepcopy(control)
            if mutation == "support-regret":
                c["support_only"]["worst_regret"] = 0
            else:
                c["switches"][0]["optimum"]["ties"].pop()
            with self.subTest(mutation=mutation), self.assertRaises(Mismatch) as fault:
                warning.check_crossing(c)
            self.assertEqual(fault.exception.record["field"], warning.MUTANTS[mutation][1])


class WarningCaptureTests(unittest.TestCase):
    def test_unknown_command_is_a_failed_attempt_not_a_refusal(self):
        diagnostic = "xtask: unknown check `report-warning`\n"
        for case in ("calibration", "bad-law"):
            with self.subTest(case=case), self.assertRaises(Mismatch) as fault:
                warning.verify(case, 2, b"", diagnostic)
            failed = {
                "case_id": case,
                "ok": False,
                "observed": None,
                "first_mismatch": fault.exception.record,
                "runs": [{"raw_exit": 2}],
            }
            counts = warning.counts(case, [failed])
            self.assertEqual(counts["failed"], 1)
            self.assertEqual(counts["raw_exit_2"], 1)
            self.assertEqual(counts["refusals"], 0)
            self.assertEqual(counts["unexpected_pass"], 0)
            self.assertEqual(counts["missing"], warning.STEPS.index(case))

    def test_refusal_requires_exact_diagnostic_and_no_report(self):
        for case, diagnostic in DIAGNOSTICS.items():
            self.assertIn("refused", warning.verify(case, 2, b"", diagnostic))
            for code, raw, err in (
                (0, b"", diagnostic),
                (2, b"{}", diagnostic),
                (2, b"", diagnostic + "unexpected failure\n"),
                (2, b"", "unknown command: " + diagnostic),
                (2.0, b"", diagnostic),
            ):
                with self.subTest(case=case, code=code, err=err), self.assertRaises(Mismatch):
                    warning.verify(case, code, raw, err)

    def test_valid_refusal_and_unexpected_success_remain_distinct(self):
        valid, _ = refusal_record()
        bad = {
            "case_id": "changed-input",
            "ok": False,
            "first_mismatch": {"field": "refused"},
            "runs": [{"raw_exit": 0}],
        }
        counts = warning.counts("changed-input", [valid, bad])
        self.assertEqual(counts["refusals"], 1)
        self.assertEqual(counts["passed"], 1)
        self.assertEqual(counts["failed"], 1)
        self.assertEqual(counts["unexpected_pass"], 1)
        self.assertEqual(counts["native_children"], 2)
        self.assertEqual(counts["executed"] + counts["missing"] + counts["unexecuted"], len(warning.STEPS))

    def test_success_flag_cannot_convert_a_missing_or_wrong_child_into_a_refusal(self):
        valid, _ = refusal_record()
        for runs in ([], [{"raw_exit": 0}], [{"raw_exit": 2.0}], valid["runs"] * 2):
            with self.subTest(runs=len(runs)):
                counts = warning.counts("bad-law", [{**valid, "runs": runs}])
                self.assertEqual(counts["refusals"], 0)
        self.assertEqual(warning.counts("bad-law", [{**valid, "observed": None}])["refusals"], 0)
        self.assertEqual(
            warning.counts("bad-law", [{**valid, "runs": [{"raw_exit": False}]}])["unexpected_pass"], 0
        )

    def test_missing_prefix_cannot_pass_coverage(self):
        with self.assertRaisesRegex(Mismatch, "coverage.roster"):
            warning.produce("/unit/xtask", "coverage", {"binary_sha256": "a" * 64}, [])

    def test_replay_rejects_altered_or_misdirected_evidence(self):
        valid, data = refusal_record()

        def replay(log):
            warning.replay("/unit/xtask", "a" * 64, "bad-law", log, lambda path: data[str(path)])

        replay(valid)
        for mutation, field in (
            ("expected", "expected.exit"),
            ("inputs", "inputs"),
            ("omitted", "runs"),
            ("extra", "runs"),
            ("time", "duration"),
            ("boolean", "duration"),
            ("command", "command"),
            ("different-stream", "stdout"),
            ("digest", "stderr_sha256"),
            ("result", "observed"),
        ):
            changed = deepcopy(valid)
            child = changed["runs"][0]
            if mutation == "expected":
                changed["expected"]["exit"] = 0
            elif mutation == "inputs":
                changed["inputs"] = {}
            elif mutation == "omitted":
                changed["runs"] = []
            elif mutation == "extra":
                changed["runs"].append(deepcopy(child))
            elif mutation in ("time", "boolean"):
                child["elapsed_ns"] = 0 if mutation == "time" else True
            elif mutation == "command":
                child["command"][1] = "compare-car-orders"
            elif mutation == "different-stream":
                child["stdout"] = "changed-input-runs/report.stdout"
            elif mutation == "digest":
                child["stderr_sha256"] = sha(b"")
            else:
                changed["observed"] = {"refused": "other"}
            with self.subTest(mutation=mutation), self.assertRaisesRegex(Mismatch, field):
                replay(changed)


if __name__ == "__main__":
    unittest.main()
