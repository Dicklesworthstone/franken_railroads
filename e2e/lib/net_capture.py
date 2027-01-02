"""Check saved network runner files against their ordered, validated log."""

import hashlib
import json
import os
import subprocess
import unittest


class NetCapture(unittest.TestCase):
    verb = "net.project"

    def artifact(self, row):
        return row["step"] + ".json", 0

    def verified_steps(self, run, steps, plant, first, rc):
        self.assertEqual(rc, 2 if first else 0)
        rows = [json.loads(row) for row in (run / "log.jsonl").read_bytes().splitlines()]
        summary = rows[-1]
        print(self.script, plant or "control", summary, flush=True)
        self.assertEqual(summary["tag"], "summary")
        self.assertEqual(summary["bead"], self.bead)
        self.assertEqual(summary["denominator"], len(steps))
        self.assertEqual(summary["first_failing"], first)
        self.assertEqual(summary["passed"], steps.index(first) if first else len(steps))
        self.assertEqual(summary["failed"], int(bool(first)))
        self.assertEqual((summary["faults"], summary["skipped"]), (0, 0))
        self.assertEqual(summary["unexecuted"], len(steps) - summary["passed"] - summary["failed"])
        validation = json.loads((run / "validate_log.json").read_bytes())
        self.assertEqual(validation["records"], rows)
        self.assertEqual(validation["exit_code"], rc)
        self.assertEqual(validation["plan_bead"], summary["bead"])
        self.assertIs(validation["plan_self_test"], False)
        self.assertEqual(validation["plan_plant"], plant or None)
        self.assertEqual(summary.get("plant"), plant or None)
        self.assertEqual(validation["verdict"], {
            "verdict": "Valid", "met": not first,
            "unmet_required": steps[summary["passed"]:],
        })
        self.assertEqual([row["step"] for row in rows[:-1]], steps)
        self.assertEqual([row["verdict"] for row in rows[:-1]],
                         ["pass"] * summary["passed"] + ["fail"] * summary["failed"]
                         + ["unexecuted"] * summary["unexecuted"])
        observed = {row["step"]: row for row in rows[:-1]}
        self.check_files(run, rows, summary["run_id"])
        if first:
            fault = json.loads((run / "crash_pack/failing_record.json").read_bytes())
            self.assertEqual(fault, observed[first])
        return observed

    def check_files(self, run, rows, run_id):
        raw, expected = [], []
        for row in rows:
            self.assertEqual(row["run_id"], run_id)
            self.assertEqual(row["script"], self.script)
            if row["tag"] == "summary" or row["verdict"] == "unexecuted":
                continue
            step = row["step"]
            if row["tag"] == "artifact_step":
                name, exit_code = self.artifact(row)
                self.assertEqual(row.get("child_exit"), exit_code)
                self.assertEqual(row["object"], name)
                digest = hashlib.sha256((run / row["object"]).read_bytes()).hexdigest()
                self.assertEqual(row["digest"], "sha256:" + digest)
                continue
            self.assertEqual(row["tag"], "cab_step")
            self.assertEqual(row["verb"], self.verb)
            self.assertEqual(row["reality"], "record")
            self.assertIsNone(row["world_digest"])
            envelope = (run / "steps" / step / "envelope.json").read_bytes()
            wire = json.loads(envelope)
            self.assertEqual(wire["event"], f"frr.{self.verb}/1")
            self.assertEqual(wire["read_scope"], "record")
            self.assertEqual(wire["reality"], "no-claim")
            self.assertEqual(wire["flags"], row["flags"])
            self.assertFalse(any(wire["flags"].values()))
            self.assertEqual(wire.get("artifact_digest"), row["artifact_digest"])
            self.assertEqual(wire.get("claim_type"), row["claim_type"])
            raw.append(envelope)
            expected.append(row["output_digest"])
        if raw:
            cmd = [os.environ["FRR_HARNESS_BIN"], "e2e", "cab-digests"]
            actual = subprocess.check_output(cmd, input=b"".join(raw)).decode("ascii").splitlines()
            self.assertEqual(actual, expected, "captured Cab stdout differs from its recorded bytes")
