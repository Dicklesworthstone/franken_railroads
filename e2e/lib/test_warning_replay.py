"""Unit checks for BDX-0063 reply classification and saved step counts."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import warning_replay as replay
from order_oracle import Divergence


class WarningReplyTests(unittest.TestCase):
    def test_each_invalid_study_requires_its_own_diagnostic(self):
        diagnostics = {
            "bad-rate": "warning rates must be twentieths from 0 to 20",
            "bad-clock": "invalid synthetic signal clock",
            "missing-price": "one price is required for each signal class",
            "zero-law": "empty probability law",
            "future-field": "expected the frozen Shortline scenario or a warning study",
        }
        self.assertEqual(set(diagnostics), set(replay.INVALID))
        for name, text in diagnostics.items():
            reason = replay.INVALID[name][1]
            line = f"report-warning: {text}\n"
            with self.subTest(name=name):
                self.assertEqual(
                    replay.checked_reply(name, "report-warning", 2, b"", line, reason),
                    {"refused": text},
                )
            for code, raw, diagnostic in [
                (0, b"", line),
                (2, b"{}", line),
                (2, b"", line.replace("report-warning", "order-timing")),
                (2, b"", line + "unrelated error\n"),
                (2, b"", "report-warning: use the named warning study fields\n"),
                (2, b"", "xtask: unknown check `report-warning`\n"),
            ]:
                with self.subTest(name=name, code=code, raw=raw, diagnostic=diagnostic):
                    with self.assertRaises(Divergence) as failure:
                        replay.checked_reply(
                            name, "report-warning", code, raw, diagnostic, reason
                        )
                    self.assertEqual(failure.exception.record["check"], "refusal")

    def test_raw_exit_two_is_distinct_from_confirmed_refusal(self):
        name = "bad-clock"
        refused = {
            "case_id": name,
            "runs": [{"raw_exit": 2}],
            "observed": {"refused": "invalid synthetic signal clock"},
            "ok": True,
            "first_mismatch": None,
        }
        failed = {
            **refused,
            "case_id": "calibration",
            "ok": False,
            "observed": None,
            "first_mismatch": {"check": "process"},
        }
        counts = replay.counts(name, [failed, refused])
        self.assertEqual(counts["raw_exit_2"], 2)
        self.assertEqual(counts["refusals"], 1)
        self.assertEqual(counts["failed"], 1)
        self.assertEqual(counts["unexpected_pass"], 0)
        self.assertEqual(counts["native_children"], 2)
        self.assertEqual(counts["missing"], replay.STEPS.index(name) - 1)
        self.assertEqual(
            sum(counts[k] for k in ("missing", "executed", "unexecuted")),
            counts["enrolled"],
        )
        for change in [
            {"observed": {"refused": "empty probability law"}},
            {"case_id": "calibration"},
            {"first_mismatch": {"check": "process"}},
            {"ok": False},
            {"runs": []},
            {"runs": [{"raw_exit": 2}, {"raw_exit": 2}]},
            {"runs": [{"raw_exit": 2.0}]},
        ]:
            with self.subTest(change=change):
                self.assertFalse(replay.confirmed_refusal({**refused, **change}))

    def test_success_on_a_malformed_study_is_an_unexpected_pass(self):
        entry = {
            "case_id": "bad-rate",
            "ok": False,
            "first_mismatch": {"check": "refusal"},
            "observed": None,
            "runs": [{"raw_exit": 0}],
        }
        counts = replay.counts("bad-rate", [entry])
        self.assertEqual(counts["unexpected_pass"], 1)
        self.assertEqual(counts["refusals"], 0)
        self.assertEqual(counts["raw_exit_2"], 0)

    def test_actor_twins_need_all_decisions_and_all_public_prefixes(self):
        self.assertEqual(replay.public_summary(192, 12)["duplicate_prefixes"], 180)
        for turns, prefixes in ((191, 12), (193, 12), (192, 11), (192, 13)):
            with (
                self.subTest(turns=turns, prefixes=prefixes),
                self.assertRaises(Divergence),
            ):
                replay.public_summary(turns, prefixes)


if __name__ == "__main__":
    unittest.main()
