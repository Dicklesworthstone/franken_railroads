"""Run the ID-57 checker on locked selections and generated graph fixtures."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[2]
TOPOLOGY = ROOT / "registries/topology.toml"
RULE = "Pure checker profile and kernel closure"
WITNESS = "frr-plan-schema-witness"
TEST = "schema::tests::shared_types_single_owner"
PLANTS = {
    "planted-tree-1": ("reverse", "plan"),
    "planted-tree-2": ("kernel-solver", "kernel"),
    "planted-tree-3": ("plan-opt", "plan"),
    "planted-tree-4": ("unified", "combined"),
}


def roots():
    return tomllib.loads(TOPOLOGY.read_text())["root"]


def plan():
    predicates = {
        "clean-tree": 'child_exit == 0 && check == "check-deps" && violations == 0'
                      f' && ineligible == 0 && len(closures) == {len(roots())}',
    }
    for step, (variant, root) in PLANTS.items():
        predicates[step] = (
            f'child_exit == 3 && check == "check-deps" && fixture == "id57/{variant}"'
            f' && ineligible == 0 && violations == 1 && len(details) == 1'
            f' && details[0].rule == "{RULE}" && details[0].root == "{root}"')
    predicates["topology-witness"] = (
        'child_exit == 0 && schema.passed == true && control.violations == 0'
        f' && reverse.violations == 1 && reverse.details[0].rule == "{RULE}"'
        ' && leaf.violations == 1 && leaf.details[0].rule == "topology/kernel-import"'
        ' && private.violations == 1 && private.details[0].rule == "topology/kernel-import"')
    return dict(bead="BD-0095.3", steps=[
        dict(step=step, kind="artifact_step", object=step + ".json", required=True,
             predicate=predicate)
        for step, predicate in predicates.items()])


def check(binary, scratch, variant):
    output = scratch / variant
    args = [binary, "check-deps", "--workspace", str(ROOT), "--out", str(output), "--locked"]
    if variant != "clean-tree":
        args += ["--fixture", "id57", "--variant", variant]
    status = subprocess.run(args, cwd=ROOT, check=False).returncode
    raw = (output / "report.json").read_bytes()
    return status, raw, json.loads(raw)


def packages(closure, key="packages"):
    return {p.partition("@")[0] for p in closure[key]}


def complete(report):
    expected = roots()
    if RULE not in report["rules"] or WITNESS not in {r["id"] for r in expected}:
        return False
    if len(expected) != len(report["closures"]):
        return False
    for root, closure in zip(expected, report["closures"]):
        # check-deps reports test units separately from the dev library,
        # even though both are built into the same Cargo target directory.
        profile = "test" if root.get("test", False) else root.get("profile", "dev")
        if not (closure["eligible"] and closure["root"] == root["id"]
                and closure["evidence"] == "captured" and closure["package"] == root["package"]
                and closure["target_spec"] == root["target"]
                and closure["features"] == root.get("features", [])
                and closure["profile"] == profile):
            return False
        if root["id"] == WITNESS:
            if profile != "test" or root["package"] != "frr-plan" or root["target"] != "lib":
                return False
            linked = packages(closure)
            if not {"frr-plan", "frr-core", "frr-crew"} <= linked:
                return False
            if {"frr-kernel", "frr-plan-solve", "fsci-opt"} & (linked | packages(closure, "host_packages")):
                return False
    return True


def schema_test(out):
    """Execute the very test binary whose compiled closure we just checked."""
    receipt = json.loads((out / "receipts" / (WITNESS + ".json")).read_bytes())
    build, = (out / "build").glob("roots-*")
    binary = (build / receipt["binary"]).resolve(strict=True)
    unit, = [u for u in receipt["units"] if u["id"] == receipt["root_unit"]]
    if not (binary.is_relative_to(build.resolve()) and receipt["root"]["id"] == WITNESS
            and receipt["root"]["test"] and unit["test"] and unit["crate_name"] == "frr_plan"):
        raise ValueError("schema witness did not select the frr-plan test binary")
    with binary.open("rb") as file:
        digest = "sha256:" + hashlib.file_digest(file, "sha256").hexdigest()
    if digest != receipt["binary_sha256"]:
        raise ValueError("schema witness binary changed after capture")
    result = subprocess.run([binary, TEST, "--exact", "--nocapture"], cwd=ROOT,
                            stdout=subprocess.PIPE, text=True, check=False)
    print(result.stdout, end="")
    passed = result.returncode == 0 and f"test {TEST} ... ok" in result.stdout.splitlines()
    return dict(test=TEST, binary_sha256=digest, passed=passed, status=result.returncode)


def witness(binary, scratch):
    result = {"schema": schema_test(scratch / "clean-tree"),
              "reverse": json.loads(Path("planted-tree-1.json").read_bytes())}
    valid = True
    for name, variant in [("control", "clean"), ("leaf", "leaf"), ("private", "private")]:
        status, _, report = check(binary, scratch, variant)
        result[name] = report
        valid &= report["ineligible"] == 0 and report["fixture"] == "id57/" + variant
        if name == "control":
            selections = {c["root"]: packages(c) for c in report["closures"]}
            valid &= (status == 0 and "frr-crew" in selections["plan"]
                      and "frr-kernel" not in selections["plan"]
                      and "fsci-opt" not in selections["gym"]
                      and {"frr-kernel", "frr-plan-solve", "fsci-opt"} <= selections["combined"])
        else:
            member = "frr-yard" if name == "leaf" else "frr-plan"
            valid &= (status == 3 and len(report["details"]) == 1
                      and member in report["details"][0]["detail"]
                      and "frr_kernel" in report["details"][0]["detail"])
    Path("topology-witness.json").write_text(json.dumps(result, sort_keys=True) + "\n")
    return 0 if valid else 2


def execute(step, binary, work):
    scratch = Path(work)
    if step == "topology-witness":
        return witness(binary, scratch)
    variant = PLANTS[step][0] if step in PLANTS else step
    status, raw, report = check(binary, scratch, variant)
    Path(step + ".json").write_bytes(raw)
    if step == "clean-tree" and status == 0 and not complete(report):
        print("incomplete supported selections or impure schema witness", file=sys.stderr)
        return 2
    return status


if __name__ == "__main__":
    if sys.argv[1:] == ["plan"]:
        print(json.dumps(plan()))
    else:
        sys.exit(execute(*sys.argv[1:]))
