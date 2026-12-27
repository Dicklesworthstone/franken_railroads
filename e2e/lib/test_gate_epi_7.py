"""Negative controls for the BDX-0019 replay. No fixture is a filed receipt."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("gate", Path(__file__).with_name("gate_epi_7.py"))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
ROOT = Path(__file__).resolve().parents[2]
FIRST, LAST = "3" * 40, "7" * 40
SPEC = "sha256:" + "1" * 64
WINDOW = dict(first=FIRST, last=LAST, merged_commits=5)


def scratch():
    return Path(tempfile.mkdtemp(prefix="gate-epi7-",
                                 dir=os.environ.get("RUNNER_TEMP") or os.environ.get("BUILD_SSD"))).resolve()


class Replay(unittest.TestCase):
    def test_missing_archive_is_never_a_pass(self):
        out = scratch()
        env = dict(os.environ, E2E_REPO=str(ROOT), XTASK_BIN="not-invoked")
        env.pop("FRR_EPI7_REPORTS", None)
        child = subprocess.run([sys.executable, "-IB", gate.__file__, "extract"],
                               cwd=out, capture_output=True, check=False, env=env, timeout=15)
        self.assertEqual(child.returncode, 2, child.stderr)
        self.assertEqual(gate.read(out / "extract.json"),
                         {"gate": gate.GATE, "verdict": "NotRun", "error": "missing lane archive"})
        with self.assertRaises(FileExistsError):
            gate.save(out / "extract.json", {"verdict": "Pass"})

    def fixture(self, change=None):
        # Exercise the cross-file selectors only. Rust's ledger tests cover
        # the full receipt schema and append-only hash chain.
        root = scratch()
        key = Path("registries/gate_keys/GATE-EPI-7.toml")
        (root / key).parent.mkdir(parents=True)
        (root / key).write_bytes((ROOT / key).read_bytes())
        data = {gate.USE: f"""consumer = "M0-exit"
gate = "GATE-EPI-7"
spec_revision = "{SPEC}"
required_keys = ["ci-standing", "m0-exit-ledger"]
rule = "all-of"
permitted_dispositions = ["Pass"]
filer = "BDX-0019"
[scope_selector]
Profile = "fixture"
"""}
        for k, commit in zip(gate.KEYS, (FIRST, LAST), strict=True):
            p = gate.LEDGER / "gates" / gate.GATE / f"2026-12-27-{k}.md"
            data[p] = f"""gate = "GATE-EPI-7"
date = "2026-12-27"
check = "{k}"
filer = "BDX-0019"
kind = "Integrity"
commit = "{commit}"
spec = "{SPEC}"
verdict = "Pass"
[denominator]
count = 5
[scope]
Profile = "fixture"
"""
        if change:
            selector, before, after = change
            path, = [p for p in data if selector in p.name]
            self.assertIn(before, data[path])
            data[path] = data[path].replace(before, after, 1)
        rows = []
        for path, header in data.items():
            full = root / path
            full.parent.mkdir(parents=True, exist_ok=True)
            full.write_text("+++\n" + header + "+++\nfixture only\n")
            rows.append(json.dumps(dict(path=str(path), supersedes=None, sha256=gate.digest(full))))
        (root / gate.LEDGER / "_index.jsonl").write_text("\n".join(rows) + "\n")
        return root

    def test_review_window_binds_both_passes(self):
        root = self.fixture()
        self.assertEqual(tuple(gate.records(root, WINDOW)), gate.KEYS)
        for altered in (dict(first=LAST), dict(last=FIRST), dict(merged_commits=4)):
            with self.subTest(altered=altered), self.assertRaisesRegex(ValueError, "deployment|window"):
                gate.records(root, WINDOW | altered)
        for alteration in [
            ("ci-standing", "Integrity", "Parity"), ("m0-exit-ledger", "Pass", "Fail"),
            ("ci-standing", "fixture", "another"), ("m0-exit-ledger", "0019", "0020"),
            ("GATE-EPI-7", "all-of", "any-of"), ("GATE-EPI-7", SPEC, SPEC.replace("1", "0")),
            ("GATE-EPI-7", "m0-exit-ledger", "ci-standing"),
            ("GATE-EPI-7", '"Pass"', '"Pass", "Fail"'),
        ]:
            with self.subTest(alteration=alteration):
                bad = self.fixture(alteration)
                with self.assertRaises(ValueError):
                    gate.records(bad, WINDOW)

    def test_unindexed_altered_and_duplicate_filings_fail(self):
        root = self.fixture()
        with (root / gate.USE).open("a") as f:
            f.write("altered\n")
        with self.assertRaisesRegex(ValueError, "altered"):
            gate.records(root, WINDOW)
        root = self.fixture()
        folder = root / gate.LEDGER / "gates" / gate.GATE
        (folder / "2026-12-28-ci-standing.md").write_text("unindexed duplicate")
        with self.assertRaisesRegex(ValueError, "one live"):
            gate.records(root, WINDOW)
        root = self.fixture()
        index = root / gate.LEDGER / "_index.jsonl"
        with index.open("a") as f:
            f.write(index.read_text().splitlines()[0] + "\n")
        with self.assertRaisesRegex(ValueError, "duplicate ledger path"):
            gate.records(root, WINDOW)


if __name__ == "__main__":
    unittest.main()
