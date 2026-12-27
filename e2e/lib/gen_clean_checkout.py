"""BD-0328 clean export, import plants and independent artifact observations.

Run 'python3 e2e/lib/gen_clean_checkout.py export' in the canonical checkout.
Build and run in the printed directory. No file in the input tree is changed.
"""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[2]
EXCLUDED = ("frr-net", "frr-archive", "frr-ingest", "frr-infer")
ABSENT = ["archive", "snapshots", "sources", "registries/archive",
          *(f"crates/{name}" for name in EXCLUDED)]
IMPORT_RULE = "ban/generated-topology-imports"
CARDS = {"build_mini": "shortline-mini/v1", "build_shortline": "shortline/v1",
         "public_claim_refused": "shortline-mini/v1"}
EDGES = {"plant_ingest_import": "frr-ingest", "plant_net_import": "frr-net"}
TABLES = set("""assets boards consists_and_schedule demand_draw disruptions employees
firm_types graph hidden_condition infra initial_cash layout orders private
resources rights services sites yard""".split())


def fresh():
    staging = next((p for p in ROOT.parents if p.name == ".release-staging"),
                   ROOT.parent / ".release-staging")
    staging.mkdir(exist_ok=True)
    return Path(tempfile.mkdtemp(prefix="frr-gen-clean-", dir=staging))


def subset_lock(text, members):
    """Keep original package records byte for byte, excluding unreachable packages."""
    header, *blocks = text.split("[[package]]")
    packages = tomllib.loads(text)["package"]
    by_name = {}
    for i, package in enumerate(packages):
        by_name.setdefault(package["name"], []).append(i)
    pending = [i for i, p in enumerate(packages) if "source" not in p and p["name"] in members]
    seen = set()
    while pending:
        i = pending.pop()
        if i in seen:
            continue
        seen.add(i)
        for dep in packages[i].get("dependencies", []):
            name, *version = dep.split()
            (target,) = [j for j in by_name[name]
                         if not version or packages[j]["version"] == version[0]]
            pending.append(target)
    # An edge from a retained member to an excluded adapter is a defect.
    # Never hide it by stripping a reachable local package from the lock.
    missing = {packages[i]["name"] for i in seen
               if "source" not in packages[i] and packages[i]["name"] not in members}
    if missing:
        raise ValueError(f"retained member needs omitted package(s): {sorted(missing)}")
    if len(blocks) != len(packages) or not seen:
        raise ValueError("unsupported Cargo.lock")
    return header + "".join("[[package]]" + blocks[i] for i in sorted(seen))


def subset_manifest(text):
    """Remove only deliberately excluded members and their local declarations."""
    expected = tomllib.loads(text)
    workspace = expected["workspace"]
    # Cab now runs src.interpret, which needs the intentionally absent parser.
    excluded = {*ABSENT, "crates/frr-cli"}
    members = [p for p in workspace["members"] if p not in excluded]
    workspace["members"] = members
    text, changed = re.subn(r"(?m)^members\s*=\s*\[[^]]*\]", "members = " + json.dumps(members), text)
    if changed != 1:
        raise ValueError("expected one workspace members list")

    # RCH resolves local paths in workspace.dependencies before invoking
    # Cargo, even when no retained member uses that dependency.
    deps = workspace.get("dependencies", {})
    for name, spec in list(deps.items()):
        if isinstance(spec, dict) and spec.get("path") in excluded:
            line = rf"(?m)^{re.escape(name)}[ \t]*=[^\n]*(?:\n|$)"
            text, changed = re.subn(line, "", text)
            if changed != 1:
                raise ValueError(f"ambiguous workspace dependency {name}")
            del deps[name]
    if tomllib.loads(text) != expected:
        raise ValueError("export changed unrelated Cargo configuration")
    return text, members


