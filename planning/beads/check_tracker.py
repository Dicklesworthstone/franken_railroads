#!/usr/bin/env python3
"""Tracker-level invariants after a polish round. Reads .beads/issues.jsonl (run `br sync --flush-only` first). Read-only.

Checks:
- every BD bead, child and BDX bead description keeps the ELAB template headings, in order, with no placeholder text
- no issue is closed or deleted relative to the baseline snapshot (pass --baseline <jsonl>)
- every blocking edge carries metadata naming its origin (seed, elab child, conversion ruling or polish round)
- §44.4 rule 34: the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 hold no WP-07 parser, BD-0036 or BD-0305
- milestone order: no issue waits, directly or on a subtree member, on a later milestone (br semantics; MP unordered)
- with --baseline: warn when a bead's total count of epistemic labels (HYPOTHESIS, DESIGN, FACT) falls below the baseline
Usage: python3 -I check_tracker.py <project_root> [--baseline <snapshot.jsonl>] [--from-db]
  --from-db reads the live .beads/beads.db read-only (no `br sync` needed); the default reads .beads/issues.jsonl
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
HEAD = ["## Why this bead exists", "## Scope: what to build", "## Design detail", "## Out of scope",
        "## Dependencies", "## Tests", "### Unit tests", "### E2E script", "## Acceptance criteria",
        "## Proof obligations, gates and kills", "## Close evidence", "## Risks and open items",
        "## Plan references"]
def _from_db(root):
    """Live state, read-only (SQLite mode=ro): lets polish agents check without `br sync`."""
    import sqlite3
    con = sqlite3.connect(f"file:{root / '.beads' / 'beads.db'}?mode=ro", uri=True)
    con.row_factory = sqlite3.Row
    out = {}
    for row in con.execute("select id, description, acceptance_criteria, status, external_ref, issue_type from issues"):
        out[row["id"]] = {**dict(row), "labels": [], "dependencies": []}
    for row in con.execute("select issue_id, label from labels"):
        if row["issue_id"] in out:
            out[row["issue_id"]]["labels"].append(row["label"])
    for row in con.execute("select issue_id, depends_on_id, type, metadata from dependencies"):
        if row["issue_id"] in out:
            out[row["issue_id"]]["dependencies"].append(dict(row))
    con.close()
    return list(out.values())


if "--from-db" in sys.argv:
    recs = _from_db(ROOT)
else:
    recs = [json.loads(l) for l in (ROOT / ".beads" / "issues.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
errs, warns = [], []
for r in recs:
    ext = r.get("external_ref") or ""
    if not re.match(r"frr:BDX?-\d{4}", ext):
        continue
    t = "\n" + (r.get("description") or "")
    pos = -1
    for h in HEAD:
        i = t.find("\n" + h)
        if i < 0:
            errs.append(f"{ext} ({r['id']}): heading missing: {h}")
        elif i < pos:
            warns.append(f"{ext}: heading out of order: {h}")
        pos = max(pos, i)
    if re.search(r"\b(TODO|TBD|FIXME|lorem)\b", t):
        errs.append(f"{ext}: placeholder text")
    if r.get("status") not in ("open", "in_progress", "blocked", None):
        errs.append(f"{ext}: status {r.get('status')} (nothing may be closed during planning)")
    for d in r.get("dependencies") or []:
        if d.get("type") != "blocks":
            continue
        try:
            meta = json.loads(d.get("metadata") or "{}")
        except Exception:  # noqa: BLE001
            meta = {}
        if not meta.get("plan"):
            errs.append(f"{ext}: blocking edge to {d['depends_on_id']} has no origin metadata")
# ---- graph checks under br semantics: a child waits on its ancestors' blockers, and depending on an issue
#      means depending on its whole subtree (epic containment)
BYID = {r["id"]: r for r in recs}
EXT = {r["id"]: (r.get("external_ref") or "")[4:] for r in recs}
G, PAR = {}, {}
for r in recs:
    for d in r.get("dependencies") or []:
        if d.get("type") == "blocks":
            G.setdefault(r["id"], set()).add(d["depends_on_id"])
        elif d.get("type") == "parent-child":
            PAR[r["id"]] = d["depends_on_id"]
KIDS = {}
for _c, _p in PAR.items():
    KIDS.setdefault(_p, set()).add(_c)


def _desc(n):
    out, st = set(), [n]
    while st:
        for c in KIDS.get(st.pop(), ()):
            if c not in out:
                out.add(c)
                st.append(c)
    return out


def _anc(n):
    out = []
    while n in PAR:
        n = PAR[n]
        out.append(n)
    return out


def _succ(n):
    out = set()
    for a in [n, *_anc(n)]:
        for t in G.get(a, ()):
            out.add(t)
            out |= _desc(t)
    return out


def _lab(i, pre):
    for l in BYID.get(i, {}).get("labels") or []:
        if l.startswith(pre):
            return l[len(pre):]
    return None


# §44.4 rule 34: the earliest loop and the generated family are parser-free
BY_EXT = {v: k for k, v in EXT.items()}
FORBID = {i for i in BYID if _lab(i, "wp:") == "WP-07" or EXT[i] in ("BD-0036", "BD-0305")}
for root in ("BD-0331", "BD-0332", "BD-0328", "BD-0329", "BD-0330", "BD-0082"):
    if root not in BY_EXT:
        continue
    seen, st, prev = {BY_EXT[root]}, [BY_EXT[root]], {}
    hit = None
    while st and hit is None:
        x = st.pop()
        for y in _succ(x):
            if y not in seen:
                seen.add(y)
                prev[y] = x
                st.append(y)
                if y in FORBID:
                    hit = y
                    break
    if hit is not None:
        path, y = [EXT[hit]], hit
        while y in prev:
            y = prev[y]
            path.append(EXT[y])
        errs.append(f"§44.4 rule 34: {root}'s closure reaches {EXT[hit]} via {' <- '.join(path)}")
# milestone order: no issue waits (directly, or on a subtree member) on a later milestone; MP is unordered
ORDER = {"W0": -1, "M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 4, "M5": 5, "M6": 6}
for a, targets in G.items():
    ma = _lab(a, "ms:")
    if ma not in ORDER:
        continue
    for t in targets:
        for x in {t} | _desc(t):
            mx = _lab(x, "ms:")
            if mx in ORDER and ORDER[mx] > ORDER[ma]:
                errs.append(f"milestone order: {EXT[a]} ({ma}) waits on {EXT[x]} ({mx}) via the edge to {EXT[t]}")
# OR3-04: BDX-0010 commits the rows of conversion-proposed refusal codes, so every emitter its code rows name must
# reach it (a warning: an agent may add the emitter to the row before it adds the edge)
if "BDX-0010" in BY_EXT:
    _bx = BY_EXT["BDX-0010"]
    _dd = (BYID[_bx].get("description") or "").split("## Design detail", 1)[-1].split("\n## Out of scope", 1)[0]
    _emit = set()
    for _l in _dd.splitlines():
        _m = re.match(r"\|\s*\d{3}\s*\|[^|]*\|([^|]*)\|", _l)
        if _m:
            _emit |= set(re.findall(r"BDX?-\d{4}(?:\.\d+)?", _m.group(1)))
    for _k in sorted(_emit):
        if _k not in BY_EXT or BY_EXT[_k] == _bx:
            continue
        _seen, _st, _hit = {BY_EXT[_k]}, [BY_EXT[_k]], False
        while _st and not _hit:
            for _y in _succ(_st.pop()):
                if _y == _bx:
                    _hit = True
                    break
                if _y not in _seen:
                    _seen.add(_y)
                    _st.append(_y)
        if not _hit:
            warns.append(f"{_k}: named as an emitter in a BDX-0010 code row but does not wait on BDX-0010 (OR3-04)")
if "--baseline" in sys.argv:
    base = sys.argv[sys.argv.index("--baseline") + 1]
    before = {json.loads(l)["id"] for l in Path(base).read_text(encoding="utf-8").splitlines() if l.strip()}
    now = {r["id"] for r in recs}
    gone = sorted(before - now)
    if gone:
        errs.append(f"issues missing relative to baseline: {gone[:20]}")
    # epistemic labels must not silently disappear: warn when a bead's count of a label drops below the baseline
    # (a ruling can legitimately turn HYPOTHESIS into DESIGN, so this is a warning to review, not an error)
    _lab_re = re.compile(r"\b(HYPOTHESIS|DESIGN|FACT)\b")
    def _counts(t):
        out = {}
        for m in _lab_re.findall(t or ""):
            out[m] = out.get(m, 0) + 1
        return out
    base_desc = {json.loads(l)["id"]: json.loads(l).get("description") for l in Path(base).read_text(encoding="utf-8").splitlines() if l.strip()}
    for r in recs:
        if r["id"] not in base_desc:
            continue
        b, c = _counts(base_desc[r["id"]]), _counts(r.get("description"))
        drops = {k: (b[k], c.get(k, 0)) for k in b if c.get(k, 0) < b[k]}
        if drops and sum(c.values()) < sum(b.values()):
            warns.append(f"{(r.get('external_ref') or '')[4:]}: epistemic labels dropped {drops} (review: ruling or loss?)")
for e in errs[:60]:
    print("ERROR", e)
for w in warns[:int(sys.argv[sys.argv.index("--max-warn") + 1]) if "--max-warn" in sys.argv else 20]:
    print("WARN ", w)
print(f"checked {sum(1 for r in recs if re.match(r'frr:BDX?-', r.get('external_ref') or ''))} issues: {len(errs)} errors, {len(warns)} warnings")
sys.exit(1 if errs else 0)
