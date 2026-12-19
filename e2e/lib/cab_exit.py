"""BDX-0036 cross-binary regression. Run with the built frr path and a fresh scratch path.

python3 e2e/lib/cab_exit.py "$CARGO_TARGET_DIR/debug/frr" "$BUILD_SSD/cab-exit-$RUN_ID"
The matching frr-harness must be beside frr. All captures stay in scratch.
"""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

REPO = Path(__file__).resolve().parents[2]
VARIANTS = (
    "missing", "all_met", "required_unmet", "optional_unmet", "foreign",
    "empty", "null", "missing_uses", "empty_uses", "string_met", "truncated",
    "duplicate", "position", "digest", "consumer", "decision", "verdict",
    "torn", "stored_path", "missing_decision", "ledger_changed", "no_verifier",
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def snapshot(root):
    return {str(p.relative_to(root)): digest(p.read_bytes()) for p in root.rglob("*") if p.is_file()}


def prepare(repo, case):
    ledger = repo / "docs/delivery"
    shutil.copytree(REPO / "fixtures/exit_eval/m0_fixture", ledger)
    (repo / "registries").mkdir()
    shutil.copyfile(REPO / "registries/verbs.toml", repo / "registries/verbs.toml")
    (ledger / "uses/M0").mkdir()
    index = ledger / "_index.jsonl"
    for letter in ("ABC" if case in ("required_unmet", "optional_unmet") else "AC"):
        path = ledger / f"uses/M0/GATE-FIX-{letter}.md"
        src = ledger / "uses/M0-fixture" / path.name
        text = src.read_text().replace("M0-fixture", "M0")
        if case == "optional_unmet" and letter == "B":
            text = text.replace("[scope_selector]", "optional = true\n[scope_selector]")
        path.write_text(text)
        last = index.read_bytes().splitlines()[-1]
        entry = dict(filed_at="2026-12-03T18:00:00Z", path=path.relative_to(ledger).as_posix(),
                     prev="sha256:" + digest(last), sha256="sha256:" + digest(path.read_bytes()),
                     supersedes=None)
        with index.open("a") as stream:
            print(json.dumps(entry, sort_keys=True, separators=(",", ":")), file=stream)
    return ledger


def corrupt(case, ledger, path, report):
    first = report["uses"][0]
    if case == "torn":
        path.write_text('{"milestone":"M0",')
    elif case in ("stored_path", "missing_decision"):
        use = ledger / first["use_path"]
        text = use.read_text()
        changed = (text.replace("selected = [", 'selected = ["other.md", ')
                   if case == "stored_path" else text.split("[[decision]]")[0] + "+++\n")
        assert changed != text
        use.write_text(changed)
    elif case == "ledger_changed":
        (ledger / "receipts/new.json").write_text("{}")
    else:
        bad = {
            "empty": {}, "null": None, "missing_uses": {k: v for k, v in report.items() if k != "uses"},
            "empty_uses": dict(report, uses=[]), "truncated": dict(report, uses=[first]),
            "duplicate": dict(report, uses=[first, first]), "position": dict(report, position=0),
            "digest": dict(report, ledger_digest="0" * 64), "verdict": dict(report, verdict="Unmet"),
        }
        for name, change in [("string_met", dict(met="true")), ("consumer", dict(consumer="M0-exit")),
                             ("decision", dict(decision=report["uses"][1]["decision"]))]:
            bad[name] = dict(report, uses=[dict(first, **change), report["uses"][1]])
        assert bad[case] != report
        path.write_text(json.dumps(bad[case]))


def run_case(binary, scratch, case):
    root = scratch / case
    repo = root / "repo"
    ledger = prepare(repo, case)

    def invoke(name, args, robot=True):
        result = subprocess.run(args, cwd=repo, capture_output=True, timeout=60,
                                env=dict(os.environ, FRR_ROBOT=str(int(robot)), XDG_STATE_HOME=str(root / "state")))
        (root / f"{name}.stdout").write_bytes(result.stdout)
        (root / f"{name}.stderr").write_bytes(result.stderr)
        expected = 4 if name.startswith("doctor") else 0
        assert result.returncode == expected, (case, name, result.returncode, result.stderr)
        return json.loads(result.stdout) if robot else result.stdout.decode()

    path = ledger / "reports/exit-eval-M0.json"
    if case != "missing":
        milestone = "M0-fixture" if case == "foreign" else "M0"
        report = invoke("producer", [binary.with_name("frr-harness"), "exit-eval", milestone,
                                     "--ledger", ledger, "--report", path])
        assert report == json.loads(path.read_bytes())
        assert report["verdict"] == ("Unmet" if case in ("required_unmet", "foreign") else "Met")
        if case == "no_verifier":
            binary = Path(shutil.copy2(binary, root / "frr"))
        elif case not in ("all_met", "required_unmet", "optional_unmet", "foreign"):
            corrupt(case, ledger, path, report)

    current = case in ("all_met", "required_unmet", "optional_unmet")
    status = ("missing-capability" if case == "missing" else
              "pass" if case in ("all_met", "optional_unmet") else "fail")
    before = snapshot(ledger)
    for name, args in [("doctor", ["doctor"]), ("bare", []), ("next", ["next"])]:
        out = invoke(name, [binary, *args])
        human = invoke(name + "-human", [binary, *args], False)
        assert "data_digest " + out["data_digest"] in human, (case, name)
        actions = [a for a in out["next_actions"] if a["verb"] == "exit-eval"]
        assert len(actions) == int(status != "pass"), (case, name, actions)
        if actions:
            assert ("--verify" in actions[0]["render"]) == (not current and case != "missing")
        if name == "doctor":
            gates = [c for c in out["data"]["checks"] if c["class"] == "gate"]
            assert gates and all(c["status"] == status for c in gates), (case, gates)
            assert all(c["current"] == current for c in gates), (case, gates)
            if case == "optional_unmet":
                assert gates[0]["optional_unmet"][0]["missing"] == ["CheckKey: check-b"]
            if case in ("foreign", "required_unmet"):
                assert gates[-1]["predicate"]["missing"] == ["CheckKey: check-b"]
        elif name == "bare":
            row, = [r for r in out["data"]["attention"] if r["source"] == "gates_near_threshold"]
            assert row["current"] == current and row["exit_uses"] == status, (case, row)
            assert row["status"] == ("present" if current else status)
            if case in ("foreign", "required_unmet", "optional_unmet"):
                assert "check-b" in row["items"][0]["would_meet"][0]
        if name != "next" and case in ("foreign", "required_unmet", "optional_unmet"):
            assert "check-b" in human
        assert snapshot(ledger) == before, (case, name, "ledger mutated")
    print(case, status, "unchanged", digest(json.dumps(before, sort_keys=True).encode()), flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("assertions must be enabled")
    exe, dest = map(lambda p: Path(p).resolve(), sys.argv[1:])
    dest.mkdir()
    print("enrolled", len(VARIANTS), VARIANTS, flush=True)
    for variant in VARIANTS:
        run_case(exe, dest, variant)
    print("passed", len(VARIANTS), "false successes 0, skipped 0")
