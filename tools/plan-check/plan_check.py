#!/usr/bin/env python3
"""tools/plan-check: the §44.4 plan checker (BD-0003.6), committed from the round-1…7 scratchpad prototypes.

Reads the committed plan (COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md), parses §44.1–§44.4, §45.1, the §45 bead
tables and §45.7, and runs the registered rules. Standard library only; no network. Writes nothing except the
optional --out file, and for --seed-out and --br-import the named seed file and scratch workspace.

Usage:
  python3 -I tools/plan-check/plan_check.py [--plan <md>] [--exemptions <json>] [--tracker <issues.jsonl>]
                                            [--rule <name>] [--out <jsonl>]
  python3 -I tools/plan-check/plan_check.py [--plan <md>] [--exemptions <json>] --selftest [<plant> ...] [--out <jsonl>]
  python3 -I tools/plan-check/plan_check.py --list-plants
  python3 -I tools/plan-check/plan_check.py [--plan <md>] --seed-out <seed.json>
  python3 -I tools/plan-check/plan_check.py [--plan <md>] --br-import <workspace> [--seed-file <seed.json>]
                                            [--interrupt-at create:<n>|edges]
  python3 -I tools/plan-check/plan_check.py [--plan <md>] --round-trip <issues.jsonl> [--seed-file <seed.json>]
  python3 -I tools/plan-check/plan_check.py [--plan <md>] --close-rules <issues.jsonl>
  python3 -I tools/plan-check/plan_check.py [--plan <md>] --corpus <corpus.toml> [--known-answers <toml>]
                                            [--only <id> ...] [--out <jsonl>]

Rules 10 and 33's reasoned exemptions and rule 33's source aliases are data (tools/plan-check/exemptions.json by
default); an exemption without a stated reason is refused at load (exit 2).

Output (JSON lines on stdout): one line per failing violation
  {"rule": "plan-check/rule-<n>", "alias": "<prototype R-id>", "title": ..., "subject": ..., "detail": ...}
then one summary line {"check": "plan-check", "rules": [...], "facts": {...}, "violations": n, "reported": [...],
"exit": 0|3}. Reported items never fail. Exit 0 with no failing violation, 3 with any, 2 on a usage or parse error.

--selftest applies each registered plant (all by default) to an in-memory copy of the plan text and its parsed
model, re-runs every rule, and prints one line per plant {"plant", "expect", "failed", "pass"}; `pass` holds only
when the set of failing rules is exactly {expect}. Plants that change the graph regenerate the derived statements
(§44.3 listing, §45.7 facts, next free number) first, as the plan's own regeneration does, so that only the planted
rule fails. A plant for a rule not implemented yet (rules 34–37, BD-0333) must fail nothing and is reported
ExpectedRed, which is never counted passed. Exit 0 when no plant fails, 3 otherwise.

The tracker modes (BD-0003.10, §45.1, rule 21). --seed-out writes the seed graph: one record per §45 row, keyed by
the external reference frr:BD-nnnn. --br-import is the resumable `br` import of that seed (or of --seed-file). It
writes only to a scratch workspace it initialised itself (a seed-workspace.json marker beside .beads/), never to the
tracker beside the plan, and keeps the generated IDs in <workspace>/seed-receipt.json. --interrupt-at hard-exits
(137) as a kill there would. --round-trip checks a `br` JSONL export against the seed under rule 21. --close-rules
checks a `br` export's closed issues against the §45.1 close rules (plan-check/close-rule). The last two print
violation lines and a summary line, with exit 0 or 3 as above.

--corpus runs BD-0003.11's planted-violation corpus (tools/plan-check/fixtures/corpus.toml). It checks the manifest:
ids unique and kebab-case, every rule 1–33 and 38 planted, the six xtask checks of Corpus A present (`cargo xtask
selftest` runs those), thirty-five prototype plants in Corpus B. It runs the clean plan against the known answers
(--known-answers; tools/plan-check/fixtures/known_answers_r7.toml beside the plan by default). It then applies each
Corpus B and C plant, or each --only id. A plant passes when every one of its patches fails exactly its rule (a
rule-33 violation also names the plant's part). A plant under the marker "implemented by BD-0333", whose rule is
not implemented yet and which fails no other rule, is ExpectedRed. Once the rule is implemented the marker is a
failure until BD-0333 retires it. Output: a manifest line, a clean-run line, one line per plant, then a summary
with both files' digests; exit 0 when nothing fails, 3 otherwise.

Rules in this file: 1–7, 17–19, 29–32, 38 (BD-0003.6); 8–12, 24, 25, 33 (BD-0003.7); 13, 14, 20, 22, 23, 26–28
(BD-0003.8); 15, 16 (BD-0003.9); 21 and the close rules (BD-0003.10); the corpus runner (BD-0003.11); 34, 35, 37
(BD-0333.3); the named rule no-upstream-critpath (BD-0061, KILL-MAT-2), whose tracker half reads the `br` export
beside the plan (or --tracker); --rule keeps only the named rule's violations.
"""
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict, deque
from datetime import date

EXIT_OK, EXIT_USAGE, EXIT_VIOLATIONS = 0, 2, 3
DEFAULT_PLAN = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"
TABLES = {"45.3": 0, "45.4": 1, "45.5": 2, "45.6": 3}  # Week 0 and M0, M1, M2, M3 and later
M_P = 9  # a WP that opens on an owner decision (WP-59): never available by a dated milestone
TYPES = ("task", "test", "gate", "doc", "spike")
# §44.1: "the modules ID-31 adds (`frr-core::rng`, the `frr-plan`, `frr-crew` and `frr-yard` splits, with the Trip
# Plan engine modules now in `frr-plan-solve` under ID-57)"; the round-1 prototype's enumeration of that sentence.
REQUIRED_MODULES = ("frr-core::rng", "frr-core::refusal", "frr-core::time", "frr-plan::schema", "frr-plan::check",
                    "frr-plan-solve::dispatch", "frr-plan-solve::decomp", "frr-crew::plan", "frr-crew::verify",
                    "frr-recon::ident", "frr-demand::prospect", "bindings/frr-gymnasium/")
OWNABLE = re.compile(r"^(frr-[a-z0-9-]+(::[a-z_]+)*|xtask|bindings/\S+|packs/\S+|tools/\S+|registries/\S+)$")
PRIORITIES = ("P0", "P1", "P2")


class ParseError(Exception):
    pass


# ---------------------------------------------------------------- parsing


def cells(line):
    """Split a Markdown table row; a pipe inside a code span or escaped as \\| is cell text."""
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|") and not s.endswith("\\|"):
        s = s[:-1]
    out, cur, code, i = [], [], False, 0
    while i < len(s):
        ch = s[i]
        if ch == "\\" and s[i + 1:i + 2] == "|":
            cur.append("|")
            i += 2
            continue
        if ch == "`":
            code = not code
        if ch == "|" and not code:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
        i += 1
    out.append("".join(cur).strip())
    return out


def find(lines, prefix, start=0):
    for i in range(start, len(lines)):
        if lines[i].startswith(prefix):
            return i
    raise ParseError(f"heading {prefix!r} not found")


def expand_wp(text):
    out = set()
    for a, b in re.findall(r"WP-(\d\d)\s*(?:…|\.\.\.)\s*WP-(\d\d)", text):
        out |= set(range(int(a), int(b) + 1))
    out |= {int(x) for x in re.findall(r"WP-(\d\d)", text)}
    return out


EXC_RE = r"\bM(\d) for ((?:BD-\d{4}(?:,\s*|\s+and\s+)?)+)"


def milestone_span(cell):
    """Every milestone a §44.2 milestone cell names (Week 0 counts as 0, with M0)."""
    span = {0} if "Week 0" in cell else set()
    for a, b in re.findall(r"M(\d)\s*[–-]\s*M(\d)", cell):
        span |= set(range(int(a), int(b) + 1))
    return span | {int(x) for x in re.findall(r"\bM(\d)\b", cell)}


CAL_ROW = re.compile(r"^\| (Week 0|M\d|M-P) \|")


def calendar(lines):
    """§43.2's calendar table: Week 0 and M0–M6 as (start, end); M-P has no window (it opens on OD-11)."""
    a = find(lines, "### 43.2")
    cal = {}
    for i in range(a, find(lines, "### 43.3", a)):
        mm = CAL_ROW.match(lines[i])
        if not mm:
            continue
        c, lab = cells(lines[i]), mm.group(1)
        k = "W0" if lab == "Week 0" else M_P if lab == "M-P" else int(lab[1:])
        if k in cal:
            raise ParseError(f"line {i + 1}: §43.2 names {lab} twice")
        d = [date(*map(int, x)) for x in re.findall(r"(\d{4})-(\d{2})-(\d{2})", c[2] if len(c) > 2 else "")]
        if k == M_P:
            if d:
                raise ParseError(f"line {i + 1}: §43.2 gives M-P a calendar window")
            cal[k] = None
        elif len(d) != 2 or d[1] < d[0]:
            raise ParseError(f"line {i + 1}: §43.2's {lab} window is not 'start → end'")
        else:
            cal[k] = (d[0], d[1])
    missing = [x for x in ["W0", *range(7), M_P] if x not in cal]
    if missing:
        raise ParseError(f"§43.2's calendar lacks {missing}")
    return cal


def parse(text, exemptions=None, workspace=None, workspace_explicit=False, rule34_crates=None,
          retired_phrases=None, shared_vocab=None):
    lines = text.splitlines()
    m = {"wp": {}, "bead": {}, "map": [], "listing": {}, "level": {}, "branch_marks": {}, "sink_mark": None,
         "chain_stated": None, "facts_stated": {}, "next_free_stated": [], "advisory_disposed": set(),
         "exit_wps": [], "terminals": [], "allowed_sinks": [], "allowed_leaves": [], "owners": defaultdict(list),
         "crate_rows": [], "lines": {}, "workspace": workspace, "workspace_explicit": workspace_explicit}
    # §44.1: exit-review WPs and branch terminals
    a, b = find(lines, "### 44.1"), find(lines, "### 44.2")
    s441 = "\n".join(lines[a:b])
    ex = re.search(r"Exit-review WPs \(([^)]*)\)", s441)
    if not ex:
        raise ParseError("§44.1 names no exit-review WPs")
    m["exit_wps"] = sorted(int(x) for x in re.findall(r"(\d\d)", ex.group(1)))
    bt = re.search(r"\(branch terminals\):(.*?)\.\s", s441)
    if not bt:
        raise ParseError("§44.1 names no branch terminals")
    m["terminals"] = sorted({int(x) for x in re.findall(r"WP-(\d\d)", bt.group(1))})
    # §44.2
    a, b = b, find(lines, "### 44.3")
    for i in range(a, b):
        l = lines[i]
        mm = re.match(r"^\| WP-(\d\d) \|", l)
        if not mm:
            continue
        c = cells(l)
        if len(c) != 8:
            raise ParseError(f"line {i + 1}: §44.2 row has {len(c)} cells, not 8")
        n = int(mm.group(1))
        if n in m["wp"]:
            raise ParseError(f"line {i + 1}: WP-{n:02d} has two §44.2 rows")
        dep = c[5]
        deps = set() if dep.startswith("—") else expand_wp(dep) - {n}
        exc = {}
        for k, rest in re.findall(EXC_RE, c[4]):
            for x in re.findall(r"BD-(\d{4})", rest):
                exc[int(x)] = int(k)
        m["wp"][n] = {"line": i + 1, "title": c[1], "crates": c[3], "ms": c[4], "dep": dep, "gates": c[6],
                      "deps": deps, "advisory": {int(x) for x in re.findall(r"WP-(\d\d)[^,;]*?\(advisory", dep)},
                      "span": milestone_span(c[4]), "base": milestone_span(re.sub(EXC_RE, "", c[4])), "exc": exc}
        cr = re.sub(r"\(extends[^)]*\)", "", c[3])
        for cm in re.finditer(r"`([a-z0-9/_.-]+)` \(((?:`::[a-z_]+`(?:, )?)+)\)", cr):
            for mod in re.findall(r"`(::[a-z_]+)`", cm.group(2)):
                m["owners"][cm.group(1) + mod].append(n)
        for name in re.findall(r"`([a-z0-9/_:.-]+)`", re.sub(r"\((?:`[a-z:_-]+`(?:, )?)+\)", "", cr)):
            if OWNABLE.match(name):
                m["owners"][name].append(n)
    if not m["wp"]:
        raise ParseError("§44.2 has no WP rows")
    # §44.3 listing, branch marks and the stated chain
    a, b = b, find(lines, "### 44.4")
    inblock, cur = False, None
    for i in range(a, b):
        l = lines[i]
        if l.startswith("```"):
            inblock = not inblock
            continue
        mm = re.search(r"Longest blocking chain \(DESIGN; (\d+) WPs", l)
        if mm and m["chain_stated"] is None:
            m["chain_stated"] = int(mm.group(1))
        if not inblock:
            continue
        mm = re.match(r"^L(\d+)\s", l)
        if mm:
            cur = int(mm.group(1))
        for part in l.split("|"):
            mm = re.search(r"WP-(\d\d)\s*←\s*([\d,\s]+)(.*)", part)
            if mm:
                n = int(mm.group(1))
                m["listing"][n] = {int(x) for x in re.findall(r"\d+", mm.group(2))}
                m["level"][n] = cur
                tail = mm.group(3)
            elif re.search(r"WP-(\d\d) \(root\)", part):
                n = int(re.search(r"WP-(\d\d) \(root\)", part).group(1))
                m["listing"][n], m["level"][n], tail = set(), cur, ""
            else:
                continue
            if "branch" in tail:
                m["branch_marks"][n] = tail.strip()
            if "main-ladder sink" in tail:
                m["sink_mark"] = n
    # §44.4: rule rows (allowed sinks and leaves) and the advisory dispositions
    a, b = b, find(lines, "### 44.5")
    for i in range(a, b):
        l = lines[i]
        c = cells(l) if l.startswith("| ") else []
        if len(c) > 2 and c[0] == "3":
            m["allowed_sinks"] = sorted({int(x) for x in re.findall(r"WP-(\d\d)", c[1])})
        if len(c) > 2 and c[0] == "17":
            m["allowed_leaves"] = sorted({int(x) for x in re.findall(r"BD-(\d{4})", c[1])})
        mm = re.match(r"^- \*\*WP-(\d\d) → WP-(\d\d)\.\*\*", l)
        if mm:
            m["advisory_disposed"].add((int(mm.group(1)), int(mm.group(2))))
    if not m["allowed_sinks"] or not m["allowed_leaves"]:
        raise ParseError("§44.4 rule rows 3 and 17 name no sinks or leaves")
    # §35.1 crate map: the committed crate list (it adds to spine §8 what ID-31, ID-36 and ID-57 require)
    a = find(lines, "| Crate or data |")
    for l in lines[a + 2:]:
        if not l.startswith("| `"):
            break
        m["crate_rows"] += re.findall(r"`([a-z0-9/_-]+)`", cells(l)[0])
    if not m["crate_rows"]:
        raise ParseError("§35.1 crate map has no rows")
    # §45.1 ID-55 edge map
    a, b = find(lines, "### 45.1"), find(lines, "### 45.2")
    on = False
    for i in range(a, b):
        l = lines[i]
        if l.startswith("| Consumer bead"):
            on = True
            continue
        if on and l.startswith("|---"):
            continue
        if on and l.startswith("| "):
            c = cells(l)
            cons = [int(x) for x in re.findall(r"\b(\d{4})\b", c[0])]
            if c[1].startswith("Respectively"):
                prods = [int(x) for x in re.findall(r"\b(\d{4})\b", c[1])][:len(cons)]
                pairs = list(zip(cons, prods))
            else:
                prods = [int(x) for x in re.findall(r"\b(\d{4})\b", c[1].split(":")[0])]
                pairs = [(x, p) for x in cons for p in prods]
            m["map"].append({"line": i + 1, "pairs": pairs})
        elif on and not l.startswith("|"):
            on = False
    # §45 bead tables
    a, b = find(lines, "### 45.3"), find(lines, "### 45.7")
    tab = None
    for i in range(a, b):
        l = lines[i]
        if l.startswith("### 45."):
            tab = TABLES.get(l[4:8])
        mm = re.match(r"^\| BD-(\d{4}) \|", l)
        if not mm:
            continue
        if tab is None:
            raise ParseError(f"line {i + 1}: bead row outside a milestone table")
        c = cells(l)
        if len(c) < 7:
            raise ParseError(f"line {i + 1}: bead row has {len(c)} cells, not 7")
        # An unescaped pipe in acceptance prose (e.g. "P(high | long)") splits the last cell; rejoin it.
        c = c[:6] + [" | ".join(c[6:])]
        n = int(mm.group(1))
        if n in m["bead"]:
            raise ParseError(f"line {i + 1}: BD-{n:04d} has two rows")
        w = re.fullmatch(r"WP-(\d\d)", c[2])
        m["bead"][n] = {"line": i + 1, "title": c[1], "wp": int(w.group(1)) if w else None, "type": c[3],
                        "pri": c[4], "deps": set() if c[5].startswith("—") else
                        {int(x) for x in re.findall(r"\b(\d{4})\b", c[5])}, "acc": c[6], "table": tab}
    # §45.7 latest column, and the stated next free number (outside quotation marks)
    a = find(lines, "### 45.7")
    for l in lines[a:a + 60]:
        c = cells(l) if l.startswith("| ") else []
        if len(c) > 2 and c[0] not in m["facts_stated"] and c[0] not in ("Fact", "---"):
            m["facts_stated"][c[0]] = c[1]
    m["next_free_stated"] = [int(x) for x in re.findall(r'(?<!")next free number is BD-(\d{4})', text)]
    index_text(m, lines)
    m["cal"] = calendar(lines)
    m["ex"] = load_exemptions(exemptions or EXEMPTIONS_FILE)
    m["rule34_crates"] = load_rule34_crates(rule34_crates or RULE34_CRATES_FILE)
    m["retired"] = load_retired_phrases(retired_phrases or RETIRED_PHRASES_FILE)
    m["shared_vocab"] = load_shared_vocabulary(shared_vocab or SHARED_VOCAB_FILE)
    return m


# ---------------------------------------------------------------- whole-text index (rules 15, 16)

# Source draft of each chapter (BD-0003.9 mapping; HYPOTHESIS: the per-part counts are by section range).
PARTS = {**{str(k): "D1" for k in range(0, 6)}, "A": "D1", **{str(k): "D2" for k in range(6, 11)},
         **{str(k): "D3" for k in (11, 12, 13)}, "J": "D3", "14": "D4", "21": "D4",
         **{str(k): "D5" for k in (15, 16, 17, 20)}, "18": "D6", "19": "D6",
         **{str(k): "D7" for k in range(22, 27)}, **{str(k): "D8" for k in range(27, 32)},
         **{str(k): "D9" for k in range(32, 39)}, **{str(k): "D10a" for k in range(39, 43)},
         "B": "D10a", "D": "D10a", "G": "D10a", **{str(k): "D10b" for k in (43, 44, 45)},
         **{k: "D10b" for k in "CEFHIK"}, "L": "D11"}
PART_ORDER = ("D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9", "D10a", "D10b", "D11")
# Rule 15's historical records (§44.4 row 15).
HISTORICAL = ("40.5", "40.6", "B.5", "B.6", "H.2", "K.4", "L")


def index_text(m, lines):
    """Per line: its section key ("11.5", "B.6", "L.2"); the fenced Rust blocks with their part."""
    keys, blocks, key, fence, cur = [], [], "", None, None
    for i, l in enumerate(lines):
        st = l.strip()
        if st.startswith("```"):
            if fence is None:
                fence = st[3:].strip() or "text"
                cur = [] if fence.startswith("rust") else None
            else:
                if cur is not None:
                    blocks.append({"line": i + 1 - len(cur), "part": part_of(key), "body": "\n".join(cur)})
                fence, cur = None, None
            keys.append(key)
            continue
        if fence is None:
            # A numbered heading ("### 11.5", "## Appendix B ·", "### B.6") sets the key; an unnumbered
            # sub-heading ("#### Adversarial …") stays in its enclosing section.
            h = re.match(r"^#{2,4} (?:Appendix )?(\d+(?:\.\d+)*|[A-Z](?:\.\d+)*)\.?(?:\s|$)", l)
            if h:
                key = h.group(1)
        elif cur is not None:
            cur.append(l)
        keys.append(key)
    m["keys"], m["rust"], m["text_lines"] = keys, blocks, lines


def part_of(key):
    return PARTS.get(key.split(".")[0], "D1") if key else "D1"


def historical(key):
    return any(key == h or key.startswith(h + ".") for h in HISTORICAL)


# ---------------------------------------------------------------- graph helpers


def succ_of(graph):
    s = defaultdict(set)
    for n, ps in graph.items():
        for p in ps:
            s[p].add(n)
    return s


def find_cycle(graph):
    """One cycle as a node list, or None (iterative DFS over known nodes)."""
    color, parent = {}, {}
    for root in sorted(graph):
        if root in color:
            continue
        stack = [(root, iter(sorted(graph[root])))]
        color[root] = 1
        while stack:
            n, it = stack[-1]
            nxt = next((p for p in it if p in graph), None)
            if nxt is None:
                color[n] = 2
                stack.pop()
                continue
            if color.get(nxt) == 1:
                cyc, x = [nxt], n
                while x != nxt:
                    cyc.append(x)
                    x = parent[x]
                return cyc[::-1]
            if nxt not in color:
                color[nxt], parent[nxt] = 1, n
                stack.append((nxt, iter(sorted(graph[nxt]))))
    return None


def ancestors(graph, n, memo):
    if n in memo:
        return memo[n]
    out, stack = set(), [n]
    while stack:
        for p in graph.get(stack.pop(), ()):
            if p in graph and p not in out:
                out.add(p)
                stack.append(p)
    memo[n] = out
    return out


def longest(graph, skip=frozenset()):
    """Longest path in nodes ending at each node (skip: edges (consumer, producer) left out); None on a cycle."""
    if find_cycle(graph):
        return None
    memo = {}
    for root in sorted(graph):
        stack = [root]
        while stack:
            n = stack[-1]
            if n in memo:
                stack.pop()
                continue
            ps = [p for p in graph[n] if p in graph and (n, p) not in skip]
            todo = [p for p in ps if p not in memo]
            if todo:
                stack.extend(todo)
                continue
            memo[n] = 1 + max((memo[p] for p in ps), default=0)
            stack.pop()
    return memo


# ---------------------------------------------------------------- derived values


def wp_graph(m):
    return {n: set(w["deps"]) for n, w in m["wp"].items()}


def bead_graph(m):
    return {n: set(b["deps"]) for n, b in m["bead"].items()}


def advisory_edges(m):
    return {(p, n) for n, w in m["wp"].items() for p in w["advisory"]}


def derived(m):
    """Computed counts that §44.3, §45.7 and the next-free statement must state."""
    wg, bg = wp_graph(m), bead_graph(m)
    lv = longest(wg)
    adv = {(n, p) for (p, n) in advisory_edges(m)}
    ch = longest(wg, frozenset(adv))
    bl = longest(bg)
    types, pris = Counter(b["type"] for b in m["bead"].values()), Counter(b["pri"] for b in m["bead"].values())
    facts = {
        "Work packages": str(len(wg)),
        "WP edges (advisory)": f"{sum(len(v) for v in wg.values())} ({len(adv)})",
        "Longest blocking WP chain (§44.3)": str(max(ch.values())) if ch else None,
        "Beads": str(len(bg)),
        "Bead edges": str(sum(len(v) for v in bg.values())),
        "Type: task / test / gate / doc / spike": " / ".join(str(types[t]) for t in TYPES),
        "Priority: P0 / P1 / P2": " / ".join(str(pris[p]) for p in PRIORITIES),
        "Longest bead chain": str(max(bl.values())) if bl else None,
    }
    levels = {n: v - 1 for n, v in lv.items()} if lv else None
    return {"facts": facts, "levels": levels, "chain": max(ch.values()) if ch else None,
            "next_free": max(m["bead"]) + 1 if m["bead"] else 1}


def rederive(m):
    """Regenerate the derived statements from the tables (what the plan's regeneration pass does)."""
    d = derived(m)
    m["listing"] = {n: set(w["deps"]) for n, w in m["wp"].items()}
    if d["levels"] is not None:
        m["level"] = dict(d["levels"])
    m["chain_stated"] = d["chain"]
    for k, v in d["facts"].items():
        if v is not None:
            m["facts_stated"][k] = v
    m["next_free_stated"] = [d["next_free"]]


def bead_milestone(m, n):
    """Rule 38's milestone: the §45 table for M0–M2, else a named exception, else the first M3+ milestone of the
    WP's span outside the exceptions (M-P when the WP opens on an owner decision)."""
    b = m["bead"][n]
    if b["table"] in (0, 1, 2):
        return b["table"]
    for w in m["wp"].values():
        if n in w["exc"]:
            return w["exc"][n]
    sp = {x for x in m["wp"].get(b["wp"], {}).get("base", set()) if x >= 3}
    return min(sp) if sp else M_P


# ---------------------------------------------------------------- rules


def V(subject, detail):
    return {"subject": subject, "detail": detail}


def rule1(m, ctx):
    out = []
    for n, w in sorted(m["wp"].items()):
        for p in sorted(w["deps"] - set(m["wp"])):
            out.append(V(f"WP-{n:02d}", f"depends on unknown WP-{p:02d}"))
    for n, b in sorted(m["bead"].items()):
        if b["wp"] not in m["wp"]:
            out.append(V(f"BD-{n:04d}", f"names unknown WP {b['wp']}"))
        for p in sorted(b["deps"] - set(m["bead"])):
            out.append(V(f"BD-{n:04d}", f"depends on unknown BD-{p:04d}"))
    for kind, g, f in (("WP", wp_graph(m), "WP-{:02d}"), ("bead", bead_graph(m), "BD-{:04d}")):
        cyc = find_cycle(g)
        if cyc:
            out.append(V(f"{kind} graph", "cycle " + " -> ".join(f.format(x) for x in cyc + cyc[:1])))
    return out


def reach(start, graph):
    s, seen, stack = succ_of(graph), {start}, [start]
    while stack:
        for x in s[stack.pop()]:
            if x not in seen:
                seen.add(x)
                stack.append(x)
    return seen


def rule2(m, ctx):
    out = []
    for kind, g, root, f in (("WP", wp_graph(m), 1, "WP-{:02d}"), ("bead", bead_graph(m), 1, "BD-{:04d}")):
        roots = sorted(n for n, ps in g.items() if not (ps & set(g)))
        if roots != [root]:
            out.append(V(f"{kind} roots", f"roots {[f.format(x) for x in roots]}, expected only {f.format(root)}"))
        if root in g:
            lost = sorted(set(g) - reach(root, g))
            if lost:
                out.append(V(f"{kind} reachability", f"{len(lost)} unreachable from {f.format(root)}: "
                             + ", ".join(f.format(x) for x in lost[:20])))
    return out


def rule3(m, ctx):
    g = wp_graph(m)
    s = succ_of(g)
    sinks = sorted(n for n in g if not s[n])
    if sinks != m["allowed_sinks"]:
        extra = sorted(set(sinks) - set(m["allowed_sinks"]))
        return [V("WP sinks", f"sinks {sinks}, the named sinks are {m['allowed_sinks']}"
                  + (f"; orphan WP(s) {['WP-%02d' % x for x in extra]}" if extra else ""))]
    return []


def optional_wps(m):
    return set(m["terminals"]) | set(m["branch_marks"])


def exit_beads(m):
    return sorted(n for n, b in m["bead"].items()
                  if b["wp"] in m["exit_wps"] and re.match(r"^gate: M\d exit review", b["title"]))


def rule4(m, ctx):
    out, opt = [], optional_wps(m)
    wg, bg, wm, bm = wp_graph(m), bead_graph(m), {}, {}
    for w in m["exit_wps"]:
        bad = sorted(ancestors(wg, w, wm) & opt)
        if bad:
            out.append(V(f"WP-{w:02d}", f"exit review has optional-branch ancestor(s) {['WP-%02d' % x for x in bad]}"))
    for n in exit_beads(m):
        bad = sorted(x for x in ancestors(bg, n, bm) if m["bead"][x]["wp"] in opt)
        if bad:
            out.append(V(f"BD-{n:04d}", f"exit review has ancestor bead(s) in optional WPs: "
                         + ", ".join(f"BD-{x:04d} (WP-{m['bead'][x]['wp']:02d})" for x in bad)))
    # The reduced graph: no partner, no MXN upstream, pending Rail Mill (every optional WP's beads removed).
    keep = {n: {p for p in b["deps"] if p in m["bead"] and m["bead"][p]["wp"] not in opt}
            for n, b in m["bead"].items() if b["wp"] not in opt}
    exits = [n for n in exit_beads(m) if n in keep]
    last = max(exits, key=lambda n: (bead_milestone(m, n), n)) if exits else None
    broken = sorted(n for n in exits if keep[n] != m["bead"][n]["deps"])
    held = sorted(n for n, b in m["bead"].items() if b["wp"] in m["terminals"] and b["type"] == "gate")
    ctx["rule4_reduced"] = {"optional_wps": sorted(opt), "removed_beads": len(m["bead"]) - len(keep),
                            "m6_exit": f"BD-{last:04d}" if last else None,
                            "m6_closure": len(ancestors(keep, last, {})) if last else 0,
                            "withheld": [f"BD-{x:04d}" for x in held], "exits_intact": not broken}
    reached = set().union(*(ancestors(keep, n, {}) | {n} for n in exits)) if exits else set()
    if broken:
        out.append(V("reduced graph", "without the optional WPs, exit review(s) lose predecessors: "
                     + ", ".join(f"BD-{x:04d}" for x in broken)))
    if set(held) & reached:
        out.append(V("reduced graph", "a branch-terminal qualification is required by an exit review"))
    return out


def rule5(m, ctx):
    out, multi = [], 0
    for n, b in sorted(m["bead"].items()):
        for p in sorted(b["deps"]):
            if p in m["bead"] and m["bead"][p]["table"] > b["table"]:
                out.append(V(f"BD-{n:04d}", f"in §45 table {b['table']} depends on BD-{p:04d} in later table "
                             f"{m['bead'][p]['table']}"))
        w = m["wp"].get(b["wp"])
        if w is None:
            continue
        sp, t = w["span"], b["table"]
        ok = (t == 3 and (not sp or max(sp) >= 3)) or (t in (0, 1, 2) and t in sp)
        if not ok:
            out.append(V(f"BD-{n:04d}", f"sits in §45 table {t} outside WP-{b['wp']:02d}'s milestone span "
                         f"{sorted(sp) or 'owner decision'}"))
    multi = sum(1 for w in m["wp"].values() if len(w["span"]) > 1)
    ctx["multi_milestone_wps"] = multi
    return out


def rule6(m, ctx):
    out, beads_of = [], defaultdict(list)
    for n, b in m["bead"].items():
        beads_of[b["wp"]].append(n)
    for w, wp in sorted(m["wp"].items()):
        for p in sorted(wp["deps"] & set(m["wp"])):
            direct = sorted((c, x) for c in beads_of[w] for x in m["bead"][c]["deps"]
                            if x in m["bead"] and m["bead"][x]["wp"] == p)
            if p in wp["advisory"]:
                if direct:
                    out.append(V(f"WP-{p:02d} → WP-{w:02d}", "advisory edge exported as a bead blocker: "
                                 + ", ".join(f"BD-{c:04d} ← BD-{x:04d}" for c, x in direct)))
                if (p, w) not in m["advisory_disposed"]:
                    out.append(V(f"WP-{p:02d} → WP-{w:02d}", "advisory edge has no §44.4 disposition"))
                continue
            if not beads_of[w] or not beads_of[p]:
                empty = w if not beads_of[w] else p
                ctx["reported"].append({"rule": "plan-check/rule-6", "subject": f"WP-{p:02d} → WP-{w:02d}",
                                        "detail": f"WP-{empty:02d} owns no bead yet, so the edge has no bead "
                                                  "edge to check (reported, not failed)"})
            elif not direct:
                out.append(V(f"WP-{p:02d} → WP-{w:02d}", "no direct producer-to-consumer bead edge and no "
                             "advisory disposition"))
    for (p, w) in sorted(m["advisory_disposed"]):
        if p not in m["wp"].get(w, {}).get("advisory", set()):
            out.append(V(f"WP-{p:02d} → WP-{w:02d}", "§44.4 disposes an edge the consumer's cell does not mark "
                         "(advisory, §44.4)"))
    return out


