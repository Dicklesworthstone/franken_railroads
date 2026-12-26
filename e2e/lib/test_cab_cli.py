"""BDX-0055 unit tests for the BD-0053 capture inventory. Run with python3 -I."""

import hashlib
import io
import itertools
import json
import os
import runpy
import unittest
from pathlib import Path

helper = runpy.run_path(str(Path(__file__).with_name("cab_cli.py")))
capture_errors = helper["capture_errors"]
AUDIT = {"step": "envelopes", "kind": "artifact_step", "object": "envelopes.json", "required": True}


def live_state(total, digests):
    return dict(finished=False, stopped=False, interrupted=False, has_runner_fault=False,
                first_failing=None, last_completed_step=helper["CAB_STEPS"][-1],
                truncated=False, sampled_bytes_admitted=total, cab_stderr_sha256=digests)


class CaptureInventory(unittest.TestCase):
    def setUp(self):
        # These are input records for the inventory check, never a Cab run.
        steps = helper["CAB_STEPS"]
        self.assertEqual(len(set(steps)), 14)
        identity = {"run_id": "case-1", "script": "m0_cab_cli"}
        self.plan = dict(identity, steps=[
            {"step": s, "kind": "cab_step", "required": True, "expected_exit": 0} for s in steps
        ] + [AUDIT.copy()])
        self.rows = [dict(identity, tag="cab_step", step=s, verdict="pass", exit_code=0) for s in steps]
        self.plan["steps"][7].update(expected_exit=7, expected_refusal="RC-312")
        self.rows[7].update(exit_code=7, refusal_code="RC-312")
        self.files = {(s, f) for s in steps for f in ("envelope.json", "stderr.diag")}

    def test_complete_capture(self):
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), [])

    def test_final_audit_cannot_be_removed_reordered_or_made_optional(self):
        steps = self.plan["steps"][:-1]
        for case in (steps, [AUDIT] + steps, steps + [AUDIT, AUDIT],
                     steps + [dict(AUDIT, required=False)], steps + [dict(AUDIT, object="elsewhere")]):
            self.assertIn("unexpected final Cab audit step",
                          capture_errors(dict(self.plan, steps=case), self.rows, self.files))

    def test_each_missing_capture(self):
        for step, name in sorted(self.files):
            with self.subTest(step=step, name=name):
                errors = capture_errors(self.plan, self.rows, self.files - {(step, name)})
                self.assertEqual(errors, [f"missing {step}/{name}"])

    def test_wrong_capture_identity(self):
        old = ("release_approve", "envelope.json")
        swapped = (self.files - {old}) | {("other", "envelope.json")}
        self.assertEqual(capture_errors(self.plan, self.rows, swapped), [
            "missing release_approve/envelope.json", "unexpected other/envelope.json",
        ])
        self.rows[0] = self.rows[1]
        self.assertIn("unexpected Cab log", capture_errors(self.plan, self.rows, self.files)[0])

    def test_wrong_run(self):
        self.rows[0]["run_id"] = "case-2"
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), ["wrong run: runner_setup"])

    def test_pass_verdict_cannot_hide_an_outcome_mismatch(self):
        for index, changes in ((7, {"exit_code": 0}), (7, {"refusal_code": "RC-617"}),
                               (7, {"refusal_code": None}), (0, {"refusal_code": "RC-612"}),
                               (0, {"exit_code": False}), (0, {"exit_code": 0.0})):
            with self.subTest(step=index, changes=changes):
                rows = self.rows.copy()
                rows[index] = dict(rows[index], **changes)
                self.assertEqual(capture_errors(self.plan, rows, self.files),
                                 ["unexpected Cab outcome: " + rows[index]["step"]])

    def test_other_script_cannot_replace_the_run(self):
        self.plan["script"] = "other"
        for row in self.rows:
            row["script"] = "other"
        self.assertEqual(capture_errors(self.plan, self.rows, self.files), ["invalid Cab run identity"])

    def test_truncated_plan_and_log(self):
        self.plan["steps"].pop(0)
        errors = capture_errors(self.plan, self.rows[1:], self.files)
        self.assertEqual(len(errors), 2)
        self.assertIn("unexpected Cab plan", errors[0])
        self.assertIn("unexpected Cab log", errors[1])

    def test_extra_optional_command(self):
        self.plan["steps"].insert(1, {"step": "extra", "kind": "cab_step", "required": False})
        errors = capture_errors(self.plan, self.rows, self.files)
        self.assertIn("unexpected Cab plan", errors[0])


