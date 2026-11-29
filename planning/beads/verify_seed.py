#!/usr/bin/env python3
"""Round-trip check of the br tracker against the parsed seed graph (§45.1 / §44.4 rule 21 spirit).

Reads .beads/issues.jsonl after `br sync --flush-only`. Read-only.
Usage: python3 -I verify_seed.py <project_root>
"""
import json
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
HERE = Path(__file__).resolve().parent
seed = json.loads((HERE / "seed_r7.json").read_text(encoding="utf-8"))
ovr = json.loads((HERE / "title_overrides.json").read_text(encoding="utf-8"))
recs = [json.loads(l) for l in (ROOT / ".beads" / "issues.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
by_id = {r["id"]: r for r in recs}
by_ext = {r.get("external_ref"): r for r in recs if r.get("external_ref")}
errs = []

wp_ok = sum(1 for w in seed["wps"] if f"frr:{w}" in by_ext)
bd_ok = sum(1 for b in seed["beads"] if f"frr:{b}" in by_ext)
if wp_ok != len(seed["wps"]):
    errs.append(f"WP epics {wp_ok}/{len(seed['wps'])}")
if bd_ok != len(seed["beads"]):
    errs.append(f"beads {bd_ok}/{len(seed['beads'])}")

ext_of = {r["id"]: r.get("external_ref") for r in recs}
edges_seen, purposes, parent_bad = 0, 0, 0
for b, s in seed["beads"].items():
    r = by_ext.get(f"frr:{b}")
    if not r:
        continue
    want_title = ovr.get(b, s["title"])
    if r.get("title") != want_title:
        errs.append(f"{b}: title differs")
    want_type = "epic" if s["outline"] else s["kind"]
    if r.get("issue_type") != want_type:
        errs.append(f"{b}: type {r.get('issue_type')} != {want_type}")
    if str(r.get("priority")) != s["priority"][1:]:
        errs.append(f"{b}: priority {r.get('priority')} != {s['priority']}")
    labels = set(r.get("labels") or [])
    for need in (f"kind:{s['kind']}", f"wp:{s['wp']}"):
        if need not in labels:
            errs.append(f"{b}: label {need} missing")
    acc = r.get("acceptance_criteria") or r.get("acceptance") or ""
    if acc.strip() != s["acceptance"].strip():
        errs.append(f"{b}: acceptance differs")
    deps = r.get("dependencies") or []
    blocks = {ext_of.get(d["depends_on_id"]) for d in deps if d.get("type") == "blocks"}
    parents = {ext_of.get(d["depends_on_id"]) for d in deps if d.get("type") == "parent-child"}
    want = {f"frr:{x}" for x in s["depends_on"]}
    sanctioned = set()
    for d in deps:
        if d.get("type") != "blocks":
            continue
        try:
            meta = json.loads(d.get("metadata") or "{}")
        except Exception:  # noqa: BLE001
            meta = {}
        if meta.get("plan") in ("conversion ruling", "elab child") or str(meta.get("plan", "")).startswith("polish round"):
            sanctioned.add(ext_of.get(d["depends_on_id"]))
    extra_unsanctioned = blocks - want - sanctioned
    if want - blocks or extra_unsanctioned:
        errs.append(f"{b}: blocks differ: missing {sorted(want - blocks)} unsanctioned extra {sorted(extra_unsanctioned)}")
    sanctioned_extra_total = globals().setdefault("SANCTIONED", [0])
    sanctioned_extra_total[0] += len((blocks - want) & sanctioned)
    edges_seen += len(blocks & want)
    if parents != {f"frr:{s['wp']}"}:
        parent_bad += 1
        errs.append(f"{b}: parent {sorted(p for p in parents if p)} != frr:{s['wp']}")
    for d in deps:
        if d.get("type") == "blocks":
            try:
                m = json.loads(d.get("metadata") or "{}")
            except Exception:  # noqa: BLE001
                m = {}
            purposes += 1 if m.get("purpose") else 0

want_edges = sum(len(s["depends_on"]) for s in seed["beads"].values())
print(f"WP epics {wp_ok}/{len(seed['wps'])}; beads {bd_ok}/{len(seed['beads'])}; "
      f"blocking edges {edges_seen}/{want_edges}; purpose-tagged edges {purposes}; parent mismatches {parent_bad}; "
      f"total issues in JSONL {len(recs)}; sanctioned extra edges on seed beads {globals().get('SANCTIONED', [0])[0]}; "
      f"children {sum(1 for r in recs if (r.get('external_ref') or '').count('.'))}; "
      f"conversion-added {sum(1 for r in recs if (r.get('external_ref') or '').startswith('frr:BDX-'))}")
for e in errs[:40]:
    print("ERROR", e)
print("RESULT:", "PASS" if not errs else f"FAIL ({len(errs)})")
sys.exit(1 if errs else 0)