def rule7(m, ctx):
    out = []
    for row in m["map"]:
        for c, p in row["pairs"]:
            if c not in m["bead"]:
                out.append(V(f"§45.1 line {row['line']}", f"map consumer BD-{c:04d} does not exist"))
            elif p not in m["bead"][c]["deps"]:
                out.append(V(f"BD-{c:04d}", f"§45.1 map producer BD-{p:04d} is missing from its Depends-on cell"))
    return out


def rule17(m, ctx):
    g = bead_graph(m)
    s = succ_of(g)
    leaves = sorted(n for n in g if not s[n])
    if leaves != m["allowed_leaves"]:
        return [V("bead leaves", f"leaves {['BD-%04d' % x for x in leaves]}, the named leaves are "
                  f"{['BD-%04d' % x for x in m['allowed_leaves']]}")]
    return []


def required_owned(m):
    return sorted(set(m["crate_rows"]) | {"xtask"} | set(REQUIRED_MODULES))


def rule18(m, ctx):
    out = [V(name, f"owned by {', '.join('WP-%02d' % w for w in ws)}") for name, ws in sorted(m["owners"].items())
           if len(ws) > 1]
    out += [V(name, "named in §44.1 or the §35.1 crate map but owned by no §44.2 row")
            for name in required_owned(m) if name not in m["owners"]]
    ctx["owned"] = len(required_owned(m))
    return out


def rule19(m, ctx):
    out, g, memo = [], wp_graph(m), {}
    for n, b in sorted(m["bead"].items()):
        if b["wp"] not in g:
            continue
        ok = {b["wp"]} | ancestors(g, b["wp"], memo)
        for p in sorted(b["deps"]):
            if p in m["bead"] and m["bead"][p]["wp"] not in ok:
                out.append(V(f"BD-{n:04d}", f"(WP-{b['wp']:02d}) depends on BD-{p:04d} of WP-"
                             f"{m['bead'][p]['wp']:02d}, neither its WP nor an ancestor"))
    return out


def rule29(m, ctx):
    out, d = [], derived(m)
    for n, w in sorted(m["wp"].items()):
        if n not in m["listing"]:
            out.append(V(f"WP-{n:02d}", "missing from the §44.3 listing"))
            continue
        want = w["deps"] & set(m["wp"])
        if m["listing"][n] != want:
            out.append(V(f"WP-{n:02d}", f"§44.3 lists ← {sorted(m['listing'][n])}, §44.2 has {sorted(want)}"))
        if d["levels"] is not None and m["level"].get(n) != d["levels"][n]:
            out.append(V(f"WP-{n:02d}", f"listed at L{m['level'].get(n)}, longest-path level L{d['levels'][n]}"))
    for n in sorted(set(m["listing"]) - set(m["wp"])):
        out.append(V(f"WP-{n:02d}", "listed in §44.3 but has no §44.2 row"))
    if d["chain"] is not None and m["chain_stated"] != d["chain"]:
        out.append(V("§44.3 chain", f"states a {m['chain_stated']}-WP blocking chain; computed {d['chain']}"))
    return out


def rule30(m, ctx):
    out = []
    for k, v in derived(m)["facts"].items():
        if v is not None and m["facts_stated"].get(k) != v:
            out.append(V(f"§45.7 {k}", f"states {m['facts_stated'].get(k)!r}, computed {v!r}"))
    return out


def rule31(m, ctx):
    nxt = derived(m)["next_free"]
    st = m["next_free_stated"]
    if not st or any(x != nxt for x in st):
        return [V("next free bead number", f"stated {['BD-%04d' % x for x in st] or 'nowhere'}, "
                  f"computed BD-{nxt:04d}")]
    return []


def rule32(m, ctx):
    out, k = [], 0
    for w, wp in sorted(m["wp"].items()):
        for x, mk in sorted(wp["exc"].items()):
            k += 1
            want = 3 if mk >= 3 else mk
            b = m["bead"].get(x)
            if b is None:
                out.append(V(f"WP-{w:02d}", f"M{mk} for BD-{x:04d}: no such bead"))
            elif b["wp"] != w:
                out.append(V(f"WP-{w:02d}", f"M{mk} for BD-{x:04d}: the bead belongs to WP-{b['wp']:02d}"))
            elif b["table"] != want:
                out.append(V(f"WP-{w:02d}", f"M{mk} for BD-{x:04d}: the bead sits in §45 table {b['table']}"))
    ctx["exceptions"] = k
    return out


def rule38(m, ctx):
    out, exc = [], {x for w in m["wp"].values() for x in w["exc"]}
    for c, b in sorted(m["bead"].items()):
        for p in sorted(b["deps"]):
            if p in m["bead"] and (c in exc or p in exc) and bead_milestone(m, p) > bead_milestone(m, c):
                out.append(V(f"BD-{c:04d}", f"(M{bead_milestone(m, c)}) depends on BD-{p:04d} "
                             f"(M{bead_milestone(m, p)}) across a named milestone exception"))
    ctx["exception_beads"] = len(exc)
    return out


IDPAT = r"(?:GATE|KILL|PO|OPEN|TASK|TF|AN|GB|G|A|T|RC|FRR-REF|OD)-[A-Z0-9]+(?:-[A-Z0-9]+)*"
# r4 R23's was-note context: an occurrence within 60 characters of these is history, not a current use.
TOKEN = re.compile(r"(?<![A-Z0-9-])[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+(?![0-9A-Z-])")
WAS_CONTEXT = re.compile(r"\bwas\b|\bWas\b|tombstone|Tombstone|←|→|renumber|\bB\d\b|\bB\d{1,2}[ :§]|mining|"
                         r"round [0-3]\b")


def denylist(m):
    """App. B.5's old IDs that no current row reuses, plus every ID App. B.5 or B.6 marks tombstoned."""
    old, current, tomb = set(), set(), set()
    for l, k in zip(m["text_lines"], m["keys"]):
        if k in ("B.5", "B.6"):
            tomb |= set(re.findall(rf"({IDPAT})\s+tombstoned", l))
        if k == "B.5" and l.startswith("| B"):
            for item in cells(l)[2].split(" · "):
                if "←" not in item:
                    continue
                new, rhs = item.split("←", 1)
                current |= set(re.findall(IDPAT, new))
                seg = re.split(r"[,;]", rhs, maxsplit=1)[0]
                if "same ID" in seg:
                    continue
                for mm in re.finditer(rf"({IDPAT})((?:/\d+)*)", seg):
                    old.add(mm.group(1))
                    if mm.group(2):
                        stem = mm.group(1)[: mm.group(1).rfind("-")]
                        old |= {f"{stem}-{x}" for x in mm.group(2).strip("/").split("/")}
        elif not historical(k):
            mm = re.match(rf"^\|\s*[`*]*({IDPAT})", l)
            if mm:
                current.add(mm.group(1))
    return (old - current) | tomb, old - current, tomb


def rule15(m, ctx):
    deny, old, tomb = denylist(m)
    ctx["deny"] = deny
    ctx["denylist"] = {"ids": len(deny), "b5_old": len(old), "tombstones": len(tomb)}
    out, exempt, hist = [], [], []
    if not deny:
        return out
    # Whole ID-shaped tokens (not preceded or followed by [A-Z0-9-]), then a set lookup: the same matches as one
    # bounded pattern per deny-listed ID, in one pass.
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        for mm in TOKEN.finditer(l):
            t = mm.group(0)
            if t not in deny:
                continue
            if historical(k):
                hist.append(l)
            elif WAS_CONTEXT.search(l[max(0, mm.start() - 60): mm.end() + 60]):
                exempt.append(l)
            else:
                kind = "tombstoned" if t in tomb else "an App. B.5 old ID"
                out.append(V(f"line {i + 1} (§{k or 'front'})", f"{t} is {kind} and appears outside a "
                             "was-note and the historical records"))
    ctx["rule15_exempt_lines"], ctx["rule15_hist_lines"] = exempt, hist
    return out


ALLOWED_TYPES = set("""Vec Option Result String Box Arc Rc Cell RefCell HashMap HashSet BTreeMap BTreeSet VecDeque
Self PhantomData Cow Duration Instant SystemTime Ordering Range RangeInclusive Path PathBuf Mutex RwLock
Fn FnMut FnOnce Iterator IntoIterator Send Sync Copy Clone Debug Default Eq PartialEq Ord PartialOrd Hash
Display Error Sized From Into TryFrom AsRef Future Pin Poll Context Waker NonZeroU32 NonZeroU64 NonZeroU16
NonZeroU8 NonZeroU128 NonZeroUsize Infallible Any Wrapping Reverse SmallVec ArrayVec Bytes""".split())
# Third-party types a sketch may use only when their crate has a §34/§35 admission row.
THIRD_PARTY = {"SmolStr": "smol_str", "Uuid": "uuid"}
OPAQUE = re.compile(r"(Id|Ref|Key|Digest|Hash)$")


def rust_types(blocks):
    """(defined names, {part: {used type name: count}}): r3 R15's extractor."""
    defined, uses = set(), defaultdict(Counter)
    for b in blocks:
        body = b["body"]
        defined |= set(re.findall(r"\b(?:struct|enum|type|trait|union)\s+([A-Z][A-Za-z0-9_]*)", body))
        defined |= set(re.findall(r"<\s*([A-Z])\s*(?:[:,>])", body))
        for em in re.finditer(r"\benum\s+[A-Z][A-Za-z0-9_]*(?:<[^>]*>)?\s*\{", body):
            depth, k = 1, em.end()
            start = k
            while k < len(body) and depth:
                depth += {"{": 1, "}": -1}.get(body[k], 0)
                k += 1
            flat, d2 = [], 0
            for ch in re.sub(r"//.*", "", body[start:k - 1]):
                if ch in "{(<[":
                    d2 += 1
                elif ch in "})>]":
                    d2 -= 1
                elif d2 == 0:
                    flat.append(ch)
                    continue
                flat.append(" ")
            defined |= set(re.findall(r"(?:^|[,|])\s*(?:#\[[^\]]*\]\s*)?([A-Z][A-Za-z0-9_]*)", "".join(flat)))
        defined |= set(re.findall(r"\b(?:const|static)\s+([A-Z][A-Z0-9_]*)", body))
        code = re.sub(r"/\*.*?\*/", "", re.sub(r"//.*", "", body), flags=re.S)
        for mm in re.finditer(r"(?:[:>]|->|<|,|&|\(|\bdyn|\bimpl|\bmut)\s*(?:&\s*)?(?:mut\s+)?([A-Z][A-Za-z0-9_]*)\b"
                              r"(?!\s*[{(:!])", code):
            uses[b["part"]][mm.group(1)] += 1
    return defined, uses


def admitted(m, crate):
    """A §34 or §35 table row whose first cell names the crate."""
    pat = re.compile(rf"(?<![A-Za-z0-9_-]){re.escape(crate)}(?![A-Za-z0-9_-])")
    return any(l.startswith("| ") and k.split(".")[0] in ("34", "35") and pat.search(cells(l)[0])
               for l, k in zip(m["text_lines"], m["keys"]))


def rule16(m, ctx):
    defined, uses = rust_types(m["rust"])
    out, opaque = [], {}
    for part in PART_ORDER:
        und = sorted(t for t in uses.get(part, {}) if t not in defined and t not in ALLOWED_TYPES and len(t) > 1)
        third = [t for t in und if t in THIRD_PARTY]
        und = [t for t in und if t not in THIRD_PARTY]
        opaque[part] = sorted(t for t in und if OPAQUE.search(t))
        real = [t for t in und if not OPAQUE.search(t)]
        if real:
            out.append(V(part, f"{len(real)} type(s) used in a Rust block and defined by none: {', '.join(real)}"))
        for t in third:
            if not admitted(m, THIRD_PARTY[t]):
                out.append(V(part, f"third-party type {t} ({THIRD_PARTY[t]}) has no §34/§35 admission row"))
    ctx["opaque"] = opaque
    return out


# ---------------------------------------------------------------- evidence rules (8–12, 24, 25, 33; BD-0003.7)

EXEMPTIONS_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "exemptions.json")
# exemption section -> its key fields; every entry must also state a non-empty "reason"
EX_SCHEMA = {"rule10_po": ("gate", "po"), "rule10_check": ("gate", "check"), "rule33_owner_rows": ("gate",),
             "rule33_gate_prefix": ("prefix",), "rule33_roles": ("role",)}


def load_exemptions(path=EXEMPTIONS_FILE):
    """Rules 10 and 33's reasoned exemptions and rule 33's aliases. An entry without a stated reason is refused."""
    try:
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
    except (OSError, ValueError) as e:
        raise ParseError(f"exemptions {path}: {e}") from None
    if not isinstance(data, dict):
        raise ParseError(f"exemptions {path}: not a JSON object")
    for k in data:
        if k not in EX_SCHEMA and k not in ("about", "rule33_aliases"):
            raise ParseError(f"exemptions: unknown section {k!r}")
    for k, keys in EX_SCHEMA.items():
        for i, e in enumerate(data.get(k, [])):
            if not isinstance(e, dict) or any(not isinstance(e.get(x), str) or not e[x].strip() for x in keys):
                raise ParseError(f"exemptions: {k}[{i}] lacks one of {', '.join(keys)}")
            if not isinstance(e.get("reason"), str) or not e["reason"].strip():
                raise ParseError(f"exemptions: {k}[{i}] ({' '.join(e[x] for x in keys)}) states no reason; an "
                                 "exemption without a reason is refused")
            if "filer" in e and not isinstance(e["filer"], int):
                raise ParseError(f"exemptions: {k}[{i}] filer must be a bead number")
    for i, e in enumerate(data.get("rule33_aliases", [])):
        try:
            re.compile(e["pattern"])
            assert re.fullmatch(r"SRC-[A-Z]{2,3}-\d{3}", e["src"])
        except (TypeError, KeyError, re.error, AssertionError):
            raise ParseError(f"exemptions: rule33_aliases[{i}] needs a valid pattern and an SRC ID") from None
    return data


EVID = re.compile(r"(?<![A-Z0-9-])(TA-\d+|T-[A-Z]+-\d+[a-z]?|FX-(?:[A-Z]+-)?\d+[a-z]?)(?![0-9A-Za-z])")
GATE_ROW = re.compile(r"^\|\s*[`*]*((?:GATE|KILL)-[A-Z0-9]+(?:-[A-Z0-9]+)*)[`*]*")
PO_ROW = re.compile(r"^\|\s*[`*]*(PO-[A-Z]+-\d+)(?![0-9…–-])")
PROVES_TOKEN = re.compile(r"(PO-[A-Z]+-\d+(?:\s*(?:…|\.\.|–)\s*\d+)?)(\s*\([^()]*\bpart\b[^()]*\))?")
# Sections whose GATE/KILL/PO rows are history or crosswalks, not definitions (r3, r4).
NOT_DEFINING = ("40.5", "40.6", "B.5", "B.6", "H.2", "K.4", "42.3", "B.2", "L")
REGISTER = "40.3"  # §40.3's gate register (D10a): a gate's row there is used only when it has no owner row
REGF = re.compile(r"registries/[a-z_]+\.toml")
NEVER = date(9999, 1, 1)  # M-P and owner-decision WPs: never available by a dated cutoff


def expand_ids(s, kind):
    """PO-X-1…4, PO-X-1..4, PO-X-1–4, PO-X-6/7, PO-X-3, -4, -14 and "PO-X-4…6 and PO-X-19" to full IDs."""
    out, pos = [], 0
    pat = re.compile(rf"{kind}-([A-Z]+)-(\d+)")
    while True:
        mm = pat.search(s, pos)
        if not mm:
            return out
        area, a = mm.group(1), int(mm.group(2))
        j = mm.end()
        rm = re.match(r"\s*(?:…|\.\.|–)\s*(?:" + kind + r"-" + area + r"-)?(\d+)", s[j:])
        if rm:
            out += [f"{kind}-{area}-{k}" for k in range(a, int(rm.group(1)) + 1)]
            j += rm.end()
        else:
            out.append(f"{kind}-{area}-{a}")
        while True:
            sm = re.match(r"/(\d+)", s[j:])
            cm = re.match(r"\s*(?:,\s*(?:and\s+|or\s+)?|\s+and\s+|\s+or\s+)-(\d+)(?:\s*(?:…|\.\.|–)\s*(\d+))?", s[j:])
            if sm:
                out.append(f"{kind}-{area}-{sm.group(1)}")
                j += sm.end()
            elif cm:
                x, y = int(cm.group(1)), int(cm.group(2) or cm.group(1))
                out += [f"{kind}-{area}-{k}" for k in range(x, y + 1)]
                j += cm.end()
            else:
                break
        pos = j


def expand_gates(s, kinds="GATE|KILL"):
    """GATE-X-a, -b / GATE-X-1…3 / GATE-X-1/2 shorthands to full IDs."""
    out, pos = [], 0
    pat = re.compile(rf"({kinds})-([A-Z0-9]+)((?:-[A-Z0-9]+)*)")
    while True:
        mm = pat.search(s, pos)
        if not mm:
            return out
        kind, area, rest = mm.groups()
        base = f"{kind}-{area}{rest}"
        j = mm.end()
        rm, sm = re.match(r"…(\d+)", s[j:]), re.match(r"((?:/\d+)+)", s[j:])
        num = re.search(r"-(\d+)$", base)
        if rm and num:
            stem = base[: base.rfind("-")]
            out += [f"{stem}-{k}" for k in range(int(num.group(1)), int(rm.group(1)) + 1)]
            j += rm.end()
        elif sm and num:
            stem = base[: base.rfind("-")]
            out += [base] + [f"{stem}-{k}" for k in sm.group(1).strip("/").split("/")]
            j += sm.end()
        else:
            out.append(base)
        while True:
            cm = re.match(r"\s*(?:\([^()]*\))?\s*(?:,\s*(?:and\s+)?|\s+and\s+)-([A-Z0-9]+(?:-[A-Z0-9]+)*)(?:…(\d+))?",
                          s[j:])
            if not cm:
                break
            suf = cm.group(1)
            if cm.group(2) and re.fullmatch(r"\d+", suf):
                out += [f"{kind}-{area}-{k}" for k in range(int(suf), int(cm.group(2)) + 1)]
            else:
                out.append(f"{kind}-{area}-{suf}")
            j += cm.end()
        pos = j


def proves_sentence(acc):
    """A bead's proved set is its "Proves …" sentence; later sentences may name POs that run elsewhere."""
    if "Proves" not in acc:
        return ""
    return re.split(r"\.\s+(?=[A-Z])|\.$", acc[acc.index("Proves"):], maxsplit=1)[0]


def strip_was(s):
    return re.sub(r"\([^()]*\b[Ww]as\b[^()]*\)", "", s)


def mods(s):
    """`frr-crate::module` names (r5 R29), including "`frr-x::a` and `::b`" and "`frr-x` (`::a`, `::b`)" lists."""
    out = set()
    for mm in re.finditer(r"(frr[-_][a-z0-9_-]+?)((?:::[a-z_]+)+)", s):
        out.add(mm.group(1).replace("_", "-") + "::" + mm.group(2).split("::")[1])
    lists = r"(frr[-_][a-z0-9_-]+?)::([a-z_]+)`?((?:\s*(?:,|and|or)\s*(?:and\s+|or\s+)?`::[a-z_]+`)+)"
    for mm in re.finditer(lists, s):
        for x in re.findall(r"::([a-z_]+)", mm.group(3)):
            out.add(mm.group(1).replace("_", "-") + "::" + x)
    for mm in re.finditer(r"`(frr-[a-z0-9-]+)`\s*\(([^)]*)\)", s):
        for x in re.findall(r"`::([a-z_]+)`", mm.group(2)):
            out.add(mm.group(1) + "::" + x)
    return out


def section_rows(lines, start_prefix):
    """The table rows of the paragraph that starts with `start_prefix`, up to the next non-table text line."""
    out, on = [], False
    for i, l in enumerate(lines):
        if l.startswith(start_prefix):
            on = True
        elif on and l.startswith("| ") and not l.startswith("|---"):
            out.append((i + 1, cells(l)))
        elif on and l.strip() and not l.startswith("|"):
            if out:
                break
    return out


def ev(m, ctx):
    """The shared evidence index (beads, claims, filers, runners, owner rows, maps), built once per run."""
    if "ev" in ctx:
        return ctx["ev"]
    B, g = m["bead"], bead_graph(m)
    memo, succ = {}, succ_of(g)
    e = {"memo": memo}
    e["clos"] = lambda n: ancestors(g, n, memo) | {n}

    def desc(n):
        seen, st = set(), [n]
        while st:
            for d in succ.get(st.pop(), ()):
                if d not in seen:
                    seen.add(d)
                    st.append(d)
        return seen
    e["desc"] = desc
    claims, full, part = defaultdict(list), defaultdict(set), defaultdict(set)
    for n, b in B.items():
        for mm in PROVES_TOKEN.finditer(proves_sentence(b["acc"])):
            for po in expand_ids(mm.group(1), "PO"):
                claims[n].append((po, mm.group(2) or ""))
                (part if mm.group(2) else full)[po].add(n)
    e["claims"], e["full"], e["part"] = claims, full, part
    e["provers"] = {po: full[po] | part[po] for po in set(full) | set(part)}
    filers, runners = defaultdict(set), defaultdict(set)
    for n, b in B.items():
        if b["type"] == "gate":
            for x in expand_gates(b["title"]):
                filers[x].add(n)
        for x in set(EVID.findall(b["title"] + " " + b["acc"])):
            runners[x].add(n)
    e["filers"], e["runners"] = filers, runners
    owner, reg, po_def, po_row_text = {}, {}, {}, {}
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        if not l.startswith("|"):
            continue
        p = part_of(k)
        if p in ("D10b", "D11") or any(k == h or k.startswith(h + ".") for h in NOT_DEFINING):
            continue
        mm = GATE_ROW.match(l)
        if mm:
            in_reg = p == "D10a" and (k == REGISTER or k.startswith(REGISTER + "."))
            (reg if in_reg else owner).setdefault(mm.group(1), (i + 1, l))
        mm = PO_ROW.match(l)
        if mm:
            po_def.setdefault(mm.group(1), i + 1)
            po_row_text.setdefault(mm.group(1), l)
    e["owner_gate"], e["reg_gate"], e["po_def"], e["po_row_text"] = owner, reg, po_def, po_row_text
    lines = m["text_lines"]
    vmap = defaultdict(dict)  # po -> {part keyword or "": producers}
    rows8 = section_rows(lines, "**Verification-input map")
    for _, c in rows8:
        if re.match(r"PO-[A-Z]+-\d+$", c[0]):
            kw = re.search(r"part:\s*([^|)]+?)\s*$", c[1])
            vmap[c[0]][kw.group(1).strip() if kw else ""] = {int(x) for x in re.findall(r"\b\d{4}\b", c[2])}
    e["vmap"], e["vmap_rows"] = vmap, sum(1 for _, c in rows8 if c[0].startswith("PO-"))
    pmap, amap, arows = defaultdict(dict), {}, 0
    for line, c in section_rows(lines, "**Producer map"):
        if c[0] == "Consumer":
            continue
        prods = {int(x) for x in re.findall(r"\b(\d{4})\b", c[1])}
        if re.match(r"^(?:BD-)?\d{4}", c[0]):
            for cb in re.findall(r"\b(\d{4})\b", c[0]):
                for p_ in prods:
                    pmap[int(cb)][p_] = (line, c[2] if len(c) > 2 else "")
        else:
            arows += 1
            for art in re.findall(r"`([^`]+)`", c[0]):
                amap[art] = (prods, "external" in c[1], line)
    e["pmap"], e["amap"], e["artifact_rows"] = pmap, amap, arows
    ctx["ev"] = e
    return e


def avail(m, n):
    """Earliest availability (r4): the later of the WP's first milestone and the bead's §45 table start (§43.2;
    the M0 table opens with Week 0; M-P never)."""
    b, cal = m["bead"][n], m["cal"]
    sp = m["wp"].get(b["wp"], {}).get("span", set())
    t = b["table"]
    tstart = cal["W0"][0] if t == 0 else cal[t][0] if t in (1, 2, 3) else NEVER
    return max(cal[min(sp)][0] if sp else NEVER, tstart)


def latest_end(m, n):
    """Latest registered completion of an undated bead (r5): the end of its WP's last milestone; a Week-0-only WP
    ends with Week 0; an owner-decision WP never."""
    w = m["wp"].get(m["bead"][n]["wp"], {})
    if "Week 0" in w.get("ms", "") and not re.search(r"\bM\d\b", w["ms"]):
        return m["cal"]["W0"][1]
    sp = w.get("span", set())
    return m["cal"][max(sp)][1] if sp else NEVER


def window_start(m, d):
    """The start of the §43.2 window that contains `d` (Week 0 first, since it overlaps M0)."""
    for k in ["W0", *range(7)]:
        a, b = m["cal"][k]
        if a <= d <= b:
            return a
    return d


def dated_cutoff(acc):
    mm = re.search(r"\bFile by (\d{4})-(\d{2})-(\d{2})", acc)
    return date(*map(int, mm.groups())) if mm else None


def reported(ctx, n, subject, detail):
    ctx["reported"].append({"rule": f"plan-check/rule-{n}", "subject": subject, "detail": detail})


def beads(ns):
    return ", ".join(f"BD-{x:04d}" for x in sorted(ns))


def part_row(rows, part):
    """The map row a "(… part …)" claim uses: the keyword its text names first; None when it names none."""
    found = sorted((part.lower().find(k.lower()), k) for k in rows if k and k.lower() in part.lower())
    return found[0][1] if found else None


def rule8(m, ctx):
    e, out = ev(m, ctx), []
    for n in sorted(e["claims"]):
        c = e["clos"](n)
        for po, part in e["claims"][n]:
            rows = e["vmap"].get(po)
            if not rows:
                continue
            key = part_row(rows, part) if part else ""
            if key is None:
                continue  # a part claim with no row of its own is not held to the whole PO's inputs
            ctx.setdefault("rule8_checked", []).append((n, po, key))
            need = rows.get(key, set())
            if need - c:
                out.append(V(f"BD-{n:04d}", f"proves {po}{' (' + key + ' part)' if key else ''} without producer(s) "
                             f"{beads(need - c)} in its closure (verification-input map)"))
    ctx["rule8"] = {"map_rows": e["vmap_rows"], "pos": len(e["vmap"])}
    return out


def rule9(m, ctx):
    files = defaultdict(set)  # WP -> the gates its gate beads file
    for b in m["bead"].values():
        if b["type"] == "gate":
            files[b["wp"]] |= set(expand_gates(b["title"]))
    out = []
    for w, wp in sorted(m["wp"].items()):
        rest = wp["gates"]
        for pm in re.finditer(r"\(([^()]*closed in [^()]*)\)", wp["gates"]):
            seg = pm.group(1)
            where = [int(x) for x in re.findall(r"WP-(\d+)", seg.split("closed in", 1)[1])]
            for g in expand_gates(seg, "GATE"):
                if not any(g in files[x] for x in where):
                    out.append(V(f"WP-{w:02d}", f"{g} is said closed in {', '.join(f'WP-{x:02d}' for x in where)} "
                                 "but no gate bead there files it"))
            rest = rest.replace(pm.group(0), " ")
        for g in expand_gates(rest, "GATE"):
            if g not in files[w]:
                out.append(V(f"WP-{w:02d}", f"{g} is listed as closed but no WP-{w:02d} gate bead files it"))
    return out


def rule10(m, ctx):
    e, ex, out = ev(m, ctx), m["ex"], []
    po_ex = {(x["gate"], x["po"]): x["reason"] for x in ex.get("rule10_po", [])}
    ck_ex = {(x["gate"], x["check"], x.get("filer")): x["reason"] for x in ex.get("rule10_check", [])}
    rows, pairs = {**e["reg_gate"], **e["owner_gate"]}, 0
    for g in sorted(rows):
        line, row = rows[g]
        filers = e["filers"].get(g, set())
        pos_ = sorted(set(expand_ids(row, "PO")))
        if pos_ and not filers:
            reported(ctx, 10, g, f"line {line} names {len(pos_)} PO(s) but no gate bead files it")
        for f in sorted(filers):
            c = e["clos"](f)
            for po in pos_:
                if (g, po) in po_ex:
                    reported(ctx, 10, g, f"filed by BD-{f:04d}: {po} exempt ({po_ex[(g, po)]})")
                elif po not in e["provers"]:
                    out.append(V(g, f"line {line}: filed by BD-{f:04d}, needs {po}, which no bead proves"))
                elif not e["full"].get(po, set()) & c:
                    if e["part"].get(po, set()) & c:
                        reported(ctx, 10, g, f"filed by BD-{f:04d}: {po} only through the partial claim(s) of "
                                 f"{beads(e['part'][po] & c)}")
                    else:
                        out.append(V(g, f"line {line}: filed by BD-{f:04d}, needs {po}; its provers "
                                     f"{beads(e['provers'][po])} are not in the filer's closure"))
        ids = sorted(set(EVID.findall(strip_was(row))))
        if not filers:
            continue
        for x in ids:
            if (g, x, None) in ck_ex:
                reported(ctx, 10, g, f"{x} exempt ({ck_ex[(g, x, None)]})")
                continue
            pairs += 1
            run_ = {r for r in e["runners"].get(x, set()) if r not in filers or x in m["bead"][r]["acc"]}
            if not run_:
                out.append(V(g, f"line {line} names {x}, and no runner bead names it"))
                continue
            for f in sorted(filers):
                if (g, x, f) in ck_ex:
                    reported(ctx, 10, g, f"filed by BD-{f:04d}: {x} exempt ({ck_ex[(g, x, f)]})")
                    continue
                if run_ & e["clos"](f):
                    continue
                cut = dated_cutoff(m["bead"][f]["acc"])
                ready = sorted(r for r in run_ if cut and avail(m, r) <= cut)
                if ready:
                    reported(ctx, 10, g, f"dated filer BD-{f:04d} (File by {cut}): {x} runner(s) {beads(ready)} "
                             "available by the cutoff")
                    continue
                out.append(V(g, f"line {line}: filed by BD-{f:04d}, names {x}; its runner(s) {beads(run_)} are "
                             "not in the filer's closure" + (f" nor available by {cut}" if cut else "")))
    ctx["rule10_pairs"] = pairs
    return out


def rule11(m, ctx):
    e, out = ev(m, ctx), []
    for po, line in sorted(e["po_def"].items()):
        if po not in e["provers"]:
            out.append(V(po, f"line {line}: a PO definition row that no bead proves"))
        elif not e["full"].get(po):
            reported(ctx, 11, po, f"proved only in named parts, by {beads(e['part'][po])}")
    for po in sorted(e["provers"]):
        if po not in e["po_def"]:
            out.append(V(po, f"proved by {beads(e['provers'][po])} but has no definition row"))
    ctx["rule11"] = {"defined": len(e["po_def"]), "proved": len(set(e["po_def"]) & set(e["provers"])),
                     "part_only": sum(1 for po in e["po_def"] if po in e["provers"] and not e["full"].get(po))}
    return out


def rule12(m, ctx):
    """Producers a bead's acceptance names for its inputs: each `frr-crate::module` or `registries/*.toml` it cites
    whose producer-map artifact row names a builder bead. Pairs the map declares are rule 24's."""
    e, out, n12 = ev(m, ctx), [], 0
    declared = {(c, p) for c, ps in e["pmap"].items() for p in ps}
    for c, b in sorted(m["bead"].items()):
        acc = strip_was(b["acc"])
        for x in sorted(mods(acc) | set(REGF.findall(acc))):
            for p in sorted(e["amap"].get(x, (set(), False, 0))[0]):
                if p == c or (c, p) in declared or p not in m["bead"]:
                    continue
                n12 += 1
                if p in e["desc"](c):
                    out.append(V(f"BD-{c:04d}", f"misplaced witness: its acceptance names {x}, built by BD-{p:04d}, "
                                 "which is downstream; the edge would induce a cycle, so the witness moves to a later "
                                 "bead"))
                elif p not in e["clos"](c):
                    out.append(V(f"BD-{c:04d}", f"its acceptance names {x}, built by BD-{p:04d}, which is not in "
                                 "its closure"))
    ctx["rule12_pairs"] = n12
    return out


