#!/usr/bin/env python3
"""Check one elaboration slice (planning/beads/elab/<SLICE>/) against ELAB_BRIEF.md.

Usage:
  python3 -I check_elab.py <SLICE> [--quiet]
  python3 -I check_elab.py --all
Exit 0 when there are no ERRORs. WARNs must be fixed or explained in _slice_notes.md.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
PLAN = (ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md").read_text(encoding="utf-8")
SEED = json.loads((HERE / "seed_r7.json").read_text(encoding="utf-8"))
SLICES = json.loads((HERE / "slices.json").read_text(encoding="utf-8"))

HEAD = ["## Why this bead exists", "## Scope: what to build", "## Design detail", "## Out of scope",
        "## Dependencies", "## Tests", "### Unit tests", "### E2E script", "## Acceptance criteria",
        "## Proof obligations, gates and kills", "## Close evidence", "## Risks and open items",
        "## Plan references"]
ID_RX = re.compile(r"(?<![A-Za-z0-9-])((?:PO|GATE|KILL|OPEN|GB|FD|T|FX|TA|A|NL|ARH|ADR|BET|SRC|LIC)-[A-Z0-9]+(?:-[A-Z0-9]+)*"
                   r"|RC-\d{3}|NS-\d+|OD-\d+|ID-\d+|MF-\d+|EC-\d+|WP-\d{2}|BD-\d{4})(?![A-Za-z0-9])")
KNOWN = set(m.group(1) for m in ID_RX.finditer(PLAN))
TYPES = {"task", "test", "gate", "doc", "spike"}
MS_ORDER = {"W0": -1, "M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 4, "M5": 5, "M6": 6, "MP": 9}


def check(slice_name, quiet=False):
    s = SLICES[slice_name]
    d = HERE / "elab" / slice_name
    errs, warns = [], []
    if not d.is_dir():
        print(f"ERROR [{slice_name}] missing directory {d}")
        return [f"missing directory {d}"], []
    for w in s["wps"]:
        f = d / f"{w}.md"
        if not f.exists():
            errs.append(f"{w}.md missing")
        elif len(f.read_text(encoding="utf-8").splitlines()) < 25:
            warns.append(f"{w}.md under 25 lines")
    child_keys = {}
    for b in s["beads"]:
        cf = d / f"{b}.children.json"
        if cf.exists():
            try:
                kids = json.loads(cf.read_text(encoding="utf-8"))
            except Exception as e:  # noqa: BLE001
                errs.append(f"{cf.name}: invalid JSON ({e})")
                continue
            child_keys[b] = kids
    sibling_keys = {k["key"] for kids in child_keys.values() for k in kids if isinstance(k, dict) and "key" in k}

    def scan_text(name, text, min_lines):
        lines = text.splitlines()
        if len(lines) < min_lines:
            warns.append(f"{name}: {len(lines)} lines (< {min_lines})")
        pos = -1
        for h in HEAD:
            i = text.find("\n" + h)
            if i < 0:
                errs.append(f"{name}: heading missing: {h}")
            elif i < pos:
                warns.append(f"{name}: heading out of order: {h}")
            pos = max(pos, i)
        for m in ID_RX.finditer(text):
            tok = m.group(1)
            if tok.startswith("BD-") and "." not in tok:
                if tok not in SEED["beads"]:
                    errs.append(f"{name}: unknown bead {tok}")
            elif tok not in KNOWN:
                warns.append(f"{name}: ID not in plan: {tok}")
        if re.search(r"\b(TODO|TBD|FIXME|lorem)\b", text):
            errs.append(f"{name}: placeholder text (TODO/TBD/FIXME)")
        if re.search(r"(?i)\bsee (the )?plan\b", text):
            warns.append(f"{name}: 'see the plan' — content must be inline")

    for b in s["beads"]:
        f = d / f"{b}.md"
        if not f.exists():
            errs.append(f"{b}.md missing")
            continue
        t = f.read_text(encoding="utf-8")
        if not t.startswith(f"# {b} "):
            errs.append(f"{b}.md: first line must start '# {b} —'")
        scan_text(f"{b}.md", t, 45)
        bead = SEED["beads"][b]
        if bead["outline"] and b not in child_keys and "**Split:** not needed" not in t:
            errs.append(f"{b}: outline bead neither split (children.json) nor marked '**Split:** not needed'")
        if bead["kind"] == "test" and "### Unit tests" in t:
            sec = t.split("### Unit tests", 1)[1].split("### E2E script", 1)[0]
            if len([l for l in sec.splitlines() if l.strip().startswith(("-", "|", "1", "2", "3"))]) < 2:
                warns.append(f"{b}.md: test bead with fewer than 2 enumerated unit cases")
        for po in re.findall(r"PO-[A-Z]+-\d+", bead["acceptance"]):
            if po not in t:
                errs.append(f"{b}.md: drops {po} named in its plan acceptance")
        for g in re.findall(r"(?:GATE|KILL)-[A-Z0-9]+(?:-[A-Z0-9]+)*", bead["acceptance"] + bead["title"]):
            if g not in t:
                errs.append(f"{b}.md: drops {g} named in its plan row")

    for b, kids in child_keys.items():
        if not isinstance(kids, list) or len(kids) < 1:
            errs.append(f"{b}.children.json: must be a non-empty list")
            continue
        if len(kids) == 1:
            warns.append(f"{b}.children.json: a single child (mark atomic instead?)")
        keys = [k.get("key") for k in kids]
        if len(set(keys)) != len(keys):
            errs.append(f"{b}.children.json: duplicate keys")
        parent_ms = None
        for k in kids:
            key = k.get("key", "?")
            if not re.fullmatch(rf"{b}\.\d+", key or ""):
                errs.append(f"{b}.children.json: bad key {key}")
            for fld in ("title", "type", "priority", "description_file", "acceptance", "depends_on"):
                if fld not in k:
                    errs.append(f"{key}: missing field {fld}")
            if len(k.get("title", "")) > 200:
                errs.append(f"{key}: title over 200 chars")
            if k.get("type") not in TYPES:
                errs.append(f"{key}: type {k.get('type')} not in {sorted(TYPES)}")
            if k.get("priority") not in (0, 1, 2, 3):
                errs.append(f"{key}: priority must be 0–3")
            df = d / k.get("description_file", "")
            if not df.is_file():
                errs.append(f"{key}: description_file missing")
            else:
                t = df.read_text(encoding="utf-8")
                if not t.startswith(f"# {key} "):
                    errs.append(f"{df.name}: first line must start '# {key} —'")
                scan_text(df.name, t, 30)
            for dep in k.get("depends_on", []):
                if dep in sibling_keys:
                    if not dep.startswith(b + "."):
                        errs.append(f"{key}: depends on another parent's child {dep} (use that parent BD instead)")
                elif dep not in SEED["beads"]:
                    errs.append(f"{key}: unknown dependency {dep}")
        # acyclic among siblings
        g = {k.get("key"): [x for x in k.get("depends_on", []) if x.startswith(b + ".")] for k in kids}
        state = {}

        def dfs(n):
            state[n] = 1
            for m in g.get(n, []):
                if state.get(m) == 1 or (state.get(m) is None and not dfs(m)):
                    return False
            state[n] = 2
            return True
        if not all(state.get(n) == 2 or dfs(n) for n in g):
            errs.append(f"{b}.children.json: dependency cycle among children")

    if not (d / "_slice_notes.md").exists():
        warns.append("_slice_notes.md missing")
    if not quiet:
        for e in errs:
            print("ERROR", e)
        for w in warns:
            print("WARN ", w)
    nkids = sum(len(v) for v in child_keys.values() if isinstance(v, list))
    print(f"[{slice_name}] beads {len(s['beads'])}, WPs {len(s['wps'])}, split parents {len(child_keys)}, children {nkids}: "
          f"{len(errs)} errors, {len(warns)} warnings")
    return errs, warns


def check_conversion(quiet=False):
    """Validate conversion-added beads: elab/_conversion/<author>.json manifests plus their BDX-nnnn.md files."""
    d = HERE / "elab" / "_conversion"
    idmap = json.loads((HERE / "id_map_r7.json").read_text(encoding="utf-8"))
    errs, warns, n = [], [], 0
    entries = []
    for mf in sorted(d.glob("*.json")):
        try:
            data = json.loads(mf.read_text(encoding="utf-8"))
        except Exception as e:  # noqa: BLE001
            errs.append(f"{mf.name}: invalid JSON ({e})")
            continue
        for nb in data.get("new_beads", []):
            entries.append((mf.name, nb))
        for c in data.get("comments", []):
            for fld in ("id", "bead", "text"):
                if fld not in c:
                    errs.append(f"{mf.name}: comment missing {fld}")
            if f"frr:{c.get('bead')}" not in idmap and not str(c.get("bead", "")).startswith("BDX-"):
                errs.append(f"{mf.name}: comment target {c.get('bead')} unknown")
        for e in data.get("edges", []):
            for fld in ("id", "from", "to", "purpose"):
                if fld not in e:
                    errs.append(f"{mf.name}: edge missing {fld}")
            if e.get("purpose") not in ("build", "contract", "qualification"):
                errs.append(f"{mf.name}: edge {e.get('id')} purpose must be build|contract|qualification")
    ids = [nb.get("id") for _, nb in entries]
    if len(set(ids)) != len(ids):
        errs.append("duplicate BDX ids across manifests")
    known_new = set(ids)

    def known(k):
        return f"frr:{k}" in idmap or k in known_new

    for mfn, nb in entries:
        n += 1
        bid = nb.get("id", "?")
        if not re.fullmatch(r"BDX-\d{4}", bid):
            errs.append(f"{mfn}: bad id {bid}")
        for fld in ("title", "type", "priority", "wp", "ms", "description_file", "acceptance", "depends_on", "dependents"):
            if fld not in nb:
                errs.append(f"{bid}: missing field {fld}")
        if len(nb.get("title", "")) > 200:
            errs.append(f"{bid}: title over 200 chars")
        if nb.get("type") not in TYPES:
            errs.append(f"{bid}: type {nb.get('type')} not in {sorted(TYPES)}")
        if nb.get("priority") not in (0, 1, 2, 3):
            errs.append(f"{bid}: priority must be 0–3")
        if nb.get("ms") not in MS_ORDER:
            errs.append(f"{bid}: ms {nb.get('ms')} unknown")
        if f"frr:{nb.get('wp')}" not in idmap:
            errs.append(f"{bid}: wp {nb.get('wp')} unknown")
        if nb.get("parent") and not known(nb["parent"]):
            errs.append(f"{bid}: parent {nb['parent']} unknown")
        for rel in ("depends_on", "dependents"):
            for x in nb.get(rel, []):
                if not isinstance(x, dict) or "bead" not in x or x.get("purpose") not in ("build", "contract", "qualification"):
                    errs.append(f"{bid}: {rel} entries need bead and purpose build|contract|qualification")
                elif not known(x["bead"]):
                    errs.append(f"{bid}: {rel} {x['bead']} unknown")
        df = HERE / nb.get("description_file", "")
        if not df.is_file():
            errs.append(f"{bid}: description_file missing")
            continue
        t = df.read_text(encoding="utf-8")
        if not t.startswith(f"# {bid} "):
            errs.append(f"{df.name}: first line must start '# {bid} —'")
        before = len(errs), len(warns)
        sub_e, sub_w = [], []
        lines = t.splitlines()
        if len(lines) < 45:
            sub_w.append(f"{df.name}: {len(lines)} lines (< 45)")
        pos = -1
        for h in HEAD:
            i = t.find("\n" + h)
            if i < 0:
                sub_e.append(f"{df.name}: heading missing: {h}")
            pos = max(pos, i)
        for m in ID_RX.finditer(t):
            tok = m.group(1)
            if tok.startswith("BD-") and "." not in tok:
                if tok not in SEED["beads"]:
                    sub_e.append(f"{df.name}: unknown bead {tok}")
            elif tok not in KNOWN:
                sub_w.append(f"{df.name}: ID not in plan: {tok}")
        if re.search(r"\b(TODO|TBD|FIXME|lorem)\b", t):
            sub_e.append(f"{df.name}: placeholder text (TODO/TBD/FIXME)")
        errs.extend(sub_e)
        warns.extend(sub_w)
    if not quiet:
        for e in errs:
            print("ERROR", e)
        for w in warns:
            print("WARN ", w)
    print(f"[_conversion] new beads {n}: {len(errs)} errors, {len(warns)} warnings")
    return errs, warns


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    quiet = "--quiet" in sys.argv
    if "--conversion" in sys.argv:
        e, _ = check_conversion(quiet)
        sys.exit(1 if e else 0)
    names = list(SLICES) if "--all" in sys.argv else args
    bad = 0
    for n in names:
        e, _ = check(n, quiet)
        bad += len(e)
    sys.exit(1 if bad else 0)
