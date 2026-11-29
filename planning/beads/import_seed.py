#!/usr/bin/env python3
"""Seed import of the plan's §45 graph into br (plan §45.1 contract; ID-55; ID-58 (e)).

Resumable and idempotent:
- resolves every WP epic and bead by external ref (frr:WP-nn, frr:BD-nnnn) before creating it;
- writes the ID map after every creation;
- adds each blocking edge only when it is absent.

All mutations go through the `br` CLI. Nothing is ever deleted.

Usage: python3 -I import_seed.py <seed.json> <project_root>
"""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

seed = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
ROOT = Path(sys.argv[2])
HERE = Path(__file__).resolve().parent
MAP = HERE / "id_map_r7.json"
SKEL = HERE / "skeleton"
SKEL.mkdir(exist_ok=True)
ENV = dict(os.environ, RUST_LOG="error")
COMMON = ["--lock-timeout", "15000", "--no-auto-flush", "--actor", "seed-import-r7"]


def br(*args, check=True):
    for attempt in range(4):
        p = subprocess.run(["br", *args, *COMMON], cwd=ROOT, env=ENV, capture_output=True, text=True)
        if p.returncode == 0 or not check:
            return p
        if "lock" in (p.stderr + p.stdout).lower() and attempt < 3:
            time.sleep(2 + attempt * 3)
            continue
        sys.exit(f"br {' '.join(args[:3])} failed ({p.returncode}): {p.stderr.strip()[:400]} {p.stdout.strip()[:400]}")


def log(msg):
    print(time.strftime("%H:%M:%S"), msg, flush=True)


# ---------------------------------------------------------------- init (only if absent)
if not (ROOT / ".beads").exists():
    p = subprocess.run(["br", "init", "--prefix", "frr"], cwd=ROOT, env=ENV, capture_output=True, text=True)
    if p.returncode != 0:
        sys.exit(f"br init failed: {p.stderr}")
    log("br init --prefix frr")

# ---------------------------------------------------------------- existing issues by external ref
def existing():
    p = br("list", "--json", "--all", "--limit", "100000")
    d = json.loads(p.stdout or "[]")
    d = d.get("issues", d) if isinstance(d, dict) else d
    return {i.get("external_ref"): i["id"] for i in d if i.get("external_ref")}


idmap = json.loads(MAP.read_text()) if MAP.exists() else {}
idmap.update(existing())


def save():
    tmp = MAP.with_suffix(".tmp")
    tmp.write_text(json.dumps(idmap, indent=1, sort_keys=True), encoding="utf-8")
    tmp.replace(MAP)


