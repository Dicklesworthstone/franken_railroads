"""Offline contract checks. None of these tests performs DNS or HTTP."""
import copy
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fetch_split as split


if "FRR_REBUILD_VERIFY_DIR" in os.environ:
    class Cab(unittest.TestCase):
        def test_redirects_change_exactly_one_of_the_staged_objects(self):
            base = Path(os.environ["FRR_REBUILD_VERIFY_DIR"]).resolve()
            split.stage(base)
            paths = {p.relative_to(base) for p in (base / "store").glob("*/*/*/*")}
            self.assertEqual({p.parts[-2] for p in paths}, set(split.inventory())
                             | set(split.catalog()["roadbed"]))
            workbook = split.read(split.INGEST / "SRC-US-032/1.0/snapshots.json")["input"]
            pin = Path("store/open/raw") / workbook["snapshot"] / workbook["blob"]
            for step in split.CONTROLS:
                root = base / step
                self.assertEqual({p.relative_to(root) for p in (root / "store").glob("*/*/*/*")},
                                 paths)
                self.assertEqual({p for p in paths if (root / p).is_symlink()}, {pin})
                for p in paths - {pin}:
                    self.assertEqual((root / p).read_bytes(), (base / p).read_bytes())
            print(f"REBUILD {len(paths)} objects per store, one redirect per control")

            for name, args in [(split.GOLDEN, ["golden"]),
                               (split.REGION, ["roadbed-s1", "--region", "IA"])]:
                line = subprocess.check_output(
                    [os.environ["FRR_REBUILD_BIN"], "--robot", "src", "interpret", "--rebuild",
                     "--offline", "--scope", *args], cwd=base, env={"LANG": "C"})
                self.assertEqual(line.count(b"\n"), 1)
                report = json.loads(line)
                self.assertEqual(report["event"], "frr.src.interpret/1")
                self.assertIsNone(report.get("refusal"))
                items = split.verify_artifacts(name, report["data"], split.inventory(),
                                               split.read(split.IOWA))
                print("REBUILD", name, len(items), report["data"]["snapshot_digest"])


