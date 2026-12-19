"""BDX-0055 unit tests for the BD-0053 capture inventory. Run with python3 -I."""

import runpy
import unittest
from pathlib import Path

helper = runpy.run_path(str(Path(__file__).with_name("cab_cli.py")))
capture_errors = helper["capture_errors"]


class CaptureInventory(unittest.TestCase):
    def setUp(self):
        # These are input records for the inventory check, never a Cab run.
        steps = helper["CAB_STEPS"]
        self.assertEqual(len(set(steps)), 14)
        identity = {"run_id": "case-1", "script": "m0_cab_cli"}
        self.plan = dict(identity, steps=[
            {"step": s, "kind": "cab_step", "required": True} for s in steps
        ] + [{"step": "envelopes", "kind": "artifact_step", "required": True}])
        self.rows = [dict(identity, tag="cab_step", step=s, verdict="pass") for s in steps]
        self.files = {(s, f) for s in steps for f in ("envelope.json", "stderr.diag")}

    def test_complete_capture(self):
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), [])

    def test_each_missing_capture(self):
        for step, name in sorted(self.files):
            with self.subTest(step=step, name=name):
                errors = capture_errors(self.plan, self.rows, self.files - {(step, name)})
                self.assertEqual(errors, [f"missing {step}/{name}"])

    def test_wrong_capture_identity(self):
        old = ("release_approve", "envelope.json")
        swapped = (self.files - {old}) | {("other", "envelope.json")}
        self.assertEqual(capture_errors(self.plan, self.rows, swapped), [
            "missing release_approve/envelope.json", "unexpected other/envelope.json",
        ])
        self.rows[0] = self.rows[1]
        self.assertIn("unexpected Cab log", capture_errors(self.plan, self.rows, self.files)[0])

    def test_wrong_run(self):
        self.rows[0]["run_id"] = "case-2"
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), ["wrong run: runner_setup"])

    def test_truncated_plan_and_log(self):
        self.plan["steps"].pop(0)
        errors = capture_errors(self.plan, self.rows[1:], self.files)
        self.assertEqual(len(errors), 2)
        self.assertIn("unexpected Cab plan", errors[0])
        self.assertIn("unexpected Cab log", errors[1])


if __name__ == "__main__":
    unittest.main(verbosity=2)