def rule24(m, ctx):
    e, out = ev(m, ctx), []
    for c, ps in sorted(e["pmap"].items()):
        if c not in m["bead"]:
            out.append(V(f"BD-{c:04d}", "a producer-map consumer that is not a bead"))
            continue
        for p, (line, why) in sorted(ps.items()):
            if p not in m["bead"]:
                out.append(V(f"BD-{c:04d}", f"line {line}: producer BD-{p:04d} is not a bead"))
            elif p in e["desc"](c):
                out.append(V(f"BD-{c:04d}", f"line {line}: misplaced witness, producer BD-{p:04d} is downstream "
                             f"({why[:80]})"))
            elif p not in e["clos"](c):
                out.append(V(f"BD-{c:04d}", f"line {line}: producer BD-{p:04d} is not in its closure ({why[:80]})"))
    for art, (ps, external, line) in sorted(e["amap"].items()):
        if not ps and not external:
            out.append(V(art, f"line {line}: an artifact row with no builder bead and no 'external' mark"))
        for p in sorted(ps - set(m["bead"])):
            out.append(V(art, f"line {line}: builder BD-{p:04d} is not a bead"))
    ctx["rule24"] = {"bead_pairs": sum(len(v) for v in e["pmap"].values()), "consumers": len(e["pmap"]),
                     "artifacts": len(e["amap"]), "artifact_rows": e["artifact_rows"]}
    return out


def rule25(m, ctx):
    e, named = ev(m, ctx), defaultdict(set)
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        if part_of(k) not in ("D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9") or not k:
            continue
        # history is not a producer claim: drop "(… was …)" notes and "Round 1 offered/wrote …" sentences
        l = re.sub(r"\([^()]*\b(?:[Ww]as|r1|round [01])\b[^()]*\)", "", l)
        l = " ".join(s for s in re.split(r"(?<=\.)\s+", l)
                     if not re.search(r"[Rr]ound [01] (?:offered|wrote|said|had)", s))
        for x in mods(l) | set(REGF.findall(l)):
            named[x].add(f"line {i + 1}")
    for n, b in m["bead"].items():
        for x in mods(b["acc"]) | set(REGF.findall(b["acc"])):
            named[x].add(f"BD-{n:04d}")
    builders = set(e["amap"])
    for b in m["bead"].values():
        builders |= mods(b["title"]) | set(REGF.findall(b["title"]))
    for wp in m["wp"].values():
        builders |= mods(wp["crates"]) | set(REGF.findall(wp["crates"]))
    out = [V(x, f"named at {', '.join(sorted(named[x])[:4])}{' …' if len(named[x]) > 4 else ''}; no builder bead "
             "title, §44.2 crate cell or producer-map artifact row") for x in sorted(named) if x not in builders]
    ctx["rule25"] = {"named": len(named), "with_builder": len(named) - len(out)}
    return out


def src_ids(s):
    out = set()
    for mm in re.finditer(r"SRC-([A-Z]{2,3})-(\d{3})((?:…\d{3})?)((?:(?:,\s*|\s+and\s+)-\d{3}(?:…\d{3})?)*)", s):
        cc, a = mm.group(1), int(mm.group(2))
        out |= ({f"SRC-{cc}-{k:03d}" for k in range(a, int(mm.group(3)[1:]) + 1)} if mm.group(3)
                else {f"SRC-{cc}-{a:03d}"})
        for x, y in re.findall(r"-(\d{3})(?:…(\d{3}))?", mm.group(4)):
            out |= {f"SRC-{cc}-{k:03d}" for k in range(int(x), int(y) + 1)} if y else {f"SRC-{cc}-{x}"}
    return out


def coverage_ms(cell, window):
    mm = re.search(r"\bM(\d)\b", cell)
    if mm:
        return int(mm.group(1))
    d = re.search(r"(\d{4})-(\d{2})-(\d{2})", cell)
    if d:
        dd = date(*map(int, d.groups()))
        return next((k for k, (a, b) in window.items() if a <= dd <= b), M_P)
    return None


def coverage(m):
    """D3 §11.4's coverage table rows, its "Was" parser sentence, App. J's roles and names."""
    rows, was, inside = [], "", False
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        if l.startswith("| Source (App. J) | Interpreter"):
            inside = True
            continue
        if inside and not l.startswith("|"):
            inside = False
        if inside and not l.startswith("|---"):
            c = cells(l)
            if len(c) >= 5:
                rows.append({"line": i + 1, "src": c[0], "build": c[2], "gate": c[3], "ms": c[4]})
        if "Parser and reference-set coverage" in l and part_of(k) == "D3":
            was = l
    role, name = {}, {}
    for l, k in zip(m["text_lines"], m["keys"]):
        mm = re.match(r"^\| (SRC-[A-Z]{2,3}-\d{3}) \|", l)
        if mm and k.split(".")[0] == "J":
            c = cells(l)
            name[mm.group(1)], role[mm.group(1)] = c[1], (c[8] if len(c) > 8 else "")
    return rows, was, role, name


def rule33(m, ctx):
    e, ex, out = ev(m, ctx), m["ex"], []
    rows, was, role, name = coverage(m)
    # a dated coverage cell counts in the milestone whose window holds it; M0's opens with Week 0 (r6b)
    cal = m["cal"]
    window = {0: (cal["W0"][0], cal[0][1]), **{k: cal[k] for k in range(1, 7)}}
    aliases = [(re.compile(a["pattern"]), a["src"]) for a in ex.get("rule33_aliases", [])]
    exempt_rows = {x["gate"]: x["reason"] for x in ex.get("rule33_owner_rows", [])}
    B = m["bead"]
    row_beads = [{int(x) for x in re.findall(r"BD-(\d{4})", r["build"])} for r in rows]
    covered = set().union(*(src_ids(r["src"]) for r in rows)) if rows else set()
    provers = defaultdict(set)
    for n, b in B.items():
        mm = re.search(r"Proves ((?:PO-[A-Z]+-\d+[a-z]?(?: \([^)]*\))?(?:, | and |, and )?)+)", b["acc"])
        for p in re.findall(r"PO-[A-Z]+-\d+[a-z]?", mm.group(1)) if mm else ():
            provers[p].add(n)
    reach_all = lambda bs, f: all(x in e["clos"](f) for x in bs if x in B)  # noqa: E731
    # (a) table rows
    for r, bs in zip(rows, row_beads):
        tag = f"line {r['line']} ({r['src'][:40]})"
        if not bs:
            out.append(V(tag, "(a) the row names no building bead"))
        for x in sorted(bs - set(B)):
            out.append(V(tag, f"(a) building bead BD-{x:04d} does not exist"))
        stated = coverage_ms(r["ms"], window)
        for x in sorted(bs & set(B)):
            if stated is not None and bead_milestone(m, x) > stated:
                out.append(V(tag, f"(a) BD-{x:04d} sits at M{bead_milestone(m, x)}, after the row's milestone "
                             f"{r['ms']}"))
        explicit = {int(x) for x in re.findall(r"BD-(\d{4})", r["gate"])}
        for g in dict.fromkeys(expand_gates(r["gate"]) + re.findall(r"PO-[A-Z]+-\d+", r["gate"])):
            fl = e["filers"].get(g, set()) | provers.get(g, set())
            if not fl and not explicit:
                out.append(V(tag, f"(a) {g} has no filing bead"))
                continue
            for f in sorted(explicit & set(B)):
                miss = [x for x in sorted(bs) if x in B and x not in e["clos"](f)]
                if miss:
                    out.append(V(tag, f"(a) {g}'s named filer BD-{f:04d} lacks {beads(miss)} in its closure"))
            if fl and not any(reach_all(bs, f) for f in fl):
                best = min(fl, key=lambda f: len([x for x in bs if x in B and x not in e["clos"](f)]))
                out.append(V(tag, f"(a) no filer of {g} ({beads(fl)}) reaches "
                             f"{beads(x for x in bs if x in B and x not in e['clos'](best))}"))
    # (b) the parser list
    mm = re.search(r"Parsers cover (.*?) \(spine", was)
    names = re.split(r",\s*(?:and\s+)?|\s+and\s+", mm.group(1)) if mm else []
    mm = re.search(r'\)":\s*(.*?) had no building bead', was)
    if mm:
        names += [x.replace("the ", "").replace("'s", "").strip()
                  for x in re.split(r",\s*(?:and\s+)?|\s+and\s+", mm.group(1))]
    for nm in dict.fromkeys(x.strip() for x in names if x.strip()):
        key = {"FAF": "FAF5", "EIS counts": "EIS"}.get(nm, nm)
        if not any(key in r["src"] for r in rows):
            out.append(V(f"§11.4 parser {nm}", "(b) the parser has no coverage-table row"))
    # (c) owner gate and kill rows naming a covered source; (d) uncovered v1 sources
    table_gates = {g for r in rows for g in expand_gates(r["gate"])}
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        if part_of(k) not in ("D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9") or k.split(".")[0] == "J":
            continue
        mm = re.match(r"^\|\s*[`*]*((?:GATE|KILL)-[A-Z0-9]+(?:-[A-Z0-9]+)*)[`*]*\s*(?:\([^|]*\))?\s*\|", l)
        if not mm:
            continue
        g = mm.group(1)
        body = "|".join(cells(l)[1:])
        named = sorted(src_ids(body) | {s for p, s in aliases if p.search(body)})
        why = exempt_rows.get(g) or next((x["reason"] for x in ex.get("rule33_gate_prefix", [])
                                          if g.startswith(x["prefix"]) and g not in table_gates), None)
        if why:
            if named:
                reported(ctx, 33, f"line {i + 1} {g}", f"names {', '.join(named)}; exempt ({why})")
            continue
        fl = e["filers"].get(g, set())
        if not fl:
            continue  # a gate with no filer is the timing rules' finding (BD-0003.8)
        for s in named:
            cand = [(bs, r) for bs, r in zip(row_beads, rows) if s in src_ids(r["src"])]
            if cand:
                if not any(reach_all(bs, f) for bs, _ in cand for f in fl):
                    bs, r = cand[0]
                    out.append(V(f"line {i + 1} {g}", f"(c) names {s}; its filer(s) {beads(fl)} reach none of "
                                 f"coverage row line {r['line']}'s {beads(bs)}"))
                continue
            rl = role.get(s, "")
            if s not in role or not re.search(r"Cal|Val|Mon", rl):
                continue  # not a v1-role App. J source
            why = next((x["reason"] for x in ex.get("rule33_roles", []) if x["role"] in rl), None)
            if why:
                reported(ctx, 33, f"line {i + 1} {g}", f"names {s} (role {rl[:20]}); exempt ({why})")
                continue
            pats = [p for p, ss in aliases if ss == s]
            says = lambda t: s in t or any(p.search(t) for p in pats)  # noqa: E731
            has = sorted({x for f in fl for x in e["clos"](f) if says(B[x]["acc"] + B[x]["title"])})
            msg = f"(d) names {s} ({name.get(s, s)[:40]}; role {rl[:20]}), which no coverage row lists"
            if has:
                reported(ctx, 33, f"line {i + 1} {g}", f"{msg}; beads in its filer closure name it: {beads(has[:4])}")
            else:
                out.append(V(f"line {i + 1} {g}", f"{msg}, and no bead in its filer closure ({beads(fl)}) names it"))
    ctx["rule33"] = {"rows": len(rows), "covered_sources": len(covered)}
    return out


# number -> (alias, title, function)
# ---------------------------------------------------------------- BD-0003.8: timing and register rules
# Each defect is reported once. Rule 5 (BD-0003.6) owns §45 table order and WP-span availability; rule 13 adds the
# milestone windows inside a table and the dated checkpoints. Rules 23 and 27 extend rule 13 and rule 28 tightens
# rule 22 (§44.4), so a subject the base rule failed is reported by the extension, not failed again.

DATE = re.compile(r"(\d{4})-(\d{2})-(\d{2})")
OPEN_ROW = re.compile(r"^\|\s*[`*]*((?:OPEN-[A-Z]+-\d+|OD-\d+))[`*]*")
EVAL_NOTE = re.compile(r"first evaluation|evaluation note")
# r4 R20: checkable-criterion tokens; clauses that only report a filing, comparison or evaluation.
CRIT = re.compile(r"≥|≤|<|>|±|\bwithin\b|\bpass(?:es|ed)?\b|\bfails?\b|\bfailed\b|refus|\bmust\b|\bnever\b|"
                  r"\bexactly\b|\bequals?\b|\bidentical\b|\bzero\b|owner row|Proves PO-|\bunmet\b|\bno\b|\bnone\b|"
                  r"\bonly if\b|\bat most\b|\bat least\b|\b[Ee]very\b|\b[Ee]ach\b|\b[Aa]ll\b|\bgreen\b|\bbefore\b|"
                  r"\bby \d{4}-|\bfires?\b|\btriggers?\b|\breject|\bblock|\bunchanged\b|\bcannot\b|\breproduces?\b|"
                  r"\bmatch(?:es)?\b|\bagrees?\b|\bdetect|\bbounded\b|\bwithheld\b|\bunless\b|\bconserved\b|"
                  r"\bchanges? on\b|\braises?\b|\bnot met\b", re.I)
VACUOUS = re.compile(r"\bRecords? filed\b|\breceipts? filed\b|\bcompared with\b|\bevaluated\b|"
                     r"\bVerdict is\b[^.]*\bor\b|\bfinds no\b", re.I)
EXIT_TITLE = re.compile(r"exit review|M\d exit")
# r5 R30: a gate bead's decision clause.
DEC = re.compile(r"\bpass(?:es|ed)?\b|\bfail(?:s|ed|ure)?\b|\bfires?\b|\bfired\b|\bmet\b|\bunmet\b|owner row|"
                 r"Proves PO-|≥|≤|\b\d+(?:\.\d+)?\s*%|\brefus|\btriggers?\b|\bNo M\d exit\b|\bone D2 digest\b|"
                 r"\bowning predicates?\b|\bbarred\b", re.I)
# r5 R26: When cells that are standing (not due at a milestone), so an empty filing cell is expected.
STANDING = re.compile(r"every CI run|per merge|every merge|always|every campaign|standing|each NARN release|"
                      r"at each|at surface|at store|at solver|at offline|at external|at proof|per pack|per decision",
                      re.I)
# §43.n exit lists; the M1 list (§43.6) is rule 20's.
EXIT_SECS = (("43.5", 0), ("43.6", 1), ("43.7", 2), ("43.8", 3), ("43.9", 4), ("43.10", 6))
EXIT_SKIP = ("Expected failure", "Source of this list", "Dispositions, not only passes", "The spine's examples",
             "not blocking")


def history_free(acc):
    """Acceptance text without its history notes: "(… was …)", 'was "…"' and "was (round n) …"."""
    a = re.sub(r"\([^()]*\b[Ww]as\b[^()]*\)", "", acc)
    return re.sub(r"\b[Ww]as \(round \d\)[^.]*\.?|\b[Ww]as \"[^\"]*\"", "", a)


def register(m, ctx):
    """§40.3's index rows (D10a): ID, line, ID cell, owner cell, When, filing-bead cell and filers, kind, pointer."""
    if "reg" in ctx:
        return ctx["reg"]
    rows = []
    for i, (l, k) in enumerate(zip(m["text_lines"], m["keys"])):
        if not (k == REGISTER or k.startswith(REGISTER + ".")) or part_of(k) != "D10a":
            continue
        mm = GATE_ROW.match(l)
        if not mm:
            continue
        c = cells(l)
        if len(c) != 6:
            raise ParseError(f"line {i + 1}: §40.3 row has {len(c)} cells, not 6")
        rows.append({"line": i + 1, "id": mm.group(1), "idcell": c[0], "owner": c[1], "when": c[2],
                     "filers": {int(x) for x in re.findall(r"BD-(\d{4})", c[3])}, "kind": c[4], "ptr": c[5],
                     "raw": l})
    ctx["reg"] = rows
    return rows


def checkpoint_filers(m, row):
    """A checkpoint's filers: its filing-bead cell; for a row without one (a kill), the beads whose acceptance
    names the ID (r4)."""
    if row["filers"]:
        return {f for f in row["filers"] if f in m["bead"]}
    pat = re.compile(rf"{re.escape(row['id'])}(?![0-9A-Z-])")
    return {n for n, b in m["bead"].items() if pat.search(b["acc"])}


def names_date(acc, d):
    """A bead is a checkpoint's dated filer when its acceptance names the date, unless it names the date only to
    say another bead owns that disposition (later reevaluation or claim admission)."""
    iso = d.isoformat()
    return iso in acc and not re.search(rf"{iso}\)? is owned by", acc)


def checkpoints(m, ctx):
    """(row, date, dated filers) for every date a §40.3 When cell names, in cell order (r4 R21, r5 R25)."""
    out = []
    for r in register(m, ctx):
        cand = checkpoint_filers(m, r)
        for d in (date(*map(int, x)) for x in DATE.findall(r["when"])):
            out.append((r, d, cand, sorted(f for f in cand if names_date(m["bead"][f]["acc"], d))))
    return out


def rule13(m, ctx):
    out, B, e = [], m["bead"], ev(m, ctx)
    ms, exc = {n: bead_milestone(m, n) for n in B}, exc_beads(m)
    # (a) milestone windows inside one §45 table (table order is rule 5's; exception edges are rule 38's; M-P is
    # off the ladder)
    for n, b in sorted(B.items()):
        for p in sorted(b["deps"]):
            if p not in B or B[p]["table"] != b["table"] or n in exc or p in exc or M_P in (ms[n], ms[p]):
                continue
            if ms[p] > ms[n]:
                out.append(V(f"BD-{n:04d}", f"in the M{ms[n]} window depends on BD-{p:04d} in the later M{ms[p]} "
                             f"window (both in §45 table {b['table']})"))
    # (b) dated checkpoints
    failed, n13 = set(), 0
    for r, d, cand, dated in checkpoints(m, ctx):
        n13 += 1
        if not dated:
            failed.add((r["id"], d))
            out.append(V(r["id"], f"line {r['line']}: checkpoint {d}: no filer's acceptance names that date "
                         f"(filers: {beads(cand) or 'none'})"))
        for f in dated:
            sus = suspect_in(m, ctx, e, f)
            if sus:
                reported(ctx, 13, r["id"], f"checkpoint {d}, filer BD-{f:04d}: not checked; rule 5, 13 (a) or 38 "
                         f"fails in its closure ({beads(sus[:4])})")
                continue
            late = sorted(a for a in e["clos"](f) - {f} if avail(m, a) > d)
            if late:
                failed.add((r["id"], d))
                out.append(V(r["id"], f"line {r['line']}: checkpoint {d}: filer BD-{f:04d} has ancestor(s) "
                             "available only after the cutoff: "
                             + ", ".join(f"BD-{a:04d} ({avail(m, a)})" for a in late[:6])))
    ctx["rule13"], ctx["rule13_failed"] = n13, failed
    return out


def owner_text(m, g, owner_cell):
    """An ID the owner defines in prose or kill bullets: it is named in a section the owner cell cites."""
    secs = re.findall(r"§(\d+(?:\.\d+)*)", owner_cell)
    pat = re.compile(rf"(?<![A-Z0-9-]){re.escape(g)}(?![0-9A-Z-])")
    return any(pat.search(l) for l, k in zip(m["text_lines"], m["keys"])
               if not (k == REGISTER or k.startswith(REGISTER + ".")) and any(k == s or k.startswith(s + ".")
                                                                              for s in secs))


def rule14(m, ctx):
    out, e, keys = [], ev(m, ctx), m["keys"]
    rows, seen, notes = register(m, ctx), Counter(), 0
    for r in rows:
        g = r["id"]
        if EVAL_NOTE.search(r["idcell"]):
            notes += 1
        else:
            seen[g] += 1
        if g not in e["owner_gate"] and "register-owned" not in r["raw"].lower() \
                and not ("owner text" in r["ptr"] and owner_text(m, g, r["owner"])):
            out.append(V(g, f"line {r['line']}: no owner row, no owner text in {r['owner']} and no Register-owned "
                         "mark"))
        filed = e["filers"].get(g, set())
        if r["filers"] != filed:
            out.append(V(g, f"line {r['line']}: filing-bead cell [{beads(r['filers'])}] differs from the gate beads "
                         f"that file it [{beads(filed)}]"))
    idcells, was = [r["idcell"] for r in rows], []
    for g, (line, _) in sorted(e["owner_gate"].items()):
        if part_of(keys[line - 1]) == "D10a":
            continue  # defined in D10a itself: the register is its owner
        if seen[g] == 0 and any(re.search(rf"\(was [^)]*(?<![A-Z0-9-]){re.escape(g)}(?![0-9A-Z-])", c)
                                for c in idcells):
            was.append(g)  # an owner crosswalk row for a retired name, indexed through its successor's note
        elif seen[g] != 1:
            out.append(V(g, f"owner row line {line} has {seen[g]} §40.3 index rows, not 1"))
    reg_open, owner_open, n42 = {}, {}, 0
    for i, (l, k) in enumerate(zip(m["text_lines"], keys)):
        mm = OPEN_ROW.match(l)
        if not mm:
            continue
        p = part_of(k)
        if p == "D10a" and k == "42.2":
            n42 += 1
            reg_open.setdefault(mm.group(1), (i + 1, cells(l)))
        elif p not in ("D10a", "D10b", "D11") and not any(k == h or k.startswith(h + ".") for h in NOT_DEFINING):
            owner_open.setdefault(mm.group(1), i + 1)
    for o, (line, c) in sorted(reg_open.items()):
        if o not in owner_open and "register-owned" not in " ".join(c).lower() \
                and not owner_text(m, o, c[1] if len(c) > 1 else ""):
            out.append(V(o, f"line {line}: §42.2 row names an ID with no owner row, owner text or Register-owned "
                         "mark"))
    for o, line in sorted(owner_open.items()):
        if o not in reg_open:
            out.append(V(o, f"owner row line {line} has no §42.2 index row"))
    ctx["rule14"] = {"register_rows": len(rows), "register_ids": sum(seen.values()), "evaluation_notes": notes,
                     "open_rows": n42, "indexed_by_was": was}
    return out


def exit_bullet(lines, keys, sec, last=False):
    """The lines of a §43.n "- **Exit gates.**" bullet, up to the next bullet; §43.10's M6 list is its last."""
    idx = [i for i, k in enumerate(keys) if k == sec]
    starts = [i for i in idx if lines[i].startswith("- **Exit gates.**")]
    if not starts:
        raise ParseError(f"§{sec} has no '- **Exit gates.**' bullet")
    a = starts[-1] if last else starts[0]
    b = next((i for i in range(a + 1, idx[-1] + 1) if lines[i].startswith("- **")), idx[-1] + 1)
    return lines[a:b]


def exit_list(m, sec):
    return {g for l in exit_bullet(m["text_lines"], m["keys"], sec, last=sec == "43.10")
            if not any(x in l for x in EXIT_SKIP) for g in expand_gates(l) if g.startswith("GATE-")}


def exit_review_of(m):
    """Milestone -> its exit-review gate bead (rule 4's exit beads)."""
    return {int(re.match(r"^gate: M(\d)", m["bead"][n]["title"]).group(1)): n for n in exit_beads(m)}


def schedule_suspects(m, ctx):
    """Consumers whose schedule rules 5, 38 or 13 (a) fail (an earlier §45 table than a producer, a table outside the
    WP's span, an edge across a milestone exception or into a later window), plus beads outside their WP's span. The
    timing checks of rules 13 (b), 23 and 27 assume a consistent schedule: a filer whose closure holds one of these is
    reported as not checked rather than failed a second time."""
    if "suspects" in ctx:
        return ctx["suspects"]
    B, exc, out = m["bead"], exc_beads(m), set()
    ms = {n: bead_milestone(m, n) for n in B}
    for n, b in B.items():
        w = m["wp"].get(b["wp"])
        if w is not None and not ((b["table"] == 3 and (not w["span"] or max(w["span"]) >= 3))
                                  or (b["table"] in (0, 1, 2) and b["table"] in w["span"])):
            out.add(n)  # rule 5: outside the WP's milestone span
        for p in b["deps"] & set(B):
            if B[p]["table"] > b["table"]:
                out.add(n)  # rule 5: table order
            elif {n, p} & exc:
                if ms[p] > ms[n]:
                    out.add(n)  # rule 38
            elif B[p]["table"] == b["table"] and M_P not in (ms[n], ms[p]) and ms[p] > ms[n]:
                out.add(n)  # rule 13 (a)
    ctx["suspects"] = out
    return out


def suspect_in(m, ctx, e, f):
    return sorted(e["clos"](f) & schedule_suspects(m, ctx))


def rule20(m, ctx):
    out, e, B = [], ev(m, ctx), m["bead"]
    eb = exit_review_of(m).get(1)
    if eb is None:
        return [V("§43.6", "no M1 exit review bead")]
    listed, filed = exit_list(m, "43.6"), defaultdict(set)
    for b in e["clos"](eb):
        if B[b]["type"] == "gate" and (B[b]["table"] == 1 or b == eb):
            for g in expand_gates(B[b]["title"]):
                if g.startswith("GATE-"):
                    filed[g].add(b)
    for g in sorted(set(filed) - listed):
        out.append(V(g, f"filed by {beads(filed[g])} in BD-{eb:04d}'s closure but not listed in §43.6"))
    for g in sorted(listed - set(filed)):
        out.append(V(g, f"listed in §43.6 but no M1 gate bead in BD-{eb:04d}'s closure files it"))
    ctx["rule20"] = {"listed": len(listed), "filed": len(filed)}
    return out


def has_criterion(m, n, acc):
    """(criterion found, a report-only clause was set aside) for a bead's acceptance (r4 R20)."""
    parts = re.split(r"(?<=[.;:])\s+", history_free(acc))
    kept = [s for s in parts if not VACUOUS.search(s)]
    rest = " ".join(kept)
    if CRIT.search(rest):
        return True, len(kept) < len(parts)
    return bool(EXIT_TITLE.search(m["bead"][n]["title"]) and re.search(r"§43\.\d+", rest)), len(kept) < len(parts)


def rule22(m, ctx):
    out, failed, terse = [], set(), 0
    for n, b in sorted(m["bead"].items()):
        ok, vac = has_criterion(m, n, b["acc"])
        if ok:
            continue
        msg = f"({b['type']}) no checkable criterion: {b['acc'][:90]}"
        if b["type"] in ("gate", "test") or vac:
            failed.add(n)
            out.append(V(f"BD-{n:04d}", msg))
        else:
            terse += 1
            reported(ctx, 22, f"BD-{n:04d}", f"terse {b['type']} row: {msg}")
    ctx["rule22"], ctx["rule22_failed"] = {"beads": len(m["bead"]), "terse": terse}, failed
    return out


def rule23(m, ctx):
    out, B, e = [], m["bead"], ev(m, ctx)
    n23, base = 0, ctx.get("rule13_failed", set())
    for r, d, _, dated in checkpoints(m, ctx):
        decision = r["id"].startswith("KILL-") or "disposition" in r["when"].lower()
        w0 = window_start(m, d)
        for f in dated:
            n23 += 1
            if (r["id"], d) in base:
                reported(ctx, 23, r["id"], f"checkpoint {d}, filer BD-{f:04d}: failed under rule 13")
                continue
            sus = suspect_in(m, ctx, e, f)
            if sus:
                reported(ctx, 23, r["id"], f"checkpoint {d}, filer BD-{f:04d}: not checked; rule 5, 13 (a) or 38 "
                         f"fails in its closure ({beads(sus[:4])})")
                continue
            bad = []
            # direct predecessors first, so the message names the edge to cut
            for a in sorted(e["clos"](f) - {f}, key=lambda x: (x not in B[f]["deps"], x)):
                ca = dated_cutoff(B[a]["acc"])
                if ca and ca > d:
                    bad.append(f"BD-{a:04d} (dated {ca})")
                elif not ca and latest_end(m, a) >= w0:
                    bad.append(f"BD-{a:04d} (undated, ends {latest_end(m, a)})")
            if bad and decision:
                out.append(V(r["id"], f"line {r['line']}: checkpoint {d}: dated filer BD-{f:04d} waits on "
                             f"{', '.join(bad[:6])}, which can finish inside or after the cutoff window (from {w0})"))
            elif bad:
                reported(ctx, 23, r["id"], f"checkpoint {d}: pass/fail filer BD-{f:04d} needs its producers "
                         f"{', '.join(bad[:4])} (a capture or crosswalk gate, not a decision)")
    ctx["rule23"] = n23
    return out


def rule26(m, ctx):
    out, B, e = [], m["bead"], ev(m, ctx)
    ebs, sets = exit_review_of(m), {}
    for sec, k in EXIT_SECS:
        eb = ebs.get(k)
        if eb is None:
            out.append(V(f"§{sec}", f"no M{k} exit review bead"))
            continue
        listed = exit_list(m, sec)
        cited = {int(x) for x in re.findall(r"BD-(\d{4})", B[eb]["acc"])} & set(B)
        filed = {g for b in e["clos"](eb) | cited if B[b]["type"] == "gate" for g in expand_gates(B[b]["title"])}
        sets[f"M{k}"] = [len(listed & filed), len(listed)]
        if k == 1:
            continue  # §43.6 is rule 20's
        for g in sorted(listed - filed):
            out.append(V(g, f"M{k} exit (§{sec}) lists it, but no gate bead in BD-{eb:04d}'s closure (or cited by "
                         "it) files it"))
    for r in register(m, ctx):
        w = r["when"]
        if not r["id"].startswith("GATE-") or r["filers"] or "alias" in w.lower() or w.strip() in ("—", ""):
            continue
        if not STANDING.search(w) and re.search(r"\bM\d\b|week|\d{4}-\d{2}-\d{2}|month", w, re.I):
            out.append(V(r["id"], f"line {r['line']}: due '{w[:60]}' but its §40.3 filing-bead cell is empty"))
    ctx["rule26"] = sets
    return out


def rule27(m, ctx):
    out, B, e, n27 = [], m["bead"], ev(m, ctx), 0
    base = {g for g, _ in ctx.get("rule13_failed", set())}
    mile = {n: bead_milestone(m, n) for n in B}
    for r in register(m, ctx):
        g, fl = r["id"], {f for f in r["filers"] if f in B}
        w = re.sub(r"\([^()]*\b(?:was|r4|r3|round|filed|input|Roadbed|D\d|alias)\b[^()]*\)", "", r["when"])
        w = w.replace("*", "")
        if not fl or not re.search(r"\bM\d\b", w):
            continue
        n27 += 1
        if g in base:
            reported(ctx, 27, g, f"line {r['line']}: a dated checkpoint failed under rule 13")
            continue
        sus = sorted({x for f in fl for x in suspect_in(m, ctx, e, f)})
        if sus:
            reported(ctx, 27, g, f"line {r['line']}: not checked; rule 5, 13 (a) or 38 fails in a filer's closure "
                     f"({beads(sus[:4])})")
            continue
        mf, tag = {f: mile[f] for f in fl}, f"line {r['line']}: When '{r['when'][:50]}'"
        w = re.sub(r"\bM(\d)\s*\+\s*\d+\s*months?", lambda x: f"M{int(x.group(1)) + 1}", w)
        before = [int(k) for k in re.findall(r"(?<!not )\bBefore M(\d)\b(?! exit)(?=\s*(?:$|[(,;.]))", w, re.I)]
        lower = [int(k) for k in re.findall(r"(?:Post-|after |not before )M(\d)\b", w, re.I)]
        plain = [int(k) for k in re.findall(r"\bM(\d)\b", w)]
        for k in before + lower:
            if k in plain:
                plain.remove(k)
        rng = [int(b) for _, b in re.findall(r"M(\d)\s*[–-]\s*M(\d)", w)]
        fls = ", ".join(f"BD-{f:04d} M{x}" for f, x in sorted(mf.items()))
        if plain and min(mf.values()) > max(plain + rng):
            out.append(V(g, f"{tag}: every filer is later ({fls})"))
        for k in before:
            if not any(x < k for x in mf.values()):
                out.append(V(g, f"{tag} says before M{k}, but its filers are {fls}"))
        for k in lower:
            early = sorted(f for f, x in mf.items() if x < k)
            if early:
                out.append(V(g, f"{tag} is not before M{k}, but BD-{early[0]:04d} is M{mf[early[0]]}"))
        segs = [s.strip() for s in re.split(r"\s/\s|;", w)]
        parts = [int(re.match(r"M(\d)", s).group(1)) for s in segs if re.match(r"M(\d)\b", s)]
        if len(set(parts)) > 1:
            for k in sorted(set(parts)):
                if not any(x == k for x in mf.values()):
                    out.append(V(g, f"{tag} has an M{k} part, but no filer is an M{k} bead ({fls})"))
        deadlines = sorted(set(parts)) if len(set(parts)) > 1 else sorted(set(plain + rng))
        condition_part = any(s and not re.match(r"M\d", s) for s in segs)
        for f, x in sorted(mf.items()):
            if deadlines and x > max(deadlines) and condition_part:
                continue  # this filer files a condition-timed part ("before the first campaign")
            dl = next((k for k in deadlines if k >= x), max(deadlines) if deadlines else M_P)
            # M-P beads open on an owner decision; a branch filer may wait on them by design
            late = sorted(a for a in e["clos"](f) - {f} if M_P > mile[a] > dl)
            if late:
                out.append(V(g, f"filer BD-{f:04d} (part M{dl}) has ancestor(s) in a later milestone: "
                             + ", ".join(f"BD-{a:04d} M{mile[a]}" for a in late[:5])))
    ctx["rule27"] = n27
    return out