class CaptureWire(unittest.TestCase):
    @staticmethod
    def control():
        # Minimal shape control, independent of the recorded real-session replay.
        return {
            "v": 1, "req": "req-fa0d448e0f9a0df5", "mode": "sim", "event": "frr.version/1",
            "world": None, "target": None, "provider_lane": None, "certificate": None,
            "data": {}, "reality": "no-claim", "data_digest": "a" * 64,
            "effect": {"execution_authorized": False, "release": None},
            "flags": dict.fromkeys(helper["FLAGS"], False),
            "anchor": {"belief_rev": "0000000000000000", "snapshot": None},
            "budget": {"est_tokens": 127, "estimator": "frr.tokens.utf8div4/1",
                       "truncated": False, "omitted": []},
            "page": {"next_cursor": None}, "warnings": [{"code": "degraded.read_only"}],
            "next_actions": [], "replayed": False,
        }

    def setUp(self):
        self.envelope = self.control()
        self.body = json.dumps(self.envelope).encode()

    def test_capture_byte_boundary(self):
        cap = helper["MAX_ENVELOPE_BYTES"]
        for size in (cap - 1, cap, cap + 1):
            with self.subTest(size=size):
                stream = io.BytesIO(self.body.ljust(size - 1) + b"\n")
                if size <= cap:
                    env, raw = helper["read_envelope"](stream)
                    self.assertEqual(env, self.envelope)
                    self.assertEqual(raw, stream.getvalue())
                else:
                    with self.assertRaises(ValueError):
                        helper["read_envelope"](stream)

    def test_incomplete_or_ambiguous_capture(self):
        for name, body in {
            "missing newline": self.body,
            "second line": self.body + b"\n{}\n",
            "flags only": b'{"flags":{},"effect":{"execution_authorized":false}}\n',
            "bad utf8": b'{"x":"\xff",' + self.body[1:] + b"\n",
            "duplicate": b'{"flags":null,' + self.body[1:] + b"\n",
            "nested duplicate": b'{"x":{"n":1,"n":2},' + self.body[1:] + b"\n",
            "nonfinite": b'{"x":NaN,' + self.body[1:] + b"\n",
        }.items():
            with self.subTest(name=name), self.assertRaises(ValueError):
                helper["read_envelope"](io.BytesIO(body))

    def test_stderr_uses_physical_lines(self):
        stream = io.StringIO('plain text\n{"detail":"no event"}\n')
        self.assertEqual(helper["count_stderr_envelopes"](stream), 0)
        lines = [json.dumps(dict(self.envelope, note="a" + sep + "b"), ensure_ascii=False)
                 for sep in ("\u0085", "\u2028", "\u2029")]
        self.assertEqual(helper["count_stderr_envelopes"](io.StringIO("\n".join(lines))), 3)

    def test_wrong_field_types(self):
        for key, value in (("v", True), ("event", None), ("effect", True), ("data_digest", "x"),
                           ("replayed", 1), ("replayed", True), ("next_actions", {}), ("flags", []), ("data", None),
                           ("anchor", {}), ("budget", {}), ("page", {}), ("warnings", []),
                           ("budget", dict(self.envelope["budget"], est_tokens=True)),
                           ("effect", dict(self.envelope["effect"], release="issued"))):
            body = json.dumps({**self.envelope, key: value}).encode() + b"\n"
            with self.subTest(key=key), self.assertRaises(ValueError):
                helper["read_envelope"](io.BytesIO(body))


