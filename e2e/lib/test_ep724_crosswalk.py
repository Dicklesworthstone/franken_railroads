"""Check EP 724 cell receipts independently of Cab's comparison code."""

import copy
from datetime import date, timedelta
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


sys.path.insert(0, str(Path(__file__).resolve().parent))
import ep724_crosswalk as ep
from source_capture import SourceCapture

class Parity(unittest.TestCase):
    def test_adjacent_reporter_starts_do_not_manufacture_a_fourth_week(self):
        rows = []
        for day in (3, 4, 10, 17):  # Saturday and Sunday of the first week.
            start = dict(year=2026, month=10, day=day)
            key = dict(period=dict(days=dict(start=start)), kind="weekly")
            reading = dict(explained=True, definition_known=True, key=key, value="zero")
            rows.append(dict(status="Equal", primary=reading, mirror=reading))
        counts = dict(zip(ep.NAMES, [4, 4, 4, 0, 0, 0], strict=True))
        out = dict(counts=counts, comparable_weeks=3, eligible_primary=4, withheld=0,
                   discontinuities=0, **{"class": "InsufficientOverlap"})
        self.assertEqual(ep.summary(rows, out, "shared")[0], "InsufficientOverlap")
        with self.assertRaisesRegex(ValueError, "wrong class"):
            ep.summary(rows, {**out, "comparable_weeks": 4, "class": "Pass"}, "inflated")
        with self.assertRaisesRegex(ValueError, "coverage counts"):
            ep.summary(rows, {**out, "withheld": 1}, "invented gap")

    def test_refusals_are_required_even_before_registration(self):
        frame = dict(code=298, contexts=["BD-0033"], family="Evidence", exit=3, status="active",
                     meaning="Comparison requires a frozen frame")
        backfill = dict(frame, code=299, meaning="Backfill requires an Equal cell")
        self.assertEqual(ep.registered_codes([backfill, frame]), ("RC-298", "RC-299"))
        missing = ep.registered_codes([dict(frame, contexts=["BD-0032"]), dict(backfill, status="retired")])
        self.assertEqual(missing, (None, None))
        for wrong in ([backfill], [frame, dict(backfill, exit=4)], [frame, frame],
                      [frame, dict(backfill, meaning="Other evidence")]):
            with self.assertRaises(ValueError):
                ep.registered_codes(wrong)
        steps = ep.plan(ep.PINS[""], *missing)["steps"]
        self.assertEqual(len(steps), 15)
        self.assertTrue(all(s["required"] for s in steps))
        self.assertEqual([s["step"] for s in steps if s.get("expected_exit") == 3],
                         [ep.BACKFILL, ep.FRAME])
        self.assertEqual(steps[3]["predicate"].count("data.counts."), 6)
        self.assertIn("data.counts.missing == 0", ep.plan(ep.PINS["missing_yard"], *missing)["steps"][3]["predicate"])
        print("Both refusal steps remain required and a plant cannot edit the expected counts")

    def test_missing_series_requires_four_specific_unrounded_cells(self):
        rows = []
        for i, raw in enumerate(("34.4", "33.700000000000003", "34.6", "37.700000000000003")):
            week = date(2026, 10, 17) + timedelta(weeks=i)
            start = dict(year=week.year, month=week.month, day=week.day)
            primary = dict(key=dict(period=dict(days=dict(start=start))), value={"value": raw})
            slot = dict(series=dict(reporter="BNSF", label="BARSTOW, CA", item=2))
            rows.append(dict(primary=primary, slot=slot, status="Missing", reason="Absent", mirror=None))
        ep.check_missing_yard(rows[::-1])
        for mismatch in (lambda r: r["slot"]["series"].update(label="DENVER, CO"),
                         lambda r: r.update(mirror=r["primary"]),
                         lambda r: r["primary"]["value"].update(value="33.7"),
                         lambda r: r["primary"]["key"]["period"]["days"]["start"].update(day=17)):
            changed = copy.deepcopy(rows)
            mismatch(changed[1])
            with self.assertRaises(ValueError):
                ep.check_missing_yard(changed)
        print("Replacing, rounding or duplicating any one of the missing Barstow keys fails")

    def test_decimal_exponent_zero_and_missing(self):
        number = ep.number
        self.assertEqual(number({"value": {"value": "+.73e2"}}), 73)
        self.assertNotEqual(number({"value": {"value": "73.0000000000000001"}}), 73)
        self.assertEqual(number({"value": "zero"}), 0)
        for raw in ("blank", {"missing": {"marker": "N/A"}}, {"value": "NaN"}):
            with self.assertRaises(ValueError):
                number({"value": raw})


