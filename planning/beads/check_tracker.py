#!/usr/bin/env python3
"""Tracker-level invariants after a polish round. Read-only, with separate planning and live epochs.

Checks:
- every BD bead, child and BDX bead description keeps the ELAB template headings, in order, with no placeholder text
- planning forbids closure, live requires a documented close, both reject deletions against --baseline
- every blocking edge carries metadata naming its origin (seed, elab child, conversion ruling or polish round)
- §44.4 rule 34: the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 hold no WP-07 parser, BD-0036 or BD-0305
- milestone order: no issue waits, directly or on a subtree member, on a later milestone (br semantics; MP unordered)
- with --baseline: warn when a bead's total count of epistemic labels (HYPOTHESIS, DESIGN, FACT) falls below the baseline
Usage: python3 -I check_tracker.py <project_root> [--baseline <snapshot.jsonl>] [--from-db] [--epoch planning|live] [--json]
  --from-db reads the live .beads/beads.db read-only (no `br sync` needed); the default reads .beads/issues.jsonl
"""
from functools import lru_cache
from graphlib import CycleError, TopologicalSorter
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from verify_seed import main, metadata, read_export, validate_seed

HEAD = ["## Why this bead exists", "## Scope: what to build", "## Design detail", "## Out of scope",
        "## Dependencies", "## Tests", "### Unit tests", "### E2E script", "## Acceptance criteria",
        "## Proof obligations, gates and kills", "## Close evidence", "## Risks and open items",
        "## Plan references"]


def validate(root, recs, epoch, baseline=None):
    errs, warns, stats = validate_seed(root, recs, epoch)
    for r in recs:
        ext = r.get("external_ref") or ""
        if not re.match(r"frr:BDX?-\d{4}", ext):
            continue
        t = "\n" + (r.get("description") or "") + "\n"
        pos = -1
        for h in HEAD:
            i = t.find("\n" + h + "\n")
            if i < 0:
                errs.append(f"{ext} ({r['id']}): heading missing: {h}")
            elif i < pos:
                (errs if epoch == "live" else warns).append(f"{ext}: heading out of order: {h}")
            pos = max(pos, i)
        if re.search(r"\b(TODO|TBD|FIXME|lorem)\b", t):
            errs.append(f"{ext}: placeholder text")
        if epoch == "live" and r.get("status") == "closed":
            if not r.get("closed_at") or not (r.get("close_reason") or "").strip():
                errs.append(f"{ext}: closed without a date or reason")
        elif r.get("status") not in ("open", "in_progress", "blocked", None):
            errs.append(f"{ext}: status {r.get('status')} (nothing may be closed during planning)")
        for d in r.get("dependencies") or []:
            if d.get("type") != "blocks":
                continue
            meta = metadata(d)
            if not meta.get("plan"):
                errs.append(f"{ext}: blocking edge to {d['depends_on_id']} has no origin metadata")
    graph_errors, graph_warnings = check_graph(recs, epoch)
    errs.extend(graph_errors)
    warns.extend(graph_warnings)
    if baseline is not None:
        originals = read_export(baseline)
        before = {row["id"] for row in originals}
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
        base_desc = {row["id"]: row.get("description") for row in originals}
        for r in recs:
            if r["id"] not in base_desc:
                continue
            b, c = _counts(base_desc[r["id"]]), _counts(r.get("description"))
            drops = {k: (b[k], c.get(k, 0)) for k in b if c.get(k, 0) < b[k]}
            if drops and sum(c.values()) < sum(b.values()):
                warns.append(f"{(r.get('external_ref') or '')[4:]}: epistemic labels dropped {drops} (review: ruling or loss?)")
    stats["checked"] = sum(1 for r in recs if re.match(r"frr:BDX?-", r.get("external_ref") or ""))
    return errs, warns, stats


