"""BD-0062. Compare the actual xtask reports with the six CV-15 predicates."""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time
import tomllib

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "registries/consumer_admissions.toml"
STEPS = ("admissions_valid", "plant_prose_only", "plant_unrun_battery",
         "lift_headers", "ledger_check", "records_match_admissions")
KEYS = {"m0-asupersync-runtime", "m0-fsqlite-store-driver", "m0-fsci-opt"}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def plan(predicate):
    digest = sha(REGISTRY.read_bytes())
    return dict(bead="BD-0062", steps=[
        dict(step=name, kind="artifact_step", object=name + ".json", required=True,
             predicate=predicate, fixture_id=digest,
             record=["raw_exit", "expected", "observed", "first_mismatch"])
        for name in STEPS])


def require(ok, message):
    if not ok:
        raise ValueError(message)


def plant_registry(name, text, battery):
    """Alter only the fixtures array in the measured row. Reparse to prove it."""
    data = tomllib.loads(text)
    rows = data["admission"]
    receipt = "sha256:" + sha((ROOT / battery).read_bytes())
    index, = [i for i, row in enumerate(rows) if receipt in row["fixtures"]]
    row = rows[index]
    parts = re.split(r"(?m)^(?=\[\[admission\]\])", text)
    require(len(parts) == len(rows) + 1, "ambiguous admission boundaries")
    if name == "plant_prose_only":
        row["fixtures"] = []
    else:
        row["fixtures"][row["fixtures"].index(receipt)] = "sha256:" + sha(b"unrun")
    parts[index+1], count = re.subn(r"(?ms)^fixtures\s*=\s*\[.*?\]",
                                    "fixtures = " + json.dumps(row["fixtures"]), parts[index+1])
    changed = "".join(parts)
    require(count == 1 and tomllib.loads(changed) == data, "plant changed another field")
    return changed, index, row["capability"]


def plant_ledger():
    """Copy the real ledger with just the store key changed. Keep the scratch
    index consistent so an unrelated chain error cannot satisfy this test."""
    scratch = Path("undeclared_key").resolve()
    scratch.mkdir()
    folder = Path("docs/delivery")
    key = "m0-fsqlite-store-driver"
    original, = (ROOT / folder / "gates/GATE-SUITE-1").glob(f"*-{key}.md")
    old = original.relative_to(ROOT)
    new = old.with_name(old.name.replace(key, "m0-fsqlite"))
    index = folder / "_index.jsonl"
    shutil.copytree(ROOT / folder, scratch / folder,
                    ignore=shutil.ignore_patterns(old.name, index.name))
    shutil.copytree(ROOT / "registries/gate_keys", scratch / "registries/gate_keys")
    altered, count = re.subn(r'''(?m)^check\s*=\s*["']m0-fsqlite-store-driver["']''',
                             'check = "m0-fsqlite"', original.read_text())
    require(count == 1, "store filing lacks its check key")
    (scratch / new).write_text(altered)
    previous = "sha256:" + "0"*64
    replaced = 0
    with (scratch / index).open("x") as output:
        for line in (ROOT / index).read_text().splitlines():
            entry = json.loads(line)
            if entry["path"] == str(old):
                entry.update(path=str(new), sha256="sha256:" + sha(altered.encode()))
                replaced += 1
            entry["prev"] = previous
            rendered = json.dumps(entry, sort_keys=True, separators=(",", ":"))
            print(rendered, file=output)
            previous = "sha256:" + sha(rendered.encode())
    require(replaced == 1, "store filing was not indexed once")
    # Other evidence paths can point to repository sources outside the ledger.
    for path in (scratch / folder).rglob("*.md"):
        text = path.read_text()
        if not text.startswith("+++\n"):
            continue
        for link in tomllib.loads(text.split("+++", 2)[1]).get("evidence_links", []):
            if Path(link).is_absolute() or ".." in Path(link).parts:
                raise ValueError("non-relative evidence link")
            dest = scratch / link
            if not dest.exists() and (ROOT / link).is_file() and link != str(old):
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / link, dest)
    return scratch


