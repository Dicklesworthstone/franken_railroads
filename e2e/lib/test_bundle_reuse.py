"""Small, hand-counted controls for the BDX-0067 verifier. No runtime timings."""

import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_reuse as reuse
from freight_checks import Mismatch


def predict(**edits):
    # Six bytes for A leave exactly four for C. The intervening B needs
    # seven, and every later B must try again without displacing A or C.
    inputs = [("A", 6), ("B", 7), ("C", 4), ("A", 6)] * 4
    request = {"view": "grid", "mode": "validate", "visit": list(range(16)), "retained_bytes": 26}
    request.update(edits)
    return reuse.predict_work(request, inputs, 16)


def partial_control():
    events = []
    for i in range(16):
        if i in (0, 2):
            outcome, reason = "rebuild", "empty" if i == 0 else "changed_input"
        elif i in (1, 5, 9, 13):
            outcome, reason = "cold", "not_retained"
        else:
            outcome, reason = "hit", "exact_input"
        events.append({"ordinal": i, "outcome": outcome, "reason": reason})
    return {
        "budget": {"arms": 16, "masks_per_slice": 16, "retained_bytes": 26},
        "coverage": {"enrolled": 16, "completed": 16, "missing": 0, "slices": [16]},
        "work": {
            "events": events,
            "rebuilt": 6,
            "reused": 10,
            "compared": 10,
            "bypassed": 4,
            "evicted": 0,
            "retained_bytes": 26,
            "peak_bytes": 26,
            "first_difference": None,
        },
    }