class CaptureDigest(unittest.TestCase):
    def setUp(self):
        self.names = ["verbs", "help", "release_approve"]
        self.values = ["blake3:" + digit * 64 for digit in "abc"]
        self.rows = {s: {"output_digest": d} for s, d in zip(self.names, self.values)}

    def test_harness_cannot_be_chosen_relative_to_the_run(self):
        saved = os.environ.pop("FRR_HARNESS_BIN", None)
        try:
            for path in (None, "", "frr-harness", "./frr-harness", "../frr-harness"):
                if path is not None:
                    os.environ["FRR_HARNESS_BIN"] = path
                with self.subTest(path=path), self.assertRaisesRegex(ValueError, "absolute FRR_HARNESS_BIN"):
                    helper["capture_digests"](b"{}\n")
        finally:
            os.environ.pop("FRR_HARNESS_BIN", None)
            if saved is not None:
                os.environ["FRR_HARNESS_BIN"] = saved

    def test_cannot_shift_or_replace_digests(self):
        check = helper["verify_digests"]
        self.assertEqual(check(self.names, self.rows, self.values), (3, []))
        swapped = self.values[::-1]
        self.assertEqual(check(self.names, self.rows, swapped),
                         (1, ["output digest mismatch: verbs", "output digest mismatch: release_approve"]))
        self.assertEqual(check(self.names[1:], self.rows, self.values[1:]), (2, []))
        del self.rows["help"]
        self.assertEqual(check(self.names, self.rows, self.values), (2, ["output digest mismatch: help"]))

    def test_invalid_digest_reply_is_never_partial_credit(self):
        check = helper["verify_digests"]
        for observed in ([], self.values[:-1], self.values * 2, self.values[:2] + ["blake3:xx"]):
            with self.subTest(count=len(observed)):
                self.assertEqual(check(self.names, self.rows, observed), (0, ["invalid Cab digest response"]))
        self.assertEqual(check(["verbs"] * 3, self.rows, self.values), (0, ["invalid Cab digest response"]))
        self.assertEqual(check([], {}, []), (0, ["invalid Cab digest response"]))