def rule28(m, ctx):
    out, gates, base = [], 0, ctx.get("rule22_failed", set())
    for n, b in sorted(m["bead"].items()):
        if b["type"] != "gate":
            continue
        gates += 1
        if DEC.search(history_free(b["acc"])):
            continue
        if n in base:
            reported(ctx, 28, f"BD-{n:04d}", "no decision clause; failed under rule 22")
            continue
        out.append(V(f"BD-{n:04d}", f"({b['title'][:50]}) no pass/fail, fired, met/unmet, owner-row, Proves or "
                     f"numeric-bound clause: {b['acc'][:80]}"))
    ctx["rule28"] = gates
    return out


# ---------------------------------------------------------------- rule 21 and the tracker (BD-0003.10)
#
# §45.1: the §45 rows are one seed graph, one `br` issue per row under the stable external reference frr:BD-nnnn.
# Rule 21 compares a tracker export with that graph under the identity map. The RULES run round-trips the export a
# faithful import would produce (r4 R24's in-memory check); --br-import and --round-trip use a real `br` database.

PLAN_REF = re.compile(r"frr:BD-(\d{4})")
CHILD_REF = re.compile(r"frr:BD-(\d{4})\.(\d+)")
SEED_FIELDS = ("title", "issue_type", "priority", "acceptance_criteria")
SEED_MARKER = "seed-workspace.json"
BR_ACTOR = "plan-check-seed"
EXIT_KILLED = 137
BR_TITLE_MAX = 500  # FACT (br 0.7.6, probed by BD-0003.10): "title: exceeds 500 characters", counted in characters


def plan_ref(n):
    return f"frr:BD-{n:04d}"


def edge(consumer, producer):
    """A blocking edge, direction kept: the consumer waits on the producer."""
    return (consumer, producer)


def short(x, k=60):
    s = str(x)
    return s if len(s) <= k else s[:k] + "…"


def seed_title(title):
    return title if len(title) <= BR_TITLE_MAX else title[:BR_TITLE_MAX - 1] + "…"


def seed_graph(m):
    """§45.1's seed: one record per §45 row. Detailed docs import as `docs`, other full-detail rows (§45.3, §45.4) as
    `task` and outline rows (§45.5, §45.6) as `epic`; the plan kind, WP and detail level are labels; P0–P3 map to 0–3.
    Each producer stays its consumer's blocker, except across an advisory WP edge (§44.4). A title longer than `br`
    accepts is cut to its limit (ending "…") and the description carries it whole."""
    adv, B, recs = advisory_edges(m), m["bead"], []
    for n, b in sorted(B.items()):
        full = b["table"] in (0, 1)
        wp = f"WP-{b['wp']:02d}" if b["wp"] is not None else None
        labels = [f"kind:{b['type']}", "seed:full" if full else "seed:outline"] + ([f"wp:{wp}"] if wp else [])
        cut = seed_title(b["title"]) != b["title"]
        recs.append({"ref": plan_ref(n), "title": seed_title(b["title"]),
                     "description": f"Seed row {plan_ref(n)} (§45; expand before work, §45.1)."
                                    + (f" Full §45 title: {b['title']}" if cut else ""),
                     "issue_type": ("docs" if b["type"] == "doc" else "task") if full else "epic",
                     "priority": int(b["pri"][1]) if re.fullmatch(r"P[0-3]", b["pri"]) else None,
                     "acceptance_criteria": b["acc"], "labels": sorted(labels), "wp": wp,
                     "blockers": sorted(plan_ref(p) for p in b["deps"]
                                        if p in B and (B[p]["wp"], b["wp"]) not in adv)})
    return {"records": recs, "advisory": sorted([f"WP-{p:02d}", f"WP-{w:02d}"] for p, w in adv)}


def unsorted_nodes(g):
    """Nodes left after a topological sort of {node: blockers}: empty iff the graph is acyclic."""
    indeg = {n: len(ps & set(g)) for n, ps in g.items()}
    succ = defaultdict(set)
    for n, ps in g.items():
        for p in ps & set(g):
            succ[p].add(n)
    todo = [n for n, d in indeg.items() if d == 0]
    while todo:
        n = todo.pop()
        for s in succ[n]:
            indeg[s] -= 1
            if indeg[s] == 0:
                todo.append(s)
    return sorted(n for n, d in indeg.items() if d > 0)


def validate_seed(seed):
    """§45.1: the whole seed graph is validated before any issue is added. Returns the problems found."""
    recs = seed["records"]
    known, probs = {r["ref"] for r in recs}, []
    for ref, k in sorted(Counter(r["ref"] for r in recs).items()):
        if k > 1:
            probs.append(f"{ref}: {k} seed records")
    for r in recs:
        if r["priority"] not in (0, 1, 2, 3):
            probs.append(f"{r['ref']}: priority {r['priority']!r} is not 0-3")
        if r["issue_type"] not in ("task", "docs", "epic"):
            probs.append(f"{r['ref']}: type {r['issue_type']!r} is not task, docs or epic")
        if not r["title"] or not r["acceptance_criteria"] or len(r["title"]) > BR_TITLE_MAX:
            probs.append(f"{r['ref']}: empty title or acceptance, or a title over {BR_TITLE_MAX} characters")
        probs += [f"{r['ref']}: blocker {p} has no seed record" for p in r["blockers"] if p not in known]
    left = unsorted_nodes({r["ref"]: set(r["blockers"]) for r in recs})
    if left:
        probs.append(f"blocking cycle through {', '.join(left[:6])}")
    return probs


def read_export(path):
    """A `br` JSONL export (`br sync --flush-only`): one issue per line."""
    out = []
    with open(path, encoding="utf-8") as f:
        for i, line in enumerate(f, 1):
            if line.strip():
                try:
                    out.append(json.loads(line))
                except json.JSONDecodeError as e:
                    raise ParseError(f"{path}:{i}: {e}") from e
    return out


def deps_of(t, kind):
    return [d["depends_on_id"] for d in t.get("dependencies") or [] if d.get("type") == kind]


def round_trip(seed, export):
    """Rule 21 over a tracker export: (violations, stats).

    The identity map is one-to-one (each external reference on one issue, each seed record present). The seed-owned
    fields reproduce the seed. The blocking edges between plan references equal the seed's, direction kept, and none
    realizes an advisory WP edge. An expanded outline's children (frr:BD-nnnn.k) hang off their original by a
    parent-child link, the original keeps its own edges, and the expanded blocking graph is acyclic and adds no
    plan-level dependency the seed does not already imply. §44.4's graph rules, which hold of the seed, therefore
    still hold once each child is folded into its original."""
    S = {r["ref"]: r for r in seed["records"]}
    adv = {tuple(x) for x in seed["advisory"]}
    issue = {t["id"]: t for t in export}
    ids = defaultdict(list)
    for t in export:
        if t.get("external_ref"):
            ids[t["external_ref"]].append(t["id"])
    ref_of = {x: ref for ref, xs in ids.items() for x in xs}
    out = []
    for ref, xs in sorted(ids.items()):
        if len(xs) > 1:
            out.append(V(ref, f"{len(xs)} tracker issues claim one external reference: {', '.join(sorted(xs))}"))
    for ref in sorted(set(S) - set(ids)):
        out.append(V(ref, "no tracker issue carries this seed record's external reference"))
    for ref in sorted(x for x in ids if PLAN_REF.fullmatch(x) and x not in S):
        out.append(V(ref, "tracker issue for a plan bead the seed does not hold"))
    for ref, r in sorted(S.items()):
        for x in ids.get(ref, []):
            t = issue[x]
            for k in SEED_FIELDS:
                if t.get(k) != r[k]:
                    out.append(V(ref, f"{k} differs from the seed: tracker {short(t.get(k))!r}, seed {short(r[k])!r}"))
            miss = sorted(set(r["labels"]) - set(t.get("labels") or []))
            if miss:
                out.append(V(ref, f"seed labels {miss} missing"))
    # blocking edges, translated through the identity map
    E = {edge(r["ref"], p) for r in S.values() for p in r["blockers"]}
    exp, child_edges, unmapped = set(), set(), 0
    for t in export:
        for d in deps_of(t, "blocks"):
            c, p = ref_of.get(t["id"]), ref_of.get(d)
            if c in S and p in S:
                exp.add(edge(c, p))
            elif c and p and {c, p} <= set(S) | {x for x in ids if CHILD_REF.fullmatch(x)}:
                child_edges.add((c, p))
            else:
                unmapped += 1
    realized = 0
    for c, p in sorted(E - exp):
        if edge(p, c) not in exp:
            out.append(V(c, f"seed blocker {p} is missing from the export"))
    for c, p in sorted(exp - E):
        if (S[p]["wp"], S[c]["wp"]) in adv:
            realized += 1
            out.append(V(f"{S[p]['wp']} → {S[c]['wp']}",
                         f"advisory edge exported as a blocker: {c} blocked by {p}"))
        elif edge(p, c) in E:
            out.append(V(c, f"reversed blocker: the export has {c} blocked by {p}; the seed has {p} blocked by {c}"))
        else:
            out.append(V(c, f"exported blocker {p} is not a seed edge"))
    # expanded outlines
    kids = defaultdict(list)
    for ref in ids:
        mm = CHILD_REF.fullmatch(ref)
        if mm:
            kids[plan_ref(int(mm.group(1)))].append(ref)
    orig = {ch: o for o, cs in kids.items() for ch in cs}
    for o, cs in sorted(kids.items()):
        for ch in sorted(cs):
            if o not in S:
                out.append(V(ch, f"child of {o}, which the seed does not hold"))
                continue
            parents = {ref_of.get(p) for x in ids[ch] for p in deps_of(issue[x], "parent-child")}
            if o not in parents:
                out.append(V(ch, f"no parent-child link to its original {o}"))
    G = defaultdict(set)  # the seed graph: what the plan already implies
    for c, p in E:
        G[c].add(p)
    memo = {}

    def closure(r):
        if r not in memo:
            memo[r] = set()
            for p in G.get(r, ()):
                memo[r] |= {p} | closure(p)
        return memo[r]

    for c, p in sorted(child_edges):
        fc, fp = orig.get(c, c), orig.get(p, p)
        if fc != fp and fc in S and fp in S and fp not in closure(fc):
            out.append(V(c, f"blocker {p} adds a plan-level dependency the seed does not imply ({fc} on {fp})"))
    # A cycle among plan references alone needs a non-seed edge, already failed above (the seed is acyclic); only a
    # cycle the expansion closes is a defect of its own.
    plan, full = defaultdict(set), defaultdict(set)
    for g, edges in ((plan, exp), (full, exp | child_edges)):
        for c, p in edges:
            g[c].add(p)
            g.setdefault(p, set())
    left = unsorted_nodes(dict(full))
    if left and not unsorted_nodes(dict(plan)):
        out.append(V("expanded graph", f"blocking cycle through {', '.join(left[:6])}"))
    stats = {"seed_records": len(S), "references": sum(1 for r in S if len(ids.get(r, [])) == 1),
             "seed_edges": len(E), "edges": len(E & exp), "advisory_realized": realized,
             "children": sum(len(v) for v in kids.values()), "child_edges": len(child_edges),
             "unmapped_edges": unmapped}
    return out, stats


def simulated_export(seed):
    """The export a faithful import produces: one issue per record under a synthetic tracker ID, the seed fields
    verbatim, one blocks dependency per blocker."""
    tid = {r["ref"]: f"mem-{i + 1}" for i, r in enumerate(seed["records"])}
    return [{"id": tid[r["ref"]], "external_ref": r["ref"], "status": "open", "labels": list(r["labels"]),
             **{k: r[k] for k in SEED_FIELDS},
             "dependencies": [{"issue_id": tid[r["ref"]], "depends_on_id": tid[p], "type": "blocks"}
                              for p in r["blockers"] if p in tid]}
            for r in seed["records"]]


def rule21(m, ctx):
    seed = seed_graph(m)
    probs = validate_seed(seed)
    if probs:
        # an unknown producer, a cycle or a bad priority is rule 1's or rule 2's; report, don't fail twice
        reported(ctx, 21, "seed graph", "not round-tripped: " + "; ".join(probs[:3]))
        return []
    export = simulated_export(seed)
    if m.get("tracker_plant"):
        m["tracker_plant"](export)
    out, stats = round_trip(seed, export)
    ctx["rule21"] = {**stats, "advisory_excluded": [f"{p} -> {w}" for p, w in seed["advisory"]],
                     "titles_shortened": [r["ref"] for r in seed["records"] if r["title"].endswith("…")
                                          and "Full §45 title: " in r["description"]]}
    return out


# ---- the `br` import (--br-import): resumable, into a scratch workspace this tool initialised


def br_call(ws, *args):
    env = {k: v for k, v in os.environ.items() if not k.startswith("BEADS")}
    try:
        return subprocess.run(["br", *args, "--actor", BR_ACTOR, "--no-auto-flush", "--no-auto-import",
                               "--lock-timeout", "30000"], cwd=ws, env=env, capture_output=True, text=True)
    except OSError as e:
        raise ParseError(f"cannot run br: {e}") from e


def br_ok(p, what):
    if p.returncode != 0:
        err = " ".join(x for x in p.stderr.splitlines() if " WARN " not in x)
        raise ParseError(f"br {what} failed (exit {p.returncode}): {short(err, 300)}")
    return p.stdout.strip()


def br_export(ws):
    br_ok(br_call(ws, "sync", "--flush-only"), "sync --flush-only")
    path = os.path.join(ws, ".beads", "issues.jsonl")
    return read_export(path) if os.path.exists(path) else []


def br_workspace(ws, project_tracker):
    """Open (or initialise) the scratch tracker at `ws`. Refuses the project tracker and any tracker this tool did not
    initialise (no marker file), and checks that `br` resolves `ws/.beads` before anything is written."""
    ws = os.path.realpath(ws)
    if not os.path.isdir(ws):
        raise ParseError(f"--br-import: {ws} is not a directory")
    beads = os.path.join(ws, ".beads")
    if os.path.realpath(beads) == os.path.realpath(project_tracker):
        raise ParseError(f"--br-import: {ws} holds the project tracker; seed imports run in scratch workspaces only")
    marker = os.path.join(ws, SEED_MARKER)
    if os.path.exists(beads) and not os.path.exists(marker):
        raise ParseError(f"--br-import: {beads} is a tracker this tool did not initialise; refusing to write to it")
    if not os.path.exists(beads):
        br_ok(br_call(ws, "init", "--prefix", "sd"), "init")
        with open(marker, "w", encoding="utf-8") as f:
            f.write(json.dumps({"created_by": "plan-check --br-import", "prefix": "sd"}) + "\n")
    where = br_ok(br_call(ws, "where"), "where").splitlines()
    if not where or os.path.realpath(where[0].strip()) != os.path.realpath(beads):
        raise ParseError(f"--br-import: br resolves {where[:1]}, not {beads}; refusing")
    return ws


def br_import(ws, seed, project_tracker, interrupt=None):
    """§45.1's resumable seed import. Validate the whole seed, resolve or create each issue by external reference,
    then attach the missing blocking edges by tracker ID. Existing issues are never rewritten: a seed-owned field or
    an extra edge that differs gets a review disposition, so operator edits survive a retry. `interrupt` ("create:N"
    or "edges") hard-exits (137, no cleanup) after N creations or before the first edge, as a kill there would."""
    probs = validate_seed(seed)
    if probs:
        raise ParseError("seed graph invalid; nothing imported: " + "; ".join(probs[:5]))
    ws = br_workspace(ws, project_tracker)
    stop = int(interrupt.split(":")[1]) if interrupt and interrupt.startswith("create:") else None
    state = br_export(ws)
    issue = {t["id"]: t for t in state}
    have = defaultdict(list)
    for t in state:
        if t.get("external_ref"):
            have[t["external_ref"]].append(t["id"])
    tid, review, created, resumed = {}, [], 0, 0
    for r in seed["records"]:
        xs = have.get(r["ref"], [])
        if len(xs) > 1:
            raise ParseError(f"{r['ref']} is carried by {sorted(xs)}; resolve the duplicate before importing")
        if xs:
            tid[r["ref"]], resumed = xs[0], resumed + 1
            t = issue[xs[0]]
            for k in SEED_FIELDS:
                if t.get(k) != r[k]:
                    review.append({"ref": r["ref"], "field": k, "seed": r[k], "tracker": t.get(k),
                                   "disposition": "review: tracker value kept"})
            miss = sorted(set(r["labels"]) - set(t.get("labels") or []))
            if miss:
                review.append({"ref": r["ref"], "field": "labels", "seed": miss, "tracker": t.get("labels"),
                               "disposition": "review: tracker value kept"})
            continue
        if stop is not None and created == stop:
            os._exit(EXIT_KILLED)
        tid[r["ref"]] = br_ok(br_call(
            ws, "create", f"--title={r['title']}", "--type", r["issue_type"], "--priority", str(r["priority"]),
            f"--external-ref={r['ref']}", f"--acceptance-criteria={r['acceptance_criteria']}",
            "--labels", ",".join(r["labels"]), f"--description={r['description']}",
            "--silent"), f"create {r['ref']}")
        created += 1
    if interrupt == "edges":
        os._exit(EXIT_KILLED)
    present = {(t["id"], p) for t in state for p in deps_of(t, "blocks")}
    added = kept = 0
    for r in seed["records"]:
        for p in r["blockers"]:
            e = (tid[r["ref"]], tid[p])
            if e in present:
                kept += 1
                continue
            br_ok(br_call(ws, "dep", "add", *e), f"dep add {r['ref']} {p}")
            added += 1
    want = {(tid[r["ref"]], tid[p]) for r in seed["records"] for p in r["blockers"]}
    ref_of = {v: k for k, v in tid.items()}
    for c, p in sorted(present - want):
        if c in ref_of and p in ref_of:
            review.append({"ref": ref_of[c], "field": "blocker", "seed": None, "tracker": ref_of[p],
                           "disposition": "review: tracker edge kept"})
    br_export(ws)
    version = br_ok(subprocess.run(["br", "--version"], capture_output=True, text=True), "--version")
    receipt = {"br": version, "records": len(seed["records"]), "created": created, "resumed": resumed,
               "edges_added": added, "edges_present": kept, "review": review, "map": tid,
               "export": os.path.join(ws, ".beads", "issues.jsonl")}
    with open(os.path.join(ws, "seed-receipt.json"), "w", encoding="utf-8") as f:
        f.write(json.dumps(receipt, indent=2, sort_keys=True, ensure_ascii=False) + "\n")
    return receipt


# ---- §45.1 close rules (--close-rules): over a tracker export


EVIDENCE_PATH = re.compile(r"(?<![\w/.-])((?:docs/delivery|docs/adr)/[\w./-]*[\w/-]|(?:[\w.-]+/)*tests/[\w.-]+\.rs)"
                           r"(?:::(\w+))?")
TICKED_NAME = re.compile(r"`([a-z_][a-z0-9_]*)`")


def test_fns(repo):
    """Test-function names in the repository's Rust test files (`#[test]` items under a tests/ directory)."""
    names = set()
    for top, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if not d.startswith(".") and d not in ("target", "vendor", "archive")]
        if os.path.basename(top) == "tests":
            for f in files:
                if f.endswith(".rs"):
                    with open(os.path.join(top, f), encoding="utf-8", errors="replace") as fh:
                        names |= set(re.findall(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)", fh.read()))
    return names


def cited_evidence(reason, repo, fns):
    """(resolved, unresolved): the test files or test names, gate records and receipts under docs/delivery/, and ADRs
    under docs/adr/ that a close reason cites. A path must exist in the repository; `file.rs::name` must name a
    function in that file; a backticked bare name counts only when it is a test function."""
    ok, bad = [], []
    for mm in EVIDENCE_PATH.finditer(reason):
        path, fn = mm.group(1), mm.group(2)
        full = os.path.join(repo, path)
        if not os.path.isfile(full):
            bad.append(path)
        elif fn and not re.search(rf"\bfn {re.escape(fn)}\b", open(full, encoding="utf-8", errors="replace").read()):
            bad.append(f"{path}::{fn}")
        else:
            ok.append(f"{path}::{fn}" if fn else path)
    ok += [f"test {n}" for n in TICKED_NAME.findall(reason) if n in fns]
    return ok, bad


def close_rules(export, repo):
    """§45.1 (mining §39): a bead closes only with cited evidence (a test, a gate record in docs/delivery/ or an ADR);
    a close reason shared across beads is not evidence; a bead is never closed over an open blocker."""
    status = {t["id"]: t.get("status") for t in export}
    closed = sorted((t for t in export if t.get("status") == "closed"), key=lambda t: t["id"])
    norm = {t["id"]: " ".join((t.get("close_reason") or "").split()) for t in closed}
    same = defaultdict(list)
    for t in closed:
        same[norm[t["id"]]].append(t["id"])
    fns, out = test_fns(repo), []
    for t in closed:
        x, why = t["id"], norm[t["id"]]
        ok, bad = cited_evidence(why, repo, fns)
        for b in bad:
            out.append(V(x, f"close reason cites {b}, which does not exist"))
        if not ok and not bad:
            out.append(V(x, f"close reason cites no test, gate record or ADR: {short(why)!r}"))
        others = [y for y in same[why] if y != x]
        if others:
            out.append(V(x, f"close reason shared with {', '.join(others)}: {short(why)!r}"))
        for p in deps_of(t, "blocks"):
            if status.get(p) != "closed":
                out.append(V(x, f"closed while its blocker {p} is {status.get(p) or 'absent from the export'}"))
    return out, {"issues": len(export), "closed": len(closed)}


# ---------------------------------------------------------------- r7 rules (34, 35, 36, 37; BD-0333.1, BD-0333.3)

RULE34_CRATES_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "rule34_crates.toml")
RETIRED_PHRASES_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "retired_phrases.toml")
SHARED_VOCAB_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "shared_vocabulary.toml")
DEFAULT_CONTRACTS_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "contracts")
RULE34_ROOTS = (331, 332, 328, 329, 330, 82)
RULE34_FORBIDDEN_BEADS = frozenset({36, 305})
RULE34_FORBIDDEN_WPS = frozenset({7})
_RULE34_CRATE_CACHE = {}

# Was-quotation detector (HYPOTHESIS): only double-quoted spans directly introduced by `was`/`Was`
# (optionally chained by `,`, `/`, or `and` within the same revision note) are exempt. Arbitrary
# quotations without a direct `was` lead-in are never exempt.
WAS_QUOTED = re.compile(
    r'\b[Ww]as\b\s*:?\s*(?:"[^"]*"|“[^”]*”)(?:\s*(?:,|/|and)\s*(?:"[^"]*"|“[^”]*”))*'
)
DIAGNOSTIC_QUALIFIER = re.compile(
    r"\bdiagnostic\b|\bnever\b[^.;|]*\btrigger\b|\bnot\b[^.;|]*\btrigger\b", re.I
)
MUTANT_STOPWORDS = frozenset({"as", "at", "by", "for", "from", "in", "of", "on", "or", "the", "to", "with"})


def load_rule34_crates(path=RULE34_CRATES_FILE):
    """Load and validate rule 34's crate-level specification (OR2-01, OR3-05)."""
    try:
        with open(path, "rb") as f:
            raw = f.read()
        data = tomllib.loads(raw.decode("utf-8"))
    except (OSError, UnicodeDecodeError, ValueError) as e:
        raise ParseError(f"rule34 crates {path}: {e}") from None
    if not isinstance(data, dict):
        raise ParseError(f"rule34 crates {path}: expected TOML table")
    schema_home = data.get("schema_home")
    forbidden = data.get("forbidden")
    entries = data.get("entry")
    if not isinstance(schema_home, str) or not schema_home.strip():
        raise ParseError(f"rule34 crates {path}: missing non-empty schema_home")
    if not isinstance(forbidden, list) or not forbidden or not all(
        isinstance(x, str) and x.strip() for x in forbidden
    ):
        raise ParseError(f"rule34 crates {path}: missing non-empty forbidden list")
    if not isinstance(entries, list) or not entries:
        raise ParseError(f"rule34 crates {path}: missing [[entry]] rows")
    valid_roots = {f"BD-{r:04d}" for r in RULE34_ROOTS}
    norm = []
    for i, e in enumerate(entries):
        if not isinstance(e, dict):
            raise ParseError(f"rule34 crates {path}: entry[{i}] is not a table")
        root = e.get("root")
        pkg = e.get("package")
        feats = e.get("features", [])
        no_def = e.get("no_default_features", False)
        all_f = e.get("all_features", False)
        needs_schema = e.get("needs_schema", False)
        if not isinstance(root, str) or root not in valid_roots:
            raise ParseError(f"rule34 crates {path}: entry[{i}].root {root!r} is not a rule-34 root")
        if not isinstance(pkg, str) or not pkg.strip():
            raise ParseError(f"rule34 crates {path}: entry[{i}].package must be non-empty")
        if not isinstance(feats, list) or not all(isinstance(x, str) and x.strip() for x in feats):
            raise ParseError(f"rule34 crates {path}: entry[{i}].features must be a list of strings")
        if not isinstance(no_def, bool) or not isinstance(all_f, bool) or not isinstance(needs_schema, bool):
            raise ParseError(f"rule34 crates {path}: entry[{i}] boolean flags must be booleans")
        norm.append({"root": root, "package": pkg, "features": list(feats),
                     "no_default_features": no_def, "all_features": all_f, "needs_schema": needs_schema})
    return {"schema_home": schema_home, "forbidden": list(forbidden), "entries": norm,
            "_digest": hashlib.sha256(raw).hexdigest()}


def load_retired_phrases(path=RETIRED_PHRASES_FILE):
    """Load and validate rule 37's retired-phrase list and P-13 fixtures."""
    try:
        with open(path, "rb") as f:
            data = tomllib.loads(f.read().decode("utf-8"))
    except (OSError, UnicodeDecodeError, ValueError) as e:
        raise ParseError(f"retired phrases {path}: {e}") from None
    if not isinstance(data, dict):
        raise ParseError(f"retired phrases {path}: expected TOML table")
    phrases, fixtures = [], []
    for i, p in enumerate(data.get("phrase", [])):
        if not isinstance(p, dict):
            raise ParseError(f"retired phrases {path}: phrase[{i}] is not a table")
        pid, kind, owner = p.get("id"), p.get("kind"), p.get("owner")
        if not all(isinstance(x, str) and x.strip() for x in (pid, kind, owner)):
            raise ParseError(f"retired phrases {path}: phrase[{i}] needs non-empty id, kind and owner")
        if kind == "literal":
            text = p.get("text")
            if not isinstance(text, str) or not text.strip():
                raise ParseError(f"retired phrases {path}: phrase[{i}] literal needs non-empty text")
            phrases.append({"id": pid, "kind": kind, "text": text, "owner": owner})
        elif kind == "flip_rate_trigger":
            pat = p.get("pattern")
            if not isinstance(pat, str) or not pat.strip():
                raise ParseError(f"retired phrases {path}: phrase[{i}] flip_rate_trigger needs pattern")
            try:
                cre = re.compile(pat, re.I)
            except re.error as ex:
                raise ParseError(f"retired phrases {path}: phrase[{i}] bad regex: {ex}") from None
            phrases.append({"id": pid, "kind": kind, "pattern": pat, "re": cre, "owner": owner})
        else:
            raise ParseError(f"retired phrases {path}: phrase[{i}] unknown kind {kind!r}")
    if not phrases:
        raise ParseError(f"retired phrases {path}: no [[phrase]] rows")
    for i, fx in enumerate(data.get("p13_fixture", [])):
        if not isinstance(fx, dict):
            raise ParseError(f"retired phrases {path}: p13_fixture[{i}] is not a table")
        bead, marker, owner = fx.get("bead"), fx.get("marker"), fx.get("owner")
        if not isinstance(bead, int) or isinstance(bead, bool) or bead <= 0:
            raise ParseError(f"retired phrases {path}: p13_fixture[{i}].bead must be a positive integer")
        if not isinstance(marker, str) or not marker.strip() or not isinstance(owner, str) or not owner.strip():
            raise ParseError(f"retired phrases {path}: p13_fixture[{i}] needs non-empty marker and owner")
        fixtures.append({"bead": bead, "marker": marker, "owner": owner})
    return {"phrases": phrases, "p13_fixtures": fixtures}


def _cargo_candidates():
    """Primary cargo binary (`$CARGO` or `cargo` on PATH); if `$HOME` is nonexistent (isolated test env)
    and the first PATH entry is a shim that cannot locate `$HOME/.cargo/bin/cargo`, try later `cargo`
    entries already on `$PATH`."""
    explicit = os.environ.get("CARGO")
    if explicit:
        return [explicit]
    seen, out = set(), ["cargo"]
    for d in os.environ.get("PATH", "").split(os.pathsep):
        if not d:
            continue
        cand = os.path.join(d, "cargo")
        real = os.path.realpath(cand)
        if os.path.isfile(cand) and os.access(cand, os.X_OK) and real not in seen:
            seen.add(real)
            out.append(cand)
    return out


def _run_cargo_metadata(cargo_args, cwd):
    env = {**os.environ, "CARGO_TERM_COLOR": "never"}
    cands = _cargo_candidates()
    last_err = ""
    for idx, cargo in enumerate(cands):
        try:
            p = subprocess.run([cargo, "metadata", "--format-version", "1", *cargo_args],
                               cwd=cwd, capture_output=True, text=True, env=env)
        except OSError as e:
            last_err = f"cannot run {cargo}: {e}"
            continue
        if p.returncode == 0:
            try:
                return True, json.loads(p.stdout), ""
            except ValueError as e:
                return False, None, f"invalid cargo metadata JSON: {e}"
        last_err = p.stderr.strip() or p.stdout.strip()
        # Only try later PATH entries when a shim failed because it could not locate a real cargo under $HOME.
        if "no working real cargo found" not in last_err:
            return False, None, last_err
    return False, None, last_err


def _format_pkg_path(steps):
    out = steps[0][0]
    for name, kind in steps[1:]:
        out += f" -[build]-> {name}" if kind == "build" else f" -> {name}"
    return out


def _selection_desc(entry):
    parts = []
    if entry["no_default_features"]:
        parts.append("no-default-features")
    if entry["all_features"]:
        parts.append("all-features")
    if entry["features"]:
        parts.append("features=" + ",".join(sorted(entry["features"])))
    return ", ".join(parts) if parts else "default"


def _bfs_pkg_closure(root_id, adj, id_to_name):
    """Shortest path from root_id to every package reachable via normal and build dependencies only."""
    paths = {root_id: [(id_to_name[root_id], None)]}
    q = deque([root_id])
    while q:
        cur = q.popleft()
        cur_path = paths[cur]
        for nxt, kind in adj.get(cur, ()):
            if nxt not in paths:
                paths[nxt] = cur_path + [(id_to_name[nxt], kind)]
                q.append(nxt)
    return paths


