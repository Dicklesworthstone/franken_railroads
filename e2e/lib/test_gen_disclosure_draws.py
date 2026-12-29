"""Unit tests of the BD-0083 collector only. No fixture here is run evidence."""
from hashlib import sha256
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_disclosure_draws as runner

D = "1" * 64
E = "2" * 64
DWELL = "ep724_16_2_3"


def disclosure(name):
    report = {k: D for k in ("decoder", "table", "batch", "card", "admission", "trace_digest")}
    report.update(rows=[{"fixture": True}], manifest=dict(world=D, purpose="Discovery", unverified=["fixture"]))
    reports = [report]
    predicate = {"fixture": True}
    if name == DWELL:
        reports = [dict(report, rows=[dict(terminal=None, hours_x1000=h)]) for h in (16667, 15000)]
    if name == "traces_cover_operator_inputs":
        reports = [report] * 13
        predicate = {"traces": [dict(schema=str(i), table=D, card=D, trace=D) for i in range(13)]}
    return dict(case=name, po="PO-GEN-3", digest=D, denominator=len(reports),
                receipt=dict(seed=E, mutants=list(runner.DISCLOSURES[name]), reports=reports, predicate=predicate))


def disclosure_log(rows):
    return (b"".join(b"BD00831 " + runner.canonical(r) for r in rows) +
            b"test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished\n")