class RetentionTests(unittest.TestCase):
    def test_exact_fit_after_refused_insertion(self):
        self.assertEqual(predict(), partial_control())
        work = predict(mode="reuse")["work"]
        self.assertEqual((work["reused"], work["compared"]), (10, 0))

    def test_one_byte_short_and_no_table(self):
        work = predict(retained_bytes=25)["work"]
        self.assertEqual((work["retained_bytes"], work["reused"], work["bypassed"]), (22, 7, 8))
        for limit, charged in [(0, 0), (15, 0), (16, 16), (19, 16)]:
            with self.subTest(limit=limit):
                work = predict(retained_bytes=limit)["work"]
                self.assertEqual((work["peak_bytes"], work["retained_bytes"]), (charged, charged))
                self.assertEqual((work["rebuilt"], work["reused"], work["bypassed"]), (16, 0, 16))

    def test_small_entry_fits_after_earlier_misses(self):
        for limit in (20, 21):
            with self.subTest(limit=limit):
                work = predict(retained_bytes=limit)["work"]
                self.assertEqual((work["peak_bytes"], work["retained_bytes"]), (20, 20))
                self.assertEqual((work["rebuilt"], work["reused"], work["bypassed"]), (13, 3, 12))
                self.assertEqual(work["events"][2], {"ordinal": 2, "outcome": "rebuild", "reason": "empty"})

    def test_memory_mutants_rejected_at_first_wrong_field(self):
        expected = predict()
        good = partial_control()
        reuse.verify_work(expected, good)
        for defect, field in (
            ("free_storage", "trace.work.retained_bytes"),
            ("false_eviction", "trace.work.evicted"),
            ("premature_bypass", "events[0].outcome"),
        ):
            with self.subTest(defect=defect, field=field):
                broken = deepcopy(good)
                self.assertEqual(reuse.damage_work(defect, broken["work"]), field)
                with self.assertRaises(Mismatch) as error:
                    reuse.verify_work(expected, broken)
                self.assertEqual(error.exception.record["field"], field)

    def test_byte_counts_and_types_are_exact(self):
        for key, wrong in (("peak_bytes", 25), ("retained_bytes", 27), ("evicted", False)):
            with self.subTest(key=key):
                broken = partial_control()
                broken["work"][key] = wrong
                with self.assertRaises(Mismatch) as error:
                    reuse.verify_work(predict(), broken)
                self.assertEqual(error.exception.record["field"], "trace.work." + key)

    def test_stop_before_visit_even_on_an_exact_hit(self):
        result = predict(max_arms=0)
        self.assertEqual(result["work"]["retained_bytes"], 16)
        self.assertEqual(result["work"]["events"], [])
        self.assertEqual(result["coverage"]["missing"], 16)
        for limit in ("masks_per_slice", "max_arms"):
            with self.subTest(limit=limit):
                result = predict(**{limit: 3})
                self.assertEqual(result["work"]["events"], partial_control()["work"]["events"][:3])
                self.assertEqual(result["coverage"]["missing"], 13)

    def test_policy_slices_use_encoding_and_lag(self):
        _, _, request = reuse.comparison_request("reverse-policies")
        request.update(masks_per_slice=1)
        result = reuse.predict_work(request, [("same", 9)] * 192, 192)
        self.assertEqual(result["coverage"]["slices"], [1] * 12)
        self.assertEqual(result["coverage"]["missing"], 180)
        self.assertEqual([x["ordinal"] for x in result["work"]["events"]], list(range(191, 179, -1)))
        self.assertEqual(result["work"]["reused"], 11)

    def test_host_layout_has_no_payload_or_published_result(self):
        base = {
            "schema": "frr.shortline-reuse/v1",
            "scope": "evaluator_only",
            "reality": "no-claim",
            "source_sha256": reuse.PIN,
            "incumbent_changed": False,
            "status": "unresolved",
            "reason": "work_budget",
            "view": "grid",
            "mode": "validate",
            "coverage": {"enrolled": 96, "completed": 0, "missing": 96, "slices": [0] * 6},
            "budget": {"arms": 0, "masks_per_slice": 16, "retained_bytes": reuse.MAX},
            "work": {
                "events": [],
                "rebuilt": 0,
                "reused": 0,
                "compared": 0,
                "bypassed": 0,
                "evicted": 0,
                "peak_bytes": 16128,
                "retained_bytes": 16128,
                "first_difference": None,
            },
        }
        self.assertEqual(reuse.empty_table("grid", base), 16128)
        for invalid in (0, 16127, True, 96 * reuse.MAX):
            with self.subTest(reserved=invalid):
                broken = deepcopy(base)
                broken["work"].update(retained_bytes=invalid, peak_bytes=invalid)
                with self.assertRaisesRegex(Mismatch, "layout.slot_bytes"):
                    reuse.empty_table("grid", broken)
        with self.assertRaisesRegex(Mismatch, "layout.no_publication"):
            reuse.empty_table("grid", {**base, "result": None})

    def test_roster_charges_only_protected_utf8_bytes(self):
        case = {
            "wait_ms": 1,
            "scenario_json": "🚂",
            "scenario_sha256": "é",
            "report": {},
            "attempts": [],
            "context_id": "outside the cache",
        }
        wanted = len('🚂{"scenario_sha256":"é","report":{},"attempts":[]}'.encode())
        self.assertEqual(reuse.projections("grid", {"one": case}), [((1, "🚂"), wanted)])

    def test_declared_denominators(self):
        steps = [case["step"] for case in reuse.plan("checked")["steps"]]
        self.assertEqual((len(steps), len(set(steps))), (35, 35))
        result = reuse.prefix_counts("coverage")
        self.assertEqual((result["native_children"], result["refusals"], result["activated"]), (29, 8, 11))
        self.assertEqual((result["invalid"], result["work_budget"]), (4, 4))

    def test_unknown_command_and_malformed_reply_are_not_protocol_refusals(self):
        # An older binary returns 2 for an unknown command. A real budget
        # stop can also precede a failed second request in the layout step.
        runs = [
            {"raw_exit": 2, "expected_exit": 0},
            {"raw_exit": 2, "expected_exit": 2, "refusal": "work_budget"},
            {"raw_exit": 2, "expected_exit": 2},
            {"raw_exit": 2, "expected_exit": 2, "refusal": "invalid"},
        ]
        self.assertEqual(
            reuse.child_counts([{"runs": runs}]),
            {"native_children": 4, "raw_exit_2": 4, "refusals": 2, "work_budget": 1, "invalid": 1},
        )


if __name__ == "__main__":
    unittest.main()
