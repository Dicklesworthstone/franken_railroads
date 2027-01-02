"""Recheck saved source runs against the current plan and the bytes Cab produced."""

import hashlib
import json
import os
import subprocess
import unittest

from fetch_split import read


class SourceCapture(unittest.TestCase):
    def check_steps(self, run, script, spec, plant, rc, *, pending=(), failed=None):
        """A missing registration may leave exact steps unexecuted. No failure is waived."""
        harness = os.environ["FRR_HARNESS_BIN"]
        steps = {s["step"]: s for s in spec["steps"]}
        names = list(steps)
        self.assertEqual(len(names), len(spec["steps"]))
        self.assertEqual(bool(plant), bool(failed))
        unexecuted = names[names.index(failed) + 1:] if failed else list(pending)
        executed = [s for s in names if s not in unexecuted]
        self.assertEqual(rc, 2 if failed or unexecuted else 0)
        fresh = subprocess.run([harness, "validate-log", run], stdout=subprocess.PIPE, check=False)
        self.assertEqual(fresh.returncode, rc)
        check = json.loads(fresh.stdout)
        self.assertEqual(check, read(run / "validate_log.json"))
        self.assertEqual(check["exit_code"], rc)
        self.assertEqual(check["plan_bead"], spec["bead"])
        self.assertIs(check["plan_self_test"], False)
        self.assertEqual(check["plan_plant"], plant or None)
        unmet = ([failed] if failed else []) + unexecuted
        self.assertEqual(check["verdict"], dict(verdict="Valid", met=rc == 0, unmet_required=unmet))
        plan = read(run / "plan.json")
        self.assertEqual(plan["steps"], [dict(stateful=False, **{k: v for k, v in s.items()
                                                              if v is not None}) for s in steps.values()])
        rows = [json.loads(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
        self.assertEqual(check["records"], rows)
        for row in rows:
            self.assertEqual((row["script"], row["run_id"]), (script, run.name))
        summary = rows.pop()
        print(script, plant or "control", summary, flush=True)
        self.assertEqual((summary["tag"], summary["bead"], summary.get("plant")),
                         ("summary", spec["bead"], plant or None))
        self.assertEqual((summary["denominator"], summary["passed"], summary["failed"],
                          summary["unexecuted"], summary["first_failing"],
                          summary["skipped"], summary["faults"]),
                         (len(names), len(names) - len(unmet), int(bool(failed)),
                          len(unexecuted), failed, 0, 0))
        self.assertEqual([r["step"] for r in rows], executed + unexecuted)
        observed = {row["step"]: row for row in rows}
        outputs = {}
        for name, row in observed.items():
            spec_step = steps[name]
            self.assertEqual(row["tag"], spec_step["kind"])
            path = run / "steps" / name / "envelope.json"
            if name in unexecuted:
                self.assertEqual(row["verdict"], "unexecuted")
                self.assertFalse(os.path.lexists(path))
                if "object" in spec_step:
                    self.assertFalse(os.path.lexists(run / spec_step["object"]))
                continue
            self.assertEqual(row["verdict"], "fail" if name == failed else "pass")
            if row["tag"] == "artifact_step":
                self.assertEqual(row["object"], spec_step["object"])
                self.assertEqual(row["child_exit"], 0)
                if spec_step.get("expected_digest"):
                    self.assertEqual(row["digest"], spec_step["expected_digest"])
                else:
                    raw = (run / row["object"]).read_bytes()
                    self.assertEqual(row["digest"], "sha256:" + hashlib.sha256(raw).hexdigest())
                continue
            payload = path.read_bytes()
            self.assertEqual(payload.count(b"\n"), 1)
            env = json.loads(payload)
            self.assertEqual(env["event"], "frr." + row["verb"] + "/1")
            self.assertEqual(env["data"]["verb"], row["verb"])
            for value in (row, env):
                self.assertEqual(value["reality"], "no-claim")
                for k in ("claim_type", "world_digest", "artifact_digest"):
                    self.assertIsNone(value.get(k))
            pin = spec_step["fixture_id"]
            digest = (spec_step["expected_digest"] if pin == "snapshot"
                      else observed[pin.removeprefix("artifact:")]["digest"])
            self.assertEqual(row["input_digest"], digest)
            self.assertEqual(row["exit_code"], 0 if name == failed else spec_step["expected_exit"])
            code = None if name == failed else spec_step.get("expected_refusal")
            self.assertEqual(row["refusal_code"], code)
            self.assertEqual((env.get("refusal") or {}).get("code"), code)
            outputs[name] = payload
        if outputs:
            actual = subprocess.check_output([harness, "e2e", "cab-digests"],
                                             input=b"".join(outputs.values()))
            self.assertEqual(actual.decode().splitlines(), [observed[k]["output_digest"] for k in outputs])
        if failed:
            self.assertEqual(read(run / "crash_pack/failing_record.json"), observed[failed])
        return {name: json.loads(data) for name, data in outputs.items()}
