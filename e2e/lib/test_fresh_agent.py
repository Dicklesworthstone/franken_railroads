"""BD-0056. Add --paired with FRR_BIN and FRR_HARNESS_BIN to test live refusal routing."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fresh_agent as fresh


def plan_for(run, **overrides):
    env = dict(E2E_RUN_DIR=str(run), HOME=str(run / "work/home"), XDG_STATE_HOME=str(run / "work/state"),
               XDG_CONFIG_HOME=str(run / "work/config"))
    env.update(overrides)
    # Intentionally absent. A dirty environment must fail before binary lookup.
    result = subprocess.run([sys.executable, "-IB", fresh.__file__, "plan", str(run / "missing-frr")],
                            env=env, stdout=subprocess.PIPE, check=True)
    return json.loads(result.stdout)


def scratch():
    ssd = os.environ.get("BUILD_SSD")
    return Path(tempfile.mkdtemp(prefix="fresh-cab-", dir=Path(ssd) / "tmp" if ssd else None))


class FreshAgent(unittest.TestCase):
    def test_clean_env_isolated(self):
        for key, dirname in [("HOME", "home"), ("XDG_STATE_HOME", "state"), ("XDG_CONFIG_HOME", "config")]:
            with self.subTest(key=key):
                run = scratch()
                directory = run / "work" / dirname
                directory.mkdir(parents=True)
                (directory / "existing").write_text("must survive")
                fault = plan_for(run)["breakdown"]["setup_fault"]
                self.assertIn("nonempty or linked " + key, fault)
                self.assertEqual((directory / "existing").read_text(), "must survive")
                self.assertIn("unexpected " + key, plan_for(run, **{key: str(run)})["breakdown"]["setup_fault"])
        self.assertIn("FRR_ROBOT", plan_for(scratch(), FRR_ROBOT="1")["breakdown"]["setup_fault"])

    def test_plan_retains_setup_failure_and_refusal_denominator(self):
        for plant, expected in [("", "RC-612"), ("wrong-refusal", "RC-613")]:
            spec = plan_for(scratch(), E2E_PLANT=plant)
            self.assertIn("missing-frr", spec["breakdown"]["setup_fault"])
            steps = spec["steps"]
            self.assertEqual(len(steps), 12)
            self.assertTrue(all(s["required"] and s.get("expected_exit") != 1 for s in steps))
            self.assertEqual([(s["step"], s["expected_exit"], s["expected_refusal"]) for s in steps[7:10]],
                             [("mutating_refused", 4, expected), ("release_approve", 7, "RC-312"),
                              ("unknown_verb", 2, None)])
            self.assertEqual([s["object"] for s in steps[10:]], ["examples.json", "envelopes.json"])

    def test_missing_example_not_pass(self):
        # Planted rows test the classifier only. No simulated CLI invocation.
        yes = dict(present=True, golden="a" * 64)
        no = dict(present=False, golden="b" * 64)
        ok = dict(entry=yes, exit=0, digest=yes["golden"], status="passed")
        absent = dict(entry=no, exit=None, digest=None, status="missing")

        def check(rows, reported=("absent",)):
            fresh.verify_examples([yes, no], rows, ["absent"], reported)

        check([ok, absent])
        with self.assertRaisesRegex(ValueError, "missing example"):
            check([ok, dict(ok, entry=no, digest=no["golden"])])
        with self.assertRaisesRegex(ValueError, "missing-capability list"):
            check([ok], [])
        for bad in [dict(ok, exit=1), dict(ok, digest="c" * 64), dict(ok, status="failed")]:
            with self.assertRaisesRegex(ValueError, "fixture example failed"):
                check([bad, absent])
        for rows in [[ok], [absent], [ok, absent, absent], [ok, ok], [absent, ok]]:
            with self.assertRaises(ValueError):
                check(rows)
        with self.assertRaisesRegex(ValueError, "no present-capability"):
            fresh.verify_examples([no], [absent], ["absent"], ["absent"])

    def test_examples_cover_registry(self):
        verbs, subjects = fresh.inventory()
        actual = fresh.enrollment(verbs, subjects)
        self.assertEqual([(e["verb"], e["fixture"], e["request"], e["golden"], e["present"]) for e in actual],
                         [(v["name"], e["fixture"], e["request"], e["golden"], subjects[v["capability"]])
                          for v in verbs for e in v.get("examples", [])])
        missing = sorted(k for k in subjects if not subjects[k])
        self.assertTrue(missing)
        if not any(e["present"] for e in actual):
            artifact = {}
            with self.assertRaisesRegex(ValueError, "no present-capability"):
                fresh.run_examples(None, verbs, subjects, artifact)
            self.assertEqual(artifact["missing"], missing)
            self.assertEqual([row["entry"] for row in artifact["examples"]], actual)
        # Even before the first fixture is registered, exercise the real
        # enrollment path with a missing example and the skip mutant.
        verb = next(v for v in verbs if v.get("capability") in missing)
        sample = dict(fixture="shortline", request=verb["name"].split("."), golden="e" * 64)
        planted = [dict(verb, examples=[sample])]
        with self.assertRaisesRegex(ValueError, "dropped"):
            fresh.verify_examples(fresh.enrollment(planted, subjects), [], missing, missing)
        for bad in [dict(sample, fixture="../"), dict(sample, request=["other"]), dict(sample, golden="bad")]:
            with self.assertRaises(ValueError):
                fresh.enrollment([dict(verb, examples=[bad])], subjects)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            fresh.enrollment([dict(verb, examples=[sample, sample])], subjects)
        print(f"{len(verbs)} registered verbs, {len(actual)} fixture examples, {len(missing)} missing capabilities")

    def test_triage_binds_rendered_cab_and_harness_actions(self):
        actions = [dict(verb=v, schema=f"frr.{v}.input/1", render=r, args=r.encode().hex())
                   for v, r in [("doctor", "frr doctor"), ("exit-eval", "frr-harness exit-eval M0")]]
        fresh.check_actions(actions)
        actions[1]["args"] = actions[0]["args"]
        with self.assertRaisesRegex(ValueError, "untyped"):
            fresh.check_actions(actions)

    def test_authority_is_strictly_false(self):
        env = {"flags": dict.fromkeys(fresh.cab.FLAGS, False), "effect": {"execution_authorized": False}}
        fresh.flags(env)
        for part in env.values():
            for key in list(part):
                for value in [True, 0, None]:
                    part[key] = value
                    with self.assertRaisesRegex(ValueError, "authority"):
                        fresh.flags(env)
                part[key] = False


if "--paired" in sys.argv:
    sys.argv.remove("--paired")

    class PairedCab(unittest.TestCase):
        def arrival(self, plant, exit_code):
            # Doctor resolves the lockfile through the run directory's ancestors.
            root = fresh.ROOT / "target/e2e/m0_fresh_agent"
            root.mkdir(parents=True, exist_ok=True)
            run = Path(tempfile.mkdtemp(prefix="paired-", dir=root))
            env = dict(os.environ, E2E_RUN_DIR=str(run), E2E_RUN_ID=run.name, E2E_PLANT=plant,
                       FRR_ROBOT="0", FRR_BIN=os.environ["FRR_BIN"], FRR_HARNESS_BIN=os.environ["FRR_HARNESS_BIN"])
            child = subprocess.run([fresh.ROOT / "e2e/m0_fresh_agent.sh"], env=env, timeout=180)
            self.assertEqual(child.returncode, exit_code, run)
            records = [fresh.cab.decode_json(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
            self.assertEqual(records[-1]["tag"], "summary")
            self.assertEqual(records[-1]["denominator"], 12)
            self.assertEqual([r["step"] for r in records[:-1]], [*fresh.COMMANDS, "examples", "envelopes"])
            self.assertTrue(all(r.get("exit_code") != 1 for r in records))
            return run, records

        def test_runner_expected_refusal_passes(self):
            entries = fresh.enrollment(*fresh.inventory())
            ready = any(e["present"] for e in entries)
            run, rows = self.arrival("", 0 if ready else 2)
            self.assertEqual([r["verdict"] for r in rows[:10]], ["pass"] * 10)
            self.assertEqual([r["refusal_code"] for r in rows[7:10]], ["RC-612", "RC-312", None])
            audit = json.loads((run / "envelopes.json").read_bytes())
            self.assertTrue(audit["ok"], audit)
            self.assertEqual(audit["checked"], 10)
            self.assertEqual(rows[-1]["first_failing"], None if ready else "examples")
            if not ready:
                self.assertIn("no present-capability", rows[10]["error"])
                self.assertEqual(rows[11]["verdict"], "unexecuted")

        def test_runner_wrong_refusal_fails(self):
            _, rows = self.arrival("wrong-refusal", 2)
            self.assertEqual(rows[7]["refusal_code"], "RC-612")
            self.assertEqual(rows[7]["verdict"], "fail")
            self.assertEqual(rows[-1]["first_failing"], "mutating_refused")
            self.assertEqual(rows[-1]["unexecuted"], 4)

        def test_skip_missing_examples(self):
            _, rows = self.arrival("skip-missing-examples", 2)
            self.assertEqual(rows[-1]["first_failing"], "examples")
            self.assertIn("incomplete missing-capability list", rows[10]["error"])


if __name__ == "__main__":
    unittest.main()
