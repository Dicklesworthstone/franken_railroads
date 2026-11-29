#!/usr/bin/env python3
"""Churn between two br JSONL snapshots (polish-round steady-state meter). Read-only.

Usage: python3 -I churn.py <before.jsonl> <after.jsonl> [--by-slice slices.json]
Reports: issues added/removed; per-field changes (title, description, acceptance, priority, type, labels, status);
blocking edges added/removed; description lines changed as a share of all description lines (the churn %).
"""
import difflib
import json
import sys
from pathlib import Path


def load(p):
    out = {}
    for l in Path(p).read_text(encoding="utf-8").splitlines():
        if l.strip():
            r = json.loads(l)
            out[r["id"]] = r
    return out


def edges(r):
    return {(d["depends_on_id"], d.get("type")) for d in r.get("dependencies") or []}


a, b = load(sys.argv[1]), load(sys.argv[2])
added, removed = sorted(set(b) - set(a)), sorted(set(a) - set(b))
fields = {"title": 0, "description": 0, "acceptance_criteria": 0, "priority": 0, "issue_type": 0, "labels": 0, "status": 0}
e_add = e_rem = 0
lines_changed = 0
lines_total = sum(len((r.get("description") or "").splitlines()) for r in b.values())
touched = set()
for i in set(a) & set(b):
    ra, rb = a[i], b[i]
    for f in fields:
        va, vb = ra.get(f), rb.get(f)
        if f == "labels":
            va, vb = sorted(va or []), sorted(vb or [])
        if va != vb:
            fields[f] += 1
            touched.add(i)
    da, db = (ra.get("description") or "").splitlines(), (rb.get("description") or "").splitlines()
    if da != db:
        sm = difflib.SequenceMatcher(None, da, db, autojunk=False)
        lines_changed += sum(max(i2 - i1, j2 - j1) for tag, i1, i2, j1, j2 in sm.get_opcodes() if tag != "equal")
    ea, eb = edges(ra), edges(rb)
    e_add += len(eb - ea)
    e_rem += len(ea - eb)
    if ea != eb:
        touched.add(i)
for i in added:
    lines_changed += len((b[i].get("description") or "").splitlines())
    e_add += len(edges(b[i]))
pct = 100.0 * lines_changed / max(1, lines_total)
print(f"issues {len(a)} -> {len(b)}: added {len(added)}, removed {len(removed)}; touched {len(touched)}")
print("field changes: " + ", ".join(f"{k} {v}" for k, v in fields.items()))
print(f"edges added {e_add}, removed {e_rem}")
print(f"description lines changed {lines_changed} of {lines_total} ({pct:.1f}% churn)")
