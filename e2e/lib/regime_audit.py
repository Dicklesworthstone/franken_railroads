"""Exercise the saved Cab replies and compare them with an independent rerun."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def cab(step, predicate):
    return {
        "step": step, "kind": "cab_step", "required": True, "expected_exit": 0,
        "predicate": (
            'event == "frr.regime.audit/1" && reality == "no-claim" && '
            'effect.execution_authorized == false && data.synthetic == true && '
            'data.verb == "regime.audit" && len(data.digest) == 64 && '
            'len(data.receipt.register_revision) == 64 && len(data.receipt.rows) == 2 && '
            'data.receipt.by_jurisdiction[0].jurisdiction == "Us" && '
            'data.receipt.by_jurisdiction[0].enrolled == len(data.receipt.rows) && '
            + predicate),
    }


def plan():
    return {
        "bead": "BD-0089",
        "breakdown": {"setup": "Sealed synthetic register, held bytes and reviewed fixture observations"},
        "steps": [
            cab("planted",
                'data.receipt.rows[1].row == 1145 && data.receipt.rows[1].planted_error == true && '
                'data.receipt.rows[1].disposition == "Stale" && len(data.receipt.rows[1].review) == 64 && '
                'data.receipt.by_jurisdiction[0].stale == 1 && data.receipt.blocked[0].jurisdiction == "Us" && '
                'data.receipt.blocked[0].rows[0] == 1145 && data.receipt.releasable[0].rows[0] == 1144'),
            cab("clean",
                'data.receipt.rows[0].disposition == "Verified" && data.receipt.rows[1].disposition == "Verified" && '
                'data.receipt.by_jurisdiction[0].stale == 0 && data.receipt.by_jurisdiction[0].pending_review == 0 && '
                'len(data.receipt.blocked) == 0 && len(data.receipt.releasable[0].rows) == 2'),
            cab("stay",
                'data.receipt.rows[0].row == 1144 && data.receipt.rows[0].disposition == "PendingReview" && '
                'data.receipt.rows[0].snapshot == data.receipt.rows[0].attempts[0].Captured.digest && '
                'data.receipt.rows[0].verified_at == data.receipt.rows[0].previous_at && '
                'data.receipt.rows[0].pending_actions[0] == 789 && data.receipt.blocked[0].jurisdiction == "Us" && '
                'data.receipt.blocked[0].rows[0] == 1144 && data.receipt.releasable[0].rows[0] == 1145'),
            {"step": "repeat", "kind": "artifact_step", "required": True,
             "object": "receipt_replay.json",
             "predicate": "child_exit == 0 && captured.digest == repeat_digest && identical == true && "
                          "copied == true && unchanged == true && same_text == true && len(receipt_sha256) == 64",
             "record": ["repeat_digest", "receipt_sha256", "identical", "copied", "unchanged", "same_text"]},
        ],
    }


def require(value, message):
    if not value:
        raise ValueError(message)


def encode(data):
    return (json.dumps(data, sort_keys=True, separators=(",", ":")) + "\n").encode()


def pin(root):
    files = [p for p in sorted(root.rglob("*")) if p.is_file()]
    require({p.parent.name for p in files if p.name == "audit.json"} == {"planted", "clean", "stay"},
            "incomplete register fixtures")
    inputs = [(p.relative_to(root).as_posix(), hashlib.sha256(p.read_bytes()).hexdigest()) for p in files]
    return hashlib.sha256(encode(inputs)).hexdigest()


def capture(run, harness, names):
    records = [json.loads(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
    steps = [s for s in records if s["tag"] == "cab_step"]
    require([s["step"] for s in steps] == names, "unexpected order or number of Cab steps")
    payloads = [(run / "steps" / name / "envelope.json").read_bytes() for name in names]
    computed = subprocess.check_output([harness, "e2e", "cab-digests"], input=b"".join(payloads))
    require(computed.decode().splitlines() == [s["output_digest"] for s in steps], "Cab output was changed")
    result = {}
    for step, raw in zip(steps, payloads):
        env = json.loads(raw)
        require(step["exit_code"] == 0 and step["refusal_code"] is None and step["verb"] == "regime"
                and env["event"] == "frr.regime.audit/1" and env["data"]["verb"] == "regime.audit"
                and env["reality"] == "no-claim" and env["effect"]["execution_authorized"] is False
                and env["data"]["receipt"]["synthetic"] is True and env["data"]["synthetic"] is True,
                "unexpected command, refusal, claim or authority")
        result[step["step"]] = env["data"]
    return result


def save(path, raw):
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("xb") as f:
            f.write(raw)
    except FileExistsError:
        if path.is_symlink() or not path.is_file():
            return False
    return path.read_bytes() == raw


def repeat(run, frr, harness, archive, inputs_digest):
    cases = capture(run, harness, ["planted", "clean", "stay"])
    clean = cases["clean"]["receipt"]["rows"][0]
    stay = cases["stay"]["receipt"]["rows"][0]
    same_text = (clean["snapshot"] == stay["snapshot"] and clean["attempts"] == stay["attempts"]
                 and clean["docket"] != stay["docket"] and stay["verified_at"] < stay["checked_at"])
    original = cases["planted"]
    raw = subprocess.check_output([frr, "--robot", "regime", "audit", "--register", archive], cwd=run)
    require(save(run / "second.json", raw), "repeated invocation output differs from prior capture")
    reply = json.loads(raw)
    require(reply["event"] == "frr.regime.audit/1" and reply["effect"]["execution_authorized"] is False
            and reply["reality"] == "no-claim", "wrong second invocation")
    inputs = run / "inputs"
    seed = json.loads((inputs / "planted/audit.json").read_bytes())
    unchanged = (pin(inputs) == inputs_digest and seed["register"]["laws"][1]["id"] == 1145
                 and seed["register"]["laws"][1]["status"] == "InForce"
                 and seed["dockets"]["observations"][1]["planted_error"] is True)
    identical = original == reply["data"]
    receipt = encode(original)
    require(save(run / "regime_audit_m1.json", receipt), "conflicting run receipt")
    target = Path(os.environ["E2E_REPO"]) / "target/receipts/regime_audit_m1.json"
    copied = (identical and unchanged and same_text
              and save(target, receipt))
    check = {"captured": original, "repeat_digest": reply["data"]["digest"],
             "receipt_sha256": hashlib.sha256(receipt).hexdigest(), "identical": identical,
             "copied": copied, "unchanged": unchanged, "same_text": same_text}
    require(save(run / "receipt_replay.json", encode(check)), "conflicting comparison")


def check(run, plant, harness):
    failed = {"": None, "omit_error": "planted", "omit_stay": "stay", "replay_clean": "repeat"}[plant]
    names = ["planted", "clean", "stay", "repeat"]
    passed = names.index(failed) if failed else 4
    steps = [json.loads(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
    summary = steps.pop()
    require(summary["tag"] == "summary" and summary["bead"] == "BD-0089"
            and summary["denominator"] == 4 and summary["passed"] == passed
            and summary["skipped"] == summary["faults"] == 0
            and summary["first_failing"] == failed and summary["failed"] == int(bool(failed))
            and summary["unexecuted"] == 4 - passed - int(bool(failed)), "incorrect audit summary")
    require([s["step"] for s in steps] == names, "planned order differs")
    actual = names[:min(3, passed+1)]
    data = capture(run, harness, actual)
    if failed and failed != "repeat":
        require(data[failed]["receipt"]["blocked"] == [], "expected a clean substitution")
        expected = (run / "inputs/clean/audit.json").resolve()
        replacement = json.loads(expected.read_bytes())["dockets"]["register_revision"]
        require(data[failed]["receipt"]["register_revision"] == replacement, "wrong substituted cut")
        return
    row = steps[-1]
    raw = (run / "receipt_replay.json").read_bytes()
    require(row["child_exit"] == 0 and row["digest"] == "sha256:" + hashlib.sha256(raw).hexdigest(),
            "unexpected producer failure or artifact digest")
    comparison = json.loads(raw)
    second = json.loads((run / "second.json").read_bytes())["data"]
    expected = data["clean" if plant else "planted"]
    require(comparison["captured"] == data["planted"] and second == expected
            and comparison["repeat_digest"] == second["digest"]
            and comparison["same_text"] and comparison["unchanged"]
            and comparison["identical"] == comparison["copied"] == (not plant)
            and (second["digest"] != data["planted"]["digest"]) == bool(plant),
            "repeat did not isolate the intended change")
    receipt = (run / "regime_audit_m1.json").read_bytes()
    require(receipt == encode(data["planted"]) and hashlib.sha256(receipt).hexdigest() == comparison["receipt_sha256"],
            "saved receipt differs from first Cab output")
    if not plant:
        target = Path(__file__).resolve().parents[2] / "target/receipts/regime_audit_m1.json"
        require(target.read_bytes() == receipt, "filed copy differs")


if __name__ == "__main__":
    command, *args = sys.argv[1:]
    if command == "plan":
        print(json.dumps(plan()))
    elif command == "pin":
        print(pin(Path(args[0])))
    elif command == "repeat":
        repeat(Path(args[0]), *args[1:])
    elif command == "check":
        check(Path(args[0]), *args[1:])
    else:
        raise SystemExit("unknown audit operation")
