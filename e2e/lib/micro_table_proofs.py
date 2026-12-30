"""BD-0086. Run the public T2a contracts and retain their actual child streams."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
FILING = ROOT / "docs/delivery/receipts/BD-0085.3/2026-12-30-sl1_t2a_manifest.json"
TARGETS = {
    "ta7": {
        "ta7_constant_force_1e9",
        "ta7_exponential_approach_1e9",
        "ta7_wrong_grade_sign_caught",
        "balancing_case_11_08",
    },
    "table_determinism": {
        "identical_inputs_identical_digest",
        "overlapping_restrictions_clear_one",
        "overlapping_restrictions_cold_cache_restore",
        "table_revision_event_forward_immutable",
        "replay_never_regenerates_producer",
    },
    "quantization": {
        "quantization_property_fractional_quantum",
        "repeated_row_route_error_reported",
        "mutant_nearest_rounding_fails",
        "sub_quantum_underestimate_fails",
        "delayed_entry_bound_moves",
        "mutant_expected_arrival_fails",
        "mutant_grant_as_origin_fails",
        "mutant_release_at_predicted_clearance_fails",
    },
    "tonnage": {
        "tonnage_two_locos_pass",
        "tonnage_one_isolated_fail",
        "mutant_travel_row_as_rating_fails",
    },
}
MUTATIONS = {
    "grade": ("ta7", "mut-grade-sign-flipped",
              {"ta7_wrong_grade_sign_caught", "balancing_case_11_08"}),
    "nearest": ("quantization", "mut-nearest-rounding-on-bounds",
                {"quantization_property_fractional_quantum"}),
    "expected": ("quantization", "mut-expected-arrival-substitution", {"delayed_entry_bound_moves"}),
    "grant": ("quantization", "mut-grant-as-origin", {"delayed_entry_bound_moves"}),
    "release": ("quantization", "mut-release-at-predicted-clearance", {"delayed_entry_bound_moves"}),
    "travel": ("tonnage", "mut-travel-row-as-rating",
               {"tonnage_one_isolated_fail", "mutant_travel_row_as_rating_fails"}),
}
LINUX = "x86_64 linux"
MAC = "aarch64 macos"


def require(value, reason):
    if not value:
        raise ValueError(reason)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    return json.loads(path.read_bytes())


def write(path, data):
    with path.open("xb") as out:
        out.write(data)


def capture(command, log):
    # Both streams are evidence, including diagnostics from rch and cargo.
    with log.open("xb") as stream:
        child = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
    return child.returncode, log.read_bytes()


def results(step, code, stream):
    """Match complete libtest groups. A build failure cannot kill a mutant."""
    baseline = step == "baseline"
    if baseline:
        groups, mutation, failures = set(TARGETS), None, set()
    else:
        target, mutation, failures = MUTATIONS[step]
        groups = {target}
    require(code == (0 if baseline else 101), f"{step} child exited {code}")
    statuses = {}
    seen = set()
    for line in stream.splitlines():
        row = re.fullmatch(r"test (\w+) \.\.\. (ok|FAILED)", line)
        if row:
            name, status = row.groups()
            require(name not in statuses, f"duplicate case {name}")
            statuses[name] = status
        elif line.startswith("test result:"):
            matches = [g for g in groups if TARGETS[g] == statuses.keys()]
            require(len(matches) == 1 and matches[0] not in seen,
                    f"unexpected case group {sorted(statuses)}")
            seen.add(matches[0])
            failed = {k for k, v in statuses.items() if v == "FAILED"}
            require(failed == failures, f"{step} failed {sorted(failed)}, expected {sorted(failures)}")
            expected = (f"test result: {'FAILED' if failed else 'ok'}. "
                        f"{len(statuses)-len(failed)} passed; {len(failed)} failed; "
                        "0 ignored; 0 measured; 0 filtered out;")
            require(line.startswith(expected), f"invalid libtest counts: {line}")
            statuses.clear()
    require(not statuses and seen == groups, f"incomplete {step}: {seen}")
    evidence = re.findall(r"^MUTANT_ACTIVATED: (\S+)", stream, re.M)
    require(set(evidence) == (set() if baseline else {mutation}), f"{step} activation mismatch")
    names = set().union(*(TARGETS[g] for g in seen))
    return dict(cargo_exit=code, cases=sorted(names), failures=sorted(failures),
                activations=len(evidence), mutation=mutation, verdict="passed" if baseline else "killed")


def run_tests(directory, step):
    command = ["rch", "exec", "--", "cargo", "test", "--locked", "-p", "frr-micro",
               "--color", "never", "--no-fail-fast"]
    if step == "baseline":
        for target in TARGETS:
            command += ["--test", target]
    else:
        target, feature, _ = MUTATIONS[step]
        command += ["--test", target, "--features", feature]
    command += ["--", "--show-output", "--test-threads=1"]
    code, raw = capture(command, directory / f"{step}.log")
    return dict(results(step, code, raw.decode()), log_sha256=digest(raw))


def baseline_log(directory):
    report = read_json(directory / "baseline.json")
    raw = (directory / "baseline.log").read_bytes()
    text = raw.decode()
    require(report == dict(results("baseline", report["cargo_exit"], text),
                           log_sha256=digest(raw)), "baseline report or stream changed")
    return text


def restore(directory, stream):
    data, = [json.loads(line.removeprefix("SL1_RESTORE ")) for line in stream.splitlines()
             if line.startswith("SL1_RESTORE ")]
    for key in ("warm", "cold"):
        write(directory / f"{key}.bin", bytes(data[key]))
    warm, cold = ((directory / f"{key}.bin").read_bytes() for key in ("warm", "cold"))
    require(warm.startswith(b"frr.micro.run-time.v1\0") and warm == cold,
            "cold restore changed the table bytes")
    require(re.fullmatch("[0-9a-f]{64}", data["digest"]), "invalid restored table digest")
    return dict(warm=digest(warm), cold=digest(cold), bytes=len(warm), table=data["digest"])


def compile_three(directory, xtask):
    for i in range(3):
        log = directory / f"compile-{i}.json"
        with log.open("xb") as report:
            subprocess.run([xtask, "micro-t2a", "--export"], cwd=ROOT, check=True, stdout=report)


def witness(directory, host, revision):
    """Re-read the primary outputs on both hosts. D2 is per backend."""
    filing = read_json(FILING)["summary"]
    pin = filing["output_digest"]
    filed = (ROOT / "artifacts/micro/sl1-t2a" / f"{pin}.bin").read_bytes()
    baseline = baseline_log(directory)
    turns = [line for line in baseline.splitlines() if line.startswith("SL1_TABLE ")]
    require(turns == [f"SL1_TABLE {host} {i} {pin}" for i in range(3)],
            f"missing or wrong insertion-order checks for {host}")
    required = {k: filing[k] for k in ("world", "infra", "family", "layout", "rows", "bounds",
                                       "tonnage", "quantum_ms", "bytes", "fuel_basis", "fuel_card")}
    producer = dict(filing["producer"])
    producer["determinism"] = producer.pop("d_class")
    required.update(producer)
    reports = []
    for i in range(3):
        raw = (directory / f"compile-{i}.json").read_bytes()
        result = json.loads(raw)
        for key, value in required.items():
            require(result[key] == value, f"{host} run {i} changed {key}")
        address = result["output_digest"]
        require(re.fullmatch("[a-f0-9]{64}", address), "invalid compiled table digest")
        data = bytes(result["canonical_bytes"])
        require(len(data) == len(filed) == required["bytes"], "wrong table length")
        require((data == filed) == (address == pin), "contradictory filed and compiled addresses")
        if i == 0:
            first, expected = data, address
        require((data, address) == (first, expected), f"{host} compile {i} differs")
        reports.append(digest(raw))
    return dict(host=host, revision=revision, pin=pin, output_digest=expected, sha256=digest(first),
                compiler=required["code_rev"], runs=reports, baseline=digest(baseline.encode()))


def compare(directory, peer, peer_sha, revision):
    local = witness(directory, LINUX, revision)
    raw = (peer / "peer.json").read_bytes()
    require(digest(raw) == peer_sha, "different peer artifact")
    other = json.loads(raw)
    require(other == witness(peer, MAC, revision), "peer revision, binaries or tests changed")
    # The filing is x86_64 Linux. Require that repeat, report the D2 pair
    # separately so even a reproducible cross-host difference is visible.
    return dict(linux=local, macos=other, peer_sha256=peer_sha,
                filed_matches=local["output_digest"] == local["pin"],
                cross_isa_equal=local["output_digest"] == other["output_digest"]
                                and local["sha256"] == other["sha256"])


def checkout():
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    require(head == os.environ.get("GITHUB_SHA", head), "the workflow commit changed")
    subprocess.run(["git", "diff", "--quiet", "HEAD", "--", "Cargo.toml", "Cargo.lock",
                    "crates/frr-micro", "crates/frr-gen", "xtask", "artifacts/micro/sl1-t2a",
                    str(FILING.relative_to(ROOT))], cwd=ROOT, check=True)
    return head


def produce(directory, step, xtask):
    if step == "baseline":
        return run_tests(directory, step)
    stream = baseline_log(directory)
    if step == "restore":
        return restore(directory, stream)
    if step in MUTATIONS:
        return run_tests(directory, step)
    require(step in ("peer", "repeat"), f"unknown step {step}")
    revision = checkout()
    compile_three(directory, xtask)
    if step == "peer":
        return witness(directory, MAC, revision)
    return compare(directory, Path(os.environ["FRR_MICRO_PEER"]),
                   os.environ["FRR_MICRO_PEER_SHA256"], revision)


def main():
    step, dest, xtask = sys.argv[1:]
    directory = Path(dest)
    if step == "peer":
        directory.mkdir(parents=True, exist_ok=False)
        write(directory / "baseline.json", json.dumps(run_tests(directory, "baseline")).encode())
    try:
        report = produce(directory, step, xtask)
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError) as error:
        print(f"{step}: {error}", file=sys.stderr)
        write(directory / f"{step}.json", json.dumps(dict(verdict="invalid", reason=str(error))).encode())
        return 2
    data = json.dumps(report, sort_keys=True).encode()
    write(directory / f"{step}.json", data)
    if step == "peer":
        print(digest(data))
    return 0


if __name__ == "__main__":
    sys.exit(main())
