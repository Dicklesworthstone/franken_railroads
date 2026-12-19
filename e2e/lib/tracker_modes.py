"""BDX-0044. Read-only producer for the shared runner, with a pinned run roster."""
import hashlib
import itertools
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CHECKS = ROOT / "planning/beads"
sys.path.insert(0, str(CHECKS))
from verify_seed import identity, read_db, read_export

CASES = {f"{source}-{epoch}-{checker}": (source, epoch, checker)
         for source, epoch, checker in itertools.product(
             ("export", "database"), ("planning", "live"), ("check_tracker", "verify_seed"))}
TESTS = ["epoch_distinguishes_closure", "indicator_use_only", "structure_survives", "source_identity"]
EDGE = "frr-bf5.1 -> frr-880.8"
STRICT = "BD-0203: blocks differ: missing [] unsanctioned extra ['frr:BDX-0033']"
EXPORT = ROOT / ".beads/issues.jsonl"
DB = ROOT / ".beads/beads.db"


def snapshot():
    # Include the WAL but not the shared read locks used by SQLite.
    files = {}
    for path in (EXPORT, DB, DB.with_name("beads.db-wal")):
        if path.exists():
            with path.open("rb") as stream:
                digest = hashlib.sha256()
                for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(chunk)
                files[path.name] = digest.hexdigest()
    return files


def plan(predicate):
    sources = dict(export=identity(read_export(EXPORT), "export"),
                   database=identity(read_db(DB), "database"))
    inputs = dict(files=snapshot(), sources=sources)
    steps = []
    for name in [*CASES, "mutations"]:
        source = CASES[name][0] if name in CASES else "export"
        steps.append(dict(step=name, object=name + ".json", kind="artifact_step", required=True,
                          predicate=predicate, fixture_id=sources[source]["sha256"],
                          record=["epoch", "source", "source_sha256", "totals", "error_group",
                                  "offending_edge", "command", "raw_exit", "stdout_sha256",
                                  "stderr_sha256", "first_mismatch"]))
    return dict(bead="BDX-0044", steps=steps, byte_budget=8 * 1024 * 1024,
                breakdown=dict(inputs=inputs, invocations=len(CASES), unit_tests=TESTS, edge=EDGE))


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def check_result(name, report, sources, result):
    source, epoch, checker = CASES[name]
    selected = sources[source]
    other = sources["export"] if source == "database" else None
    drift = selected["sha256"] != other["sha256"] if other else None
    require(report["selected"] == selected and report["epoch"] == epoch, "wrong epoch or source")
    require(report["export"] == other and report["diverged"] == drift, "lost comparison or drift")
    errors = report["errors"]
    closures = [e for e in errors if e.endswith(": status closed (nothing may be closed during planning)")]
    result["error_group"] = dict(closures=len(closures), indicator=errors.count(STRICT),
                                 other=len(errors) - len(closures) - errors.count(STRICT))
    result["offending_edge"] = EDGE if STRICT in errors else None
    strict = epoch == "planning"
    expected_closures = selected["closed"] if strict and checker == "check_tracker" else 0
    require(result["raw_exit"] == int(strict) and report["ok"] is (not strict), "unexpected verdict")
    require(len(set(closures)) == expected_closures and len(closures) == expected_closures,
            "planning closure mismatch")
    require([e for e in errors if e not in closures] == ([STRICT] if strict else []),
            f"unexpected checker failures: {errors[:3]}")


def produce(name, inputs):
    if name == "mutations":
        source, epoch = "export", "both"
        args = [str(CHECKS / "test_tracker_modes.py"), "-v"]
    else:
        # Only select from the same fixed commands that the plan enrolled.
        for key, (source, epoch, checker) in CASES.items():
            if name == key:
                break
        else:
            print("unknown tracker step", file=sys.stderr)
            return 4
        args = [str(CHECKS / (checker + ".py")), str(ROOT), "--epoch", epoch, "--json"]
        if source == "database":
            args.append("--from-db")
    totals = inputs["sources"][source]
    command = [sys.executable, "-IB", *args]
    result = dict(source=source, epoch=epoch, totals=totals, source_sha256=totals["sha256"],
                  command=command, ok=False, first_mismatch=None, error_group=None, offending_edge=None)
    try:
        require(snapshot() == inputs["files"], "tracker changed before invocation")
        child = subprocess.run(command, capture_output=True, timeout=120)
        result["raw_exit"] = child.returncode
        for label, data in (("stdout", child.stdout), ("stderr", child.stderr)):
            Path(f"{name}.{label}").write_bytes(data)
            result[label + "_sha256"] = hashlib.sha256(data).hexdigest()
        require(snapshot() == inputs["files"], "tracker changed during invocation")
        if name in CASES:
            check_result(name, json.loads(child.stdout), inputs["sources"], result)
        else:
            output = child.stderr.decode()
            result.update(error_group=TESTS, offending_edge=EDGE)
            require(child.returncode == 0 and f"Ran {len(TESTS)} tests in " in output
                    and output.rstrip().endswith("\nOK")
                    and all(f"test_{key} (" in output for key in TESTS), "mutation suite incomplete")
        result["ok"] = True
    except (ValueError, KeyError, TypeError) as error:
        result["first_mismatch"] = str(error)
        print(f"{name}: {error}", file=sys.stderr)
    Path(name + ".json").write_text(json.dumps(result, sort_keys=True) + "\n")
    return 0 if result["ok"] else 2


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(4)
    step, arg = sys.argv[1:]
    try:
        if step == "plan":
            print(json.dumps(plan(arg), sort_keys=True))
        else:
            sys.exit(produce(step, json.loads(arg)))
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        print(f"tracker producer fault: {exc}", file=sys.stderr)
        sys.exit(3)
