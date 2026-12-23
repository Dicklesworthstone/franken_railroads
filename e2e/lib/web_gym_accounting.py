"""BDX-0112. Bind a real local site and both executables to the four runner steps."""

import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
WEB = ROOT / "web"
SCRIPT = "web_gym_accounting"
BEAD = "BDX-0112"
STEPS = {"price_grid": 4650, "count_observations": 30000, "present_policy": 1, "keyboard_recovery": 2}
PLANT = "omit_incumbent"
BROWSER = WEB / "scripts/gym-browser.cjs"
CHECKER = WEB / "scripts/gym-accounting.ts"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    try:
        return json.loads(path.read_bytes())
    except json.JSONDecodeError as error:
        raise ValueError(f"invalid JSON in {path} at {error.lineno}:{error.colno}") from error


def save(path, obj):
    with path.open("x", encoding="utf-8") as stream:
        json.dump(obj, stream, sort_keys=True, separators=(",", ":"))
        stream.write("\n")


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True, timeout=60).strip()


def executable(name):
    found = shutil.which(name)
    require(found and os.path.isabs(found), "missing executable " + name)
    return Path(found)


def inventory():
    # Hash the files themselves. A branch name or the list of dirty paths would not identify these inputs.
    names = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "web/src", "web/static", "web/engine",
             "web/data", "web/media", "web/package.json", "tools/public_rail", "xtask/src", "xtask/Cargo.toml",
             "web/test/gym-maps.json", "web/test/gym-oracle.ts", "fixtures/shortline", "e2e/lib/runner.sh",
             "e2e/web_gym_accounting.sh", "e2e/lib/web_gym_accounting.py", "web/scripts/gym-browser.cjs",
             "web/scripts/gym-accounting.ts", "crates/*/src/*", "crates/*/Cargo.toml", "registries",
             "schemas", "crates/frr-harness/data"]
    tracked = git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *names).split("\0")
    paths = {name: ROOT / name for name in tracked if name and (ROOT / name).is_file()}
    paths.update({"standalone": Path(os.environ.get("SIMULATOR", WEB / "data/simulator.html")),
                  "native": Path(os.environ["FRR_NATIVE"]), "wasm": WEB / "engine/dist/frr.wasm",
                  "bun": executable("bun"), "node": executable("node")})
    for name in ("FRR_HARNESS_BIN", "FRR_CHROMIUM"):
        if os.environ.get(name):
            paths[name] = Path(os.environ[name])
    require(paths["native"].is_absolute() and os.access(paths["native"], os.X_OK), "expected executable FRR_NATIVE")
    files = {key: sha(path) for key, path in paths.items()}
    require({"web/test/gym-maps.json", "web/src/client/gym.ts", "crates/frr-kernel/src/movement.rs",
             "xtask/src/run_physical.rs", "crates/frr-harness/src/runner.rs"} <= files.keys(),
            "incomplete source inventory")
    return files


def steps():
    return [dict(step=name, kind="artifact_step", required=True, stateful=False, object=name + ".json",
                 predicate=f"child_exit == 0 && violations == 0 && checked == planned && planned == {count}")
            for name, count in STEPS.items()]


def plan():
    plant = os.environ.get("E2E_PLANT", "")
    require(plant in ("", PLANT), "unknown gym plant")
    inputs = inventory()
    spec = dict(bead=BEAD, steps=steps(), plant=plant or None, breakdown=dict(
        revision=git("rev-parse", "HEAD"), host=[platform.system(), platform.machine()],
        changed=git("status", "--porcelain=v1", "--untracked-files=all", "--", "web", "xtask", "crates",
                    "tools/public_rail", "fixtures/shortline", "Cargo.toml", "Cargo.lock", "e2e",
                    "registries", "schemas", "rust-toolchain.toml").splitlines(),
        sha256=inputs, native=os.environ["FRR_NATIVE"], wasm="web/engine/dist/frr.wasm",
        build=dict(minify=os.environ.get("MINIFY") != "0", site="bun run build",
                   native_options=os.environ.get("FRR_NATIVE_BUILD", "unconfirmed"),
                   wasm_options=os.environ.get("FRR_WASM_BUILD", "unconfirmed")),
        cases=dict(railroads=[1, 7, 42, 57, 1007, 95301], searches=[0, 4999], native_per_grid=[570, 749],
                   widths=[1366, 390], comparison="synthetic USD crew pay at final release")))
    print(json.dumps(spec, separators=(",", ":")))


