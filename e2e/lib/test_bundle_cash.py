"""BDX-0065. Arithmetic and event controls for the independent journal checker."""

import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_cash as cash
import execute_bundles as day
from order_oracle import Divergence


def contract(name, order):
    terms = cash.request(name)["terms"]
    return next(c["rate"] for c in terms["contracts"] if c["source"]["order"] == order)


DELIVERY = {
    "unloaded_kg": 90_000,
    "setout": {"t": 18_000_000},
    "placed": {"t": 18_000_001},
    "completed": {"t": 20_000_000},
}


class PricingTests(unittest.TestCase):
    def test_extend_before_half_even_rounding(self):
        rate = contract("indexed-tonnage", 103)
        for current, base, cents in [(7, 8, 8312), (5, 8, 5938), (3, 2, 14250)]:
            with self.subTest(current=current, base=base):
                rate["escalator"].update(current=current, base=base)
                bill = cash.invoice_values(rate, DELIVERY)
                self.assertEqual(bill["total_cents"], cents)
                self.assertEqual(
                    bill["lines"],
                    [
                        {
                            "code": "linehaul",
                            "basis": {"kind": "tons", "tons": 100},
                            "amount_cents": cents,
                        }
                    ],
                )
        rate["linehaul"]["weight_kg"] = 89_999
        with self.assertRaisesRegex(Divergence, "billed load"):
            cash.invoice_values(rate, DELIVERY)

    def test_large_integer_stays_exact(self):
        # A float would erase the odd cent before division by two.
        rate = {
            "linehaul": {"basis": "per_car", "cents": 2**54 + 3},
            "escalator": {"current": 1, "base": 2, "excludes_fuel": True},
        }
        self.assertEqual(cash.invoice_values(rate, None)["total_cents"], 2**53 + 2)
        rate["escalator"]["base"] = 0
        self.assertEqual(
            cash.invoice_values(rate, None)["gaps"], [{"code": "linehaul", "reason": "invalid_escalator"}]
        )

    def test_gap_keeps_independently_supported_lines(self):
        for order, kind, reason, known in (
            (100, "switching", "duplicate_service", [12000]),
            (101, "demurrage", "missing_prior_notice", [15500]),
            (102, "linehaul", "missing_linehaul", []),
        ):
            with self.subTest(order=order):
                bill = cash.invoice_values(contract("incomplete-tariff", order), DELIVERY)
                self.assertIsNone(bill["total_cents"])
                self.assertEqual([line["amount_cents"] for line in bill["lines"]], known)
                self.assertEqual(bill["gaps"], [{"code": kind, "reason": reason}])
        self.assertEqual(cash.invoice_values(contract("free", 101), DELIVERY)["total_cents"], 0)

    def test_setout_does_not_prove_storage_or_a_second_switch(self):
        rate = contract("unearned-storage", 100)
        rate["accessorials"].reverse()
        bill = cash.invoice_values(rate, DELIVERY)
        self.assertEqual([line["amount_cents"] for line in bill["lines"]], [12000, 100])
        self.assertEqual(bill["gaps"], [{"code": "storage", "reason": "missing_handling_units"}])
        self.assertIsNone(bill["total_cents"])
        rate["accessorials"][1]["units"] = 2
        with self.assertRaisesRegex(Divergence, "one switch"):
            cash.invoice_values(rate, DELIVERY)
        rate["accessorials"][1]["units"] = 1
        with self.assertRaisesRegex(Divergence, "switch before placement"):
            cash.invoice_values(rate, {**DELIVERY, "setout": DELIVERY["placed"]})

    def test_fuel_window_rounds_before_counting_steps(self):
        # The existing contract_escalator example in frr-econ prices 200
        # miles after the weekly mean rounds from 3249.5 to 3250 mills.
        rate = {
            "linehaul": {"basis": "per_car", "cents": 110000},
            "escalator": {"current": 1032, "base": 1000, "excludes_fuel": True},
            "fuel": {
                "applicability": "regulated",
                "weekly_mills": [3249, 3250, 3249, 3250],
                "strike_mills": 3000,
                "step_mills": 50,
                "basis": {"kind": "per_mile", "miles": 200, "cents_per_step": 1},
            },
        }
        bill = cash.invoice_values(rate, DELIVERY)
        self.assertEqual(bill["total_cents"], 114520)
        self.assertEqual(bill["lines"][1]["basis"], {"kind": "fuel", "index_mills": 3250, "steps": 5})
        for change, reason in (
            ({"applicability": "unresolved"}, "unresolved_applicability"),
            ({"weekly_mills": []}, "missing_index_window"),
            ({"step_mills": 0}, "invalid_step"),
            ({"basis": {"kind": "per_unit", "units": 7, "cents_per_step": 3}}, "missing_movement_basis"),
            ({"basis": {"kind": "pct_of_linehaul", "basis_points_per_step": 2}}, "ep661_percentage"),
        ):
            with self.subTest(reason=reason):
                altered = deepcopy(rate)
                altered["fuel"].update(change)
                bill = cash.invoice_values(altered, DELIVERY)
                self.assertIsNone(bill["total_cents"])
                self.assertEqual(bill["gaps"], [{"code": "fuel", "reason": reason}])
        rate["escalator"]["excludes_fuel"] = False
        self.assertEqual(cash.invoice_values(rate, DELIVERY)["gaps"][0]["reason"], "ep661_double_dip")

    def test_percentage_uses_adjusted_linehaul_or_its_gap(self):
        rate = contract("indexed-tonnage", 103)
        rate["fuel"] = {
            "applicability": "exempt",
            "weekly_mills": [3200],
            "strike_mills": 3000,
            "step_mills": 100,
            "basis": {"kind": "pct_of_linehaul", "basis_points_per_step": 250},
        }
        self.assertEqual(cash.invoice_values(rate, DELIVERY)["total_cents"], 8312 + 416)
        rate["linehaul"] = None
        bill = cash.invoice_values(rate, DELIVERY)
        self.assertEqual(
            bill["gaps"], [{"code": k, "reason": "missing_linehaul"} for k in ("linehaul", "fuel")]
        )
        self.assertIsNone(bill["total_cents"])

    def test_limits_apply_to_each_line_and_the_bill(self):
        rate = contract("tonnage", 100)
        rate["linehaul"]["cents"] = 2**64 - 101
        self.assertEqual(cash.invoice_values(rate, DELIVERY)["total_cents"], 2**64 - 1)
        rate["linehaul"]["cents"] += 1
        bill = cash.invoice_values(rate, DELIVERY)
        self.assertEqual(bill["gaps"], [{"code": "switching", "reason": "overflow"}])
        self.assertIsNone(bill["total_cents"])
        rate = contract("tonnage", 103)
        rate["linehaul"]["cents"] = 2**63
        self.assertEqual(
            cash.invoice_values(rate, DELIVERY)["gaps"], [{"code": "linehaul", "reason": "overflow"}]
        )

    def test_detention_requires_prior_notice_and_charges_started_days(self):
        rate = contract("cell-0-0", 101)
        rule = rate["demurrage"]
        rule["free_hours"] = 1
        start = DELIVERY["placed"]["t"]
        for elapsed, cents in [(3_600_000, 0), (3_600_001, 35), (90_000_000, 35), (90_000_001, 105)]:
            at = {**DELIVERY, "completed": {"t": start + elapsed}}
            self.assertEqual(cash.invoice_values(rate, at)["total_cents"], 15500 + cents)
        for key, value, reason in (
            ("notice_ms", start, "missing_prior_notice"),
            ("serving_class", None, "missing_serving_class"),
            ("serving_class", "class_i", "class_i_invoice_required"),
        ):
            changed = {**rate, "demurrage": {**rule, key: value}}
            self.assertEqual(cash.invoice_values(changed, DELIVERY)["gaps"][0]["reason"], reason)


