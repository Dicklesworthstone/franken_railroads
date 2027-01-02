"""Negative controls for the BD-0041.1 reader. No fixture here is ISA evidence."""

from copy import deepcopy
import hashlib
import json
import unittest

import net_licence as gate


REVISION = "a" * 40


def hashes(label):
    return {
        key: hashlib.sha256(((label if key in gate.AFFECTED else "") + key).encode()).hexdigest()
        for key in gate.ROOTS
    }


def observation():
    report = {
        "arch": "x86_64", "os": "linux", "det": "D0", "recipe": "incident-main-tracks/1",
        "seed": 42, "changed_seed": 43, "changed": hashes("second"),
        "present": {"open": hashes("first"), "copied": hashes("switch"), "selected": hashes("first")},
        "absent": hashes("first"),
        "perturbed": [
            {"seed": seed, "roots": {"open": hashes("first"), "copied": hashes("signal"),
                                      "selected": hashes("second")}}
            for seed in range(1, 21)
        ],
    }
    return {"revision": REVISION, "cases": sorted(gate.CASES), "report": report}


class LicenceReader(unittest.TestCase):
    def setUp(self):
        self.result = observation()
        self.report = self.result["report"]

    def test_only_complete_libtest_output(self):
        lines = [f"test {name} ... ok" for name in self.result["cases"]]
        lines.append(gate.MARKER + json.dumps(self.report))
        self.assertEqual(gate.decode("\n".join(lines))["report"], self.report)
        for bad in (lines[1:], lines[:-1], lines + [lines[2]], lines + [lines[-1]],
                    [lines[0].replace("ok", "FAILED")] + lines[1:]):
            with self.assertRaises(ValueError):
                gate.decode("\n".join(bad))
        with self.assertRaises(ValueError):
            gate.decode("\n".join(lines[:-1] + [gate.MARKER + '{"seed":42,"seed":43}']))

    def test_every_artifact_is_required_even_if_both_hosts_omit_it(self):
        self.assertEqual(gate.phase("baseline", self.result)["artifacts"], 16)
        self.assertEqual(gate.phase("absent", self.result)["equal"], 16)
        for key in gate.ROOTS:
            with self.subTest(key=key):
                damaged = deepcopy(self.result)
                del damaged["report"]["absent"][key]
                del damaged["report"]["present"]["open"][key]
                with self.assertRaises(ValueError):
                    gate.phase("absent", damaged)
        self.report["absent"]["narn_receipt"] = "b" * 64
        with self.assertRaisesRegex(ValueError, "narn_receipt"):
            gate.phase("absent", self.result)

    def test_last_perturbation_and_uniqueness(self):
        self.assertEqual(gate.phase("perturbed", self.result)["equal"], 320)
        last = self.report["perturbed"][-1]
        last["seed"] = 19
        with self.assertRaises(ValueError):
            gate.phase("perturbed", self.result)
        last["seed"] = 20
        last["roots"]["open"]["macro"] = "a" * 64
        with self.assertRaisesRegex(ValueError, "seed 20 changed macro"):
            gate.phase("perturbed", self.result)

    def test_no_kill_without_changes_in_both_arms(self):
        for name in ("copied", "selected"):
            self.assertEqual(gate.phase("mutations", self.result)[name], "Killed")
            broken = deepcopy(self.result)
            broken["report"]["perturbed"][0]["roots"][name] = self.report["present"][name]
            with self.assertRaises(ValueError):
                gate.phase("mutations", broken)
        self.report["perturbed"][1]["roots"]["selected"] = hashes("third")
        with self.assertRaises(ValueError):
            gate.phase("mutations", self.result)
        self.report["changed"] = self.report["absent"]
        with self.assertRaises(ValueError):
            gate.phase("baseline", self.result)

    def test_wrong_host_revision_or_consistent_but_different_build(self):
        peer = deepcopy(self.result)
        with self.assertRaises(ValueError):
            gate.compare(self.result, peer, REVISION)
        peer["report"].update(arch="aarch64", os="macos")
        gate.compare(self.result, peer, REVISION)
        with self.assertRaises(ValueError):
            gate.compare(self.result, peer, "b" * 40)
        # Change the same carrier root everywhere. Each local suite still passes.
        other = json.loads(json.dumps(peer).replace(hashes("")["carrier"], "c" * 64))
        with self.assertRaisesRegex(ValueError, "D0 disagreement"):
            gate.compare(self.result, other, REVISION)
        peer["report"]["det"] = "D1"
        with self.assertRaises(ValueError):
            gate.compare(self.result, peer, REVISION)