def _workspace_nodeps_closure(ws_members, pkg_name, entry):
    """Fallback normal+build closure over workspace members from `cargo metadata --no-deps` when an isolated
    environment (no crates.io cache under $HOME) prevents full offline resolution of third-party crates."""
    id_to_name = {p["id"]: p["name"] for p in ws_members.values()}
    name_to_pkg = ws_members
    activated = defaultdict(set)
    root_pkg = name_to_pkg[pkg_name]
    init_feats = set(entry["features"])
    if entry["all_features"]:
        init_feats |= set(root_pkg.get("features", {}).keys())
        for d in root_pkg.get("dependencies", []):
            if d.get("optional"):
                init_feats.add("dep:" + (d.get("rename") or d["name"]))
    elif not entry["no_default_features"] and "default" in root_pkg.get("features", {}):
        init_feats.add("default")
    activated[pkg_name] |= init_feats

    # Fixed-point feature expansion over workspace members (normal and build deps only; dev excluded).
    changed = True
    while changed:
        changed = False
        for pname in sorted(list(activated) + [pkg_name]):
            if pname not in name_to_pkg:
                continue
            p = name_to_pkg[pname]
            fmap = p.get("features", {})
            # Expand intra-package features
            stack = list(activated[pname])
            while stack:
                feat = stack.pop()
                for target in fmap.get(feat, ()):
                    if target.startswith("dep:"):
                        if target not in activated[pname]:
                            activated[pname].add(target)
                            changed = True
                    elif "/" in target:
                        dep_key, sub = target.split("/", 1)
                        weak = dep_key.endswith("?")
                        dep_key = dep_key[:-1] if weak else dep_key
                        if not weak and ("dep:" + dep_key) not in activated[pname]:
                            activated[pname].add("dep:" + dep_key)
                            changed = True
                        for d in p.get("dependencies", []):
                            if d.get("kind") not in (None, "build"):
                                continue
                            alias = d.get("rename") or d["name"]
                            if alias == dep_key and d["name"] in name_to_pkg:
                                if (not d.get("optional")) or (not weak) or (("dep:" + alias) in activated[pname]):
                                    if sub not in activated[d["name"]]:
                                        activated[d["name"]].add(sub)
                                        changed = True
                    else:
                        if target in fmap and target not in activated[pname]:
                            activated[pname].add(target)
                            stack.append(target)
                            changed = True
                        elif ("dep:" + target) not in activated[pname]:
                            activated[pname].add("dep:" + target)
                            changed = True
            # Propagate dependency default/declared features for active normal+build deps
            for d in p.get("dependencies", []):
                if d.get("kind") not in (None, "build") or d["name"] not in name_to_pkg:
                    continue
                alias = d.get("rename") or d["name"]
                if d.get("optional") and ("dep:" + alias) not in activated[pname] and alias not in activated[pname]:
                    continue
                dp = name_to_pkg[d["name"]]
                want = set(d.get("features", ()))
                if d.get("uses_default_features", True) and "default" in dp.get("features", {}):
                    want.add("default")
                if want - activated[d["name"]]:
                    activated[d["name"]] |= want
                    changed = True

    adj = defaultdict(list)
    for pname, p in name_to_pkg.items():
        edges = []
        by_target = {}
        for d in p.get("dependencies", []):
            kind = d.get("kind")
            if kind not in (None, "build") or d["name"] not in name_to_pkg:
                continue
            alias = d.get("rename") or d["name"]
            if d.get("optional") and ("dep:" + alias) not in activated[pname] and alias not in activated[pname]:
                continue
            edge_kind = "normal" if kind is None else "build"
            prev = by_target.get(d["name"])
            if prev is None or (prev == "build" and edge_kind == "normal"):
                by_target[d["name"]] = edge_kind
        for dname, ekind in by_target.items():
            edges.append((dname, name_to_pkg[dname]["id"], ekind))
        edges.sort(key=lambda t: (t[0], 0 if t[2] == "normal" else 1, t[1]))
        adj[p["id"]] = [(pid, ekind) for _, pid, ekind in edges]
    return _bfs_pkg_closure(root_pkg["id"], adj, id_to_name), id_to_name


def rule34_crates_check(m, ctx):
    """Crate-level half of rule 34 (OR2-01, OR3-05): normal and build dependencies only; dev excluded."""
    ws = m.get("workspace")
    cfg = m["rule34_crates"]
    if not ws:
        if m.get("workspace_explicit"):
            raise ParseError("--workspace requires a directory path")
        reported(ctx, 34, "workspace", "no Cargo.toml beside plan; crate-level rule 34 skipped")
        return [], {"workspace_checked": False, "present_checked": [], "absent_reported": []}
    root_manifest = os.path.join(ws, "Cargo.toml")
    if not os.path.isfile(root_manifest):
        if m.get("workspace_explicit"):
            raise ParseError(f"--workspace: no Cargo.toml at {root_manifest}")
        reported(ctx, 34, "workspace", "no Cargo.toml beside plan; crate-level rule 34 skipped")
        return [], {"workspace_checked": False, "present_checked": [], "absent_reported": []}

    cache_key = (os.path.realpath(ws), cfg["_digest"])
    if cache_key in _RULE34_CRATE_CACHE:
        cached_viol, cached_rep, cached_stats = _RULE34_CRATE_CACHE[cache_key]
        for subj, det in cached_rep:
            reported(ctx, 34, subj, det)
        return list(cached_viol), dict(cached_stats)

    ok, nodeps_meta, err = _run_cargo_metadata(["--no-deps", "--manifest-path", root_manifest], ws)
    if not ok:
        raise ParseError(f"rule 34 cargo metadata --no-deps failed: {short(err, 300)}")
    ws_ids = set(nodeps_meta.get("workspace_members", []))
    ws_members = {p["name"]: p for p in nodeps_meta.get("packages", []) if p["id"] in ws_ids}

    schema_home = cfg["schema_home"]
    forbidden = set(cfg["forbidden"])
    out, rep_items = [], []
    present_checked, absent_reported = [], []
    resolve_cache = {}

    for entry in cfg["entries"]:
        root, pkg_name = entry["root"], entry["package"]
        sel = _selection_desc(entry)
        if pkg_name not in ws_members:
            subj = f"{root} ({pkg_name})"
            det = f"listed package {pkg_name} is not present in workspace (reported, never counted as pass)"
            reported(ctx, 34, subj, det)
            rep_items.append((subj, det))
            absent_reported.append({"root": root, "package": pkg_name})
            continue

        sel_key = (pkg_name, tuple(sorted(entry["features"])), entry["no_default_features"], entry["all_features"])
        if sel_key not in resolve_cache:
            pkg_manifest = ws_members[pkg_name]["manifest_path"]
            feat_args = []
            if entry["no_default_features"]:
                feat_args.append("--no-default-features")
            if entry["all_features"]:
                feat_args.append("--all-features")
            if entry["features"]:
                feat_args += ["--features", ",".join(entry["features"])]
            ok_full, full_meta, full_err = _run_cargo_metadata(
                ["--offline", "--manifest-path", pkg_manifest, *feat_args], ws
            )
            if ok_full and full_meta.get("resolve"):
                id_to_name = {p["id"]: p["name"] for p in full_meta.get("packages", [])}
                root_id = full_meta["resolve"].get("root") or ws_members[pkg_name]["id"]
                adj = defaultdict(list)
                for node in full_meta["resolve"].get("nodes", []):
                    nid = node["id"]
                    edges = []
                    for dep in node.get("deps", []):
                        kinds = [dk.get("kind") for dk in dep.get("dep_kinds", [])]
                        # OR3-05: normal (None) and build ("build") only; dev-dependencies excluded.
                        has_normal = any(k is None for k in kinds)
                        has_build = any(k == "build" for k in kinds)
                        if has_normal:
                            edges.append((id_to_name.get(dep["pkg"], dep["pkg"]), dep["pkg"], "normal"))
                        elif has_build:
                            edges.append((id_to_name.get(dep["pkg"], dep["pkg"]), dep["pkg"], "build"))
                    edges.sort(key=lambda t: (t[0], 0 if t[2] == "normal" else 1, t[1]))
                    adj[nid] = [(pid, kind) for _, pid, kind in edges]
                paths = _bfs_pkg_closure(root_id, adj, id_to_name)
                resolve_cache[sel_key] = (paths, id_to_name)
            elif not ok_full and any(
                tok in full_err.lower() for tok in ("no matching package", "offline", "failed to get", "crates.io")
            ):
                resolve_cache[sel_key] = _workspace_nodeps_closure(ws_members, pkg_name, entry)
            else:
                raise ParseError(f"rule 34 cargo metadata for {pkg_name} ({sel}): {short(full_err, 300)}")

        paths, id_to_name = resolve_cache[sel_key]
        reached_by_name = {}
        for pid, steps in paths.items():
            nm = id_to_name[pid]
            if nm not in reached_by_name or len(steps) < len(reached_by_name[nm]):
                reached_by_name[nm] = steps

        entry_ok = True
        for bad in sorted(forbidden):
            if bad in reached_by_name:
                steps = reached_by_name[bad]
                has_build = any(k == "build" for _, k in steps[1:])
                via = " (via build dependency)" if has_build else ""
                out.append(V(f"{root} ({pkg_name})",
                             f"forbidden crate {bad} in normal+build closure ({sel}){via}; "
                             f"shortest path: {_format_pkg_path(steps)}"))
                entry_ok = False
        if entry["needs_schema"] and schema_home not in reached_by_name:
            out.append(V(f"{root} ({pkg_name})",
                         f"required parser-free schema crate {schema_home} not in normal+build closure ({sel})"))
            entry_ok = False

        ws_in_closure = sorted(nm for nm in reached_by_name if nm in ws_members)
        build_edges = sorted(
            _format_pkg_path(steps) for nm, steps in reached_by_name.items()
            if nm in ws_members and any(k == "build" for _, k in steps[1:])
        )
        present_checked.append({
            "root": root, "package": pkg_name, "selection": sel, "passed": entry_ok,
            "workspace_closure": ws_in_closure, "build_paths": build_edges,
        })

    stats = {
        "workspace_checked": True,
        "schema_home": schema_home,
        "present_checked": present_checked,
        "absent_reported": absent_reported,
    }
    _RULE34_CRATE_CACHE[cache_key] = (list(out), list(rep_items), dict(stats))
    return out, stats


def rule34(m, ctx):
    """Rule 34 (R36, DR EX-02, OR1-09, OR2-01, OR3-05): parser-free synthetic loop (bead DAG + cargo metadata)."""
    bg, memo = bead_graph(m), {}
    roots = sorted(r for r in RULE34_ROOTS if r in bg)
    predecessors = set()
    for r in roots:
        predecessors |= ancestors(bg, r, memo)

    # Multi-source BFS from all six roots over predecessor edges to obtain one shortest path per reached bead.
    paths = {r: [r] for r in roots}
    q = deque(roots)
    while q:
        cur = q.popleft()
        for p in sorted(bg.get(cur, ())):
            if p in bg and p not in paths:
                paths[p] = paths[cur] + [p]
                q.append(p)

    forbidden = {n for n, b in m["bead"].items() if b["wp"] in RULE34_FORBIDDEN_WPS} | (
        RULE34_FORBIDDEN_BEADS & set(m["bead"])
    )
    out = []
    for bad in sorted(forbidden & set(paths)):
        reasons = []
        if m["bead"][bad]["wp"] in RULE34_FORBIDDEN_WPS:
            reasons.append(f"WP-{m['bead'][bad]['wp']:02d} parser")
        if bad == 36:
            reasons.append("claim ledger")
        if bad == 305:
            reasons.append("rail-alignment producer")
        chain = " -> ".join(f"BD-{x:04d}" for x in paths[bad])
        out.append(V(f"BD-{bad:04d}",
                     f"forbidden {' / '.join(reasons)} in parser-free synthetic-loop closure; "
                     f"shortest path: {chain}"))

    crate_viol, crate_stats = rule34_crates_check(m, ctx)
    out.extend(crate_viol)
    ctx["rule34"] = {
        "roots": len(roots),
        "root_beads": [f"BD-{r:04d}" for r in roots],
        "closure": len(predecessors),
        "forbidden_found": len(forbidden & set(paths)),
        "crates": crate_stats,
    }
    return out


def _strip_parens(s):
    out, depth = [], 0
    for ch in s:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
        elif depth == 0:
            out.append(ch)
    return "".join(out)


def _parse_dr_mutants(cell):
    """Extract required mutant specifications from a §39.5 Named mutant cell."""
    reqs = []
    for raw_clause in _strip_parens(cell).split(";"):
        clause = raw_clause.strip()
        if not clause:
            continue
        # Backticked hyphenated mutant slugs (including `` `None`-as-fresh ``); skip CamelCase Rust types.
        slugs = []
        for mm in re.finditer(r"`([^`]+)`((?:-[a-z0-9]+)+)|`([a-z][a-z0-9]*(?:-[a-z0-9]+)+)`", clause):
            if mm.group(1):
                slugs.append(mm.group(1) + mm.group(2))
            else:
                slugs.append(mm.group(3))
        if slugs:
            for sl in slugs:
                reqs.append({"kind": "slug", "slug": sl, "label": sl})
            continue
        # Bare lowercase hyphenated slug clause such as `crew-hours`.
        if re.fullmatch(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)+", clause):
            reqs.append({"kind": "slug", "slug": clause, "label": clause})
            continue
        # Prose mutant clause (e.g. case 1): require quoted phrases plus distinctive tokens.
        quotes = re.findall(r'"([^"]+)"', clause)
        tokens = [w for w in re.findall(r"[0-9]+(?:\.[0-9]+)?-[a-z]+|[a-zA-Z]{5,}", clause)
                  if w.lower() not in ("labelled", "domain", "reused", "region")]
        reqs.append({"kind": "prose", "quotes": quotes, "tokens": tokens[:4], "label": clause})
    return reqs


def _mutant_in_text(req, text):
    norm = text.replace("`", "")
    low = norm.lower()
    if req["kind"] == "slug":
        return req["slug"].lower() in low
    return (all(q.lower() in low for q in req["quotes"])
            and all(tok.lower() in low for tok in req["tokens"]))


def _mutant_via_owner_po(req, cited_row_pos, row_pos, po_row_text):
    """True when a bead's acceptance cites a PO from the row's Owner-and-PO cell whose owner row names the mutant."""
    for po in cited_row_pos:
        text = po_row_text.get(po, "")
        if not text:
            continue
        if _mutant_in_text(req, text):
            return True
        if req["kind"] == "slug" and re.search(r"\bmutants?\b", text, re.I):
            parts = [w for w in req["slug"].lower().split("-") if len(w) >= 4 and w not in MUTANT_STOPWORDS]
            if parts and all(w in text.lower() for w in parts):
                return True
            if any(
                other != po and _mutant_in_text(req, po_row_text.get(other, ""))
                and po in po_row_text.get(other, "")
                for other in row_pos
            ):
                return True
    return False


def rule35(m, ctx):
    """Rule 35 (R37, §39.5 DR counterexample suite): counterexample, control, mutant, M0/M1 bead in BD-0348 closure."""
    e, lines, out = ev(m, ctx), m["text_lines"], []
    a = find(lines, "### 39.5")
    b = find(lines, "### 39.6", a)
    rows = []
    in_table = False
    for i in range(a, b):
        l = lines[i]
        if l.startswith("| Case |"):
            in_table = True
            continue
        if in_table and l.startswith("|---"):
            continue
        if in_table and re.match(r"^\|\s*\d+\s*\|", l):
            c = cells(l)
            if len(c) < 6:
                raise ParseError(f"line {i + 1}: §39.5 DR suite row has {len(c)} cells, expected 6")
            rows.append((i + 1, int(c[0]), c[1], c[2], c[3], c[4], c[5]))
        elif in_table and l.strip() and not l.startswith("|"):
            break
    if not rows:
        return [V("§39.5 DR suite", "no suite rows found in §39.5")]

    filers = sorted(e["filers"].get("GATE-HARN-7") or {348})
    po_row_text = e["po_row_text"]
    owner_citations = 0

    for line_no, case_no, ce, gc, mut_cell, owner_po, bead_cell in rows:
        if not ce or ce == "—":
            out.append(V(f"DR case {case_no}", f"line {line_no}: empty counterexample cell"))
        if not gc or gc == "—":
            out.append(V(f"DR case {case_no}", f"line {line_no}: empty green-control cell"))
        if not mut_cell or mut_cell == "—":
            out.append(V(f"DR case {case_no}", f"line {line_no}: empty named-mutant cell"))

        m01 = [(int(num), int(ms)) for num, ms in re.findall(r"BD-(\d{4})\s*\(M([01])\)", bead_cell)]
        m01_ids = {n for n, _ in m01}
        all_bds = [int(x) for x in re.findall(r"BD-(\d{4})", bead_cell)]
        for n in all_bds:
            if n in m01_ids:
                continue
            tag = f"BD-{n:04d}"
            # M2 / rerun beads are reported but not required in the M0/M1 GATE-HARN-7 closure (HYPOTHESIS).
            if re.search(rf"{tag}\s*(?:reruns|\(M[2-9]\))", bead_cell):
                reported(ctx, 35, f"DR case {case_no} ({tag})",
                         "later-milestone rerun bead (reported, not required in M0/M1 GATE-HARN-7 closure)")
            else:
                m01.append((n, None))
                m01_ids.add(n)
        if not m01:
            out.append(V(f"DR case {case_no}", f"line {line_no}: bead cell names no M0 or M1 bead ({bead_cell!r})"))
            continue

        mutants = _parse_dr_mutants(mut_cell) if mut_cell and mut_cell != "—" else []
        row_pos = sorted(set(expand_ids(owner_po, "PO")))

        for n, declared_ms in m01:
            subj = f"DR case {case_no} (BD-{n:04d})"
            b_row = m["bead"].get(n)
            if b_row is None:
                out.append(V(subj, f"line {line_no}: named bead BD-{n:04d} does not exist in §45"))
                continue
            if b_row["table"] not in (0, 1):
                out.append(V(subj, f"line {line_no}: BD-{n:04d} sits in §45 table {b_row['table']}, not M0 or M1"))
            elif declared_ms is not None and b_row["table"] != declared_ms:
                out.append(V(subj, f"line {line_no}: declared (M{declared_ms}) but sits in §45 table {b_row['table']}"))
            for f in filers:
                if n not in e["clos"](f):
                    out.append(V(subj, f"line {line_no}: BD-{n:04d} is not in GATE-HARN-7 filer BD-{f:04d}'s closure"))
            if not mutants:
                continue
            bead_pos = set(expand_ids(strip_was(b_row["acc"]), "PO"))
            cited_row_pos = sorted(bead_pos & set(row_pos))
            for req in mutants:
                if _mutant_in_text(req, b_row["acc"]):
                    continue
                if _mutant_via_owner_po(req, cited_row_pos, row_pos, po_row_text):
                    owner_citations += 1
                    continue
                out.append(V(subj,
                             f"line {line_no}: mutant {req['label']!r} not named in BD-{n:04d}'s acceptance "
                             f"or a cited owner PO row ({', '.join(row_pos) or 'none'})"))

    ctx["rule35"] = {
        "rows": len(rows),
        "filers": [f"BD-{f:04d}" for f in filers],
        "owner_citations": owner_citations,
    }
    return out


def rule37(m, ctx):
    """Rule 37 (R39, DR P-13, §9 items 3–4): retired phrases absent from §43/App. D outside was-quotations,
    and P-13 acceptance fixtures present in BD-0202, BD-0198 and BD-0235."""
    cfg = m["retired"]
    out, hits = [], 0
    for i, (line, key) in enumerate(zip(m["text_lines"], m["keys"])):
        top = key.split(".")[0] if key else ""
        if top not in ("43", "D"):
            continue
        masked = WAS_QUOTED.sub(" ", line)
        masked_low = masked.lower()
        for ph in cfg["phrases"]:
            if ph["kind"] == "literal":
                if ph["text"].lower() in masked_low:
                    hits += 1
                    out.append(V(f"§{key} line {i + 1}",
                                 f"retired phrase {ph['text']!r} outside a was-quotation (owner: {ph['owner']})"))
            elif ph["kind"] == "flip_rate_trigger":
                segs = cells(masked) if masked.lstrip().startswith("|") else re.split(r"(?<=[.!?])\s+", masked)
                for seg in segs:
                    if "KILL-ECON-1" not in seg or not ph["re"].search(seg):
                        continue
                    flagged = False
                    for cl in seg.split(";"):
                        if ph["re"].search(cl) and not DIAGNOSTIC_QUALIFIER.search(cl):
                            flagged = True
                            break
                    if flagged:
                        hits += 1
                        out.append(V(f"§{key} line {i + 1}",
                                     f"retired flip-rate trigger for KILL-ECON-1 outside a was-quotation "
                                     f"(owner: {ph['owner']})"))

    present_fx = 0
    for fx in cfg["p13_fixtures"]:
        n = fx["bead"]
        b_row = m["bead"].get(n)
        if b_row is None or fx["marker"] not in b_row["acc"]:
            out.append(V(f"BD-{n:04d}",
                         f"missing required P-13 acceptance fixture {fx['marker']!r} ({fx['owner']})"))
        else:
            present_fx += 1

    ctx["rule37"] = {
        "retired_phrases": len(cfg["phrases"]),
        "retired_hits": hits,
        "p13_fixtures": present_fx,
        "p13_expected": len(cfg["p13_fixtures"]),
    }
    return out


# ---------------------------------------------------------------- rule 36 & contracts crate generator (BD-0333.1)

_RUST_ITEM_DEF_RE = re.compile(
    r"^(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(enum|struct|type)\s+([A-Z][A-Za-z0-9_]*)\b"
)
_RUST_COMMENTED_DEF_RE = re.compile(
    r"^//\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(enum|struct)\s+([A-Z][A-Za-z0-9_]*)\b"
)
_RUST_BUILTIN_TYPES = frozenset({
    "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "usize", "isize",
    "bool", "f32", "f64", "char", "str", "String", "Vec", "Option", "Result", "Box",
    "BTreeMap", "BTreeSet", "HashMap", "HashSet", "PhantomData", "NonZeroU32", "NonZeroU64",
    "NonZeroU128", "Q", "T", "K", "V", "E", "Some", "None", "Ok", "Err", "Self",
    "Clone", "Copy", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd",
    "Send", "Sync", "Sized", "Unpin",
})


def load_shared_vocabulary(path=SHARED_VOCAB_FILE):
    """Load and validate rule 36's shared-vocabulary type list (BD-0333.1)."""
    try:
        with open(path, "rb") as f:
            raw = f.read()
        data = tomllib.loads(raw.decode("utf-8"))
    except (OSError, UnicodeDecodeError, ValueError) as e:
        raise ParseError(f"shared vocabulary {path}: {e}") from None
    if not isinstance(data, dict):
        raise ParseError(f"shared vocabulary {path}: expected TOML table")
    rows = data.get("type")
    if not isinstance(rows, list) or not rows:
        raise ParseError(f"shared vocabulary {path}: missing [[type]] rows")
    seen = set()
    norm = []
    for i, r in enumerate(rows):
        if not isinstance(r, dict):
            raise ParseError(f"shared vocabulary {path}: type[{i}] is not a table")
        name, owner, home, kind = r.get("name"), r.get("owner"), r.get("home"), r.get("kind")
        if not all(isinstance(x, str) and x.strip() for x in (name, owner, home, kind)):
            raise ParseError(f"shared vocabulary {path}: type[{i}] needs non-empty name, owner, home, kind")
        if kind not in ("enum", "struct", "type"):
            raise ParseError(f"shared vocabulary {path}: type[{i}] invalid kind {kind!r}")
        if name in seen:
            raise ParseError(f"shared vocabulary {path}: duplicate type {name!r}")
        seen.add(name)
        explicit = r.get("explicit_in_35_1", True)
        if not isinstance(explicit, bool):
            raise ParseError(f"shared vocabulary {path}: type[{i}].explicit_in_35_1 must be bool")
        norm.append({"name": name, "owner": owner, "home": home, "kind": kind, "explicit_in_35_1": explicit})

    commented = []
    for i, r in enumerate(data.get("wire_commented", [])):
        if not isinstance(r, dict):
            raise ParseError(f"shared vocabulary {path}: wire_commented[{i}] is not a table")
        name, owner, home, kind = r.get("name"), r.get("owner"), r.get("home"), r.get("kind")
        if not all(isinstance(x, str) and x.strip() for x in (name, owner, home, kind)):
            raise ParseError(f"shared vocabulary {path}: wire_commented[{i}] needs non-empty fields")
        if name in seen:
            raise ParseError(f"shared vocabulary {path}: wire_commented[{i}] duplicates {name!r}")
        seen.add(name)
        commented.append({"name": name, "owner": owner, "home": home, "kind": kind})
    return {"types": norm, "wire_commented": commented, "_digest": hashlib.sha256(raw).hexdigest()}


def _extract_item_span(blines, idx, commented=False):
    """Extract a complete struct/enum/type declaration starting at blines[idx]."""
    start = idx
    if not commented:
        while start > 0 and re.fullmatch(r"#\[[^\]]*\]", re.sub(r"//.*", "", blines[start - 1]).strip()):
            start -= 1
    end = idx
    first = blines[idx].lstrip()
    if commented:
        first = re.sub(r"^//\s*", "", first, count=1)
    code_line = re.sub(r"//.*", "", first)
    if "{" in code_line:
        depth = code_line.count("{") - code_line.count("}")
        while depth > 0 and end + 1 < len(blines):
            end += 1
            nxt = blines[end].lstrip()
            if commented:
                nxt = re.sub(r"^//\s*", "", nxt, count=1)
            cl = re.sub(r"//.*", "", nxt)
            depth += cl.count("{") - cl.count("}")
    else:
        while ";" not in code_line and end + 1 < len(blines):
            end += 1
            nxt = blines[end].lstrip()
            if commented:
                nxt = re.sub(r"^//\s*", "", nxt, count=1)
            code_line = re.sub(r"//.*", "", nxt)
    chunk = blines[start:end + 1]
    if commented:
        chunk = [re.sub(r"^\s*//\s?", "", ln, count=1) for ln in chunk]
    return start, end, "\n".join(chunk)


def extract_plan_rust_defs(blocks, include_commented=False):
    """Exact case-sensitive map {type_name: [(line, part, kind, snippet), ...]} across all fenced Rust blocks."""
    found = defaultdict(list)
    for b in blocks:
        blines = b["body"].splitlines()
        base_line = b["line"]
        part = b["part"]
        for idx, raw in enumerate(blines):
            stripped = raw.lstrip()
            if stripped.startswith("//"):
                if include_commented:
                    mc = _RUST_COMMENTED_DEF_RE.match(stripped)
                    if mc:
                        _, _, snip = _extract_item_span(blines, idx, commented=True)
                        found[mc.group(2)].append((base_line + idx, part, mc.group(1), snip))
                continue
            m = _RUST_ITEM_DEF_RE.match(stripped)
            if not m:
                continue
            # Ignore associated `type Foo = ...;` indented inside traits or impl blocks.
            if m.group(1) == "type" and (len(raw) - len(stripped)) > 0:
                continue
            start, _, snip = _extract_item_span(blines, idx, commented=False)
            found[m.group(2)].append((base_line + start, part, m.group(1), snip))
    return found


def rule36(m, ctx):
    """Rule 36 (R38, §44.4; BD-0333.1): each shared-vocabulary type has exactly one Rust definition across all
    parts (exact case-sensitive match) and a D9 §35.1 home."""
    cfg = m["shared_vocab"]
    defs = extract_plan_rust_defs(m["rust"], include_commented=False)
    sec35_1 = "\n".join(l for l, k in zip(m["text_lines"], m["keys"]) if k == "35.1")
    known_crates = set(m["crate_rows"])
    out = []
    enum_n, struct_n, explicit_n = 0, 0, 0

    for entry in cfg["types"]:
        name = entry["name"]
        home = entry["home"]
        home_crate = home.split("::", 1)[0]
        if entry["kind"] == "enum":
            enum_n += 1
        elif entry["kind"] == "struct":
            struct_n += 1
        if entry["explicit_in_35_1"]:
            explicit_n += 1

        hits = defs.get(name, [])
        if len(hits) == 0:
            out.append(V(name, f"listed shared-vocabulary type ({entry['owner']}, home {home}) has no Rust definition in the plan"))
        elif len(hits) > 1:
            locs = ", ".join(f"{pt} line {ln} ({k})" for ln, pt, k, _ in hits)
            out.append(V(name, f"defined {len(hits)} times across parts ({locs}); rule 36 requires exactly one definition"))

        if home_crate == "xtask":
            crate_in_35_1 = bool(re.search(r"\bxtask\b", sec35_1))
        else:
            crate_in_35_1 = home_crate in known_crates
        if not crate_in_35_1:
            out.append(V(name, f"declared home crate `{home_crate}` (home `{home}`) is missing from §35.1"))
        elif entry["explicit_in_35_1"]:
            if not re.search(rf"(?<![A-Za-z0-9_]){re.escape(name)}(?![A-Za-z0-9_])", sec35_1):
                out.append(V(name, f"missing from D9 §35.1 type-home section (declared home `{home}`)"))

    ctx["rule36"] = {
        "types": len(cfg["types"]),
        "enums": enum_n,
        "structs": struct_n,
        "explicit_in_35_1": explicit_n,
        "wire_commented": len(cfg["wire_commented"]),
    }
    return out


def _strip_rust_comments_and_strings(src):
    """Replace Rust comments and string/char literals with spaces while preserving newlines."""
    out = []
    i, n = 0, len(src)
    while i < n:
        ch = src[i]
        nxt = src[i + 1] if i + 1 < n else ""
        if ch == "/" and nxt == "/":
            while i < n and src[i] != "\n":
                out.append(" ")
                i += 1
        elif ch == "/" and nxt == "*":
            depth = 1
            out.extend("  ")
            i += 2
            while i < n and depth > 0:
                if src[i] == "/" and i + 1 < n and src[i + 1] == "*":
                    depth += 1
                    out.extend("  ")
                    i += 2
                elif src[i] == "*" and i + 1 < n and src[i + 1] == "/":
                    depth -= 1
                    out.extend("  ")
                    i += 2
                else:
                    out.append("\n" if src[i] == "\n" else " ")
                    i += 1
        elif ch == '"':
            out.append(" ")
            i += 1
            while i < n:
                if src[i] == "\\" and i + 1 < n:
                    out.extend("  ")
                    i += 2
                elif src[i] == '"':
                    out.append(" ")
                    i += 1
                    break
                else:
                    out.append("\n" if src[i] == "\n" else " ")
                    i += 1
        elif ch == "'" and i + 2 < n and (src[i + 1] == "\\" or src[i + 2] == "'"):
            out.append(" ")
            i += 1
            if i < n and src[i] == "\\":
                out.extend("  ")
                i += 2
            while i < n and src[i] != "'" and src[i] != "\n":
                out.append(" ")
                i += 1
            if i < n and src[i] == "'":
                out.append(" ")
                i += 1
        else:
            out.append(ch)
            i += 1
    return "".join(out)


def _strip_balanced_groups(pat):
    """Replace contents of (...), {...}, [...] with spaces so only top-level pattern tokens remain."""
    out = []
    depth = 0
    for ch in pat:
        if ch in "({[":
            depth += 1
            out.append(" ")
        elif ch in ")}]":
            depth = max(0, depth - 1)
            out.append(" ")
        elif depth == 0:
            out.append(ch)
        else:
            out.append(" ")
    return "".join(out)


