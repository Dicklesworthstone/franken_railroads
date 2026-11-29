#!/usr/bin/env python3
"""Partition the tracker into polish scopes by milestone layer (read-only).

Each scope is (milestone set) × (a set of WPs) and holds about --size issues. WPs are bin-packed within a layer, so a
scope mixes WPs from different round-1 slices and an agent sees cross-slice hand-offs inside one milestone.
Issues whose description is unchanged since --baseline are listed first as "untouched".

Usage: python3 -I partition_round.py <current.jsonl> <baseline.jsonl> <out_dir> [--size 90]
Writes <out_dir>/_partition.json and <out_dir>/_partition.md.
"""
import json
import math
import sys
from pathlib import Path

cur_p, base_p, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
SIZE = int(sys.argv[sys.argv.index("--size") + 1]) if "--size" in sys.argv else 90
LAYERS = [("W0-M0", {"W0", "M0"}), ("M1", {"M1"}), ("M2", {"M2"}), ("M3", {"M3"}), ("M4", {"M4"}),
          ("M5-M6-MP", {"M5", "M6", "MP"})]


def load(p):
    out = {}
    for l in p.read_text(encoding="utf-8").splitlines():
        if l.strip():
            r = json.loads(l)
            out[r["id"]] = r
    return out


cur, base = load(cur_p), load(base_p)


def lab(r, pre):
    for l in r.get("labels") or []:
        if l.startswith(pre):
            return l[len(pre):]
    return None


scopes = []
for name, mss in LAYERS:
    members = [r for r in cur.values() if lab(r, "ms:") in mss and (r.get("external_ref") or "").startswith("frr:")]
    by_wp = {}
    for r in members:
        by_wp.setdefault(lab(r, "wp:") or "-", []).append(r)
    nbins = max(1, math.ceil(len(members) / SIZE))
    bins = [{"wps": [], "issues": []} for _ in range(nbins)]
    for wp, rs in sorted(by_wp.items(), key=lambda kv: -len(kv[1])):
        b = min(bins, key=lambda x: len(x["issues"]))
        b["wps"].append(wp)
        b["issues"].extend(rs)
    for i, b in enumerate(bins):
        keys = sorted((r.get("external_ref") or "")[4:] for r in b["issues"])
        untouched = sorted((r.get("external_ref") or "")[4:] for r in b["issues"]
                           if r["id"] in base and base[r["id"]].get("description") == r.get("description"))
        scopes.append({"scope": f"{name}-{chr(97 + i)}" if nbins > 1 else name, "ms": sorted(mss),
                       "wps": sorted(b["wps"]), "count": len(keys), "untouched": untouched, "issues": keys})
out.mkdir(parents=True, exist_ok=True)
(out / "_partition.json").write_text(json.dumps(scopes, indent=1) + "\n", encoding="utf-8")
lines = ["# Polish scopes by milestone layer", "", f"Target size {SIZE}. Scope = milestone labels × WP labels.", "",
         "| Scope | Milestones | WPs | Issues | Untouched since baseline |", "|---|---|---|---|---|"]
for s in scopes:
    lines.append(f"| {s['scope']} | {', '.join(s['ms'])} | {', '.join(s['wps'])} | {s['count']} | {len(s['untouched'])} |")
(out / "_partition.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("\n".join(lines))