def check_graph(recs, epoch):
    """A child inherits its ancestors' blockers. Each blocker includes its subtree."""
    errs, warns = [], []
    BYID = {r["id"]: r for r in recs}
    EXT = {r["id"]: (r.get("external_ref") or "")[4:] or r["id"] for r in recs}
    G, PAR = {}, {}
    for r in recs:
        for d in r.get("dependencies") or []:
            if d["depends_on_id"] not in BYID:
                errs.append(f"{r['id']}: missing dependency {d['depends_on_id']}")
                continue
            if d.get("type") == "blocks":
                G.setdefault(r["id"], set()).add(d["depends_on_id"])
            elif d.get("type") == "parent-child":
                if r["id"] in PAR:
                    errs.append(f"{r['id']}: multiple parents")
                PAR[r["id"]] = d["depends_on_id"]
        if epoch == "live" and EXT[r["id"]].startswith("BD"):
            parent = PAR.get(r["id"])
            # Elaborated tasks, tests and gates can themselves have children.
            # Only the top-level BD/BDX parent must be a work-package epic.
            key = EXT[r["id"]]
            packages = [l[3:] for l in r.get("labels", []) if l.startswith("wp:")]
            if parent is None:
                errs.append(f"{r['id']}: missing or invalid parent")
            elif "." in key and EXT[parent] != key.rsplit(".", 1)[0]:
                errs.append(f"{r['id']}: wrong parent {parent}")
            elif "." not in key and (BYID[parent]["issue_type"] != "epic" or packages != [EXT[parent]]):
                errs.append(f"{r['id']}: wrong parent {parent}")
    KIDS = {}
    for _c, _p in PAR.items():
        KIDS.setdefault(_p, set()).add(_c)


    @lru_cache(maxsize=None)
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
        while n in PAR and PAR[n] not in out:
            n = PAR[n]
            out.append(n)
        return out


    @lru_cache(maxsize=None)
    def _succ(n):
        out = set()
        for a in [n, *_anc(n)]:
            for t in G.get(a, ()):
                out.add(t)
                out |= _desc(t)
        return frozenset(out)

    def _via(n, target):
        """Recover parent/blocker/subtree hops collapsed by _succ."""
        owners = [n, *_anc(n)]
        subtree = [target, *_anc(target)]
        for ix, owner in enumerate(owners):
            for jx, blocker in enumerate(subtree):
                if blocker in G.get(owner, ()):
                    return subtree[1:jx + 1] + owners[ix:0:-1]
        # BD-0082 also includes its initial descendants, without a blocker.
        return subtree[1:subtree.index(n)] if n in subtree else []


    def _lab(i, pre):
        for l in BYID.get(i, {}).get("labels") or []:
            if l.startswith(pre):
                return l[len(pre):]
        return None


    # Include dependencies inherited from ancestors and epic subtrees.
    for label, graph in [("parent", {i: {p} for i, p in PAR.items()}),
                         ("blocking", {i: _succ(i) for i in BYID})]:
        try:
            tuple(TopologicalSorter({k: sorted(graph[k]) for k in sorted(graph)}).static_order())
        except CycleError as exc:
            errs.append(f"{label} cycle: {' -> '.join(exc.args[1])}")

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
            # A consumer of BD-0082 also waits on the four card producers.
            # _succ expands a blocker’s subtree but not the initial root's.
            upstream = _succ(x)
            if root == "BD-0082" and x == BY_EXT[root]:
                upstream |= _desc(x)
            for y in sorted(upstream):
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
                path.extend(EXT[i] for i in _via(prev[y], y))
                y = prev[y]
                path.append(EXT[y])
            errs.append(f"§44.4 rule 34: {root}'s closure reaches {EXT[hit]} via {' <- '.join(path)}")
    # milestone order: no issue waits (directly, or on a subtree member) on a later milestone; MP is unordered
    ORDER = {"W0": -1, "M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 4, "M5": 5, "M6": 6}
    for a in sorted(BYID):
        ma = _lab(a, "ms:")
        if ma not in ORDER:
            continue
        for x in sorted(_succ(a)):
            mx = _lab(x, "ms:")
            if mx in ORDER and ORDER[mx] > ORDER[ma]:
                path = " <- ".join(EXT[i] for i in [x, *_via(a, x), a])
                errs.append(f"milestone order: {EXT[a]} ({ma}) waits on {EXT[x]} ({mx}) via {path}")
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
    return errs, warns


if __name__ == "__main__":
    sys.exit(main(validate))
