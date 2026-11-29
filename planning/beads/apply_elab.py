#!/usr/bin/env python3
"""Apply one checked elaboration slice to br (descriptions, WP epics, split children). Serial, idempotent.

For each file in planning/beads/elab/<SLICE>/:
  BD-nnnn.md            -> br update <bead> --description-file  (only when its hash changed)
  WP-nn.md              -> br update <wp epic> --description-file
  BD-nnnn.children.json -> br create each child (--parent <bead>, external ref frr:BD-nnnn.k),
                           then its blocking edges (siblings and BD beads), each only when absent
State: id_map_r7.json (children added) and applied_r7.json (sha256 per applied file).
All mutations go through the br CLI. Nothing is deleted. Child removal or renaming is never automatic:
a child key that disappears from a children file is reported, never closed or deleted.

Usage: python3 -I apply_elab.py <SLICE> [--dry-run]
"""
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
SL = sys.argv[1]
DRY = "--dry-run" in sys.argv
D = HERE / "elab" / SL
seed = json.loads((HERE / "seed_r7.json").read_text(encoding="utf-8"))
slices = json.loads((HERE / "slices.json").read_text(encoding="utf-8"))
MAP = HERE / "id_map_r7.json"
APPLIED = HERE / "applied_r7.json"
idmap = json.loads(MAP.read_text(encoding="utf-8"))
applied = json.loads(APPLIED.read_text(encoding="utf-8")) if APPLIED.exists() else {}
ENV = dict(os.environ, RUST_LOG="error")
COMMON = ["--lock-timeout", "15000", "--no-auto-flush", "--actor", f"elab-{SL}"]
counts = {"desc": 0, "wp": 0, "child_new": 0, "child_desc": 0, "edges": 0, "skipped": 0}


def br(*args):
    if DRY:
        return subprocess.CompletedProcess(args, 0, stdout="DRY", stderr="")
    for attempt in range(4):
        p = subprocess.run(["br", *args, *COMMON], cwd=ROOT, env=ENV, capture_output=True, text=True)
        if p.returncode == 0:
            return p
        if "lock" in (p.stderr + p.stdout).lower() and attempt < 3:
            time.sleep(2 + 3 * attempt)
            continue
        sys.exit(f"br {' '.join(args[:3])} failed: {p.stderr.strip()[:400]} {p.stdout.strip()[:300]}")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def save():
    if DRY:
        return
    for path, obj in ((MAP, idmap), (APPLIED, applied)):
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(obj, indent=1, sort_keys=True), encoding="utf-8")
        tmp.replace(path)


# refuse to apply a slice whose checker has errors
chk = subprocess.run([sys.executable, "-I", str(HERE / "check_elab.py"), SL, "--quiet"], capture_output=True, text=True)
if chk.returncode != 0:
    sys.exit(f"checker reports errors for {SL}; fix them first:\n{chk.stdout[-600:]}")

MSNAME = None  # milestone labels come from the parent's existing labels


def parent_labels(bid):
    p = subprocess.run(["br", "show", idmap[f"frr:{bid}"], "--json"], cwd=ROOT, env=ENV, capture_output=True, text=True)
    d = json.loads(p.stdout)
    d = d[0] if isinstance(d, list) else d
    return [l for l in (d.get("labels") or []) if l.startswith(("wp:", "ms:"))]


for w in slices[SL]["wps"]:
    f = D / f"{w}.md"
    key = f"{SL}/{f.name}"
    if f.exists() and applied.get(key) != sha(f):
        br("update", idmap[f"frr:{w}"], "--description-file", str(f))
        applied[key] = sha(f); counts["wp"] += 1; save()

for b in slices[SL]["beads"]:
    f = D / f"{b}.md"
    key = f"{SL}/{f.name}"
    if applied.get(key) != sha(f):
        br("update", idmap[f"frr:{b}"], "--description-file", str(f))
        applied[key] = sha(f); counts["desc"] += 1; save()
    else:
        counts["skipped"] += 1

for b in slices[SL]["beads"]:
    cf = D / f"{b}.children.json"
    if not cf.exists():
        continue
    kids = json.loads(cf.read_text(encoding="utf-8"))
    plabels = parent_labels(b) if not DRY else []
    known_keys = {k["key"] for k in kids}
    stale = sorted(e[4:] for e in idmap if e.startswith(f"frr:{b}.") and e[4:] not in known_keys)
    if stale:
        print(f"NOTE {b}: children no longer in the file (left untouched): {stale}")
    for k in kids:
        ext = f"frr:{k['key']}"
        df = D / k["description_file"]
        dkey = f"{SL}/{df.name}"
        if ext not in idmap:
            labels = ",".join([f"kind:{k['type']}", "seed:child", f"childof:{b}"] + plabels)
            p = br("create", "--title", k["title"], "-t", k["type"], "-p", str(k["priority"]),
                   "--parent", idmap[f"frr:{b}"], "--external-ref", ext, "-l", labels,
                   "--acceptance-criteria", k["acceptance"], "--description-file", str(df), "--silent")
            idmap[ext] = p.stdout.strip().splitlines()[-1] if not DRY else f"DRY-{k['key']}"
            applied[dkey] = sha(df); counts["child_new"] += 1; save()
        elif applied.get(dkey) != sha(df):
            br("update", idmap[ext], "--description-file", str(df), "--title", k["title"],
               "--acceptance-criteria", k["acceptance"])
            applied[dkey] = sha(df); counts["child_desc"] += 1; save()
    for k in kids:
        cid = idmap[f"frr:{k['key']}"]
        present = set()
        if not DRY:
            cur = subprocess.run(["br", "dep", "list", cid, "--format", "json"], cwd=ROOT, env=ENV, capture_output=True, text=True)
            present = {x["depends_on_id"] for x in json.loads(cur.stdout or "[]") if x.get("type") == "blocks"}
        for dep in k["depends_on"]:
            tid = idmap.get(f"frr:{dep}")
            if tid is None:
                sys.exit(f"{k['key']}: dependency {dep} has no tracker ID")
            if tid in present:
                continue
            br("dep", "add", cid, tid, "--metadata", json.dumps({"plan": "elab child", "slice": SL}))
            counts["edges"] += 1

br("sync", "--flush-only")
print(f"[{SL}] applied: {counts}{' (dry run)' if DRY else ''}")
