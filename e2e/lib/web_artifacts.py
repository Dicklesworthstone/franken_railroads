"""Run a pinned static site on loopback, keep each browser result and verify runner references."""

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


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def site_files(site):
    require(site.is_dir() and not site.is_symlink(), "missing or linked site")
    roster = {}
    for path in site.rglob("*"):
        require(not path.is_symlink(), "linked site file " + str(path))
        if path.is_file():
            roster[str(path.relative_to(site))] = sha(path)
    return roster


def read(path):
    return json.loads(path.read_bytes())


def save(path, obj):
    with path.open("x", encoding="utf-8") as stream:
        json.dump(obj, stream, sort_keys=True, separators=(",", ":"), allow_nan=False)
        stream.write("\n")


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True, timeout=120).strip()


def executable(name):
    binary = shutil.which(name)
    require(binary and os.path.isabs(binary), "missing executable " + name)
    return Path(binary)


class BrowserRun:
    # A cold-start check can request its own clean build. It must reproduce
    # the first site's entire inventory before any page is opened.
    rebuild = frozenset()

    def __init__(self, bead, script, driver, cases, basis, plant, defect, compare):
        self.bead, self.script, self.driver = bead, script, WEB / "scripts" / driver
        self.cases, self.basis, self.plant, self.defect, self.compare = cases, basis, plant, defect, compare
        self.steps = [dict(step=name, kind="artifact_step", required=True, stateful=False, object=name + ".json",
                           predicate="child_exit == 0 && violations == 0 && checked == planned"
                                     + f" && planned == {len(roster)}")
                      for name, roster in cases.items()]
        self.first = self.steps[0]["step"]
        self.names = ["web/src", "web/static", "web/engine", "web/data", "web/media", "web/package.json",
                      "tools/public_rail", "e2e/lib/runner.sh", "e2e/lib/web_artifacts.py",
                      f"e2e/{script}.sh", f"e2e/lib/{script}.py", "web/scripts/" + driver, "web/machines/src",
                      "web/scripts/ride_models.ts", "web/scripts/ride_cast.ts"]

    def inventory(self):
        tracked = git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *self.names).split("\0")
        paths = {name: ROOT / name for name in tracked if name and (ROOT / name).is_file()}
        paths.update({"standalone": Path(os.environ.get("SIMULATOR", WEB / "data/simulator.html")),
                      "wasm": WEB / "engine/dist/frr.wasm", "bun": executable("bun"), "node": executable("node"),
                      "python": Path(sys.executable), "chromium": executable(os.environ["FRR_CHROMIUM"])})
        for name in ("FRR_HARNESS_BIN",):
            if os.environ.get(name):
                paths[name] = executable(os.environ[name])
        for d in (WEB / "machines/dist", Path(os.environ["FRR_PLAYWRIGHT_CORE"])):
            require(d.is_absolute() and d.is_dir(), "missing " + str(d))
            paths.update({d.name + "/" + str(p.relative_to(d)): p for p in d.rglob("*")
                          if p.is_file() and "node_modules" not in p.relative_to(d).parts})
        three = Path(os.environ.get("THREE", ROOT.parent / "franken_threed/upstream/three.js"))
        for folder in ("build", "examples/jsm"):
            paths.update({"three/" + str(p.relative_to(three)): p for p in (three / folder).rglob("*.js")})
        require({"three/build/three.webgpu.js", "web/data/stage/line.json", "web/data/stage/kits.bin.gz",
                 "web/data/national/routes.json", "web/data/national/lines.bin.gz", "web/data/national/facts.bin.gz",
                 "web/data/national/service.json", "web/src/build.ts"} <= paths.keys(), "missing site input")
        return {name: sha(path) for name, path in paths.items()}

    def plan(self):
        plant = os.environ.get("E2E_PLANT", "")
        require(plant in ("", self.plant), "unknown plant")
        info = dict(revision=git("rev-parse", "HEAD"), host=[platform.system(), platform.machine()],
                    changed=git("status", "--porcelain=v1", "--untracked-files=all", "--", *self.names).splitlines(),
                    sha256=self.inventory(), cases=self.cases, basis=self.basis,
                    build="bun run build", minify=os.environ.get("MINIFY") != "0")
        print(json.dumps(dict(bead=self.bead, steps=self.steps, plant=plant or None, breakdown=info),
                         separators=(",", ":")))

    def run(self, name):
        run = Path.cwd()
        plan = read(run / "plan.json")
        plant = os.environ.get("E2E_PLANT", "")
        require(plan["bead"] == self.bead and plan["steps"] == self.steps and name in self.cases
                and (plan.get("plant") or "") == plant and plan["breakdown"]["cases"] == self.cases
                and plan["breakdown"]["basis"] == self.basis, "changed plan")
        inputs = plan["breakdown"]["sha256"]
        require(self.inventory() == inputs, "site input drift before " + name)
        directory = run / name
        directory.mkdir()
        site = run / (name if name in self.rebuild else self.first) / "site"
        began = time.monotonic_ns()
        calls = []

        def child(label, tool, *args, **env):
            binary = executable(tool)
            require(sha(binary) == inputs[tool], "tool changed " + tool)
            command = [str(binary), *map(str, args)]
            with (directory / (label + ".stdout")).open("xb") as out, (directory / (label + ".stderr")).open("xb") as err:
                result = subprocess.run(command, cwd=WEB, env={**os.environ, **env},
                                        stdout=out, stderr=err, timeout=5400)
            calls.append(dict(argv=command, cwd=str(WEB), exit=result.returncode))
            save(directory / (label + ".invocation.json"), calls[-1])
            require(result.returncode == 0, f"{label} failed with exit {result.returncode}, see {directory}")

        roster = site.parent / "site.json"
        if name != self.first:
            self.verify_files(run, read(run / (self.first + ".json")))
        if name == self.first or name in self.rebuild:
            child("build", "bun", "run", "build", OUT_DIR=str(site))
            save(roster, site_files(site))
            require(sha(roster) == sha(run / self.first / "site.json"), "different fresh build")
        assets = read(roster)
        require(assets and assets == site_files(site), "site changed before browser")
        child("browser", "node", self.driver, name, site, directory)
        data = read(directory / "browser.json")
        require(data["version"] and not data["errors"] and any(p.endswith(".wasm") for p in data["assets"]),
                "missing browser, page error or engine")
        for path, digest in data["assets"].items():
            key = path.lstrip("/") + ("index.html" if path.endswith("/") else "")
            require(assets.get(key) == digest, "asset mismatch " + path)
        require(inputs == self.inventory() and assets == site_files(site), "site changed during " + name)
        checks = self.compare(name, directory, data, plant)
        save(directory / "checks.json", checks)
        refs = {key: sha(run / key) for key in sorted(self.replay_paths(run, name))}
        result = dict(**checks, step=name, planned=len(self.cases[name]), calls=calls, replay=refs,
                      site_sha256=sha(roster), utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                      duration_ms=(time.monotonic_ns() - began) // 1_000_000)
        save(run / (name + ".json"), result)
        print(name, checks["checked"], checks["violations"], checks["first"])

    def replay_paths(self, run, name):
        site = run / (name if name in self.rebuild else self.first) / "site"
        return {str(p.relative_to(run)) for p in (run / name).rglob("*")
                if p.is_file() and site not in p.parents}

    def verify_files(self, run, result):
        name = result["step"]
        require(name in self.cases, "unknown replay step")
        folder = run / name
        require(folder.resolve().parent == run.resolve(), "step outside run directory")
        refs = result["replay"]
        fresh = name == self.first or name in self.rebuild
        labels = ["build", "browser"] if fresh else ["browser"]
        required = {"checks.json", "browser.json", "events.jsonl"}
        required.update(label + ext for label in labels for ext in (".invocation.json", ".stdout", ".stderr"))
        if fresh:
            required.add("site.json")
        require(all(name + "/" + key in refs for key in required) and
                set(refs) == self.replay_paths(run, name), "incomplete replay inventory for " + name)
        require(result["site_sha256"] == sha(run / self.first / "site.json") and
                (not fresh or result["site_sha256"] == sha(folder / "site.json")), "changed site roster")
        for key, digest in refs.items():
            p = run / key
            require(p.resolve().is_relative_to(folder.resolve()) and sha(p) == digest, "changed replay input " + key)
        if fresh:
            site = read(folder / "site.json")
            require(site and site == site_files(folder / "site"), "changed site files for " + name)
        calls = [read(folder / (label + ".invocation.json")) for label in labels]
        require(result["calls"] == calls and all(type(c["exit"]) is int and c["exit"] == 0 for c in calls),
                "changed child commands for " + name)
        checks = read(folder / "checks.json")
        require(all(result[k] == v for k, v in checks.items()), "stored checks changed")

    def verify(self, run, status, plant):
        info = read(run / "plan.json")
        valid = read(run / "validate_log.json")
        log = [json.loads(line) for line in (run / "log.jsonl").read_text().splitlines()]
        require(len(log) == len(self.steps) + 1 and valid["exit_code"] == int(status)
                and valid["verdict"]["verdict"] == "Valid" and valid["verdict"]["met"] is (status == "0")
                and valid["records"] == log, "invalid runner output")
        summary, manifest = log[-1], read(run / "run_manifest.json")
        require(summary["tag"] == "summary" and summary["run_manifest"] == "run_manifest.json"
                and not summary["faults"] and all(row["bead"] == self.bead and row["script"] == self.script
                and row["run_id"] == info["run_id"] and (row.get("plant") or "") == plant
                for row in (info, summary, manifest)), "run identity")
        require(manifest["plan"] == "plan.json" and info["steps"] == self.steps and info["breakdown"]["sha256"]
                and info["breakdown"]["cases"] == self.cases and info["breakdown"]["basis"] == self.basis, "plan")
        counts = tuple(summary[k] for k in ("passed", "failed", "skipped", "unexecuted"))
        require(summary["denominator"] == sum(counts) == len(self.steps), "step coverage")
        first_miss = None
        for entry, spec in zip(log[:-1], self.steps):
            name = spec["step"]
            require(entry["tag"] == "artifact_step" and entry["step"] == name and entry["run_id"] == info["run_id"]
                    and entry["script"] == self.script and entry["ts_utc"] and entry["duration_ms"] >= 0
                    and all(entry[k] is None for k in ("verb", "argv_digest", "world_digest", "artifact_digest",
                            "input_digest", "output_digest", "exit_code", "refusal_code", "flags", "claim_type", "reality")),
                    "step fields " + name)
            if first_miss is not None:
                require(entry["verdict"] == "unexecuted", "executed after failure")
                continue
            path = run / spec["object"]
            require(entry["object"] == spec["object"] and entry["digest"] == "sha256:" + sha(path)
                    and entry["predicate"] == spec["predicate"] and entry["child_exit"] == 0, "step evidence " + name)
            result = read(path)
            self.verify_files(run, result)
            require(result["step"] == name and result["planned"] == len(self.cases[name]), "wrong roster")
            if entry["verdict"] == "pass":
                require(result["checked"] == result["planned"] and result["violations"] == 0
                        and result["first"] is None, "false pass " + name)
            else:
                require(entry["verdict"] == "fail" and summary["first_failing"] == name
                        and (result["checked"] != result["planned"] or result["violations"] > 0), "unexplained stop")
                first_miss = result

        if plant:
            expected, field = self.defect
            index = list(self.cases).index(expected)
            require(plant == self.plant and status == "2" and counts == (index, 1, 0, len(self.steps)-index-1)
                    and summary["first_failing"] == expected and first_miss and first_miss["violations"] == 1
                    and first_miss["checked"] == first_miss["planned"] and first_miss["first"] == field,
                    "unexpected plant result")
            pack = run / "crash_pack"
            require(read(pack / "bundle.json")["failing_step"] == expected
                    and read(pack / "failing_record.json") == log[index] and read(pack / "plan.json") == info,
                    "missing crash pack")
        elif status == "0":
            require(counts == (len(self.steps), 0, 0, 0) and not first_miss
                    and summary["first_failing"] is None, "partial pass")
        else:
            require(first_miss and counts[1] == 1, "unexpected unmet run")

    def main(self, args):
        if args == ["plan"]:
            self.plan()
        elif len(args) == 4 and args[0] == "verify":
            self.verify(Path(args[1]), args[2], args[3])
        else:
            require(len(args) == 1 and args[0] in self.cases, "unknown operation")
            self.run(args[0])
