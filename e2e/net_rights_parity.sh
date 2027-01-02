#!/usr/bin/env bash
# BD-0040. Separate the standalone controls from the admitted test host.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$here/lib/runner.sh"
frr="${FRR_BIN:-$(dirname "$FRR_HARNESS_BIN")/frr}"
host="${FRR_NET_CARRIER_BIN:-$(dirname "$FRR_HARNESS_BIN")/examples/net_carrier_fixture}"
case "$host" in /*) ;; *) host="$PWD/$host" ;; esac
grain=grain
stale=superseded
case "${E2E_PLANT:-}" in
    ""|duplicate_cell) ;;
    wrong_traffic) grain=coal ;;
    retained_grant) stale=grain ;;
    *) echo "unknown rights plant" >&2; exit 4 ;;
esac

e2e_plan --spec - <<'JSON'
{
  "bead": "BD-0040",
  "breakdown": {
    "setup": "Open STB filing and NARN excerpts. Standalone controls include a quarantined number check, a junction and a duplicate Canadian subtotal. The separate host uses fixture admissions on 18 resolving arcs and a declared trackage grant. No legal authority."
  },
  "steps": [
    {
      "step": "pins",
      "kind": "artifact_step",
      "required": true,
      "object": "pins.json",
      "predicate": "child_exit == 0 && matched == 3 && source == \"SRC-US-032\" && respondent == \"BNSF\" && year_end == \"2025-12-31\""
    },
    {
      "step": "parity",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71 && data.served == true && data.admitted == false && claim_type == \"Parity\" && data.support == \"UnadmittedExcerpt\" && data.source_table == data.compared_table && data.roster_digest == \"c17a28fe0658ae71b00faa1a56e318e7a00c3c988c2299ecc0b6c9d2a33ddc9e\" && data.report.arithmetic.checked > 0 && len(data.report.arithmetic.differences) == 0 && len(data.report.cells) == 403"
    },
    {
      "step": "known",
      "kind": "artifact_step",
      "required": true,
      "object": "known.json",
      "predicate": "child_exit == 0 && agrees == true && road == 32858 && canada == 116 && bc == 47 && held_out == 16"
    },
    {
      "step": "residuals",
      "kind": "artifact_step",
      "required": true,
      "object": "residuals.json",
      "predicate": "child_exit == 0 && cells == 403 && states == 31 && thresholds == 32 && invalid == 0 && labelled == true && matched_digest == true"
    },
    {
      "step": "query",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71 && data.served == true && data.admitted == false && data.support == \"SyntheticControl\" && data.transit.permission == \"Supported\" && data.local.permission == \"OutsideScope\" && data.local.findings[0].predicate == \"Local\" && data.transit.physical == data.local.physical && data.adjacent.permission == \"Unresolved\" && len(data.adjacent.accepted_handoffs) == 0 && data.confirmed.permission == \"Supported\" && len(data.confirmed.accepted_handoffs) == 1 && data.confirmed.accepted_handoffs[0] == 2 && len(data.confirmed.legs[1].handoff_evidence) == 3"
    },
    {
      "step": "double",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && len(artifact_digest) == 71 && data.served == true && data.admitted == false && claim_type == \"Parity\" && data.support == \"PlantedArithmeticControl\" && data.source_table != data.compared_table && data.report.verdict == \"Fail\" && data.report.failure == \"FiledArithmetic\" && data.report.cells == null && data.report.arithmetic.differences[1].line == 57 && data.report.arithmetic.differences[1].column == \"c\" && data.report.arithmetic.differences[1].filed == 32974 && data.report.arithmetic.differences[1].calculated == 32858"
    },
    {
      "step": "bound",
      "kind": "cab_step",
      "required": true,
      "stateful": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && data.served == true && data.admitted == true && data.support == \"BoundReleaseSet\" && claim_type == \"Parity\" && anchor_before == anchor_after && len(receipt_refs) == 2 && data.manifest.verdict == \"StructuralOnly\" && data.arcs == 18 && data.report.admitted_narn == true && data.report.verdict == \"Fail\" && len(data.report.cells) == 403"
    },
    {
      "step": "bound_cells",
      "kind": "artifact_step",
      "required": true,
      "object": "bound_cells.json",
      "predicate": "child_exit == 0 && same_filing == true && distinct == 403 && identical == 403 && states == 31 && thresholds == 32 && invalid == 0 && agrees == true && labelled == true && matched_digest == true"
    },
    {
      "step": "grain",
      "kind": "cab_step",
      "required": true,
      "stateful": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && data.admitted == true && data.support == \"BoundReleaseSet\" && data.coherence == \"StructuralOnly\" && anchor_before == anchor_after && len(receipt_refs) == 1 && data.service.traffic == \"grain\" && data.answer.connectivity.state == \"Path\" && data.answer.permission == \"Supported\" && len(data.answer.legs) == 1 && len(data.register_claims) == 5"
    },
    {
      "step": "coal",
      "kind": "cab_step",
      "required": true,
      "stateful": true,
      "expected_exit": 0,
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && data.admitted == true && data.support == \"BoundReleaseSet\" && data.coherence == \"StructuralOnly\" && anchor_before == anchor_after && len(receipt_refs) == 1 && data.service.traffic == \"coal\" && data.answer.connectivity.state == \"Path\" && data.answer.permission == \"OutsideScope\" && len(data.answer.legs) == 0 && data.answer.findings[0].predicate == \"Traffic\""
    },
    {
      "step": "superseded",
      "kind": "cab_step",
      "required": true,
      "expected_exit": 3,
      "expected_refusal": "RC-250",
      "predicate": "reality == \"no-claim\" && read_scope == \"record\" && refusal.code == \"RC-250\" && refusal.exit == 3"
    }
  ]
}
JSON

check=$(cat <<'PY'
import hashlib, json, os, pathlib, re, sys
from fractions import Fraction

root = pathlib.Path(os.environ["E2E_REPO"]) / "fixtures"
run = pathlib.Path(os.environ["E2E_RUN_DIR"])
step = sys.argv[1]
roster = root / "net/rights/bnsf-2025.json"
publisher = root / "ingest/SRC-US-094/1.0/quarantine/700-702.txt"

def pins():
    expected = {
        roster: "14ab4472d43dd1dd5117b30b5073f934e48e613d42ff72d2ee885f800bd7f520",
        publisher: "b84a79104d4fa8d7679ea94c8f62001ca1a109be86e392cad07cee8e996a727a",
        root / "ingest/SRC-US-032/1.0/input.xlsx": "7173bff68fd9018b9541eb962ca62aafa7bec95f687ebeec4f3d4d88721b4503",
    }
    hashes = {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in expected}
    binding = json.loads(roster.read_bytes())
    return dict(matched=sum(hashes[str(p.relative_to(root))] == h for p,h in expected.items()),
                sha256=hashes, respondent=binding["respondent"],
                year_end=binding["fiscal_year_end"], source=binding["source"])

def known(env):
    rows = env["data"]["report"]["cells"]
    cells = {(c["area"],c["line"],c["column"]):c["filed"] for c in rows}
    # Only read the test extract here. No text or raw rows enter a Cab report.
    lines = publisher.read_text(encoding="utf-8").splitlines()
    def nums(n):
        return [int(v.replace(",", "")) for v in re.findall(r"[0-9][0-9,]*", lines[n-1])]
    expected = [nums(14)[3]] + [nums(i)[2] for i in (16,17,18,19)]
    observed = [cells["System",line,"c"] for line in (11,13,14,15,16)]
    road = cells["System",57,"c"]
    canada = cells["IncludedCanada",57,"c"]
    bc = [cells["CA-BC",4,k] for k in "bfgh"]
    agrees = (expected == observed == [22925,4,40,31,9858]
              and sum(observed) == road == nums(21)[1]
              and canada == nums(29)[1] and bc == nums(35)[1:-1] == [22,25,47,16]
              and bc[0] + bc[1] == bc[2])
    return dict(agrees=agrees, road=road, canada=canada, bc=bc[2], held_out=bc[3])

def residuals(env):
    data = env["data"]
    report = data["report"]
    rows = report["cells"]
    states = set()
    bad = []
    checked = []
    absolute = Fraction()
    for c in rows:
        area, line, col = c["area"], c["line"], c["column"]
        key = [area,line,col]
        state = c["schedule"] == 702 and area != "AllStates" and col == "b"
        target = state or key == ["System",11,"c"]
        if state:
            states.add(area)
        if (c["threshold"] is not None) != target:
            bad.append(key)
        if c["unsupported"] is not None:
            if c["unexplained"] is not None or (target and c["threshold"] != "Unsupported"):
                bad.append(key)
            if target:
                checked.append("Unsupported")
            continue
        raw = Fraction(c["mapped"]) - c["filed"]
        gap = Fraction(c["unavailable"])
        remaining = raw + gap
        if (Fraction(c["difference"]) != raw or Fraction(c["unexplained"]) != remaining
                or (raw and not c["classes"]) or (gap and "UnavailableCoverage" not in c["classes"])
                or (remaining and "Unexplained" not in c["classes"])):
            bad.append(key)
        if target:
            outcome = "Fail" if 20*abs(remaining) > c["filed"] else ("WithinTarget" if c["filed"] else "Unsupported")
            checked.append(outcome)
            if state:
                absolute += abs(remaining)
            if outcome != c["threshold"]:
                bad.append(key)
    want = "Fail" if "Fail" in checked else ("Unsupported" if "Unsupported" in checked else "WithinTarget")
    if want != report["verdict"] or absolute != Fraction(report["absolute_state_miles"]):
        bad.append("overall")
    return dict(cells=len(rows), states=len(states), thresholds=len(checked),
                invalid=len(bad), first=bad[:1], matched_digest=env["artifact_digest"]=="blake3:"+env["data_digest"],
                labelled="parity" in data["label"].lower() and "reconcil" not in json.dumps(env).lower())

try:
    if step == "pins":
        result = pins()
    elif step == "bound_cells":
        preview = json.loads((run / "steps/parity/envelope.json").read_bytes())
        bound = json.loads((run / "steps/bound/envelope.json").read_bytes())
        data = bound["data"]
        result = {**known(bound), **residuals(bound)}
        def filed(source):
            return {(c["schedule"],c["area"],c["line"],c["column"]):c["filed"] for c in source}
        baseline = filed(preview["data"]["report"]["cells"])
        rows = list(data["report"]["cells"])
        if os.environ.get("E2E_PLANT") == "duplicate_cell":
            rows[-1] = rows[0]
        seen = filed(rows)
        result.update(distinct=len(seen), identical=len(seen.items() & baseline.items()),
                      same_filing=(data["filing_snapshot"] == json.loads(roster.read_bytes())["snapshot"]
                          and data["compared_table"] == data["source_table"] == preview["data"]["source_table"]
                          and data["roster_digest"] == preview["data"]["roster_digest"]))
    else:
        env = json.loads((run / "steps/parity/envelope.json").read_bytes())
        result = {"known":known,"residuals":residuals}[step](env)
except (OSError, ValueError, KeyError, ZeroDivisionError, IndexError, TypeError) as error:
    print(step, type(error).__name__, file=sys.stderr)
    result = {"error":type(error).__name__}
(run / (step+".json")).write_text(json.dumps(result,sort_keys=True)+"\n", encoding="utf-8")
sys.exit(2 if "error" in result else 0)
PY
)
e2e_artifact_step pins pins.json sha256 -- python3 -IB -c "$check" pins
e2e_cab_step parity -- "$frr" --robot net rights parity --r1 fixture:bnsf-2025-v1
e2e_artifact_step known known.json sha256 -- python3 -IB -c "$check" known
e2e_artifact_step residuals residuals.json sha256 -- python3 -IB -c "$check" residuals
e2e_cab_step query -- "$frr" --robot net rights query
e2e_cab_step double -- "$frr" --robot net rights parity --r1 fixture:bnsf-2025-double-canada
snapshot="$(python3 -IB -c 'import json,sys; print(json.load(open(sys.argv[1]))["snapshot"])' "$E2E_REPO/fixtures/net/rights/bnsf-2025.json")"
FRR_NET_CARRIER_CASE=rights-parity e2e_cab_step bound -- "$host" --robot net rights parity --r1 "$snapshot"
e2e_artifact_step bound_cells bound_cells.json sha256 -- python3 -IB -c "$check" bound_cells
FRR_NET_CARRIER_CASE="rights-$grain" e2e_cab_step grain -- "$host" --robot net rights query
FRR_NET_CARRIER_CASE=rights-coal e2e_cab_step coal -- "$host" --robot net rights query
FRR_NET_CARRIER_CASE="rights-$stale" e2e_cab_step superseded -- "$host" --robot net rights query
e2e_finish
