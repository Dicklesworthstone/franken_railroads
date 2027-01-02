"""BD-0066 offline reader tests, plus real e2e when compiled tools are supplied."""

from copy import deepcopy
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import unittest


HERE = Path(__file__).resolve().parent
CHECK = runpy.run_path(str(HERE / "gen_roadbed_family.py"))
OPENING = HERE.parents[1] / "fixtures/net/linkage/roadbed.json"
SCRIPT = HERE.parent / "gen_roadbed_family.sh"
NetCapture = runpy.run_path(str(HERE / "net_capture.py"))["NetCapture"]
STEPS = ["projection_receipt", "narn_world_build", "three_roots",
         "tampered_graph", "movement_generator"]


class Reader(unittest.TestCase):
    """Schema examples for the reader only. No live projection or seal here."""

    def setUp(self):
        common = dict(synthetic=True, reality="synthetic", card=CHECK["CARD"],
                      pin=CHECK["PIN"], opening_digest="a" * 64)
        lineage = dict(projection=CHECK["RECEIPT"], segmentation="b" * 64)
        roots = dict(inherited="c" * 64, delivered="d" * 64, alignment="e" * 64)
        self.projection = dict(common, **lineage, **roots)
        self.world = dict(common, seed=42, claims=[], built=True,
                          use_case="InferenceKnownAnswers", junction="recorded",
                          world_digest="1" * 64, truth_digest="2" * 64,
                          movement_table="3" * 64, movement_algorithm="4" * 64,
                          lineage=dict(lineage, kind="RealAdjacency"),
                          roots=roots, physical_graph=roots["delivered"])
        self.replay = dict(self.world, traversals=2, mass_distance_kg_mm=5_441_939_962_773,
                           accumulator_digest=CHECK["ACCUMULATOR"])

    def test_merge_and_distinct_but_unrelated_alignment(self):
        baseline = CHECK["roots"](self.projection, self.world)
        self.assertTrue(baseline["bound"])
        self.assertEqual(baseline["distinct"], 3)
        for name, value in [("delivered", self.world["roots"]["inherited"]),
                            ("alignment", "0" * 64), ("inherited", "wrong")]:
            altered = deepcopy(self.world)
            altered["roots"][name] = value
            self.assertFalse(CHECK["roots"](self.projection, altered)["bound"], name)
        self.world["lineage"]["projection"] = "0" * 64
        self.assertFalse(CHECK["roots"](self.projection, self.world)["bound"])

    def test_wrong_world_solver_seed_or_exact_total(self):
        self.assertTrue(CHECK["compare"](self.world, self.replay)["bound"])
        for name, value in [("world_digest", "0" * 64), ("movement_table", "1" * 64),
                            ("movement_algorithm", "0" * 64), ("seed", 43), ("traversals", 1),
                            ("accumulator_digest", "5" * 64),
                            ("mass_distance_kg_mm", 5_441_939_962_772)]:
            altered = dict(self.replay, **{name: value})
            self.assertFalse(CHECK["compare"](self.world, altered)["bound"], name)

    def test_graph_changes_keep_every_other_packet_field(self):
        original = OPENING.read_bytes()
        packet = json.loads(original)
        for reverse in (False, True):
            changed = json.loads(CHECK["altered"](original, reverse))
            before, after = bytes(packet["graph"]), bytes(changed.pop("graph"))
            self.assertEqual(changed, {k: v for k, v in packet.items() if k != "graph"})
            self.assertEqual(len(before), len(after))
            at = before.index(bytes(packet["support"][1]["link"])) + 16
            if reverse:
                self.assertNotEqual(before[at:at + 16], before[at + 16:at + 32])
                self.assertEqual(after, before[:at] + before[at + 16:at + 32]
                                 + before[at:at + 16] + before[at + 32:])
            else:
                self.assertEqual(sum((x ^ y).bit_count() for x, y in zip(before, after)), 1)

    def test_wrong_refusal_or_issued_world_rejected(self):
        expected = dict(synthetic=True, reality="synthetic", card=CHECK["CARD"],
                        built=False, status="refused", claims=[], pin=CHECK["PIN"],
                        opening_digest="a" * 64,
                        refusal={"reason": "GraphIntegrity", "integrity_failure": True})
        self.assertTrue(CHECK["rejected"](1, expected))
        self.assertFalse(CHECK["rejected"](0, expected))
        for field in ("world_digest", "roots", "truth_digest", "movement_table", "movement_algorithm"):
            self.assertFalse(CHECK["rejected"](1, dict(expected, **{field: None})), field)
        expected["refusal"]["reason"] = "Coverage"
        self.assertFalse(CHECK["rejected"](1, expected))


