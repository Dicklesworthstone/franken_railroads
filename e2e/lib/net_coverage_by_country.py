"""Independent BD-0039 checks of actual Cab envelopes against the pinned inventory."""

from collections import defaultdict
import json
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[2]
SOURCES = ROOT / "fixtures" / "ingest"
FIXTURE = ROOT / "crates/frr-cli/tests/fixtures/net_mx_omission.json"
CLASSES = {*"MSYOIXART", "Unconfirmed"}


def require(value, message):
    if not value:
        raise ValueError(message)


def inventory():
    path = SOURCES / "SRC-NA-001/1.0/expected_rows.jsonl"
    arcs = [json.loads(line) for line in path.read_text().splitlines()]
    require(len(arcs) == len({a["arc"] for a in arcs}) == 20, "unexpected excerpt inventory")
    return {a["arc"]: a for a in arcs}


def envelope(run, step):
    path = run / "steps" / step / "envelope.json"
    return decode(json.loads(path.read_bytes()))


def decode(env):
    data = env["data"]
    require(env["event"] == "frr.net.coverage/1" and data["served"] is True, "wrong Cab response")
    require(env["reality"] == "no-claim" and data["admitted"] is False, "excerpt promoted")
    require(re.fullmatch("[0-9a-f]{64}", env["data_digest"]), "missing data digest")
    require(env["artifact_digest"] == "blake3:" + env["data_digest"], "unbound report digest")
    for role, source in (("lines", "SRC-NA-001"), ("nodes", "SRC-NA-002")):
        pin = json.loads((SOURCES / source / "1.0/snapshots.json").read_bytes())
        require(data[role] == pin["input"]["snapshot"], f"wrong {role} snapshot")
    return data


def check_union(measures, total):
    require(measures["source_arc_mm"] == measures["covered_mm"] == total, "wrong source union")
    require(measures["uncovered"] == measures["overlaps"] == [], "unexpected gap or overlap")
    require(measures["by_parent"] == {
        "SRC-NA-001": {"source_arc_mm": total, "covered_mm": total}
    }, "wrong parent accounting")
    require(measures["routed_mm"] == 0, "coverage presented as traversal")


def check_row(code, row, source):
    arcs = [a for a in source.values() if a["country"] == code]
    lengths = row["lengths"]
    require(lengths["arcs"] == len(arcs) and lengths["over"] == 0
            and lengths["passes"] is True and lengths["geodesic_mm"] > 0, f"{code} lengths")
    require(row["zero_length_links"] == 0 and row["verdict"] == "Pass"
            and row["reasons"] == [] and row["disposition"] == {"kind": "Included"},
            f"{code} unexpected disposition")
    check_union(row["coverage"], sum(a["length_mm"] for a in arcs))
    require(set(row["by_net"]) == CLASSES, f"{code} classes")
    for net, part in row["by_net"].items():
        check_union(part, sum(a["length_mm"] for a in arcs if
                              (a["net"] if a["net"] in CLASSES else "Unconfirmed") == net))
    for name in ("closed_components", "self_loops", "parallel_pairs"):
        require(row["coverage"][name] == sum(x[name] for x in row["by_net"].values()),
                f"{code} dropped {name}")
    return len(row["by_net"])


def countries(data):
    source = inventory()
    require(set(data["rows"]) == {"US", "CA", "MX"}, "missing country")
    require(data["synthetic"] is False and data["coverage_scope"] == "All", "wrong scope")
    require(data["respondent_assignments"] == "Unavailable" and data["residuals"] == [],
            "source ownership candidates treated as R-1 respondents")
    require(data["arcs"] == len(source), "wrong source count")
    total = sum(a["length_mm"] for a in source.values())
    require(data["coverage"]["source_arc_mm"] == data["coverage"]["covered_mm"] == total,
            "wrong aggregate")
    bins = 0
    for code, row in data["rows"].items():
        require(row["country"] == code and row["provisional_identity"] is (code == "MX"),
                f"{code} identity")
        for role, src in (("lines", "SRC-NA-001"), ("nodes", "SRC-NA-002")):
            require(row[role]["source"] == src and row[role]["revision"] == data[role],
                    f"{code} {role} release")
        require(row["manifest"] is None and row["coherence"] is None
                and row["support"] == "UnadmittedExcerpt" and row["narn_parity"] == "Unavailable",
                f"{code} unsupported release claim")
        bins += check_row(code, row, source)
    return {"countries": len(data["rows"]), "arcs": len(source), "bins": bins, "source_mm": total}


def allocations(source, spec, gaps):
    assignments = defaultdict(set)
    for item in spec["fixture_allocations"]:
        require(source[item["arc"]]["state"] == item["state"], "wrong state assignment")
        assignments[item["respondent"], item["state"]].add(item["arc"])
    expected = []
    for (name, state), keys in sorted(assignments.items()):
        spans = [gaps[k] for k in sorted(keys.intersection(gaps))]
        expected.append({"respondent": name, "state": state, "intervals": spans,
                         "unavailable_mm": sum(s["to_mm"] - s["from_mm"] for s in spans)})
    return expected


def residuals(control, data):
    source = inventory()
    spec = json.loads(FIXTURE.read_bytes())
    require(control["carrier_root"] != data["carrier_root"], "unchanged projected carrier")
    require(data["synthetic"] is True and data["fixture"] == "fixture:mx-omission"
            and data["respondent_assignments"] == "Fixture", "wrong planted fixture")
    require(data["arcs"] == len(source) and data["coverage_scope"] == "UsOnly", "lost denominator")
    require(data["rows"]["US"] == control["rows"]["US"], "US changed under omission")
    removed = set(spec["omit_projected_arcs"])
    gaps = {k: {"source": "SRC-NA-001", "revision": spec["lines_snapshot"], "fra_arc_id": k,
                "from_mm": 0, "to_mm": source[k]["length_mm"]} for k in removed}
    missing = sum(g["to_mm"] for g in gaps.values())
    mx = data["rows"]["MX"]
    require(mx["verdict"] == "Fail" and mx["disposition"] == {
        "kind": "Omitted", "country": "MX", "reasons": ["Uncovered"], "fallback": "UsOnly"
    }, "silent omission")
    require(mx["coverage"]["source_arc_mm"] == missing and mx["coverage"]["covered_mm"] == 0
            and mx["coverage"]["uncovered"] == list(gaps.values()), "raw rows masked the gap")
    require(data["coverage"]["source_arc_mm"] == control["coverage"]["source_arc_mm"]
            and data["coverage"]["covered_mm"] + missing == data["coverage"]["source_arc_mm"],
            "wrong aggregate after omission")
    expected = allocations(source, spec, gaps)
    require(expected == data["residuals"], "wrong respondent, state or interval union")
    return {"groups": len(expected), "gaps": len(gaps), "unavailable_mm": missing}


def main(run, step, plant=""):
    try:
        control = envelope(run, "capture")
        if step == "countries":
            result = countries(control)
        elif step == "residuals":
            data = envelope(run, "mexico")
            if plant == "raw_rows":
                # Reader negative only. Retain the real Cab output on disk.
                data["rows"]["MX"]["coverage"] = control["rows"]["MX"]["coverage"]
            result = residuals(control, data)
        else:
            raise ValueError(f"unknown step {step}")
        code = 0
    except (ValueError, OSError, KeyError, TypeError) as error:
        result, code = {"error": str(error)}, 2
        print(error, file=sys.stderr)
    with (run / f"{step}.json").open("x", encoding="utf-8") as stream:
        print(json.dumps(result, sort_keys=True), file=stream)
    return code


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), *sys.argv[2:]))
