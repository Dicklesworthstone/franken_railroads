#!/usr/bin/env bash
# BD-0327 (`frr-ur0.15`) e2e: pure network schema (`frr-net-schema`, re-exported
# as `frr_net::schema`) build purity, dependency-closure exclusion (OR2-01, OR3-05),
# clean `xtask check-deps`, planted `frr-net-schema -> frr-ingest` refusal naming
# `ban/generated-topology-adapters`, and golden canonical-digest verification.
#
# Runs under `e2e/lib/runner.sh` (BD-0049, §45.2) and validates through
# `frr-harness validate-log` (BD-0048). Every step runs `cargo` or `xtask` as a
# plain child process and is an `artifact_step` over its JSON report (CV-8;
# cargo and xtask exits are never checked against CV-3).
#
# Steps (denominator 5, bead BD-0327):
#   1. build_clean             `cargo build -p frr-net-schema` into a fresh target dir with no snapshots
#   2. closure_pure            `cargo metadata` normal+build closure + dev-deps exclude forbidden crates
#   3. check_deps_clean        `cargo xtask check-deps` on clean tree (`frr-net-schema`, `frr-net`) -> violations == 0
#   4. planted_ingest_refused  `cargo xtask check-deps` on planted `frr-net-schema -> frr-ingest` -> ban/generated-topology-adapters
#   5. golden_digests_match    compiled `canonical_bytes_cross_isa` + committed fixtures/net_schema/canonical_digests.json
#
# Planted negative runs (each must exit 2 at the targeted step):
#   E2E_PLANT=forbidden_dep     injects `frr-ingest` into step 2's metadata check (step 2 fails)
#   E2E_PLANT=planted_accepted  removes both schema guards in the scratch rules (step 4 fails)
#   E2E_PLANT=corrupt_golden    corrupts one digest in step 5 comparison (step 5 fails)
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/runner.sh
source "$HERE/lib/runner.sh"

case "${E2E_PLANT:-}" in
  ""|forbidden_dep|planted_accepted|corrupt_golden) ;;
  *)
    echo "[net_schema_purity] unknown E2E_PLANT=${E2E_PLANT} (expected unset, forbidden_dep, planted_accepted, or corrupt_golden)" >&2
    exit 3
    ;;
esac

