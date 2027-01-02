"""Reader unit tests. With FRR_SA_VERIFY_DIR, run all five compiled trials."""
import copy
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tomllib
import unittest


audit = runpy.run_path(str(Path(__file__).with_name("net_sa_firewall.py")))
script = audit["REPO"] / "e2e/net_sa_firewall_wiring.sh"
topology = tomllib.loads(audit["TOPOLOGY"].read_text())
plan = json.loads(script.read_text().split("<<'JSON'\n", 1)[1].split("\nJSON\n", 1)[0])
steps = [s["step"] for s in plan["steps"]]
plants = {"accepted_edge": "planted", "root_changed": "unchanged",
          "taint_by_rows": "unused", "export_symbol": "surface"}


class Firewall(unittest.TestCase):
    def test_incomplete_workspace_is_not_a_clean_report(self):
        with self.assertRaisesRegex(ValueError, "missing or duplicate root"):
            audit["profiles"]({"closures": []}, topology)

    def test_non_open_profile_requires_a_real_link(self):
        # Reader input only. Not a captured build or test of the resolver.
        rows = {r["id"]: dict(root=r["id"], eligible=True, lane=r["lane"],
                             packages=["frr-net@fixture"]) for r in topology["root"]}
        result = {"closures": list(rows.values())}
        with self.assertRaisesRegex(ValueError, "ShareAlike link"):
            audit["profiles"](result, topology)
        for row in rows.values():
            if row["lane"] == "sharealike":
                row["packages"].append("frr-net-sa@fixture")
        self.assertEqual(audit["profiles"](result, topology), len(rows))
        rows[audit["OPEN"]]["packages"].append("frr-net-sa@fixture")
        with self.assertRaisesRegex(ValueError, "ShareAlike link"):
            audit["profiles"](result, topology)

    def test_missing_or_relabelled_receipt_is_rejected(self):
        # Typed reader negatives. The fixture is not a Cab execution.
        root = "blake3:" + "a" * 64
        receipt = {"share_alike": False, "publishable_open": True, "digest": "b" * 64,
                   "merkle_root": root}
        envelope = {"event": "frr.net.project/1", "reality": "no-claim", "read_scope": "record",
                    "artifact_digest": root,
                    "data_digest": "c" * 64, "data": {
                        "projection_receipt": receipt, "graph_digest": "d" * 64,
                        "fixture": audit["TAG"], "mode": "record", "level": "meso",
                        "served": True, "admitted": False, "links": 4}}
        self.assertEqual(audit["decode"](envelope, "fixture"), envelope["data"])
        for field, value in [("artifact_digest", "blake3:" + "f" * 64),
                             ("claim_type", "fact"), ("reality", "record"), ("read_scope", None),
                             ("data.admitted", True), ("data.fixture", "latest"),
                             ("data.projection_receipt.share_alike", 0)]:
            with self.subTest(field=field):
                item = copy.deepcopy(envelope)
                obj = item
                *path, key = field.split(".")
                for part in path:
                    obj = obj[part]
                obj[key] = value
                with self.assertRaises(ValueError):
                    audit["decode"](item, "fixture")

    def test_plan_covers_open_and_non_open_cab_steps(self):
        self.assertEqual(plan["bead"], "BD-0037")
        self.assertEqual(len(set(steps)), 8)
        self.assertEqual([s["step"] for s in plan["steps"] if s["kind"] == "cab_step"],
                         ["present", "absent", "bound"])
        self.assertTrue(all(s["required"] and s["predicate"] for s in plan["steps"]))


NetCapture = runpy.run_path(str(script.parent / "lib/net_capture.py"))["NetCapture"]


