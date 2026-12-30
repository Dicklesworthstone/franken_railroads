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


if __name__ == "__main__":
    unittest.main(verbosity=2)
