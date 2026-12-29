"""BDX-0054. Keep the two source views honest until they share one authoritative version."""
from collections import Counter
from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
EXPORT = ROOT / ".beads/issues.jsonl"
FROZEN = HERE / "snapshots/s6b_polish_r4_close.jsonl"
sys.path.insert(0, str(HERE))
from check_tracker import check_graph, validate
from verify_seed import (INDICATOR, ORIGIN, REVISION, compare_sources, identity,
                         parse_export, read_export, read_snapshot, source_difference, validate_seed)


def populate(db, rows):
    """Only the three read projections exist, in memory. No br database is built."""
    db.executescript("""
        CREATE TABLE issues(id PRIMARY KEY, external_ref, title, priority, description,
                            acceptance_criteria, issue_type, status, closed_at, close_reason);
        CREATE TABLE labels(issue_id, label);
        CREATE TABLE dependencies(issue_id, depends_on_id, type, metadata);
    """)
    columns = [r[1] for r in db.execute("PRAGMA table_info(issues)")]
    db.executemany("INSERT INTO issues VALUES (?,?,?,?,?,?,?,?,?,?)",
                   ([r.get(k) for k in columns] for r in rows))
    db.executemany("INSERT INTO labels VALUES (?,?)",
                   ((r["id"], label) for r in rows for label in reversed(r.get("labels", []))))
    db.executemany("INSERT INTO dependencies VALUES (?,?,?,?)",
                   ((r["id"], e["depends_on_id"], e["type"], e.get("metadata"))
                    for r in rows for e in reversed(r.get("dependencies", []))))
    db.commit()


def views(rows):
    parsed = parse_export(json.dumps(r) for r in rows)
    with closing(sqlite3.connect(":memory:")) as db:
        populate(db, list(reversed(rows)))
        return parsed, read_snapshot(db)


def keys(rows):
    """Independent multiset oracle, including parent, related and duplicate edges."""
    return (Counter(r["id"] for r in rows),
            Counter((r["id"], e["type"], e["depends_on_id"], e.get("metadata") or "{}")
                    for r in rows for e in r.get("dependencies", [])))


def block(target):
    return dict(type="blocks", depends_on_id=target, metadata='{"plan":"elab child"}')


def node(name, key, milestone, parent=None, wp="WP-01"):
    return dict(id=name, external_ref="frr:" + key, title=key, issue_type="task" if parent else "epic",
                status="open", labels=["ms:" + milestone, "wp:" + wp],
                dependencies=[dict(type="parent-child", depends_on_id=parent)] if parent else [])


def record(case, **facts):
    # Only IDs, counters, digests and rule names go into the runner's structured record.
    print(json.dumps(dict(case=case, **facts), sort_keys=True), flush=True)


def fresh_root():
    """A clean checkout already has just the export. Isolate a live user's inputs."""
    if not (ROOT / ".beads/beads.db").exists():
        return ROOT
    staging = ROOT.parent / ".release-staging"
    staging.mkdir(exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="frr-tracker-", dir=staging))
    (root / ".beads").mkdir()
    # The live export can be atomically replaced by another writer during
    # the four CLI calls. Read both files at one Git revision. No checkout,
    # br command, WAL or database copy participates in the fresh scenario.
    revision = None
    if (ROOT / ".git").exists():
        revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    for name in (".beads/issues.jsonl", REVISION):
        with (root / name).open("xb") as dst:
            if revision:
                subprocess.run(["git", "cat-file", "blob", f"{revision}:{name}"],
                               cwd=ROOT, stdout=dst, check=True)
            else:
                dst.write((ROOT / name).read_bytes())
    return root


