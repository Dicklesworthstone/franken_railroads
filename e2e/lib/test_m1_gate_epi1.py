"""BD-0071 filing controls. All claims, receipts and dates here are fixtures."""
from collections import defaultdict
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("epi", HERE / "m1_gate_epi1.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
COMMIT = "a" * 40
DATE = "2026-12-28"
RULES = {r["id"]: r for r in tomllib.loads(
    (g.REPO / "crates/frr-harness/mutations/registry.toml").read_text())["mutant"]}
FIXTURES = {r["id"]: r["digest"] for r in tomllib.loads(
    (g.REPO / "fixtures/permanent/MANIFEST.toml").read_text())["fixture"]}
SCHEMA = g.LEDGER / "_template/receipt.schema.json"


def output(names, plant=None):
    special = "train_speed_and_withheld_hours"
    count = len(names)
    lines = [f"running {count} test" + ("s" if count != 1 else "")]
    for name in names:
        lines.append(f"test {name} ... " + ("FAILED" if plant and name == special else "ok"))
    failed = int(bool(plant))
    if plant:
        lines.extend(["failures:", f"---- {special} stdout ----", f"MUTANT_ACTIVATED: {plant}",
                      "failures:", special])
    status = "FAILED" if plant else "ok"
    lines.append(f"test result: {status}. {count-failed} passed; {failed} failed; "
                 "0 ignored; 0 measured; 0 filtered out;")
    return ("\n".join(lines) + "\n").encode()


def producer(root, row, scope, number, arm, plant):
    bead, group = g.PRODUCERS.get(number, ("BD-0070", "epi_suite"))
    date = f"2026-12-{2*number+int(arm):02d}"
    arch, os_name = ("aarch64", "macos") if arm else ("x86_64", "linux")
    name = str(g.LEDGER / "receipts" / bead / f"{date}-{group}.json")
    artifacts, tests, controls, mutants = [], [], {}, []
    suites = defaultdict(set)
    for test in row["tests"]:
        suite, case = test.split("::", 1)
        suites[suite].add(case)

    def artifact(role, data, exit_code=0):
        path = f"docs/evidence/{bead}/{date}/{len(artifacts)}.txt"
        g.write(root / path, data)
        artifacts.append(dict(role=role, path=path, sha256=g.digest(data), exit_code=exit_code))

    for mid in row["mutations"]:
        rule = RULES[mid]
        suite = rule["test"]
        suites[suite].update(rule["kills"])
        controls[suite] = dict(package=rule["package"], test=suite, ok=True, exit_code=0, reason=None)
        mutants.append(dict(rule, failed=rule["kills"], activation=1, verdict="Killed", exit_code=101, reason=None))
    for suite, members in suites.items():
        cases = sorted(members)
        tests.extend(dict(name=f"{suite}::{c}", verdict="pass") for c in cases)
        artifact("list:" + suite, "".join(f"{c}: test\n" for c in cases).encode())
        artifact("stdout:" + suite, output(cases))
        if suite == "po_epi_10":
            for m in mutants:
                if m["test"] == "reduce":
                    artifact("case9:" + m["id"], output(cases, m["id"]), 101)
    fixtures = {f: FIXTURES[f] for f in row["fixtures"]}
    s = dict(po=row["id"], scope_sha256=scope, fixtures=fixtures, profile="debug",
             selected=len(tests), attempted=len(tests), passed=len(tests), skipped=0, failed=0)
    if number == 2:
        s["confirmed_actor_leak"] = "joint-yard" if plant in ("fired", "no-event", "wrong-projection") else None
    if arm and number == 1:
        if plant == "fixture":
            fixtures["gauge"] = "d" * 64
        elif plant == "skipped":
            s.update(skipped=1, passed=len(tests)-1)
        elif plant == "control":
            controls[mutants[0]["test"]]["ok"] = False
        elif plant == "wrong-check":
            mutants[0]["failed"] = ["unrelated_panic"]
        elif plant == "inactive":
            mutants[0]["activation"] = 0
        elif plant in ("InvalidRun", "Survived"):
            mutants[0]["verdict"] = plant
    mutation = dict(schema="frr-mutation-report/1", host=dict(arch=arch, os=os_name), commit=COMMIT,
                    baselines=list(controls.values()), mutants=mutants,
                    summary=dict(registered=len(RULES), killed=len(mutants), survived=0, invalid_run=0))
    artifact("mutations", g.encode(mutation))
    raw = g.encode(dict(bead=bead, date=date, kind="unit_tests", commit=COMMIT,
                        lane=f"{arch}-{os_name}", runner=None, run_dir_digest=None,
                        tests=tests, artifacts=artifacts, summary=s, basis="isolated-test-only"))
    g.write(root / name, raw)
    return name, {scope, g.digest(raw), *("blake3:" + h for h in fixtures.values())}


def record(root, key, links, inputs, plant):
    gate = g.KILL if key == g.KILL_KEY else g.GATE
    spec_hash = g.declared(g.REPO, gate)["spec"]
    fields = dict(gate=gate, date=DATE, owner_row=spec_hash, spec=spec_hash, check=key,
                  kind="Integrity", measured_by="Fixture", commit=COMMIT, reviewer="FixtureReviewer",
                  filer=g.FILER, evidence_links=links, inputs=sorted(inputs))
    if key == "temporal":
        fields["open_epi_1"] = "open validity"
        if plant == "stale":
            fields["spec"] = g.digest(b"obsolete")
        if plant == "build":
            fields["commit"] = "b" * 40
    if key == "identity":
        fields["native_continuation"] = "BD-0206 M2 GATE-REG-2"
    if key == "nl" and plant == "attribution":
        fields["filer"] = "BD-0070"
    if key == "forecast-ledger" and plant in ("snake", "undeclared"):
        fields["check"] = "forecast_ledger" if plant == "snake" else "forecast-gap"
    header = "".join(f"{key} = {json.dumps(v)}\n" for key, v in fields.items())
    proof = g.digest(g.read(root, links[0]))
    if plant == "digest" and key == "temporal":
        proof = g.digest(b"wrong")
    count = 0 if plant == "bad-denominator" and key == "temporal" else len(links)
    measured = 0 if plant == "bad-measurement" and key == "mutants" else len(links)
    verdict = '"Pass"'
    if plant in ("fired", "no-event", "wrong-projection"):
        if key == "wall":
            verdict = '"Fail"'
        if gate == g.KILL:
            verdict = '{ KillFired = { fallback = "delivered-report" } }'
    raw = f'''+++
{header}verdict = {verdict}
[scope]
Profile = "M1/Gauge"
Support = "fixed-receipts"
[execution]
tool = "fixture"
result = "fixture"
[evidence]
path = "{links[0]}"
sha256 = "{proof}"
[denominator]
unit = "receipts"
count = {count}
dependence_unit = "host"
[[measured]]
name = "receipts"
value = "{measured}"
+++
Fixture only.
'''
    path = str(g.LEDGER / "gates" / gate / f"{DATE}-{fields['check']}.md")
    g.write(root / path, raw.encode())
    return path


def prepare(root, scopes, plant=""):
    registry = g.read(g.REPO, g.REGISTRY).decode()
    rows = {r["id"]: r for r in tomllib.loads(registry)["obligation"]}
    links, inputs, names = {}, {}, set()
    g.write(root / SCHEMA, g.read(g.REPO, SCHEMA))
    for gate in (g.GATE, g.KILL):
        raw = g.read(g.REPO, g.key_file(gate))
        if plant == "stripped" and gate == g.GATE:
            raw = re.sub(rb"\[keys\.nl\].*?(?=\[keys\.)", b"", raw, flags=re.S)
        g.write(root / g.key_file(gate), raw)
    for key, number in g.POS.items():
        po = f"PO-EPI-{number}"
        links[key], inputs[key] = [], set()
        for arm in (False, True):
            name, bindings = producer(root, rows[po], scopes[po], number, arm, plant)
            links[key].append(name)
            inputs[key].update(bindings)
            names.add(name)
    # Only this fixture registry selects the isolated test inputs.
    parts = registry.split("\n[[obligation]]")
    for i, text in enumerate(parts[1:], 1):
        row = tomllib.loads(text)
        key = next((k for k, n in g.POS.items() if row["id"] == f"PO-EPI-{n}"), None)
        status = 'status = "pending"'
        if key:
            status = 'status = "evidenced"\nreceipts = ' + json.dumps(links[key])
        parts[i] = re.sub(r'^(status|receipts) = .*$', "", text, flags=re.M) + status + "\n\n"
    g.write(root / g.REGISTRY, "\n[[obligation]]".join(parts).encode())
    links["mutants"] = sorted(names)
    inputs["mutants"] = set.union(*inputs.values())
    links[g.KILL_KEY], inputs[g.KILL_KEY] = links["wall"], inputs["wall"]
    for key in (*g.KEYS, g.KILL_KEY):
        names.add(record(root, key, links[key], inputs[key], plant))
    if plant in ("fired", "wrong-projection"):
        path = f"docs/delivery/events/{DATE}-kill-epi-1-fired.md"
        event = dict(gate=g.KILL, date=DATE, event="KillFired", filer=g.FILER,
                     reviewer="FixtureReviewer", evidence_links=links["wall"], fallback="delivered-report",
                     removed_projection="joint-yard", consequence="removed joint-yard from actor use",
                     reinstatement="replacement passes twin replay")
        if plant == "wrong-projection":
            event["removed_projection"] = "other-yard"
        fields = "".join(f"{k} = {json.dumps(v)}\n" for k, v in event.items())
        g.write(root / path, f"+++\n{fields}+++\nFixture only.\n".encode())
        names.add(path)
    g.fixture_index(root, names)
    return g.Ledger(root)


class LedgerFixtures:
    native = False

    @classmethod
    def setUpClass(cls):
        cls.scratch = Path(tempfile.mkdtemp(prefix="epi1-", dir=os.environ.get("RUNNER_TEMP"))).resolve()
        if cls.native and os.environ.get("FRR_PROOF_BIN"):
            check = [os.environ["FRR_PROOF_BIN"], "audit", g.REPO, g.REPO, COMMIT]
            cls.scopes = json.loads(subprocess.check_output(check, timeout=180))["scopes"]
        else:
            # Only the file checks can use fixture scopes. The native audit
            # requires the scopes returned by the proof executable.
            cls.scopes = {f"PO-EPI-{n}": g.digest(str(n).encode()) for n in g.POS.values()}
        cls.clean = cls.fixture("")

    @classmethod
    def fixture(cls, plant):
        return prepare(cls.scratch / (plant or "control-ledger"), cls.scopes, plant)


class LedgerChecks(LedgerFixtures, unittest.TestCase):
    """Read the real gate keys and fixture index without invoking native tools."""

    def test_linked_receipts(self):
        for key in g.KEYS:
            with self.subTest(key=key):
                _, record, links = g.check_record(self.clean, key, COMMIT)
                expected = 2 * len(g.POS) if key == "mutants" else 2
                self.assertEqual(len(links), expected)
                self.assertEqual(record["denominator"]["count"], expected)
                self.assertEqual({r["lane"] for r in links.values()}, {"x86_64-linux", "aarch64-macos"})

    def test_receipt_totals_match_index(self):
        for plant, key, category in (("bad-denominator", "temporal", "denominator"),
                                     ("bad-measurement", "mutants", "measurement")):
            with self.subTest(plant=plant), self.assertRaisesRegex(ValueError, category):
                g.check_record(self.fixture(plant), key, COMMIT)

    def test_receipt_units_and_exact_values(self):
        _, record = self.clean.record("temporal")
        record["measured"] = [{"unit": "receipts", "name": "linked", "value": "4 / 2"},
                              {"unit": "fixtures", "name": "selected", "value": "37"}]
        record["denominator"] = {"unit": "fixtures", "count": 37, "dependence_unit": "family"}
        for value in ("4 / 2", "2.000"):
            record["measured"][0]["value"] = value
            self.assertEqual(len(self.clean.bindings("temporal", record)), 2)
        for value in ("2.00000000000000001", "0/0", "3/2", "2e0", 2.0):
            record["measured"][0]["value"] = value
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "measurement"):
                self.clean.bindings("temporal", record)

    def test_filing_identity(self):
        with self.assertRaisesRegex(ValueError, "wrong build"):
            g.check_record(self.clean, "identity", "b" * 40)
        mixed = g.Ledger(self.clean.root)
        mixed.rows["PO-EPI-1"]["receipts"][1] = mixed.rows["PO-EPI-2"]["receipts"][1]
        with self.assertRaisesRegex(ValueError, "wrong producer, build or PO"):
            g.check_record(mixed, "temporal", COMMIT)

    def test_leak_event_requires_the_projection(self):
        self.assertIsNone(g.kill(self.clean)["event"])
        with self.assertRaisesRegex(ValueError, "missing or inconsistent kill consequence"):
            g.kill(self.fixture("wrong-projection"))