PLANTS = {
    "accept_tampered_graph": ("tampered_graph", "mut-narn-skip-merkle"),
    "merge_roots": ("three_roots", "mut-narn-merge-roots"),
}


class Roadbed(NetCapture):
    script = "gen_roadbed_family"
    bead = "BD-0066"

    def check_capture(self, run, plant, first, rc):
        wanted, marker = PLANTS[plant] if plant else (None, None)
        self.assertEqual(first, wanted)
        observed = self.verified_steps(run, STEPS, plant, first, rc)
        for step, row in observed.items():
            self.assertEqual(row["tag"], "artifact_step")
            self.assertIsNone(row.get("world_digest"))
            self.assertIsNone(row.get("reality"))
            if row["verdict"] != "unexecuted":
                self.assertIs(CHECK["read"](run / f"{step}.json")["synthetic"], True)
        if marker:
            active = "narn_world_build" if plant == "merge_roots" else first
            data = (run / "steps" / active / "producer.diag").read_bytes()
            self.assertIn(f"MUTANT_ACTIVATED: {marker}".encode(), data)
        seal = CHECK["read"](run / "narn_world_build.json")
        if plant == "merge_roots":
            self.assertEqual(seal["roots"]["inherited"], seal["roots"]["delivered"])
            self.assertEqual(observed[first]["distinct"], 2)
        elif plant:
            self.assertEqual(observed[first]["reverse"]["exit"], 0)
            self.assertIs(observed[first]["reverse"]["world_written"], True)
            self.assertTrue(CHECK["digest"](CHECK["read"](run / "child-reverse.json")["world_digest"]))
        else:
            self.assertEqual(observed["three_roots"]["distinct"], 3)
            self.assertEqual(observed["movement_generator"]["accumulator_digest"],
                             CHECK["ACCUMULATOR"])
        return seal


if "FRR_ROADBED_VERIFY_DIR" in os.environ:
    class Compiled(Roadbed):
        def test_replay_and_plants(self):
            root = Path(os.environ["FRR_ROADBED_VERIFY_DIR"]).resolve()
            for plant in ["", *PLANTS]:
                first = PLANTS[plant][0] if plant else None
                run = root / (plant or "control")
                env = dict(os.environ, E2E_RUN_DIR=str(run), E2E_PLANT=plant)
                result = subprocess.run(["bash", SCRIPT], env=env, timeout=300, check=False)
                seal = self.check_capture(run, plant, first, result.returncode)
                if not plant:
                    self.wrong_identity(run, seal)

        def wrong_identity(self, run, seal):
            driver = os.environ["FRR_ROADBED_BIN"]
            for i, args in enumerate([
                    ["movement", "--world", "0" * 64],
                    ["movement", "--world", seal["world_digest"], "--seed", "43"],
                    ["projection", "--receipt", "0" * 64, "--opening", OPENING]]):
                report = run / f"wrong-{i}.json"
                child = subprocess.run([driver, *args, "--report", report], timeout=60, check=False)
                self.assertEqual(child.returncode, 1)
                self.assertFalse(report.exists())


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        _, _, folder, fault, step, status = sys.argv
        Roadbed().check_capture(Path(folder), fault, step or None, int(status))
    else:
        unittest.main(verbosity=2)