case "${XTASK_BIN:-}" in
  ""|/*) ;;
  *) export XTASK_BIN="$PWD/$XTASK_BIN" ;;
esac

_host_triple=""
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)  _host_triple="aarch64-apple-darwin" ;;
  Darwin-x86_64) _host_triple="x86_64-apple-darwin" ;;
  Linux-x86_64)  _host_triple="x86_64-unknown-linux-gnu" ;;
  Linux-aarch64) _host_triple="aarch64-unknown-linux-gnu" ;;
esac

# A caller can pin a specific test binary. Otherwise build the current
# contract test, never an unrelated executable selected by modification time.
SCHEMA_BIN="${SCHEMA_CONTRACT_BIN:-}"
if [ -n "$SCHEMA_BIN" ]; then
  case "$SCHEMA_BIN" in /*) ;; *) SCHEMA_BIN="$PWD/$SCHEMA_BIN" ;; esac
  [ -x "$SCHEMA_BIN" ] || { echo "invalid SCHEMA_CONTRACT_BIN" >&2; exit 3; }
fi
GOLDEN_FILE="$E2E_REPO/fixtures/net_schema/canonical_digests.json"

P1='exit_code == 0 && artifact_exists == true && source_snapshots_present == 0'
P2='exit_code == 0 && len(forbidden_in_closure) == 0 && len(forbidden_in_dev_deps) == 0 && closure_count > 0'
P3='exit_code == 0 && eligible_closures == 2 && ineligible == 0 && violations == 0'
P4='exit_code == 3 && violations == 4 && exact_findings == true && len(checked_roots) == 1 && checked_roots[0] == "frr-net-schema" && len(rules) == 2 && rules[0] == "ban/generated-topology-adapters" && rules[1] == "ban/generated-topology-imports"'
P5='exit_code == 0 && passed == 1 && failed == 0 && computed_count == 12 && golden_count == 12 && golden_valid == true && digest_match == true'

_json() { printf '%s' "$1" | python3 -I -c 'import json,sys; print(json.dumps(sys.stdin.read()))'; }

# Bind the 5-step plan BEFORE running any step (denominator 5, bead BD-0327).
e2e_plan --spec - <<JSON
{
  "bead": "BD-0327",
  "steps": [
    {
      "step": "build_clean",
      "kind": "artifact_step",
      "required": true,
      "object": "step1_build_clean.json",
      "predicate": $(_json "$P1")
    },
    {
      "step": "closure_pure",
      "kind": "artifact_step",
      "required": true,
      "object": "step2_closure_pure.json",
      "predicate": $(_json "$P2")
    },
    {
      "step": "check_deps_clean",
      "kind": "artifact_step",
      "required": true,
      "object": "step3_check_deps_clean.json",
      "predicate": $(_json "$P3")
    },
    {
      "step": "planted_ingest_refused",
      "kind": "artifact_step",
      "required": true,
      "object": "step4_planted_ingest.json",
      "predicate": $(_json "$P4")
    },
    {
      "step": "golden_digests_match",
      "kind": "artifact_step",
      "required": true,
      "object": "step5_golden_digests.json",
      "predicate": $(_json "$P5")
    }
  ]
}
JSON

# Step 1: Clean `cargo build -p frr-net-schema` into a fresh target directory with
# source snapshots absent (`FRR_SNAPSHOT_DIR` pointing at an empty directory).
e2e_artifact_step build_clean step1_build_clean.json "$P1" -- \
  python3 -I -c '
import hashlib, json, os, shutil, subprocess, sys
repo, run_dir, host_triple, out_path = sys.argv[1:5]
empty_snaps = os.path.join(run_dir, "empty_snapshots")
os.makedirs(empty_snaps, exist_ok=True)
target_dir = os.path.join(run_dir, "step1_target")
env = dict(os.environ)
env["CARGO_TARGET_DIR"] = target_dir
env["FRR_SNAPSHOT_DIR"] = empty_snaps
env.setdefault("RCH_TEST_SLOTS", "1")
prefix = ["rch", "exec", "--", "cargo"] if shutil.which("rch") else ["cargo"]
cmd = prefix + [
    "build",
    "-p", "frr-net-schema",
    "--offline",
    "--locked",
    "-j", "1",
    "--message-format=json",
]
if host_triple:
    cmd.extend(["--target", host_triple])
p = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
artifact_path = None
artifact_sha256 = None
for line in p.stdout.splitlines():
    line = line.strip()
    if not line.startswith("{"):
        continue
    try:
        msg = json.loads(line)
    except json.JSONDecodeError:
        continue
    if msg.get("reason") == "compiler-artifact":
        target = msg.get("target", {})
        if target.get("name") in ("frr-net-schema", "frr_net_schema") and "lib" in target.get("kind", []):
            for fn in msg.get("filenames", []):
                if fn.endswith(".rlib") and os.path.isfile(fn):
                    artifact_path = os.path.basename(fn)
                    artifact_sha256 = "sha256:" + hashlib.sha256(open(fn, "rb").read()).hexdigest()
if artifact_sha256 is None and p.returncode == 0:
    for cand in [
        os.path.join(target_dir, host_triple, "debug", "libfrr_net_schema.rlib") if host_triple else "",
        os.path.join(target_dir, "debug", "libfrr_net_schema.rlib"),
    ]:
        if cand and os.path.isfile(cand):
            artifact_path = os.path.basename(cand)
            artifact_sha256 = "sha256:" + hashlib.sha256(open(cand, "rb").read()).hexdigest()
            break
report = {
    "exit_code": p.returncode,
    "artifact_exists": artifact_sha256 is not None,
    "artifact_name": artifact_path,
    "artifact_sha256": artifact_sha256,
    "source_snapshots_present": len(os.listdir(empty_snaps)),
    "stderr_tail": p.stderr.splitlines()[-10:],
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$E2E_REPO" "$E2E_RUN_DIR" "$_host_triple" "$E2E_RUN_DIR/step1_build_clean.json"

# Step 2: `cargo metadata` resolved normal+build closure of `frr-net-schema`
# (dev-dependencies excluded from closure walk, and declared dev-deps audited
# directly per OR3-05).
e2e_artifact_step closure_pure step2_closure_pure.json "$P2" -- \
  python3 -I -c '
import collections, hashlib, json, os, shutil, subprocess, sys
repo, out_path, plant = sys.argv[1:4]
env = dict(os.environ)
env.setdefault("RCH_TEST_SLOTS", "1")
prefix = ["rch", "exec", "--", "cargo"] if shutil.which("rch") else ["cargo"]
cmd = prefix + ["metadata", "--format-version", "1", "--offline", "--locked"]
p = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
forbidden_exact = {"frr-net", "frr-net-sa", "frr-ingest", "frr-infer", "frr-src", "frr-archive"}
def is_forbidden(name: str) -> bool:
    if name == "frr-net-schema":
        return False
    return (
        name in forbidden_exact
        or name.startswith("frr-ingest-")
        or name.startswith("frr-src-")
    )
closure_names = []
forbidden_closure = []
forbidden_dev = []
closure_digest = None
if p.returncode == 0:
    # Strip any leading non-JSON status line emitted before metadata JSON.
    raw = p.stdout
    idx = raw.find("{")
    meta = json.loads(raw[idx:] if idx >= 0 else raw)
    pkgs = meta["packages"]
    id_to_name = {pkg["id"]: pkg["name"] for pkg in pkgs}
    schema_pkg = next(pkg for pkg in pkgs if pkg["name"] == "frr-net-schema")
    schema_id = schema_pkg["id"]
    for dep in schema_pkg.get("dependencies", []):
        if dep.get("kind") == "dev" and is_forbidden(dep["name"]):
            forbidden_dev.append(dep["name"])
    by_id = {n["id"]: n for n in meta["resolve"]["nodes"]}
    visited = {schema_id}
    q = collections.deque([schema_id])
    while q:
        cur = q.popleft()
        closure_names.append(id_to_name[cur])
        node = by_id.get(cur)
        if not node:
            continue
        for dep in node.get("deps", []):
            kinds = dep.get("dep_kinds", [])
            ok_kind = (not kinds) or any(dk.get("kind") in (None, "build") for dk in kinds)
            if not ok_kind:
                continue
            pid = dep["pkg"]
            if pid not in visited:
                visited.add(pid)
                q.append(pid)
    if plant == "forbidden_dep":
        closure_names.append("frr-ingest")
    closure_names = sorted(set(closure_names))
    forbidden_closure = sorted(n for n in closure_names if is_forbidden(n))
    closure_digest = "sha256:" + hashlib.sha256(
        "\n".join(closure_names).encode("utf-8")
    ).hexdigest()
report = {
    "exit_code": p.returncode,
    "closure_count": len(closure_names),
    "closure_digest": closure_digest,
    "forbidden_in_closure": forbidden_closure,
    "forbidden_in_dev_deps": sorted(set(forbidden_dev)),
    "stderr": p.stderr.strip(),
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$E2E_REPO" "$E2E_RUN_DIR/step2_closure_pure.json" "${E2E_PLANT:-}"

# Step 3: `cargo xtask check-deps` on the clean tree (`frr-net-schema` and `frr-net` roots).
e2e_artifact_step check_deps_clean step3_check_deps_clean.json "$P3" -- \
  python3 -I -c '
import json, os, shutil, subprocess, sys
repo, run_dir, host_triple, out_path = sys.argv[1:5]
deps_out = os.path.join(run_dir, "step3_deps")
os.makedirs(deps_out, exist_ok=True)
env = dict(os.environ)
env.setdefault("RCH_TEST_SLOTS", "1")
if os.environ.get("XTASK_BIN"):
    cmd = [os.environ["XTASK_BIN"]]
else:
    prefix = ["rch", "exec", "--", "cargo"] if shutil.which("rch") else ["cargo"]
    cmd = prefix + ["run", "-p", "xtask", "--offline", "--locked", "-j", "1"]
    if host_triple:
        cmd.extend(["--target", host_triple])
    cmd.append("--")
cmd.extend([
    "check-deps",
    "--workspace", repo,
    "--topology", os.path.join(repo, "registries", "topology.toml"),
    "--rules", os.path.join(repo, "registries", "closure_rules.toml"),
    "--out", deps_out,
    "--root", "frr-net-schema",
    "--root", "frr-net",
    "--locked",
])
p = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
rep_path = os.path.join(deps_out, "report.json")
rep = json.load(open(rep_path, encoding="utf-8")) if os.path.isfile(rep_path) else {}
closures = rep.get("closures", [])
details = rep.get("details", [])
report = {
    "exit_code": p.returncode,
    "eligible_closures": sum(1 for c in closures if c.get("eligible")),
    "ineligible": rep.get("ineligible", -1),
    "violations": rep.get("violations", len(details)),
    "rules": sorted({f.get("rule", "") for f in details}),
    "stderr_tail": p.stderr.splitlines()[-10:],
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$E2E_REPO" "$E2E_RUN_DIR" "$_host_triple" "$E2E_RUN_DIR/step3_check_deps_clean.json"

# Step 4: `cargo xtask check-deps` on a scratch workspace fixture planting
# `use frr_ingest::...` inside `frr-net-schema`. Must fail with exit 3 naming
# the forbidden path and the matching declaration, Rust import and linked edge.
e2e_artifact_step planted_ingest_refused step4_planted_ingest.json "$P4" -- \
  python3 -I -c '
import json, os, shutil, subprocess, sys
repo, run_dir, host_triple, out_path, plant = sys.argv[1:6]
ws = os.path.join(run_dir, "step4_ws")
os.makedirs(os.path.join(ws, "crates", "frr-ingest", "src"), exist_ok=True)
os.makedirs(os.path.join(ws, "crates", "frr-net-schema", "src"), exist_ok=True)

open(os.path.join(ws, "Cargo.toml"), "w", encoding="utf-8").write(
    "[workspace]\nresolver = \"2\"\nmembers = [\"crates/frr-ingest\", \"crates/frr-net-schema\"]\n"
)
open(os.path.join(ws, "crates", "frr-ingest", "Cargo.toml"), "w", encoding="utf-8").write(
    "[package]\nname = \"frr-ingest\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
)
open(os.path.join(ws, "crates", "frr-ingest", "src", "lib.rs"), "w", encoding="utf-8").write(
    "pub fn ingest_marker() -> u32 { 42 }\n"
)
open(os.path.join(ws, "crates", "frr-net-schema", "Cargo.toml"), "w", encoding="utf-8").write(
    "[package]\nname = \"frr-net-schema\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n"
    "[dependencies]\nfrr-ingest = { path = \"../frr-ingest\" }\n"
)
open(os.path.join(ws, "crates", "frr-net-schema", "src", "lib.rs"), "w", encoding="utf-8").write(
    "use frr_ingest::ingest_marker;\npub fn planted_schema_call() -> u32 { ingest_marker() }\n"
)

topo_path = os.path.join(ws, "topology.toml")
open(topo_path, "w", encoding="utf-8").write(
    "edge = [\n"
    "  { from = \"frr-net-schema\", to = \"frr-ingest\", kind = \"normal\", feature = \"\" },\n"
    "]\n\n"
    "[[root]]\n"
    "id = \"frr-net-schema\"\n"
    "package = \"frr-net-schema\"\n"
    "target = \"lib\"\n"
    "lane = \"open\"\n"
    "asupersync = \"none\"\n"
)

rules_path = os.path.join(repo, "registries", "closure_rules.toml")
path_rule = "ban/generated-topology-adapters"
import_rule = "ban/generated-topology-imports"
if plant == "planted_accepted":
    # Only this scratch negative drops the two guards. An independent
    # import finding would still reject the edge with just the path ban gone.
    import tomllib
    raw = open(rules_path, encoding="utf-8").read()
    expected = tomllib.loads(raw)
    changed = set()
    for rule in expected["rule"]:
        if rule["name"] in (path_rule, import_rule):
            rule["from"].remove("frr-net-schema")
            changed.add(rule["name"])
    stripped = raw.replace("from = [\"frr-gen\", \"frr-net-schema\"]", "from = [\"frr-gen\"]")
    if changed != {path_rule, import_rule} or tomllib.loads(stripped) != expected:
        raise ValueError("scratch control must remove only the two schema guards")
    rules_path = os.path.join(ws, "closure_rules_planted.toml")
    open(rules_path, "w", encoding="utf-8").write(stripped)

deps_out = os.path.join(run_dir, "step4_deps")
os.makedirs(deps_out, exist_ok=True)
env = dict(os.environ)
env.setdefault("RCH_TEST_SLOTS", "1")
if os.environ.get("XTASK_BIN"):
    cmd = [os.environ["XTASK_BIN"]]
else:
    prefix = ["rch", "exec", "--", "cargo"] if shutil.which("rch") else ["cargo"]
    cmd = prefix + ["run", "-p", "xtask", "--offline", "--locked", "-j", "1"]
    if host_triple:
        cmd.extend(["--target", host_triple])
    cmd.append("--")
cmd.extend([
    "check-deps",
    "--workspace", ws,
    "--topology", topo_path,
    "--rules", rules_path,
    "--out", deps_out,
    "--root", "frr-net-schema",
])
p = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
rep_path = os.path.join(deps_out, "report.json")
rep = json.load(open(rep_path, encoding="utf-8")) if os.path.isfile(rep_path) else {}
details = rep.get("details", [])
rules = sorted({f.get("rule", "") for f in details})
edge = "frr-net-schema -> frr-ingest"
expected_hits = [
    (path_rule, "forbidden path " + edge, "frr-net-schema"),
    (import_rule, "declared edge " + edge, None),
    (import_rule, "crates/frr-net-schema/src/lib.rs:1: forbidden Rust path frr_ingest", None),
    (import_rule, "linked edge " + edge, "frr-net-schema"),
]
hits = [(row.get("rule"), row.get("detail"), row.get("root")) for row in details]
report = {
    "exact_findings": len(hits) == len(expected_hits) and set(hits) == set(expected_hits),
    "checked_roots": [row["root"] for row in rep.get("closures", [])],
    "exit_code": p.returncode,
    "violations": rep.get("violations", len(details)),
    "rules": rules,
    "details": [f.get("detail", "") for f in details],
    "stderr_tail": p.stderr.splitlines()[-10:],
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$E2E_REPO" "$E2E_RUN_DIR" "$_host_triple" "$E2E_RUN_DIR/step4_planted_ingest.json" "${E2E_PLANT:-}"

# Step 5: Verify committed golden digests against `schema_contract::canonical_bytes_cross_isa`.
e2e_artifact_step golden_digests_match step5_golden_digests.json "$P5" -- \
  python3 -I -c '
import hashlib, json, os, re, shutil, subprocess, sys
repo, golden_path, schema_bin, host_triple, out_path, plant = sys.argv[1:7]
env = dict(os.environ)
env.setdefault("RCH_TEST_SLOTS", "1")
if schema_bin and os.path.isfile(schema_bin) and os.access(schema_bin, os.X_OK):
    cmd = [schema_bin, "canonical_bytes_cross_isa", "--exact", "--nocapture"]
else:
    prefix = ["rch", "exec", "--", "cargo"] if shutil.which("rch") else ["cargo"]
    cmd = prefix + [
        "test", "-p", "frr-net-schema",
        "--test", "schema_contract",
        "--offline", "--locked", "-j", "1",
    ]
    if host_triple:
        cmd.extend(["--target", host_triple])
    cmd.extend(["--", "canonical_bytes_cross_isa", "--exact", "--nocapture"])
p = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
combined = p.stdout + "\n" + p.stderr
m = re.search(r"test result: \w+\.\s+(\d+) passed;\s+(\d+) failed;", combined)
passed = int(m.group(1)) if m else 0
failed = int(m.group(2)) if m else 1

golden_raw = open(golden_path, encoding="utf-8").read()
golden = json.loads(golden_raw)
hex64 = re.compile(r"^[0-9a-f]{64}$")
golden_valid = isinstance(golden, dict) and all(
    isinstance(k, str) and isinstance(v, str) and bool(hex64.match(v))
    for k, v in golden.items()
)
committed_sha = "sha256:" + hashlib.sha256(golden_raw.encode("utf-8")).hexdigest()
# Read the test output itself. A different binary or a successful
# zero-test run cannot stand in for the computed table.
tables = re.findall(r"^FRR_NET_DIGESTS=(.+)$", combined, re.MULTILINE)
observed = json.loads(tables[0]) if len(tables) == 1 else {}
if plant == "corrupt_golden" and "link" in observed:
    observed["link"] = "0" * 64
digest_match = (p.returncode == 0 and passed == 1 and failed == 0 and observed == golden)

report = {
    "exit_code": p.returncode,
    "passed": passed,
    "failed": failed,
    "computed_count": len(observed),
    "computed": observed,
    "golden_count": len(golden),
    "golden_valid": golden_valid,
    "golden_sha256": committed_sha,
    "digest_match": digest_match,
    "stderr_tail": p.stderr.splitlines()[-10:],
}
with open(out_path, "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2, sort_keys=True)
    f.write("\n")
' "$E2E_REPO" "$GOLDEN_FILE" "$SCHEMA_BIN" "$_host_triple" "$E2E_RUN_DIR/step5_golden_digests.json" "${E2E_PLANT:-}"

e2e_finish