class FetchSplit(unittest.TestCase):
    def test_sandbox_dns_selfcheck(self):
        names = []

        def resolves(host, port):
            names.append((host, port))
            return [(socket.AF_INET, socket.SOCK_STREAM, 0, "", ("192.0.2.1", port))]

        def denied(*_):
            raise socket.gaierror(socket.EAI_NONAME, "no address")

        skipped = split.dns(False, resolves)
        self.assertEqual(skipped["status"], "NotRun")
        self.assertIsNone(skipped["resolved"])
        self.assertFalse(names)
        failed = split.dns(True, resolves)
        self.assertEqual(failed["status"], "NotRun")
        self.assertTrue(failed["resolved"])
        self.assertIn("DNS", failed["cause"])
        self.assertEqual(names, [("www.stb.gov", 443)])
        self.assertEqual(split.dns(True, denied), {"status": "Isolated", "resolved": False})
        print("Refused a missing sandbox and a successful lookup, checked negative resolution")

    def test_plan_checks_all_registered_inputs_and_both_failures(self):
        plan = split.plan("live", "cache")
        self.assertEqual(plan["bead"], "BD-0034")
        steps = plan["steps"]
        self.assertEqual([s["step"] for s in steps], [
            "audit.closure", "sandbox.dns_fails", "rebuild.golden", "rebuild.roadbed_s1_iowa",
            "refusal.live_fetch", "refusal.second_registry", "artifact.po_src_5_receipt"])
        self.assertTrue(all(s["required"] for s in steps))
        self.assertIn("violations == 0", steps[0]["predicate"])
        for root in split.ROOTS:
            self.assertIn(f"crates.{root}.status", steps[0]["predicate"])
        self.assertIn("resolved == false", steps[1]["predicate"])
        self.assertEqual([s["expected_exit"] for s in steps[2:-1]], [0, 0, 4, 8])
        self.assertEqual([s["expected_refusal"] for s in steps[4:6]], ["live", "cache"])
        for step in steps[2:4]:
            self.assertEqual(step["fixture_id"], "snapshot")
            value = split.SET_DIGESTS[step["step"]]
            self.assertEqual(step["expected_digest"], "blake3:" + value)
            self.assertIn(f'data.snapshot_digest == "{value}"', step["predicate"])
        self.assertTrue(all(s["fixture_id"] == "artifact:sandbox.dns_fails" for s in steps[4:6]))
        self.assertEqual(steps[2]["predicate"].count(".equal == true"), len(split.inventory()))
        self.assertEqual(len(split.catalog()["roadbed"]), 2)
        print("Seven required steps include every table, five roots and two distinct refusals")

    def test_only_active_unambiguous_rebuild_controls_can_qualify(self):
        # Test rows exercise lookup only. No production rule reads codes from this file.
        row = dict(code=699, contexts=["BD-0034"], family="GymProtocol", exit=4, status="active")
        cache = dict(row, code=599, family="Integrity", exit=8)
        self.assertEqual(split.control_codes([cache, row]), ("RC-699", "RC-599"))
        for wrong in (dict(row, contexts=["BD-0053"]), dict(row, status="retired"),
                      dict(row, family="Integrity"), dict(row, exit=6)):
            self.assertEqual(split.control_codes([cache, wrong]), (None, "RC-599"))
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            split.control_codes([row, dict(row, code=698), cache])
        print("A different refusal with an identical exit cannot qualify the plant")

    def test_iowa_evidence_must_match_its_independent_census(self):
        # Exercise the evidence reader with a deliberately tiny record.
        # Only the Rust integration test and the live runner build a carrier.
        census = split.read(split.IOWA)
        ids = split.catalog()["roadbed"]
        digest = census["carrier_root"]
        detail = dict(arcs=4797, endpoints=3868, links=4042, source_mm=8_321_359_325,
                      covered_mm=8_321_359_325, coherence=None, synthetic=False,
                      lines="5"*64, nodes="6"*64)
        sample = dict(scope="roadbed-s1", verb="src.interpret", admitted=False,
                      offline=True, region="IA", snapshot_set=ids,
                      snapshot_digest=split.SET_DIGESTS[split.REGION],
                      artifacts=[dict(name="roadbed-s1.IA", equal=True, digest=digest,
                                      expected=digest, detail=detail,
                                      snapshots=[census[k]["input"]["snapshot"]
                                                 for k in ("lines", "nodes")])])

        def verify(data):
            return split.verify_artifacts(split.REGION, data, {}, census)

        self.assertEqual(verify(sample)[0]["digest"], digest)
        for change in [
                lambda d: d["snapshot_set"].pop(),
                lambda d: d["artifacts"][0]["snapshots"].reverse(),
                lambda d: d.update(snapshot_digest="0"*64),
                lambda d: d["artifacts"].clear(),
                lambda d: d.update(admitted=True),
                lambda d: d["artifacts"][0].update(expected="4"*64, digest="4"*64),
                lambda d: d["artifacts"][0]["detail"].update(covered_mm=8_321_359_324),
                lambda d: d["artifacts"][0].update(equal=False),
                lambda d: d["artifacts"][0]["detail"].update(coherence="Coherent")]:
            record = copy.deepcopy(sample)
            change(record)
            with self.assertRaises(ValueError):
                verify(record)
        print("Rejected nine receipt substitutions including equal but foreign digests")

    def test_catalog_is_unique_and_scope_labels_survive(self):
        rows = split.inventory()
        self.assertEqual(len(rows), 23)
        self.assertEqual(sum(row["synthetic"] for row in rows.values()), 2)
        self.assertEqual(sum(row["quarantine"] for row in rows.values()), 1)
        self.assertEqual({r["source"] for r in rows.values() if r["quarantine"]}, {"SRC-US-094"})
        self.assertEqual(len(set(rows) | set(split.catalog()["roadbed"])), 25)
        self.assertIn("SRC-US-022", {r["source"] for r in rows.values()})
        self.assertIn("SRC-US-021", {r["source"] for r in rows.values()})
        print("23 distinct pinned inputs include both Fieldbook tables and one publisher test")


