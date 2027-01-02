"""BD-0039 reader tests. E2E also compares the compiled Cab with both captures."""

import copy
import os
from pathlib import Path
import json
import runpy
import subprocess
import unittest


audit = runpy.run_path(str(Path(__file__).with_name("net_coverage_by_country.py")))
# Unadmitted fixture inputs from the two Cab steps at bed20264, Linux
# RCH build 30175886759394973. The Python-only web job has no Rust binary.
FIXTURE = Path(__file__).resolve().parents[2] / "fixtures/net/country_cases"


def report(step, selection):
    recorded = audit["envelope"](FIXTURE, step)
    if "FRR_BIN" not in os.environ:
        return recorded
    output = subprocess.check_output([
        os.environ["FRR_BIN"], "--robot", "net", "coverage", "--countries", selection
    ])
    actual = audit["decode"](json.loads(output))
    if actual != recorded:
        raise AssertionError(f"Cab coverage differs from {step} capture for {selection}")
    return actual


class CoverageChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.normal = report("capture", "US,CA,MX")
        cls.planted = report("mexico", "fixture:mx-omission")
        audit["countries"](cls.normal)
        audit["residuals"](cls.normal, cls.planted)

    def test_equal_country_totals_can_hide_missing_class(self):
        broken = copy.deepcopy(self.normal)
        del broken["rows"]["CA"]["by_net"]["Unconfirmed"]
        with self.assertRaisesRegex(ValueError, "CA classes"):
            audit["countries"](broken)

    def test_complete_coverage_is_not_parity_evidence(self):
        broken = copy.deepcopy(self.normal)
        broken["rows"]["US"]["narn_parity"] = "Pass"
        with self.assertRaisesRegex(ValueError, "unsupported release claim"):
            audit["countries"](broken)

    def test_unavailable_must_be_bound_to_the_same_source(self):
        broken = copy.deepcopy(self.planted)
        broken["residuals"][1]["intervals"][0]["revision"] = broken["nodes"]
        with self.assertRaisesRegex(ValueError, "respondent, state or interval"):
            audit["residuals"](self.normal, broken)

    def test_partial_selection_identifies_missing_country(self):
        broken = copy.deepcopy(self.normal)
        del broken["rows"]["CA"]
        broken["coverage_scope"] = None
        with self.assertRaisesRegex(ValueError, "missing country"):
            audit["countries"](broken)

    def test_raw_rows_mask_projection_gap(self):
        broken = copy.deepcopy(self.planted)
        broken["rows"]["MX"]["coverage"] = self.normal["rows"]["MX"]["coverage"]
        with self.assertRaisesRegex(ValueError, "raw rows masked the gap"):
            audit["residuals"](self.normal, broken)

    def test_silent_omission(self):
        broken = copy.deepcopy(self.planted)
        broken["rows"]["MX"]["disposition"] = {"kind": "Included"}
        with self.assertRaisesRegex(ValueError, "silent omission"):
            audit["residuals"](self.normal, broken)


    @unittest.skipUnless("FRR_BIN" in os.environ, "standalone Cab unavailable")
    def test_preview_subset_still_has_no_admission_or_joint_scope(self):
        wire = json.loads(subprocess.check_output([
            os.environ["FRR_BIN"], "--robot", "net", "coverage", "--countries", "US,MX"
        ]))
        data = audit["decode"](wire)
        self.assertEqual(set(data["rows"]), {"US", "MX"})
        self.assertIsNone(data["coverage_scope"])
        for field in ("receipt_refs", "anchor_before", "anchor_after"):
            self.assertNotIn(field, wire)


HERE = Path(__file__).resolve().parent
BOUND = runpy.run_path(str(HERE / "net_bound_coverage.py"))
NetCapture = runpy.run_path(str(HERE / "net_capture.py"))["NetCapture"]
FAULTS = {"missing_country": "countries", "silent_omission": "mexico", "raw_rows": "residuals"}
STEPS = ["capture", "countries", "us_union", "mexico", "residuals"]


