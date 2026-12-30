"""Negative controls for the BD-0086 reader. No test stream here is live evidence."""

import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("proofs", Path(__file__).with_name("micro_table_proofs.py"))
proofs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proofs)


def group(target, failed=()):
    names = proofs.TARGETS[target]
    lines = [f"test {case} ... {'FAILED' if case in failed else 'ok'}" for case in sorted(names)]
    lines.append(f"test result: {'FAILED' if failed else 'ok'}. {len(names)-len(failed)} passed; "
                 f"{len(failed)} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s")
    return "\n".join(lines) + "\n"


def scratch():
    return Path(tempfile.mkdtemp(prefix="micro-reader-", dir=os.environ.get("RUNNER_TEMP")
                                 or os.environ.get("BUILD_SSD")))


def host_files(host, changed=False):
    # Construct parser inputs from the original filing so the controls
    # exercise real field names and byte lengths without building Rust.
    directory = scratch()
    manifest = proofs.read_json(proofs.FILING)["summary"]
    pin = manifest["output_digest"]
    stream = "".join(group(target) for target in proofs.TARGETS)
    stream += "".join(f"SL1_TABLE {host} {i} {pin}\n" for i in range(3))
    baseline = proofs.results("baseline", 0, stream)
    baseline["log_sha256"] = proofs.digest(stream.encode())
    proofs.write(directory / "baseline.json", json.dumps(baseline).encode())
    proofs.write(directory / "baseline.log", stream.encode())
    table = (proofs.ROOT / "artifacts/micro/sl1-t2a" / f"{pin}.bin").read_bytes()
    manifest.update(manifest.pop("producer"))
    manifest["determinism"] = manifest.pop("d_class")
    manifest["canonical_bytes"] = list(table)
    if changed:
        manifest["canonical_bytes"][-1] ^= 1
        manifest["output_digest"] = "5" * 64
    for i in range(3):
        proofs.write(directory / f"compile-{i}.json", json.dumps(manifest).encode())
    return directory


class Reader(unittest.TestCase):
    def test_baseline_is_the_complete_20(self):
        stream = "".join(group(t) for t in proofs.TARGETS)
        self.assertEqual(len(proofs.results("baseline", 0, stream)["cases"]), 20)
        for bad in ("", stream + group("ta7"), stream.replace("0 ignored", "1 ignored"),
                    stream.replace("ta7_constant_force_1e9", "unrelated"),
                    stream + "MUTANT_ACTIVATED: mut-grant-as-origin\n"):
            with self.assertRaises(ValueError):
                proofs.results("baseline", 0, bad)

    def test_every_kill_needs_its_activation_failed_set_and_exit(self):
        for step, (target, feature, expected) in proofs.MUTATIONS.items():
            log = group(target, expected)
            marker = f"MUTANT_ACTIVATED: {feature}\n"
            valid = proofs.results(step, 101, marker + log)
            self.assertEqual(valid["verdict"], "killed")
            others = proofs.TARGETS[target] - expected
            for code, invalid in [(0, marker + log), (101, marker + group(target)),
                                  (101, marker + group(target, others)), (101, log),
                                  (101, marker.rstrip() + "-other\n" + log),
                                  (101, marker + "error: could not compile\n"),
                                  (101, marker + log.replace("0 filtered", "1 filtered"))]:
                with self.subTest(step=step, exit_code=code), self.assertRaises(ValueError):
                    proofs.results(step, code, invalid)

    def test_restore_requires_real_equal_payloads(self):
        table = list(b"frr.micro.run-time.v1\0" + bytes([9]))
        for bad in ([], table[:-1], table + [9]):
            data = dict(warm=table, cold=bad, digest="a" * 64)
            with self.assertRaises(ValueError):
                proofs.restore(scratch(), "SL1_RESTORE " + json.dumps(data))

    def test_foreign_stream_and_tampered_export_are_rejected(self):
        local = host_files(proofs.LINUX)
        with self.assertRaises(ValueError):
            proofs.witness(local, proofs.MAC, "a" * 40)
        report = local / "compile-2.json"
        data = proofs.read_json(report)
        data["canonical_bytes"][0] ^= 1
        report.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            proofs.witness(local, proofs.LINUX, "a" * 40)
        with (local / "baseline.log").open("ab") as log:
            log.write(b"extra bytes\n")
        with self.assertRaises(ValueError):
            proofs.baseline_log(local)

    def test_report_cross_isa_flip_and_require_the_right_revision_and_artifact(self):
        commit = "b" * 40
        local = host_files(proofs.LINUX)
        for changed in (False, True):
            peer = host_files(proofs.MAC, changed=changed)
            data = json.dumps(proofs.witness(peer, proofs.MAC, commit)).encode()
            proofs.write(peer / "peer.json", data)
            pin = proofs.digest(data)
            pair = proofs.compare(local, peer, pin, commit)
            self.assertTrue(pair["filed_matches"])
            self.assertEqual(pair["cross_isa_equal"], not changed)
            for stale, revision in ((pin, "c" * 40), ("0" * 64, commit)):
                with self.assertRaises(ValueError):
                    proofs.compare(local, peer, stale, revision)
            with self.assertRaises(FileNotFoundError):
                proofs.compare(local, scratch(), pin, commit)


if __name__ == "__main__":
    unittest.main()
