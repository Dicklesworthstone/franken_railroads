"""BD-0036 offline carrier checks, independent of the projection reducer."""

from collections import defaultdict
from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[2] / "fixtures"
FIXTURE = ROOT / "net" / "structural-only.toml"
ROLES = ("NarnLines", "NarnNodes")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def pins():
    with FIXTURE.open("rb") as file:
        return tomllib.load(file)


def source_lengths():
    """Select by endpoint membership in the two independent excerpt inventories."""
    def rows(layer):
        path = ROOT / "ingest" / f"SRC-NA-00{layer}" / "1.0" / "expected_rows.jsonl"
        return [json.loads(row) for row in path.read_bytes().splitlines()]

    nodes = {row["node"] for row in rows(2)}
    lines = rows(1)
    require(len(nodes) == 30 and len(lines) == 20, "source inventory changed")
    lengths = {}
    for row in lines:
        if {row["from_node"], row["to_node"]} <= nodes:
            mm = (Decimal(row["miles"]) * 1609344).to_integral_value(rounding=ROUND_HALF_UP)
            require(mm == row["length_mm"] and mm > 0, "native MILES mismatch")
            lengths[row["arc"]] = int(mm)
    require(len(lengths) == 18 and sum(lengths.values()) == 25047936, "wrong structural subset")
    return lengths


def check_manifest(doc, pin):
    require(doc["fixture"] is True and doc["verdict"] == "structural_only", "fixture scope")
    for key in ("members", "coherence", "admitted_inputs", "release_set", "version"):
        require(doc[key] == pin[key], f"manifest {key}")
    require(set(doc["members"]) == set(ROLES), "wrong member roles")
    require(doc["feature_root"] == pin["feature_root"] and doc["feature_bytes"] == 15193,
            "publisher mirror")
    lengths = source_lengths()
    require(len(doc["lengths"]) == len(lengths) and dict(doc["lengths"]) == lengths,
            "source lengths")
    return lengths


def partition(lengths, footprints):
    """A sweep by native key. No gap can be paid for by doubling another section."""
    by_key = defaultdict(list)
    for key, lo, hi in footprints:
        require(all(type(n) is int for n in (key, lo, hi)), "non-integer footprint")
        require(key in lengths and 0 <= lo < hi <= lengths[key], "footprint outside source arc")
        by_key[key].append((lo, hi))
    covered = 0
    for key, length in lengths.items():
        cursor = 0
        for lo, hi in sorted(by_key[key]):
            require(lo == cursor, f"gap or overlap on {key} at {cursor}")
            cursor = hi
        require(cursor == length, f"missing support on {key} at {cursor}")
        covered += cursor
    return covered


def check_record(doc, envelope, pin):
    lengths = check_manifest(doc, pin)
    covered = partition(lengths, doc["footprints"])
    data = envelope["data"]
    receipt = data["projection_receipt"]
    require(envelope["event"] == "frr.net.project/1" and data["served"] is True
            and data["verb"] == "net.project" and data["support"] == "BoundReleaseSet"
            and data["level"] == "meso" and data["mode"] == "record"
            and data["region"] == "US,CA,MX", "projection selection")
    require(envelope["reality"] == "no-claim" and envelope["read_scope"] == "record"
            and envelope.get("claim_type") is None and envelope.get("refusal") is None,
            "record scope")
    version = doc["version"]
    anchor = f"{version['seq']}:{version['root']}"
    require(data["before"] == data["after"] == version
            and envelope["anchor_before"] == envelope["anchor_after"] == anchor, "ledger moved")
    require(data["release_set"] == doc["release_set"] and data["members"] == doc["members"]
            and receipt["admitted_inputs"] == doc["admitted_inputs"], "release membership")
    require(data["coherence"] == "StructuralOnly" and receipt["coherence"] == doc["coherence"],
            "coherence")
    require(receipt["share_alike"] is False and receipt["publishable_open"] is True, "lane")
    ref = "blake3:" + pin["receipt"]
    require(envelope["artifact_digest"] == ref and envelope["receipt_refs"] == [ref]
            and receipt["digest"] == pin["receipt"] and receipt["merkle_root"] == pin["root"]
            and data["graph_digest"] == pin["graph"], "receipt binding")
    require(data["length_check"] == {"arcs": len(lengths), "over": 0, "passes": True},
            "geodesic screen")
    require(sum(s["links"] for s in data["shards"]) == receipt["counts"]["links"]
            == doc["links"] == 16 and envelope["page"].get("next_cursor") is None,
            "incomplete link census")
    require(doc["census"] == {"closed_components": 0, "parallel_pairs": 1, "self_loops": 0},
            "source census")
    coverage = receipt["coverage"]
    require(coverage == dict(doc["census"], source_arc_mm=sum(lengths.values()),
                             covered_mm=covered, overlaps=0, uncovered=0, routed_mm=0),
            "source union or census")
    require(receipt["conservation"] == dict(source_mm=covered, projected_mm=covered,
                                            unexplained_mm=0, within_tolerance=True),
            "non-conserving receipt")
    return dict(arcs=len(lengths), links=doc["links"], covered_mm=covered, receipt=receipt["digest"])


