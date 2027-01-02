"""R-1 receipt controls and an opt-in check of Cab's public workbook."""
import copy
import json
import os
import subprocess
from fractions import Fraction
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import r1_720_755 as r1
from source_capture import SourceCapture


def value(n, scale):
    q = Fraction(n, scale)
    return dict(exact=dict(num=q.numerator, den=q.denominator), rounded=n, scale=scale)


def fixture():
    """Start with the independent known answers. No Cab or sandbox evidence here."""
    rows = list(r1.pins())
    receipt = (r1.PRIVATE / r1.OBJECT).read_text()
    shapes = {}
    for i, (step, snapshot, table) in enumerate(rows):
        shapes[step] = dict(admitted=False, synthetic=False, quarantined_test_only=i < 2,
                            interpretation=dict(snapshot=snapshot, canonical=table))
    ids = [r[1] for r in rows]
    values = [value(111987446, 100), value(1119892875, 1000)]
    labels = ["720AD", "755L104"]
    measures = [dict(million_gtm=v, operand=k) for v, k in zip(values, labels)]
    operands = [dict(**m, snapshot=s, table=t) for m, (_, s, t) in zip(measures, rows[2:])]
    c = dict(operands=operands, disposition="ScopeDiscrepancy", witness=None,
             residual_display="-0.0016%", residual_percent=dict(num=-14732, den=8959143))
    shapes[r1.PROPER] = dict(comparison=c, snapshot_digest=r1.OPEN_SET, snapshot_set=[ids[2]],
                             source="SRC-US-032", respondent="BNSF", year=2025, served=True,
                             admitted=False, target_percent=None, synthetic=False, planted=False)
    shapes[r1.REFUSAL] = dict(snapshot_set=[ids[2]])
    items = []
    for label, inputs, digest, fields in zip(
            ["r1-720", "r1-755", "r1.known_answers"], [[ids[0]], [ids[1]], ids[:2]],
            [rows[0][2], rows[1][2], r1.ANSWERS], [*measures, dict(receipt=receipt)]):
        detail = dict(source="SRC-US-094", synthetic=False, quarantined_test_only=True, **fields)
        items.append(dict(name=label, snapshots=inputs, expected=digest, digest=digest,
                          equal=True, detail=detail))
    shapes[r1.split.R1] = dict(snapshot_set=sorted(ids[:2]), snapshot_digest=r1.PRIVATE_SET,
                               offline=True, admitted=False, artifacts=items)
    captures = {k: dict(data=v, reality="no-claim") for k, v in shapes.items()}
    captures[r1.REFUSAL]["refusal"] = dict(code="operand", exit=3)
    return captures


if "FRR_R1_VERIFY_BIN" in os.environ:
    class Cab(unittest.TestCase):
        def test_both_interpretations_and_ungraded_workbook(self):
            def call(verb, *args):
                result = subprocess.check_output(
                    [os.environ["FRR_R1_VERIFY_BIN"], "--robot", "src", verb, *args])
                self.assertEqual(result.count(b"\n"), 1)
                reply = json.loads(result)
                self.assertEqual(reply["event"], f"frr.src.{verb}/1")
                self.assertEqual(reply["reality"], "no-claim")
                self.assertIsNone(reply.get("refusal"))
                self.assertIsNone(reply.get("claim_type"))
                self.assertIs(reply["data"]["admitted"], False)
                self.assertIs(reply["data"]["synthetic"], False)
                return reply["data"]

            keys = []
            for step, snapshot, table in r1.pins():
                if not step.endswith(".stb"):
                    continue
                data = call("interpret", "--snapshot", snapshot, "--parser",
                            "r1-" + step.split(".")[1])
                result = data["interpretation"]
                self.assertEqual((result["snapshot"], result["canonical"]), (snapshot, table))
                keys.append((result["snapshot"], result["canonical"]))
            self.assertEqual(len(keys), 2)
            data = call("compare", "--operands", "720AD,755L104")
            measured = r1.verify_workbook(data, keys)
            print("BNSF", keys, measured["residual_percent"], measured["disposition"])


