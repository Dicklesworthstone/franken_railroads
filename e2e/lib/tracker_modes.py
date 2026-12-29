"""BDX-0044 / BDX-0054. Check the selected sources without importing or updating the tracker."""
from collections import Counter
import hashlib
import itertools
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CHECKS = ROOT / "planning/beads"
sys.path.insert(0, str(CHECKS))
from verify_seed import REVISION, identity, read_db, read_export, source_difference

CASES = {f"{source}-{epoch}-{checker}": (source, epoch, checker)
         for source, epoch, checker in itertools.product(
             ("export", "database"), ("planning", "live"), ("check_tracker", "verify_seed"))}
TESTS = ["epoch_distinguishes_closure", "indicator_use_only", "structure_survives", "source_identity"]
SNAPSHOTS = ["export_only", "one_unflushed_child", "nested_rule_34", "mixed_source_rejected",
             "no_provenance_wildcard"]
EDGE = "frr-bf5.1 -> frr-880.8"
STRICT = "BD-0203: blocks differ: missing [] unsanctioned extra ['frr:BDX-0033']"
EXPORT = ROOT / ".beads/issues.jsonl"
DB = ROOT / ".beads/beads.db"


def snapshot():
    # Include the WAL but not the shared read locks used by SQLite.
    files = {}
    for path in (EXPORT, DB, DB.with_name("beads.db-wal"), ROOT / REVISION,
                 CHECKS / "seed_r7.json", CHECKS / "title_overrides.json",
                 CHECKS / "snapshots/s6b_polish_r4_close.jsonl"):
        if path.exists():
            with path.open("rb") as stream:
                digest = hashlib.sha256()
                for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(chunk)
                files[path.name] = digest.hexdigest()
    return files


def unchanged(files):
    now = snapshot()
    changed = sorted(k for k in files.keys() | now.keys() if files.get(k) != now.get(k))
    if changed:
        # A concurrent br operation can change the WAL. This invalidates the
        # sample, and does not establish that either read-only command wrote it.
        raise OSError(f"tracker inputs changed during observation: {changed}")


def plan(predicate):
    files = snapshot()
    export = read_export(EXPORT)
    database = read_db(DB) if DB.exists() or DB.is_symlink() else None
    sources = dict(export=identity(export, "export"), database=None)
    difference = None
    if database is not None:
        sources["database"] = identity(database, "database")
        if sources["database"]["sha256"] != sources["export"]["sha256"]:
            difference = source_difference(export, database)
    # In a source archive there may be no Git metadata. Bind the reader code
    # itself in either case, and don't pick up a parent repository's HEAD.
    code = hashlib.sha256()
    for path in (CHECKS / "check_tracker.py", CHECKS / "verify_seed.py",
                 CHECKS / "test_tracker_modes.py", CHECKS / "test_tracker_snapshots.py",
                 Path(__file__), ROOT / "e2e/m0_tracker_modes.sh"):
        code.update(hashlib.sha256(path.read_bytes()).digest())
    revision = dict(code_sha256=code.hexdigest(), commit=None)
    if (ROOT / ".git").exists():
        revision["commit"] = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    unchanged(files)
    inputs = dict(files=files, sources=sources, revision=revision, difference=difference)
    steps = []
    for name in ["snapshots", *CASES, "mutations"]:
        source = CASES[name][0] if name in CASES else "export"
        fixture = sources[source] or sources["export"]
        steps.append(dict(step=name, object=name + ".json", kind="artifact_step", required=True,
                          predicate=predicate, fixture_id=fixture["sha256"],
                          record=["epoch", "source", "source_sha256", "totals", "error_group",
                                  "offending_edge", "command", "raw_exit", "stdout_sha256",
                                  "stderr_sha256", "first_mismatch", "expected_exit", "revision",
                                  "difference", "observations"]))
    return dict(bead="BDX-0044", steps=steps, byte_budget=8 * 1024 * 1024,
                breakdown=dict(inputs=inputs, invocations=len(CASES), unit_tests=TESTS, edge=EDGE,
                               snapshot_tests=SNAPSHOTS, database_present=database is not None))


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
    require(report["difference"] == result["difference"], "wrong source difference")
    errors = report["errors"]
    closures = [e for e in errors if e.endswith(": status closed (nothing may be closed during planning)")]
    result["error_group"] = dict(closures=len(closures), indicator=errors.count(STRICT),
                                 other=len(errors) - len(closures) - errors.count(STRICT))
    result["offending_edge"] = EDGE if STRICT in errors else None
    strict = epoch == "planning"
    expected_closures = selected["closed"] if strict and checker == "check_tracker" else 0
    unexpected = [e for e in errors if e not in closures and not (strict and e == STRICT)]
    require(not unexpected, f"unexpected checker failure: {unexpected[:1]}")
    require(result["raw_exit"] == result["expected_exit"] and report["ok"] is (not strict), "unexpected verdict")
    require(len(set(closures)) == expected_closures and len(closures) == expected_closures,
            "planning closure mismatch")
    require([e for e in errors if e not in closures] == ([STRICT] if strict else []),
            f"unexpected checker failures: {errors[:3]}")


def produce(name, inputs):
    if name in ("mutations", "snapshots"):
        source, epoch = "export", "both"
        # Other suites (including ShortlineClosure) share the original file.
        if name == "snapshots":
            args = [str(CHECKS / "test_tracker_snapshots.py"), "TrackerSnapshots", "-v"]
            tests = SNAPSHOTS
        else:
            args = [str(CHECKS / "test_tracker_modes.py"), "TrackerModes", "-v"]
            tests = TESTS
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
    result = dict(source=source, epoch=epoch, totals=totals, source_sha256=totals and totals["sha256"],
                  revision=inputs["revision"], difference=inputs["difference"] if source == "database" else None,
                  expected_exit=2 if totals is None else int(epoch == "planning"), observations=[],
                  command=command, ok=False, first_mismatch=None, error_group=None, offending_edge=None)
    try:
        unchanged(inputs["files"])
        child = subprocess.run(command, capture_output=True, timeout=120)
        result["raw_exit"] = child.returncode
        for label, data in (("stdout", child.stdout), ("stderr", child.stderr)):
            Path(f"{name}.{label}").write_bytes(data)
            result[label + "_sha256"] = hashlib.sha256(data).hexdigest()
        unchanged(inputs["files"])
        if totals is None:
            require(source == "database" and child.returncode == 2 and not child.stdout
                    and child.stderr.startswith(b"tracker input error: beads.db:"),
                    "missing database did not produce the operator input error")
            result["error_group"] = "database absent"
        elif name in CASES:
            check_result(name, json.loads(child.stdout), inputs["sources"], result)
        else:
            output = child.stderr.decode()
            result.update(error_group=tests, offending_edge=EDGE)
            require(child.returncode == 0 and f"Ran {len(tests)} tests in " in output
                    and output.rstrip().endswith("\nOK")
                    and all(f"test_{key} (" in output for key in tests), f"{name} suite incomplete")
            if name == "snapshots":
                observations = [json.loads(line) for line in child.stdout.splitlines()]
                require(Counter(o["case"] for o in observations) == Counter([*SNAPSHOTS, "export_only"]),
                        "incomplete source observations")
                result["observations"] = observations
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