class RefusalTests(unittest.TestCase):
    def test_missing_account_cannot_prove_the_wrong_customer_was_detected(self):
        reason = cash.BAD["wrong-account"]
        diagnostic = "bundle-cash: customer map or currency differs for order 101\n"
        self.assertEqual(
            day.check_refusal("wrong-account", "bundle-cash", reason, 2, b"", diagnostic),
            {"refused": reason},
        )
        for code, data, message in [
            (2, b"", "bundle-cash: incomplete customer map\n"),
            (2, b"", diagnostic.replace("101", "102")),
            (2, b"", diagnostic.replace("bundle-cash", "execute-bundles")),
            (2, b"", diagnostic + "unrelated failure\n"),
            (2, b"{}", diagnostic),
            (0, b"", diagnostic),
        ]:
            with self.subTest(code=code, data=data, message=message), self.assertRaises(Divergence):
                day.check_refusal("wrong-account", "bundle-cash", reason, code, data, message)

    def test_unscheduled_staging_and_empty_bookings_are_distinct(self):
        for case, message in [
            ("idle-stage", "denial has no scheduled preposition"),
            ("idle-late", "denial has no booked target"),
            ("idle-return", "denial has no booked target"),
        ]:
            reason = day.NEGATIVES[case]
            diagnostic = f"execute-bundles: {message}\n"
            with self.subTest(case=case):
                day.check_refusal(case, "execute-bundles", reason, 2, b"", diagnostic)
                other = "idle-stage" if case != "idle-stage" else "idle-return"
                with self.assertRaises(Divergence):
                    day.check_refusal(other, "execute-bundles", day.NEGATIVES[other], 2, b"", diagnostic)


