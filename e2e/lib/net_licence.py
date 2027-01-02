"""BD-0041.1. Check real libtest observations, including both planted leaks."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys


CASES = {
    "po_net1_metamorphic_absent", "po_net1_metamorphic_perturbed",
    "po_net1_mutation_fixture", "po_net1_selection_only_mutant",
    "po_net1_human_session", "po_net2_golden_two_machines",
    "po_net2_seed_change_detected",
}
UNCHANGED = {
    "lines", "nodes", "carrier", "macro_carrier", "narn_features",
    "meso_graph", "macro_graph", "narn_graph", "narn",
}
AFFECTED = {
    "claims", "ledger", "meso", "macro",
    "meso_receipt", "macro_receipt", "narn_receipt",
}
ROOTS = UNCHANGED | AFFECTED
MARKER = "FRR_NET_LICENCE_V1 "
PHASES = ("baseline", "absent", "perturbed", "mutations")


def check(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique(pairs):
    result = {}
    for key, value in pairs:
        check(key not in result, f"duplicate field {key}")
        result[key] = value
    return result


def decode(output):
    tests = re.findall(r"^test (po_net[12]_\w+) \.\.\. ok$", output, re.MULTILINE)
    check(sorted(tests) == sorted(CASES), f"missing or repeated named tests {tests}")
    reports = [line[len(MARKER):] for line in output.splitlines() if line.startswith(MARKER)]
    check(len(reports) == 1, "expected one native replay observation")
    return {"cases": sorted(tests), "revision": os.getenv("GITHUB_SHA"),
            "report": json.loads(reports[0], object_pairs_hook=unique)}


def roots(values):
    check(isinstance(values, dict) and values.keys() == ROOTS, "wrong Open artifact set")
    for key, value in values.items():
        check(isinstance(value, str) and re.fullmatch("[a-f0-9]{64}", value)
              and value != "0" * 64, f"missing or invalid {key} root")
    return values


def difference(first, other, label):
    before, after = roots(first), roots(other)
    changed = {k for k in ROOTS if before[k] != after[k]}
    check(changed == AFFECTED, f"{label} unexpected change set {sorted(changed)}")


def equal(first, other, label):
    for key, value in roots(other).items():
        check(first[key] == value, f"{label} changed {key}")
    return len(other)


def phase(name, observation):
    check(observation["cases"] == sorted(CASES), "incomplete unit run")
    report = observation["report"]
    check(report["det"] == "D0" and report["recipe"] == "incident-main-tracks/1",
          "unsupported determinism class or recipe")
    check(report["seed"] == 42 and report["changed_seed"] == 43, "wrong seed pair")
    initial = report["present"]
    baseline = roots(initial["open"])
    if name == "baseline":
        difference(baseline, report["changed"], "seed control")
        return dict(observation, artifacts=len(baseline), tests=len(observation["cases"]),
                    seed_changed=True)
    if name == "absent":
        return {"equal": equal(baseline, report["absent"], name), "roots": report["absent"]}
    trials = report["perturbed"]
    seeds = [row["seed"] for row in trials]
    check(all(type(seed) is int for seed in seeds) and seeds == list(range(1, 21)),
          "expected each perturbation exactly once")
    if name == "perturbed":
        observed = [row["roots"]["open"] for row in trials]
        total = sum(equal(baseline, item, f"seed {i}") for i, item in enumerate(observed, 1))
        return {"equal": total, "seeds": len(seeds), "roots": observed}
    check(name == "mutations", f"unknown suite step {name}")
    equal(baseline, initial["selected"], "selection control")
    difference(baseline, initial["copied"], "copied tag control")
    for row in trials:
        trial = row["roots"]
        for mutant in ("copied", "selected"):
            difference(initial[mutant], trial[mutant], f"{mutant} seed {row['seed']}")
        equal(report["changed"], trial["selected"], "selection-only second Open row")
    return {"copied": "Killed", "selected": "Killed", "seeds": len(seeds),
            "affected": sorted(AFFECTED)}


def compare(linux, macos, revision):
    check(re.fullmatch("[0-9a-f]{40}", revision), "missing commit")
    data = []
    for observation, host in [(linux, ("x86_64", "linux")), (macos, ("aarch64", "macos"))]:
        check(observation["revision"] == revision, "wrong revision")
        report = observation["report"]
        check((report["arch"], report["os"]) == host, f"missing {host}")
        for name in PHASES:
            phase(name, observation)
        data.append({k: v for k, v in report.items() if k not in {"arch", "os"}})
    check(data[0] == data[1], "D0 disagreement across reference ISAs")
    return {"revision": revision, "hosts": ["x86_64-linux", "aarch64-macos"],
            "case": "po_net2_golden_two_machines", "det": data[0]["det"],
            "seed": data[0]["seed"], "recipe": data[0]["recipe"],
            "roots": data[0]["present"]["open"], "changed": data[0]["changed"]}


def collect(command):
    if command[0] == "--binaries":
        check(len(command) == 3 and all(Path(p).is_file() for p in command[1:]),
              "need both native and human-session test executables")
        commands = [[program] for program in command[1:]]
    else:
        commands = [command]
    runs = []
    for child in commands:
        args = child + ["po_net1_", "po_net2_", "--show-output", "--test-threads=1", "--color", "never"]
        run = subprocess.run(args, stdout=subprocess.PIPE, text=True, check=False)
        if run.returncode != 0:
            print(run.stdout, file=sys.stderr)
            raise ValueError(f"test producer exited {run.returncode}")
        runs.append(run.stdout)
    return decode("\n".join(runs))


def read(path):
    return json.loads(Path(path).read_bytes(), object_pairs_hook=unique)


def main(name, *args):
    if name == "compare":
        linux, macos, revision = args
        print(json.dumps(compare(read(linux), read(macos), revision), sort_keys=True))
        return 0
    check(name in PHASES, f"unknown step {name}")
    directory = Path(os.environ["E2E_RUN_DIR"])
    try:
        observation = collect(list(args)) if name == "baseline" else read(directory / "baseline.json")
        result = phase(name, observation)
    except (ValueError, TypeError, KeyError, OSError, IndexError) as error:
        print(name, error, file=sys.stderr)
        result = {"error": str(error)}
    with (directory / f"{name}.json").open("x", encoding="utf-8") as dest:
        json.dump(result, dest, sort_keys=True)
        dest.write("\n")
    return 2 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
