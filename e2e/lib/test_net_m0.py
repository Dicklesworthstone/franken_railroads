"""Reader controls for BD-0041. In-memory examples never supply PO evidence."""

import copy
import unittest

import net_m0 as battery


def section(case, rows):
    return f"---- {case} stdout ----\n" + "\n".join(rows) + "\n"


def traces(carrier):
    cases = battery.CARRIER if carrier else battery.REPLAY
    parts = []
    for name, width in cases.items():
        rows = []
        def keys(size, reverse):
            seq = list(map(str, range(size)))
            return ",".join(reversed(seq) if reverse else seq)
        if carrier:
            for mask in range(1 << width):
                for order in (0, 1):
                    rows.append(f"FRR_NET_CARRIER_V1 {mask} {order} {keys(width, order)} {'8' * 64}")
        else:
            for mask in range(4):
                old = keys(width[0], mask & 1)
                new = keys(width[1], mask & 2)
                rows.append(f"FRR_NET_REPLAY_V1 {mask} {old} {new} {'9' * 64}")
        parts.append(section(name, rows))
    return "".join(parts)


def reader_examples():
    # The structural checker is pure. The actual runner additionally opens
    # every transcript and compares the bytes of the reconstructed report.
    reports = []
    for i, step in enumerate(battery.STEPS):
        cases = sorted(battery.cases_for(i))
        controls = {name: {"case": case, "activation": 1, "failure": case,
                           "verdict": "Killed"}
                    for name, case in battery.FEATURES.items() if case in cases}
        controls.update({name: {"case": case, "expected": "reject", "observed": "reject",
                                "verdict": "Killed"}
                         for name, case in battery.INLINE.items() if case in cases})
        details = {}
        if i in (1, 2):
            details["orders"] = battery.ordered(traces(i == 1),
                                                battery.CARRIER if i == 1 else battery.REPLAY)
        reports.append({"step": step, "bead": f"BD-0041.{i + 1}", "revision": "unit input",
                        "fixtures": battery.fixture_hashes(i), "cases": cases, "passed": len(cases),
                        "observations": details, "mutants": controls, "killed": len(controls)})
    return reports


