#!/usr/bin/env python3
"""Compare the approved seed with a read-only tracker snapshot."""
import argparse
from collections import Counter
from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3
import sys

HERE = Path(__file__).resolve().parent
REVISION = "REVISIONS_TO_COMPREHENSIVE_PLAN_FROM_GEMINI_DEEP_RESEARCH.md"
INDICATOR = ("frr-bf5.1", "frr-880.8")
ORIGIN = {"plan": "gemini deep research (GR) 2026-12-03",
          "rule": "CV-13 direct use", "note": "indicator rendering"}


def metadata(edge):
    try:
        value = json.loads(edge.get("metadata") or "{}")
    except (TypeError, ValueError):
        return {}
    return value if isinstance(value, dict) else {}


def read_export(path):
    with path.open(encoding="utf-8") as stream:
        return parse_export(stream, path.name)


def parse_export(lines, name="issues.jsonl"):
    rows = []
    for number, line in enumerate(lines, 1):
        if line.strip():
            try:
                row = json.loads(line)
            except json.JSONDecodeError as exc:
                raise ValueError(f"{name} line {number}: {exc}") from exc
            if not isinstance(row, dict) or not isinstance(row.get("id"), str) or not row["id"]:
                raise ValueError(f"{name} line {number}: missing issue ID")
            dependencies = row.get("dependencies", [])
            if not isinstance(dependencies, list):
                raise ValueError(f"{name} line {number}: {row['id']} dependencies must be a list")
            for position, edge in enumerate(dependencies, 1):
                if not isinstance(edge, dict) or not all(
                    isinstance(edge.get(field), str) and edge[field] for field in ("type", "depends_on_id")
                ):
                    raise ValueError(f"{name} line {number}: {row['id']} dependency {position} "
                                     "needs a type and depends_on_id")
                if edge.get("issue_id", row["id"]) != row["id"]:
                    raise ValueError(f"{name} line {number}: {row['id']} has an edge from {edge['issue_id']}")
            rows.append(row)
    return sorted(rows, key=lambda r: r["id"])


def read_db(path):
    if not path.is_file():
        raise ValueError(f"{path.name}: no local tracker database. Omit --from-db to check the export.")
    try:
        with closing(sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)) as db:
            return read_snapshot(db)
    except sqlite3.Error as exc:
        raise ValueError(f"{path.name}: {exc}") from exc


def read_snapshot(db):
    """Keep all three SELECTs on one read-only snapshot until the caller closes it."""
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA query_only = ON")
    db.execute("BEGIN")
    fields = ("id, title, priority, description, acceptance_criteria, status, closed_at, "
              "close_reason, external_ref, issue_type")
    out = {r["id"]: dict(r, labels=[], dependencies=[])
           for r in db.execute("SELECT " + fields + " FROM issues ORDER BY id")}
    for row in db.execute("SELECT issue_id, label FROM labels"):
        out[row["issue_id"]]["labels"].append(row["label"])
    for row in db.execute("SELECT issue_id, depends_on_id, type, metadata FROM dependencies"):
        out[row["issue_id"]]["dependencies"].append(dict(row))
    return list(out.values())


def checked_fields(row):
    keys = ("id", "external_ref", "title", "priority", "description", "acceptance_criteria",
            "issue_type", "status", "closed_at", "close_reason")
    item = {k: row.get(k) for k in keys}
    # The JSONL writer elides empty optional strings and uses Z for UTC.
    for field in ("acceptance_criteria", "close_reason"):
        item[field] = item[field] or None
    if item["closed_at"]:
        item["closed_at"] = item["closed_at"].replace("+00:00", "Z")
    item["labels"] = sorted(row.get("labels") or [])
    item["edges"] = sorted((e["type"], e["depends_on_id"], e.get("metadata") or "{}")
                           for e in row.get("dependencies") or [])
    return item


def source_difference(export, database):
    """Name the first differing ID and column, never print its contents."""
    left = {r["id"]: r for r in export}
    right = {r["id"]: r for r in database}
    counts = dict(export_only=len(left.keys() - right.keys()), database_only=len(right.keys() - left.keys()),
                  changed=0, first_id=None, field=None)
    for key in sorted(left.keys() | right.keys()):
        if key in left and key in right:
            a, b = checked_fields(left[key]), checked_fields(right[key])
            if a == b:
                continue
            counts["changed"] += 1
            field = next(k for k in a if a[k] != b[k])
        else:
            field = "export_only" if key in left else "database_only"
        if counts["first_id"] is None:
            counts.update(first_id=key, field=field)
    return counts


