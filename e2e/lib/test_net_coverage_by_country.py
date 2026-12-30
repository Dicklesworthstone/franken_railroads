"""Exercise the BD-0039 reader against real Cab output, then mutate one field."""

import copy
import os
from pathlib import Path
import json
import runpy
import subprocess
import unittest


audit = runpy.run_path(str(Path(__file__).with_name("net_coverage_by_country.py")))


def report(selection):
    output = subprocess.check_output([
        os.environ["FRR_BIN"], "--robot", "net", "coverage", "--countries", selection
    ])
    return json.loads(output)["data"]


class CoverageChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.normal = report("US,CA,MX")
        cls.planted = report("fixture:mx-omission")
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

    def test_silent_omission(self):
        broken = copy.deepcopy(self.planted)
        broken["rows"]["MX"]["disposition"] = {"kind": "Included"}
        with self.assertRaisesRegex(ValueError, "silent omission"):
            audit["residuals"](self.normal, broken)


if __name__ == "__main__":
    unittest.main(verbosity=2)
