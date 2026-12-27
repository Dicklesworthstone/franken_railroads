"""BDX-0019. Verify the real workflow, pinned controls and immutable M0 filings."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

GATE = "GATE-EPI-7"
KEYS = ("ci-standing", "m0-exit-ledger")
FILER = "BDX-0019"
LEDGER = Path("docs/delivery")
FIXTURE = Path("fixtures/claim_lint/cases.json")
USE = LEDGER / "uses/M0-exit/GATE-EPI-7.md"
LANES = ["lane-x86_64-linux", "lane-aarch64-macos"]


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def digest(path):
    with path.open("rb") as f:
        return "sha256:" + hashlib.file_digest(f, "sha256").hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def save(path, data):
    with path.open("x", encoding="utf-8") as f:
        print(json.dumps(data, sort_keys=True, allow_nan=False), file=f)


def invoke(root, *argv):
    # Only the repository tools and git execute. No receipt supplies a command.
    return subprocess.run(argv, cwd=root, capture_output=True, shell=False,
                          timeout=180, check=False)


def produce(root, path, *argv):
    require(not path.exists() and not path.is_symlink(), "artifact already exists")
    child = invoke(root, *argv, path)
    if child.stderr:
        sys.stderr.buffer.write(child.stderr)
    require(child.returncode == 0, f"{argv[1]} exited {child.returncode}")
    value = read(path)
    require(value == json.loads(child.stdout), "producer stdout differs from artifact")
    return value


def control(root, name):
    bundle = root / FIXTURE
    require(digest(bundle) == "sha256:" + read(Path("wiring.json"))["manifest_sha256"],
            "control inputs changed after CI inspection")
    path = Path.cwd() / (name + ".json")
    row = produce(root, path, os.environ["FRR_HARNESS_BIN"], "claim-lint", "case",
                  bundle, name, "--out")
    require(row["case"] == name and row["findings"] == len(row["details"]),
            f"inconsistent result for {name}")
    return row


def receipt_controls(root):
    rejected = []
    for case, rule in (("case6", "receipt_resolution"), ("case7", "receipt_resolution"),
                       ("case1", "claim_type")):
        row = control(root, case)
        require(row["findings"] == 1 and row["rule"] == rule, f"missing {rule} for {case}")
        rejected.append(dict(case=case, rule=rule, relabel=row["relabel"]))
    return dict(refused=rejected, findings=len(rejected))


def front(path):
    start, _, rest = path.read_text(encoding="utf-8").partition("\n")
    text, sep, _ = rest.partition("\n+++\n")
    require(start == "+++" and sep, f"invalid front matter {path.name}")
    return tomllib.loads(text)


def inventory(root):
    rows = [json.loads(line) for line in (root / LEDGER / "_index.jsonl").read_bytes().splitlines()]
    inactive = {row.get("supersedes") for row in rows}
    entries = {row["path"]: row["sha256"] for row in rows}
    require(len(entries) == len(rows), "duplicate ledger path")
    return entries, inactive


def indexed(root, path, entries, inactive):
    rel = str(path.relative_to(root))
    require(rel not in inactive and path.is_file() and not path.is_symlink()
            and path.resolve().is_relative_to(root) and entries.get(rel) == digest(path),
            f"unindexed or altered {path.name}")
    return front(path)


def record_path(root, key, inactive):
    paths = [p for p in (root / LEDGER / "gates" / GATE).glob(f"*-{key}.md")
             if str(p.relative_to(root)) not in inactive]
    require(len(paths) == 1, f"expected one live {key} record")
    return paths[0]


def records(root, extract):
    entries, inactive = inventory(root)
    keys = tomllib.loads((root / "registries/gate_keys/GATE-EPI-7.toml").read_text())
    use = indexed(root, root / USE, entries, inactive)
    require(keys["gate"] == use["gate"] == GATE and use["consumer"] == "M0-exit"
            and use["rule"] == "all-of" and sorted(use["required_keys"]) == list(KEYS)
            and use["permitted_dispositions"] == ["Pass"] and use["filer"] == FILER,
            "M0 requires both passing checks")
    selected = {}
    for key in KEYS:
        row = keys["keys"][key]
        require(row["kind"] == "Integrity" and row["filer"] == FILER and "retired" not in row,
                f"invalid declaration for {key}")
        path = record_path(root, key, inactive)
        r = indexed(root, path, entries, inactive)
        require(r["gate"] == GATE and r["check"] == key and r["filer"] == FILER
                and r["kind"] == "Integrity" and r["spec"] == use["spec_revision"]
                and path.name == f"{r['date']}-{key}.md" and r["verdict"] == "Pass"
                and all(r["scope"].get(k) == v for k, v in use["scope_selector"].items()),
                f"wrong identity, scope or disposition for {key}")
        if key == "ci-standing":
            require(r["commit"] == extract["first"], "standing record cites a different deployment")
        else:
            require(r["commit"] == extract["last"]
                    and r["denominator"]["count"] == extract["merged_commits"],
                    "filed M0 window differs from the replay")
        selected[key] = dict(path=str(path.relative_to(root)), sha256=digest(path), commit=r["commit"])
    return selected


def git(root, *argv):
    child = invoke(root, "git", "--no-optional-locks", *argv)
    require(child.returncode == 0, f"cannot read {argv[0]} from the checkout")
    return child.stdout.decode("ascii").strip()


def window(root):
    require(git(root, "rev-parse", "--is-shallow-repository") == "false",
            "M0 needs complete first-parent history")
    # Do not start at the first successful report. Earlier omissions and
    # failures count from the first deployment of the mandatory lane step.
    head = git(root, "rev-parse", "--verify", "HEAD")
    first = git(root, "log", "--first-parent", "--reverse", "--format=%H",
                "-S", "    claim::STEP,", head, "--", "xtask/src/ci_lane.rs").splitlines()
    require(first and re.fullmatch("[0-9a-f]{40}", first[0]), "no deployed claim-lint lane")
    # Before filing, review through HEAD. Later replays retain the original
    # M0 boundary, which must still lie on this checkout's first-parent path.
    filed = list((root / LEDGER / "gates" / GATE).glob("*-m0-exit-ledger.md"))
    last = head
    if filed:
        entries, inactive = inventory(root)
        path = record_path(root, "m0-exit-ledger", inactive)
        last = indexed(root, path, entries, inactive)["commit"]
    require(last in git(root, "rev-list", "--first-parent", head).splitlines(),
            "review commit outside the first-parent chain")
    return first[0], last


def evaluate(step, root):
    tool = os.environ["XTASK_BIN"]
    if step == "wiring":
        result = produce(root, Path.cwd() / "config.json", tool, "gate-epi-7", "config")
        require(result["lanes"] == LANES and result["criterion"] == "M0.standing.GATE-EPI-7",
                "different required lanes or criterion")
        return result
    if step in ("mislabel", "bookkeeping"):
        return control(root, "case2" if step == "mislabel" else "case3")
    if step == "receipts":
        return receipt_controls(root)
    if step == "extract":
        archive = os.environ.get("FRR_EPI7_REPORTS")
        if archive is None:
            return dict(gate=GATE, verdict="NotRun", error="missing lane archive")
        require(archive and Path(archive).is_dir(), "invalid lane archive")
        first, last = window(root)
        path = Path.cwd() / "window.json"
        child = invoke(root, tool, "gate-epi-7", "extract", first, last, archive, path)
        if child.stderr:
            sys.stderr.buffer.write(child.stderr)
        data = read(path)
        require(data == json.loads(child.stdout) and data["first"] == first and data["last"] == last
                and child.returncode == {"Pass": 0, "Fail": 3}[data["verdict"]]
                and data["merged_commits"] > 0
                and data["green_commits"] + data["ungreen_commits"] == data["merged_commits"]
                and len(data["green_runs"]) == data["green_commits"]
                and len({e["commit"] for e in data["exceptions"]}) == data["ungreen_commits"]
                and (data["verdict"] == "Pass") == (data["ungreen_commits"] == 0),
                "invalid lane extract")
        return data
    if step == "records":
        path = Path.cwd() / "ledger.json"
        child = invoke(root, tool, "registry-check", LEDGER, "--repo", root, "--out", path)
        if child.stderr:
            sys.stderr.buffer.write(child.stderr)
        result = read(path)
        require(child.returncode == 0 and result["check"] == "ledger" and "plant" not in result
                and result["violations"] == len(result["details"]) == 0, "ledger failed validation")
        selected = records(root, read(Path("extract.json")))
        return dict(violations=result["violations"], records=selected,
                    use_sha256=digest(root / USE), resolved=True)
    raise ValueError(f"unknown step {step}")


def main(step):
    out = Path(step + ".json")
    try:
        data = evaluate(step, Path(os.environ["E2E_REPO"]).resolve())
        save(out, data)
        return 2 if data.get("verdict") in ("Fail", "NotRun") else 0
    except (OSError, ValueError, TypeError, KeyError, IndexError, subprocess.SubprocessError) as error:
        print(f"{step}: {error}", file=sys.stderr)
        if not out.exists():
            save(out, {"error": str(error)})
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