class Bundle(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reports = reader_examples()
        cls.bundle = {"bead": "BD-0041", "revision": "unit input", "count": 12,
                      "obligations": battery.join(cls.reports)}

    def test_po_bundle_complete(self):
        battery.validate(self.bundle, self.reports)
        self.assertEqual(set(self.bundle["obligations"]), {
            f"PO-NET-{po}" for po in [1, 2, 3, 4, 7, 12, 13, 14, 15, 16, 17, 18]})
        self.assertEqual([r["passed"] for r in self.reports], [9, 14, 17, 14, 28, 5])
        self.assertEqual([r["killed"] for r in self.reports], [2, 7, 5, 4, 8, 2])
        controls = [key for r in self.reports for key in r["mutants"]]
        self.assertCountEqual(controls, list(battery.FEATURES) + list(battery.INLINE))
        for i, report in enumerate(self.reports):
            for number in battery.POS[i]:
                po = self.bundle["obligations"][f"PO-NET-{number}"]
                self.assertEqual(po["report"], battery.digest(battery.encoded(report)))
                self.assertTrue(po["mutants"] and po["fixtures"])
        print("Checked all 12 M0 references, their six report digests, fixture hashes and controls")

    def test_po_bundle_both_orders(self):
        for index in (1, 2):
            for name in self.reports[index]["observations"]["orders"]:
                with self.subTest(case=name):
                    rows = copy.deepcopy(self.reports)
                    rows[index]["observations"]["orders"][name]["runs"].pop()
                    with self.assertRaisesRegex(ValueError, "incomplete input orders"):
                        battery.join(rows)
        for original, changed, cases in (
            ("1 2,1,0", "1 0,1,2", battery.CARRIER),
            ("1 2,1,0", "1 0,1,2", battery.REPLAY),
            ("2 0,1,2 1,0", "2 0,1,2 0,1", battery.REPLAY),
            ("9" * 64, "8" * 64, battery.REPLAY),
        ):
            text = traces(cases is battery.CARRIER)
            self.assertIn(original, text)
            with self.assertRaises(ValueError):
                battery.ordered(text.replace(original, changed, 1), cases)
        print("Every arc direction and both predecessor and successor permutations required")

    def test_po_bundle_missing_po_detected(self):
        bundle = copy.deepcopy(self.bundle)
        del bundle["obligations"]["PO-NET-13"]
        with self.assertRaisesRegex(ValueError, "PO-NET-13"):
            battery.validate(bundle, self.reports)
        print("Removing PO-NET-13 fails even with the original denominator")

    def test_survivor_stale_report_and_unrelated_failure_rejected(self):
        for change in ("survivor", "activation", "failure", "case", "input", "revision", "stale"):
            rows = copy.deepcopy(self.reports)
            row = rows[4]
            control = row["mutants"]["mut-rights-centroid-only"]
            if change == "survivor":
                control["verdict"] = "Survived"
            elif change == "activation":
                control["activation"] = 0
            elif change == "failure":
                control["failure"] = "another"
            elif change == "case":
                row["cases"].pop()
            elif change == "input":
                row["fixtures"].pop(next(iter(row["fixtures"])))
            elif change == "revision":
                row["revision"] = "different"
            else:
                row["observations"]["stale"] = True
            with self.subTest(change=change), self.assertRaises(ValueError):
                battery.validate(self.bundle, rows)


class Libtest(unittest.TestCase):
    def test_compile_error_and_unactivated_failure_never_kill(self):
        feature = "mut-replay-old-offsets"
        case = battery.FEATURES[feature]
        text = (f"test {case} ... FAILED\n\n"
                + section(case, [f"MUTANT_ACTIVATED: {feature} (unit control)"])
                + f"\nfailures:\n    {case}\n\n"
                + "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out;\n")
        self.assertEqual(1, battery.transcript(text, [case], 101, feature))
        for code, data in (
            (0, text), (101, "compile failure"), (101, text.replace(feature, "unrelated")),
            (101, text.replace("0 ignored", "1 ignored")),
            (101, text.replace("    " + case, "    something_else")),
            (101, text.replace("MUTANT_ACTIVATED:", "")),
            (101, text + text), (101, text.replace("FAILED", "ok")),
        ):
            with self.subTest(code=code, tail=data[-80:]), self.assertRaises(ValueError):
                battery.transcript(data, [case], code, feature)

    def test_case_must_run_exactly_once(self):
        case = "m0::flin5_real_instrument_pair"
        text = (f"test {case} ... ok\n" +
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out;\n")
        self.assertEqual(battery.transcript(text, [case], 0), 0)
        for data in [text.replace(" ... ok", " ... ignored"), text + text,
                     text.replace(case, "m0::flin5_instrument_exact"),
                     text.replace("1 passed", "0 passed")]:
            with self.assertRaises(ValueError):
                battery.transcript(data, [case], 0)

    def test_twin_transitions_belong_to_the_named_case(self):
        line = f"FRR_NET_TWIN_V1 2 {'a' * 64} 3 {'b' * 64}"
        text = section("case", [line])
        self.assertEqual(3, battery.twin(text, "case")["after"]["seq"])
        for data in [text.replace("3 ", "4 "), text.replace("case", "unrelated"),
                     text.replace("b" * 64, "a" * 64), text + text]:
            with self.assertRaises(ValueError):
                battery.twin(data, "case")

    def test_licence_requires_both_hosts_before_creating_a_bundle(self):
        from test_net_licence import observation
        import json
        fixture = observation()
        output = [f"test {name} ... ok" for name in fixture["cases"]]
        output.append(battery.licence.MARKER + json.dumps(fixture["report"]))
        files = {"net_licence": "\n".join(output)}
        revision = fixture["revision"]
        with self.assertRaisesRegex(ValueError, "other ISA"):
            battery.observations(0, files, None, revision)
        with self.assertRaisesRegex(ValueError, "aarch64"):
            battery.observations(0, files, fixture, revision)
        fixture["report"].update(arch="aarch64", os="macos")
        joined = battery.observations(0, files, fixture, revision)
        self.assertEqual(joined["hosts"], ["x86_64-linux", "aarch64-macos"])
        with self.assertRaisesRegex(ValueError, "revision"):
            battery.observations(0, files, fixture, "b" * 40)

    def test_manifest_drift_and_differing_linkage_receipts(self):
        manifest = "a" * 64
        changed = "b" * 64
        text = (section("manifest::stub_manifest_digest_bound", [
            f"PO-NET-17 synthetic manifest={manifest} addresses=28 checked mappings"])
                + section("parity::bnsf_2025_known_answer", [
                    f"PO-NET-16 parity_report=blake3:{changed} manifest={manifest} scope=UnadmittedExcerpt"]))
        rights = lambda raw: battery.observations(4, {"net_m0_rights": raw}, None, None)
        self.assertEqual(manifest, rights(text)["manifest"])
        with self.assertRaises(ValueError):
            rights(text.replace(manifest, changed, 1))
        text = (section("linkage::m0::receipt_has_denominators_all_kinds",
                        [f"BD-0041.6 Iowa unit receipt {manifest}"])
                + section("linkage::m0::crossing_yard_separate",
                          [f"BD-0041.6 IA projection={changed} sample"]))
        with self.assertRaisesRegex(ValueError, "Iowa projection changed"):
            battery.observations(5, {"project": text}, None, None)


if __name__ == "__main__":
    unittest.main()