class SettlementTests(unittest.TestCase):
    def test_correction_and_reapplication_move_no_cash(self):
        first = 38_000_000
        leg, party = "invoice/101/901", "customer/82"
        rows = {
            leg: (
                {"leg": leg, "party": party, "family": "freight", "at_ms": first - 1, "cents": 110},
                [101],
            )
        }
        events = [
            {"kind": "cash_moved", "party": party, "at_ms": first, "cents": 55, "transfer": "T"},
            {"kind": "cash_applied", "leg": leg, "at_ms": first, "id": "A", "cents": 55, "transfer": "T"},
            {"kind": "correction", "leg": leg, "at_ms": first + 1, "id": "C", "cents": 1, "reverses": "A"},
            {
                "kind": "cash_applied",
                "leg": leg,
                "at_ms": first + 2,
                "id": "B",
                "cents": 1,
                "transfer": "T",
            },
        ]
        flows = [{"leg": leg, "event": e} for e in events]
        for step, remaining, pending in [(0, 55, 0), (1, 56, 1), (2, 55, 0)]:
            prefix = [f for f in flows if f["event"]["at_ms"] <= first + step]
            cash.check_applications(prefix, first, first + step)
            folded = cash.fold(rows, prefix, 1000, first + step)[0]
            self.assertEqual(folded["closing_cash"], 1055)
            self.assertEqual(folded["total"]["receivables"], remaining)
            self.assertEqual(folded["total"]["unapplied"], pending)
            self.assertEqual(folded["customers"]["82"], folded["orders"]["101"])
            self.assertEqual(folded["customers"]["83"], cash.bucket())
        for defect in ("late", "missing", "wrong-leg", "boolean", "float"):
            with self.subTest(defect=defect):
                broken = deepcopy(flows)
                if defect == "late":
                    broken[3]["event"]["at_ms"] += 1
                elif defect == "missing":
                    broken = broken[:2]
                elif defect == "wrong-leg":
                    broken[3]["leg"] = "invoice/102/902"
                else:
                    broken[2]["event"]["cents"] = True if defect == "boolean" else 1.0
                with self.assertRaisesRegex(Divergence, "cash"):
                    cash.check_applications(broken, first, first + 3)

    def test_shared_fee_keeps_remainder_and_zero_accounts(self):
        row = {"leg": "fee", "party": "supplier", "family": "fee", "at_ms": 12, "cents": -7}
        folded = cash.fold({"fee": (row, [100, 102])}, [], 1000, 12)[0]
        self.assertEqual(folded["closing_cash"], 1000)
        self.assertEqual(folded["total"]["payables"], 7)
        self.assertEqual(folded["unallocated"]["payables"], 1)
        self.assertEqual(folded["customers"]["81"]["payables"], 6)
        self.assertEqual(folded["customers"]["82"], cash.bucket())
        self.assertEqual(folded["customers"]["83"], cash.bucket())


if __name__ == "__main__":
    unittest.main()