class DiagnosticEvidence(unittest.TestCase):
    def setUp(self):
        self.digests = {s: "sha256:" + hashlib.sha256(s.encode()).hexdigest()
                        for s in helper["CAB_STEPS"]}
        self.check = helper["match_stderr"]

    def test_budget_is_a_limit_not_a_read_size(self):
        data = b"x" * (64 * 1024 - 1) + b"\r\nnext\n"
        for limit in (0, 1, 65535, 65536, len(data) - 1, len(data), 2**64 - 1):
            with self.subTest(limit=limit):
                stream = io.BytesIO(data)
                actual = helper["read_diagnostic"](stream, limit)
                self.assertEqual(actual, data[:limit + 1])
                self.assertEqual(stream.tell(), min(len(data), limit + 1))

    def test_only_complete_cab_prefix_may_start_the_audit(self):
        records = [{"tag": "cab_step"} for _ in self.digests]
        state = live_state(321, self.digests)
        plan = {"budget": {"byte_budget": 1024}}
        total = helper["diagnostic_total"]
        # Passing None catches any premature read of the in-flight producer.
        self.assertEqual(total(state, plan, records, None), 321)
        for key, value in (("stopped", True), ("interrupted", True), ("has_runner_fault", True),
                           ("first_failing", "verbs"), ("finished", True), ("finished", 0),
                           ("last_completed_step", "help"), ("truncated", True),
                           ("sampled_bytes_admitted", False), ("sampled_bytes_admitted", 1025),
                           ("sampled_bytes_admitted", -1)):
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                total({**state, key: value}, plan, records, None)
        for tag in ("runner_fault", "interruption", "artifact_step", "summary"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                total(state, plan, records + [{"tag": tag}], None)

    def test_completed_run_reconciles_terminal_rows_and_producer_bytes(self):
        identity = dict(script="m0_cab_cli", run_id="case-1")
        producer = Path(__file__).resolve()
        length = producer.stat().st_size + 321
        state = dict(live_state(length, self.digests), finished=True, last_completed_step="envelopes")
        plan = dict(identity, budget={"byte_budget": length + 100})
        artifact = dict(identity, tag="artifact_step", object="envelopes.json", step="envelopes",
                        child_exit=0, verdict="pass")
        summary = dict(identity, tag="summary", first_failing=None, denominator=15, passed=15,
                       skipped=0, failed=0, unexecuted=0, faults=0,
                       budget=dict(plan["budget"], sampled_bytes_admitted=length, truncated=False))
        prefix = [{"tag": "cab_step"} for _ in self.digests]
        total = helper["diagnostic_total"]
        self.assertEqual(total(state, plan, prefix + [artifact, summary], producer), 321)
        for key, value in (("passed", 14), ("passed", 15.0), ("failed", False),
                           ("faults", 1), ("skipped", 1), ("first_failing", "help"),
                           ("run_id", "other"), ("budget", dict(summary["budget"], truncated=True)),
                           ("budget", dict(summary["budget"], byte_budget=length + 101)),
                           ("budget", dict(summary["budget"], sampled_bytes_admitted=length - 1))):
            with self.subTest(key=key), self.assertRaises(ValueError):
                total(state, plan, prefix + [artifact, {**summary, key: value}], producer)
        for key, value in (("child_exit", False), ("child_exit", 3), ("step", "other"),
                           ("script", "other"), ("verdict", "fail"), ("object", "other.json")):
            with self.subTest(key=key), self.assertRaises(ValueError):
                total(state, plan, prefix + [{**artifact, key: value}, summary], producer)

    def test_complete_empty_and_sampled_are_distinct(self):
        empty = dict.fromkeys(self.digests, "sha256:" + hashlib.sha256(b"").hexdigest())
        self.assertEqual(self.check(empty, empty), (14, []))
        for step in empty:
            with self.subTest(step=step):
                self.assertEqual(self.check({**empty, step: None}, empty),
                                 (13, ["truncated stderr: " + step]))
                self.assertEqual(self.check(self.digests, {**self.digests, step: empty[step]}),
                                 (13, ["stderr digest mismatch: " + step]))

    def test_diagnostic_roster_and_swaps(self):
        for step in self.digests:
            missing = self.digests.copy()
            del missing[step]
            with self.subTest(step=step):
                self.assertEqual(self.check(self.digests, missing), (13, []))
                for invalid in (missing, dict(missing, unknown=""), dict(self.digests, extra=None)):
                    self.assertEqual(self.check(invalid, self.digests), (0, ["invalid Cab diagnostic evidence"]))
        for a, b in itertools.combinations(self.digests, 2):
            changed = self.digests.copy()
            changed[a], changed[b] = changed[b], changed[a]
            with self.subTest(a=a, b=b):
                self.assertEqual(self.check(self.digests, changed),
                                 (12, ["stderr digest mismatch: " + s for s in (a, b)]))


class CommandIdentity(unittest.TestCase):
    def setUp(self):
        # Isolated identity controls. The saved-session replay exercises the real wire payloads.
        self.row = {"verb": "release", "exit_code": 7, "refusal_code": "RC-312",
                    "flags": dict.fromkeys(helper["FLAGS"], False), "reality": "no-claim",
                    "output_digest": "blake3:" + "a" * 64}
        self.env = {"event": "frr.release.approve/1", "req": "req-44be2bcfb3ac637b",
                    "mode": "shadow", "reality": "no-claim", "refusal": {"code": "RC-312", "exit": 7}}
        self.matches = helper["command_matches"]

    def test_refusal_must_agree_with_capture(self):
        self.assertTrue(self.matches("release_approve", self.env, self.row))
        for change in ({"refusal": None}, {"refusal": {"code": "RC-312", "exit": 0}},
                       {"refusal": {"code": "RC-613", "exit": 7}}, {"refusal_code": "RC-617"},
                       {"event": "frr.version/1"}, {"mode": "sim"}, {"req": "req-b57d65f21bf2d5a4"}):
            with self.subTest(change=change):
                self.assertFalse(self.matches("release_approve", dict(self.env, **change), self.row))
        del self.env["refusal"]
        self.assertFalse(self.matches("release_approve", self.env, self.row))

    def test_wrong_logged_identity(self):
        for change in ({"verb": "doctor"}, {"flags": None}, {"reality": "different"},
                       {"flags": dict.fromkeys(helper["FLAGS"], True)}, {"output_digest": None}):
            with self.subTest(change=change):
                self.assertFalse(self.matches("release_approve", self.env, dict(self.row, **change)))

    def test_no_refusal_requires_a_logged_null(self):
        env = dict(event="frr.verbs/1", req="req-b4404157a43721f0", mode="sim", reality="no-claim")
        row = dict(self.row, verb="bare", exit_code=0, refusal_code=None)
        self.assertTrue(self.matches("help", env, row))
        self.assertFalse(self.matches("help", dict(env, refusal=self.env["refusal"]), row))
        del row["refusal_code"]
        self.assertFalse(self.matches("help", env, row))

    def test_each_distinct_request_is_bound_to_one_step(self):
        # Hold all other fields fixed, including the event for aliases such as --help / verbs.
        commands = helper["CAB_COMMANDS"]
        self.assertEqual(len({req for _, _, req in commands.values()}), 14)
        refusals = {"mutating_refused": (4, "RC-612"), "release_approve": (7, "RC-312"),
                    "authority_mint": (7, "RC-312"), "doctor_apply_other": (6, "RC-632"),
                    "doctor": (4, "RC-618")}
        for step, other in itertools.permutations(commands, 2):
            verb, event, req = commands[step]
            mode = "shadow" if step in ("release_approve", "authority_mint") else "sim"
            exit_code, code = refusals.get(step, (0, None))
            row = dict(self.row, verb=verb, exit_code=exit_code, refusal_code=code)
            env = dict(event=event, req=req, mode=mode, reality="no-claim")
            if code:
                env["refusal"] = {"code": code, "exit": exit_code}
            with self.subTest(step=step, other=other):
                self.assertTrue(self.matches(step, env, row))
                self.assertFalse(self.matches(step, dict(env, req=commands[other][2]), row))


def exercise_native_audit(scratch):
    """Called by runner_cab_digest_audit with the just-built harness and fresh test directories."""
    identity = {"run_id": "byte-control", "script": "m0_cab_cli"}
    plan = dict(identity, steps=[], budget={"byte_budget": 16384})
    rows, frames = [], {}
    refusals = {"mutating_refused": (4, "RC-612"), "release_approve": (7, "RC-312"),
                "authority_mint": (7, "RC-312"), "doctor_apply_other": (6, "RC-632"),
                "doctor": (4, "RC-618")}
    other_exits = {"unknown_verb": 2, "consolidated": 2}
    for step, (verb, event, req) in helper["CAB_COMMANDS"].items():
        mode = "shadow" if step in ("release_approve", "authority_mint") else "sim"
        status, code = refusals.get(step, (other_exits.get(step, 0), None))
        plan["steps"].append(dict(step=step, required=True, kind="cab_step",
                                  expected_exit=status, expected_refusal=code))
        env = dict(CaptureWire.control(), event=event, req=req, mode=mode, data={"count": 1})
        if code:
            env["refusal"] = {"exit": status, "code": code}
        frames[step] = (json.dumps(env) + "\n").encode()
        rows.append(dict(identity, tag="cab_step", step=step, verb=verb, flags=env["flags"],
                         verdict="pass", reality=env["reality"], exit_code=status, refusal_code=code))
    plan["steps"].append(AUDIT.copy())
    # Freeze the log once. Never recompute a logged digest from a damaged capture.
    for row, digest in zip(rows, helper["capture_digests"](b"".join(frames.values()))):
        row["output_digest"] = digest
    inputs = Path(scratch) / "diagnostics"
    recorded = json.loads((inputs / "runner_state.json").read_bytes())["cab_stderr_sha256"]
    # Retain the exact bytes of the masked and empty streams. The other
    # synthetic steps use independently hashed empty-file controls.
    expected = dict.fromkeys(frames, "sha256:" + hashlib.sha256(b"").hexdigest())
    diagnostics = dict.fromkeys(frames, b"")
    for name in ("verbs", "help"):
        expected[name] = recorded[name]
        diagnostics[name] = (inputs / "steps" / name / "stderr.diag").read_bytes()
    for case in ("intact", "damaged", "cleared", "changed", "sampled"):
        run = Path(scratch) / case
        digests = expected.copy()
        for step, raw in frames.items():
            folder = run / "steps" / step
            folder.mkdir(parents=True)
            if case == "damaged":
                if step == "verbs":
                    raw = raw.replace(b'{"count": 1}', b'{}')
                if step == "help":
                    raw = raw[:-1] + b" \n"
            (folder / "envelope.json").write_bytes(raw)
            diag = diagnostics[step]
            if step == "verbs":
                if case == "cleared":
                    diag = b""
                elif case == "changed":
                    diag = b"\xfe" + diag[1:]  # Same length and same lossy Unicode rendering.
                elif case == "sampled":
                    diag = (inputs / "steps/noisy/stderr.diag").read_bytes()
                    digests[step] = recorded["noisy"]
            (folder / "stderr.diag").write_bytes(diag)
        (run / "plan.json").write_text(json.dumps(plan))
        state = live_state(sum(map(len, diagnostics.values())), digests)
        if case == "sampled":
            state["truncated"] = True
            state["sampled_bytes_admitted"] = (inputs / "steps/noisy/stderr.diag").stat().st_size
        (run / "runner_state.json").write_text(json.dumps(state))
        (run / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in rows))
        helper["envelopes"](run, run / "absent", run / "envelopes.json")


if __name__ == "__main__":
    unittest.main(verbosity=2)
