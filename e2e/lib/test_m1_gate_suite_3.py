"""BD-0081.1 controls. --prepare constructs an isolated test ledger from
real driver executions only. It cannot publish a gate record or a CV-7."""
import importlib.util
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
spec = importlib.util.spec_from_file_location("suite_gate", HERE / "m1_gate_suite_3.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
DATE = "2026-12-27"
MEASURE = "synthetic-test-only"
CUTS = ("object_staging", "persistence", "fence_check", "metadata_commit", "acknowledgement")


def planted(root, keys, commit="b" * 40, profile="test store"):
    """Fixture-only selectors. No digest or pass claim about a real store."""
    for key in keys:
        path = gate.GATES / f"{DATE}-{key}.md"
        text = f'''+++
gate = "{gate.GATE}"
date = "{DATE}"
check = "{key}"
filer = "{gate.FILER}"
commit = "{commit}"
[scope]
Profile = "{profile}"
+++
'''
        gate.write(root / path, text.encode())
        with (root / gate.LEDGER / "_index.jsonl").open("ab") as f:
            f.write(gate.encode(dict(path=str(path), sha256=gate.digest(root / path),
                                     supersedes=None)))


class Filing(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="store-filing-")).resolve()

    def test_record_rejects_missing_key(self):
        planted(self.root, gate.KEYS[:4])
        with self.assertRaisesRegex(ValueError, "backlog record, found 0"):
            gate.filing(self.root)
        planted(self.root, ("backlog",))
        self.assertEqual(tuple(gate.filing(self.root)), gate.KEYS)

    def test_changed_record_rejected_even_with_correct_name(self):
        planted(self.root, gate.KEYS)
        path, _ = gate.select(self.root, "reopen")
        with (self.root / path).open("a") as f:
            f.write("\nchanged\n")
        with self.assertRaisesRegex(ValueError, "unindexed or changed"):
            gate.select(self.root, "reopen")

    def test_one_build_and_scope_for_all_five_checks(self):
        planted(self.root, gate.KEYS[:4])
        for change, reason in (({"commit": "a" * 40}, "different build"),
                               ({"profile": "other device"}, "different native scope")):
            with self.subTest(change=change):
                root = self.root / reason
                shutil.copytree(self.root / gate.LEDGER, root / gate.LEDGER)
                planted(root, ("backlog",), **change)
                gate.select(root, "backlog")
                with self.assertRaisesRegex(ValueError, f"{reason} at backlog"):
                    gate.filing(root)

    def replay_inputs(self):
        planted(self.root, gate.KEYS)
        run = self.root / "run"
        for key, (rel, _) in gate.filing(self.root).items():
            gate.write(run / f"record-{key}.json", gate.encode(dict(
                key=key, record_matches=True, source=str(rel),
                source_sha256=gate.digest(self.root / rel))))
        gate.write(self.root / gate.KEY_FILE, (REPO / gate.KEY_FILE).read_bytes())
        gate.write(run / "key-file.json",
                   gate.encode(dict(key_sha256=gate.digest(self.root / gate.KEY_FILE))))
        return run

    def test_uses_reject_a_changed_record_after_replay(self):
        run = self.replay_inputs()
        rel, _ = gate.select(self.root, "reopen")
        new = gate.GATES / "2026-12-28-reopen.md"
        gate.write(self.root / new, (self.root / rel).read_bytes().replace(
            DATE.encode(), b"2026-12-28"))
        with (self.root / gate.LEDGER / "_index.jsonl").open("ab") as f:
            f.write(gate.encode(dict(path=str(new), sha256=gate.digest(self.root / new),
                                     supersedes=str(rel))))
        self.assertEqual(gate.select(self.root, "reopen")[0], new)
        with self.assertRaisesRegex(ValueError, "changed since replay of reopen"):
            gate.uses(self.root, {}, run)

    def test_uses_reject_a_changed_key_file_after_replay(self):
        run = self.replay_inputs()
        with (self.root / gate.KEY_FILE).open("ab") as f:
            f.write(b"\n# updated\n")
        with self.assertRaisesRegex(ValueError, "key file changed since replay"):
            gate.uses(self.root, {}, run)

    def test_uses_resolve_each_key(self):
        run = self.replay_inputs()
        self.assertEqual(gate.uses(self.root, {}, run)["use_count"], 0)
        for n, key in enumerate(("isolation", "throughput")):
            use = gate.LEDGER / f"uses/BD-000{n}/GATE-SUITE-3.md"
            text = f'+++\ngate = "{gate.GATE}"\nrequired_keys = ["{key}"]\n+++\n'
            gate.write(self.root / use, text.encode())
            if not n:
                self.assertEqual(gate.uses(self.root, {}, run)["use_count"], 1)
        with self.assertRaisesRegex(ValueError, "throughput"):
            gate.uses(self.root, {}, run)

    def test_merged_plant_changes_only_header_fields(self):
        text = '+++\ndate = "2026-12-27"\nkind = "Performance"\nevidence_links = [\n "a",\n]\n+++\n'
        body = 'kind = "Integrity"\n'
        edits = dict(date="2026-12-28", kind=["Integrity", "Performance"],
                     evidence_links=["a", "b"])
        result = gate.changed_header(text + body, edits)
        path = self.root / "merged.md"
        gate.write(path, result.encode())
        self.assertEqual(gate.front(path), edits)
        self.assertTrue(result.endswith("\n+++\n" + body))

    def test_declared_keys(self):
        self.assertEqual(set(gate.registered(REPO)), set(gate.KEYS))
        table = (REPO / gate.KEY_FILE).read_text().replace("keys.backlog", "keys.throughput")
        gate.write(self.root / gate.KEY_FILE, table.encode())
        with self.assertRaisesRegex(ValueError, "throughput"):
            gate.registered(self.root)