def identity(rows, source):
    """Hash just the columns the checkers read, independent of storage order."""
    digest = hashlib.sha256()
    blocks = 0
    for row in sorted(rows, key=lambda r: r["id"]):
        item = checked_fields(row)
        blocks += sum(edge[0] == "blocks" for edge in item["edges"])
        digest.update((json.dumps(item, sort_keys=True, separators=(",", ":")) + "\n").encode())
    return dict(source=source, issues=len(rows), closed=sum(r.get("status") == "closed" for r in rows),
                blocks=blocks, sha256=digest.hexdigest(),
                by_type=dict(Counter(r["issue_type"] for r in rows)),
                by_milestone=dict(Counter(label[3:] for r in rows for label in r.get("labels", [])
                                          if label.startswith("ms:"))))


def indicator_errors(root, recs):
    by_id = {r["id"]: r for r in recs}
    a, b = INDICATOR
    errors = []
    if (by_id.get(a, {}).get("external_ref"), by_id.get(b, {}).get("external_ref")) != ("frr:BD-0203", "frr:BDX-0033"):
        errors.append(f"missing indicator identity {a} -> {b}")
    matches = []
    for r in recs:
        for edge in r.get("dependencies") or []:
            if edge["type"] != "blocks":
                continue
            key = r["id"], edge["depends_on_id"]
            origin = metadata(edge)
            if key == INDICATOR:
                matches.append(origin)
            elif key == (b, a) or (origin.get("note") == ORIGIN["note"] and origin.get("plan") == ORIGIN["plan"]):
                errors.append(f"unreviewed indicator edge {key[0]} -> {key[1]}")
    if matches != [ORIGIN]:
        errors.append(f"expected exactly one {a} -> {b} with {ORIGIN}, got {matches}")
    revision = (root / REVISION).read_text(encoding="utf-8").splitlines()
    if not (any(line.startswith("| BD-0203 `frr-bf5.1`") and
                "SRC-US-050 car-supply bids render as an indicator, never as a tariff" in line for line in revision)
            and any(line.startswith("| BDX-0033 `frr-880.8` | SRC-US-050") for line in revision)
            and any(ORIGIN["plan"] in line and ORIGIN["rule"] in line for line in revision)):
        errors.append(f"indicator edge {a} -> {b} lacks the reviewed origin in {REVISION}")
    return errors


def read_seed_file(name):
    with (HERE / name).open(encoding="utf-8") as stream:
        try:
            return json.load(stream)
        except json.JSONDecodeError as exc:
            raise ValueError(f"{name}: {exc}") from exc


def validate_seed(root, recs, epoch):
    seed = read_seed_file("seed_r7.json")
    ovr = read_seed_file("title_overrides.json")

    by_id = {r["id"]: r for r in recs}
    by_ext = {r.get("external_ref"): r for r in recs if r.get("external_ref")}
    errs = indicator_errors(root, recs) if epoch == "live" else []
    sanctioned_extra = 0
    if len(by_id) != len(recs) or len(by_ext) != len(recs):
        ids = Counter(r["id"] for r in recs)
        refs = Counter(r.get("external_ref") for r in recs)
        bad = sorted({r["id"] for r in recs if ids[r["id"]] > 1 or not r.get("external_ref")
                      or refs[r["external_ref"]] > 1})
        errs.append(f"duplicate or missing tracker identity: {bad}")

    wp_ok = sum(1 for w in seed["wps"] if f"frr:{w}" in by_ext)
    bd_ok = sum(1 for b in seed["beads"] if f"frr:{b}" in by_ext)
    if wp_ok != len(seed["wps"]):
        missing = sorted(w for w in seed["wps"] if f"frr:{w}" not in by_ext)
        errs.append(f"WP epics {wp_ok}/{len(seed['wps'])}: missing {missing}")
    if bd_ok != len(seed["beads"]):
        missing = sorted(b for b in seed["beads"] if f"frr:{b}" not in by_ext)
        errs.append(f"beads {bd_ok}/{len(seed['beads'])}: missing {missing}")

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
            meta = metadata(d)
            if epoch == "live" and (r["id"], d["depends_on_id"]) == INDICATOR and meta == ORIGIN:
                sanctioned.add("frr:BDX-0033")
                continue
            if meta.get("plan") in ("conversion ruling", "elab child") or str(meta.get("plan", "")).startswith("polish round"):
                sanctioned.add(ext_of.get(d["depends_on_id"]))
        extra_unsanctioned = blocks - want - sanctioned
        if want - blocks or extra_unsanctioned:
            errs.append(f"{b}: blocks differ: missing {sorted(want - blocks)} unsanctioned extra {sorted(extra_unsanctioned, key=str)}")
        sanctioned_extra += len((blocks - want) & sanctioned)
        edges_seen += len(blocks & want)
        if parents != {f"frr:{s['wp']}"}:
            parent_bad += 1
            errs.append(f"{b}: parent {sorted(p for p in parents if p)} != frr:{s['wp']}")
        for d in deps:
            if d.get("type") == "blocks":
                m = metadata(d)
                purposes += 1 if m.get("purpose") else 0

    want_edges = sum(len(s["depends_on"]) for s in seed["beads"].values())
    stats = dict(work_packages=wp_ok, seed_beads=bd_ok, seed_edges=edges_seen, expected_edges=want_edges,
                 purpose_tagged=purposes, parent_mismatches=parent_bad, sanctioned_extra=sanctioned_extra,
                 children=sum(1 for r in recs if (r.get("external_ref") or "").count(".")),
                 conversion_added=sum(1 for r in recs if (r.get("external_ref") or "").startswith("frr:BDX-")))
    return errs, [], stats