def check_projections_no_wildcard(path):
    """Refuse any wildcard `_` arm inside any `match` in projections.rs (BD-0333.1 test 4)."""
    src = open(path, encoding="utf-8").read()
    clean = _strip_rust_comments_and_strings(src)
    violations = []
    # Locate every `match <scrutinee> { ... }` block and inspect each arm's top-level pattern before `=>`.
    for mm in re.finditer(r"\bmatch\b", clean):
        pos = mm.end()
        brace = clean.find("{", pos)
        if brace == -1:
            continue
        depth = 1
        k = brace + 1
        arm_start = k
        while k < len(clean) and depth > 0:
            ch = clean[k]
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
            elif depth == 1 and ch == "=" and k + 1 < len(clean) and clean[k + 1] == ">":
                pat = clean[arm_start:k]
                top_pat = _strip_balanced_groups(pat)
                top_pat = re.split(r"\bif\b", top_pat, maxsplit=1)[0]
                if re.search(r"(?<![A-Za-z0-9_])_(?![A-Za-z0-9_])", top_pat):
                    line_no = clean[:k].count("\n") + 1
                    violations.append(f"{path}:{line_no}: wildcard `_` arm is forbidden in projection match")
                # Advance past arm body to the next arm (handles both `{ ... }` blocks and comma-terminated exprs).
                k += 2
                while k < len(clean) and clean[k].isspace():
                    k += 1
                if k < len(clean) and clean[k] == "{":
                    bdepth = 1
                    k += 1
                    while k < len(clean) and bdepth > 0:
                        if clean[k] == "{":
                            bdepth += 1
                        elif clean[k] == "}":
                            bdepth -= 1
                        k += 1
                    while k < len(clean) and clean[k].isspace():
                        k += 1
                    if k < len(clean) and clean[k] == ",":
                        k += 1
                    arm_start = k
                    continue
                inner_p, inner_b, inner_k = 0, 0, 0
                while k < len(clean):
                    c2 = clean[k]
                    if c2 == "{":
                        inner_b += 1
                    elif c2 == "}":
                        if inner_b == 0 and inner_p == 0 and inner_k == 0:
                            depth -= 1
                            break
                        inner_b -= 1
                    elif c2 == "(":
                        inner_p += 1
                    elif c2 == ")":
                        inner_p = max(0, inner_p - 1)
                    elif c2 == "[":
                        inner_k += 1
                    elif c2 == "]":
                        inner_k = max(0, inner_k - 1)
                    elif c2 == "," and inner_b == 0 and inner_p == 0 and inner_k == 0:
                        arm_start = k + 1
                        break
                    k += 1
            k += 1
    return violations


def _extract_enum_variants(snip):
    """Return top-level variant names of an enum snippet."""
    clean = _strip_rust_comments_and_strings(snip)
    m = re.search(r"\benum\s+[A-Za-z0-9_]+(?:<[^>]*>)?\s*\{(.*)\}", clean, re.S)
    if not m:
        return []
    inner = m.group(1)
    top, depth = [], 0
    for ch in inner:
        if ch in "{(<[":
            depth += 1
        elif ch in "})>]":
            depth -= 1
        elif depth == 0:
            top.append(ch)
    flat = "".join(top)
    variants = []
    for part in flat.split(","):
        part = re.sub(r"#\[[^\]]*\]", "", part).strip()
        if not part:
            continue
        vm = re.match(r"([A-Z][A-Za-z0-9_]*)", part)
        if vm:
            variants.append(vm.group(1))
    return variants


def _make_item_public(snip, is_repr_u8_enum):
    """Ensure extracted plan sketch has pub visibility and standard derives for contract compilation."""
    lines_in = snip.splitlines()
    # Normalize `enum Name` / `struct Name` to `pub enum Name` / `pub struct Name`.
    norm = []
    pub_done = False
    for ln in lines_in:
        if not pub_done and not ln.lstrip().startswith("//"):
            new_ln = re.sub(
                r"^(\s*(?:#\[[^\]]*\]\s*)*)(?!pub\b)(enum|struct)\b",
                r"\1pub \2",
                ln,
                count=1,
            )
            if new_ln != ln or re.match(r"^\s*(?:#\[[^\]]*\]\s*)*pub\b", ln):
                pub_done = True
            ln = new_ln
        norm.append(ln)
    joined = "\n".join(norm)
    # For struct bodies, ensure every field is `pub` (handles single-line & multi-line structs cleanly).
    if re.search(r"\bpub\s+struct\s+[A-Za-z0-9_]+(?:<[^>]*>)?\s*\{", joined):
        m = re.search(r"(\bpub\s+struct\s+[A-Za-z0-9_]+(?:<[^>]*>)?\s*\{)(.*)(\})([^}]*)$", joined, re.S)
        if m:
            head, body, tail, post = m.group(1), m.group(2), m.group(3), m.group(4)
            # Add `pub ` before field names (`ident: `) that aren't already preceded by `pub `.
            # Protect line comments while transforming field declarations, and split on "\n" to
            # preserve any trailing newline before the closing `}`.
            def pubify_code(code):
                return re.sub(
                    r"(^\s*|[{,;]\s*)(?!pub\b)([a-z_][a-z0-9_]*\s*:(?!:))",
                    r"\1pub \2",
                    code,
                    flags=re.M,
                )
            out_lines = []
            for bln in body.split("\n"):
                if "//" in bln:
                    cpart, cmt = bln.split("//", 1)
                    out_lines.append(pubify_code(cpart) + "//" + cmt)
                else:
                    out_lines.append(pubify_code(bln))
            joined = head + "\n".join(out_lines) + tail + post
    elif re.search(r"\bpub\s+struct\s+[A-Za-z0-9_]+\s*\((?!pub\b)", joined):
        joined = re.sub(
            r"(\bpub\s+struct\s+[A-Za-z0-9_]+\s*\()(?!pub\b)",
            r"\1pub ",
            joined,
            count=1,
        )
    derive = "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]" if is_repr_u8_enum else "#[derive(Debug, Clone, PartialEq, Eq)]"
    if "#[derive(" not in joined:
        joined = derive + "\n" + joined
    return joined


def _to_upper_snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).upper()


def contracts_gen(plan_path, out_dir=DEFAULT_CONTRACTS_DIR, shared_vocab_path=None, check_projections_path=None):
    """Generate the standalone contracts crate from the plan's shared-vocabulary blocks (BD-0333.1)."""
    text = open(plan_path, encoding="utf-8").read()
    m = parse(text, shared_vocab=shared_vocab_path)
    cfg = m["shared_vocab"]
    defs_uncommented = extract_plan_rust_defs(m["rust"], include_commented=False)
    defs_commented = extract_plan_rust_defs(m["rust"], include_commented=True)

    items = []
    defined_names = set()
    all_variants = set()
    enum_counts = []

    for entry in cfg["types"]:
        name = entry["name"]
        hits = defs_uncommented.get(name, [])
        if len(hits) != 1:
            return EXIT_VIOLATIONS, {"check": "plan-check contracts gen", "error": f"{name}: expected 1 definition, found {len(hits)}"}
        ln, pt, kind, snip = hits[0]
        is_repr_u8 = bool(re.search(r"#\[repr\(u8\)\]", snip))
        pub_snip = _make_item_public(snip, is_repr_u8)
        items.append((name, entry["owner"], entry["home"], ln, pt, kind, pub_snip))
        defined_names.add(name)
        if kind == "enum":
            vs = _extract_enum_variants(snip)
            all_variants.update(vs)
            enum_counts.append((name, vs))

    for entry in cfg["wire_commented"]:
        name = entry["name"]
        hits = [h for h in defs_commented.get(name, []) if h not in defs_uncommented.get(name, [])]
        if len(hits) != 1:
            return EXIT_VIOLATIONS, {"check": "plan-check contracts gen", "error": f"wire_commented {name}: expected 1 commented definition, found {len(hits)}"}
        ln, pt, kind, snip = hits[0]
        pub_snip = _make_item_public(snip, False)
        items.append((name, entry["owner"], entry["home"], ln, pt, kind, pub_snip))
        defined_names.add(name)
        if kind == "enum":
            vs = _extract_enum_variants(snip)
            all_variants.update(vs)
            enum_counts.append((name, vs))

    # Discover all referenced external CamelCase types across generated snippets (excluding attributes).
    refs = set()
    for _, _, _, _, _, _, snip in items:
        clean = _strip_rust_comments_and_strings(snip)
        clean = re.sub(r"#\[[^\]]*\]", " ", clean)
        for tok in re.findall(r"\b([A-Z][A-Za-z0-9_]*)\b", clean):
            if tok not in defined_names and tok not in all_variants and tok not in _RUST_BUILTIN_TYPES:
                refs.add(tok)

    # Emit stubs for referenced opaque / external types.
    special_stubs = {
        "Bounds": "#[derive(Debug, Clone, PartialEq, Eq)]\npub struct Bounds<Q> {\n    pub lo: Q,\n    pub hi: Q,\n}",
        "RefusalCode": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub struct RefusalCode(pub u16);",
        "Refusal": "#[derive(Debug, Clone, PartialEq, Eq)]\npub struct Refusal {\n    pub code: RefusalCode,\n}",
        "PartnerId": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub struct PartnerId(pub u32);",
        "ContentHash": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct ContentHash(pub [u8; 32]);",
        "Digest": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct Digest(pub [u8; 32]);",
        "Blake3": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct Blake3(pub [u8; 32]);",
        "UtcMillis": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct UtcMillis(pub i64);",
        "Tick": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct Tick(pub u64);",
        "Money": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct Money(pub i128);",
        "Rational": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct Rational {\n    pub num: i128,\n    pub den: u128,\n}",
        "CoverageLevel": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub struct CoverageLevel(pub u32);",
        "Currency": "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum Currency { Usd, Cad, Mxn }",
    }
    stub_blocks = []
    for ref in sorted(refs):
        if ref in special_stubs:
            stub_blocks.append(special_stubs[ref])
        else:
            stub_blocks.append(f"#[derive(Debug, Clone, PartialEq, Eq, Default)]\npub struct {ref}(pub u64);")

    gen_lines = [
        "//! Generated by `plan-check contracts gen` (BD-0333.1) from",
        "//! `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` and `tools/plan-check/shared_vocabulary.toml`.",
        "//! Do not hand-edit; regenerate with `cargo xtask plan-check contracts gen`.",
        "",
        "// --- Referenced opaque / cross-module stubs ---",
        "",
        "\n\n".join(stub_blocks),
        "",
        "// --- Shared-vocabulary definitions extracted verbatim from the plan ---",
        "",
    ]
    for name, owner, home, ln, pt, kind, pub_snip in items:
        gen_lines.append(f"// {name} ({kind}, owner {owner}, §35.1 home `{home}`, {pt} line {ln})")
        gen_lines.append(pub_snip)
        gen_lines.append("")

    gen_lines.append("// --- Generated per-enum variant counts (fallback exhaustiveness guard) ---")
    for ename, vs in enum_counts:
        gen_lines.append(f"pub const VARIANT_COUNT_{_to_upper_snake(ename)}: usize = {len(vs)};")
    gen_lines.append("")

    os.makedirs(os.path.join(out_dir, "src"), exist_ok=True)
    cargo_toml = (
        "# Generated by `plan-check contracts gen` (BD-0333.1).\n"
        "# Standalone contract-verification crate (not a member of the root workspace).\n\n"
        "[package]\n"
        "name = \"frr-plan-contracts\"\n"
        "version = \"0.1.0\"\n"
        "edition = \"2024\"\n"
        "rust-version = \"1.100\"\n"
        "publish = false\n\n"
        "[workspace]\n"
    )
    lib_rs = (
        "//! Standalone shared-vocabulary contract crate (BD-0333.1, §8.2–§8.3, §32.2, §32.4, §44.4 rule 36).\n"
        "//!\n"
        "//! Generated definitions live in [`generated`]; exhaustive, wildcard-free\n"
        "//! projections live in [`projections`].\n\n"
        "#![forbid(unsafe_code)]\n"
        "#![deny(unreachable_patterns)]\n\n"
        "pub mod generated;\n"
        "pub mod projections;\n\n"
        "pub use generated::*;\n"
    )

    with open(os.path.join(out_dir, "Cargo.toml"), "w", encoding="utf-8") as fh:
        fh.write(cargo_toml)
    with open(os.path.join(out_dir, "src", "lib.rs"), "w", encoding="utf-8") as fh:
        fh.write(lib_rs)
    with open(os.path.join(out_dir, "src", "generated.rs"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(gen_lines))

    proj_path = check_projections_path or os.path.join(out_dir, "src", "projections.rs")
    wildcard_violations = []
    if os.path.isfile(proj_path):
        wildcard_violations = check_projections_no_wildcard(proj_path)
    if wildcard_violations:
        return EXIT_VIOLATIONS, {
            "check": "plan-check contracts gen",
            "out_dir": out_dir,
            "types": len(cfg["types"]),
            "wire_commented": len(cfg["wire_commented"]),
            "enums": len(enum_counts),
            "stubs": len(refs),
            "wildcard_violations": wildcard_violations,
            "exit": EXIT_VIOLATIONS,
        }
    return EXIT_OK, {
        "check": "plan-check contracts gen",
        "out_dir": out_dir,
        "types": len(cfg["types"]),
        "wire_commented": len(cfg["wire_commented"]),
        "enums": len(enum_counts),
        "stubs": len(refs),
        "projections_checked": os.path.isfile(proj_path),
        "wildcard_violations": [],
        "exit": EXIT_OK,
    }


# ---------------------------------------------------------------- shared-reference single home (BD-0012.1 test 11, BD-0012.5 test 11)

SINGLE_HOME_RULE = "plan-check/shared-reference-single-home"
SINGLE_HOME_TITLE = "each shared wire, authority and ledger type is declared once at its home (CV-14)"
SINGLE_HOME_PACKAGE, SINGLE_HOME_FILE = "frr-core", "src/key.rs"
IDS_HOME_FILE = "src/ids.rs"
# OR4-03, OR4-04, digest rows C-09 and C-10: the shared references polish round 4 homed in frr-core::key.
ROUND4_SHARED_REFS = (
    "InterchangeId", "FirmId", "CompartmentId", "DialectId", "QualificationProgramRef", "FxReceiptRef",
    "DelayVolumeFitRef", "LawVersionId", "ScenarioId", "ScenarioSetDigest", "GateId", "FallbackId",
    "ExecutionReceiptRef", "EvidenceArtifactRef", "BuildDigest", "SnapshotDigest", "TruthFamilyId",
    "ExposureKindId", "CovariateId", "BinId", "VariantId",
)
# BD-0012.5 (§27.8, §29.3, §29.6, §31.12, §35.1 I5, OR4-03, digest row C-08): shared typed ids,
# desk/principal/revision/access types, wire scalars, content-address references, and authority enums
# homed in frr-core::ids.
IDS_SHARED_SCALARS = (
    # 1. §27.8 typed ids + ProviderLaneId (21)
    "WorldId", "CompanyId", "PrincipalId", "DeskKindId", "DpKindId", "ActionKindId", "ChannelId",
    "ClockId", "PredicateId", "WatchId", "ReportId", "SubdivId", "YardId", "ZoneId", "DistrictId",
    "PoolId", "FleetId", "TerritoryId", "SegmentId", "LatencyModelId", "ProviderLaneId",
    # 2. Desk and principal values (6)
    "DeskId", "PrincipalKind", "PrincipalRef", "WorldGeneration", "BeliefRev", "AccessClass",
    # 3. Registry and request scalars (10; ProviderLaneId listed above)
    "SchemaId", "FieldPath", "IdemKey", "KeyId", "SigAlg", "Signature", "EstimatorDigest",
    "TokenBudget", "CardRef", "Pin",
    # 4. Content-address references (14)
    "ClaimId", "ClaimRef", "EvidenceCutId", "ScenarioEpochId", "UnitRef", "SnapshotRef",
    "AnchorRef", "CellId", "CellCommitRef", "ArtifactDigest", "BriefRef", "FinalObsContractRef",
    "RulePackDigest", "ActorObjectRef",
    # 6. Authority wire enums (2; C-08)
    "Mode", "Target",
)
# BD-0019.1 (§6.3, §8.3, §8.6, §11.3, §35.1): Gauge-meaning wire values homed
# across frr-core modules (`EvidenceCutId` is already guarded in IDS_SHARED_SCALARS).
GAUGE_WIRE_HOMES = (
    ("src/gauge_wire.rs", ("CheckReceiptRef", "ClaimType", "PublicLeg")),
    ("src/time.rs", ("Bound", "Bounds", "DeliveryCursor", "ReleaseStamp", "SimCursor")),
    ("src/time/calendar.rs", ("CivilInstant",)),
    ("src/lane.rs", ("LicenceLane", "PartnerId", "Taint")),
)
# BDX-0011 (§15.3, §16.4, §17.3, §17.6, §35.1; ruling CX-x2-05): single-home
# declarations for TrackEnd + yard track keys in frr-core::key and shared
# run-identity / local-service values in frr-core::service (YardId is in IDS_SHARED_SCALARS).
# BD-0095.1 test 7 adds the car, handoff, border and track-use values, and `Jurisdiction` (§35.1).
SERVICE_KEY_HOMES = (
    ("src/key.rs", ("TrackEnd", "TrackId", "BlockId", "LeadId")),
    ("src/service.rs", (
        "ServiceRun", "PlanId", "ServiceSymbol", "ServiceDate", "AssignmentId",
        "AssignmentRef", "OwnerClass", "WeekTime", "ServiceDays", "LocalService",
        "IndustryStop",
    )),
    ("src/service/traffic.rs", (
        "CarPhaseKind", "WaitCause", "PlacementKind", "PlacementNotice", "ConstructiveCause",
        "MechanicalDisposition", "MechanicalDispositionRecord", "HandoffState", "HandoffRefusal", "CustodyOn",
        "BorderCrossingId", "BorderFilingId", "BorderDispositionId", "CustomsHoldId", "CustomsAuthority",
        "CustomsStep", "BorderInput", "BorderInputBody", "CustomsDisposition", "CustomsHold", "BorderScript",
        "RuleProfileRef", "ParamId", "ParamRef", "BlockTrackAssignment", "AssignmentPurpose", "TrackFormulation",
    )),
    ("src/money.rs", ("Jurisdiction",)),
)
# BDX-0012 (frr-877.14) test 10: the shared decision and exposure declarations, and the BD-0012.1 /
# BD-0012.5 names they import, each have exactly one definition, at their frr-core home. A home file
# that is absent (a synthetic workspace) only fails when the name is declared somewhere else.
DECISION_EXPOSURE_HOMES = (
    ("src/key.rs", (
        "InterventionGraphRef", "ReviewerPolicyRef", "EligibilityRef", "ExposureBoundReceiptRef", "RoleRef",
        "MechanismId", "CapRowId", "DecisionCardRef", "DecisionId", "AltId", "PairedRunRef",
    )),
    ("src/decision.rs", (
        "AttributionBasis", "AttributionConvention", "InteractionTreatment", "MeasurementCost",
        "InterventionMode", "ReviewerPolicy", "ReviewSelection", "VolumeBand",
    )),
    ("src/exposure.rs", ("ExposureRegime", "StandingBasis", "ExposureClaimKind", "ExposureBoundReceipt")),
    ("src/ids.rs", ("KeyId", "SigAlg", "Signature", "ArtifactDigest")),
)
# BD-0122. Mode, Target and ClaimRef are in IDS_SHARED_SCALARS. The other
# BDX-0012 imports are in DECISION_EXPOSURE_HOMES. A re-export is not a
# declaration. The last group belongs to the separate service at BD-0234.
AUTHORITY_HOMES = (
    ("frr-core", "src/key.rs", (
        "AfeId", "EffectId", "DelegationId", "IssuerId", "RegisteredOperationId", "DelegationRef",
        "DoaRowRef", "OfficerRef", "DestinationRef", "KillSwitchRef", "CalibRef", "SetRef", "LaneRef",
        "RateScopeRef", "ConnectorKey", "RouteRef", "PremiseRef", "SignoffRequirement",
    )),
    ("frr-core", "src/refusal.rs", ("RcCode", "Refusal", "Repair")),
    ("frr-authz", "src/release.rs", (
        "EffectDraft", "DraftRoute", "ReviewBundle", "ClaimSummary", "ExposureBasis", "ActorCheckRecord",
        "CheckResult", "ReleaseAuthority", "HumanAuthorityToken", "Nonce", "DoaRow", "StandingDelegation",
        "Caveat", "MonitorSpec", "ExposureCap", "ExposureEstimate", "Reversibility", "RateQ", "FenceToken",
        "SendIntent", "SendOutcome", "TargetReceipt",
    )),
    ("frr-authz", "src/ledger.rs", (
        "ExposureLedger", "CapRow", "RateWindow", "IntendedCap", "ExposureState", "ExposureEntry", "PreflightProof",
    )),
    ("frr-authz", "src/status.rs", ("StatusScope", "VerifiedReleaseStatus", "StatusDecodeError")),
    ("frr-release", "src", ("Connector", "Reservation", "SettleOutcome", "ExposureLedgerOps")),
)


def _authority_homes(base, members, found, viol):
    crates = dict(members)
    installed = os.path.isfile(os.path.join(base, "registries/policy_matrix.toml"))
    result = {}
    for package, location, names in AUTHORITY_HOMES:
        root = crates.get(package)
        absolute = os.path.join(root or os.path.join(base, "crates", package), location)
        home = os.path.relpath(absolute, base)
        # Synthetic fixtures omit whole modules. The installed registry needs
        # all of them except the service, until it is a workspace member.
        required = (root is not None and os.path.exists(absolute)) or (
            installed and (package != "frr-release" or root is not None))
        correct = 0
        for name in names:
            at = found[name]
            if not required and not at:
                continue
            n_home = sum(p.startswith(home + os.sep) if location == "src" else p == home for p, _ in at)
            if root is not None and n_home == 1 and len(at) == 1:
                correct += 1
                continue
            where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
            viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {home}; "
                                f"one authority declaration (BD-0122, CV-14): {where}"))
        result[home] = {"checked": required, "names": len(names), "declared_once_at_home": correct}
    return result


# Week-0 public-archive capture inventory (`frr-archive`, standalone download tooling outside the §35.1
# domain crate graph) declares `struct Target` for an HTTP download row, unrelated to §29.3
# `frr_core::ids::Target` (`enum Target { Sandbox, Real }`). Only that exact (name, path, kind) is
# excluded; any `enum Target` anywhere outside `ids.rs`, or any `Target` in any other crate, still fails.
# Similarly, week-1 `frr-harness` has two local pre-BD-0320 `ClaimType` copies (criteria.rs enum and
# obligations.rs newtype) because `frr-harness` has no Cargo edge to `frr-core` until BD-0320 homes §40.2
# gate types; both rows are deleted when BD-0320 re-types `frr-harness` onto `frr_core::gauge_wire::ClaimType`.
SINGLE_HOME_EXEMPTIONS = {
    ("Target", "crates/frr-archive/src/inventory.rs", "struct"),
    ("ClaimType", "crates/frr-harness/src/criteria.rs", "enum"),
    ("ClaimType", "crates/frr-harness/src/obligations.rs", "struct"),
    # Pre-existing unrelated homonyms. These identify a doctor fix, pricing
    # outcome, reporter result, line budget, passage history, holdout uses,
    # object storage, track occupation and a freight booking respectively.
    ("Repair", "crates/frr-cli/src/doctor.rs", "enum"),
    ("Refusal", "crates/frr-econ/src/lib.rs", "enum"),
    ("CheckResult", "crates/frr-harness/src/e2elog.rs", "type"),
    ("CapRow", "xtask/src/loc.rs", "struct"),
    ("ExposureLedger", "crates/frr-degrade/src/passage.rs", "struct"),
    ("ExposureLedger", "crates/frr-src/src/holdout.rs", "struct"),
    ("Reservation", "crates/frr-store/src/object.rs", "struct"),
    ("Reservation", "crates/frr-kernel/src/authority.rs", "struct"),
    ("Reservation", "xtask/src/run_freight/bundles/booking.rs", "struct"),
}
# Comments, raw strings, char literals and strings, so text inside them never reads as a declaration.
_RUST_SKIP = re.compile(r'//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|\'(?:\\.|[^\'\\\n])\'|"(?:\\.|[^"\\])*"', re.S)
_RUST_DECL = re.compile(r"\b(struct|enum|union|trait|type)\s+([A-Z][A-Za-z0-9_]*)")
_RUST_MACRO_LIST = re.compile(r"^[a-z_][a-z0-9_]*!\s*\{\n(.*?)^\}", re.M | re.S)
_RUST_MACRO_DEF = re.compile(r"\bmacro_rules!\s+([a-z_][a-z0-9_]*)\s*\{")
_RUST_MACRO_DECL_BODY = re.compile(r"\b(?:struct|enum|union|trait|type)\s+\$")
_RUST_MACRO_REPEAT_IDENT = re.compile(r"\$\(\s*\$\w+\s*:\s*ident\b")
_RUST_MACRO_PAREN = re.compile(r"^([a-z_][a-z0-9_]*)!\s*\(", re.M)
_SINGLE_HOME_CACHE = {}


def _balanced_block(text, open_idx, open_ch, close_ch):
    """Return the index of the matching close_ch for text[open_idx] == open_ch, or -1."""
    depth = 0
    for i in range(open_idx, len(text)):
        ch = text[i]
        if ch == open_ch:
            depth += 1
        elif ch == close_ch:
            depth -= 1
            if depth == 0:
                return i
    return -1


def _macro_list_entries(t, body_text, base_offset, multi=True):
    """Yield (name, line) for top-level (depth-0) comma-separated CamelCase identifiers in body_text."""
    body, depth, pos = body_text + ",", 0, 0
    for i, ch in enumerate(body):
        if ch in "([{<":
            depth += 1
        elif ch in ")]}>" and depth:
            depth -= 1
        elif ch == "," and depth == 0:
            im = re.match(r"\s*([A-Z][A-Za-z0-9_]*)", body[pos:i])
            if im:
                yield (im.group(1), t.count("\n", 0, base_offset + pos + im.start(1)) + 1)
                if not multi:
                    return
            pos = i + 1


def _rust_blanked(text):
    """`text` with comments and literals blanked, line breaks kept."""
    return _RUST_SKIP.sub(lambda mt: re.sub(r"[^\n]", " ", mt.group(0)), text)


def _declaring_macros(t):
    """{name: whether it takes a list of names} for each `macro_rules!` in blanked `t` that declares a type."""
    out = {}
    for mt in _RUST_MACRO_DEF.finditer(t):
        close = _balanced_block(t, mt.end() - 1, "{", "}")
        if close != -1:
            body = t[mt.end():close]
            if _RUST_MACRO_DECL_BODY.search(body):
                out[mt.group(1)] = bool(_RUST_MACRO_REPEAT_IDENT.search(body))
    return out


def _enclosing_modules(src, path):
    """The files of the modules around `path`, innermost first. A child module can call their macros
    without importing them, as service/traffic.rs calls service.rs's."""
    d = os.path.dirname(path)
    while True:
        at = [os.path.join(d, n) for n in ("lib.rs", "main.rs")] if d == src else [d + ".rs", os.path.join(d, "mod.rs")]
        yield from (p for p in at if p != path and os.path.isfile(p))
        if d == src:
            return
        d = os.path.dirname(d)


def rust_declarations(text, inherited=()):
    """(name, line, kind) for each item declaration, each entry of a column-0 curly-brace macro list
    (`integer_keys! { TrackId(u32), … }`, `text_keys! { GateId => … }`), and each column-0 parenthesized
    invocation of a type-declaring `macro_rules!` (`tagged_id!`, `wire_enum!`, `revision!`,
    `digest_ref!`), defined in this file or in `inherited`, the macros of the modules around it."""
    t = _rust_blanked(text)
    out = [(mt.group(2), t.count("\n", 0, mt.start()) + 1, mt.group(1)) for mt in _RUST_DECL.finditer(t)]
    for mt in _RUST_MACRO_LIST.finditer(t):
        for name, line in _macro_list_entries(t, mt.group(1), mt.start(1), multi=True):
            out.append((name, line, "macro"))
    decl_macros = {**dict(inherited), **_declaring_macros(t)}
    if decl_macros:
        for mt in _RUST_MACRO_PAREN.finditer(t):
            mname = mt.group(1)
            if mname not in decl_macros:
                continue
            close = _balanced_block(t, mt.end() - 1, "(", ")")
            if close == -1:
                continue
            for name, line in _macro_list_entries(t, t[mt.end():close], mt.end(), multi=decl_macros[mname]):
                out.append((name, line, "macro"))
    return out


