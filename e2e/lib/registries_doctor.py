#!/usr/bin/env python3
"""Helpers for e2e/m0_registries_doctor.sh (BD-0064): build the scratch trees and planted copies, and run
BD-0063's calendar check over the committed and planted calendars as one report.

Every subcommand is a plain file transform or a child run; none decides a step's verdict (the runner's
predicates do).

  schemas <src _schemas.toml> <out>            the two BD-0064 registrations only, verbatim
  plant-conflict <licence in> <out>            append a copy of row 1 with a different position
  plant-unknown <licence in> <out>             first `undecided` position -> `maybe`; prints its 1-based row
  plant-cell <matrix in> <out>                 delete one cell line (`T = "refuse:RC-308"`, first occurrence)
  plant-od07 <calendar in> <out>               blank OD-07's date column
  calendar <out> <repo> <planted tree> -- <xtask argv...>
                                               registry-check over both calendars -> {committed, planted}
"""
import json
import re
import subprocess
import sys

NAMES = ("licence-positions", "policy-matrix")


def schemas(src, out):
    blocks = re.split(r"(?m)^(?=\[\[registry\]\]\s*$)", open(src).read())
    keep = [b for b in blocks if any(re.search(rf'(?m)^name = "{n}"\s*$', b) for n in NAMES)]
    if len(keep) != len(NAMES):
        sys.exit(f"schemas: found {len(keep)} of the {len(NAMES)} BD-0064 registrations")
    open(out, "w").write("".join(b.rstrip("\n") + "\n\n" for b in keep))


def rows(text):
    parts = re.split(r"(?m)^\[\[row\]\]\s*$", text)
    return parts[0], parts[1:]


def plant_conflict(src, out):
    text = open(src).read()
    _, rs = rows(text)
    first = rs[0]
    m = re.search(r'(?m)^position = "([a-z-]+)"$', first)
    other = "blocked" if m.group(1) != "blocked" else "permitted"
    twin = first.replace(m.group(0), f'position = "{other}"', 1)
    open(out, "w").write(text.rstrip("\n") + "\n\n[[row]]" + twin.rstrip("\n") + "\n")


def plant_unknown(src, out):
    text = open(src).read()
    _, rs = rows(text)
    n = next(i for i, r in enumerate(rs, 1) if 'position = "undecided"' in r)
    open(out, "w").write(text.replace('position = "undecided"', 'position = "maybe"', 1))
    print(n)


def plant_cell(src, out):
    text = open(src).read()
    line = 'T = "refuse:RC-308"\n'
    if line not in text:
        sys.exit("plant-cell: no RC-308 standing cell to delete")
    open(out, "w").write(text.replace(line, "", 1))


def plant_od07(src, out):
    lines = open(src).read().split("\n")
    hits = [i for i, l in enumerate(lines) if l.startswith("| OD-07 ")]
    if len(hits) != 1:
        sys.exit(f"plant-od07: {len(hits)} OD-07 rows")
    cells = lines[hits[0]].split("|")
    cells[4] = " "  # the date column: | ID | sections | owner | date | ...
    lines[hits[0]] = "|".join(cells)
    open(out, "w").write("\n".join(lines))


def calendar(out, repo, planted, xtask):
    rel = "docs/delivery/owner_decisions.md"
    rep = {}
    for key, tree in (("committed", repo), ("planted", planted)):
        p = subprocess.run(xtask + ["registry-check", rel, "--repo", tree], capture_output=True, text=True)
        try:
            body = json.loads(p.stdout)
        except json.JSONDecodeError:
            sys.exit(f"calendar: {key} run exit {p.returncode} printed no JSON: {p.stderr[-400:]}")
        body["child_exit"] = p.returncode
        body["od_violations"] = sorted({m.group(0) for v in body.get("violations", []) for m in [re.search(r"OD-\d\d", v.get("detail", "") + " " + v.get("path", ""))] if m})
        rep[key] = body
    open(out, "w").write(json.dumps(rep, indent=2, sort_keys=True) + "\n")


def main(argv):
    cmd, args = argv[1], argv[2:]
    if cmd == "schemas":
        schemas(*args)
    elif cmd == "plant-conflict":
        plant_conflict(*args)
    elif cmd == "plant-unknown":
        plant_unknown(*args)
    elif cmd == "plant-cell":
        plant_cell(*args)
    elif cmd == "plant-od07":
        plant_od07(*args)
    elif cmd == "calendar":
        sep = args.index("--")
        calendar(*args[:sep], args[sep + 1:])
    else:
        sys.exit(f"unknown subcommand {cmd}")


if __name__ == "__main__":
    main(sys.argv)