def execute(binary, name):
    result = dict(ok=False, first_mismatch=None, expected={}, observed=None, raw_exit=None)
    start = time.monotonic_ns()
    try:
        output = Path(name + ".report.json")
        registry = REGISTRY
        expected = result["expected"]
        expected["exit"] = 0
        if name == "lift_headers":
            args = ["check-lifts", "--repo", str(ROOT), "--out", str(output)]
            expected["mismatches"] = 0
        elif name == "ledger_check":
            repo = plant_ledger() if os.getenv("E2E_PLANT") == "undeclared_key" else ROOT
            args = ["registry-check", "docs/delivery", "--repo", str(repo), "--out", str(output)]
            expected.update(violations=0, undeclared_keys=0)
        else:
            if name.startswith("plant_"):
                control = json.loads(Path("admissions_valid.stdout").read_bytes())
                require(control["ok"], "no passing baseline")
                changed, index, cap = plant_registry(name, REGISTRY.read_text(),
                                                     control["admitted"][0]["battery"])
                registry = Path(name + ".toml").resolve()
                registry.write_text(changed)
                expected.update(exit=3, index=index, capability=cap,
                                rule="registry/admission-schema" if name == "plant_prose_only"
                                else "suite/evidence")
            else:
                expected["keys"] = sorted(KEYS)
            args = ["plan-check", "--repo", str(ROOT), "--admissions", str(registry)]
            if name == "records_match_admissions":
                args.append("--gates")
            output = Path(name + ".stdout")
        result.update(command=args, input_sha256=sha(registry.read_bytes()))
        stdout, stderr = Path(name + ".stdout"), Path(name + ".stderr")
        with stdout.open("wb") as out, stderr.open("wb") as err:
            child = subprocess.run([binary, *args], stdout=out, stderr=err, timeout=120)
        result.update(raw_exit=child.returncode, stdout_sha256=sha(stdout.read_bytes()),
                      stderr_sha256=sha(stderr.read_bytes()))
        if stderr.stat().st_size:
            print(stderr.read_text(), file=sys.stderr, end="")
        report = json.loads(output.read_bytes())
        result["observed"] = report
        require(child.returncode == expected["exit"], f"unexpected exit {child.returncode}")
        if name == "lift_headers":
            require(report["rows"] > 0 and report["lifted_files"] > 0
                    and report["rules"]["lifts/hash-mismatch"] == 0 and not report["violations"],
                    "absent or mismatched lift")
        elif name == "ledger_check":
            require(report["records"] >= 6 and report["violations"] == report["undeclared_keys"] == 0,
                    "invalid or missing ledger records")
        elif name.startswith("plant_"):
            error, = report["violations"]
            require(report["ok"] is False and error["rule"] == expected["rule"], "wrong refusal")
            if name == "plant_prose_only":
                require(f"admission[{index}].fixtures" in error["detail"], "wrong prose-only row")
            else:
                require(error["capability"] == cap and "no digest-matched" in error["detail"],
                        "wrong unrun battery")
        else:
            require(report["ok"] and not report["violations"]
                    and {r["key"] for r in report["admitted"]} == KEYS
                    and report["gates"] == (name == "records_match_admissions"),
                    "incomplete foundation evidence")
        result["ok"] = True
    except (ValueError, KeyError, TypeError, OSError, IndexError, subprocess.TimeoutExpired) as error:
        result["first_mismatch"] = str(error)
        print(f"{name}: {error}", file=sys.stderr)
    result["elapsed_ns"] = time.monotonic_ns() - start
    Path(name + ".json").write_text(json.dumps(result, sort_keys=True) + "\n")
    return 0 if result["ok"] else 2


if __name__ == "__main__":
    action, arg = sys.argv[1:]
    if action == "plan":
        print(json.dumps(plan(arg)))
    else:
        sys.exit(execute(arg, action))