class Capture(unittest.TestCase):
    def check_run(self, run, plant, rc):
        """Qualify a control, an exact dependency plant, or the pre-registration prefix."""
        codes = split.registered_controls()
        self.assertIn(plant, ("", "fetch_dep"))
        self.assertEqual(bool(codes[0]), bool(codes[1]), "partial CV-6 registration")
        pending = not plant and not any(codes)
        self.assertEqual(rc, 2 if plant or pending else 0)
        harness = os.environ["FRR_HARNESS_BIN"]
        check = subprocess.run([harness, "validate-log", run], stdout=subprocess.PIPE, check=False)
        self.assertEqual(check.returncode, rc)
        self.assertEqual(check.stdout, (run / "validate_log.json").read_bytes())
        validation = json.loads(check.stdout)
        spec = split.plan(*codes)["steps"]
        names = [s["step"] for s in spec]
        passed = 0 if plant else 4 if pending else 7
        self.assertEqual(validation["verdict"], dict(
            verdict="Valid", met=rc == 0, unmet_required=names[passed:]))
        self.assertEqual(validation["plan_bead"], "BD-0034")
        self.assertIs(validation["plan_self_test"], False)
        self.assertEqual(validation["plan_plant"], plant or None)
        rows = [json.loads(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
        self.assertEqual(validation["records"], rows)
        for row in rows:
            self.assertEqual((row["run_id"], row["script"]), (run.name, "fetch_interpret_split"))
        summary = rows.pop()
        self.assertEqual([r["step"] for r in rows], names)
        verdicts = ["pass"] * passed + (["fail"] if plant else [])
        remaining = len(names) - len(verdicts)
        self.assertEqual([r["verdict"] for r in rows], verdicts + ["unexecuted"] * remaining)
        self.assertEqual((summary["denominator"], summary["passed"], summary["failed"],
                          summary["skipped"], summary["unexecuted"], summary["faults"],
                          summary["first_failing"]),
                         (7, passed, int(bool(plant)), 0, remaining, 0, names[0] if plant else None))
        for step, row in zip(spec, rows):
            if row["verdict"] == "unexecuted":
                self.assertFalse((run / "steps" / row["step"] / "envelope.json").exists())
            elif row["tag"] == "artifact_step":
                self.assertEqual(row["child_exit"], 3 if plant else 0)
                self.assertEqual(row["object"], step["object"])
                raw = (run / row["object"]).read_bytes()
                self.assertEqual(row["digest"], "sha256:" + hashlib.sha256(raw).hexdigest())
        if plant:
            audit = split.read(run / "audit.json")
            self.assertEqual(audit["violations"], 1)
            hit, = audit["findings"]
            self.assertEqual(hit["location"], "frr-src/fetch")
            self.assertTrue({"frr-ingest", "frr-net"} <= set(hit["paths"]))
            self.assertEqual(split.read(run / "crash_pack/failing_record.json"), rows[0])
        else:
            captures = rows[2:passed if pending else 6]
            raw = b""
            for row in captures:
                self.assertEqual(row["verb"], "src.interpret")
                inputs = split.SET_DIGESTS.get(row["step"])
                self.assertEqual(row["input_digest"], "blake3:" + inputs if inputs else rows[1]["digest"])
                raw += (run / "steps" / row["step"] / "envelope.json").read_bytes()
            observed = subprocess.check_output([harness, "e2e", "cab-digests"], input=raw)
            self.assertEqual(observed.decode().splitlines(), [row["output_digest"] for row in captures])
            if pending:
                self.assertEqual(len(split.checked_rebuilds(run)["artifacts"]), 24)
            else:
                self.assertEqual(split.read(run / "po_src_5.json"), split.receipt(run))
        if rc != 0:
            self.assertFalse(os.path.lexists(run / "po_src_5.json"))
        print("fetch_interpret_split", plant or "control", summary, flush=True)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--check-capture"]:
        _, _, folder, fault, status = sys.argv
        Capture().check_run(Path(folder), fault, int(status))
    else:
        unittest.main(verbosity=2)
