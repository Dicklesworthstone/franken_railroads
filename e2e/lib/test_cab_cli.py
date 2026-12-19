"""BDX-0055 unit tests for the BD-0053 capture inventory. Run with python3 -I."""

import io
import json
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
            {"step": s, "kind": "cab_step", "required": True, "expected_exit": 0} for s in steps
        ] + [{"step": "envelopes", "kind": "artifact_step", "required": True}])
        self.rows = [dict(identity, tag="cab_step", step=s, verdict="pass", exit_code=0) for s in steps]
        self.plan["steps"][7].update(expected_exit=7, expected_refusal="RC-312")
        self.rows[7].update(exit_code=7, refusal_code="RC-312")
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

    def test_pass_verdict_cannot_hide_an_outcome_mismatch(self):
        for index, changes in ((7, {"exit_code": 0}), (7, {"refusal_code": "RC-617"}),
                               (7, {"refusal_code": None}), (0, {"refusal_code": "RC-612"}),
                               (0, {"exit_code": False}), (0, {"exit_code": 0.0})):
            with self.subTest(step=index, changes=changes):
                rows = self.rows.copy()
                rows[index] = dict(rows[index], **changes)
                self.assertEqual(capture_errors(self.plan, rows, self.files),
                                 ["unexpected Cab outcome: " + rows[index]["step"]])

    def test_other_script_cannot_replace_the_run(self):
        self.plan["script"] = "other"
        for row in self.rows:
            row["script"] = "other"
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), ["invalid Cab run identity"])

    def test_truncated_plan_and_log(self):
        self.plan["steps"].pop(0)
        errors = capture_errors(self.plan, self.rows[1:], self.files)
        self.assertEqual(len(errors), 2)
        self.assertIn("unexpected Cab plan", errors[0])
        self.assertIn("unexpected Cab log", errors[1])

    def test_extra_optional_command(self):
        self.plan["steps"].insert(1, {"step": "extra", "kind": "cab_step", "required": False})
        errors = capture_errors(self.plan, self.rows, self.files)
        self.assertIn("unexpected Cab plan", errors[0])


class CaptureWire(unittest.TestCase):
    def setUp(self):
        # Minimal shape control, independent of the recorded real-session replay.
        self.envelope = {
            "v": 1, "req": "request", "mode": "sim", "event": "frr.version/1",
            "world": None, "target": None, "provider_lane": None, "certificate": None,
            "data": {}, "reality": "no-claim", "data_digest": "a" * 64,
            "effect": {"execution_authorized": False, "release": None},
            "flags": dict.fromkeys(helper["FLAGS"], False),
            "anchor": {}, "budget": {}, "page": {}, "warnings": [],
            "next_actions": [], "replayed": False,
        }
        self.body = json.dumps(self.envelope).encode()

    def test_capture_byte_boundary(self):
        cap = helper["MAX_ENVELOPE_BYTES"]
        for size in (cap - 1, cap, cap + 1):
            with self.subTest(size=size):
                stream = io.BytesIO(self.body.ljust(size - 1) + b"\n")
                if size <= cap:
                    self.assertEqual(helper["read_envelope"](stream), self.envelope)
                else:
                    with self.assertRaises(ValueError):
                        helper["read_envelope"](stream)

    def test_incomplete_or_ambiguous_capture(self):
        for name, body in {
            "missing newline": self.body,
            "second line": self.body + b"\n{}\n",
            "flags only": b'{"flags":{},"effect":{"execution_authorized":false}}\n',
            "bad utf8": b'{"x":"\xff",' + self.body[1:] + b"\n",
            "duplicate": b'{"flags":null,' + self.body[1:] + b"\n",
            "nested duplicate": b'{"x":{"n":1,"n":2},' + self.body[1:] + b"\n",
            "nonfinite": b'{"x":NaN,' + self.body[1:] + b"\n",
        }.items():
            with self.subTest(name=name), self.assertRaises(ValueError):
                helper["read_envelope"](io.BytesIO(body))

    def test_wrong_field_types(self):
        for key, value in (("v", True), ("event", None), ("effect", True), ("data_digest", "x"),
                           ("replayed", 1), ("next_actions", {}), ("flags", [])):
            body = json.dumps({**self.envelope, key: value}).encode() + b"\n"
            with self.subTest(key=key), self.assertRaises(ValueError):
                helper["read_envelope"](io.BytesIO(body))


if __name__ == "__main__":
    unittest.main(verbosity=2)
