"""BDX-0056 unit cases, driven by runner_cab_digest_audit on synthetic in-flight data.

The terminal metadata, qualification and real Cab controls belong only to
m0_cab_capture_replay.sh. These tests isolate per-command comparisons.
"""

import io
import json
import os
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cab_replay as replay
import cab_pairs as pairs

cab = replay.cab


class ReplayInputs(unittest.TestCase):
    def test_predeclared_roster(self):
        cases = replay.roster()
        self.assertEqual(len(cases), 62)
        self.assertEqual(len(set(cases)), len(cases))
        self.assertEqual(len([n for n in cases if n.startswith("omit-")]), 28)

    def test_single_byte_plants(self):
        raw = b'{"data_digest":"' + b"f" * 64 + b'"}\n'
        nibble, space = replay.substitutions(raw)
        self.assertEqual(len(nibble), len(raw))
        self.assertEqual(sum(a != b for a, b in zip(raw, nibble)), 1)
        self.assertNotEqual(json.loads(raw), json.loads(nibble))
        self.assertEqual(json.loads(raw), json.loads(space))
        self.assertEqual(replay.difference(raw, nibble), raw.index(b"f"))
        self.assertEqual(replay.difference(raw, space), len(raw) - 1)

    def test_timing_comparator(self):
        scopes = {v: dict(metadata=n, stdout=14, stderr=14, bytes=1024 + n)
                  for v, n in (("p15", 3), ("guarded", 7))}
        samples = [dict(phase=p, index=i, variant=v, ns=(i+1)*(10 if v == "p15" else 11),
                        scope=scopes[v], ok=True) for p, i, v in pairs.schedule()]
        self.assertEqual(len(samples), 420)
        self.assertEqual(samples[2]["variant"], "guarded")
        report = pairs.compare_trials(samples, scopes)
        self.assertEqual(report["target"], "met")
        self.assertEqual(report["nearest_rank_ns"]["p15"], {"p50": 1000, "p95": 1900, "p99": 1980})
        slower = [dict(s, ns=s["ns"]+1) if s["variant"] == "guarded" else s for s in samples]
        self.assertEqual(pairs.compare_trials(slower, scopes)["target"], "missed")
        bad = (samples[:-2], samples[2:], samples[::-1], samples + samples[:1],
               [dict(samples[0], index=False), *samples[1:]],
               [dict(samples[0], ns=True), *samples[1:]],
               [dict(samples[0], scope=None), *samples[1:]],
               [{}, *samples[1:]],
               [dict(samples[0], scope={}), *samples[1:]], [*samples[:-1], dict(samples[-1], ok=False)])
        for rows in bad:
            self.assertEqual(pairs.compare_trials(rows, scopes)["target"], "unverified")

    def test_duplicate_payload_pair(self):
        raw = b'{"ok":true}\n'
        self.assertEqual(pairs.pair_expectation("a", "b", raw, bytes(raw)),
                         dict(equality="equivalent", bad_stdout=[], exit=0))
        self.assertEqual(pairs.pair_expectation("a", "b", raw, raw[:-1] + b" \n"),
                         dict(equality="distinct", bad_stdout=["a", "b"], exit=2))

    def test_short_read(self):
        self.assertEqual(cab.read_exact(io.BytesIO(b"abc"), 3), b"abc")
        for length in (2, 4):
            with self.assertRaisesRegex(cab.CaptureError, "length changed"):
                cab.read_exact(io.BytesIO(b"abc"), length)


