"""BD-0067. Check the observed driver reports, log, markers and step ordering."""

import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
NetCapture = runpy.run_path(str(HERE / "net_capture.py"))["NetCapture"]
STEPS = ["twin_pair", "twin_bytes", "graph_substitution", "renamed_real_graph", "missed_junction"]
PLANTS = {
    "accept_substitution": ("graph_substitution", "mut-narn-skip-merkle"),
    "admit_renamed": ("renamed_real_graph", "mut-narn-allow-renamed"),
    "omit_alignment": ("missed_junction", "mut-narn-drop-alignment"),
}
RECEIPT = "1cca994693fbc00307700f3b11e633d89cf101fa97717da5625a6bc331f5d308"


class Isolation(NetCapture):
    script = "gen_isolation_roadbed"
    bead = "BD-0067"

    def check_capture(self, run, plant, first, rc):
        wanted, marker = PLANTS[plant] if plant else (None, None)
        self.assertEqual(first, wanted)
        observed = self.verified_steps(run, STEPS, plant, first, rc)
        reports = {}
        for name, row in observed.items():
            self.assertEqual(row["tag"], "artifact_step")
            for field in ("verb", "reality", "world_digest", "claim_type", "flags"):
                self.assertIsNone(row.get(field))
            path = run / f"{name}.json"
            if row["verdict"] == "unexecuted":
                self.assertFalse(path.exists(), name)
                continue
            report = json.loads(path.read_bytes())
            self.assertIs(report["synthetic"], True)
            self.assertEqual(report["world"], "gen:roadbed-iowa/v1")
            self.assertEqual(report["family"], "NarnInference")
            self.assertEqual(report["reality"], "no-claim")
            self.assertEqual(report["trial"], row["trial"])
            reports[name] = report["trial"]
            diag = (run / "steps" / name / "producer.diag").read_bytes()
            if name == first:
                self.assertIn(f"MUTANT_ACTIVATED: {marker} ".encode(), diag)
            else:
                self.assertNotIn(b"MUTANT_ACTIVATED:", diag)
        pair = reports["twin_pair"]
        self.assertEqual(pair["receipt"], RECEIPT)
        self.assertEqual((pair["projections"], pair["hidden_differences"]), (2, 1))
        self.assertEqual(len(set(pair["worlds"])), 2)
        self.assertEqual(pair["worlds"], reports["twin_bytes"]["worlds"])
        for digest in [*pair["worlds"], pair["namespace"], pair["observations"], pair["movements"]]:
            self.assertRegex(digest, "^[0-9a-f]{64}$")
        comparison = reports["twin_bytes"]["comparison"]
        self.assertEqual(comparison["receipts"][0], comparison["receipts"][1])
        self.assertEqual(comparison["differences"], [])
        self.assertEqual((comparison["frames"], comparison["disclosure_ms"]), (8, 23_000))
        for field in ("diverged_at_disclosure", "bytes_equal", "receipts_equal"):
            self.assertIs(comparison[field], True)

        change = reports["graph_substitution"]
        self.assertEqual(change["versions"], [1, 2])
        self.assertEqual(len(set(change["snapshots"])), 3)
        self.assertEqual(change["changed_endpoints"], 1)
        self.assertEqual(change["roots"], [change["expected"], change["presented"]])
        self.assertNotEqual(change["expected"], change["presented"])
        self.assertEqual(len(set(change["receipts"])), 2)
        for field in ("fixture_attestations", "same_inputs", "receipt_mismatch"):
            self.assertIs(change[field], True)
        self.assertIs(change["refused"], plant != "accept_substitution")
        if plant == "accept_substitution":
            self.assertIsNone(change["failure"])
            return
        self.assertEqual(change["failure"], "GraphIntegrity")

        draft = reports["renamed_real_graph"]
        self.assertEqual(draft["requested_use"], "BlindedPolicyQualification")
        self.assertEqual(draft["original_links"], 6)
        self.assertEqual(len(set(draft["drafts"])), 4)
        self.assertNotEqual(draft["physical"], draft["delivered"])
        rejected = plant != "admit_renamed"
        self.assertIs(draft["refused_by_fingerprint"], rejected)
        self.assertEqual(draft["refused"], [rejected] * 4)
        if not rejected:
            self.assertIsNone(draft["refusal"])
            return

        left, right = reports["missed_junction"]
        self.assertEqual((left["changed"], right["changed"]), (0, 1))
        for field in ("inherited", "truth", "namespace", "receipt", "physical"):
            self.assertEqual(left[field], right[field], field)
        for field in ("world", "alignment", "delivered"):
            self.assertNotEqual(left[field], right[field], field)
        self.assertEqual(left["receipt"], RECEIPT)
        self.assertEqual(left["namespace"], pair["namespace"])
        self.assertEqual(left["physical"], left["delivered"])
        self.assertEqual(left["physical"], draft["physical"])
        self.assertEqual(right["delivered"], draft["delivered"])
        self.assertEqual(left["delivered"], pair["observations"])
        if not plant:
            self.assertEqual(left["world"], pair["worlds"][0])
        for trial in [left, right]:
            self.assertNotEqual(trial["with_alignment"], trial["without_alignment"])
            required = "without_alignment" if plant == "omit_alignment" else "with_alignment"
            self.assertEqual(trial["world"], trial[required])


if "FRR_RD_ISOLATION_VERIFY_DIR" in os.environ:
    class Compiled(Isolation):
        def test_real_driver_and_plants(self):
            root = Path(os.environ["FRR_RD_ISOLATION_VERIFY_DIR"]).resolve()
            for plant in ["", *PLANTS]:
                first = PLANTS[plant][0] if plant else None
                run = root / (plant or "control")
                env = dict(os.environ, E2E_RUN_DIR=str(run), E2E_PLANT=plant)
                result = subprocess.run(["bash", HERE.parent / (self.script + ".sh")],
                                        env=env, timeout=300, check=False)
                self.check_capture(run, plant, first, result.returncode)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        _, _, folder, fault, step, status = sys.argv
        Isolation().check_capture(Path(folder), fault, step or None, int(status))
    else:
        if "FRR_RD_ISOLATION_VERIFY_DIR" not in os.environ:
            raise SystemExit("set FRR_RD_ISOLATION_VERIFY_DIR for a fresh compiled run")
        unittest.main(verbosity=2)
