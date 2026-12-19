"""BD-0057. Each step runs inside the shared runner's fresh run directory."""

import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
ALLOCATION = os.environ.get("BENCH_ALLOCATION", "")
PLANT = os.environ.get("E2E_PLANT", "")
WORLDS = {"subdivision": (40, 3800), "region": (10527, 1000000), "continental": (62106, 5900000)}
STEPS = dict(build="build_sha256 != null", allocation="pinned == true",
             workloads="count == 3", queue="count == 3", potency="within_band == true",
             alternatives="count == 6", receipt="count == 9")


def plan():
    steps = [dict(step=name, kind="artifact_step", required=True, object=name + ".json",
                  predicate="child_exit == 0 && ok == true && " + extra)
             for name, extra in STEPS.items()]
    return dict(bead="BD-0057", steps=steps, breakdown=dict(
        allocation=ALLOCATION, label="HYPOTHESIS", seed=5701633, worlds=WORLDS, plant=PLANT))


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def read(name):
    return json.loads(Path(name + ".json").read_bytes())


def sha(path):
    with open(path, "rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def build():
    # Use the binary actually returned by Cargo. No fallback to an old build
    # in a default target directory if the worker didn't transfer its outputs.
    cmd = ["rch", "exec", "--", "cargo", "build", "--release", "--locked",
           "-p", "frr-bench", "--bin", "frr-bench", "--message-format=json-render-diagnostics"]
    with open("build.stdout", "wb") as stdout:
        subprocess.run(cmd, cwd=ROOT, stdout=stdout, check=True)
    outputs = []
    for line in Path("build.stdout").read_text().splitlines():
        if line.startswith("{"):
            event = json.loads(line)
            if event.get("reason") == "compiler-artifact" and event["target"]["name"] == "frr-bench" and event.get("executable"):
                outputs.append(event["executable"])
    require(len(outputs) == 1, f"expected one Cargo executable, got {outputs}")
    binary = Path(outputs[0])
    require(binary.is_absolute() and os.access(binary, os.X_OK), f"missing returned build {binary}")
    return dict(command=cmd, binary=str(binary), build_sha256=sha(binary))


def check_host(row):
    host = row["host"]
    require(host["declared"] == ALLOCATION == "cores=" + str(host["applied_affinity"]) and
            host["pinning"] == "Enforced" and
            host["applied_affinity"] and host["scheduled_cores"] > 0 and host["host"] != "unknown-host",
            f"missing or unverified scheduled allocation {host}")
    samples = row["load_milli"]
    require(len(samples) >= 2 and all(type(s) is int and s >= 0 for s in samples), "missing host load")
    contended = max(samples) > host["scheduled_cores"] * 1000
    require(row["host_contended"] is contended, "contention mismatch")


def invoke(*args):
    artifact = read("build")
    binary = artifact["binary"]
    require(sha(binary) == artifact["build_sha256"], "benchmark executable changed")
    with open("-".join(args) + ".stdout", "wb") as stdout:
        subprocess.run([binary, "spike", ALLOCATION, *args], stdout=stdout, check=True)
    row = json.loads(Path("-".join(args) + ".stdout").read_bytes())
    require(row["schema"] == "frr.t-kern-1.spike/1" and row["debug_assertions"] is False and
            row["label"] == "HYPOTHESIS" and row["reality"] == "no-claim", "wrong profile or schema")
    if PLANT == "missing-allocation":
        row["host"]["pinning"] = "None"
    check_host(row)
    if args != ("host",):
        require(row["host"] == read("allocation")["capture"]["host"], "changed host or affinity")
    return row


def check_cards(rows):
    require([r["card"]["name"] for r in rows] == list(WORLDS), "changed world roster")
    digests = {}
    for row in rows:
        card = row["card"]
        name = card["name"]
        trains, total = WORLDS[name]
        require(card["trains"] == trains and card["events"] == row["generated"] == total and
                card["seed"] == 5701633 and len(row["phase_counts"]) == 9 and
                min(row["phase_counts"]) > 0 and sum(row["phase_counts"]) == total,
                f"wrong workload counts for {name}")
        digest = row["workload_digest"]
        require(len(digest) == 64 and len(bytes.fromhex(digest)) == 32, f"bad digest for {name}")
        digests[name] = digest
    require(len(set(digests.values())) == 3, "duplicate workload digest")
    return digests


def cards():
    capture = invoke("cards")
    rows = capture["result"]["workloads"]
    if PLANT == "missing-digest":
        rows[0].pop("workload_digest")
    return dict(capture=capture, digests=check_cards(rows), count=len(rows))


def check_spin(data):
    pairs = data["pairs"]
    require(len(pairs) == 9 and data["events"] == 3800, "calibration sample count")
    deltas = []
    for i, pair in enumerate(pairs):
        diff = pair["spin_ns"] - pair["null_ns"]
        delta = (1 if diff >= 0 else -1) * (abs(diff) * 1000 // data["events"])
        require(pair["spin_first"] is bool(i % 2) and pair["delta_ps"] == delta, "wrong calibration pair")
        deltas.append(delta)
    median = sorted(deltas)[4]
    return data["within_band"] is True and 800000 <= median == data["median_delta_ps"] <= 1200000


def potency():
    capture = invoke("calibrate")
    data = capture["result"]
    require(data["workload_digest"] == read("workloads")["digests"]["subdivision"] and
            data["events"] == 3800 and len(data["pairs"]) == 9, "calibration workload mismatch")
    if PLANT == "flat-spin":
        for pair in data["pairs"]:
            pair["spin_ns"] = pair["null_ns"]
            pair["delta_ps"] = 0
        data["median_delta_ps"] = 0
    return dict(capture=capture, within_band=check_spin(data))


def suite(variants, names):
    digests = read("workloads")["digests"]
    queue = {} if variants == ["queue"] else {
        r["result"]["workload"]: r["result"]["sample"]["output"]["state"] for r in read("queue")["runs"]}
    rows = []
    for variant in variants:
        for name in names:
            capture = invoke("run", name, variant)
            data = capture["result"]
            sample = data["sample"]
            state = sample["output"]
            trains, total = WORLDS[name]
            require(data["variant"] == variant and data["workload"] == name and
                    data["workload_digest"] == digests[name] and data["simulated_days"] == 1 and
                    state["events"] == total and state["time_steps"] == (trains * 21600 if variant == "soa" else 0),
                    f"wrong measured cohort {name} {variant}")
            require(data["peak_rss_kib"] > 0 and sample["wall_ns"] > 0 and sample["core_ns"] > 0 and
                    len(state["state"]) == 64 and (variant == "queue" or queue[name] == state["state"]),
                    f"invalid measurement or state mismatch {name} {variant}")
            require(math.isclose(data["events_per_core_second"], total * 1e9 / sample["core_ns"]) and
                    math.isclose(data["events_per_wall_second"], total * 1e9 / sample["wall_ns"]) and
                    math.isclose(data["us_per_event"], sample["core_ns"] / total / 1e3) and
                    math.isclose(data["core_seconds_per_day"], sample["core_ns"] / 1e9),
                    f"rate calculation mismatch {name} {variant}")
            rows.append(capture)
    return dict(count=len(rows), runs=rows)


def receipt():
    runs = read("queue")["runs"] + read("alternatives")["runs"]
    calibration = read("potency")
    require(calibration["within_band"] is True, "failed handler calibration")
    comparisons = {}
    for row in runs[:3]:
        data = row["result"]
        name = data["workload"]
        ns = data["sample"]["core_ns"]
        n = WORLDS[name][1]
        goals = dict(at_least_500k_per_core_second=ns <= n * 2000)
        if name == "subdivision":
            goals.update(at_most_1_us=ns <= n * 1000, at_most_4_ms_per_day=ns <= 4000000)
        elif name == "region":
            goals.update(day_per_core_second=ns <= 1000000000)
        else:
            goals.update(at_most_2_us=ns <= n * 2000, at_most_1_1_us=ns <= n * 1100,
                         at_most_40_core_minutes_per_year=ns * 365 <= 2400 * 10**9)
        comparisons[name] = goals
    card_data = read("workloads")
    allocation = read("allocation")["capture"]
    captures = [*runs, allocation, calibration["capture"], card_data["capture"]]
    return dict(schema="frr.t-kern-1.spike.receipt/1", bead="BD-0057", label="HYPOTHESIS",
                reality="no-claim", targets=dict(label="TARGET", queue=comparisons),
                build_sha256=read("build")["build_sha256"], allocation=allocation,
                host_contended=any(c["host_contended"] for c in captures), workloads=card_data,
                runs=runs, count=len(runs), calibration=calibration)


def perform(name):
    if name == "plan":
        print(json.dumps(plan()))
        return 0
    steps = dict(build=build, allocation=lambda: dict(capture=invoke("host"), pinned=True),
                 workloads=cards, queue=lambda: suite(["queue"], WORLDS), potency=potency,
                 alternatives=lambda: suite(["task", "fiber", "soa"], ["subdivision", "continental"]),
                 receipt=receipt)
    try:
        report = dict(steps[name](), ok=True)
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError, IndexError) as error:
        report = dict(ok=False, error=str(error))
        print(f"{name}: {error}", file=sys.stderr)
    raw = (json.dumps(report, sort_keys=True, allow_nan=False) + "\n").encode()
    Path(name + ".json").write_bytes(raw)
    if name == "receipt" and report["ok"]:
        run_id = os.environ["E2E_RUN_ID"]
        require(Path(run_id).name == run_id and run_id not in ("", ".", ".."), "invalid run ID")
        dest = ROOT / "target" / "bench" / "t_kern_1_spike" / run_id
        dest.mkdir(parents=True, exist_ok=False)
        (dest / "receipt.json").write_bytes(raw)
    return 0 if report["ok"] else 2


if __name__ == "__main__":
    sys.exit(perform(sys.argv[1]))
