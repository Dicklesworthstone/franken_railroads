"""BDX-0060. Small hand-counted controls for the order comparison verifier."""

import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import order_bundles as bundles
from order_oracle import Divergence, encode, sha


def unresolved():
    return {
        "schema": "frr.shortline-order-bundles/v1",
        "scope": "evaluator_only",
        "reality": "no-claim",
        "reason": "missing context shortline-v1-lag1-wait0-mask00",
        "status": "unresolved",
        "cells": [],
    }


def refusal():
    return {
        "case_id": "missing-context",
        "ok": True,
        "first_mismatch": None,
        "observed": bundles.checked_output("missing-context", 2, encode(unresolved()), b""),
        "runs": [{"raw_exit": 2}],
    }


class IncompleteTests(unittest.TestCase):
    def test_unknown_command_counts_only_as_a_failed_exit(self):
        err = b"xtask: unknown check `order-bundles`\n"
        for name in ("bundles", "missing-context"):
            with self.subTest(name=name), self.assertRaises(Divergence) as fault:
                bundles.checked_output(name, 2, b"", err)
            entry = {
                "case_id": name,
                "ok": False,
                "first_mismatch": fault.exception.record,
                "observed": None,
                "runs": [{"raw_exit": 2}],
            }
            counts = bundles.counts(name, [entry])
            self.assertEqual(counts["failed"], 1)
            self.assertEqual(counts["raw_exit_2"], 1)
            self.assertEqual(counts["native_refusals"], 0)
            self.assertEqual(counts["missing"], bundles.STEPS.index(name))

    def test_unresolved_names_the_affected_context_and_publishes_no_estimate(self):
        name = "missing-context"
        valid = refusal()
        self.assertEqual(bundles.counts(name, [valid])["native_refusals"], 1)
        for patch in (
            {"reason": "missing context shortline-v1-lag0-wait0-mask00"},
            {"reason": "invalid request"},
            {"reason": True},
            {"cells": [{}]},
            {"winning_cost": 0},
            {"status": "resolved"},
        ):
            with self.subTest(patch=patch), self.assertRaises(Divergence):
                bundles.checked_output(name, 2, encode({**unresolved(), **patch}), b"")
        for code, err in ((0, b""), (2.0, b""), (2, b"warning")):
            with self.subTest(code=code, err=err), self.assertRaises(Divergence):
                bundles.checked_output(name, code, encode(unresolved()), err)

    def test_unexpected_success_never_earns_refusal_credit(self):
        entry = refusal()
        for child in ([], [{"raw_exit": 2}] * 2, [{"raw_exit": None}], [{"raw_exit": 0}]):
            with self.subTest(child=child):
                score = bundles.counts("missing-context", [{**entry, "runs": child}])
                self.assertEqual(score["native_refusals"], 0)
                self.assertEqual(score["unexpected_pass"], int(child == [{"raw_exit": 0}]))
        with self.assertRaisesRegex(Divergence, "steps"):
            bundles.coverage(None, "unit", [])


class ReplayTests(unittest.TestCase):
    def test_repeated_target_still_requires_two_named_launches(self):
        files, records = {}, []
        raw = b'{"input":"same target"}'
        for label in ("edit-0", "edit-1"):
            path = label + ".input.json"
            files[path] = raw
            files[label + ".stdout"] = b'{"selected":true}'
            files[label + ".stderr"] = b""
            records.append(
                {
                    "command": ["assign-car-orders", "--scenario", path],
                    "raw_exit": 0,
                    "elapsed_ns": 1,
                    "input_sha256": sha(raw),
                    "stdout": label + ".stdout",
                    "stdout_sha256": sha(files[label + ".stdout"]),
                    "stderr": label + ".stderr",
                    "stderr_sha256": sha(b""),
                }
            )

        def check(runs):
            saved = bundles.SavedCalls(runs, lambda path: files[str(path)])
            for label in ("edit-0", "edit-1"):
                self.assertEqual(saved(None, label, raw, {}), {"selected": True})
            saved.finish()

        check(records)
        for changed in (records[:1], records[::-1], records + records[:1]):
            with self.assertRaises(Divergence):
                check(changed)
        for key, value in (
            ("elapsed_ns", False),
            ("elapsed_ns", 0),
            ("elapsed_ns", 1.0),
            ("raw_exit", False),
            ("stdout", "edit-1.stdout"),
            ("stderr", "edit-1.stderr"),
            ("input_sha256", sha(b"other")),
            ("stdout_sha256", sha(b"other")),
            ("stderr_sha256", sha(b"other")),
        ):
            changed = deepcopy(records)
            changed[0][key] = value
            with self.subTest(key=key, value=value), self.assertRaises(Divergence):
                check(changed)
        for key in ("edit-0.input.json", "edit-1.stdout", "edit-1.stderr"):
            files[key] += b" "
            with self.subTest(file=key), self.assertRaises(Divergence):
                check(records)
            files[key] = files[key][:-1]

    def test_displacement_and_removal_are_distinct(self):
        def plan(mask, served):
            return {
                "context_id": str(mask),
                "mask": mask,
                "orders": [
                    {"order": k, "filled": True, "supply": {"car": k, "arrive_ms": 9}} for k in served
                ],
                "early": 1,
                "late": len(served) - 1,
            }

        displaced = bundles.difference(plan(0, ["100", "102"]), plan(1, ["100", "101"]))
        self.assertEqual(displaced["net"], 0)
        self.assertEqual(displaced["gained"], ["101"])
        self.assertEqual(displaced["displaced"], ["102"])
        repair = bundles.difference(plan(7, ["100", "102"]), plan(5, ["100", "101", "102"]))
        self.assertEqual((repair["remove"], repair["add"], repair["toggles"]), (2, 0, 1))
        self.assertEqual((repair["net"], repair["late_delta"]), (1, 1))


if __name__ == "__main__":
    unittest.main()