def export_inputs(members):
    """The generator embeds this synthetic book even in adapter-free builds."""
    return [*members, ".cargo", ".rchignore", "rust-toolchain.toml", "LICENSE",
            "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md", "registries", "schemas",
            "fixtures", "scenarios/shortline-1/instrument_book.toml",
            "tools", "e2e", "docs", "README.md", "AGENTS.md", ".github",
            ":(exclude)registries/archive"]


def export():
    # Export committed files only. Keep the default Waybill registry and
    # net-schema. Neither package is an external adapter (OR2-01, OR3-05).
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    manifest = subprocess.check_output(["git", "show", f"{head}:Cargo.toml"], cwd=ROOT, text=True)
    manifest, members = subset_manifest(manifest)
    dest = fresh() / ROOT.name
    dest.mkdir()
    paths = ["git", "archive", "--format=tar", head, "--", *export_inputs(members)]
    with subprocess.Popen(paths, cwd=ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-xf", "-", "-C", dest], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError("incomplete source export")
    names = [tomllib.loads((dest / p / "Cargo.toml").read_text())["package"]["name"] for p in members]
    original = subprocess.check_output(["git", "show", f"{head}:Cargo.lock"], cwd=ROOT, text=True)
    lock = subset_lock(original, names)
    for name, text in (("Cargo.toml", manifest), ("Cargo.lock", lock)):
        with (dest / name).open("x") as target:
            target.write(text)
    print(f"{head} export with {len(names)} members", file=sys.stderr)
    print(dest)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(Path(path).read_text())


def report(tool, *args):
    # Only fresh output can be evidence. Keep the child's exact bytes.
    path = Path(tool + ".json").absolute()
    if path.exists() or path.is_symlink():
        raise FileExistsError(path)
    child = subprocess.run([os.environ["XTASK_BIN"], *args, "--report", path], cwd=ROOT)
    if not path.exists():
        return child.returncode, {}, None
    return child.returncode, read(path), digest(path)


def imports(name, src):
    rc, data, sha = report(name, "check-deps", "--source-imports", src)
    checked = (data.get("scope") == "source-imports" and data.get("package") == "frr-gen"
               and IMPORT_RULE in data.get("checked", []))
    return rc, {"imports_checked": checked, "report_sha256": sha, "findings": data.get("findings")}


def setup(copies):
    src = ROOT / "crates/frr-gen"
    present = [path for path in ABSENT if os.path.lexists(ROOT / path)]
    rc, data = imports("control", src)
    for name, target in EDGES.items():
        dst = copies / name
        shutil.copytree(src / "src", dst / "src")
        shutil.copyfile(src / "Cargo.toml", dst / "Cargo.toml")
        with (dst / "src/lib.rs").open("a") as stream:
            stream.write(f"\nuse {target.replace('-', '_')} as external;\n")
    return rc, {**data, "present": present, "checked": ABSENT,
                "clean": not present and data["imports_checked"] and data["findings"] == []}


def plant_import(step, copies, plant):
    target = EDGES[step]
    path = copies / step
    if plant == "pass_" + target.removeprefix("frr-"):
        path = ROOT / "crates/frr-gen"  # Substitute an unplanted copy, forcing a real clean result.
    rc, data = imports(target, path)
    findings = data["findings"] or []
    row = findings[0] if len(findings) == 1 else {}
    expected = rf"src/lib\.rs:\d+: forbidden Rust path {target.replace('-', '_')}"
    edge = (row.get("rule") == IMPORT_RULE and row.get("from") == "frr-gen"
            and row.get("to") == target and re.fullmatch(expected, row.get("detail", "")) is not None)
    return rc, {**data, "edge": edge, "target": target}


def world(step, plant):
    card = CARDS[step]
    claim = step == "public_claim_refused"
    args = ["gen-world", "--card", card]
    if claim and plant != "unrefused_claim":
        args.extend(["--claim", "public-network"])
    if step == "build_mini" and plant == "requires_snapshot":
        # Add a real dependency on the missing snapshot before running the producer.
        try:
            (ROOT / "archive/week0_manifest.jsonl").stat()
        except FileNotFoundError as error:
            return 1, {"built": False, "error": str(error)}
    name = "claim" if claim else "mini" if step == "build_mini" else "shortline"
    rc, data, sha = report(name, *args)
    registry = tomllib.loads((ROOT / "registries/generated_topology.toml").read_text())
    (params,) = [p for p in registry["card"] if p["id"] == "gen:" + card]
    lineage = {"kind": "Generated", "grammar": registry["rules"], "parameters": params["parameters"]}
    tables = data.get("table_digests", {})
    world_id = data.get("world_commitment")
    hashes = [world_id, data.get("resampling_rule"), *tables.values()]
    failures = data.get("failures", [])
    valid = (data.get("built") is True and data.get("reality") == "synthetic"
             and data.get("card") == params["id"] and data.get("schema_version") == 1
             and data.get("seed") == 42 and data.get("lineage") == lineage
             and data.get("yard_digest") == tables.get("yard") == registry["yard_digest"]
             and set(tables) == TABLES and data.get("claims") == []
             and all(isinstance(h, str) and re.fullmatch("[0-9a-f]{64}", h) for h in hashes)
             and data.get("failed_generation_count") == len(failures) < registry["resample"]["attempts"]
             and all(f["attempt"] == i and f["cause"] in
                     {"route/disconnected", "route/outside-operating-permission"}
                     for i, f in enumerate(failures)))
    if claim:
        refused = data.get("refusal") == {"claim": "public-network", "reason": "missing_adapter_receipt"}
        valid = valid and refused and {k: v for k, v in data.items() if k != "refusal"} == read("mini.json")
    else:
        valid = valid and "refusal" not in data
        if step == "build_shortline":
            valid = valid and world_id != read("mini.json")["world_commitment"]
    return rc, {"valid": valid, "report_sha256": sha, "world": world_id, "card": data.get("card"),
                "lineage": data.get("lineage"), "tables": len(tables), "claims": data.get("claims"),
                "refusal": data.get("refusal"), "failures": failures}


def closure():
    path = Path("rule34.jsonl").absolute()
    if path.exists() or path.is_symlink():
        raise FileExistsError(path)
    child = subprocess.run([os.environ["XTASK_BIN"], "plan-check", "--repo", ROOT,
                            "--workspace", ROOT, "--out", path], cwd=ROOT, stdout=subprocess.PIPE)
    if not path.is_file():
        return child.returncode, {"checked": False}
    summary = json.loads(path.read_bytes().splitlines()[-1])
    rule = summary["facts"]["r7"]["rule34"]
    crates = rule["crates"]
    roots = [e for e in crates["present_checked"] if e["root"] == "BD-0328" and e["package"] == "frr-gen"]
    packages = roots[0]["workspace_closure"] if len(roots) == 1 else []
    checked = (path.read_bytes() == child.stdout and summary["violations"] == 0
               and rule["roots"] == 6 and "BD-0328" in rule["root_beads"]
               and crates["workspace_checked"] and "frr-net-schema" in packages
               and roots[0]["passed"] and not set(packages).intersection((*EXCLUDED, "frr-src")))
    return child.returncode, {"checked": checked, "report_sha256": digest(path),
                              "forbidden_found": rule["forbidden_found"],
                              "closure": rule["closure"], "entries": roots}


def main():
    if sys.argv[1:] == ["export"]:
        export()
        return 0
    if sys.argv[1:] == ["fresh"]:
        print(fresh())
        return 0
    step, path = sys.argv[1:]
    plant = os.getenv("E2E_PLANT", "")
    copies = Path(path)
    if step == "no_adapters":
        code, result = setup(copies)
    elif step in CARDS:
        code, result = world(step, plant)
    elif step in EDGES:
        code, result = plant_import(step, copies, plant)
    elif step == "closure_rule_34":
        code, result = closure()
    else:
        raise ValueError(step)
    with Path(f"{step}.json").open("x") as out:
        json.dump({"synthetic": True, **result}, out, sort_keys=True)
    return code


if __name__ == "__main__":
    sys.exit(main())