def single_home_check(m, ctx):
    """BD-0012.1 test 11 & BD-0012.5 test 11 (CV-14): every workspace member's `src/` is scanned;
    each round-4 shared reference must be declared exactly once in frr-core/src/key.rs, and each
    BD-0012.5 shared id/scalar must be declared exactly once in frr-core/src/ids.rs."""
    ws = m.get("workspace")
    manifest = os.path.join(ws, "Cargo.toml") if ws else None
    if not manifest or not os.path.isfile(manifest):
        ctx["single_home"] = {"checked": False, "why": "no workspace Cargo.toml"}
        return []
    base = os.path.realpath(ws)
    if base not in _SINGLE_HOME_CACHE:
        ok, meta, err = _run_cargo_metadata(["--no-deps", "--manifest-path", manifest], ws)
        if not ok:
            raise ParseError(f"shared-reference single home: cargo metadata --no-deps failed: {short(err, 300)}")
        ids = set(meta.get("workspace_members", []))
        members = sorted((p["name"], os.path.dirname(os.path.realpath(p["manifest_path"])))
                         for p in meta.get("packages", []) if p["id"] in ids)
        homes = [d for n, d in members if n == SINGLE_HOME_PACKAGE]
        if not homes:
            _SINGLE_HOME_CACHE[base] = ([], {"checked": False, "members": len(members),
                                             "why": f"{SINGLE_HOME_PACKAGE} is not a workspace member"})
        else:
            key_home = os.path.join(homes[0], SINGLE_HOME_FILE)
            ids_home = os.path.join(homes[0], IDS_HOME_FILE)
            key_home_rel = os.path.relpath(key_home, base)
            ids_home_rel = os.path.relpath(ids_home, base)
            has_ids_home = os.path.isfile(ids_home)
            gauge_names = tuple(n for _, ns in GAUGE_WIRE_HOMES for n in ns)
            service_names = tuple(n for _, ns in SERVICE_KEY_HOMES for n in ns)
            de_names = tuple(n for _, ns in DECISION_EXPOSURE_HOMES for n in ns)
            watched = (set(ROUND4_SHARED_REFS) | set(IDS_SHARED_SCALARS) | set(gauge_names) | set(service_names)
                       | set(de_names) | {n for _, _, ns in AUTHORITY_HOMES for n in ns})
            found, files, macros = {n: [] for n in watched}, 0, {}
            for _, d in members:
                src = os.path.join(d, "src")
                for dirpath, dirnames, names in os.walk(src):
                    dirnames.sort()
                    for f in sorted(x for x in names if x.endswith(".rs")):
                        p, files = os.path.join(dirpath, f), files + 1
                        rel = os.path.relpath(p, base)
                        inherited = {}
                        for around in reversed(list(_enclosing_modules(src, p))):
                            if around not in macros:
                                with open(around, encoding="utf-8") as fh:
                                    macros[around] = _declaring_macros(_rust_blanked(fh.read()))
                            inherited.update(macros[around])
                        with open(p, encoding="utf-8") as fh:
                            for name, line, kind in rust_declarations(fh.read(), inherited):
                                if name in found and (name, rel, kind) not in SINGLE_HOME_EXEMPTIONS:
                                    found[name].append((rel, line))
            viol = []
            for name in ROUND4_SHARED_REFS:
                at = found[name]
                n_home = sum(p == key_home_rel for p, _ in at)
                if n_home != 1 or len(at) != 1:
                    where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
                    viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {key_home_rel}; "
                                        f"a shared reference has one home (CV-14): {where}"))
            if has_ids_home:
                for name in IDS_SHARED_SCALARS:
                    at = found[name]
                    n_home = sum(p == ids_home_rel for p, _ in at)
                    if n_home != 1 or len(at) != 1:
                        where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
                        viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {ids_home_rel}; "
                                            f"a shared id/scalar has one home (CV-14): {where}"))
                ids_stats = {
                    "checked": True, "home": ids_home_rel, "names": len(IDS_SHARED_SCALARS),
                    "declared_once_at_home": sum(
                        len(found[n]) == 1 and found[n][0][0] == ids_home_rel for n in IDS_SHARED_SCALARS),
                }
            else:
                for name in IDS_SHARED_SCALARS:
                    at = found[name]
                    if at:
                        where = ", ".join(f"{p}:{line}" for p, line in at)
                        viol.append(V(name, f"declared {len(at)} time(s), 0 in {ids_home_rel}; "
                                            f"a shared id/scalar has one home (CV-14): {where}"))
                ids_stats = {"checked": False, "home": ids_home_rel, "why": f"{ids_home_rel} not present"}
            gw_all_present, gw_checked_names, gw_at_home, gw_homes = True, 0, 0, {}
            for rel_in_core, gw_names in GAUGE_WIRE_HOMES:
                gw_abs = os.path.join(homes[0], rel_in_core)
                gw_rel = os.path.relpath(gw_abs, base)
                if os.path.isfile(gw_abs):
                    gw_checked_names += len(gw_names)
                    local_ok = 0
                    for name in gw_names:
                        at = found[name]
                        n_home = sum(p == gw_rel for p, _ in at)
                        if n_home != 1 or len(at) != 1:
                            where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
                            viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {gw_rel}; "
                                                f"a shared gauge wire value has one home (CV-14): {where}"))
                        else:
                            local_ok += 1
                    gw_at_home += local_ok
                    gw_homes[gw_rel] = {"checked": True, "names": len(gw_names), "declared_once_at_home": local_ok}
                else:
                    gw_all_present = False
                    for name in gw_names:
                        at = found[name]
                        if at:
                            where = ", ".join(f"{p}:{line}" for p, line in at)
                            viol.append(V(name, f"declared {len(at)} time(s), 0 in {gw_rel}; "
                                                f"a shared gauge wire value has one home (CV-14): {where}"))
                    gw_homes[gw_rel] = {"checked": False, "why": f"{gw_rel} not present"}
            svc_all_present, svc_checked_names, svc_at_home, svc_homes = True, 0, 0, {}
            for rel_in_core, svc_names in SERVICE_KEY_HOMES:
                svc_abs = os.path.join(homes[0], rel_in_core)
                svc_rel = os.path.relpath(svc_abs, base)
                if os.path.isfile(svc_abs):
                    svc_checked_names += len(svc_names)
                    local_ok = 0
                    for name in svc_names:
                        at = found[name]
                        n_home = sum(p == svc_rel for p, _ in at)
                        if n_home != 1 or len(at) != 1:
                            where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
                            viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {svc_rel}; "
                                                f"a shared service/yard type has one home (CV-14, CX-x2-05): {where}"))
                        else:
                            local_ok += 1
                    svc_at_home += local_ok
                    svc_homes[svc_rel] = {"checked": True, "names": len(svc_names), "declared_once_at_home": local_ok}
                else:
                    svc_all_present = False
                    for name in svc_names:
                        at = found[name]
                        if at:
                            where = ", ".join(f"{p}:{line}" for p, line in at)
                            viol.append(V(name, f"declared {len(at)} time(s), 0 in {svc_rel}; "
                                                f"a shared service/yard type has one home (CV-14, CX-x2-05): {where}"))
                    svc_homes[svc_rel] = {"checked": False, "why": f"{svc_rel} not present"}
            # Names the BD-0012.5 ids check already reports are counted here but not reported twice.
            de_reported_elsewhere = set(IDS_SHARED_SCALARS) if has_ids_home else set()
            de_all_present, de_at_home, de_homes = True, 0, {}
            for rel_in_core, names_here in DECISION_EXPOSURE_HOMES:
                de_abs = os.path.join(homes[0], rel_in_core)
                de_rel = os.path.relpath(de_abs, base)
                present = os.path.isfile(de_abs)
                de_all_present &= present
                local_ok = 0
                for name in names_here:
                    at = found[name]
                    n_home = sum(p == de_rel for p, _ in at)
                    if n_home == 1 and len(at) == 1:
                        local_ok += 1
                    elif (present or at) and name not in de_reported_elsewhere:
                        where = ", ".join(f"{p}:{line}" for p, line in at) or "nowhere"
                        viol.append(V(name, f"declared {len(at)} time(s), {n_home} in {de_rel}; a shared "
                                            f"decision/exposure declaration has one home (BDX-0012, CV-14): {where}"))
                de_at_home += local_ok
                de_homes[de_rel] = {"checked": present, "names": len(names_here), "declared_once_at_home": local_ok}
            authority = _authority_homes(base, members, found, viol)
            _SINGLE_HOME_CACHE[base] = (viol, {
                "authority": authority,
                "checked": True, "home": key_home_rel, "names": len(ROUND4_SHARED_REFS), "members": len(members),
                "files": files, "declared_once_at_home": sum(
                    len(found[n]) == 1 and found[n][0][0] == key_home_rel for n in ROUND4_SHARED_REFS),
                "ids": ids_stats,
                "gauge_wire": {
                    "checked": gw_all_present,
                    "names": len(gauge_names),
                    "checked_names": gw_checked_names,
                    "declared_once_at_home": gw_at_home,
                    "homes": gw_homes,
                },
                "service": {
                    "checked": svc_all_present,
                    "names": len(service_names),
                    "checked_names": svc_checked_names,
                    "declared_once_at_home": svc_at_home,
                    "homes": svc_homes,
                },
                "decision_exposure": {
                    "checked": de_all_present,
                    "names": len(de_names),
                    "declared_once_at_home": de_at_home,
                    "homes": de_homes,
                }})
    viol, stats = _SINGLE_HOME_CACHE[base]
    ctx["single_home"] = dict(stats)
    return list(viol)


# ---------------------------------------------------------------- KILL-MAT-2: no upstream on the main ladder (BD-0061)
# §19.11 KILL-MAT-2 (was B6 KILL-UPSTREAM-CRITPATH), §43.5, §43.13: no W0–M2 main-ladder deliverable may depend on
# an upstream frankensim landing, the external validator run or a linked oracle. Rail Mill's parallel lane (WP-45,
# "M1–M2 (non-blocking)") may use the validator as a Tool; WP-53 is its M3 terminal.
#   Plan (seed graph): every W0–M2 bead outside the optional WPs, and each of its direct blockers, has an acceptance
#   that requires none of the three. Filing an ask (BD-0239, M3) is not waiting on its landing.
#   Tracker (the live `br` export beside the plan, or --tracker): no W0–M2 main-ladder issue is blocked by a WP-45 or
#   WP-53 issue, and the transitive blocker closures of BD-0068, BD-0176 and BD-0224 hold none. Rule 4 already holds
#   the plan's exit closures free of every optional WP, so the structural half reads the tracker, which can gain
#   edges the plan never had.
NO_UPSTREAM_RULE = "plan-check/no-upstream-critpath"
NO_UPSTREAM_TITLE = ("KILL-MAT-2: no W0–M2 main-ladder bead waits on an upstream frankensim landing, the external "
                     "validator run or a linked oracle")
NO_UPSTREAM_KILL = "KILL-MAT-2"
RAIL_MILL_WPS = (45, 53)
MAIN_EXITS = (68, 176, 224)
UPSTREAM_ACC = (
    (re.compile(r"\bFD-FSIM-[A-Z0-9]+-\d+\b[^.;]*?\b(?:lands?|landed|accepted)\b", re.I),
     "an upstream FD-FSIM ask landing or accepted"),
    (re.compile(r"\b(?:tool run|validator run|external validator|matdb-pack|matdb-catalog)\b[^.;]*?\b(?:succeeds|"
                r"passes|is green|completes)\b", re.I), "a successful upstream tool or validator run"),
    (re.compile(r"\blinked (?:frankensim )?oracle\b", re.I), "a linked oracle"),
)


def upstream_need(acc):
    """The first upstream requirement an acceptance states, as (what, quote), or None."""
    for rx, what in UPSTREAM_ACC:
        hit = rx.search(acc or "")
        if hit:
            return what, hit.group(0)
    return None


def default_tracker(workspace):
    return os.path.join(workspace, ".beads", "issues.jsonl") if workspace else None


def tracker_path(m):
    # Set by the plain check and the corpus clean run only; selftest plants never read the live tracker.
    t = m.get("tracker")
    return t if t and os.path.isfile(t) else None


def no_upstream_check(m, ctx):
    out, opt = [], optional_wps(m)
    main = sorted(n for n, b in m["bead"].items() if b["wp"] not in opt and bead_milestone(m, n) <= 2)
    for n in main:
        b = m["bead"][n]
        need = upstream_need(b["acc"])
        if need:
            out.append({**V(f"BD-{n:04d}", f"{NO_UPSTREAM_KILL}: M{bead_milestone(m, n)} main-ladder acceptance "
                            f"requires {need[0]}: {need[1]!r}"), "kill": NO_UPSTREAM_KILL, "path": [f"BD-{n:04d}"]})
        for p in sorted(b["deps"]):
            need = upstream_need(m["bead"][p]["acc"]) if p in m["bead"] else None
            if need:
                out.append({**V(f"BD-{n:04d}", f"{NO_UPSTREAM_KILL}: blocker BD-{p:04d}'s acceptance requires "
                                f"{need[0]}: {need[1]!r}"), "kill": NO_UPSTREAM_KILL,
                            "path": [f"BD-{n:04d}", f"BD-{p:04d}"]})
    stats = {"plan_beads_checked": len(main), "tracker": None, "tracker_issues_checked": 0}
    t = tracker_path(m)
    if t:
        issues = read_export(t)
        ref = {x["id"]: (x.get("external_ref") or "").removeprefix("frr:") for x in issues}
        labels = {x["id"]: set(x.get("labels") or []) for x in issues}
        wp = {i: next((int(lb[6:]) for lb in ls if re.fullmatch(r"wp:WP-\d+", lb)), None) for i, ls in labels.items()}
        ms = {i: next((lb[3:] for lb in ls if lb.startswith("ms:")), None) for i, ls in labels.items()}
        blockers = {x["id"]: sorted(deps_of(x, "blocks")) for x in issues}
        rail = {i for i, w in wp.items() if w in RAIL_MILL_WPS}
        name = lambda i: ref.get(i) or i  # noqa: E731
        early = {i for i, s in ms.items() if s in ("W0", "M0", "M1", "M2") and wp[i] not in opt}
        for i in sorted(early):
            for p in blockers.get(i, []):
                if p in rail:
                    out.append({**V(name(i), f"{NO_UPSTREAM_KILL}: tracker issue {i} ({ms[i]}) is blocked by Rail "
                                    f"Mill issue {p} ({name(p)}, WP-{wp[p]:02d})"), "kill": NO_UPSTREAM_KILL,
                                "path": [name(i), name(p)]})
        by_ref = {v: k for k, v in ref.items() if v}
        for e in MAIN_EXITS:
            root = by_ref.get(f"BD-{e:04d}")
            if not root:
                continue
            parent, seen, q = {}, {root}, [root]
            while q:
                cur = q.pop(0)
                for p in blockers.get(cur, []):
                    if p in seen:
                        continue
                    seen.add(p)
                    parent[p] = cur
                    q.append(p)
                    if p in rail:
                        path, k = [p], p
                        while k in parent:
                            k = parent[k]
                            path.append(k)
                        path = [name(x) for x in reversed(path)]
                        out.append({**V(f"BD-{e:04d}", f"{NO_UPSTREAM_KILL}: exit review's blocker closure in the "
                                        f"tracker holds Rail Mill {name(p)} (WP-{wp[p]:02d}): "
                                        + " ← ".join(path)), "kill": NO_UPSTREAM_KILL, "path": path})
        stats.update(tracker=os.path.relpath(t, m.get("workspace") or "."), tracker_issues_checked=len(issues),
                     tracker_main_ladder=len(early))
    ctx["no_upstream"] = stats
    return out


RULES = {
    1: ("R1", "every predecessor exists and the graph has no cycle", rule1),
    2: ("R1", "WP-01 and BD-0001 are the only roots and reach everything", rule2),
    3: ("R2", "the only WP sinks are the named main-ladder sink and branch terminals", rule3),
    4: ("R3", "no exit review has an optional-branch ancestor; the main ladder is feasible without branches", rule4),
    5: ("R13/R22", "producers are scheduled no later than consumers and inside their WP's milestone span", rule5),
    6: ("R5", "each direct WP edge has a direct bead edge or a named advisory disposition (ID-55)", rule6),
    7: ("R6", "each §45.1 map producer appears in its consumer's Depends-on cell", rule7),
    17: ("R2", "the only bead leaves are the M6 exit and the branch-terminal gate beads", rule17),
    18: ("I1", "every crate and module named in §44.1 has exactly one owning WP", rule18),
    19: ("R4", "every bead's predecessors lie in its WP or an ancestor WP", rule19),
    29: ("R31", "the §44.3 listing, levels and stated chain match §44.2", rule29),
    30: ("R32", "§45.7's latest column states the computed counts", rule30),
    31: ("R33", "the stated next free bead number is the highest bead number plus one", rule31),
    32: ("R34", "each \"Mk for BD-nnnn\" names a bead of that WP in the Mk table", rule32),
    8: ("R8/R19", "rule (a): a PO's verification-input producers are in its prover's closure", rule8),
    9: ("R7", "rule (b): every gate a WP's Gates-closed cell lists is filed by a gate bead of that WP", rule9),
    10: ("R10/R18", "rule (c): a gate's filers see its owner row's POs and checks in their closure", rule10),
    11: ("R11", "every defined PO is proved and every proved PO is defined", rule11),
    12: ("R12", "rule (d): producers a bead's acceptance names are in its closure, never downstream", rule12),
    13: ("R13/R21", "milestone windows inside a §45 table, and each dated checkpoint's filer available by its "
         "cutoff", rule13),
    14: ("R14", "the §40.3 and §42.2 index rows match owner rows, filing beads and one row per ID", rule14),
    15: ("R16/R23", "tombstoned and App. B.5 old IDs appear outside the historical records only in a was-note",
         rule15),
    16: ("R15", "every type a Rust block uses is defined in the plan (opaque newtypes counted separately)", rule16),
    24: ("R28", "the in-plan producer map's rows name producers in their consumer's closure and existing builders",
         rule24),
    25: ("R29", "every module and registry owner prose or an acceptance names has a builder", rule25),
    20: ("R17", "§43.6's M1 exit list equals the gates M1 gate beads in the M1 review's closure file", rule20),
    22: ("R20", "every acceptance states a checkable criterion (terse task rows are reported)", rule22),
    23: ("R25", "a decision-kind dated filer waits only on evidence eligible at its cutoff", rule23),
    26: ("R26", "every exit list's gates are filed in that review's closure; every timed GATE row has a filer",
         rule26),
    27: ("R27", "a §40.3 When cell agrees with its filers' milestones", rule27),
    28: ("R30", "every gate bead's acceptance states a decision", rule28),
    21: ("R24", "the seed's identity map is one-to-one and a tracker export reproduces its fields and blocking edges", rule21),
    33: ("R35", "source coverage: §11.4's coverage rows, parser list, owner rows and App. J sources", rule33),
    34: ("R36", "parser-free synthetic loop: bead closure and crate normal+build closure exclude parsers and ledger",
         rule34),
    35: ("R37", "DR counterexample suite (§39.5): counterexample, control, mutant, M0/M1 bead in BD-0348 closure",
         rule35),
    36: ("R38", "one Rust definition per shared-vocabulary type across all parts, with a §35.1 home", rule36),
    37: ("R39", "derivative text matches its owner: retired phrases absent from §43/App. D and P-13 fixtures present",
         rule37),
    38: ("R40", "no edge touching a milestone exception runs from a later milestone into an earlier one", rule38),
}


def run(m):
    """(violations, reported, ctx): violations carry their rule name; reported items never fail."""
    ctx = {"reported": []}
    viol = []
    for n in sorted(RULES):
        alias, title, fn = RULES[n]
        for v in fn(m, ctx):
            viol.append({"rule": f"plan-check/rule-{n}", "alias": alias, "title": title, **v})
    for v in single_home_check(m, ctx):
        viol.append({"rule": SINGLE_HOME_RULE, "alias": "CV-14", "title": SINGLE_HOME_TITLE, **v})
    for v in no_upstream_check(m, ctx):
        viol.append({"rule": NO_UPSTREAM_RULE, "alias": NO_UPSTREAM_KILL, "title": NO_UPSTREAM_TITLE, **v})
    return viol, ctx["reported"], ctx


def facts(m, ctx):
    d = derived(m)
    g, bg = wp_graph(m), bead_graph(m)
    s, bs = succ_of(g), succ_of(bg)
    return {
        "wps": len(g), "wp_edges": sum(len(v) for v in g.values()), "advisory": sorted(
            f"WP-{p:02d} -> WP-{n:02d}" for p, n in advisory_edges(m)),
        "beads": len(bg), "bead_edges": sum(len(v) for v in bg.values()),
        "wp_roots": [f"WP-{n:02d}" for n in sorted(g) if not g[n] & set(g)],
        "bead_roots": [f"BD-{n:04d}" for n in sorted(bg) if not bg[n] & set(bg)],
        "wp_sinks": [f"WP-{n:02d}" for n in sorted(g) if not s[n]],
        "bead_leaves": [f"BD-{n:04d}" for n in sorted(bg) if not bs[n]],
        "types": d["facts"]["Type: task / test / gate / doc / spike"],
        "priorities": d["facts"]["Priority: P0 / P1 / P2"],
        "wp_levels": max(d["levels"].values()) if d["levels"] else None, "wp_chain": d["chain"],
        "bead_chain": int(d["facts"]["Longest bead chain"]) if d["facts"]["Longest bead chain"] else None,
        "next_free": f"BD-{d['next_free']:04d}", "map_rows": len(m["map"]), "owned": ctx.get("owned"),
        "multi_milestone_wps": ctx.get("multi_milestone_wps"), "exceptions": ctx.get("exceptions"),
        "exception_beads": ctx.get("exception_beads"), "rule4_reduced": ctx.get("rule4_reduced"),
        "denylist": ctx.get("denylist"), "rust_blocks": len(m["rust"]),
        "opaque_by_part": {k: len(v) for k, v in ctx.get("opaque", {}).items()},
        "evidence": {"verification_map": ctx.get("rule8"), "gate_check_pairs": ctx.get("rule10_pairs"),
                     "pos": ctx.get("rule11"), "acceptance_producer_pairs": ctx.get("rule12_pairs"),
                     "producer_map": ctx.get("rule24"), "named_modules": ctx.get("rule25"),
                     "source_coverage": ctx.get("rule33")},
        "timing": {"calendar": {("Week 0" if k == "W0" else "M-P" if k == M_P else f"M{k}"):
                                ([v[0].isoformat(), v[1].isoformat()] if v else None)
                                for k, v in m["cal"].items()},
                   "dated_cells": ctx.get("rule13"), "register": ctx.get("rule14"), "m1_exit": ctx.get("rule20"),
                   "acceptance": ctx.get("rule22"), "dated_pairs": ctx.get("rule23"),
                   "exit_sets": ctx.get("rule26"), "timed_rows": ctx.get("rule27"),
                   "gate_beads": ctx.get("rule28")},
        "seed": ctx.get("rule21"),
        "single_home": ctx.get("single_home"),
        "no_upstream": ctx.get("no_upstream"),
        "r7": {"rule34": ctx.get("rule34"), "rule35": ctx.get("rule35"), "rule36": ctx.get("rule36"),
               "rule37": ctx.get("rule37")},
    }


# ---------------------------------------------------------------- plants (--selftest)


def text_plant(prefix, old, new):
    """Replace `old` once on the one line that starts with `prefix`."""
    def f(text):
        lines = text.split("\n")
        hits = [i for i, l in enumerate(lines) if l.startswith(prefix) and old in l]
        if len(hits) != 1:
            raise ParseError(f"plant line {prefix!r} with {old!r} occurs {len(hits)} times")
        lines[hits[0]] = lines[hits[0]].replace(old, new, 1)
        return "\n".join(lines)
    return f


def add_dep(c, p):
    def f(m):
        m["bead"][c]["deps"].add(p)
    return f


def wp_owned(m, w):
    return sorted(n for n, b in m["bead"].items() if b["wp"] == w)


def p_second_root(m):
    m["bead"][5]["deps"] = set()


def p_orphan_wp(m):
    n = max(m["wp"]) + 1
    m["wp"][n] = {"line": 0, "title": "planted orphan", "crates": "", "ms": "M6", "dep": f"WP-{max(m['wp'])}",
                  "gates": "", "deps": {max(m["wp"])}, "advisory": set(), "span": {6}, "base": {6}, "exc": {}}


def p_exit_branch_ancestor(m):
    # WP-46 (M2 exit) gains the optional WP-45 as a predecessor, with a direct bead edge into its exit review.
    m["wp"][46]["deps"].add(45)
    m["bead"][224]["deps"].add(min(n for n in wp_owned(m, 45) if m["bead"][n]["table"] <= 2))


def p_consumer_earlier_table(m):
    bg, memo = bead_graph(m), {}
    for w in sorted(m["wp"]):
        early = [n for n in wp_owned(m, w) if m["bead"][n]["table"] == 0]
        late = [n for n in wp_owned(m, w) if m["bead"][n]["table"] == 1]
        for c in early:
            for p in late:
                if c not in ancestors(bg, p, memo) and p not in m["bead"][c]["deps"] and c not in exc_beads(m) \
                        and p not in exc_beads(m):
                    m["bead"][c]["deps"].add(p)
                    return
    raise ParseError("no WP with an M0 and an M1 bead for the rule-5 plant")


def exc_beads(m):
    return {x for w in m["wp"].values() for x in w["exc"]}


def p_bd0001_in_m2(m):
    m["bead"][1]["table"] = 2


def p_missing_mapped_edge(m):
    # A new WP edge WP-02 -> WP-05 with no bead edge (WP-02 is not an ancestor of WP-05).
    m["wp"][5]["deps"].add(2)


def p_advisory_as_blocker(m):
    (p, w), = advisory_edges(m)
    bg, memo = bead_graph(m), {}
    for c in wp_owned(m, w):
        for x in wp_owned(m, p):
            if c not in ancestors(bg, x, memo) and m["bead"][x]["table"] <= m["bead"][c]["table"] \
                    and c not in exc_beads(m) and x not in exc_beads(m):
                m["bead"][c]["deps"].add(x)
                return
    raise ParseError("no bead pair for the advisory plant")


def p_map_producer_missing(m):
    bg = bead_graph(m)
    s = succ_of(bg)
    for row in m["map"]:
        for c, p in row["pairs"]:
            b = m["bead"].get(c)
            if b is None or p not in b["deps"] or len(b["deps"]) < 2 or len(s[p]) < 2:
                continue
            wc, wpp = b["wp"], m["bead"][p]["wp"]
            other = [(x, y) for x in wp_owned(m, wc) for y in m["bead"][x]["deps"]
                     if (x, y) != (c, p) and y in m["bead"] and m["bead"][y]["wp"] == wpp]
            if wc == wpp or other:
                b["deps"].discard(p)
                return
    raise ParseError("no removable map edge for the rule-7 plant")


def p_dangling_bead(m):
    n = max(m["bead"]) + 1
    m["bead"][n] = {"line": 0, "title": "planted dangling bead", "wp": 1, "type": "task", "pri": "P0",
                    "deps": {1}, "acc": "", "table": 0}


def p_two_owners(m):
    name = sorted(k for k, v in m["owners"].items() if len(v) == 1 and v[0] != 2)[0]
    m["owners"][name].append(2)


def p_wp_without_beads(m):
    # A new WP-68 between WP-01 and WP-02 that owns no bead yet: its edges are reported, nothing fails.
    n = max(m["wp"]) + 1
    m["wp"][n] = {"line": 0, "title": "planted WP without beads", "crates": "", "ms": "Week 0", "dep": "WP-01",
                  "gates": "", "deps": {1}, "advisory": set(), "span": {0}, "base": {0}, "exc": {}}
    m["wp"][2]["deps"].add(n)


def p_non_ancestor_dep(m):
    # BD-0002 (WP-01) depends on a WP-02 bead; WP-02 is not an ancestor of WP-01.
    m["bead"][2]["deps"].add(min(wp_owned(m, 2)))


PLANT_LINE = "The planted row cites {} as current."
PLANT_RUST = "```rust\npub struct PlantedShape {{\n    pub field: {},\n}}\n```"


def after_heading(text, heading="## 2. Bets"):
    """Insert a paragraph after the one heading line that starts with `heading`."""
    def f(t):
        lines = t.split("\n")
        hits = [i for i, l in enumerate(lines) if l.startswith(heading)]
        if len(hits) != 1:
            raise ParseError(f"plant heading {heading!r} occurs {len(hits)} times")
        lines[hits[0] + 1:hits[0] + 1] = ["", text]
        return "\n".join(lines)
    return f


def at_line(prefix, edit):
    """Apply `edit(line) -> text` to the one line that starts with `prefix`."""
    def f(t):
        lines = t.split("\n")
        hits = [i for i, l in enumerate(lines) if l.startswith(prefix)]
        if len(hits) != 1:
            raise ParseError(f"plant line {prefix!r} occurs {len(hits)} times")
        lines[hits[0]] = edit(lines[hits[0]])
        return "\n".join(lines)
    return f


def insert_after(prefix, text):
    return at_line(prefix, lambda l: l + "\n" + text)


def drop_line(prefix):
    return at_line(prefix, lambda l: "")


def edit_acc(n, old, new):
    def f(m):
        acc = m["bead"][n]["acc"]
        if old not in acc:
            raise ParseError(f"plant: {old!r} not in BD-{n:04d}'s acceptance")
        m["bead"][n]["acc"] = acc.replace(old, new, 1)
    return f


def model_chain(*edits):
    def f(m):
        for e in edits:
            e(m)
    return f


def p_bd0157_without_bd0090(m):
    # The round-3 state of PO-YC-8: its prover BD-0157 without the Rule Book fixture producer BD-0090. r4 added the
    # edge together with the WP-17 -> WP-29 edge and the §45.1 map row that exist only for it, so all three go;
    # the bare edge removal is also caught by rules 6 and 7.
    m["bead"][157]["deps"].discard(90)
    m["map"] = [r for r in m["map"] if r["pairs"] != [(157, 90)]]
    m["wp"][29]["deps"].discard(17)


def p_gate_kern3_without_po_kern19(m):
    # the round-2 state: PO-KERN-19's prover is not in the closure of GATE-KERN-3's filer BD-0119
    edit_acc(113, "PO-KERN-19, ", "")(m)
    g = bead_graph(m)
    clos = ancestors(g, 119, {}) | {119}
    n = min(x for x, b in m["bead"].items() if x not in clos and b["type"] == "test" and "Proves " in b["acc"])
    edit_acc(n, "Proves ", "Proves PO-KERN-19, ")(m)


def runner_outside(m):
    """Move T-KERN-1's run from BD-0118 to the first M2 bead outside BD-0120's closure; return that bead."""
    g = bead_graph(m)
    clos = ancestors(g, 120, {}) | {120}
    r = min(x for x, b in m["bead"].items() if x not in clos and b["table"] == 2)
    for k in ("title", "acc"):
        m["bead"][118][k] = re.sub(r"T-KERN-1(?![0-9A-Za-z])", "T-KERN-one", m["bead"][118][k])
    m["bead"][r]["acc"] += " Runs T-KERN-1."
    return r


def p_gate_kern1_without_t_kern1(m):
    # GATE-KERN-1's M1 filer BD-0120 without BD-0118's T-KERN-1 run in its closure
    runner_outside(m)


def p_dated_filer(days):
    """BD-0120 becomes a dated filer whose cutoff is `days` after its moved runner's availability."""
    def f(m):
        r = runner_outside(m)
        cut = date.fromordinal(avail(m, r).toordinal() + days)
        m["bead"][120]["acc"] = f"File by {cut.isoformat()}. " + m["bead"][120]["acc"]
    return f


def p_gates_closed_without_filer(m):
    m["wp"][1]["gates"] += ", GATE-PLANTED-1"


ECON3_ROW = "| GATE-ECON-3 (was B5 GATE-DEMAND-01, amended) | FAF rail-share"  # D7's owner row
KILL_FA2_ROW = "| KILL-FA-2 (was B5 KILL-FA-1, MXN half)"  # §40.3.5
PLANTED_TIMING_ROW = "| GATE-PLANTED-TIMING | §18 | Before M1 | BD-0099 | INT | Register-owned (planted) |"
ROUND3_BD0193 = ("Independent delivery (GATE-KERN-9) and T1 performance (GATE-KERN-8) receipts filed. "
                 "Measured T1 cost compared with both ID-33 targets (2 µs floor, 1.1 µs target); campaigns "
                 "budgeted from the tested profile, with the 72-minute projection used only where the floor "
                 "was demonstrated")


def p_later_window_producer(m):
    """An M3 bead consuming a later-window bead of the same §45 table (neither an exception bead; the producer is
    neither a leaf nor in a sink or branch-terminal WP): the WP edge and the bead edge are added together, so only
    the window order is wrong."""
    B, exc = m["bead"], exc_beads(m)
    ms = {n: bead_milestone(m, n) for n in B}
    wg, wm, bg, bm = wp_graph(m), {}, bead_graph(m), {}
    used = {p for b in B.values() for p in b["deps"]}
    wused = {p for w in m["wp"].values() for p in w["deps"]}
    for c in sorted(B):
        for p in sorted(B):
            wc, wp = B[c]["wp"], B[p]["wp"]
            if B[c]["table"] == B[p]["table"] == 3 and not {c, p} & exc and ms[c] == 3 and 3 < ms[p] < M_P \
                    and p in used and wp in wused and wc != wp and wc not in ancestors(wg, wp, wm) \
                    and c not in ancestors(bg, p, bm) and wp not in m["terminals"]:
                m["wp"][wc]["deps"].add(wp)
                B[c]["deps"].add(p)
                return
    raise ParseError("no M3/M4+ bead pair for the rule-13 plant")


def p_mxn_on_bd0255(m):
    # r3: KILL-FA-2's month-12 MXN disposition filed by BD-0255 (GATE-FA-3, M5), which waits on the M4 exit
    m["bead"][275]["title"] = m["bead"][275]["title"].replace("KILL-FA-2, ", "")
    m["bead"][255]["title"] += ", KILL-FA-2"
    m["bead"][255]["acc"] += " File by 2027-11-30 the KILL-FA-2 MXN disposition."


def set_acc(n, text, keep_runs=False):
    """Replace a bead's acceptance; `keep_runs` keeps the T/TA/FX checks it names (rule 10's runner evidence)."""
    def f(m):
        runs = sorted(set(EVID.findall(m["bead"][n]["acc"])))
        m["bead"][n]["acc"] = text + (f" Runs {', '.join(runs)}." if keep_runs and runs else "")
    return f


def p_bd0292_waits_on_bd0276(m):
    # KILL-AUTH-SHADOW's month-18 disposition waiting on the first Shortline-1 campaign (r5's planted wait)
    B, wg = m["bead"], wp_graph(m)
    B[292]["deps"].add(276)
    if B[276]["wp"] not in ancestors(wg, B[292]["wp"], {}):
        m["wp"][B[292]["wp"]]["deps"].add(B[276]["wp"])


def in_section(heading, prefix, text):
    """Insert a line after the first line starting with `prefix` below the heading line starting with `heading`."""
    def f(t):
        lines = t.split("\n")
        hs = [i for i, l in enumerate(lines) if l.startswith(heading)]
        if len(hs) != 1:
            raise ParseError(f"plant heading {heading!r} occurs {len(hs)} times")
        i = next((j for j in range(hs[0] + 1, len(lines)) if lines[j].startswith(prefix)), None)
        if i is None:
            raise ParseError(f"plant line {prefix!r} not under {heading!r}")
        lines.insert(i + 1, text)
        return "\n".join(lines)
    return f


def p_planted_timing_filer(m):
    m["bead"][99]["title"] += ", GATE-PLANTED-TIMING"


HISTORY_ONLY = ('Records reviewed (r4; was "each record must pass against its owner row"). Was (round 3) "fails on any '
                'drift".')


def p_no_path(c, p):
    """Cut every edge into `p` from `c`'s closure (r6b: GATE-YC-HOLD-02 filed with no EIS interpreter)."""
    def f(m):
        g = bead_graph(m)
        for x in ancestors(g, c, {}) | {c}:
            m["bead"][x]["deps"].discard(p)
        if p in ancestors(bead_graph(m), c, {}):
            raise ParseError(f"plant: BD-{c:04d} still reaches BD-{p:04d}")
    return f


def chain(*edits):
    def f(t):
        for e in edits:
            t = e(t)
        return t
    return f


# What a plant that must fail nothing still has to show (that the planted text was seen, not skipped).
def tracker_plant(f):
    def medit(m):
        m["tracker_plant"] = f
    return medit