class BoundCoverage(NetCapture):
    script = "net_coverage_by_country"
    bead = "BD-0039"
    verb = "net.coverage"

    def artifact(self, row):
        if row["step"] == "us_union":
            return "steps/capture/envelope.json", None
        return row["step"] + ".json", 2 if row["verdict"] == "fail" else 0

    def check_capture(self, run, plant, first, rc):
        self.assertEqual(first, FAULTS[plant] if plant else None)
        rows = self.verified_steps(run, STEPS, plant, first, rc)
        outputs = {}
        for name in ("capture", "mexico"):
            row = rows[name]
            if row["verdict"] == "unexecuted":
                continue
            self.assertEqual(row["exit_code"], 0)
            self.assertIsNone(row["refusal_code"])
            self.assertEqual(row["claim_type"], "Parity")
            wire = BOUND["capture"](run, name)
            for field in ("anchor_before", "anchor_after", "receipt_refs"):
                self.assertEqual(row[field], wire[field])
            outputs[name] = BOUND["decode"](wire)
        # Reader interventions may never alter the original envelopes.
        control = outputs["capture"]
        counted = BOUND["countries"](control)
        self.assertEqual(counted, {"countries": 3, "arcs": 18, "bins": 30, "source_mm": 25047936})
        self.assertEqual(control["rows"]["US"]["coverage"]["covered_mm"], 24522211)
        if first == "countries":
            self.assert_fault(run, first, plant, "missing country")
            return
        self.assertEqual(json.loads((run / "countries.json").read_bytes()), counted)
        if first == "mexico":
            self.assertEqual(rows["capture"]["output_digest"], rows["mexico"]["output_digest"])
            self.assertEqual(control, outputs["mexico"])
            return
        measured = BOUND["residuals"](control, outputs["mexico"])
        self.assertEqual(measured, {"groups": 3, "gaps": 1, "unavailable_mm": 439296})
        if first == "residuals":
            self.assert_fault(run, first, plant, "raw rows masked the gap")
            return
        self.assertEqual(json.loads((run / "residuals.json").read_bytes()), measured)
        self.assertNotEqual(rows["capture"]["artifact_digest"], rows["mexico"]["artifact_digest"])

    def assert_fault(self, run, name, plant, cause):
        self.assertEqual(json.loads((run / (name + ".json")).read_bytes()), {"error": cause})
        with self.assertRaisesRegex(ValueError, "^" + cause + "$"):
            BOUND["inspect"](run, name, plant)


if "FRR_COVERAGE_VERIFY_DIR" in os.environ:
    class CompiledCoverage(BoundCoverage):
        def test_real_receiver_and_plants(self):
            root = Path(os.environ["FRR_COVERAGE_VERIFY_DIR"]).resolve()
            for plant, first in [("", None), *FAULTS.items()]:
                run = root / (plant or "control")
                code = subprocess.call(
                    ["bash", HERE.parent / "net_coverage_by_country.sh"],
                    env=dict(os.environ, E2E_RUN_DIR=str(run), E2E_PLANT=plant),
                )
                self.check_capture(run, plant, first, code)
            self.check_identity(root / "control")

        def check_identity(self, run):
            wire = BOUND["capture"](run, "capture")
            for name, value, detail in (
                ("anchor_after", "later", "ledger or cut"),
                ("receipt_refs", wire["receipt_refs"][::-1], "receipt references"),
                ("artifact_digest", wire["receipt_refs"][0], "receipt references"),
            ):
                with self.subTest(field=name), self.assertRaisesRegex(ValueError, detail):
                    BOUND["decode"]({**wire, name: value})
            broken = copy.deepcopy(wire)
            bound = broken["data"]["manifest"]["members"]["NarnNodes"]
            bound["admission"] = BOUND["SOURCE"]["pins"]()["members"]["NarnNodes"]["admission"]
            with self.assertRaisesRegex(ValueError, "unbound NarnNodes"):
                BOUND["decode"](broken)


if __name__ == "__main__":
    import sys

    if sys.argv[1:2] == ["--check-capture"]:
        directory, fault, step, code = sys.argv[2:]
        BoundCoverage().check_capture(Path(directory), fault, step or None, int(code))
    else:
        unittest.main(verbosity=2)
