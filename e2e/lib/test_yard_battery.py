"""BD-0101 parser controls. These small inputs are not simulation evidence."""
from copy import deepcopy
import math
import re
import tomllib
import unittest

import yard_battery as yard


class Producers(unittest.TestCase):
    def test_plan_covers_real_tests_and_registered_kills(self):
        plan = yard.plan()
        self.assertEqual(len(plan["steps"]), 10)
        self.assertTrue(all(step["required"] for step in plan["steps"]))
        self.assertEqual([s["step"] for s in plan["steps"]][4:6],
                         ["queue-references", "ta4-endpoint-filter"])
        actual = []
        root = yard.ROOT / "xtask/tests"
        for path in [root / "yard_battery.rs", *(root / "yard_battery").glob("*.rs")]:
            prefix = path.stem + "::" if path.parent != root else ""
            actual.extend(prefix + name for name in re.findall(
                r"#\[test\]\s*fn (\w+)\(", path.read_text()))
        self.assertCountEqual(actual, [t for tests in yard.GROUPS.values() for t in tests])
        rows = tomllib.loads((yard.ROOT / "crates/frr-harness/mutations/registry.toml").read_text())
        self.assertEqual({r["id"]: r["kills"] for r in rows["mutant"] if r["bead"] == yard.BEAD},
                         dict(yard.MUTATIONS.values()))

    def test_zero_duplicate_ignored_and_unrelated_are_not_passes(self):
        log = "test a ... ok\ntest b ... FAILED\ntest result: FAILED. 1 passed; 1 failed; 0 ignored;"
        self.assertEqual(yard.check_run(log, ["a", "b"]), (["a"], ["b"]))
        for changed in ("", log.replace("test a", "test b"), log.replace("ok", "ignored"),
                        log.replace("test b", "test c"), log.replace("1 passed", "2 passed")):
            with self.assertRaises(ValueError):
                yard.check_run(changed, ["a", "b"])

    def test_kill_needs_the_exact_failure_set_and_green_baseline(self):
        target = dict(package="xtask", test="yard_subcuts", reason=None)
        for step, (mid, kills) in yard.MUTATIONS.items():
            report = dict(schema="frr-mutation-report/1", commit="revision", host={},
                          baselines=[dict(target, ok=True, exit_code=0)],
                          mutants=[dict(target, id=mid, bead=yard.BEAD, verdict="Killed",
                                        kills=kills, failed=kills, activation=1, exit_code=101)])
            self.assertEqual(yard.mutation(report, step, "revision")["mutation"]["id"], mid)
            with self.assertRaises(ValueError):
                yard.mutation(report, step, "other")
            for invalid in [dict(activation=0), dict(exit_code=0), dict(failed=kills[:-1]),
                            dict(failed=kills + ["other"]), dict(test="other"), dict(verdict="Survived")]:
                bad = deepcopy(report)
                bad["mutants"][0].update(invalid)
                with self.assertRaises(ValueError):
                    yard.mutation(bad, step, "revision")
            for key in ("mutants", "baselines"):
                bad = deepcopy(report)
                bad[key] *= 2
                with self.assertRaises(ValueError):
                    yard.mutation(bad, step, "revision")
            report["baselines"][0]["ok"] = False
            with self.assertRaises(ValueError):
                yard.mutation(report, step, "revision")

    def test_roster_and_uncertainty_reconstructed(self):
        rows = [dict(address=i << 32, arrivals=1, followed=1, waiting_at_close=0,
                     unfinished_at_close=0, total_wait=1000, positive=1) for i in range(256)]
        arm = dict(n=256, arrivals=256, followed=256, open_waits=0, unfinished=0,
                   wait_seconds=dict(mean=1, se=0), p_wait=dict(mean=1, se=0))
        def check(sample):
            yard.check_arm(dict(count=256), arm, sample, 0)
        check(rows)
        for invalid in [rows[:-1], [rows[1], *rows[1:]], [dict(rows[0], followed=0), *rows[1:]],
                        [dict(rows[0], waiting_at_close=1), *rows[1:]]]:
            with self.assertRaises(ValueError):
                check(invalid)
        arm["p_wait"]["se"] = 0.1
        with self.assertRaises(ValueError):
            check(rows)

    def test_screen_needs_an_eligible_matched_control(self):
        rows = [dict(address=5)]
        seven = dict(initial=0, final_count=3, car_ms=14999)
        eight = dict(initial=0, final_count=2, car_ms=100)
        item = dict(address=5, seven=seven, eight=eight, eligible=False)
        self.assertEqual(yard.check_screen(rows, [item], 100), 1)
        for bad in [dict(item, eight=seven), dict(item, address=0), dict(item, eligible=True),
                    dict(item, seven=dict(seven, car_ms=15000))]:
            with self.assertRaises(ValueError):
                yard.check_screen(rows, [bad], 100)

    def test_mg1_keeps_observed_contrast_and_sampled_failure(self):
        # Original Linux summary at f9923c79, job 161477607688. The parser
        # test exercises those estimates. The runner still requires all rows.
        def arm(n, wait, se, p, pse):
            return dict(arrivals=n, wait_seconds=dict(mean=wait, se=se), p_wait=dict(mean=p, se=pse),
                        seconds_band=[wait - 3.5 * se, wait + 3.5 * se],
                        probability_band=[p - 3.5 * pse, p + 3.5 * pse])

        summary = dict(
            arm="mg1", roster=dict(design=dict(name="flat-inspection", servers=1, per_day=6, law="TwoPoint")),
            yard=arm(276525, 8199.898158375303, 73.12949389493313, 0.6010790696151199, 0.0014790380255901494),
            reference=arm(276431, 7964.668111395765, 67.47563657762637, 0.5987379934320602, 0.001563514456251096),
            seconds_interval=[70.05475501029898, 400.4053389487774],
            probability_interval=[-0.0012316398716210237, 0.005913792237740375],
            theory=dict(law="Pollaczek-Khinchine", wait_seconds=8100, p_wait=0.6, checked_starts=[276525, 276431]),
            sampled_margin_seconds=398.23340556978825, sampled_equivalent=False,
            margin_seconds=405, equivalent=True)
        yard.check_comparison(summary, None)
        for change in [dict(sampled_equivalent=True), dict(sampled_margin_seconds=405),
                       dict(theory=None), dict(margin_seconds=406), dict(seconds_interval=[70, 398]),
                       dict(theory=dict(summary["theory"], checked_starts=[276525, 276430])),
                       dict(reference=dict(summary["reference"], seconds_band=[7000, 9000]))]:
            with self.assertRaises(ValueError):
                yard.check_comparison(dict(summary, **change), None)
        # Equal bias on both arms leaves the paired interval unchanged.
        for name in ("yard", "reference"):
            summary[name]["wait_seconds"]["mean"] += 300
            summary[name]["seconds_band"] = [v + 300 for v in summary[name]["seconds_band"]]
        summary.update(sampled_margin_seconds=413.23340556978825, sampled_equivalent=True)
        with self.assertRaisesRegex(ValueError, "incorrect TA-4 verdict"):
            yard.check_comparison(summary, None)
        summary["equivalent"] = False
        yard.check_comparison(summary, None)

    def test_only_the_exact_queues_use_theory(self):
        receiving = dict(name="hump-receiving", law="Exponential", servers=8, per_day=48)
        law, w, p = yard.exact_case("mm8", receiving, None)
        self.assertEqual(law, "Erlang-C")
        self.assertTrue(math.isclose(w, 8640 * p / 3.2))
        self.assertEqual(round(p, 3), 0.140)
        self.assertEqual(yard.exact_case("control", receiving, None), (law, w, p))
        self.assertIsNone(yard.exact_case("control", receiving, "one_fewer_receiving"))
        for label in ["flat-receiving", "hump-inspection", "hump-air", "hump-sort", "endpoint", "missing-receiving"]:
            self.assertIsNone(yard.exact_case(label, receiving, None))
        for changed in (dict(servers=7), dict(per_day=54), dict(law="TwoPoint")):
            with self.assertRaises(ValueError):
                yard.exact_case("mm8", dict(receiving, **changed), None)
