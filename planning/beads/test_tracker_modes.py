"""BDX-0044. Exercise both real validators with isolated in-memory mutations."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
EXPORT = ROOT / ".beads/issues.jsonl"
sys.path.insert(0, str(HERE))
from check_tracker import validate
from verify_seed import INDICATOR, ORIGIN, compare_sources, read_export, validate_seed


class ShortlineClosure(unittest.TestCase):
    """BD-0082. Include blockers introduced only by a child of the generator."""

    def test_closure_rule_34_parent(self):
        graph = read_export(EXPORT)
        by_ref = {r.get("external_ref"): r for r in graph}
        parent = by_ref["frr:BD-0082"]
        children = [by_ref[f"frr:BD-0082.{n}"] for n in range(1, 5)]
        for child in children:
            self.assertTrue(any(d["type"] == "parent-child" and d["depends_on_id"] == parent["id"]
                                for d in child["dependencies"]), child["id"])

        def findings(rows):
            errors, _, _ = validate(ROOT, rows, "live")
            return [e for e in errors if e.startswith("§44.4 rule 34: BD-0082's closure")]

        self.assertEqual(findings(graph), [])
        parser = next(r for r in graph if "wp:WP-07" in r.get("labels", [])
                      and (r.get("external_ref") or "").startswith("frr:BD-"))
        for child, target in zip(children, [parser, by_ref["frr:BD-0036"],
                                             by_ref["frr:BD-0305"], parser], strict=True):
            with self.subTest(child=child["id"], forbidden=target["id"]):
                changed = deepcopy(child)
                changed["dependencies"].append({"type": "blocks", "depends_on_id": target["id"]})
                detected = findings([changed if r is child else r for r in graph])
                self.assertEqual(len(detected), 1)
                self.assertIn(child["external_ref"][4:], detected[0])
                self.assertIn(target["external_ref"][4:], detected[0])
                print(detected[0], file=sys.stderr)


class TrackerModes(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.graph = read_export(EXPORT)
        errors, _, _ = validate(ROOT, cls.graph, "live")
        if errors:
            raise AssertionError(f"live control failed: {errors[:4]}")
        cls.by_ext = {r["external_ref"][4:]: r for r in cls.graph}

    def changed(self, *keys):
        edits = {key: deepcopy(self.by_ext[key]) for key in keys}
        return [edits.get(r["external_ref"][4:], r) for r in self.graph], edits

    def reject(self, rows, fragment, epoch="live", baseline=None):
        errors, _, _ = validate(ROOT, rows, epoch, baseline)
        matched = next((e for e in errors if fragment in e), None)
        self.assertIsNotNone(matched, f"missed {fragment}: {errors[:3]}")
        print(f"{epoch} rejected {matched}", file=sys.stderr)

    def test_epoch_distinguishes_closure(self):
        closed = next(r for r in self.graph if r["status"] == "closed"
                      and r["external_ref"].startswith("frr:BD-"))
        key = closed["external_ref"][4:]
        self.reject(self.graph, f"frr:{key}: status closed", "planning")
        rows, edits = self.changed(key)
        edits[key]["close_reason"] = ""
        self.reject(rows, f"frr:{key}: closed without a date or reason")
        missing = [r for r in self.graph if r["external_ref"] != "frr:BD-0001"]
        for epoch in ("planning", "live"):
            errors = validate_seed(ROOT, missing, epoch)[0]
            self.assertTrue(any(e.startswith("beads ") for e in errors), errors[:2])
            self.reject(missing, "issues missing relative to baseline", epoch, EXPORT)

    def test_indicator_use_only(self):
        a, b = INDICATOR
        self.assertEqual(validate_seed(ROOT, self.graph, "live")[0], [])
        self.reject(self.graph, "unsanctioned extra ['frr:BDX-0033']", "planning")
        for defect in ["absent", "reverse", "duplicate", "plan", "note", "rule", "extra"]:
            with self.subTest(defect=defect):
                rows, edits = self.changed("BD-0203", "BDX-0033", "BD-0001")
                deps = edits["BD-0203"]["dependencies"]
                edge = next(d for d in deps if d["depends_on_id"] == b)
                fragment = f"expected exactly one {a} -> {b}"
                if defect in ("absent", "reverse"):
                    deps.remove(edge)
                    if defect == "reverse":
                        edits["BDX-0033"]["dependencies"].append(dict(edge, issue_id=b, depends_on_id=a))
                        fragment = f"unreviewed indicator edge {b} -> {a}"
                elif defect == "extra":
                    extra = edits["BD-0001"]
                    extra["dependencies"].append(dict(edge, issue_id=extra["id"]))
                    fragment = f"unreviewed indicator edge {extra['id']} -> {b}"
                elif defect == "duplicate":
                    deps.append(edge.copy())
                else:
                    edge["metadata"] = json.dumps({**ORIGIN, defect: ORIGIN[defect] + " tariff"})
                self.reject(rows, fragment)

    def test_structure_survives(self):
        def add_block(edits, key, target, origin="polish round test"):
            edits[key]["dependencies"].append(dict(
                type="blocks", issue_id=edits[key]["id"], depends_on_id=self.by_ext[target]["id"],
                metadata=json.dumps({"plan": origin})))

        rows, edits = self.changed("BD-0001")
        edits["BD-0001"]["description"] = edits["BD-0001"]["description"].replace(
            "## Why this bead exists", "## Why this bead existsXYZ")
        self.reject(rows, "heading missing: ## Why this bead exists")
        description = self.by_ext["BD-0001"]["description"]
        edits["BD-0001"]["description"] = description.replace("## Tests", "").rstrip() + "\n## Tests"
        self.reject(rows, "heading out of order: ### Unit tests")
        rows, edits = self.changed("BD-0007.1")
        parent = next(d for d in edits["BD-0007.1"]["dependencies"] if d["type"] == "parent-child")
        parent["depends_on_id"] = self.by_ext["BD-0001"]["id"]
        self.reject(rows, "wrong parent")
        rows, edits = self.changed("BD-0001", "BD-0331")
        add_block(edits, "BD-0001", "BD-0331")
        add_block(edits, "BD-0331", "BD-0001")
        self.reject(rows, "blocking cycle")
        rows, edits = self.changed("BD-0331")
        add_block(edits, "BD-0331", "BD-0257.1", "")
        self.reject(rows, "has no origin metadata")
        self.reject(rows, "milestone order: BD-0331 (M1) waits on BD-0257.1 (M6)")
        rows, edits = self.changed("BD-0331", "BD-0001")
        add_block(edits, "BD-0331", "BD-0001")
        add_block(edits, "BD-0001", "BD-0036")
        self.reject(rows, "§44.4 rule 34: BD-0331's closure reaches BD-0036 via BD-0036 <- BD-0001")

    def test_source_identity(self):
        selected, other, drift = compare_sources(self.graph)
        self.assertEqual((selected["source"], other, drift), ("export", None, None))
        db, export, drift = compare_sources(self.graph, self.graph[:-1])
        self.assertEqual((db["source"], export["source"]), ("database", "export"))
        self.assertTrue(drift)
        self.assertEqual(db["issues"] + 1, export["issues"])
        copy = list(reversed(self.graph))
        self.assertFalse(compare_sources(self.graph, copy)[2])
        copy[0] = dict(copy[0], title="changed")
        self.assertTrue(compare_sources(self.graph, copy)[2])
        print(f"source mismatch detected at {db['issues']} vs {export['issues']} and at equal counts", file=sys.stderr)


if __name__ == "__main__":
    unittest.main()