def compare_sources(export, database=None):
    """Distinguish an unchecked database from equal or divergent snapshots."""
    other = identity(export, "export")
    if database is None:
        return other, None, None
    current = identity(database, "database")
    return current, other, current["sha256"] != other["sha256"]


def main(tracker=None):
    description = ("Check the dependency graph and the approved seed in a read-only tracker snapshot."
                   if tracker is not None else __doc__)
    parser = argparse.ArgumentParser(
        description=description, formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""Exit 0 when the checks pass, 1 for violations and 2 for an input or usage error.
With --from-db, difference counts IDs unique to each source and changed rows
they share. It names the first differing ID and field, even at equal totals.

Run both tracker suites from the repository root.
  python3 -IB planning/beads/test_tracker_modes.py -v
  python3 -IB planning/beads/test_tracker_snapshots.py -v
With FRR_HARNESS_BIN set, e2e/m0_tracker_modes.sh replays both epochs and
checks for an explicit input error if the database is absent. If the source
changes during the run, repeat the check with stable inputs.""")
    parser.add_argument("root", type=Path, help="project root containing .beads/issues.jsonl")
    parser.add_argument("--epoch", choices=("planning", "live"), default="planning",
                        help="use live for ongoing work or planning for historical replay (default)")
    parser.add_argument("--from-db", action="store_true",
                        help="check a read-only transaction on .beads/beads.db and compare it with the export")
    if tracker is not None:
        parser.add_argument("--baseline", type=Path, help="check for issues removed since this JSONL snapshot")
    parser.add_argument("--max-warn", type=int, default=20, help="maximum warnings in text output (default 20)")
    parser.add_argument("--json", action="store_true", help="include every finding and source digest as JSON")
    args = parser.parse_args()
    root = args.root.resolve()
    try:
        export = read_export(root / ".beads/issues.jsonl")
        database = read_db(root / ".beads/beads.db") if args.from_db else None
        current, other, diverged = compare_sources(export, database)
        difference = source_difference(export, database) if diverged else None
        rows = database if database is not None else export
        if tracker is None:
            errs, warns, stats = validate_seed(root, rows, args.epoch)
        else:
            errs, warns, stats = tracker(root, rows, args.epoch, args.baseline)
        report = dict(epoch=args.epoch, selected=current, export=other, stats=stats,
                      diverged=diverged, difference=difference,
                      errors=errs, warnings=warns, ok=not errs)
    except (OSError, sqlite3.Error, ValueError, TypeError, KeyError) as exc:
        print(f"tracker input error: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(report, sort_keys=True))
    else:
        print(f"epoch={args.epoch} selected={current} checks={stats}")
        if other:
            print(f"comparison={other} diverged={report['diverged']}")
            if difference:
                print(f"difference={difference}")
        for error in errs[:60]:
            print("ERROR", error)
        for warn in warns[:args.max_warn]:
            print("WARN ", warn)
        print(f"checked {len(rows)} issues, {len(errs)} errors, {len(warns)} warnings")
        print("RESULT:", "FAIL" if errs else "PASS")
    return int(bool(errs))


if __name__ == "__main__":
    sys.exit(main())
