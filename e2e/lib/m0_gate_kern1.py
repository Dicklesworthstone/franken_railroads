"""BD-0059 artifact checks. Only scratch copies take writes from exit-eval."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib

GATE = "GATE-KERN-1"
NAME = "m0-spike"
LEDGER = Path("docs/delivery")
KEY = Path("registries/gate_keys/GATE-KERN-1.toml")
GATES = LEDGER / "gates" / GATE
INDEX = LEDGER / "_index.jsonl"
REPO = Path(os.environ["E2E_REPO"])
FIXTURE = os.environ.get("FRR_KERN1_PLANTED_ROOT")
ROOT = Path(FIXTURE).resolve() if FIXTURE else REPO
XTASK = os.environ["XTASK_BIN"]
HARNESS = os.environ["FRR_HARNESS_BIN"]
STEP = sys.argv[1]
OUT = Path(STEP + ".json")


def require(ok, why):
    if not ok:
        raise ValueError(why)


def load(path):
    return json.loads(Path(path).read_bytes())


def put(path, data):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as f:
        f.write(data)


def sha(path):
    with Path(path).open("rb") as f:
        return "sha256:" + hashlib.file_digest(f, "sha256").hexdigest()


def source(path, rel=None):
    return {"source": str(rel or path), "source_sha256": sha(path)}


def ledger_path(path):
    p = Path(path)
    require(not p.is_absolute() and (ROOT / p).resolve().is_relative_to(ROOT), f"outside ledger {p}")
    return p


def selected():
    rows = [json.loads(line) for line in (ROOT / INDEX).read_bytes().splitlines()]
    superseded = {row.get("supersedes") for row in rows}
    files = [p.relative_to(ROOT) for p in sorted((ROOT / GATES).glob("*-m0-spike.md"))
             if str(p.relative_to(ROOT)) not in superseded]
    require(len(files) == 1, f"expected one current M0 filing, found {files}")
    return files[0]


def header(path):
    start, sep, tail = path.read_text().partition("\n")
    raw, end, _ = tail.partition("\n+++\n")
    require(start == "+++" and sep and end, f"bad front matter in {path}")
    return tomllib.loads(raw)


def gate(root, receipts, check=None):
    cmd = [XTASK, "gate-record", GATE, "--key", NAME, "--repo", root, "--receipts",
           *receipts, "--report", OUT]
    if check:
        cmd += ["--check", check]
    return subprocess.run(cmd, check=False).returncode


def replay(rel, t):
    inputs = [ledger_path(p) for p in t["evidence_links"]]
    if FIXTURE:
        require(ROOT != REPO and all(load(ROOT / p)["lane"] == "synthetic-test-only" for p in inputs),
                "the planted run must use explicit scratch fixtures")
    else:
        require(all(load(ROOT / p)["lane"] != "synthetic-test-only" for p in inputs),
                "test-only captures cannot evidence a live filing")
    checked = ROOT / rel
    if os.environ.get("E2E_PLANT") == "verdict_flipped":
        flip = "Fail" if t["verdict"] == "Pass" else "Pass"
        text, count = re.subn(r'(?m)^verdict\s*=\s*"(Pass|Fail)"\s*$', f'verdict = "{flip}"',
                              checked.read_text(), count=1)
        require(count == 1, "no verdict to flip")
        checked = Path.cwd() / "flipped.md"
        put(checked, text.encode())
        require(header(checked)["verdict"] == flip, "plant did not change the verdict")
    rc = gate(ROOT, inputs, checked)
    if OUT.exists():
        return rc
    raise ValueError(f"gate-record exited {rc} without a report")


def record(rel, t):
    report = load("replay.json")
    require(report["record_matches"], "replay mismatch")
    citations = report["evidence"]
    names = {c["bead"] for c in citations}
    figures = report["figures"]
    md = (ROOT / rel).read_text()
    by_receipt = {}
    for row in figures:
        by_receipt.setdefault(row["path"], set()).add((row["world"], row["variant"]))
    expected = {(w, v) for v in ("queue", "task", "fiber", "soa")
                for w in ("subdivision", "region", "continental") if w != "region" or v == "queue"}
    controls = {c["path"] for c in citations if c["bead"] == "BD-0057"}
    return dict(source(ROOT / rel, rel), decision=report["verdict"],
                cv1=rel == GATES / f'{t["date"]}-m0-spike.md',
                template=t["gate"] == GATE and t["check"] == NAME and t["kind"] == "Performance",
                linked=(names == {"BD-0057", "BD-0058"} and citations == t["citations"]
                        and all(sha(ROOT / c["path"]) == c["sha256"] for c in citations)),
                figures=(set(by_receipt) == controls and all(v == expected for v in by_receipt.values())
                         and all(field in row for row in figures for field in
                                 ("events_per_second", "us_per_event", "margin_to_floor_us",
                                  "margin_to_1_1_us", "below_500k", "workload_digest", "build_sha256"))
                         and len(t["measured"]) == len(figures)),
                labels=all(token in md for token in ("TARGET", "HYPOTHESIS", "500000 events/s",
                                                       "1 µs/event", "2 µs/event", "1.1 µs/event")))


def key(t):
    # gate-record already ran ledger::key_file_problems. Check the key the
    # filing actually cites, independently of any later M1 additions.
    cfg = tomllib.loads((ROOT / KEY).read_text())
    rule = cfg["keys"][NAME]
    return dict(source(ROOT / KEY, KEY), schema=cfg["gate"] == GATE and rule["kind"] == "Performance",
                active="retired" not in rule and rule["since"] <= t["date"],
                filer=rule["filer"], same_filer=t["filer"] == rule["filer"])


def registry(root, out, add=None):
    cmd = [XTASK, "registry-check", LEDGER, "--repo", root, "--out", out]
    if add:
        cmd += ["--index", root / add]
    rc = subprocess.run(cmd, check=False).returncode
    result = load(out)
    require(rc in (0, 3, 8) and (rc == 0) == (result["violations"] == 0)
            and result["violations"] == len(result["details"]), f"ledger exit {rc}")
    return result


def ledger(rel):
    out = Path("target/ledger-check/report.json")
    report = registry(ROOT, out)
    scoped = [item for item in report["details"] if
              item["path"] == str(KEY) or item["path"].startswith(str(GATES) + "/")
              or Path(item["path"]).match("docs/delivery/uses/*/GATE-KERN-1.md")
              or item["path"].startswith(str(INDEX) + ":")]
    rows = [json.loads(line) for line in (ROOT / INDEX).read_bytes().splitlines()]
    hits = [i for i in rows if i["path"] == str(rel)]
    return dict(source(out), scoped_violations=scoped,
                indexed=len(hits) == 1 and hits[0]["sha256"] == sha(ROOT / rel))



def scratch(name):
    root = Path(name)
    shutil.copytree(ROOT / LEDGER, root / LEDGER)
    shutil.copytree(ROOT / KEY.parent, root / KEY.parent)
    return root


def uses():
    root = scratch("milestone")
    out = Path("exit.json")
    paths = sorted(p for c in ("M0", "M0-exit") for p in (root / LEDGER / "uses" / c).glob("*.md"))
    expected = sum(header(path)["gate"] == GATE for path in paths)
    run = subprocess.run([HARNESS, "exit-eval", "M0", "--ledger", root / LEDGER, "--report", out],
                         stderr=subprocess.PIPE, text=True, check=False)
    sys.stderr.write(run.stderr)
    if not paths:
        # BD-0320 refuses to certify an empty milestone. The narrow
        # predicate here is that no use cites a defective spike record.
        require(run.returncode == 3 and run.stderr.strip() ==
                "[frr-harness] exit-eval fault: no registered uses for milestone `M0`",
                "unexpected outcome from empty M0 evaluation")
        put("empty-m0.stderr", run.stderr.encode())
        return dict(source("empty-m0.stderr"), checked=True, use_count=0, defects=[])
    require(run.returncode == 0, f"exit evaluator fault {run.returncode}")
    report = load(out)
    cohort = [row for row in report["uses"] if row["gate"] == GATE]
    require(report["milestone"] == "M0" and len(cohort) == expected
            and len(report["uses"]) == len(paths), "exit-eval missed a registered use")
    if FIXTURE:
        require(len(cohort) == 1 and not cohort[0]["met"] and cohort[0]["decision"]["verdict"] == "Fail",
                "the planted floor miss must parse as Fail and leave the use unmet")
    return dict(source(out), checked=True, use_count=len(cohort),
                defects=[d for item in cohort for d in item["receipt_defects"]])


def remove_allocation(doc):
    for container in (doc, doc.get("summary")):
        if isinstance(container, dict) and container.get("schema") == "frr.t-kern-1.spike.receipt/1":
            require("allocation" in container, "the control lacked allocation")
            del container["allocation"]
            return True
    return False


def encode(data):
    return (json.dumps(data, sort_keys=True) + "\n").encode()


def missing_allocation(t):
    # Repin only this private copy. A stale hash would test custody, not
    # the absence of a scheduled core allocation.
    root = Path("unscheduled")
    put(root / KEY, (ROOT / KEY).read_bytes())
    for path in ("docs/delivery/_template/receipt.schema.json", "registries/gate_keys/_schema.toml"):
        put(root / path, (REPO / path).read_bytes())
    inputs = [ledger_path(p) for p in t["evidence_links"]]
    planted = False
    for i, p in enumerate(inputs):
        receipt = load(ROOT / p)
        target = not planted and receipt["bead"] == "BD-0057"
        if target:
            planted = remove_allocation(receipt)
        for a in receipt["artifacts"]:
            path = ledger_path(a["path"])
            raw = (ROOT / path).read_bytes()
            if target and not planted and path.suffix == ".json":
                doc = json.loads(raw)
                if isinstance(doc, dict) and remove_allocation(doc):
                    planted = True
                    raw = encode(doc)
                    a["sha256"] = "sha256:" + hashlib.sha256(raw).hexdigest()
            if (root / path).exists():
                require((root / path).read_bytes() == raw, "incompatible shared artifact")
            else:
                put(root / path, raw)
        put(root / p, encode(receipt))
        check = registry(root, f"unscheduled-index-{i}.json", p)
        require(check["violations"] == 0, "invalid negative-control ledger")
    require(planted, "missing-allocation plant did not activate")
    rc = gate(root, inputs)
    require(OUT.exists(), "missing negative control report")
    reasons = load(OUT)["invalid_evidence"]
    require(rc == 0 and len(reasons) == 1 and "allocation" in reasons[0]["rule"],
            f"negative failed for an unrelated reason {reasons}")
    return rc


def undeclared_key(rel):
    root = scratch("undeclared")
    v2 = rel.with_name(rel.stem + "-v2.md")
    put(root / v2, (ROOT / rel).read_bytes())
    out = Path("undeclared.json")
    report = registry(root, out)
    hits = [row["path"] for row in report["details"] if row["rule"] == "ledger/undeclared-key"]
    return dict(source(out), undeclared_keys=report["undeclared_keys"],
                named=hits == [str(v2)], planted_path=str(v2))


def main():
    try:
        rel = selected()
        t = header(ROOT / rel)
        if STEP == "replay":
            return replay(rel, t)
        if STEP == "missing_allocation":
            return missing_allocation(t)
        methods = {"record": lambda: record(rel, t), "key": lambda: key(t),
                   "ledger": lambda: ledger(rel), "uses": uses,
                   "undeclared_key": lambda: undeclared_key(rel)}
        put(OUT, encode(methods[STEP]()))
        return 0
    except (OSError, ValueError, TypeError, KeyError, IndexError) as error:
        print(f"{STEP}: {error}", file=sys.stderr)
        if not OUT.exists():
            put(OUT, encode({"failure": str(error)}))
        return 2


if __name__ == "__main__":
    sys.exit(main())