def run_step(name):
    run = Path.cwd()
    info = read(run / "plan.json")
    require(info["bead"] == BEAD and info["steps"] == steps() and name in STEPS, "unexpected plan")
    require((info.get("plant") or "") == os.environ.get("E2E_PLANT", ""), "plant changed after enrolment")
    before = info["breakdown"]["sha256"]
    require(inventory() == before, "input or executable drift before " + name)
    directory = run / name
    directory.mkdir()
    began = time.monotonic_ns()
    calls = []

    def child(label, tool, *args, **options):
        binary = executable(tool)
        require(sha(binary) == before[tool], "executable changed " + tool)
        command = [str(binary), *map(str, args)]
        with (directory / (label + ".stdout")).open("xb") as out, (directory / (label + ".stderr")).open("xb") as err:
            result = subprocess.run(command, cwd=WEB, env={**os.environ, **options}, stdout=out, stderr=err, timeout=1800)
        calls.append(dict(argv=command, cwd=str(WEB), exit=result.returncode))
        save(directory / (label + ".invocation.json"), calls[-1])
        require(result.returncode == 0, f"{label} failed with exit {result.returncode}, see {directory}")

    if name != "count_observations":
        site = directory / "site"
        child("build", "bun", "run", "build", OUT_DIR=str(site))
        child("browser", "node", BROWSER, name, site, directory)
        assets = read(directory / "browser.json")["assets"]
        require("/" in assets and any(p.endswith(".wasm") for p in assets), "missing page or module")
        for item, value in assets.items():
            path = (site / (item.lstrip("/") or "index.html")).resolve()
            require(path.is_relative_to(site.resolve()) and sha(path) == value, "asset changed " + item)
    else:
        verify_files(run, read(run / "price_grid.json"))
    child("compare", "bun", CHECKER, name, directory, run / "price_grid")
    require(inventory() == before, "input or executable drift during " + name)
    checked = read(directory / "checks.json")
    require(checked["step"] == name, "wrong comparison")
    refs = {str(p.relative_to(run)): sha(p) for p in directory.rglob("*")
            if p.is_file() and "site" not in p.relative_to(directory).parts}
    save(run / (name + ".json"), dict(**checked, planned=STEPS[name], calls=calls, replay=refs,
                                      utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                                      duration_ms=(time.monotonic_ns() - began) // 1_000_000))


def verify_files(run, result):
    refs = result["replay"]
    require(result["step"] + "/checks.json" in refs, "missing checks")
    for name, digest in refs.items():
        path = run / name
        require(path.resolve().is_relative_to(run.resolve()) and sha(path) == digest, "bad replay input " + name)
    compare = read(run / result["step"] / "checks.json")
    require(all(result[k] == v for k, v in compare.items()), "stored check mismatch")


def verify(run, status, plant):
    info = read(run / "plan.json")
    valid = read(run / "validate_log.json")
    log = [json.loads(line) for line in (run / "log.jsonl").read_text().splitlines()]
    require(len(log) == 5 and valid["exit_code"] == int(status) and valid["verdict"]["verdict"] == "Valid"
            and valid["verdict"]["met"] is (status == "0") and valid["records"] == log, "invalid runner output")
    summary = log[-1]
    manifest = read(run / "run_manifest.json")
    require(summary["tag"] == "summary" and summary["run_manifest"] == "run_manifest.json" and not summary["faults"]
            and all(obj["bead"] == BEAD and obj["script"] == SCRIPT and obj["run_id"] == info["run_id"]
                    and (obj.get("plant") or "") == plant for obj in (info, summary, manifest)), "run identity")
    require(manifest["plan"] == "plan.json" and info["steps"] == steps() and info["breakdown"]["sha256"], "plan")
    counts = tuple(summary[k] for k in ("passed", "failed", "skipped", "unexecuted"))
    require(summary["denominator"] == sum(counts) == len(STEPS), "step coverage")
    stopped = False
    for entry, spec in zip(log[:-1], steps()):
        name = spec["step"]
        require(entry["tag"] == "artifact_step" and entry["step"] == name and entry["run_id"] == info["run_id"]
                and entry["script"] == SCRIPT and entry["ts_utc"] and entry["duration_ms"] >= 0
                and all(entry[k] is None for k in ("verb", "argv_digest", "world_digest", "artifact_digest",
                    "input_digest", "output_digest", "exit_code", "refusal_code", "flags", "claim_type", "reality")),
                "step fields " + name)
        if stopped:
            require(entry["verdict"] == "unexecuted", "step after failure")
            continue
        path = run / spec["object"]
        require(entry["object"] == spec["object"] and entry["digest"] == "sha256:" + sha(path)
                and entry["predicate"] == spec["predicate"] and entry["child_exit"] == 0, "step evidence " + name)
        result = read(path)
        verify_files(run, result)
        if entry["verdict"] == "pass":
            require(result["checked"] == result["planned"] == STEPS[name] and not result["violations"]
                    and result["first"] is None, "false pass " + name)
        else:
            require(entry["verdict"] == "fail" and summary["first_failing"] == name, "unexplained stop")
            stopped = True
    if plant:
        proof = read(run / "count_observations.json")
        diff = proof["first"]
        require(plant == PLANT and status == "2" and counts == (1, 1, 0, 2)
                and summary["first_failing"] == "count_observations" and proof["checked"] == 30000
                and proof["violations"] == 1 and diff["first_differing_field"] == "42.7.scout.consulted"
                and len(diff["expected"]) == 85 and diff["observed"] == [i for i in diff["expected"] if i != 310]
                and len(diff["observed"]) == 84, "unexpected plant result")
        crash = run / "crash_pack"
        require(read(crash / "bundle.json")["failing_step"] == "count_observations"
                and read(crash / "failing_record.json") == log[1] and read(crash / "plan.json") == info, "crash pack")
    elif status == "0":
        require(counts == (4, 0, 0, 0) and not stopped and summary["first_failing"] is None, "partial pass")


if __name__ == "__main__":
    if sys.argv[1:] == ["plan"]:
        plan()
    elif len(sys.argv) == 5 and sys.argv[1] == "verify":
        verify(Path(sys.argv[2]), sys.argv[3], sys.argv[4])
    else:
        for step in STEPS:
            if sys.argv[1:] == [step]:
                run_step(step)
                break
        else:
            raise ValueError("unknown operation")
