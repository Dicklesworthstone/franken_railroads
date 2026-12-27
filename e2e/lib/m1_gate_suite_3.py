"""Replay the indexed GATE-SUITE-3 filings. All output is local to the run."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib

GATE = "GATE-SUITE-3"
FILER = "BD-0081.1"
KEYS = ("suite-parity", "crash-cuts", "isolation", "reopen", "backlog")
LEDGER = Path("docs/delivery")
GATES = LEDGER / "gates" / GATE
KEY_FILE = Path("registries/gate_keys/GATE-SUITE-3.toml")
XTASK = os.environ.get("XTASK_BIN", "xtask")


def require(value, reason):
    if not value:
        raise ValueError(reason)


def run(args, *, check, env=None, cwd=None, stdout=None):
    """Only the launcher's tools execute. Receipt paths are arguments."""
    tool = shutil.which(args[0])
    if not tool or not Path(tool).is_file():
        raise FileNotFoundError(f"missing tool {args[0]}")
    return subprocess.run([str(Path(tool).absolute()), *args[1:]], timeout=900,
                          shell=False, check=check, env=env, cwd=cwd, stdout=stdout)


def read(path):
    return json.loads(path.read_bytes())


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as f:
        f.write(data)


def encode(value):
    return (json.dumps(value, sort_keys=True, allow_nan=False) + "\n").encode()


def digest(path):
    with path.open("rb") as f:
        return "sha256:" + hashlib.file_digest(f, "sha256").hexdigest()


def front(path):
    start, _, body = path.read_text().partition("\n")
    header, end, _ = body.partition("\n+++\n")
    require(start == "+++" and end, f"bad record {path}")
    return tomllib.loads(header)


def registered(root):
    data = tomllib.loads((root / KEY_FILE).read_text())
    keys = {k: v for k, v in data["keys"].items() if "retired" not in v}
    require(data["gate"] == GATE and keys.keys() == set(KEYS),
            f"unregistered set {sorted(keys.keys() ^ set(KEYS))}")
    for key, spec in keys.items():
        want = "Performance" if key == "backlog" else "Integrity"
        require(spec["filer"] == FILER and spec["kind"] == want, f"changed owner or kind for {key}")
    return keys


def indexed(root):
    rows = [json.loads(line) for line in (root / LEDGER / "_index.jsonl").read_bytes().splitlines()]
    old = {r.get("supersedes") for r in rows}
    live = {r["path"]: r["sha256"] for r in rows if r["path"] not in old}
    return live, old


def select(root, key):
    live, old = indexed(root)
    files = [p.relative_to(root) for p in (root / GATES).glob(f"*-{key}.md")
             if str(p.relative_to(root)) not in old]
    require(len(files) == 1, f"expected one current {key} record, found {len(files)}")
    rel, = files
    path = root / rel
    require(not path.is_symlink() and path.resolve().is_relative_to(root)
            and live.get(str(rel)) == digest(path), f"unindexed or changed record {rel}")
    t = front(path)
    require(t["gate"] == GATE and t["check"] == key and t["filer"] == FILER
            and rel.name == f"{t['date']}-{key}.md", f"wrong identity at {rel}")
    return rel, t


def filing(root):
    records = {k: select(root, k) for k in KEYS}
    # A ledger can contain five individually valid checks which never
    # qualified one build. The scope includes the driver version, target,
    # durability profile and the explicit limit on process recovery.
    _, reference = records["suite-parity"]
    for key, (_, t) in records.items():
        require(t["commit"] == reference["commit"], f"different build at {key}")
        require(t["scope"]["Profile"] == reference["scope"]["Profile"],
                f"different native scope at {key}")
    return records


def registry(root, out, add=None):
    args = [XTASK, "registry-check", LEDGER, "--repo", root, "--out", out]
    if add:
        args += ["--index", root / add]
    rc = run(args, check=False).returncode
    r = read(out)
    require("plant" not in r and r["check"] == "ledger" and rc in (0, 3, 8)
            and r["violations"] == len(r["details"]) and (not rc) == (not r["violations"]),
            f"invalid registry-check result {rc}")
    return r


def replay(root, key, receipts, rel, report):
    return run([XTASK, "gate-record", GATE, "--key", key, "--repo", root,
                           "--receipts", *receipts, "--check", rel, "--report", report],
                          check=False).returncode


def bench(out, plant):
    binary = os.environ["FRR_BENCH_BIN"]
    allocation = os.environ.get("BENCH_ALLOCATION", "unpinned")
    original = Path("measurement/receipt.json")
    run([binary, "run", "--workload", "native-backlog", "--allocation",
                    allocation, "--out", original.parent], check=True)
    v = read(original)
    require(v["schema"] == "frr.bench.backlog/1" and isinstance(v["host_contended"], bool),
            "missing contention observation")
    run([binary, "validate", original], check=True)
    if plant == "no_host":
        v.pop("host")
        write(out, encode(v))
        with Path("no-host-validation.json").open("xb") as f:
            rc = run([binary, "validate", out], stdout=f, check=False).returncode
        result = read(Path("no-host-validation.json"))
        require(rc == 3 and result["rule"] == "bench/missing-host" and not result["valid"],
                f"wrong no_host disposition {result}")
    else:
        write(out, original.read_bytes())


def changed_header(text, changes):
    header, end, body = text.partition("\n+++\n")
    require(end, "missing gate header")
    # A checked filing can wrap the TOML array of evidence links.
    for field, value in changes.items():
        header, count = re.subn(rf"^{field}[ \t]*=[ \t]*(?:\[[^\]]*\]|[^\n]+)$",
                                lambda _: f"{field} = {json.dumps(value)}",
                                header, count=1, flags=re.M)
        require(count == 1, f"missing {field} for merged_kinds")
    return header + end + body