class FirewallCapture(NetCapture):
    script = "net_sa_firewall_wiring"
    bead = "BD-0037"

    def check_capture(self, run, plant, failed, rc, control):
        self.assertEqual(failed, plants[plant] if plant else None)
        rows = self.verified_steps(run, steps, plant, failed, rc)
        clean = audit["load"](run / "clean.json")
        report = audit["load"](run / "deps/report.json")
        self.assertEqual(audit["profiles"](report, topology), clean["roots"])
        self.assertEqual((report["violations"], report["ineligible"]), (0, 0))
        self.assertEqual(clean["evidence"], "presented" if plant else "captured")
        if plant:
            self.assertEqual(clean["binaries"], audit["load"](control / "clean.json")["binaries"])
        edge = audit["load"](run / "edge/report.json")
        child = audit["load"](run / "planted.json")
        self.assertEqual(len(edge["closures"]), 1)
        closure, = edge["closures"]
        self.assertEqual(closure["root"], audit["BOUND"])
        self.assertEqual(closure["lane"], "open")
        self.assertEqual(closure["evidence"], "presented")
        self.assertIs(closure["eligible"], True)
        self.assertTrue(any(p.startswith("frr-net-sa@") for p in closure["packages"]))
        self.assertEqual((edge["ineligible"], child["ineligible"]), (0, 0))
        if plant == "accepted_edge":
            self.assertEqual((edge["details"], child["violations"], child["exit"]), ([], 0, 0))
            self.assertIsNone(child["rule"])
            self.assertFalse(child["linked"])
            return
        hit, = edge["details"]
        self.assertEqual(hit["rule"], "ban/open-sharealike")
        self.assertEqual(hit["root"], audit["BOUND"])
        self.assertEqual(hit["edge"], child["edge"])
        self.assertEqual(hit["package"], hit["edge"]["to"])
        self.assertEqual((child["violations"], child["exit"]), (1, 3))
        self.assertIs(child["linked"], True)

        present, absent = (audit["receipt"](run, name) for name in ("present", "absent"))
        self.assertEqual(present, absent)
        self.assertTrue(audit["separated"](run))
        public = present["projection_receipt"]
        self.assertIs(public["publishable_open"], True)
        self.assertIs(public["share_alike"], False)
        for name in ("present", "absent", "bound"):
            row = rows[name]
            if row["verdict"] == "unexecuted":
                continue
            self.assertEqual(row["exit_code"], 0)
            self.assertIsNone(row["refusal_code"])
            self.assertIsNone(row["claim_type"])
            self.assertEqual(row["artifact_digest"], public["merkle_root"])
        comparison = audit["load"](run / "unchanged.json")
        self.assertEqual(comparison["present"], public)
        self.assertIs(comparison["separated"], True)
        self.assertIs(comparison["open"], True)
        if plant == "root_changed":
            expected = public.copy()
            root = public["merkle_root"]
            expected["merkle_root"] = root[:-1] + ("0" if root[-1] != "0" else "1")
            self.assertEqual(comparison["absent"], expected)
            self.assertIs(comparison["same"], False)
            return
        self.assertEqual(comparison["absent"], public)
        self.assertIs(comparison["same"], True)

        bound = audit["receipt"](run, "bound")
        self.assertEqual(bound["graph_digest"], present["graph_digest"])
        non_open = bound["projection_receipt"]
        self.assertNotEqual(non_open["digest"], public["digest"])
        self.assertIs(non_open["share_alike"], True)
        self.assertIs(non_open["publishable_open"], False)
        unused = audit["load"](run / "unused.json")
        if plant == "taint_by_rows":
            self.assertEqual(unused, dict(non_open, same_graph=True,
                                           share_alike=False, publishable_open=True))
            return
        self.assertEqual(unused, dict(non_open, same_graph=True))
        surface = audit["load"](run / "surface.json")
        self.assertEqual(surface["exit"], 0)
        self.assertTrue({"bind", "attach", "canonical", "project"} <= set(surface["symbols"]))
        if plant == "export_symbol":
            self.assertEqual(surface["symbols"][-1], "export")
            self.assertEqual(surface["forbidden"], ["export"])
        else:
            self.assertEqual(surface["forbidden"], [])


if "FRR_SA_VERIFY_DIR" in os.environ:
    class CompiledRunner(FirewallCapture):
        def test_licensed_projection_and_negatives(self):
            root = Path(os.environ["FRR_SA_VERIFY_DIR"]).resolve()
            for plant, failed in [("", None), *plants.items()]:
                run = root / (plant or "control")
                env = dict(os.environ, E2E_RUN_DIR=str(run))
                if plant:
                    env.update(E2E_PLANT=plant, FRR_SA_CONTROL_DIR=str(root / "control"))
                else:
                    env.pop("E2E_PLANT", None)
                    env.pop("FRR_SA_CONTROL_DIR", None)
                result = subprocess.run(["bash", script], env=env, check=False)
                self.assertEqual(result.returncode, 2 if plant else 0, run)
                self.check_capture(run, plant, failed, result.returncode, root / "control")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        directory, plant, step, code = sys.argv[2:]
        control = Path(os.environ["FRR_SA_CONTROL_DIR"]) if plant else None
        FirewallCapture().check_capture(Path(directory), plant, step or None, int(code), control)
    else:
        unittest.main(verbosity=2)