class Filing(LedgerFixtures, unittest.TestCase):
    native = True

    def test_receipts_eligible(self):
        for key in g.KEYS:
            g.check_record(self.clean, key, COMMIT)
        for plant, reason in (("build", "build"), ("digest", "digest")):
            with self.subTest(plant=plant), self.assertRaisesRegex(ValueError, reason):
                g.check_record(self.fixture(plant), "temporal")
        for plant in ("fixture", "skipped"):
            with self.subTest(plant=plant), self.assertRaisesRegex(ValueError, "fixture set|outcomes"):
                g.verified(self.fixture(plant), "temporal")

    def test_mutants_killed(self):
        result = g.verified(self.clean, "mutants")
        registered = {mid for n in g.POS.values() for mid in self.clean.rows[f"PO-EPI-{n}"]["mutations"]}
        self.assertEqual(result["killed"], 2 * len(registered))
        for plant in ("InvalidRun", "Survived", "control", "inactive"):
            with self.subTest(plant=plant), self.assertRaisesRegex(g.Failed, "mutant|control"):
                g.verified(self.fixture(plant), "mutants")

    def test_wrong_scope_rejected(self):
        result = g.decisions(self.clean, self.scratch / "scope", "scope")
        self.assertEqual((result["missing"], result["rejected"]), ("identity", 1))

    def test_wrong_check_kill_fails(self):
        with self.assertRaisesRegex(g.Failed, "mut-epi-pub-as-valid"):
            g.verified(self.fixture("wrong-check"), "mutants")

    def test_missing_child_receipt(self):
        result = g.decisions(self.clean, self.scratch / "missing", "missing")
        self.assertEqual(result["missing"], "forecast-ledger")
        self.assertEqual(set(result["decisions"]), {"BD-0111", "M1-exit"})

    def test_superseded_spec(self):
        with self.assertRaisesRegex(ValueError, "spec"):
            g.check_record(self.fixture("stale"), "temporal")

    def test_kill_epi1_record(self):
        self.assertFalse(g.kill(self.clean)["fired"])
        fired = self.fixture("fired")
        self.assertEqual(g.kill(fired)["projection"], "joint-yard")
        self.assertEqual(g.registry(fired.root, fired.root / "registry.json")["details"], [])
        with self.assertRaisesRegex(g.Failed, "actor leak"):
            g.check_record(fired, "wall")
        with self.assertRaisesRegex(FileNotFoundError, "kill-epi-1-fired.md"):
            g.kill(self.fixture("no-event"))

    def violation(self, plant, name, rule):
        ledger = self.fixture(plant)
        problems = g.registry(ledger.root, ledger.root / "ledger.json")["details"]
        self.assertTrue(any(d["rule"] == "ledger/" + rule and d["path"].endswith(name + ".md")
                            for d in problems), problems)
        return ledger

    def test_undeclared_key_rejected(self):
        for variant, name, rule in (("snake", "forecast_ledger", "path-shape"),
                                    ("undeclared", "forecast-gap", "undeclared-key")):
            with self.subTest(plant=variant), self.assertRaisesRegex(ValueError, "missing .*forecast-ledger"):
                g.check_record(self.violation(variant, name, rule), "forecast-ledger")

    def test_key_files_declare_own_keys(self):
        self.assertEqual(g.registry(self.clean.root, self.scratch / "clean.json")["details"], [])
        self.violation("stripped", "nl", "undeclared-key")
        self.violation("attribution", "nl", "wrong-filer")
        failed = g.registry(g.REPO, self.scratch / "actual.json")["details"]
        self.assertFalse([d for d in failed if g.GATE in d["path"] or g.KILL in d["path"]], failed)

    def test_paired_uses_and_wrong_filer(self):
        result = g.decisions(self.clean, self.scratch / "paired", "positive")
        self.assertEqual(len(result["selected"]), 8)
        trial = self.scratch / "attributed"
        names, _ = g.isolated(self.clean, trial, "filer")
        check = g.registry(trial, trial / "wrong.json")
        self.assertEqual((check["violations"], check["wrong_filers"]), (1, 1))
        self.assertEqual(check["details"][0]["path"], names["forecast-ledger"])

    def test_artifact_script(self):
        env = dict(os.environ, E2E_OUT_ROOT=str(self.scratch), E2E_RUN_ID="isolated")
        script = HERE.parent / "m1_gate_epi1.sh"
        subprocess.run(["bash", script, "--fixture", self.clean.root], env=env, check=True, timeout=300)
        run = self.scratch / script.stem / "isolated"
        report = json.loads((run / "validate_log.json").read_bytes())
        last = report["records"][-1]
        self.assertEqual((last["denominator"], last["passed"], last["unexecuted"]), (15, 15, 0))
        self.assertTrue(report["verdict"]["met"])
        for step in ("temporal", "mutants", "consumers", "ledger", "wrong-filer"):
            self.assertEqual(json.loads((run / f"{step}.json").read_bytes())["basis"], "isolated-test-only")


if __name__ == "__main__":
    if len(sys.argv) == 1:
        required = ("XTASK_BIN", "FRR_HARNESS_BIN", "FRR_PROOF_BIN")
        missing = [key for key in required if not shutil.which(os.environ.get(key, ""))]
        if missing:
            sys.exit("Full Gauge replay needs executables for " + ", ".join(missing)
                     + ". Use LedgerChecks for the ledger-only tests.")
    unittest.main(verbosity=2)
