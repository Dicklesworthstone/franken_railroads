"""BDX-0056 unit cases, driven by runner_cab_digest_audit on synthetic in-flight data.

The terminal metadata, qualification and real Cab controls belong only to
m0_cab_capture_replay.sh. These tests isolate per-command comparisons.
"""

import json
import os
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cab_replay as replay

cab = replay.cab


class ReplayInputs(unittest.TestCase):
    def test_predeclared_roster(self):
        cases = replay.roster()
        self.assertEqual(len(cases), 62)
        self.assertEqual(len(set(cases)), len(cases))
        self.assertEqual(len([n for n in cases if n.startswith("omit-")]), 28)

    def test_single_byte_plants(self):
        raw = b'{"data_digest":"' + b"f" * 64 + b'"}\n'
        nibble, space = replay.substitutions(raw)
        self.assertEqual(len(nibble), len(raw))
        self.assertEqual(sum(a != b for a, b in zip(raw, nibble)), 1)
        self.assertNotEqual(json.loads(raw), json.loads(nibble))
        self.assertEqual(json.loads(raw), json.loads(space))
        self.assertEqual(replay.difference(raw, nibble), raw.index(b"f"))
        self.assertEqual(replay.difference(raw, space), len(raw) - 1)


@unittest.skipUnless("CAB_AUDIT_SCRATCH" in os.environ, "requires runner_cab_digest_audit's native captures")
class ReplayBindings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = Path(os.environ["CAB_AUDIT_SCRATCH"])
        clean = cls.root / "intact"
        keys = ["plan.json", "log.jsonl", "runner_state.json"]
        keys.extend(replay.capture(*pair) for pair in replay.FILES)
        files = {name: (clean / name).read_bytes() for name in keys}
        rows = [json.loads(row) for row in files["log.jsonl"].splitlines()]
        cls.ref = dict(files=files, rows={row["step"]: row for row in rows},
                       stderr=json.loads(files["runner_state.json"])["cab_stderr_sha256"],
                       p15=json.loads((clean / "envelopes.json").read_bytes()))

    def check_view(self, changes):
        view = replay.view(self.root / self._testMethodName / ("fault" if changes else "control"),
                           self.ref, changes)
        observed = {}
        p15 = cab.audit(view, view / "absent", observed)
        result = replay.compare(p15, observed, self.ref, [])
        self.assertEqual(result["ok"], not changes, result)
        return result

    def test_exact_capture_digest(self):
        self.check_view({})
        path = replay.capture("verbs")
        raw = self.ref["files"][path]
        spaced = raw[:-1] + b" \n"
        self.assertEqual(json.loads(raw), json.loads(spaced))
        result = self.check_view({path: spaced})
        self.assertEqual(result["bad_stdout"], ["verbs"])
        self.assertEqual(result["errors"], ["output digest mismatch: verbs"])

    def test_swapped_captures(self):
        self.check_view({})
        a, b = replay.capture(replay.SETUP), replay.capture(replay.RELEASE)
        files = self.ref["files"]
        for name in (a, b):
            self.assertTrue(all(x is False for x in json.loads(files[name])["flags"].values()))
        result = self.check_view({a: files[b], b: files[a]})
        self.assertEqual(result["bad_stdout"], [replay.SETUP, replay.RELEASE])
        self.assertEqual(result["refusals"][replay.SETUP], "RC-312")

    def test_refusal_capture(self):
        self.assertEqual(self.check_view({})["refusals"][replay.RELEASE], "RC-312")
        self.assertEqual(self.ref["rows"][replay.RELEASE]["exit_code"], 7)
        path = replay.capture(replay.RELEASE)
        self.assertEqual(self.check_view({path: None})["missing"], [path])

    def test_existing_digest_binding(self):
        clean = self.check_view({})
        # Keep every envelope and every digest. Even a self-consistent new
        # plan and log cannot transfer the original run's identity.
        files = self.ref["files"]
        original = json.loads(files["plan.json"])["run_id"].encode()
        result = self.check_view({key: files[key].replace(original, b"other-run")
                                  for key in ("plan.json", "log.jsonl")})
        self.assertTrue(result["p15_ok"])
        self.assertEqual(result["stdout"], clean["stdout"])
        self.assertEqual(result["wrong_row"], list(replay.STEPS))


if __name__ == "__main__":
    unittest.main(verbosity=2)