class TrackerSnapshots(unittest.TestCase):
    def test_export_only(self):
        root = fresh_root()
        source = root / ".beads/issues.jsonl"
        before = hashlib.sha256(source.read_bytes()).hexdigest()
        rows = read_export(source)
        ids, edges = keys(rows)
        self.assertEqual(len(ids), len(rows))
        # A damaged dependency is an input fault, before graph validation.
        # Never replace the export used by the real checkout or the control.
        staging = ROOT.parent / ".release-staging"
        staging.mkdir(exist_ok=True)
        broken = Path(tempfile.mkdtemp(prefix="frr-bad-export-", dir=staging))
        (broken / ".beads").mkdir()
        with (broken / ".beads/issues.jsonl").open("xb") as out:
            out.write(b'{"id":"valid"}\n{"id":"damaged","dependencies":[null]}\n')
        for checker in ("verify_seed", "check_tracker"):
            command = [sys.executable, "-IB", str(HERE / (checker + ".py")), str(root),
                       "--epoch", "live", "--json"]
            with self.subTest(checker=checker, source="broken"):
                fault = subprocess.run([*command[:3], str(broken), *command[4:]],
                                       capture_output=True, timeout=30)
                self.assertEqual((fault.returncode, fault.stdout), (2, b""), fault.stderr[-220:])
                self.assertIn(b"tracker input error: issues.jsonl line 2: damaged", fault.stderr)
                self.assertIn(b"dependency 1", fault.stderr)
                self.assertNotIn(b"Traceback", fault.stderr)
            run = subprocess.run(command, capture_output=True, timeout=90)
            self.assertIn(run.returncode, (0, 1), run.stderr[:150])
            report = json.loads(run.stdout)
            selected = report["selected"]
            self.assertEqual(selected["source"], "export")
            self.assertEqual(selected["issues"], len(ids))
            self.assertEqual(selected["blocks"], sum(n for (_, kind, _, _), n in edges.items()
                                                      if kind == "blocks"))
            self.assertEqual(selected["closed"], sum(r["status"] == "closed" for r in rows))
            self.assertIsNone(report["export"])
            self.assertIsNone(report["diverged"])
            self.assertIsNone(report["difference"])
            # Existing damage must still reach the operator. The separate live steps
            # require a green graph even if this source isolation contract passes.
            validator = validate if checker == "check_tracker" else validate_seed
            errors, warnings, stats = validator(root, rows, "live")
            self.assertEqual((report["errors"], report["warnings"], report["stats"]),
                             (errors, warnings, stats))
            self.assertEqual(run.returncode, int(bool(errors)))
            self.assertIs(report["ok"], not errors)
            missing = subprocess.run(command + ["--from-db"], capture_output=True, timeout=90)
            self.assertEqual((missing.returncode, missing.stdout), (2, b""))
            self.assertIn(b"tracker input error: beads.db:", missing.stderr)
            self.assertIn(b"Omit --from-db", missing.stderr)
            self.assertFalse((root / ".beads/beads.db").exists())
            record("export_only", command=checker, ids=len(ids), edges=sum(edges.values()),
                   expected=int(bool(errors)), actual=run.returncode, missing_db=missing.returncode,
                   violations=len(errors), sha256=before)
        self.assertEqual(hashlib.sha256(source.read_bytes()).hexdigest(), before)

    def test_one_unflushed_child(self):
        parent = node("wp", "WP-01", "M1")
        base = node("bd", "BD-0001", "M1", "wp")
        other = node("earlier", "BD-0002", "M0", "wp")
        base["dependencies"].append(block("earlier"))
        child = node("bd.1", "BD-0001.1", "M1", "bd")
        child["dependencies"].append(block("earlier"))
        exported, same = views([other, base, parent])
        reordered, advanced = views([child, parent, other, base])
        self.assertEqual(keys(exported), keys(same))
        self.assertEqual(keys(reordered), keys(advanced))
        self.assertFalse(compare_sources(exported, same)[2])
        self.assertFalse(compare_sources(reordered, advanced)[2])
        self.assertTrue(compare_sources(exported, advanced)[2])
        expected = dict(export_only=0, database_only=1, changed=0, first_id="bd.1", field="database_only")
        self.assertEqual(source_difference(exported, advanced), expected)
        self.assertEqual(source_difference(same[::-1], reordered[::-1]), expected)
        shared = [r for r in advanced if r["id"] != child["id"]]
        self.assertEqual(keys(exported), keys(shared))
        self.assertEqual(identity(exported, "shared"), identity(shared, "shared"))
        self.assertEqual(keys(advanced)[1] - keys(exported)[1], keys([child])[1])
        for rows in (exported, same, reordered, advanced):
            self.assertEqual(check_graph(rows, "live"), ([], []))
        self.assertEqual([r["id"] for r in advanced], sorted(r["id"] for r in reordered))
        record("one_unflushed_child", export=identity(exported, "export"),
               advanced=identity(advanced, "database"), difference=expected)

    def test_nested_rule_34(self):
        owner = node("owner", "WP-32", "MP", wp="WP-32")
        early = node("early", "BD-0331", "M1", "owner", wp="WP-32")
        group = node("wp", "WP-01", "M0")
        target = node("target", "BD-0007", "M0", "wp")
        child = node("child", "BD-0007.1", "MP", "target")
        sibling = node("sibling", "BD-0332", "M1", "wp")
        owner["dependencies"].append(block("target"))
        graph = [owner, early, group, target, child, sibling]

        def findings(rows):
            left, right = (check_graph(view, "live") for view in views(rows))
            self.assertEqual(left, right)
            self.assertEqual(left[1], [])
            self.assertFalse(any("BD-0332" in error for error in left[0]), left)
            return left[0]

        self.assertEqual(findings(graph), [])  # MP is unordered on both sides.
        path = "BD-0007.1 <- BD-0007 <- WP-32 <- BD-0331"
        child["labels"] = ["ms:M2", "wp:WP-07"]
        self.assertEqual(findings(graph), [
            "§44.4 rule 34: BD-0331's closure reaches BD-0007.1 via " + path,
            "milestone order: BD-0331 (M1) waits on BD-0007.1 (M2) via " + path])
        child["labels"] = ["ms:MP", "wp:WP-01"]
        for key in ("BD-0036", "BD-0305"):
            child["dependencies"] = [child["dependencies"][0], block("forbidden")]
            errors = findings(graph + [node("forbidden", key, "M1", "wp")])
            self.assertEqual(errors, [f"§44.4 rule 34: BD-0331's closure reaches {key} via {key} <- {path}"])
        child["dependencies"][1] = block("early")
        cycle = findings(graph)
        self.assertEqual(len(cycle), 1)
        self.assertTrue(cycle[0].startswith("blocking cycle: "))
        self.assertIn("child", cycle[0])
        self.assertIn("early", cycle[0])
        record("nested_rule_34", path=path, cycle=cycle[0], defects=["WP-07", "M2", "BD-0036", "BD-0305"])

    def test_mixed_source_rejected(self):
        rows = [node("a", "WP-01", "M0"), node("b", "WP-02", "M1")]
        uri = "file:bdx0054?mode=memory&cache=shared"
        attempts = []
        with closing(sqlite3.connect(uri, uri=True)) as writer:
            populate(writer, rows)

            def advance():
                with writer:
                    writer.execute("UPDATE issues SET status='blocked' WHERE id='b'")
                    writer.execute("INSERT INTO dependencies VALUES ('b', 'a', 'blocks', '{}')")

            # A trace callback holds SQLite's internal btree lock on some builds.
            # Interleave at the Python boundary, before stepping the next query.
            class Interleaved(sqlite3.Connection):
                def execute(self, sql, *args):
                    if sql.endswith(" FROM labels"):
                        try:
                            advance()
                        except sqlite3.OperationalError as exc:
                            attempts.append(str(exc))
                        else:
                            attempts.append("committed")
                    return super().execute(sql, *args)

            with closing(sqlite3.connect(uri, uri=True, factory=Interleaved)) as reader:
                before = read_snapshot(reader)
                self.assertTrue(reader.in_transaction)
                self.assertEqual(reader.execute("PRAGMA query_only").fetchone()[0], 1)
            self.assertEqual(len(attempts), 1)
            self.assertIn("locked", attempts[0])
            self.assertFalse(compare_sources(rows, before)[2])
            advance()
            with closing(sqlite3.connect(uri, uri=True)) as reader:
                after = read_snapshot(reader)
        self.assertEqual((after[1]["status"], after[1]["dependencies"][0]["depends_on_id"]), ("blocked", "a"))
        for field, difference in (("status", dict(status="blocked")), ("edges", dict(dependencies=[block("a")]))):
            changed = [before[0], dict(before[1], **difference)]
            self.assertTrue(compare_sources(before, changed)[2])
            self.assertEqual(source_difference(before, changed), dict(
                export_only=0, database_only=0, changed=1, first_id="b", field=field))
        with self.assertRaisesRegex(ValueError, "b has an edge from a"):
            parse_export([json.dumps(dict(rows[1], dependencies=[dict(block("a"), issue_id="a")]))])
        record("mixed_source_rejected", during=attempts[0], after=source_difference(before, after))

    def test_no_provenance_wildcard(self):
        # Freeze the pre-research seed, then replay only the real reviewed amendment.
        # Additional live work cannot rescue a missing seed or hide an unrelated edge.
        frozen = read_export(FROZEN)
        a, b = INDICATOR
        current = {r["id"]: r for r in read_export(EXPORT)}
        approved, = [e for e in current[a]["dependencies"] if e["depends_on_id"] == b]
        self.assertEqual(json.loads(approved["metadata"]), ORIGIN)
        self.assertEqual(validate_seed(ROOT, frozen, "planning")[0], [])
        next(r for r in frozen if r["id"] == a)["dependencies"].append(approved)
        frozen.append(current[b])
        control, sql = views(frozen)
        self.assertEqual(keys(control), keys(sql))
        self.assertFalse(compare_sources(control, sql)[2])
        for rows in (control, sql):
            self.assertEqual(validate_seed(ROOT, rows, "live")[0], [])
            self.assertEqual(validate_seed(ROOT, rows, "planning")[0],
                             ["BD-0203: blocks differ: missing [] unsanctioned extra ['frr:BDX-0033']"])
            victim = next(r for r in rows if r["external_ref"] == "frr:BD-0001")
            other = [r for r in rows if r is not victim]
            wrong = dict(approved, issue_id=victim["id"])
            damaged = other + [dict(victim, dependencies=victim["dependencies"] + [wrong])]
            errors = validate_seed(ROOT, damaged, "live")[0]
            self.assertEqual(errors, [f"unreviewed indicator edge {victim['id']} -> {b}",
                                      "BD-0001: blocks differ: missing [] unsanctioned extra ['frr:BDX-0033']"])
            self.assertTrue(any("missing ['BD-0001']" in e for e in validate_seed(ROOT, other, "live")[0]))
            changed = other + [dict(victim, acceptance_criteria="unreviewed")]
            self.assertEqual(validate_seed(ROOT, changed, "live")[0], ["BD-0001: acceptance differs"])
        record("no_provenance_wildcard", approved=[a, b], rejected=[victim["id"], b],
               ids=len(control), edges=sum(keys(control)[1].values()))


if __name__ == "__main__":
    unittest.main()
