"""BD-0039. Audit admitted fixture reads independently of the carrier's link walk."""

import json
from pathlib import Path
import re
import runpy
import sys

HERE = Path(__file__).resolve().parent
PREVIEW = runpy.run_path(str(HERE / "net_coverage_by_country.py"))
SOURCE = runpy.run_path(str(HERE / "net_carrier_build.py"))
require = PREVIEW["require"]
# BLAKE3 of the input labels "test prior", "roster", and "resolved-cut"
# in the isolated deployment. A changed grant cannot change the ledger.
PRIOR = {"seq": 0, "root": "346b717683a4a14a446743df185b29c3a597a3565dec5845988c746234b2be80"}
ROSTER = "26a6f1e9bf6e0f3bd0a2084cd8752abdc4ccc0f4b0a122997bf2f229f2808fcc"
CUT = "245412f9b7e2850469f7291dc8def7635cd464369903153730d6084e7721511e"


def inventory():
    full = PREVIEW["inventory"]()
    return {key: full[key] for key in SOURCE["source_lengths"]()}


def capture(run, step):
    return json.loads((run / "steps" / step / "envelope.json").read_bytes())


def decode(wire):
    pin = SOURCE["pins"]()
    data = wire["data"]
    require(wire["event"] == "frr.net.coverage/1" and data["verb"] == "net.coverage"
            and data["served"] is True and data["admitted"] is True
            and data["support"] == "BoundReleaseSet" and wire.get("refusal") is None,
            "not a served coverage read")
    require(wire["reality"] == "no-claim" and wire["read_scope"] == "record"
            and wire["claim_type"] == "Parity" and not any(wire["flags"].values()), "scope")
    anchor = f"{PRIOR['seq']}:{PRIOR['root']}"
    require(wire["anchor_before"] == wire["anchor_after"] == anchor
            and data["before"] == data["after"] == PRIOR and data["evidence_cut"] == CUT,
            "ledger or cut changed")
    manifest, replay = data["manifest"], data["parity"]
    require(manifest["expected_predecessor"] is None and manifest["expected_roster"] == ROSTER,
            "unexpected release coordinates")
    require(set(manifest["members"]) == set(pin["members"]), "wrong members")
    for role, original in pin["members"].items():
        member = manifest["members"][role]
        # This grant includes net.coverage. The project-only admission
        # cannot be reused even though the sealed snapshots are identical.
        require(member["snapshot"] == original["snapshot"]
                and member["interpretation"] == original["interpretation"]
                and re.fullmatch("[0-9a-f]{64}", member["admission"])
                and member["admission"] != original["admission"], f"unbound {role}")
    require(replay["features"] == 18 and replay["feature_root"] == pin["feature_root"],
            "source mirror changed")
    ids = [data["projection_receipt"], replay["receipt"], wire["data_digest"],
           data["admitted_inputs"], manifest["coherence"], manifest["digest"], replay["graph_digest"]]
    require(len(set(ids)) == len(ids) and all(re.fullmatch("[0-9a-f]{64}", x) for x in ids),
            "invalid or conflated digests")
    require(wire["artifact_digest"] == "blake3:" + wire["data_digest"]
            and wire["receipt_refs"] == ["blake3:" + x for x in ids[:2]], "receipt references")
    require(data["countries"] == ["CA", "MX", "US"] and set(data["rows"]) == set(data["countries"]),
            "missing country")
    require(data["respondent_assignments"] == "Supplied", "lost assignments")
    for code, row in data["rows"].items():
        require(row["country"] == code and row["provisional_identity"] is (code == "MX")
                and row["manifest"] == manifest["digest"] and row["support"] == data["support"]
                and row["coherence_receipt"] == manifest["coherence"]
                and row["admitted_inputs"] == data["admitted_inputs"]
                and row["ceiling"] == "M0ExactPin" and row["coherence"] == "StructuralOnly"
                and row["narn_parity"] == "Pass", f"{code} release or support")
        for which, role, src in (("lines", "NarnLines", "SRC-NA-001"), ("nodes", "NarnNodes", "SRC-NA-002")):
            require(row[which]["source"] == src and row[which]["revision"] == pin["members"][role]["snapshot"],
                    f"{code} {which} binding")
    return data