if "FRR_EP724_VERIFY_DIR" in os.environ:
    class CompiledCab(unittest.TestCase):
        def test_reopen_all_eight_receipts_and_check_the_observations(self):
            run = Path(os.environ["FRR_EP724_VERIFY_DIR"]).resolve()
            run.mkdir(parents=True)
            ep.setup(run, "")
            inventory = ep.PINS[""]
            ep.manifest(run, "inventory", {run / "inventory.json": inventory})
            _, ids = json.loads((run / "inventory.json").read_bytes())

            def read(step, *args):
                line = subprocess.check_output(
                    [os.environ["FRR_BIN"], "--robot", "src", "compare", *args], cwd=run)
                self.assertEqual(line.count(b"\n"), 1)
                self.assertLess(len(line), 4 << 20)
                directory = run / "steps" / step
                directory.mkdir(parents=True)
                ep.save(directory / "envelope.json", line)
                data = ep.envelope(run, step)
                self.assertIs(data["served"], True)
                self.assertIs(data["admitted"], False)
                self.assertEqual(data["inventory"], inventory)
                return data

            frame = read("xwalk.freeze_frame", "--freeze-frame", "week0-bnsf-2026-11-18")
            query = ("--frame", frame["frame"], "--cut", frame["cut"])
            for src in ep.EXPECTED:
                data = read("xwalk." + src, *query, "--mirror", src, "--cells", "receipt")
                print("EP724", src, data["class"], data["counts"], data["parity_receipt"], flush=True)
            controls = read("mutations.seeded", *query, "--witness", "seeded")
            self.assertTrue(controls["synthetic"])
            self.assertEqual(set(controls["controls"]), set(ep.COPIES))
            for name, expected in ep.COPIES.items():
                c = controls["controls"][name]
                self.assertEqual((c["lost_equal"], c["witness"], c["reason"], c["independent"]),
                                 expected, name)
            real = read("cpkc.period_key", *query, "--witness", "cpkc")
            self.assertFalse(real["synthetic"])
            self.assertFalse(real["transition"]["windows"]["same_period"])
            ep.receipts(run, inventory)
            result = json.loads((run / "receipts.json").read_bytes())
            self.assertEqual(len(result["receipts"]), 8)
            self.assertEqual(result["keys_per_count"], 6)

            # Preserve the stated counts and decisions, altering a single
            # witness before the digest check can reject the altered bytes.
            src = "SRC-US-043"
            data = ep.envelope(run, "xwalk." + src)
            for what, why in [("value", "numerical disagreement"), ("bound", "tolerance"),
                              ("gap", "unmatched coverage")]:
                doc = json.loads(data["receipt"])
                row = next(r for r in doc[1]["rows"] if r["status"] == "Equal")
                if what == "value":
                    row["mirror"]["value"] = {"value": "-9999999"}
                elif what == "bound":
                    row["bound"]["num"] = 1
                else:
                    row["mirror"]["gap"] = row["mirror"]["key"]["period"]["days"]
                with self.assertRaisesRegex(ValueError, why):
                    ep.receipt(src, dict(data, receipt=json.dumps(doc)), frame, ids)


class Capture(SourceCapture):
    def check_run(self, run, plant, rc):
        self.assertIn(plant, ("", "missing_yard"))
        codes = ep.registered_codes()
        inventory = ep.PINS[plant]
        pending = () if codes[0] or plant else (ep.BACKFILL, ep.FRAME)
        captures = self.check_steps(run, "ep724_crosswalk", ep.plan(inventory, *codes), plant, rc,
                                    pending=pending, failed="xwalk." + ep.YARD if plant else None)
        ids = {r["source"]: r["snapshot"] for r in json.loads((ep.HERE / "snapshots.json").read_bytes())}
        files = {run / "inventory.json": inventory}
        if plant:
            ids[ep.YARD] = ep.PLANTED
            files[run / "missing_yard.csv"] = "786177b427db7b9f8665489d9b54c884b99c251cd03f56ded61ff40b8c38bc89"
        self.assertEqual((run / "inventory.json").read_bytes(), ep.wire(["frr.ep724.fixture-set/v1", ids]))
        frozen = captures["xwalk.freeze_frame"]["data"]
        self.assertEqual(frozen["fixture"], ep.SPEC + ("-missing-yard" if plant else ""))
        self.assertEqual(frozen["minimum"], 4)
        self.assertNotEqual(frozen["frame"], frozen["cut"])
        self.assertEqual(frozen["mirrors"], {s: ids[s] for s in ep.EXPECTED})
        for name, env in captures.items():
            data = env["data"]
            if name in (ep.BACKFILL, ep.FRAME):
                self.assertFalse({"reading", "cell", "receipt", "counts", "parity_receipt"} & data.keys())
                self.assertEqual(env["refusal"]["exit"], 3)
                continue
            self.assertIs(data["served"], True)
            self.assertIs(data["admitted"], False)
            self.assertIs(data["synthetic"], bool(plant) or name == "mutations.seeded")
            self.assertEqual(data["inventory"], inventory)
            self.assertEqual((data["cut"], data["frame"]), (frozen["cut"], frozen["frame"]))
        tmp = Path(tempfile.mkdtemp(prefix="ep724-verify-", dir=os.environ.get("BUILD_SSD")))
        entries = []
        for src in list(ep.EXPECTED)[:2 if plant else 8]:
            data = captures["xwalk." + src]["data"]
            raw = ep.receipt(src, data, frozen, ids)
            path = (tmp if plant else run) / f"parity_{src}.json"
            if plant:
                ep.save(path, raw)
            else:
                self.assertEqual(path.read_bytes(), raw)
            files[path] = data["parity_receipt"]
            entries.append(dict(source=src, path=path.name, digest=files[path], counts=data["counts"]))
        if plant:
            print("Four missing Barstow weeks detected despite higher agreement", entries[-1]["counts"])
        else:
            self.assertEqual(json.loads((run / "receipts.json").read_bytes()),
                             dict(receipts=entries, keys_per_count=6))
            controls = captures["mutations.seeded"]["data"]["controls"]
            self.assertEqual(set(controls), set(ep.COPIES))
            for name, expected in ep.COPIES.items():
                c = controls[name]
                self.assertEqual((c["lost_equal"], c["witness"], c["reason"], c["independent"]), expected)
            transition = captures["cpkc.period_key"]["data"]["transition"]
            self.assertEqual(transition["inputs"], list(ep.TRANSITION.values()))
            self.assertFalse(transition["windows"]["same_period"])
            print("Verified eight crosswalks, five controls and the CPKC period mismatch")
        ep.manifest(tmp, "reopened", files)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        _, _, folder, fault, status = sys.argv
        Capture().check_run(Path(folder).resolve(), fault, int(status))
    else:
        unittest.main()
