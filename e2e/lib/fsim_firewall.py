"""BD-0061 e2e helper (`e2e/m0_fsim_firewall.sh`): prepares the planted inputs from `xtask/fixtures/` and turns each
checker's report into one flat JSON object the step predicates read (CV-8). Standard library only.

  prepare-deps <repo> <dir> fs-ports       scratch check-deps workspace (<dir>/ws) with frr-kernel -> fs-ports
  prepare-lifts <repo> <dir> lift-use|build-rs|unplanted
                                            scratch check-lifts tree (<dir>/ws) with the planted file
  prepare-tracker <repo> <out> <child> <blocker>
                                            the tracker export with one planted blocking edge between plan refs
  deps <report.json> <out>                  {violations, fsim_kill, kills, paths}
  lifts <report.json> <out>                 {violations, lift_no_fsim_use, no_runtime_validator}
  lifts-rule <report.json> <rule> <out>     {violations}: that rule's violations only
  plan <plan-check.jsonl> <out>             {violations, exit_ancestor_hits, paths}
"""
import hashlib
import json
import shutil
import sys
from pathlib import Path


def dump(obj, out):
    Path(out).write_text(json.dumps(obj, sort_keys=True, indent=1) + "\n")


def copytree(src, dst):
    shutil.copytree(src, dst, ignore=shutil.ignore_patterns("target"))


def prepare_deps(repo, d, plant):
    repo, d = Path(repo), Path(d)
    ws, stubs = d / "ws", d / "stubs"
    copytree(repo / "xtask/fixtures/check-deps/clean", ws)
    copytree(repo / "xtask/fixtures/fsim/stubs", stubs)
    real = (repo / "registries/closure_rules.toml").read_text()
    at = real.index('name = "fsim-dep-ban"')
    row = real[real.rindex("[[rule]]", 0, at):].replace("docs/delivery/gates/GATE-FSIM-RECONV", "gates/GATE-FSIM-RECONV")
    rules = ws / "closure_rules.toml"
    rules.write_text(rules.read_text() + "\n" + row)
    if plant == "fs-ports":
        m = ws / "crates/frr-kernel/Cargo.toml"
        m.write_text(m.read_text().replace("\n[dependencies]\n", f'\n[dependencies]\nfs-ports = {{ path = {json.dumps(str(stubs / "fs-ports"))} }}\n', 1))
        lib = ws / "crates/frr-kernel/src/lib.rs"
        lib.write_text(lib.read_text() + "\npub fn planted_fs_ports() -> u32 {\n    fs_ports::ID\n}\n")
    else:
        sys.exit(f"unknown deps plant {plant}")


def prepare_lifts(repo, d, plant):
    repo, d = Path(repo), Path(d)
    ws = d / "ws"
    copytree(repo / "xtask/fixtures/lifts/clean", ws)
    if plant == "lift-use":
        local = "crates/alpha/src/lifted/philox.rs"
        f = ws / local
        f.write_text(f.read_text() + (repo / "xtask/fixtures/fsim/plants/lifted_fsim_use.rs").read_text())
        reg = ws / "registries/lifts.toml"
        text = reg.read_text()
        at = text.index(f'local_path = "{local}"')
        start = at + text[at:].index('local_sha256 = "') + len('local_sha256 = "')
        end = start + text[start:].index('"')
        reg.write_text(text[:start] + "sha256:" + hashlib.sha256(f.read_bytes()).hexdigest() + text[end:])
    elif plant == "build-rs":
        (ws / "crates/frr-tool").mkdir(parents=True)
        shutil.copy(repo / "xtask/fixtures/fsim/plants/build_matdb_pack.rs", ws / "crates/frr-tool/build.rs")
    elif plant != "unplanted":
        sys.exit(f"unknown lifts plant {plant}")


def prepare_tracker(repo, out, child, blocker):
    issues = [json.loads(line) for line in (Path(repo) / ".beads/issues.jsonl").read_text().splitlines() if line.strip()]
    ident = {i.get("external_ref"): i["id"] for i in issues}
    c, b = ident[f"frr:{child}"], ident[f"frr:{blocker}"]
    for i in issues:
        if i["id"] == c:
            i.setdefault("dependencies", []).append({"issue_id": c, "depends_on_id": b, "type": "blocks"})
    Path(out).write_text("".join(json.dumps(i) + "\n" for i in issues))


def deps(report, out):
    r = json.loads(Path(report).read_text())
    hits = [x for x in r.get("details", []) if x.get("rule") == "fsim-dep-ban"]
    dump({"violations": r.get("violations"), "ineligible": r.get("ineligible"),
          "fsim_kill": sum(1 for x in hits if x.get("detail", "").startswith("KILL-KERN-FSDEP")),
          "kills": sorted({x.get("detail", "").split(":")[0] for x in hits}),
          "paths": [x.get("detail") for x in hits]}, out)


def lifts(report, out):
    r = json.loads(Path(report).read_text())
    v = r.get("violations", [])
    dump({"violations": len(v), "lift_no_fsim_use": sum(1 for x in v if x["rule"] == "lifts/lift-no-fsim-use"),
          "no_runtime_validator": sum(1 for x in v if x["rule"] == "lifts/no-runtime-validator"), "details": v}, out)


def lifts_rule(report, rule, out):
    r = json.loads(Path(report).read_text())
    dump({"violations": sum(1 for x in r.get("violations", []) if x["rule"] == rule), "rule": rule}, out)


def plan(jsonl, out):
    lines = [json.loads(x) for x in Path(jsonl).read_text().splitlines() if x.strip()]
    viol = [x for x in lines if x.get("rule") == "plan-check/no-upstream-critpath"]
    # The planted edge trips two sub-checks with the same path: the direct-edge check (a main-ladder issue blocked
    # by a Rail Mill issue) and the exit-closure walk. Step 7 is about the walk, so only its findings count here.
    planted = [x for x in viol if x.get("path") == ["BD-0176", "BD-0181"]]
    walk = [x for x in planted if "exit review's blocker closure" in x.get("detail", "")]
    dump({"violations": len(viol), "exit_ancestor_hits": len(walk), "direct_edge_hits": len(planted) - len(walk),
          "paths": [x.get("path") for x in viol]}, out)


cmd, *args = sys.argv[1:]
{"prepare-deps": prepare_deps, "prepare-lifts": prepare_lifts, "prepare-tracker": prepare_tracker, "deps": deps,
 "lifts": lifts, "lifts-rule": lifts_rule, "plan": plan}[cmd](*args)