def plan(pin):
    def artifact(name, predicate):
        return dict(step=name, kind="artifact_step", required=True, object=name + ".json",
                    predicate="child_exit == 0 && " + predicate)

    def cab(name, predicate, *, output=None, deny=False):
        step = dict(step=name, kind="cab_step", required=True, stateful=not deny,
                    expected_exit=7 if deny else 0,
                    predicate='reality == "no-claim" && read_scope == "record" && ' + predicate,
                    fixture_id="artifact:manifest")
        if output:
            step.update(fixture_id="stdout", expected_digest="blake3:" + output)
        if deny:
            step.update(expected_refusal="RC-330")
        return step

    source = pin["members"]["NarnLines"]["snapshot"]
    record = ('data.served == true && data.mode == "record" && data.level == "meso"'
              ' && data.support == "BoundReleaseSet" && anchor_before == anchor_after'
              f' && artifact_digest == "blake3:{pin["receipt"]}"'
              f' && data.projection_receipt.merkle_root == "{pin["root"]}"')
    steps = [
        artifact("manifest", f'fixture == true && release_set == "{pin["release_set"]}"'
                 ' && verdict == "structural_only" && len(members) == 2'),
        cab("record", record),
        artifact("coverage", 'arcs == 18 && links == 16 && covered_mm == 25047936'
                 f' && receipt == "{pin["receipt"]}"'),
        cab("parity", 'claim_type == "Parity" && data.mode == "narn-parity"'
            f' && data.release == "{source}" && data.feature_root == "{pin["feature_root"]}"'
            ' && data.features == 18 && data.feature_bytes == 15193', output=pin["parity_stdout"]),
        cab("ceiling", 'refusal.code == "RC-330" && refusal.exit == 7', deny=True),
        cab("warm", record, output=pin["record_stdout"]),
        cab("dated", 'data.view == "dated-traversal" && data.as_of == "2026-01-02"'
            ' && data.at_ms == 1767312000000 && data.physical_only == true'
            ' && data.coherence == "StructuralOnly" && data.turns.unverified_join == 1'
            ' && data.turns.Unresolved == 15 && data.turns.Traversable == 0'
            ' && data.spans.Unresolved == 16 && data.spans.Traversable == 0'
            ' && data.projection_receipt.coverage.routed_mm == 0'
            f' && data.projection_receipt.coherence == "{pin["coherence"]}"'),
    ]
    return dict(bead="BD-0036", steps=steps, breakdown={
        "family": "KnownAnswer",
        "setup": "Offline StructuralOnly slice of both NARN excerpts. Two test admissions, one "
                 "dependent turn inference. No operator release, calibration or movement authority.",
    })


def audit(step, plant, pin):
    # All perturbations below affect only private copies for the reader.
    # The Cab capture and manifest on disk are never rewritten.
    if step == "manifest":
        doc = json.loads(subprocess.check_output([sys.argv[3]]))
        if plant == "wrong_member":
            doc["members"]["NarnLines"]["interpretation"] = doc["members"]["NarnNodes"]["interpretation"]
        check_manifest(doc, pin)
        return doc
    doc = json.loads(Path("manifest.json").read_bytes())
    envelope = json.loads(Path("steps/record/envelope.json").read_bytes())
    if plant == "coverage_sum":
        key, lo, hi = doc["footprints"][0]
        doc["footprints"][0] = [key, lo, hi - 1]
        doc["footprints"].append([key, lo, lo + 1])
    elif plant == "drop_coherence":
        del envelope["data"]["projection_receipt"]["coherence"]
    elif plant == "move_anchor":
        envelope["anchor_after"] = "changed"
    return check_record(doc, envelope, pin)


def main():
    step = sys.argv[1]
    pin = pins()
    if step == "plan":
        print(json.dumps(plan(pin)))
    elif step == "snapshot":
        print(pin["members"]["NarnLines"]["snapshot"])
    elif step in ("manifest", "coverage"):
        try:
            result = audit(step, sys.argv[2], pin)
        except (KeyError, TypeError, ValueError, IndexError) as error:
            result = {"error": str(error)}
            print(f"{step} failed: {error}", file=sys.stderr)
        with Path(step + ".json").open("x", encoding="utf-8") as file:
            print(json.dumps(result, sort_keys=True, separators=(",", ":")), file=file)
    else:
        raise ValueError("unknown carrier step")


if __name__ == "__main__":
    main()