def countries(data):
    source = inventory()
    require(data["coverage_scope"] == "All", "control scope")
    bins = sum(PREVIEW["check_row"](code, row, source) for code, row in data["rows"].items())
    spec = json.loads(PREVIEW["FIXTURE"].read_bytes())
    require(data["residuals"] == PREVIEW["allocations"](source, spec, {}), "control allocations")
    return {"countries": len(data["rows"]), "arcs": len(source), "bins": bins,
            "source_mm": sum(a["length_mm"] for a in source.values())}


def residuals(control, data):
    source = inventory()
    spec = json.loads(PREVIEW["FIXTURE"].read_bytes())
    require(spec["omit_projected_arcs"] == [900034], "wrong intervention")
    for key in ("manifest", "admitted_inputs", "evidence_cut", "before", "after"):
        require(control[key] == data[key], f"changed {key}")
    require(data["projection_receipt"] != control["projection_receipt"], "unchanged projection")
    require(data["coverage_scope"] == "UsOnly" and data["rows"]["US"] == control["rows"]["US"],
            "US fallback")
    ca = data["rows"]["CA"]
    require(ca["disposition"] == {"kind": "Omitted", "country": "CA", "fallback": "UsOnly",
                                  "reasons": [{"peer_failed": "MX"}]}
            and {**ca, "disposition": {"kind": "Included"}} == control["rows"]["CA"],
            "wrong peer fallback")
    require(data["parity"]["graph_digest"] == control["parity"]["graph_digest"],
            "raw graph changed with carrier")
    mx = data["rows"]["MX"]
    require(mx["verdict"] == "Fail" and mx["reasons"] == ["Uncovered"]
            and mx["disposition"] == {"kind": "Omitted", "country": "MX", "fallback": "UsOnly",
                                      "reasons": ["Uncovered"]}, "silent omission")
    mm = source[900034]["length_mm"]
    gap = {"source": "SRC-NA-001", "revision": mx["lines"]["revision"], "fra_arc_id": 900034,
           "from_mm": 0, "to_mm": mm}
    expected = dict(control["rows"]["MX"]["coverage"], covered_mm=0, uncovered=[gap],
                    by_parent={"SRC-NA-001": {"source_arc_mm": mm, "covered_mm": 0}})
    require(mx["coverage"] == expected, "raw rows masked the gap")
    require(mx["by_net"] == {**control["rows"]["MX"]["by_net"], "M": expected}, "wrong MX class gap")
    groups = PREVIEW["allocations"](source, spec, {900034: gap})
    require(data["residuals"] == groups, "wrong respondent, state or interval union")
    return {"groups": len(groups), "gaps": 1, "unavailable_mm": mm}


def inspect(run, step, plant):
    wire = capture(run, "capture")
    # Reader plants operate on private objects. The recorded Cab bytes
    # and both SHA-256 and BLAKE3 checks remain independently verifiable.
    if step == "countries" and plant == "missing_country":
        wire["data"]["rows"].pop("CA")
    control = decode(wire)
    if step == "countries":
        return countries(control)
    require(step == "residuals", "unknown coverage step")
    data = decode(capture(run, "mexico"))
    if plant == "raw_rows":
        data["rows"]["MX"]["coverage"] = control["rows"]["MX"]["coverage"]
    return residuals(control, data)


if __name__ == "__main__":
    directory, name, mutation = Path(sys.argv[1]), *sys.argv[2:]
    try:
        result, code = inspect(directory, name, mutation), 0
    except (KeyError, TypeError, ValueError, OSError) as error:
        result, code = {"error": str(error)}, 2
        print(error, file=sys.stderr)
    with (directory / f"{name}.json").open("x", encoding="utf-8") as out:
        print(json.dumps(result, sort_keys=True), file=out)
    sys.exit(code)
