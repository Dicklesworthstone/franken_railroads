"""BD-0101 parser controls. These small inputs are not simulation evidence."""
from copy import deepcopy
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