class ReceiptTests(unittest.TestCase):
    def setUp(self):
        self.rows = {k: disclosure(k) for k in runner.DISCLOSURES}

    def check_log(self, log, code=0):
        return runner.evaluate("disclosures", log, code)[1]

    def test_executable_is_unique_across_cargo_layouts(self):
        def executable(filename):
            file = Mock(spec=Path)
            file.name = filename
            file.is_file.return_value = True
            file.resolve.return_value = file
            file.samefile.side_effect = lambda other: file is other
            return file

        draws = executable("draws-123abc")
        other = executable("draws-bcd456")
        layouts = {"deps/draws-*": [executable("draws-123abc.d")],
                   "build/frr-gen/*/out/draws-*": [draws]}
        with (patch.dict(runner.os.environ, {}, clear=True),
              patch.object(runner.os, "access", return_value=True),
              patch.object(Path, "glob", lambda _, key: layouts[key])):
            self.assertIs(runner.binary("draws"), draws)
            layouts["deps/draws-*"].append(draws)
            self.assertIs(runner.binary("draws"), draws)
            layouts["deps/draws-*"].append(other)
            self.assertRaisesRegex(ValueError, "FRR_GEN_DRAWS_BIN", runner.binary, "draws")
            layouts["deps/draws-*"] = []
            layouts["build/frr-gen/*/out/draws-*"] = []
            self.assertRaisesRegex(ValueError, "FRR_GEN_DRAWS_BIN", runner.binary, "draws")

    def test_summary_cannot_mask_an_omission_survivor_or_bad_row(self):
        clean = disclosure_log(self.rows.values())
        self.assertEqual(self.check_log(clean), [])
        self.assertTrue(self.check_log(clean, 101))
        self.assertTrue(self.check_log(clean.replace(b"21 passed", b"20 passed")))
        self.assertTrue(self.check_log(clean.replace(b"0 filtered", b"1 filtered")))
        for extra in (b"BD00831 {\n", b"BD00831 {}\n", b"BD00831 null\n",
                      b"BD00831 " + runner.canonical(self.rows[DWELL])):
            with self.subTest(extra=extra[:30]):
                self.assertTrue(self.check_log(clean + extra))
        for change in ({"digest": "0" * 64}, {"denominator": 0}, {"po": "PO-GEN-4"},
                       {"survivors": ["average_of_means"]}):
            with self.subTest(change=change):
                self.rows[DWELL] = dict(disclosure(DWELL), **change)
                self.assertTrue(self.check_log(disclosure_log(self.rows.values())))
        self.rows.pop(DWELL)
        self.assertTrue(self.check_log(disclosure_log(self.rows.values())))

    def test_controls_and_custody_are_required_even_with_a_successful_summary(self):
        for change in (dict(survivors=["average_of_means"]), dict(mutants=[]), dict(seed=None)):
            self.rows[DWELL] = disclosure(DWELL)
            self.rows[DWELL]["receipt"].update(change)
            self.assertTrue(self.check_log(disclosure_log(self.rows.values())))
        self.rows[DWELL] = disclosure(DWELL)
        self.rows[DWELL]["receipt"]["reports"][0]["rows"][0]["hours_x1000"] = 15000
        self.assertTrue(self.check_log(disclosure_log(self.rows.values())))
        self.rows[DWELL] = disclosure(DWELL)
        traces = self.rows["traces_cover_operator_inputs"]["receipt"]["predicate"]["traces"]
        traces[-1]["table"] = E
        self.assertTrue(self.check_log(disclosure_log(self.rows.values())))
        traces[-1] = traces[0]
        self.assertTrue(self.check_log(disclosure_log(self.rows.values())))

    def test_plant_is_exactly_the_failed_weighted_mean(self):
        self.rows.pop(DWELL)
        log = (b"MUTANT_ACTIVATED: average_of_means (system 15000 thousandths of an hour)\n"
               b"system dwell must weight eligible visits\n  left: 15000\n right: 16667\n"
               b"test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished\n")
        self.assertTrue(runner.average_plant(log, 101, self.rows.values()))
        for label in (b"MUTANT_ACTIVATED", b"left: 15000", b"right: 16667", b"20 passed"):
            self.assertFalse(runner.average_plant(log.replace(label, b""), 101, self.rows.values()))
        self.assertFalse(runner.average_plant(log, 0, self.rows.values()))
        self.rows.pop("span_split_toy_filing")
        self.assertFalse(runner.average_plant(log, 101, self.rows.values()))

    def test_hosted_plant_must_match_the_binary_and_the_replayed_failure(self):
        self.rows.pop(DWELL)
        rows = sorted(self.rows.values(), key=lambda r: r["case"])
        payload = runner.canonical(rows)
        log = disclosure_log(rows).split(b"test result:")[0] + (
            b"test service::ep724_16_2_3 ... FAILED\n"
            b"MUTANT_ACTIVATED: average_of_means (system 15000 thousandths of an hour)\n"
            b"system dwell must weight eligible visits\n  left: 15000\n right: 16667\n"
            b"test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished\n")
        report = dict(binary_exit=101, cases=20, average_plant=True, binary_sha256=E,
                      errors=self.check_log(log, 101), case_file="disclosures-cases.json",
                      log_sha256=sha256(log).hexdigest(), case_sha256=sha256(payload).hexdigest(),
                      receipts={k: D for k in self.rows})

        def step(name, verdict, code):
            return dict(tag="artifact_step", object=name + ".json", step=name, verdict=verdict, child_exit=code)

        raw = runner.canonical(dict(report, reality="no-claim", claim_type="disclosure"))
        failed = dict(step("disclosures", "fail", 0), **report, digest="sha256:" + sha256(raw).hexdigest())
        summary = dict(tag="summary", bead="BD-0083", denominator=3, passed=0, failed=1, skipped=0,
                       faults=0, unexecuted=2, first_failing="disclosures")
        check = dict(exit_code=2, plan_bead="BD-0083", plan_self_test=False, plan_plant="average_of_means",
                     verdict=dict(verdict="Valid", met=False), records=[
                         failed, step("draws", "unexecuted", None), step("bundle", "unexecuted", None), summary])
        files = {"disclosures.log": log, "disclosures.json": raw, "disclosures-cases.json": payload,
                 "validate_log.json": runner.canonical(check)}
        with patch.object(Path, "read_bytes", lambda path: files[path.name]):
            runner.verify_average(Path("."), E)
            self.assertRaises(ValueError, runner.verify_average, Path("."), D)
            self.assertRaises(ValueError, runner.checked_rows, "disclosures")
            for name in ("disclosures.log", "disclosures.json", "disclosures-cases.json"):
                with patch.dict(files, {name: files[name] + b" "}):
                    self.assertRaises(ValueError, runner.verify_average, Path("."), E)
            for obj, mismatch in ((check, dict(plan_self_test=True)), (summary, dict(faults=1)),
                                  (failed, dict(average_plant=False)), (failed, dict(binary_exit=0)),
                                  (failed, dict(child_exit=101)), (check["records"][1], dict(verdict="pass"))):
                with patch.dict(obj, mismatch), patch.dict(files, {"validate_log.json": runner.canonical(check)}):
                    self.assertRaises(ValueError, runner.verify_average, Path("."), E)

    def test_bundle_replays_the_log_and_checks_the_payload_and_index(self):
        log = disclosure_log(self.rows.values())
        rows = sorted(self.rows.values(), key=lambda r: r["case"])
        data = runner.canonical(rows)
        report = dict(case_file="disclosures-cases.json", binary_exit=0, binary_sha256=E, cases=len(rows),
                      receipts={k: D for k in self.rows}, log_sha256=sha256(log).hexdigest(), errors=[],
                      case_sha256=sha256(data).hexdigest(), reality="no-claim", claim_type="disclosure",
                      average_plant=False)
        files = {"disclosures.json": runner.canonical(report), "disclosures.log": log,
                 "disclosures-cases.json": data}
        with patch.object(Path, "read_bytes", lambda path: files[path.name]):
            self.assertEqual(runner.checked_rows("disclosures"), (report["case_sha256"], rows))
            for key in ("disclosures.log", "disclosures-cases.json"):
                with patch.dict(files, {key: files[key] + b" "}):
                    self.assertRaises(ValueError, runner.checked_rows, "disclosures")
            with patch.dict(files, {"disclosures.log": None}):
                files.pop("disclosures.log")
                self.assertRaises(KeyError, runner.checked_rows, "disclosures")
            report["receipts"][DWELL] = E
            files["disclosures.json"] = runner.canonical(report)
            self.assertRaises(ValueError, runner.checked_rows, "disclosures")

    def test_missing_po_seed_or_fixture(self):
        # Bundle membership only. The full row decoder is tested separately.
        draws = [dict(case=name, po=po, receipt=dict(seed=42), denominator=1, digest=E)
                 for name, po in runner.CASES["draws"].items()]
        inputs = {"disclosures": (D, list(self.rows.values())), "draws": (E, draws)}
        groups = runner.bundle_groups(inputs)
        self.assertEqual([len(groups[f"PO-GEN-{i}"]["cases"]) for i in range(3, 7)], [21, 2, 3, 9])
        for po in groups:
            partial = {k: (d, [r for r in rows if r["po"] != po]) for k, (d, rows) in inputs.items()}
            self.assertRaises(ValueError, runner.bundle_groups, partial)
        self.assertRaises(ValueError, runner.bundle_groups, dict(inputs, draws=("", draws)))
        self.assertRaises(ValueError, runner.bundle_groups, dict(inputs, draws=(D, draws + draws[:1])))
        for row in draws:
            if row["po"] == "PO-GEN-5":
                row["receipt"] = {}
        self.assertRaises(ValueError, runner.bundle_groups, inputs)

    def test_paired_support_family_count_and_ledger_anchors(self):
        def check(name, n, body, changed):
            row = dict(case=name, po=runner.CASES["draws"][name], denominator=n, receipt=body)
            runner.draws(row)
            for mutation in changed:
                with self.subTest(case=name, mutation=mutation):
                    self.assertRaises(ValueError, runner.draws, dict(row, receipt=dict(body, **mutation)))

        corr = dict(paired=36, before=D, after=D, pearson=dict(numerator="123", denominator="123"))
        check("slot_recycle_stable", 36, dict(seed=42, world=D, customers=12, extra=[1], slot_reused=True,
                                            correlation=corr),
              [dict(correlation=dict(corr, after=E)), dict(correlation=dict(corr, paired=35))])
        alias = [[s, 1] for s in ("refit", "rename", "repeat", "reseed")]
        check("reseeded_renamed_family_refused", 2, dict(seed=42, world=D, refused_eligible=alias),
              [dict(refused_eligible=alias[1:]), dict(refused_eligible=alias[1:] + [["refit", 2]])])
        check("alpha_spending_formula", 1000, dict(before=D, after=E, requests=1000, spent=[50, 1001],
                                                  seed_byte=47, rotation_byte=23),
              [dict(before=""), dict(after=D), dict(spent=[1, 20]), dict(requests=999)])


if __name__ == "__main__":
    unittest.main()