def first_edge(export):
    by = {t["id"]: t for t in export}
    t = next(t for t in export if deps_of(t, "blocks"))
    return t, by[deps_of(t, "blocks")[0]]


def t_reversed(export):
    c, p = first_edge(export)
    c["dependencies"] = [d for d in c["dependencies"] if d["depends_on_id"] != p["id"]]
    p["dependencies"].append({"issue_id": p["id"], "depends_on_id": c["id"], "type": "blocks"})


def t_duplicate_ref(export):
    export.append(dict(export[0], id="mem-dup", dependencies=[]))


def t_advisory(export):
    of = lambda w: next(t for t in export if f"wp:{w}" in t["labels"])
    c, p = of("WP-37"), of("WP-36")
    c["dependencies"].append({"issue_id": c["id"], "depends_on_id": p["id"], "type": "blocks"})


def t_interrupted(export):
    for t in export[len(export) // 2:]:
        t["dependencies"] = []


NO_FAIL = {
    "no_upstream_fd_filing_allowed": ("filing is not landing", lambda rep, ctx: ctx.get("no_upstream", {}).get(
        "plan_beads_checked", 0) > 0),
    "reported_wp_without_beads": ("reported only", lambda rep, ctx: any(r["rule"] == "plan-check/rule-6" for r in rep)),
    "rule15_was_note_allowed": ("was-note exempt", lambda rep, ctx: any(
        "planted" in l for l in ctx["rule15_exempt_lines"])),
    "rule15_historical_section_allowed": ("historical record", lambda rep, ctx: any(
        "planted" in l for l in ctx["rule15_hist_lines"])),
    "rule15_same_id_not_denied": ("not deny-listed", lambda rep, ctx: "OPEN-PLT-1" not in ctx["deny"]),
    "rule16_opaque_counted_separately": ("opaque, counted", lambda rep, ctx: "PlantedFooRef" in ctx["opaque"]["D1"]),
    "rule8_part_claim_uses_part_row": ("drain row only", lambda rep, ctx: (46, "PO-RT-1", "drain") in ctx.get(
        "rule8_checked", [])),
    "rule10_dated_filer_runner_by_cutoff": ("runner by cutoff", lambda rep, ctx: any(
        "dated filer BD-0120" in r["detail"] for r in rep)),
    "rule22_terse_task_reported": ("terse row reported", lambda rep, ctx: any(
        r["rule"] == "plan-check/rule-22" and r["subject"] == "BD-0153" for r in rep)),
    "rule22_criterion_outside_history": ("criterion kept", lambda rep, ctx: 266 not in ctx["rule22_failed"]),
    "rule23_capacity_note_reported": ("capacity note reported", lambda rep, ctx: any(
        r["rule"] == "plan-check/rule-23" and r["subject"] == "GATE-HARN-1" and "BD-0293" in r["detail"]
        for r in rep)),
}


def p_nu_m1_fd_ask(m):
    # An M1 main-ladder bead (WP-24) whose acceptance waits on an upstream frankensim landing.
    m["bead"][126]["acc"] += " It requires FD-FSIM-RAIL-01 to land upstream first."


def p_nu_spike_tool_success(m):
    # BD-0060 (M0 exit closure) made to wait on a successful upstream tool run.
    m["bead"][60]["acc"] += " The frankensim tool run succeeds."


def p_nu_fd_filing(m):
    # Filing an ask is not waiting on its landing (BD-0239's row, at M3, files FD-FSIM-RAIL-01, -04 and -05).
    m["bead"][126]["acc"] += " Files FD-FSIM-RAIL-01 with provenance; its landing is tracked off the ladder."


# name -> (expected rule, text edit or None, model edit or None, regenerate derived statements)
PLANTS = {
    # BD-0061 (KILL-MAT-2): named-rule plants; the tracker half is planted on an export copy by xtask's tests.
    "no_upstream_m1_fd_ask": (NO_UPSTREAM_RULE, None, p_nu_m1_fd_ask, False),
    "no_upstream_spike_tool_success": (NO_UPSTREAM_RULE, None, p_nu_spike_tool_success, False),
    "no_upstream_fd_filing_allowed": (None, None, p_nu_fd_filing, False),
    "rule1_unknown_predecessor": (1, None, add_dep(2, 9999), True),
    "rule1_two_bead_cycle": (1, None, add_dep(2, 3), True),
    "rule2_second_root": (2, None, p_second_root, True),
    "rule3_orphan_wp": (3, None, p_orphan_wp, True),
    "rule4_exit_review_branch_ancestor": (4, None, p_exit_branch_ancestor, True),
    "rule5_consumer_earlier_table": (5, None, p_consumer_earlier_table, True),
    "rule5_bd0001_in_m2": (5, None, p_bd0001_in_m2, True),
    "rule6_missing_mapped_edge": (6, None, p_missing_mapped_edge, True),
    "rule6_advisory_as_blocker": (6, None, p_advisory_as_blocker, True),
    "rule7_map_producer_missing": (7, None, p_map_producer_missing, True),
    "rule17_dangling_bead": (17, None, p_dangling_bead, True),
    "rule18_two_owners": (18, None, p_two_owners, False),
    "rule19_non_ancestor_dep": (19, None, p_non_ancestor_dep, True),
    "reported_wp_without_beads": (None, None, p_wp_without_beads, True),
    "rule29_wp16_without_wp15": (29, text_plant("L9 ", "WP-16 ← 03,15", "WP-16 ← 03"), None, False),
    "rule30_bead_count_999": (30, text_plant("| Beads |", "| Beads | 404 |", "| Beads | 999 |"), None, False),
    "rule31_next_free_bd0001": (31, text_plant("**Beads added after", "the next free number is BD-0405",
                                           "the next free number is BD-0001"),
                                None, False),
    "rule32_wp15_names_bd0296": (32, text_plant("| WP-15 |", "M2 for BD-0291", "M2 for BD-0296"), None, False),
    "rule38_wp66_widened_to_bd0373": (38, text_plant("| WP-66 |", "M3 for BD-0370 and BD-0371",
                                                     "M3 for BD-0370, BD-0371 and BD-0373"), None, False),
    # BD-0003.9: rules 15 and 16 (text plants; nothing derived changes).
    "rule15_tombstone_as_current": (15, after_heading(PLANT_LINE.format("the deadline code (RC-706)")), None, False),
    "rule15_b5_old_id_as_current": (15, after_heading(PLANT_LINE.format("G-NET-BORDER")), None, False),
    "rule15_was_note_allowed": (None, after_heading(PLANT_LINE.format("the deadline code (was RC-706, then "
                                                                       "G-NET-BORDER)")), None, False),
    "rule15_historical_section_allowed": (None, after_heading(PLANT_LINE.format("RC-706 and G-NET-BORDER"),
                                                              "### 40.5 "), None, False),
    "rule15_same_id_not_denied": (None, chain(text_plant("| B1 | OPEN |", "OPEN-NET-1 ← same ID",
                                                         "OPEN-PLT-1 ← same ID · OPEN-NET-1 ← same ID"),
                                              after_heading(PLANT_LINE.format("OPEN-PLT-1"))), None, False),
    "denylist_loaded_from_appendix": (15, chain(text_plant("| RC-521 |", "RC-521 tombstoned → RC-730",
                                                           "RC-521 tombstoned → RC-730; RC-999 tombstoned"),
                                                after_heading(PLANT_LINE.format("RC-999"))), None, False),
    "rule16_undefined_type": (16, after_heading(PLANT_RUST.format("PlantedUndefinedType")), None, False),
    "rule16_opaque_counted_separately": (None, after_heading(PLANT_RUST.format("PlantedFooRef")), None, False),
    "rule16_third_party_needs_admission": (16, after_heading(PLANT_RUST.format("SmolStr")), None, False),
    # BD-0003.7: rules 8–12, 24, 25 and 33.
    "rule8_bd0157_without_bd0090": (8, None, p_bd0157_without_bd0090, True),
    "rule8_part_claim_uses_part_row": (None, text_plant("| PO-RT-1 | part: slice |", "| 0043 |", "| 0080 |"), None,
                                       False),
    "rule8_part_claim_other_row": (8, None, edit_acc(80, "(slice-continuation part", "(drain part"), False),
    "rule9_closed_gate_no_filer": (9, None, p_gates_closed_without_filer, False),
    "rule10_gate_kern3_without_po_kern19": (10, None, p_gate_kern3_without_po_kern19, False),
    "rule10_gate_kern1_without_t_kern1": (10, None, p_gate_kern1_without_t_kern1, False),
    "rule10_dated_filer_runner_by_cutoff": (None, None, p_dated_filer(30), False),
    "rule10_dated_filer_runner_after_cutoff": (10, None, p_dated_filer(-30), False),
    "rule11_undefined_po": (11, None, edit_acc(117, "Proves PO-KERN-2", "Proves PO-PLANT-1, PO-KERN-2"), False),
    "rule12_misplaced_witness": (12, None, edit_acc(95, "", "Its positive schema compilation witness runs the yard "
                                                    "step (`frr_yard::step`). "), False),
    "rule24_bd0095_mapped_to_bd0100": (24, insert_after("| 0106 | 0112 |", "| 0095 | 0100 | planted: BD-0095's "
                                                        "positive schema witness on the yard step (round 2) |"),
                                       None, False),
    "rule25_nobuilder_module": (25, after_heading("Planted: the quote path reads `frr-planted::nobuilder`.",
                                                  "## 22. Tariff"), None, False),
    "rule33_bd0189_no_path_to_bd0324": (33, drop_line("| 0189 | 0324 |"), p_no_path(189, 324), True),
    "rule33_part_a": (33, text_plant("| NARN lines and nodes", "| BD-0032 | GATE-NET-CARRIER",
                                     "| BD-0999 | GATE-NET-CARRIER"), None, False),
    "rule33_part_b": (33, drop_line("| NRWN marker posts"), None, False),
    "rule33_part_c": (33, insert_after(ECON3_ROW, "| GATE-ECON-3 | planted: reads Form 54 | x |"), None, False),
    "rule33_part_d": (33, insert_after(ECON3_ROW, "| GATE-ECON-3 | planted: reads SRC-US-063 microdata | x |"), None,
                      False),
    # BD-0003.8: rules 13, 14, 20, 22, 23 and 26-28.
    "rule13_later_window_producer": (13, None, p_later_window_producer, True),
    "rule13_mxn_disposition_on_bd0255": (13, text_plant(KILL_FA2_ROW, "| BD-0275 |", "| BD-0255 |"), p_mxn_on_bd0255,
                                         False),
    "rule14_wrong_filer_gate_kern3": (14, text_plant("| GATE-KERN-3 (new, C-B2-01", "| BD-0119 |", "| BD-0120 |"),
                                      None, False),
    "rule20_gate_econ7_dropped": (20, text_plant("  - Commercial and finance: GATE-ECON-2, -3, -4 and GATE-ECON-7",
                                                 " and GATE-ECON-7's first disposition (§22; all four",
                                                 " (§22; all three"), None, False),
    "rule22_round3_bd0153": (22, None, set_acc(153, "Verdict is Identified, Partial, Unidentified or Unresolved"),
                             False),
    "rule22_round3_bd0178": (22, None, set_acc(178, "Coupon-scale prediction compared with the reference"), False),
    "rule22_round3_bd0193": (22, None, set_acc(193, ROUND3_BD0193), False),
    "rule22_round3_bd0232": (22, None, set_acc(232, "Records filed", keep_runs=True), False),
    "rule22_round3_bd0236": (22, None, set_acc(236, "The red-team pass finds no movement path"), False),
    "rule22_round3_bd0266": (22, None, set_acc(266, "Records filed at M2"), False),
    "rule22_terse_task_reported": (None, None, set_acc(153, "Wire the identifiability report into the CLI."), False),
    "rule22_history_notes_ignored": (22, None, set_acc(266, HISTORY_ONLY), False),
    "rule22_criterion_outside_history": (None, None, set_acc(266, "Each record must pass against its owner row."),
                                         False),
    "rule23_bd0292_waits_on_bd0276": (23, None, p_bd0292_waits_on_bd0276, True),
    "rule23_capacity_note_reported": (None, None, None, False),
    "rule26_planted_exit_gate": (26, in_section("### 43.7 ", "- **Exit gates.**", "  - Planted: GATE-PLANTED-EXIT."),
                                 None, False),
    "rule27_planted_timing": (27, chain(insert_after("| GATE-KERN-3 (new, C-B2-01", PLANTED_TIMING_ROW),
                                        in_section("### 43.6 ", "- **Exit gates.**",
                                                   "  - Planted: GATE-PLANTED-TIMING.")),
                              p_planted_timing_filer, False),
    "rule28_bd0223_reduced": (28, None, set_acc(223, "IDFREEZE not before M2"), False),
    "rule21_reversed_blocker": (21, None, tracker_plant(t_reversed), False),
    "rule21_duplicate_external_ref": (21, None, tracker_plant(t_duplicate_ref), False),
    "rule21_advisory_exported_as_blocker": (21, None, tracker_plant(t_advisory), False),
    "rule21_interrupted_import": (21, None, tracker_plant(t_interrupted), False),
    # r7's plants for rules 34–37 (BD-0333.1 and BD-0333.3): all four rules are now implemented
    "rule34_bd0328_on_bd0036": (34, text_plant("| BD-0328 |", "| 0065, 0327 |", "| 0065, 0327, 0036 |"), None, True),
    "rule35_bd0343_dropped": (35, text_plant("| BD-0348 |", "0342, 0343, 0344", "0342, 0344"), None, True),
    "rule35_empty_mutant_cell": (35, text_plant("| 9 | Four blocks", "| `static-count` |", "|  |"), None, False),
    "rule36_second_guaranteekind": (36, insert_after("## 27. ", "\n```rust\npub enum GuaranteeKind { X }\n```\n"),
                                    None, False),
    "rule36_missing_home": (36, text_plant("    interpreter fills (BD-0361).", "`CounterexampleRef`",
                                           "`UnplacedCounterexample`"), None, False),
    "rule37_older_release_restored": (37, at_line("- **Demo.** A delegated EC-2 program",
                                                  lambda l: l + " Revocation invalidates every older release."),
                                      None, False),
}


def rule_key(r):
    tail = r.rsplit("-", 1)[1]
    return (0, int(tail), "") if tail.isdigit() else (1, 0, r)


def selftest(text, names, workspace=None, workspace_explicit=False, rule34_crates=None, retired_phrases=None):
    out = []
    for name in names:
        expect, tedit, medit, regen = PLANTS[name]
        m = parse(tedit(text) if tedit else text, workspace=workspace, workspace_explicit=workspace_explicit,
                  rule34_crates=rule34_crates, retired_phrases=retired_phrases)
        if medit:
            medit(m)
        if regen:
            rederive(m)
        viol, reported, ctx = run(m)
        failed = sorted({v["rule"] for v in viol}, key=rule_key)
        want = [expect] if isinstance(expect, str) else [f"plan-check/rule-{expect}"] if expect else []
        label, seen = NO_FAIL.get(name, (None, None))
        red = isinstance(expect, int) and expect not in RULES
        ok = not failed if red else failed == want and (expect is not None or bool(seen and seen(reported, ctx)))
        verdict = ("ExpectedRed" if red else "pass") if ok else "fail"
        out.append({"plant": name, "expect": want[0] if want else label, "failed": failed, "pass": verdict == "pass",
                    "verdict": verdict,
                    "reported": len(reported),
                    "reported_by_rule": dict(sorted(Counter(r["rule"] for r in reported).items())),
                    "violations": [v["subject"] + ": " + v["detail"] for v in viol][:5]})
    return out


# ---------------------------------------------------------------- corpus (--corpus, BD-0003.11)

CORPUS_RULES = tuple(range(1, 39))  # §44.4 rules 1–38, each with a planted violation that must fail by name
CORPUS_A = {"check-det": "det/", "check-caps": "caps/", "check-lifts": "lifts/", "registry-check": "registry/",
            "loc": "loc/", "cargo-deny": "deny/"}  # Corpus A id -> its rule names' prefix
CORPUS_ID = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
CORPUS_MARKER = "implemented by BD-0333"
MARKER_RULES = ()
RULE33_PARTS = ("a", "b", "c", "d")
PROTOTYPE_PLANTS = 35  # §44.4: r3's 8, r4's 7, r5's 6, r6's 4, r6b's 4 and r7's 6
KNOWN_ANSWERS = "tools/plan-check/fixtures/known_answers_r7.toml"


def corpus_rule(name):
    m = re.fullmatch(r"plan-check/rule-(\d+)", str(name))
    return int(m.group(1)) if m else None


def corpus_patches(e):
    """A B or C entry's selftest plant names; None unless every patch is a registered `selftest:<plant>`."""
    names = []
    for p in e.get("patch") or []:
        kind, _, name = str(p).partition(":")
        if kind != "selftest" or name not in PLANTS:
            return None
        names.append(name)
    return names or None


def manifest_problems(entries):
    out, plants = [], Counter()
    ids = Counter(str(e.get("id")) for e in entries)
    out += [f"id {i} is registered {k} times" for i, k in sorted(ids.items()) if k > 1]
    for e in entries:
        i, c, rule, marker = str(e.get("id")), e.get("corpus"), e.get("rule"), e.get("marker")
        if not CORPUS_ID.fullmatch(i):
            out.append(f"id {i!r} is not lower-case kebab-case")
        if c == "A":
            if i not in CORPUS_A or not str(rule).startswith(CORPUS_A[i]):
                out.append(f"{i}: Corpus A names an xtask check and one of its rules, not {rule!r}")
            continue
        if c not in ("B", "C"):
            out.append(f"{i}: corpus {c!r} is not A, B or C")
            continue
        n, names = corpus_rule(rule), corpus_patches(e)
        if n is None:
            out.append(f"{i}: rule {rule!r} is not plan-check/rule-<n>")
            continue
        if names is None:
            out.append(f"{i}: patch {e.get('patch')!r} names no registered selftest plant")
        else:
            out += [f"{i}: plant {p} is registered for rule {PLANTS[p][0]}, not {n}" for p in names if PLANTS[p][0] != n]
            plants.update(names)
        if marker is not None and (marker != CORPUS_MARKER or n not in MARKER_RULES):
            out.append(f"{i}: the marker {CORPUS_MARKER!r} belongs only on an unimplemented BD-0333 plant (rule 36)")
        if (n == 33) != (e.get("part") in RULE33_PARTS):
            out.append(f"{i}: a rule-33 plant, and only one, names its part (a)–(d)")
    out += [f"plant {p} is registered {k} times (one construction, one id)" for p, k in sorted(plants.items()) if k > 1]
    a = {str(e.get("id")) for e in entries if e.get("corpus") == "A"}
    out += [f"xtask check {x} has no Corpus A plant" for x in CORPUS_A if x not in a]
    covered = {corpus_rule(e.get("rule")) for e in entries if e.get("corpus") in ("B", "C")}
    out += [f"rule {n} has no planted violation" for n in CORPUS_RULES if n not in covered]
    b = sum(e.get("corpus") == "B" for e in entries)
    if b != PROTOTYPE_PLANTS:
        out.append(f"Corpus B holds {b} plants; the prototypes planted {PROTOTYPE_PLANTS}")
    return out


def fact_at(f, path):
    for k in path.split("."):
        if not isinstance(f, dict) or k not in f:
            return None
        f = f[k]
    return f


def corpus_plant(text, e, workspace=None, workspace_explicit=False):
    n, names, marker = corpus_rule(e.get("rule")), corpus_patches(e), e.get("marker")
    row = {k: e.get(k) for k in ("corpus", "id", "rule", "source", "patch", "part", "marker") if e.get(k) is not None}
    if n is None or names is None:
        return {**row, "observed": [], "verdict": "fail", "why": "no plan-check rule or no registered plant"}
    try:
        res = selftest(text, names, workspace=workspace, workspace_explicit=workspace_explicit)
    except ParseError as x:
        return {**row, "observed": [], "verdict": "fail", "why": f"the plant does not apply: {x}"}
    per = [r["failed"] for r in res]
    observed = sorted({r for f in per for r in f}, key=rule_key)
    want, why = f"plan-check/rule-{n}", None
    if marker:
        if n in RULES:
            why = f"rule {n} is implemented: BD-0333 retires the marker and the plant must fail with its rule"
        elif observed:
            why = "an expected-red plant must fail no implemented rule"
    elif n not in RULES:
        why = f"rule {n} is not implemented and the plant carries no marker"
    elif any(f != [want] for f in per):
        why = f"each patch must fail exactly {want}"
    elif n == 33 and not all(any(f": ({e.get('part')}) " in v for v in r["violations"]) for r in res):
        why = f"no rule-33 violation names part ({e.get('part')})"
    verdict = "fail" if why else "ExpectedRed" if marker else "pass"
    return {**row, "observed": observed, "verdict": verdict, **({"why": why} if why else {})}


def corpus(text, entries, known, only=(), workspace=None, workspace_explicit=False):
    """BD-0003.11's report lines: the manifest, the clean plan against the known answers, then each B and C plant."""
    probs = manifest_problems(entries)
    lines = [{"corpus": "manifest", "id": "corpus.toml", "problems": probs, "verdict": "fail" if probs else "pass"}]
    m = parse(text, workspace=workspace, workspace_explicit=workspace_explicit)
    m["tracker"] = default_tracker(workspace)
    viol, _, ctx = run(m)
    f = facts(m, ctx)
    mism = [{"fact": k, "known": v, "computed": fact_at(f, k)} for k, v in sorted(known.items()) if fact_at(f, k) != v]
    observed = sorted({v["rule"] for v in viol}, key=rule_key)
    lines.append({"corpus": "clean", "id": "plan-check-clean", "observed": observed, "known_answers": len(known),
                  "mismatches": mism, "verdict": "pass" if known and not observed and not mism else "fail"})
    for e in entries:
        if e.get("corpus") in ("B", "C") and (not only or e.get("id") in only):
            lines.append(corpus_plant(text, e, workspace=workspace, workspace_explicit=workspace_explicit))
    return lines


def corpus_main(plan, manifest, known_file, only, out, workspace=None, workspace_explicit=False):
    known_file = known_file or os.path.join(os.path.dirname(os.path.abspath(plan)), KNOWN_ANSWERS)
    with open(manifest, "rb") as fh:
        mb = fh.read()
    with open(known_file, "rb") as fh:
        kb = fh.read()
    entries = tomllib.loads(mb.decode("utf-8")).get("plant", [])
    known = tomllib.loads(kb.decode("utf-8")).get("facts", {})
    if not isinstance(entries, list) or not all(isinstance(e, dict) for e in entries) or not isinstance(known, dict):
        raise ValueError("corpus: [[plant]] tables and a [facts] table expected")
    missing = sorted(set(only) - {str(e.get("id")) for e in entries})
    if missing:
        raise ValueError(f"corpus: --only names no manifest id: {', '.join(missing)}")
    with open(plan, encoding="utf-8") as fh:
        lines = corpus(fh.read(), entries, known, set(only), workspace=workspace, workspace_explicit=workspace_explicit)
    plants = [x for x in lines if x["corpus"] in ("B", "C")]
    code = EXIT_VIOLATIONS if any(x["verdict"] == "fail" for x in lines) else EXIT_OK
    summary = {"check": "plan-check --corpus", "plants": sum(e.get("corpus") in ("B", "C") for e in entries),
               "corpus_a": sum(e.get("corpus") == "A" for e in entries),
               "corpus_b": sum(e.get("corpus") == "B" for e in entries),
               "corpus_c": sum(e.get("corpus") == "C" for e in entries), "run": len(plants),
               "passed": sum(x["verdict"] == "pass" for x in plants),
               "expected_red": sum(x["verdict"] == "ExpectedRed" for x in plants),
               "failed": sum(x["verdict"] == "fail" for x in lines),
               "manifest_sha256": "sha256:" + hashlib.sha256(mb).hexdigest(),
               "known_answers_sha256": "sha256:" + hashlib.sha256(kb).hexdigest(), "exit": code}
    body = "".join(json.dumps(x, sort_keys=True, ensure_ascii=False) + "\n" for x in lines + [summary])
    if out:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(body)
    sys.stdout.write(body)
    return code


# ---------------------------------------------------------------- CLI


def rule_line(n, title, v, alias=None):
    return {"rule": f"plan-check/rule-{n}" if isinstance(n, int) else f"plan-check/{n}", "alias": alias,
            "title": title, **v}


def emit(viol, summary, out):
    """Write violation lines and a summary line (to --out as well); exit 0 clean, 3 with violations."""
    code = EXIT_VIOLATIONS if viol else EXIT_OK
    body = "".join(json.dumps(x, sort_keys=True, ensure_ascii=False) + "\n"
                   for x in viol + [{**summary, "violations": len(viol), "exit": code}])
    if out:
        with open(out, "w", encoding="utf-8") as f:
            f.write(body)
    sys.stdout.write(body)
    return code


def main(argv):
    global EXEMPTIONS_FILE, RULE34_CRATES_FILE, RETIRED_PHRASES_FILE, SHARED_VOCAB_FILE
    plan, out, st, names, i = DEFAULT_PLAN, None, False, [], 0
    mode, target, seed_file, interrupt, known_file, only = None, None, None, None, None, []
    workspace_arg = None
    rule_only, tracker_arg = None, None
    contracts_mode, contracts_out, check_proj = False, DEFAULT_CONTRACTS_DIR, None
    while i < len(argv):
        a = argv[i]
        if a == "contracts" and i + 1 < len(argv) and argv[i + 1] == "gen" and not mode:
            contracts_mode, i = True, i + 2
        elif a == "--plan" and i + 1 < len(argv):
            plan, i = argv[i + 1], i + 2
        elif a == "--exemptions" and i + 1 < len(argv):
            EXEMPTIONS_FILE, i = argv[i + 1], i + 2
        elif a == "--workspace" and i + 1 < len(argv):
            workspace_arg, i = argv[i + 1], i + 2
        elif a == "--rule34-crates" and i + 1 < len(argv):
            RULE34_CRATES_FILE, i = argv[i + 1], i + 2
        elif a == "--retired-phrases" and i + 1 < len(argv):
            RETIRED_PHRASES_FILE, i = argv[i + 1], i + 2
        elif a == "--shared-vocabulary" and i + 1 < len(argv):
            SHARED_VOCAB_FILE, i = argv[i + 1], i + 2
        elif a == "--check-projections" and i + 1 < len(argv):
            check_proj, i = argv[i + 1], i + 2
        elif a == "--out" and i + 1 < len(argv):
            out, i = argv[i + 1], i + 2
        elif a == "--rule" and i + 1 < len(argv):
            rule_only, i = argv[i + 1], i + 2
        elif a == "--tracker" and i + 1 < len(argv):
            tracker_arg, i = argv[i + 1], i + 2
        elif a == "--selftest":
            st, i = True, i + 1
        elif a in ("--seed-out", "--br-import", "--round-trip", "--close-rules", "--corpus") and i + 1 < len(argv) \
                and not mode:
            mode, target, i = a, argv[i + 1], i + 2
        elif a == "--known-answers" and i + 1 < len(argv):
            known_file, i = argv[i + 1], i + 2
        elif a == "--only" and i + 1 < len(argv):
            only.append(argv[i + 1])
            i += 2
        elif a == "--seed-file" and i + 1 < len(argv):
            seed_file, i = argv[i + 1], i + 2
        elif a == "--interrupt-at" and i + 1 < len(argv) and re.fullmatch(r"create:\d+|edges", argv[i + 1]):
            interrupt, i = argv[i + 1], i + 2
        elif a == "--list-plants":
            print("\n".join(f"{k}\t{v[0] if isinstance(v[0], str) else 'plan-check/rule-%d' % v[0] if v[0] else NO_FAIL[k][0]}"
                            for k, v in PLANTS.items()))
            return EXIT_OK
        elif st and a in PLANTS:
            names.append(a)
            i += 1
        else:
            print(f"plan-check: unknown or incomplete argument {a!r}", file=sys.stderr)
            return EXIT_USAGE
    if (contracts_mode and (mode or st)) or (mode and st) or (interrupt and mode != "--br-import") \
            or (seed_file and mode not in ("--br-import", "--round-trip")) \
            or ((known_file or only) and mode != "--corpus"):
        print("plan-check: contracts gen, --selftest, --seed-out, --br-import, --round-trip, --close-rules and "
              "--corpus are separate modes; --seed-file goes with --br-import or --round-trip, --interrupt-at with "
              "--br-import, --known-answers and --only with --corpus", file=sys.stderr)
        return EXIT_USAGE
    workspace_explicit = workspace_arg is not None
    workspace = os.path.abspath(workspace_arg) if workspace_arg is not None else os.path.dirname(os.path.abspath(plan))
    try:
        if contracts_mode:
            code, report = contracts_gen(
                plan,
                out_dir=out or contracts_out,
                shared_vocab_path=SHARED_VOCAB_FILE,
                check_projections_path=check_proj,
            )
            sys.stdout.write(json.dumps(report, sort_keys=True, ensure_ascii=False) + "\n")
            return code
        if mode == "--close-rules":
            viol, stats = close_rules(read_export(target), os.path.dirname(os.path.abspath(plan)))
            return emit([rule_line("close-rule", "§45.1 close rules", v) for v in viol],
                        {"check": "plan-check --close-rules", "rule": "plan-check/close-rule", **stats}, out)
        if mode == "--corpus":
            return corpus_main(plan, target, known_file, only, out,
                               workspace=workspace, workspace_explicit=workspace_explicit)
        text = None if seed_file and mode else open(plan, encoding="utf-8").read()
        seed = json.load(open(seed_file, encoding="utf-8")) if seed_file else seed_graph(parse(text)) if mode else None
        if mode == "--seed-out":
            with open(target, "w", encoding="utf-8") as f:
                f.write(json.dumps(seed, indent=1, ensure_ascii=False) + "\n")
            return emit([], {"check": "plan-check --seed-out", "records": len(seed["records"]),
                             "problems": validate_seed(seed)}, out)
        if mode == "--br-import":
            tracker = os.path.join(os.path.dirname(os.path.abspath(plan)), ".beads")
            r = br_import(target, seed, tracker, interrupt)
            return emit([], {"check": "plan-check --br-import", **{k: v for k, v in r.items() if k != "map"}}, out)
        if mode == "--round-trip":
            viol, stats = round_trip(seed, read_export(target))
            return emit([rule_line(21, RULES[21][1], v, RULES[21][0]) for v in viol],
                        {"check": "plan-check --round-trip", "rule": "plan-check/rule-21", **stats}, out)
        if st:
            res = selftest(text, names or list(PLANTS), workspace=workspace, workspace_explicit=workspace_explicit)
            lines = [json.dumps(r, sort_keys=True, ensure_ascii=False) for r in res]
            ok = all(r["verdict"] != "fail" for r in res)
            lines.append(json.dumps({"check": "plan-check --selftest", "plants": len(res),
                                     "passed": sum(r["pass"] for r in res),
                                     "expected_red": sum(r["verdict"] == "ExpectedRed" for r in res),
                                     "exit": EXIT_OK if ok else EXIT_VIOLATIONS}, sort_keys=True))
            code = EXIT_OK if ok else EXIT_VIOLATIONS
        else:
            m = parse(text, workspace=workspace, workspace_explicit=workspace_explicit)
            m["tracker"] = os.path.abspath(tracker_arg) if tracker_arg is not None else default_tracker(workspace)
            viol, reported, ctx = run(m)
            if rule_only is not None:
                viol = [v for v in viol if v["rule"] in (rule_only, f"plan-check/{rule_only}")]
            lines = [json.dumps(v, sort_keys=True, ensure_ascii=False) for v in viol]
            code = EXIT_OK if not viol else EXIT_VIOLATIONS
            lines.append(json.dumps({"check": "plan-check", "rules": [f"plan-check/rule-{n}" for n in sorted(RULES)] + [SINGLE_HOME_RULE, NO_UPSTREAM_RULE],
                                     "facts": facts(m, ctx), "violations": len(viol), "reported": reported,
                                     "exit": code}, sort_keys=True, ensure_ascii=False))
    except (OSError, ParseError, ValueError) as e:
        print(f"plan-check: {e}", file=sys.stderr)
        return EXIT_USAGE
    body = "\n".join(lines) + "\n"
    if out:
        with open(out, "w", encoding="utf-8") as f:
            f.write(body)
    sys.stdout.write(body)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