def collect(root):
    writer = os.environ["FRR_RT2_BIN"]
    observed = root / "observations"
    observed.mkdir()
    gate.run([writer, "--exact", "native_store::tests::native_suite_binding",
                    "native_store::tests::reopen",
                    "native_store::rt2::tests::fault_models_reported_separately",
                    "--nocapture", "--test-threads=1"], check=True,
                   env=dict(os.environ, TMPDIR=str(root), FRR_STORE_SUITE_OUT=str(observed)))
    for name in ("semantic", "reopen", "fault-model"):
        gate.require(gate.read(observed / f"{name}.json")["schema"] == f"frr.store.{name}/1",
                     f"missing native output {name}")
    cuts = root / "cuts"
    gate.run(["bash", REPO / "e2e/m0_store_crash_cuts.sh"], cwd=REPO, check=True,
                   env=dict(os.environ, TMPDIR=str(root), E2E_RUN_DIR=str(cuts),
                            E2E_RUN_ID="suite-cuts", E2E_PLANT=""))
    run = gate.read(cuts / "validate_log.json")
    gate.require(run["exit_code"] == 0 and run["records"][-1]["passed"] == 6,
                 "the process controls did not run")
    for cut in CUTS:
        path = cuts / f"{cut}.json"
        gate.require(gate.read(path)["cut"] == cut, f"missing process cut {cut}")
        gate.write(observed / path.name, path.read_bytes())
    bench = os.environ["FRR_BENCH_BIN"]
    gate.run([bench, "run", "--workload", "native-backlog",
                    "--allocation", "unpinned", "--out", root / "backlog"], check=True)
    path = root / "backlog/receipt.json"
    gate.run([bench, "validate", path], check=True)
    gate.write(observed / "backlog.json", path.read_bytes())


def prepare(root):
    """Require a new directory. Never touch an existing delivery tree."""
    root.mkdir()
    reports = root / "checks"
    reports.mkdir()
    collect(root)
    clean = REPO / "xtask/fixtures/ledger/clean"
    shutil.copytree(clean / gate.LEDGER, root / gate.LEDGER)
    shutil.copytree(REPO / gate.LEDGER / "_template", root / gate.LEDGER / "_template")
    shutil.copytree(clean / gate.KEY_FILE.parent, root / gate.KEY_FILE.parent)
    gate.write(root / gate.KEY_FILE, (REPO / gate.KEY_FILE).read_bytes())
    (root / gate.GATES).mkdir()

    def index(path):
        report = gate.registry(root, reports / f"{path.name}.report.json", path)
        gate.require(not report["violations"], f"{path} was refused {report['details']}")

    def digest_receipt(name, files):
        path = gate.LEDGER / "receipts" / gate.FILER / f"{DATE}-{name}.json"
        artifacts = [dict(path=f"observations/{f}.json",
                          sha256=gate.digest(root / f"observations/{f}.json")) for f in files]
        gate.write(root / path, gate.encode(dict(
            bead=gate.FILER, kind="digest", date=DATE, commit="b" * 40, lane=MEASURE,
            runner=None, run_dir_digest=None, tests=[], summary=None, artifacts=artifacts)))
        index(path)
        return path

    # Explicit fixture identities prevent a scratch run being mistaken
    # for a reviewed filing. INT and PERF never share an envelope.
    semantic = digest_receipt("cases", ["semantic"])
    crash = digest_receipt("cuts", [*CUTS, "fault-model"])
    reopen = digest_receipt("reopen", ["reopen"])
    backlog = digest_receipt("backlog", ["backlog"])
    sources = {"suite-parity": [semantic], "isolation": [semantic], "crash-cuts": [semantic, crash],
               "reopen": [reopen], "backlog": [backlog]}
    for key in gate.KEYS:
        report = reports / f"{key}.json"
        path = gate.GATES / f"{DATE}-{key}.md"
        gate.run([gate.XTASK, "gate-record", gate.GATE, "--key", key, "--repo", root,
                        "--receipts", *sources[key], "--report", report, "--write", path,
                        "--reviewer", "fixture-reviewer"], check=True)
        decision = gate.read(report)
        gate.require(decision["verdict"] == "pass", f"{key} failed {decision}")
        index(path)
    gate.filing(root)
    print("Five isolated decisions from the observed driver controls. No live filing.")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--prepare":
        prepare(Path(sys.argv[2]).resolve())
    else:
        unittest.main(verbosity=2)