class R1(unittest.TestCase):
    def test_plan(self):
        spec = r1.plan("operand")
        self.assertEqual(spec["bead"], "BD-0290.3")
        steps = spec["steps"]
        self.assertEqual(len(steps), 8)
        self.assertEqual([s["step"] for s in steps[:-1]], list(fixture()))
        for s in steps[:-1]:
            self.assertEqual((s["kind"], s["fixture_id"]), ("cab_step", "snapshot"))
        self.assertEqual(steps[5]["expected_exit"], 3)
        self.assertEqual(steps[5]["expected_refusal"], "operand")
        self.assertEqual(steps[7]["kind"], "artifact_step")
        self.assertIn('receipt.disposition == "ScopeDiscrepancy"', steps[-1]["predicate"])
        print("Seven snapshot-bound Cab steps then the known answers artifact")

    def test_required_shortcut_cannot_disappear_or_use_an_unrelated_code(self):
        rule = dict(code=299, contexts=["BD-0290.3"], status="active", exit=3, family="Evidence")
        self.assertEqual(r1.registered_code([rule]), "RC-299")
        self.assertIsNone(r1.registered_code([dict(rule, contexts=["BD-0032.1"]),
                                             dict(rule, status="retired")]))
        for wrong in ([rule, dict(rule, code=298)], [dict(rule, family="Integrity")],
                      [dict(rule, exit=8)]):
            with self.assertRaises(ValueError):
                r1.registered_code(wrong)
        pending = r1.plan(None)["steps"][5]
        self.assertTrue(pending["required"])
        self.assertEqual(pending["expected_exit"], 3)
        self.assertIsNone(pending.get("expected_refusal"))
        self.assertIn("refusal.exit == 3", pending["predicate"])
        bare = fixture()
        del bare[r1.REFUSAL]
        self.assertEqual(r1.verify_observations(bare)["known_answers_digest"], r1.ANSWERS)
        with self.assertRaisesRegex(ValueError, "unregistered"):
            r1.verify(bare, None)
        print("A missing code keeps both the shortcut and the receipt unmet")

    def test_mutations(self):
        examples = fixture()
        receipt = r1.verify(examples, "operand")["receipt"]
        self.assertEqual(receipt, json.loads((r1.PRIVATE / r1.OBJECT).read_bytes()))
        for path, wrong in [
            ((r1.PROPER, "data", "source"), "SRC-US-094"),
            ((r1.PROPER, "data", "year"), 2024),
            ((r1.PROPER, "data", "served"), False),
            ((next(iter(examples)), "data", "quarantined_test_only"), False),
            ((r1.PROPER, "data", "comparison", "operands", 0, "million_gtm", "exact", "num"), 1),
            ((r1.PROPER, "data", "comparison", "residual_percent", "num"), -14731),
            ((r1.PROPER, "data", "comparison", "disposition"), "Pass"),
            ((r1.PROPER, "data", "comparison", "witness"), "invented"),
            ((r1.REFUSAL, "refusal", "code"), "unrelated"),
            ((r1.REFUSAL, "refusal", "exit"), 0),
            ((r1.REFUSAL, "reality"), "real"),
            ((r1.REFUSAL, "data", "snapshot_set"), [r1.PRIVATE_SET]),
            ((r1.split.R1, "data", "artifacts", 0, "expected"), r1.ANSWERS),
            ((r1.split.R1, "data", "artifacts", 2, "detail", "receipt"), json.dumps(receipt)),
            ((r1.split.R1, "data", "snapshot_set"), [r1.OPEN_SET]),
            ((r1.split.R1, "data", "offline"), False),
        ]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                data = copy.deepcopy(examples)
                row = data
                for key in path[:-1]:
                    row = row[key]
                row[path[-1]] = wrong
                r1.verify(data, "operand")
        print("Rejected altered provenance, rounding, population, refusal, scope and receipt bytes")


class Capture(SourceCapture):
    def check_run(self, run, plant, rc):
        self.assertIn(plant, ("", "shortcut_operand_registered"))
        code = r1.registered_code()
        spec = r1.plan(code)
        absent = [] if code or plant else [r1.REFUSAL, "artifact.known_answers"]
        captures = self.check_steps(run, "r1_720_755", spec, plant, rc, pending=absent,
                                    failed=r1.REFUSAL if plant else None)
        if plant:
            self.check_shortcut(run, captures)
        else:
            self.assertFalse(os.path.lexists(run / "r1_operands.toml"))
            measured = r1.verify_observations(captures)
            if code:
                self.assertEqual(r1.split.read(run / r1.OBJECT), r1.verify(captures, code))
            print("Isolated BNSF answers and public STB workbook agree",
                  measured["known_answers_digest"], measured["comparison"], flush=True)

    def check_shortcut(self, run, captures):
        regular = r1.split.REPO / "registries/r1_operands.toml"
        self.assertEqual((run / "r1_operands.toml").read_bytes(),
                         regular.read_bytes() + r1.CONTROL.encode())
        keys, original = r1.verify_sources(captures)
        data = r1.observation(captures[r1.REFUSAL])
        for name in ("planted", "synthetic", "served"):
            self.assertIs(data[name], True)
        self.assertEqual(data["snapshot_set"], [keys[2][0]])
        self.assertEqual(data["snapshot_digest"], r1.OPEN_SET)
        self.assertIsNone(data["target_percent"])
        comparison = data["comparison"]
        self.assertIsNone(comparison["witness"])
        self.assertEqual(comparison["disposition"], "ScopeDiscrepancy")
        left, right = comparison["operands"]
        self.assertEqual(right, original["operands"][1])
        self.assertEqual((left["snapshot"], left["table"]), keys[2])
        self.assertEqual(left["operand"], "720TOTAL")
        for key, expected in value(146506278, 100).items():
            self.assertEqual(left["million_gtm"][key], expected)
        a, b = Fraction(146506278, 100), Fraction(1119892875, 1000)
        percent = comparison["residual_percent"]
        self.assertEqual(Fraction(percent["num"], percent["den"]), (a - b) * 100 / b)
        self.assertEqual(comparison["residual_display"], "30.8217%")
        print("Only the scratch registry served 720TOTAL. Step 6 caught its 30.8217% residual.")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        _, _, folder, fault, status = sys.argv
        Capture().check_run(Path(folder), fault, int(status))
    else:
        unittest.main(verbosity=2)
