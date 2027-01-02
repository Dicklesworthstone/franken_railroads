"""Run the real carrier journey when the two test executables are supplied."""

from pathlib import Path
import json
import os
import runpy
import subprocess
import sys
import unittest


HERE = Path(__file__).resolve().parent
CHECK = runpy.run_path(str(HERE / "net_carrier_build.py"))
SCRIPT = HERE.parent / "net_carrier_build.sh"
FAILURES = {
    "wrong_member": "manifest",
    "coverage_sum": "coverage",
    "drop_coherence": "coverage",
    "move_anchor": "coverage",
    "parity_bytes": "parity",
    "lane_widening": "ceiling",
    "warm_page": "warm",
    "independent_turn": "dated",
    "no_turn_evidence": "dated",
}


class Intervals(unittest.TestCase):
    def test_permuted_touching_intervals_preserve_the_published_measure(self):
        lengths = CHECK["source_lengths"]()
        parts = [(key, 1, length) for key, length in lengths.items()]
        parts.extend((key, 0, 1) for key in reversed(lengths))
        self.assertEqual(CHECK["partition"](lengths, parts), 25047936)

    def test_equal_sum_hides_an_overlap_and_a_gap(self):
        self.assertEqual(sum(b - a for a, b in [(0, 1), (0, 9)]), 10)
        with self.assertRaisesRegex(ValueError, "gap or overlap"):
            CHECK["partition"]({7: 10}, [(7, 0, 1), (7, 0, 9)])

    def test_missing_extra_and_out_of_range_sections(self):
        for parts in ([], [(7, 0, 9)], [(7, 0, 10), (8, 1, 2)], [(7, 0, 11)],
                      [(7, -1, 9)], [(7, False, 10)], [(7, 0, 0), (7, 0, 10)]):
            with self.subTest(parts=parts), self.assertRaises(ValueError):
                CHECK["partition"]({7: 10}, parts)


NetCapture = runpy.run_path(str(HERE / "net_capture.py"))["NetCapture"]


