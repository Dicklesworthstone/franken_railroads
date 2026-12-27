"""BDX-0045 semantic controls. Run with python3 -IB e2e/lib/test_cab_evidence.py."""

import io
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cab_evidence as evidence


def envelope(c, data):
    # Small wire inputs to the predicates, never evaluator or run evidence.
    return dict(v=1, event=c["event"], req="req-unit", mode="sim", reality="no-claim",
                world=None, target=None, provider_lane=None, certificate=None, replayed=False,
                anchor=dict(belief_rev="0" * 16, snapshot=None), page=dict(next_cursor=None),
                flags=dict.fromkeys(evidence.cab.FLAGS, False),
                effect=dict(execution_authorized=False, release=None),
                budget=dict(est_tokens=12, estimator="frr.tokens.utf8div4/1", truncated=False, omitted=[]),
                data_digest="a" * 64, data=data,
                warnings=[dict(code="degraded.read_only", detail="fixture")], next_actions=[])


def action(verb, render):
    return dict(verb=verb, schema="unit", args=render.encode().hex(), render=render, why="fixture")


class CabEvidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.groups = evidence.enroll()
        cls.calls = {c["step"]: c for group in cls.groups.values() for c in group}

    def test_bad_gate_in_good_envelope(self):
        c = self.calls["empty_doctor"]
        row = {"id": "milestone.M0.exit_uses", "class": "gate", "status": "fail",
               "current": False, "optional_unmet": []}
        env = envelope(c, dict(checks=[row]))
        # Bare doctor's failing environment check carries RC-618 (frr-98u.4 owner ruling).
        env["refusal"] = dict(code="RC-618", exit=4)
        env["next_actions"] = [action("doctor-plan", "frr doctor plan"),
                               action("exit-eval", "frr-harness exit-eval M0 --verify")]

        def validate():
            parsed, _ = evidence.cab.read_envelope(io.BytesIO((evidence.compact(env) + "\n").encode()))
            evidence.check_response(c, parsed, "empty")

        validate()
        row.update(status="pass", current=True)
        with self.assertRaisesRegex(evidence.Mismatch, "doctor gate status"):
            validate()
        row.update(status="fail", current=False)
        env["next_actions"].pop()
        with self.assertRaisesRegex(evidence.Mismatch, "exit suggestion"):
            validate()

    def test_wrong_refusal_caught(self):
        c = self.calls["row_release_approve"]
        env = envelope(c, dict(verb="release.approve", op=None, why="reserved"))
        env.update(mode="shadow", refusal=dict(code="RC-312", exit=7))
        evidence.check_response(c, env, "roster")
        env["refusal"].update(code="RC-612", exit=4)
        with self.assertRaisesRegex(evidence.Mismatch, "refusal code"):
            evidence.check_response(c, env, "roster")
        c = self.calls["missing_invalid"]
        env = envelope(c, dict(error="bad_input", detail="malformed"))
        evidence.check_response(c, env, "missing")
        env["data"]["served"] = True
        with self.assertRaisesRegex(evidence.Mismatch, "invalid operation served"):
            evidence.check_response(c, env, "missing")

    def test_views_cannot_disagree_on_repairs_or_next_steps(self):
        suggest = action("exit-eval", "frr-harness exit-eval M0 --verify")
        repair = dict(action="create_dir", path="fixture/state/frr")
        views = dict(bare=dict(next_actions=[suggest]), next=dict(next_actions=[suggest]),
                     doctor=dict(data=dict(checks=[dict(id="state", repair=repair, status="fail")])),
                     plan=dict(data=dict(plan=[dict(repair, check="state")])))
        evidence.compare_views(views)
        with self.assertRaisesRegex(evidence.Mismatch, "triage and next"):
            evidence.compare_views(dict(views, next=dict(next_actions=[])))
        views["plan"]["data"]["plan"][0]["path"] = "other"
        with self.assertRaisesRegex(evidence.Mismatch, "doctor and plan"):
            evidence.compare_views(views)

    def test_renderings_match(self):
        c = self.calls["missing_invalid"]
        env = envelope(c, dict(detail="malformed", error="bad_input"))
        human = ("frr frr.usage/1\nwarning degraded.read_only: fixture\ndetail: malformed\n"
                 "error: bad_input\ndata_digest " + env["data_digest"] + "\n")
        evidence.renderings_match(env, human)
        for broken in (human.replace("aaa", "bbb"), human.replace("malformed", "valid"), human + "\n"):
            with self.subTest(last=broken[-10:]), self.assertRaisesRegex(evidence.Mismatch, "human"):
                evidence.renderings_match(env, broken)
        raw = (evidence.compact(env) + "\n").encode()
        evidence.cab.read_envelope(io.BytesIO(raw))
        with self.assertRaisesRegex(evidence.cab.CaptureError, "invalid terminator"):
            evidence.cab.read_envelope(io.BytesIO(raw + raw))

    def test_no_hidden_effect(self):
        before = {"docs/delivery/_index.jsonl": "initial"}
        evidence.no_hidden_effect(before, before.copy())
        for change in ({"client/state/frr/request.key": "new"}, {"docs/delivery/_index.jsonl": "changed"}):
            with self.subTest(change=change), self.assertRaisesRegex(evidence.Mismatch, "side effect"):
                evidence.no_hidden_effect(before, before | change)

    def test_roster_complete(self):
        rows = [(r["verb"], r["kind"]) for r in self.groups["roster"]]
        evidence.roster_complete(rows)
        self.assertEqual(evidence.Counter(k for _, k in rows), {"unserved": 56, "refused": 31, "release": 7})
        self.assertIn("regime.branch", evidence.BASELINE["refused"])
        self.assertIn(("regime.branch", "unserved"), rows)
        for verb, kind in (("regime.branch", "refused"), ("world.new", "unserved"),
                           ("regime.show", "refused"), ("regime.branch", "served")):
            changed = [(v, kind if v == verb else k) for v, k in rows]
            with self.assertRaisesRegex(evidence.Mismatch, "row identities"):
                evidence.roster_complete(changed)
        rows[rows.index(("release.list", "release"))] = ("world.list", "unserved")
        self.assertEqual(len(rows), 94)
        with self.assertRaisesRegex(evidence.Mismatch, "row identities"):
            evidence.roster_complete(rows)

    def test_unserved_read_and_hard_false_authority(self):
        c = self.calls["row_net_rights"]
        env = envelope(c, dict(verb=c["verb"], op="query", served=False, result=None, why="no daemon",
                               capability=c["capability"], capability_status="present"))
        evidence.check_response(c, env, "roster")
        for obj, field, value in (("data", "served", True), ("data", "result", 1),
                                  ("data", "op", "parity"), ("flags", "track_safety_signoff", 0),
                                  ("effect", "execution_authorized", True)):
            old = env[obj][field]
            env[obj][field] = value
            with self.subTest(field=field), self.assertRaises(evidence.Mismatch):
                evidence.check_response(c, env, "roster")
            env[obj][field] = old

    def test_shadow_is_independent_of_release_only(self):
        for verb, code in (("list", None), ("status", None), ("prepare", "RC-612")):
            c = self.calls["row_effect_" + verb]
            self.assertEqual((c["mode"], c["refusal"]), ("shadow", code))
            data = dict(verb=c["verb"], op=None, why="no daemon")
            if not code:
                data.update(served=False, result=None, capability=c["capability"],
                            capability_status="missing" if c["capability"] else "unlinked")
            env = envelope(c, data)
            if code:
                env["refusal"] = dict(code=code, exit=4)
            with self.assertRaisesRegex(evidence.Mismatch, "mode"):
                evidence.check_response(c, env, "roster")
            env["mode"] = "shadow"
            evidence.check_response(c, env, "roster")

    def test_enrollment(self):
        self.assertEqual(sum(map(len, self.groups.values())), len(self.calls))
        self.assertTrue(set(evidence.PLANTS.values()) <= set(self.calls) | {"audit_roster"})
        for verb, ops in evidence.OPS.items():
            self.assertEqual({c["op"] for c in self.calls.values() if c.get("verb") == verb and "op" in c},
                             set(ops))
        for group in evidence.CASES:
            self.assertEqual([c["kind"] for c in self.groups[group]], ["bare", "doctor", "plan", "next", "usage"])
        self.assertIn("--key", self.calls["row_world_new"]["argv"])
        self.assertIn("--expect-rev", self.calls["row_decide_commit"]["argv"])

    def test_diagnostics(self):
        raw = (evidence.DIAGNOSTIC + "\nfrr: exit 2 after 5 ms\n").encode()
        evidence.diagnostics(2, raw)
        for code, bad in ((2, raw + b"{}\n"), (2, b""), (1, raw.replace(b"exit 2", b"exit 1"))):
            with self.assertRaisesRegex(evidence.Mismatch, "diagnostic"):
                evidence.diagnostics(code, bad)


if __name__ == "__main__":
    unittest.main(verbosity=2)