def merged(root, rel, record, out):
    """Give the ledger and the measurement checker the same two producers."""
    _, parity = select(root, "suite-parity")
    receipts = record["evidence_links"] + parity["evidence_links"]
    scratch = Path("combined").resolve()
    shutil.copytree(root / LEDGER, scratch / LEDGER)
    shutil.copytree(root / KEY_FILE.parent, scratch / KEY_FILE.parent)
    date = datetime.date.fromisoformat(record["date"]) + datetime.timedelta(days=1)
    bad = GATES / f"{date}-backlog.md"
    changes = dict(date=str(date), kind=["Integrity", "Performance"], evidence_links=receipts)
    write(scratch / bad, changed_header((root / rel).read_text(), changes).encode())
    require(front(scratch / bad) == {**record, **changes}, "malformed merged record")
    r = registry(scratch, out, bad)
    require(r["violations"] == r["template_violations"] == 1 and
            r["details"][0]["path"] == str(bad) and "CheckKind" in r["details"][0]["detail"],
            f"unexpected merged ledger result {r}")
    report = Path("combined-replay.json")
    rc = replay(root, "backlog", receipts, rel, report)
    invalid = read(report)
    require(rc == 3 and invalid["verdict"] == "invalid" and invalid["record"] is None
            and not invalid["unresolved_evidence"] and invalid["invalid_evidence"] == [
                {"path": "backlog", "rule": "merged Integrity and Performance evidence"}],
            f"unexpected merged replay {invalid}")
    return dict(r, key="backlog", merged=str(bad), record_matches=False,
                invalid_evidence=invalid["invalid_evidence"], replay_sha256=digest(report))


def verify_record(root, key, fixture, plant, report, out):
    rel, t = select(root, key)
    links = t["evidence_links"]
    for link in links:
        path = root / link
        require(Path(link).is_relative_to(LEDGER / "receipts") and ".." not in Path(link).parts
                and not path.is_symlink() and path.resolve().is_relative_to(root)
                and path.is_file(), f"unresolved {link}")
        synthetic = read(path)["lane"] == "synthetic-test-only"
        require(synthetic == fixture, f"wrong evidence class at {link}")
    if plant == "merged_kinds" and key == "backlog":
        require(not report["violations"], "dirty control before merged_kinds")
        return merged(root, rel, t, out.parent / "combined.json")
    output = out.parent / "replay.json"
    rc = replay(root, key, links, rel, output)
    result = read(output)
    require(rc == 0 and result["gate"] == GATE and result["key"] == key
            and not result["unresolved_evidence"] and not result["invalid_evidence"],
            f"failed replay of {key}")
    if result["verdict"] == "fail":
        event = LEDGER / "events" / f"{t['date']}-kill-suite-2-fired.md"
        require(indexed(root)[0].get(str(event)) == digest(root / event), f"unindexed {event}")
    return dict(report, key=key, source=str(rel), source_sha256=digest(root / rel),
                decision=result["verdict"], decided=result["verdict"] in ("pass", "fail"),
                record_matches=result["record_matches"], replay_sha256=digest(output))


def uses(root, report, run_dir):
    records = filing(root)
    # A supersession between steps must not attach the earlier replay
    # to the replacement, even if the replacement has the same scope.
    for key, (rel, _) in records.items():
        seen = read(run_dir / f"record-{key}.json")
        require(seen["key"] == key and seen["record_matches"] is True
                and seen["source"] == str(rel) and seen["source_sha256"] == digest(root / rel),
                f"record changed since replay of {key}")
    require(read(run_dir / "key-file.json")["key_sha256"] == digest(root / KEY_FILE),
            "key file changed since replay")
    checked = []
    for path in sorted((root / LEDGER / "uses").glob(f"*/{GATE}.md")):
        t = front(path)
        refs = t["required_keys"]
        require(t["gate"] == GATE and refs and set(refs) <= records.keys(),
                f"unresolved keys {refs} in {path}")
        checked.append({"path": str(path.relative_to(root)), "sha256": digest(path),
                        "resolved": [str(records[k][0]) for k in refs]})
    _, first = records["suite-parity"]
    return dict(report, checked=checked, use_count=len(checked), resolved=True,
                commit=first["commit"], scope=first["scope"]["Profile"])


def evaluate(step, root, fixture, plant):
    out = Path(step) / "report.json"
    r = registry(root, out)
    r["registry_sha256"] = digest(out)
    if step == "key-file":
        return dict(r, active=sorted(registered(root)), key_sha256=digest(root / KEY_FILE))
    if step == "uses-files":
        return uses(root, r, Path.cwd())
    return verify_record(root, step.removeprefix("record-"), fixture, plant, r, out)


def main(step):
    out = Path(step + ".json")
    plant = os.environ.get("E2E_PLANT")
    repo = Path(os.environ["E2E_REPO"]).resolve()
    fixture = os.environ.get("FRR_SUITE3_FIXTURE")
    root = Path(fixture).resolve() if fixture else repo
    try:
        if step == "backlog-bench":
            bench(out, plant)
        else:
            require(not fixture or root != repo, "fixture cannot be the production ledger")
            write(out, encode(evaluate(step, root, bool(fixture), plant)))
        return 0
    except (OSError, ValueError, TypeError, KeyError, IndexError, subprocess.SubprocessError) as exc:
        print(f"{step} failed: {exc}", file=sys.stderr)
        if not out.exists():
            write(out, encode({"failure": str(exc)}))
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