@unittest.skipUnless("CAB_AUDIT_SCRATCH" in os.environ, "requires runner_cab_digest_audit's native captures")
class ReplayBindings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = Path(os.environ["CAB_AUDIT_SCRATCH"])
        clean = cls.root / "intact"
        keys = ["plan.json", "log.jsonl", "runner_state.json"]
        keys.extend(replay.capture(*pair) for pair in replay.FILES)
        files = {name: (clean / name).read_bytes() for name in keys}
        rows = [json.loads(row) for row in files["log.jsonl"].splitlines()]
        cls.ref = dict(files=files, rows={row["step"]: row for row in rows},
                       stderr=json.loads(files["runner_state.json"])["cab_stderr_sha256"],
                       p15=json.loads((clean / "envelopes.json").read_bytes()))

    def test_doctor_inputs_follow_the_run_and_cannot_be_replaced(self):
        run = self.root / self._testMethodName
        run.mkdir()
        hashes = cab.prepare_doctor(run)
        expected = ("Cargo.lock", "registries/verbs.toml", "registries/licence_positions.toml",
                    "registries/policy_matrix.toml")
        self.assertCountEqual(hashes, expected)
        for name in expected:
            self.assertEqual((run / name).read_bytes(), (replay.REPO / name).read_bytes(), name)
        plan = dict(breakdown=dict(doctor_inputs_sha256=hashes))
        self.assertTrue(replay.doctor_inputs_match(run, plan))
        with self.assertRaises(FileExistsError):
            cab.prepare_doctor(run)
        # A different lock can parse to the same package graph.
        with (run / "Cargo.lock").open("ab") as output:
            output.write(b"\n")
        self.assertFalse(replay.doctor_inputs_match(run, plan))

    def check_view(self, changes, label=None):
        view = replay.view(self.root / self._testMethodName / (label or ("fault" if changes else "control")),
                           self.ref, changes)
        observed = {}
        p15 = cab.audit(view, view / "absent", observed)
        result = replay.compare(p15, observed, self.ref, [])
        self.assertEqual(result["ok"], not changes, result)
        return result

    def test_hosted_plants_require_the_named_cause(self):
        self.assertTrue(pairs.candidate_matches(self.check_view({}), ""))
        for name, plant in ((replay.SETUP, "extra_terminator"), (replay.RELEASE, "omit_refusal"),
                            ("doctor", None)):
            key = replay.capture(name)
            raw = self.ref["files"][key] + b"\n" if name == replay.SETUP else None
            with self.subTest(name=name):
                observed = self.check_view({key: raw}, name)
                for expected in ("extra_terminator", "omit_refusal"):
                    self.assertEqual(pairs.candidate_matches(observed, expected), plant == expected)
                    self.assertFalse(pairs.candidate_matches(dict(observed, errors=[]), expected))
                    self.assertFalse(pairs.candidate_matches(dict(observed, bad_stderr=[name]), expected))

    def test_capture_pair_attribution(self):
        clean = self.check_view({})
        left, right = replay.SETUP, replay.RELEASE
        files = self.ref["files"]
        a, b = files[replay.capture(left)], files[replay.capture(right)]
        expected = pairs.pair_expectation(left, right, a, b)
        result = self.check_view({replay.capture(left): b, replay.capture(right): a})
        self.assertEqual(expected["bad_stdout"], [left, right])
        self.assertEqual(result["bad_stdout"], expected["bad_stdout"])
        self.assertEqual(result["exit"], 2)
        for step, other in ((left, right), (right, left)):
            self.assertEqual(result["stdout"][step], clean["stdout"][other])
            self.assertIn("output digest mismatch: " + step, result["errors"])
        self.assertEqual(result["stderr"], clean["stderr"])

    def test_line_ending_bound(self):
        self.check_view({})
        name = replay.capture("verbs")
        result = self.check_view({name: self.ref["files"][name] + b"\n"})
        self.assertIn("invalid terminator: verbs/envelope.json", result["errors"])
        self.assertEqual(result["bad_stdout"], ["verbs"])

    def test_exact_read_cap(self):
        self.check_view({})
        path = replay.capture("verbs")
        raw = self.ref["files"][path][:-1].ljust(replay.CAP-1) + b"\n"
        # Separate synthetic size control. Log the input once before the read.
        digest, = cab.capture_digests(raw)
        record = {"verbs": {"output_digest": digest}}
        boundary = self.root / "boundary"
        with boundary.open("xb") as stream:
            stream.write(raw)
        captured = cab.regular_bytes(boundary, replay.CAP)
        _, framed = cab.read_envelope(io.BytesIO(captured))
        self.assertEqual(len(framed), replay.CAP)
        self.assertEqual(cab.verify_digests(["verbs"], record, cab.capture_digests(framed)), (1, []))
        # Substituting this frame against the original log must still fail.
        result = self.check_view({path: framed})
        self.assertEqual(result["stdout"]["verbs"], digest)
        self.assertEqual(result["bad_stdout"], ["verbs"])
        over = self.root / "overflow"
        with over.open("xb") as stream:
            stream.write(raw[:-1] + b" \n")
        with self.assertRaisesRegex(cab.CaptureError, "oversized"):
            cab.regular_bytes(over, replay.CAP)
        with self.assertRaisesRegex(cab.CaptureError, "length changed"):
            cab.read_exact(io.BytesIO(framed[:-1]), replay.CAP)

    def test_broken_lineage(self):
        self.check_view({})
        log = self.ref["files"]["log.jsonl"]
        missing = replay.capture("verbs", "stderr.diag")
        altered = log.replace(self.ref["rows"][replay.SETUP]["run_id"].encode(), b"other-run", 1)
        for i, (changes, error) in enumerate((
                ({"log.jsonl": log.splitlines(keepends=True)[0] + log}, "duplicate Cab row: runner_setup"),
                ({missing: None}, "missing verbs/stderr.diag"),
                ({"log.jsonl": altered}, "wrong run: runner_setup"))):
            run = replay.view(self.root / ("lineage-" + str(i)), self.ref, changes)
            seen = {}
            result = replay.compare(cab.audit(run, run / "absent", seen), seen, self.ref, [])
            self.assertEqual(result["exit"], 2)
            self.assertIn(error, result["errors"])

    def test_exact_capture_digest(self):
        self.check_view({})
        path = replay.capture("verbs")
        raw = self.ref["files"][path]
        spaced = raw[:-1] + b" \n"
        self.assertEqual(json.loads(raw), json.loads(spaced))
        result = self.check_view({path: spaced})
        self.assertEqual(result["bad_stdout"], ["verbs"])
        self.assertEqual(result["errors"], ["output digest mismatch: verbs"])

    def test_swapped_captures(self):
        self.check_view({})
        a, b = replay.capture(replay.SETUP), replay.capture(replay.RELEASE)
        files = self.ref["files"]
        for name in (a, b):
            self.assertTrue(all(x is False for x in json.loads(files[name])["flags"].values()))
        result = self.check_view({a: files[b], b: files[a]})
        self.assertEqual(result["bad_stdout"], [replay.SETUP, replay.RELEASE])
        self.assertEqual(result["refusals"][replay.SETUP], "RC-312")

    def test_refusal_capture(self):
        self.assertEqual(self.check_view({})["refusals"][replay.RELEASE], "RC-312")
        self.assertEqual(self.ref["rows"][replay.RELEASE]["exit_code"], 7)
        path = replay.capture(replay.RELEASE)
        self.assertEqual(self.check_view({path: None})["missing"], [path])

    def test_existing_digest_binding(self):
        clean = self.check_view({})
        # Keep every envelope and every digest. Even a self-consistent new
        # plan and log cannot transfer the original run's identity.
        files = self.ref["files"]
        original = json.loads(files["plan.json"])["run_id"].encode()
        result = self.check_view({key: files[key].replace(original, b"other-run")
                                  for key in ("plan.json", "log.jsonl")})
        self.assertTrue(result["p15_ok"])
        self.assertEqual(result["stdout"], clean["stdout"])
        self.assertEqual(result["wrong_row"], list(replay.STEPS))


if __name__ == "__main__":
    unittest.main(verbosity=2)
