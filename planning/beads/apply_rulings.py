#!/usr/bin/env python3
"""Apply the operator's conversion rulings (rulings_r7c.json) to br. Serial and idempotent; nothing is deleted.

Actions, in this order:
  new_beads   create conversion-added beads (external ref frr:BDX-nnnn) under their WP epic or a parent bead,
              then their blocking edges (depends_on) and the edges of their dependents
  edges       add ruled blocking edges between existing beads or children
  label_moves swap a milestone label on a bead (for example ms:M0 -> ms:M1)
  e2e_rule    (CV-5) give every issue whose "### E2E script" section names an e2e/*.sh script a blocking edge to
              BD-0049, the runner, unless it already reaches the runner. Issues the runner itself depends on are
              listed as "precedes the runner" and get no edge
Every edge is checked first. It is refused if it would make a cycle, counting both blocks and parent-child
links, or if it would make an earlier milestone depend on a later one (W0 < M0 < … < M6; MP is not ordered).
Each new edge carries metadata {"plan": "conversion ruling", "ruling": id, "purpose": …}.
The report goes to rulings_applied_r7c.md.

Usage: python3 -I apply_rulings.py [--dry-run]
"""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
DRY = "--dry-run" in sys.argv


def _opt(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


# Later operator rulings (for example after a polish round) pass their own file, report and plan tag:
#   apply_rulings.py --rulings polish/round-1/_operator_rulings.json --report polish/round-1/_operator_applied.md
#                    --plan "polish round 1 (operator ruling)" --actor polish-r1-operator
RULINGS = HERE / _opt("--rulings", "rulings_r7c.json")
CUSTOM = "--rulings" in sys.argv
PLAN_TAG = _opt("--plan", "conversion ruling")
ENV = dict(os.environ, RUST_LOG="error")
COMMON = ["--lock-timeout", "15000", "--no-auto-flush", "--actor", _opt("--actor", "conversion-rulings")]
R = json.loads(RULINGS.read_text(encoding="utf-8"))
# conversion authors' manifests (elab/_conversion/*.json) add new beads, edges and comments (default run only)
for mf in ([] if CUSTOM else sorted((HERE / "elab" / "_conversion").glob("*.json"))):
    part = json.loads(mf.read_text(encoding="utf-8"))
    for k in ("new_beads", "edges", "comments", "label_moves"):
        R.setdefault(k, []).extend(part.get(k, []))
if subprocess.run([sys.executable, "-I", str(HERE / "check_elab.py"), "--conversion", "--quiet"],
                  capture_output=True, text=True).returncode != 0:
    sys.exit("check_elab.py --conversion reports errors; fix them first")
MAP = HERE / "id_map_r7.json"
idmap = json.loads(MAP.read_text(encoding="utf-8"))
ORDER = {"W0": -1, "M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 4, "M5": 5, "M6": 6}
class _Report(list):
    """Report rows, echoed as they are made so progress survives an interrupted run."""

    def append(self, row):
        super().append(row)
        print(row, flush=True)


report = _Report()


def br(*args):
    if DRY:
        return subprocess.CompletedProcess(args, 0, stdout="DRY-new", stderr="")
    for attempt in range(4):
        p = subprocess.run(["br", *args, *COMMON], cwd=ROOT, env=ENV, capture_output=True, text=True)
        if p.returncode == 0:
            return p
        if "lock" in (p.stderr + p.stdout).lower() and attempt < 3:
            time.sleep(2 + 3 * attempt)
            continue
        sys.exit(f"br {' '.join(args[:3])} failed: {p.stderr.strip()[:400]}")


def load():
    subprocess.run(["br", "sync", "--flush-only", *COMMON], cwd=ROOT, env=ENV, capture_output=True)
    recs = [json.loads(l) for l in (ROOT / ".beads" / "issues.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
    g = {r["id"]: set() for r in recs}
    par = {}
    for r in recs:
        for d in r.get("dependencies") or []:
            if d.get("type") == "blocks":
                g[r["id"]].add(d["depends_on_id"])
            elif d.get("type") == "parent-child":
                par[r["id"]] = d["depends_on_id"]
    return {r["id"]: r for r in recs}, g, par


issues, G, PARENT = load()   # G: blocks edges only; PARENT: child -> parent
# issues created after the map was last saved (for example polish-round children) are known by their external ref
for _t, _r in issues.items():
    _e = _r.get("external_ref") or ""
    if _e.startswith("frr:"):
        idmap.setdefault(_e, _t)
KIDS = {}
for _c, _p in PARENT.items():
    KIDS.setdefault(_p, set()).add(_c)


def ms(tid):
    for l in issues.get(tid, {}).get("labels") or []:
        if l.startswith("ms:"):
            return l[3:]
    return None


def desc(n):
    out, stack = set(), [n]
    while stack:
        for c in KIDS.get(stack.pop(), ()):
            if c not in out:
                out.add(c)
                stack.append(c)
    return out


def anc(n):
    out = []
    while n in PARENT:
        n = PARENT[n]
        out.append(n)
    return out


def succ(n):
    """br semantics: a node waits on its own and its ancestors' blockers, and depending on an issue means
    depending on its whole subtree (epic containment participates in blocking cycles)."""
    out = set()
    for a in [n, *anc(n)]:
        for t in G.get(a, ()):
            out.add(t)
            out |= desc(t)
    return out


def reaches_any(starts, targets):
    seen, stack = set(), list(starts)
    while stack:
        n = stack.pop()
        if n in seen:
            continue
        seen.add(n)
        nxt = succ(n)
        if nxt & targets:
            return True
        stack.extend(nxt - seen)
    return False


def reaches(a, b):
    """True when a transitively waits on b."""
    return reaches_any({a}, {b})


def would_cycle(a, b):
    """Adding a -> b closes a cycle when b or its subtree already waits on a or a's subtree."""
    return reaches_any({b} | desc(b), {a} | desc(a))


EXTREF = {t: (r.get("external_ref") or "")[4:] for t, r in issues.items()}
_BYEXT = {v: k for k, v in EXTREF.items()}
RULE34_ROOTS = [_BYEXT[k] for k in ("BD-0331", "BD-0332", "BD-0328", "BD-0329", "BD-0330", "BD-0082") if k in _BYEXT]
RULE34_FORBID = {t for t, r in issues.items()
                 if "wp:WP-07" in (r.get("labels") or []) or EXTREF.get(t) in ("BD-0036", "BD-0305")}


def rule34_ok(a, b):
    """§44.4 rule 34: after adding a -> b, no root of the earliest loop or the generated family reaches a WP-07
    parser, BD-0036 or BD-0305."""
    G.setdefault(a, set()).add(b)
    try:
        seen, stack = set(RULE34_ROOTS), list(RULE34_ROOTS)
        while stack:
            for y in succ(stack.pop()):
                if y in RULE34_FORBID:
                    return False
                if y not in seen:
                    seen.add(y)
                    stack.append(y)
        return True
    finally:
        G[a].discard(b)


def tid_of(key):
    t = idmap.get(f"frr:{key}")
    if t is None:
        sys.exit(f"unknown key {key}")
    return t


def add_edge(rid, frm, to, purpose, why):
    a, b = tid_of(frm), tid_of(to)
    if b in G.get(a, set()):
        report.append(f"| {rid} | {frm} → {to} | already present | {why} |")
        return
    if would_cycle(a, b):
        report.append(f"| {rid} | {frm} → {to} | **refused: cycle** | {why} |")
        return
    ma, mb = ms(a), ms(b)
    if ma in ORDER and mb in ORDER and ORDER[mb] > ORDER[ma]:
        report.append(f"| {rid} | {frm} → {to} | **refused: milestone {ma} would wait on {mb}** | {why} |")
        return
    if not rule34_ok(a, b):
        report.append(f"| {rid} | {frm} → {to} | **refused: §44.4 rule 34 (parser in the earliest loop's closure)** | {why} |")
        return
    br("dep", "add", a, b, "--metadata", json.dumps({"plan": PLAN_TAG, "ruling": rid, "purpose": purpose, "why": why[:300]}))
    G.setdefault(a, set()).add(b)
    report.append(f"| {rid} | {frm} → {to} | added ({purpose}) | {why} |")


def save_map():
    if not DRY:
        tmp = MAP.with_suffix(".tmp")
        tmp.write_text(json.dumps(idmap, indent=1, sort_keys=True), encoding="utf-8")
        tmp.replace(MAP)


# ---- new beads
for nb in R.get("new_beads", []):
    ext = f"frr:{nb['id']}"
    df = HERE / nb["description_file"]
    if ext not in idmap:
        parent = idmap[f"frr:{nb['parent']}"] if nb.get("parent") else idmap[f"frr:{nb['wp']}"]
        labels = ",".join([f"kind:{nb['type']}", f"wp:{nb['wp']}", f"ms:{nb['ms']}", "seed:conversion", f"ruling:{nb['id']}"])
        p = br("create", "--title", nb["title"], "-t", nb["type"], "-p", str(nb["priority"]), "--parent", parent,
               "--external-ref", ext, "-l", labels, "--acceptance-criteria", nb["acceptance"],
               "--description-file", str(df), "--silent")
        idmap[ext] = p.stdout.strip().splitlines()[-1] if not DRY else f"DRY-{nb['id']}"
        issues[idmap[ext]] = {"labels": labels.split(",")}
        PARENT[idmap[ext]] = parent
        KIDS.setdefault(parent, set()).add(idmap[ext])
        G.setdefault(idmap[ext], set())
        save_map()
        report.append(f"| {nb['id']} | create in {nb['wp']} ({nb['ms']}) | created {idmap[ext]} | {nb['title'][:90]} |")
    else:
        report.append(f"| {nb['id']} | create | already present {idmap[ext]} | |")
# second pass: edges of the new beads, once every new bead exists (manifests may cite each other)
for nb in R.get("new_beads", []):
    for d in nb.get("depends_on", []):
        add_edge(nb["id"], nb["id"], d["bead"], d["purpose"], d.get("why", ""))
    for d in nb.get("dependents", []):
        add_edge(nb["id"], d["bead"], nb["id"], d["purpose"], d.get("why", ""))

# ---- ruled edges
for e in R.get("edges", []):
    add_edge(e["id"], e["from"], e["to"], e["purpose"], e.get("why", ""))

# ---- comment amendments (idempotent: each comment text starts with its "[CA-…]" marker)
for c in R.get("comments", []):
    t = tid_of(c["bead"])
    marker = f"[{c['id']}]"
    have = "" if DRY else subprocess.run(["br", "comments", t, "--json"], cwd=ROOT, env=ENV,
                                         capture_output=True, text=True).stdout
    if marker in have:
        report.append(f"| {c['id']} | comment on {c['bead']} | already present | |")
        continue
    br("comments", "add", t, "-m", f"{marker} {'Conversion ruling' if not CUSTOM else 'Operator ruling'}: {c['text']}")
    report.append(f"| {c['id']} | comment on {c['bead']} | added | {c['text'][:90]} |")

# ---- milestone label moves
for m in R.get("label_moves", []):
    t = tid_of(m["bead"])
    labels = issues[t].get("labels") or []
    if m["add"] in labels and m["remove"] not in labels:
        report.append(f"| {m['id']} | {m['bead']} {m['remove']} → {m['add']} | already moved | {m.get('why', '')} |")
        continue
    br("label", "remove", t, m["remove"])
    br("label", "add", t, m["add"])
    report.append(f"| {m['id']} | {m['bead']} {m['remove']} → {m['add']} | moved | {m.get('why', '')} |")

# ---- CV-5 e2e rule
if R.get("e2e_rule"):
    runner = tid_of("BD-0049")
    ext_of = {v: k[4:] for k, v in idmap.items()}
    pre, added = [], 0
    for t, r in sorted(issues.items()):
        text = r.get("description") or ""
        if "### E2E script" not in text or t == runner:
            continue
        sec = text.split("### E2E script", 1)[1].split("\n## ", 1)[0]
        if not re.search(r"e2e/[A-Za-z0-9_./-]+\.sh", sec):
            continue
        if reaches(t, runner):
            continue
        key = ext_of.get(t, t)
        # dated filers whose e2e runs on the Week-0 runner (BD-0007.3) never wait on BD-0049 (OR4-01, §44.4 rule 13)
        if key in R.get("e2e_skip", []):
            pre.append(f"{key} (skip: Week-0 runner)")
            continue
        if would_cycle(t, runner):
            pre.append(key)
            continue
        add_edge("ER-E2E", key, "BD-0049", "qualification", "ships a §45.2 script (CV-5)")
        added += int("| added (" in report[-1])
    report.append(f"| ER-E2E | summary | {added} edges added | precedes the runner (no edge): {', '.join(pre) or 'none'} |")

# ---- Cab rule (OR2-08): an issue whose e2e logs a `cab_step` runs `frr`, so it waits on BD-0053 (`frr-cli`) unless it
#      already reaches it. Refusals (cycle, W0 milestone, rule 34) are reported and get no edge.
if R.get("cab_rule"):
    cab = tid_of("BD-0053")
    ext_of = {v: k[4:] for k, v in idmap.items()}
    pre, added = [], 0
    for t, r in sorted(issues.items()):
        text = r.get("description") or ""
        if "### E2E script" not in text or t == cab:
            continue
        sec = text.split("### E2E script", 1)[1].split("\n## ", 1)[0]
        # step formats in use: "2. `cab_step` …", "- Step 10 `cab_step`: …", "| 3 | `cab_step` | …"
        if not re.search(r"^\s*(?:\d+\.|[-*]\s*Step\s+\d+:?|\|\s*\d+\s*\|)\s*\**`cab_step`", sec, re.M):
            continue
        if reaches(t, cab):
            continue
        key = ext_of.get(t, t)
        add_edge("OR2-08", key, "BD-0053", "qualification", "its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8)")
        if "| added (" in report[-1]:
            added += 1
        else:
            pre.append(key)
    report.append(f"| OR2-08 | summary | {added} edges added | refused or already present (no edge): {', '.join(pre) or 'none'} |")

# ---- refusal-registry rule (OR3-04): an issue that names an `RC-` code waits on BD-0014 (`frr-core::refusal`) unless
#      it already reaches it. BDX-0010 (the code proposals BD-0014's review consumes) gets no such edges.
if R.get("rc_rule"):
    reg = tid_of("BD-0014")
    ext_of = {v: k[4:] for k, v in idmap.items()}
    pre, added = [], 0
    for t, r in sorted(issues.items()):
        # epics are skipped: in br every child inherits its epic's blockers, so an epic edge would make a whole WP wait
        if t == reg or t in desc(reg) or r.get("issue_type") == "epic" or not re.search(r"\bRC-\d", r.get("description") or ""):
            continue
        if reaches(t, reg):
            continue
        key = ext_of.get(t, t)
        add_edge("OR3-04", key, "BD-0014", "contract", "names `RC-` refusal codes, which BD-0014's registry assigns (CV-6)")
        if "| added (" in report[-1]:
            added += 1
        else:
            pre.append(key)
    report.append(f"| OR3-04 | summary | {added} edges added | refused (no edge): {', '.join(pre) or 'none'} |")

# ---- ruled removals and metadata re-adds (operator only). A removal names the ruling; a re-add removes the edge and
#      adds it back with corrected metadata. Both are skipped when the edge is absent (idempotent).
for x in R.get("removals", []):
    a, b = tid_of(x["from"]), tid_of(x["to"])
    if b not in G.get(a, set()):
        report.append(f"| {x['id']} | remove {x['from']} → {x['to']} | absent | {x.get('why', '')} |")
        continue
    br("dep", "remove", a, b)
    G[a].discard(b)
    report.append(f"| {x['id']} | remove {x['from']} → {x['to']} | removed | {x.get('why', '')} |")
for x in R.get("metadata_readds", []):
    a, b = tid_of(x["from"]), tid_of(x["to"])
    if b in G.get(a, set()):
        br("dep", "remove", a, b)
        G[a].discard(b)
    add_edge(x["id"], x["from"], x["to"], x["purpose"], x["why"])

if not DRY:
    br("sync", "--flush-only")
out = HERE / _opt("--report", "rulings_applied_r7c.md")
if DRY:
    out = out.with_suffix(".dry.md")
out.write_text("# Conversion rulings: application report\n\n| Ruling | Action | Outcome | Note |\n|---|---|---|---|\n"
               + "\n".join(report) + "\n", encoding="utf-8")
print(f"{len(report)} report rows -> {out.name}; refused: {sum('refused' in r for r in report)}")
