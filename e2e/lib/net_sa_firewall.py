"""BD-0037. Verify linked profiles and receipt observations for the runner."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

REPO = Path(__file__).resolve().parents[2]
TOPOLOGY = REPO / "registries/topology.toml"
OPEN = "frr-cli-firewall-fixture"
BOUND = "frr-cli-sa-firewall-fixture"
TAG = "fixture:lic2-meso-v1"
DB = Path("store/sharealike/odbl.fsqlite")


def require(condition, why):
    if not condition:
        raise ValueError(why)


def load(path):
    return json.loads(path.read_bytes())


def sha256(path):
    with path.open("rb") as binary:
        return "sha256:" + hashlib.file_digest(binary, "sha256").hexdigest()


def check(out, args):
    # Production dispatcher, ordinary child status (CV-8). The runner's
    # process tree is on the build worker. check-deps is offline by default.
    command = [os.environ["FRR_XTASK_BIN"], "check-deps", "--locked", "--out", out, *args]
    result = subprocess.run(command, cwd=REPO, check=False)
    report = load(out / "report.json")
    require(report["check"] == "check-deps", "wrong producer")
    require(report["violations"] == len(report["details"]), "violation count mismatch")
    for hit in report["details"]:
        print(json.dumps(hit, sort_keys=True), file=sys.stderr)
    report["exit"] = result.returncode
    return report


def executable(capture, name, output):
    receipt = load(capture / "receipts" / (name + ".json"))
    root = receipt["root"]
    require(root["id"] == name and root["features"] == ["firewall-fixture"], name)
    build = capture / "build/roots-0"
    binary = build / receipt["binary"]
    require(binary.resolve(strict=True).is_relative_to(build.resolve())
            and root["target"] == ("bin:frr" if name == OPEN else "bin:frr-sa")
            and binary.name == root["target"].removeprefix("bin:"), "wrong binary")
    require(sha256(binary) == receipt["binary_sha256"], "binary changed after capture")
    output.write_text(str(binary) + "\n")
    return receipt["binary_sha256"]


def profiles(report, topology):
    expected = {row["id"] for row in topology["root"]}
    rows = {r["root"]: r for r in report["closures"]}
    require(set(rows) == expected and len(rows) == len(report["closures"]), "missing or duplicate root")
    require(all(r["eligible"] is True for r in rows.values()), "unresolved closure")
    for name in ["frr-cli", OPEN, "frr-net", "frr-net-sa", "frr-cli-sa", BOUND]:
        row = rows[name]
        share = name in ("frr-net-sa", "frr-cli-sa", BOUND)
        packages = {p.split("@", 1)[0] for p in row["packages"]}
        require(row["lane"] == ("sharealike" if share else "open"), name + " lane")
        require(("frr-net-sa" in packages) == share, name + " ShareAlike link")
        require("frr-net" in packages, name + " missing Roadbed")
    return len(rows)


def clean(run, plant):
    topology = tomllib.loads(TOPOLOGY.read_text())
    out = run / "deps"
    args = []
    capture = out
    # Only negative reruns may reuse captured units. Replay runs all rules
    # again. In particular, never accept a saved zero-violation report.
    if os.environ.get("FRR_SA_CONTROL_DIR"):
        require(plant, "positive run needs a fresh workspace capture")
        capture = Path(os.environ["FRR_SA_CONTROL_DIR"]) / "deps"
        for row in topology["root"]:
            name = row["id"]
            args.extend(["--receipt", f"{name}={capture / 'receipts' / (name + '.json')}"])
    report = check(out, args)
    roots = profiles(report, topology)
    source = "presented" if args else "captured"
    for closure in report["closures"]:
        require(closure["evidence"] == source, "wrong build evidence")
        path = Path("receipts") / (closure["root"] + ".json")
        require(closure["receipt"] == str(path), "wrong unit receipt")
        if args:
            require(sha256(capture / path) == sha256(out / path), "changed unit receipt")
    binaries = {name: executable(capture, name, run / target)
                for name, target in [(OPEN, "open.bin"), (BOUND, "bound.bin")]}
    present = run / "present/frr"
    absent = run / "absent/frr"
    present.parent.mkdir()
    (absent / "store").mkdir(parents=True)
    setup = subprocess.run(
        [os.environ["FRR_SA_STORE_TEST"], "native_compartment_round_trip", "--exact", "--nocapture"],
        env={**os.environ, "FRR_SA_PROVISION_FIXTURE": str(present)}, check=True,
        stdout=subprocess.PIPE, text=True)
    print(setup.stdout)
    require("1 passed" in setup.stdout and (present / DB).stat().st_size > 0, "store setup")
    open_db = Path("store/open.fsqlite")
    (absent / open_db).write_bytes((present / open_db).read_bytes())
    return {key: report[key] for key in ("exit", "violations", "ineligible")} | {
        "roots": roots, "evidence": source, "isolated": True, "binaries": binaries,
        "open_store": sha256(present / open_db), "provisioned": separated(run),
    }


def planted(run, plant):
    # Same package, features, target and captured rustc units as step one.
    # Only its licence posture changes. check-deps permits relabelling a
    # captured root, not changing a build selection.
    original = TOPOLOGY.read_text()
    parts = original.split("[[root]]")
    index, = [i for i, part in enumerate(parts) if f'id = "{BOUND}"' in part]
    parts[index] = parts[index].replace('lane = "sharealike"', 'lane = "open"')
    changed = "[[root]]".join(parts)
    expected = tomllib.loads(original)
    row, = [r for r in expected["root"] if r["id"] == BOUND]
    require(row["lane"] == "sharealike", "missing non-Open control")
    row["lane"] = "open"
    require(tomllib.loads(changed) == expected, "more than one posture changed")
    topology = run / "planted.toml"
    topology.write_text(changed)
    receipt = run / "deps/receipts" / (BOUND + ".json")
    args = ["--topology", topology, "--root", BOUND, "--receipt", f"{BOUND}={receipt}"]
    if plant == "accepted_edge":
        # Private negative: check the same Open link against a rule which
        # misses the offending package. The live rules stay untouched.
        rules = (REPO / "registries/closure_rules.toml").read_text()
        target = 'to = ["frr-net-sa"]'
        require(rules.count(target) == 1, "no unique SA ban")
        private = run / "negative-rules.toml"
        private.write_text(rules.replace(target, 'to = ["frr-net-sa-miss"]'))
        args.extend(["--rules", private])
    report = check(run / "edge", args)
    closure, = report["closures"]
    require(closure["root"] == BOUND and closure["lane"] == "open", "wrong planted profile")
    hit = next(iter(report["details"]), {})
    edge = hit.get("edge") or {}
    linked = (closure["eligible"] and hit.get("root") == BOUND
              and (edge.get("from") or "").startswith("frr-cli-sa@")
              and (edge.get("to") or "").startswith("frr-net-sa@")
              and edge.get("to") == hit.get("package") and edge.get("kind") == "normal")
    return {key: report[key] for key in ("exit", "violations", "ineligible")} | {
        "rule": hit.get("rule"), "linked": linked, "edge": edge,
    }


def separated(run):
    a, b = (run / side / "frr" for side in ("present", "absent"))
    return ((a / DB).is_file() and not (b / DB.parent).exists()
            and (a / "store/open.fsqlite").read_bytes() == (b / "store/open.fsqlite").read_bytes())


def receipt(run, step):
    envelope = load(run / "steps" / step / "envelope.json")
    return decode(envelope, step)


def decode(envelope, step):
    data = envelope["data"]
    record = data["projection_receipt"]
    require(envelope["event"] == "frr.net.project/1" and envelope["reality"] == "no-claim", step)
    require(envelope.get("read_scope") == "record", step + " record scope")
    require(envelope.get("claim_type") is None and envelope.get("world_digest") is None, step)
    require(envelope.get("refusal") is None and data["served"] is True, step)
    require(data["fixture"] == TAG and data["admitted"] is False, step)
    require(data["mode"] == "record" and data["level"] == "meso" and data["links"] == 4, step)
    require(record["merkle_root"] == envelope["artifact_digest"], step + " stale root")
    require(re.fullmatch("blake3:[0-9a-f]{64}", record["merkle_root"]), step + " root")
    for value in (data["graph_digest"], record["digest"], envelope["data_digest"]):
        require(re.fullmatch("[0-9a-f]{64}", value), step + " digest")
    require(type(record["share_alike"]) is bool and type(record["publishable_open"]) is bool, step)
    return data


def unchanged(run, plant):
    a, b = (receipt(run, side) for side in ("present", "absent"))
    left, right = (data["projection_receipt"] for data in (a, b))
    if plant == "root_changed":
        # Perturb the private comparison only. Never rewrite Cab evidence.
        r = right["merkle_root"]
        right["merkle_root"] = r[:-1] + ("0" if r[-1] != "0" else "1")
    return {"same": a == b, "present": left, "absent": right,
            "open": all(r["publishable_open"] and not r["share_alike"] for r in (left, right)),
            "separated": separated(run)}


def unused(run, plant):
    a, b = (receipt(run, step) for step in ("present", "bound"))
    record = b["projection_receipt"]
    if plant == "taint_by_rows":
        record.update(share_alike=False, publishable_open=True)
    return dict(record, same_graph=(b["graph_digest"] == a["graph_digest"]
                                    and record["merkle_root"] == a["projection_receipt"]["merkle_root"]
                                    and record["digest"] != a["projection_receipt"]["digest"]))


def surface(_run, plant):
    proc = subprocess.run(
        [os.environ["FRR_SA_SURFACE_TEST"], "no_export_symbol", "--exact", "--nocapture"],
        stderr=subprocess.PIPE, text=True, check=False)
    print(proc.stderr, file=sys.stderr)
    lines = [line.removeprefix("SA_SURFACE ") for line in proc.stderr.splitlines()
             if line.startswith("SA_SURFACE ")]
    payload, = lines
    symbols = json.loads(payload)
    require({"bind", "attach", "canonical", "project"} <= set(symbols),
            "missing capability surface")
    if plant == "export_symbol":
        symbols.append("export")
    return {"symbols": symbols, "exit": proc.returncode,
            "forbidden": [s for s in symbols if re.search("export|publish", s, re.I)]}


def main(step):
    actions = {"clean": clean, "planted": planted, "unchanged": unchanged,
               "unused": unused, "surface": surface}
    try:
        result = actions[step](Path.cwd(), os.getenv("E2E_PLANT", ""))
    except (KeyError, OSError, TypeError, ValueError, subprocess.SubprocessError) as error:
        print(f"{step}: {error}", file=sys.stderr)
        result = {"error": str(error)}
    with open(step + ".json", "x", encoding="utf-8") as stream:
        print(json.dumps(result, sort_keys=True), file=stream)
    return 2 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