# ---------------------------------------------------------------- milestones (same rule as i6_rules_r5.mile, R40)
MS = {"Week 0": -1, "M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 4, "M5": 5, "M6": 6}
MSNAME = {-1: "W0", 0: "M0", 1: "M1", 2: "M2", 3: "M3", 4: "M4", 5: "M5", 6: "M6", 9: "MP"}


def span(cell):
    base = cell.split(";")[0]
    toks = re.findall(r"Week 0|M[0-6]", base)
    vals = [MS[t] for t in toks]
    if not vals:
        return set()
    if "–" in base and len(vals) >= 2:
        return set(range(min(vals), max(vals) + 1))
    return set(vals)


def exceptions(cell):
    out = {}
    for m in re.finditer(r"(M[0-6]) for ((?:BD-\d{4}(?:,? and |, )?)+)", cell):
        for b in re.findall(r"BD-\d{4}", m.group(2)):
            out[b] = MS[m.group(1)]
    return out


EXC = {}
for w in seed["wps"].values():
    EXC.update(exceptions(w["milestone"]))
TABLE = {"45.3": 0, "45.4": 1, "45.5": 2}


def mile(b):
    bead = seed["beads"][b]
    wcell = seed["wps"][bead["wp"]]["milestone"]
    t = TABLE.get(bead["table"])
    if t == 0 and wcell.strip() == "Week 0":
        return -1
    if t is not None:
        return t
    if b in EXC and EXC[b] >= 3:
        return EXC[b]
    sp = {x for x in span(wcell) if x >= 3}
    return min(sp) if sp else 9


# ---------------------------------------------------------------- ID-55 purposes (§45.1 map; ID-58 (e) tags the 26 pre-r7 rows)
P = []  # (consumer, producer, purpose)
def tag(consumers, producers, purpose):
    for c in consumers.split():
        for p_ in producers.split():
            P.append((f"BD-{c}", f"BD-{p_}", purpose))

# pre-r7 rows (tagged by the conversion, ID-58 (e))
tag("0043 0100 0092", "0013", "contract")
tag("0095", "0012", "build")
tag("0111", "0071", "contract")
tag("0122", "0014", "build")
tag("0126", "0122", "contract")
tag("0153", "0040", "build")
tag("0068", "0011", "qualification")
tag("0182", "0085", "build")
tag("0191", "0079", "qualification")
tag("0194", "0097", "build"); tag("0194", "0137", "contract")
tag("0213", "0052", "contract"); tag("0216", "0097", "build"); tag("0219", "0084", "qualification")
tag("0224", "0176", "qualification"); tag("0225", "0139", "qualification")
tag("0228", "0134", "qualification"); tag("0228", "0143", "contract")
tag("0230", "0091 0104 0111", "build")
tag("0234", "0043 0122", "contract")
tag("0240", "0084", "qualification"); tag("0247", "0242", "qualification")
tag("0250", "0025 0044 0064", "build")
tag("0073", "0044", "build")
tag("0143", "0147", "build")
tag("0101", "0047", "build")
tag("0191", "0142", "build")
tag("0157", "0090", "build")
tag("0153 0285", "0290", "build")
tag("0154", "0083", "build")
tag("0230", "0284 0289 0291", "build")
tag("0231", "0289", "build")
# r7 rows (tagged in the plan)
tag("0062", "0333", "contract")
tag("0142", "0032", "build")
tag("0068", "0347", "qualification")
tag("0095", "0328", "build"); tag("0126 0158", "0330", "qualification")
tag("0102", "0327", "contract")
tag("0111", "0350 0352", "contract")
tag("0121", "0360", "contract")
tag("0138 0341", "0344", "contract")
tag("0162 0337 0365", "0305", "contract")
tag("0168 0367", "0334", "qualification")
tag("0175", "0351 0353 0357", "qualification")
tag("0176", "0332 0348", "qualification")
tag("0196", "0335", "qualification"); tag("0201", "0338", "qualification")
tag("0227", "0343", "qualification"); tag("0258", "0342", "qualification")
tag("0224", "0362", "qualification")
tag("0241", "0366", "build"); tag("0366", "0358", "contract")
tag("0249", "0373 0375 0377", "qualification")
tag("0256", "0356 0387 0388 0389 0391 0393 0395 0396 0398 0401", "qualification")
tag("0263", "0402 0403", "qualification")
tag("0266", "0365", "qualification")
PURPOSE = {(c, p_): pu for c, p_, pu in P}
bad = [(c, p_) for (c, p_) in PURPOSE if p_ not in seed["beads"].get(c, {}).get("depends_on", [])]
if bad:
    sys.exit(f"ID-55 purpose rows not present as Depends-on edges: {bad}")

# ---------------------------------------------------------------- WP epics
beads_by_wp = {}
for b in seed["beads"].values():
    beads_by_wp.setdefault(b["wp"], []).append(b)
PRI = {"P0": "0", "P1": "1", "P2": "2", "P3": "3"}

for wid, w in seed["wps"].items():
    ext = f"frr:{wid}"
    if ext in idmap:
        continue
    kids = sorted(beads_by_wp.get(wid, []), key=lambda b: b["id"])
    pri = min((int(PRI[b["priority"]]) for b in kids), default=2)
    ms0 = min((mile(b["id"]) for b in kids), default=9)
    desc = SKEL / f"{wid}.md"
    desc.write_text(
        f"# {wid} — {w['title']}\n\n"
        f"Work-package epic from the plan's §44.2 table (COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md, round 7). "
        f"Its child beads are the plan's §45 seed beads for this WP. Elaboration is pending (beads conversion phase 2).\n\n"
        f"- **Scope:** {w['scope']}\n- **Crates and modules owned (extends):** {w['crates']}\n"
        f"- **Milestone:** {w['milestone']}\n- **Depends on (WPs):** {w['depends_on']}\n"
        f"- **Gates closed:** {w['gates']}\n- **Size:** {w['size']}\n\n"
        f"**Child seed beads ({len(kids)}):** " + ", ".join(b["id"] for b in kids) + "\n",
        encoding="utf-8")
    p = br("create", "--title", f"{wid} {w['title']}", "-t", "epic", "-p", str(pri),
           "--external-ref", ext, "-l", f"wp:{wid},kind:wp,ms:{MSNAME[ms0]}",
           "--description-file", str(desc), "--silent")
    idmap[ext] = p.stdout.strip().splitlines()[-1]
    save()
    log(f"WP {wid} -> {idmap[ext]}")

# ---------------------------------------------------------------- beads
order = sorted(seed["beads"])
OVR = json.loads((HERE / "title_overrides.json").read_text(encoding="utf-8")) if (HERE / "title_overrides.json").exists() else {}
for n, bid in enumerate(order, 1):
    ext = f"frr:{bid}"
    if ext in idmap:
        continue
    b = seed["beads"][bid]
    m = MSNAME[mile(bid)]
    typ = "epic" if b["outline"] else b["kind"]
    deps = ", ".join(f"{d} ({seed['beads'][d]['title'][:90]})" for d in b["depends_on"]) or "none (root)"
    desc = SKEL / f"{bid}.md"
    desc.write_text(
        f"# {bid} — {b['title']}\n\n"
        f"Seed bead from the plan's §{b['table']} table (COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md, round 7, line {b['plan_line']}). "
        f"Plan kind: {b['kind']}. WP: {b['wp']} ({seed['wps'][b['wp']]['title']}). Milestone: {m}. "
        f"{'Outline bead: an epic, split into detailed child beads under the §45.1 split rule; this issue keeps the acceptance. ' if b['outline'] else ''}"
        f"Elaboration is pending (beads conversion phase 2).\n\n"
        + (f"**Plan title (verbatim; the tracker title is shortened, see planning/beads/title_overrides.json):** {b['title']}\n\n" if bid in OVR else "")
        + f"**Acceptance (verbatim from the plan):** {b['acceptance']}\n\n"
        f"**Depends on (producers; each is a blocking edge):** {deps}\n",
        encoding="utf-8")
    p = br("create", "--title", OVR.get(bid, b["title"]), "-t", typ, "-p", PRI[b["priority"]],
           "--parent", idmap[f"frr:{b['wp']}"], "--external-ref", ext,
           "-l", f"kind:{b['kind']},wp:{b['wp']},ms:{m},seed:{'outline' if b['outline'] else 'full'},plan:s{b['table'].replace('.', '-')}",
           "--acceptance-criteria", b["acceptance"], "--description-file", str(desc), "--silent")
    idmap[ext] = p.stdout.strip().splitlines()[-1]
    save()
    if n % 25 == 0:
        log(f"beads {n}/{len(order)}")
        br("sync", "--flush-only")
log("beads done")

# ---------------------------------------------------------------- edges
have = set()
p = br("list", "--json", "--all", "--limit", "100000")
for i in (json.loads(p.stdout) if p.stdout else []):
    pass  # list output omits dependencies; per-issue check below
added = 0
for n, bid in enumerate(order, 1):
    b = seed["beads"][bid]
    if not b["depends_on"]:
        continue
    cur = br("dep", "list", idmap[f"frr:{bid}"], "--format", "json")
    present = {d["depends_on_id"] for d in json.loads(cur.stdout or "[]") if d.get("type") == "blocks"}
    for d in b["depends_on"]:
        tid = idmap[f"frr:{d}"]
        if tid in present:
            continue
        pu = PURPOSE.get((bid, d))
        meta = {"plan": "§45.1 ID-55", "purpose": pu} if pu else {"plan": "§45 Depends on"}
        br("dep", "add", idmap[f"frr:{bid}"], tid, "--metadata", json.dumps(meta, ensure_ascii=False))
        added += 1
    if n % 50 == 0:
        log(f"edges: beads scanned {n}/{len(order)}, added {added}")
        br("sync", "--flush-only")
br("sync", "--flush-only")
log(f"edges done: added {added}; purposes tagged {len(PURPOSE)}")