class CarrierCapture(NetCapture):
    script = "net_carrier_build"
    bead = "BD-0036"

    def check_capture(self, run, plant, first, rc):
        self.assertEqual(first, FAILURES[plant] if plant else None)
        pin = CHECK["pins"]()
        steps = [step["step"] for step in CHECK["plan"](pin)["steps"]]
        self.assertEqual(steps, ["manifest", "record", "coverage", "parity",
                                "ceiling", "warm", "dated"])
        observed = self.verified_steps(run, steps, plant, first, rc)
        if first:
            self.assert_plant(run, plant, observed, pin)
        else:
            self.assert_control(run, observed, pin)

    def assert_control(self, run, observed, pin):
        anchor = f"{pin['version']['seq']}:{pin['version']['root']}"
        for key in ("record", "parity", "ceiling", "warm", "dated"):
            row = observed[key]
            self.assertEqual(row["tag"], "cab_step")
            self.assertEqual(row["verb"], "net.project")
            self.assertEqual(row["exit_code"], 7 if key == "ceiling" else 0)
            self.assertEqual(row["reality"], "record")
            self.assertEqual(row["claim_type"], "Parity" if key == "parity" else None)
            self.assertIsNone(row["world_digest"])
            self.assertFalse(any(row["flags"].values()))
            wire = json.loads((run / "steps" / key / "envelope.json").read_bytes())
            self.assertEqual(wire["reality"], "no-claim")
            if key == "ceiling":
                self.assertEqual(row["refusal_code"], "RC-330")
                self.assertIsNone(row["artifact_digest"])
                for field in ("anchor_before", "anchor_after", "receipt_refs"):
                    self.assertIsNone(row.get(field))
                    self.assertNotIn(field, wire)
                continue
            self.assertIsNone(row["refusal_code"])
            self.assertEqual(row["anchor_before"], anchor)
            self.assertEqual(row["anchor_after"], anchor)
            self.assertEqual(row["receipt_refs"], [row["artifact_digest"]])
            self.assertEqual(row["artifact_digest"],
                             "blake3:" + wire["data"]["projection_receipt"]["digest"])
        self.assertEqual(observed["record"]["input_digest"], observed["manifest"]["digest"])
        self.assertEqual(observed["record"]["artifact_digest"], "blake3:" + pin["receipt"])
        self.assertEqual(observed["parity"]["output_digest"], "blake3:" + pin["parity_stdout"])
        self.assertEqual(observed["warm"]["output_digest"], "blake3:" + pin["record_stdout"])
        for field in ("argv_digest", "artifact_digest", "output_digest"):
            self.assertEqual(observed["warm"][field], observed["record"][field], field)
        self.assertEqual((run / "steps/record/envelope.json").read_bytes(),
                         (run / "steps/warm/envelope.json").read_bytes())

    def assert_plant(self, run, plant, observed, pin):
        step = FAILURES[plant]
        if step in ("manifest", "coverage"):
            error = json.loads((run / (step + ".json")).read_bytes())["error"]
            self.assertEqual(error, {
                "coverage_sum": "gap or overlap on 300024 at 1",
                "drop_coherence": "'coherence'",
                "move_anchor": "ledger moved",
                "wrong_member": "manifest members",
            }[plant])
            return
        row = observed[step]
        self.assertEqual(row["exit_code"], 0)
        self.assertIsNone(row["refusal_code"])
        wire = json.loads((run / "steps" / step / "envelope.json").read_bytes())
        data = wire["data"]
        self.assertIs(data["served"], True)
        if step == "parity":
            # The explicit default changes the response while the features stay fixed.
            self.assertEqual(row["claim_type"], "Parity")
            self.assertEqual(data["mode"], "narn-parity")
            self.assertEqual(data["release"], pin["members"]["NarnLines"]["snapshot"])
            self.assertEqual(data["feature_root"], pin["feature_root"])
            self.assertEqual((data["features"], data["feature_bytes"]), (18, 15193))
            self.assertNotEqual(row["output_digest"], "blake3:" + pin["parity_stdout"])
        elif step in ("warm", "ceiling"):
            self.assertEqual(row["artifact_digest"], "blake3:" + pin["receipt"])
            self.assertEqual(data["mode"], "record")
            if step == "warm":
                self.assertEqual(len(data["shards"]), 1)
                self.assertTrue(wire["page"]["next_cursor"])
                self.assertNotEqual(row["output_digest"], "blake3:" + pin["record_stdout"])
        else:
            charted = int(plant == "independent_turn")
            self.assertEqual(data["turns"], {
                "unverified_join": 0, "Traversable": charted,
                "Unresolved": 15 - charted, "Unavailable": 0,
            })
            self.assertIs(data["physical_only"], True)
            self.assertEqual(data["projection_receipt"]["coverage"]["routed_mm"], 0)


if "FRR_CARRIER_VERIFY_DIR" in os.environ:
    class CompiledRunner(CarrierCapture):
        def test_real_projector_and_detected_negatives(self):
            root = Path(os.environ["FRR_CARRIER_VERIFY_DIR"]).resolve()
            for plant, first in [("", None), *FAILURES.items()]:
                run = root / (plant or "control")
                env = dict(os.environ, E2E_RUN_DIR=str(run), E2E_PLANT=plant)
                result = subprocess.run(["bash", SCRIPT], env=env, check=False)
                self.assertEqual(result.returncode, 2 if first else 0, run)
                self.check_capture(run, plant, first, result.returncode)
                if not plant:
                    rows = json.loads((run / "validate_log.json").read_bytes())["records"]
                    for index, field in ((0, "digest"), (1, "output_digest")):
                        altered = list(rows)
                        altered[index] = dict(rows[index], **{field: rows[index][field] + "0"})
                        with self.subTest(field=field), self.assertRaises(AssertionError):
                            self.check_files(run, altered, rows[-1]["run_id"])


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        directory, fault, step, code = sys.argv[2:]
        CarrierCapture().check_capture(Path(directory), fault, step or None, int(code))
    else:
        unittest.main(verbosity=2)
