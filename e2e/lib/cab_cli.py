"""BD-0053 e2e helper (`e2e/m0_cab_cli.sh`, step 15): audit every envelope the Cab steps captured.

Usage: cab_cli.py envelopes <run_dir> <state_dir> <out.json>

Reads `<run_dir>/steps/<step>/envelope.json` (stdout) and `stderr.diag` (stderr) for each cab step, and
`<run_dir>/log.jsonl` for the logged exit codes, then writes one object:
  bad_lines         captures without exactly one bounded M0 envelope
  flags_true        hard-false flags that are not false, plus envelopes with effect.execution_authorized
  exit_one          cab steps whose logged exit code is 1
  stderr_envelopes  stderr lines that parse as an envelope
  help_digest_equal `frr --help` and `frr verbs` carry the same data_digest
  apply_executed    the refused `doctor apply` executed a repair (its state directory now exists)
  capture_errors    file inventory, run identity, sequence or planned outcome mismatches
"""

import json
import re
import sys
from pathlib import Path

FLAGS = ["movement_authority_issued", "track_safety_signoff", "regulatory_compliance_claim", "real_carrier_forecast"]

# BD-0053 requires these commands even if the same step disappears from both
# plan and log. The final artifact producer is still running during this audit.
CAB_STEPS = (
    "runner_setup", "verbs", "verbs_decide", "help", "verb_help", "robot_docs_budget",
    "mutating_refused", "release_approve", "authority_mint", "unknown_verb",
    "consolidated", "doctor", "doctor_plan", "doctor_apply_other",
)
CAPTURE_FILES = ("envelope.json", "stderr.diag")
MAX_ENVELOPE_BYTES = 4 << 20  # Same inclusive stdout limit as frr-harness.


def unique_fields(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError("duplicate JSON field")
        obj[key] = value
    return obj


def reject_nonfinite(_):
    raise ValueError("non-finite JSON constant")


def decode_json(text):
    return json.loads(text, object_pairs_hook=unique_fields, parse_constant=reject_nonfinite)


def read_envelope(stream):
    """Validate the M0 wire shape before relying on flags or comparing digests."""
    raw = stream.read(MAX_ENVELOPE_BYTES + 1)
    if len(raw) > MAX_ENVELOPE_BYTES or not raw.endswith(b"\n") or len(raw.splitlines()) != 1:
        raise ValueError("expected one bounded envelope")
    env = decode_json(raw.decode("utf-8"))
    # The M0 CLI adds data_digest to the fields from frr-verbs::Envelope.
    if not isinstance(env, dict) or type(env.get("v")) is not int or env["v"] != 1:
        raise ValueError("invalid envelope version")
    if not all(isinstance(env.get(k), str) and env[k].strip() for k in ("event", "req")):
        raise ValueError("missing envelope identity")
    if env.get("mode") not in ("sim", "shadow") or env.get("reality") != "no-claim":
        raise ValueError("unexpected M0 mode or claim")
    if not all(k in env for k in ("world", "target", "provider_lane", "data", "certificate")):
        raise ValueError("incomplete envelope")
    if not all(isinstance(env.get(k), dict) for k in ("flags", "effect", "anchor", "budget", "page")):
        raise ValueError("invalid envelope objects")
    if not all(isinstance(env.get(k), list) for k in ("warnings", "next_actions")):
        raise ValueError("invalid envelope lists")
    digest = env.get("data_digest")
    if not isinstance(env.get("replayed"), bool):
        raise ValueError("invalid replay flag")
    if not isinstance(digest, str) or not re.fullmatch("[0-9a-f]{64}", digest):
        raise ValueError("invalid data digest")
    return env


def capture_errors(plan, records, captures):
    errors = []
    if plan["script"] != "m0_cab_cli" or not isinstance(plan["run_id"], str) or not plan["run_id"].strip():
        errors.append("invalid Cab run identity")
    commands = [s for s in plan["steps"] if s["kind"] == "cab_step"]
    planned = [s["step"] for s in commands]
    logged = [r for r in records if r["tag"] == "cab_step"]
    if planned != list(CAB_STEPS) or any(s.get("required") is not True for s in commands):
        errors.append(f"unexpected Cab plan: {planned}")
    actual = [r["step"] for r in logged]
    if actual != list(CAB_STEPS):
        errors.append(f"unexpected Cab log: {actual}")
    elif planned == actual:
        # Recheck the observed outcome independently of the saved pass verdict.
        for command, row in zip(commands, logged):
            expected = command.get("expected_exit")
            observed = row.get("exit_code")
            if (type(expected) is not int or type(observed) is not int or expected != observed
                    or command.get("expected_refusal") != row.get("refusal_code")):
                errors.append(f"unexpected Cab outcome: {row['step']}")
    for row in logged:
        if row["run_id"] != plan["run_id"] or row["script"] != plan["script"]:
            errors.append(f"wrong run: {row['step']}")
        if row["verdict"] != "pass":
            errors.append(f"unsuccessful command: {row['step']}")
    expected = {(step, name) for step in CAB_STEPS for name in CAPTURE_FILES}
    errors.extend(f"missing {step}/{name}" for step, name in sorted(expected - captures))
    errors.extend(f"unexpected {step}/{name}" for step, name in sorted(captures - expected))
    return errors


def envelopes(run_dir, state_dir, out):
    run = Path(run_dir)
    captures = {
        (p.name, name) for p in (run / "steps").iterdir() for name in CAPTURE_FILES
        if not p.is_symlink() and (p / name).is_file() and not (p / name).is_symlink()
    }
    try:
        plan = decode_json((run / "plan.json").read_text(encoding="utf-8"))
        records = [decode_json(x) for x in (run / "log.jsonl").read_text(encoding="utf-8").split("\n")
                   if x.strip()]
        errors = capture_errors(plan, records, captures)
    except (KeyError, TypeError, ValueError, RecursionError, OSError):
        errors = ["invalid Cab plan or log"]
        records = []
    steps = [run / "steps" / step for step in CAB_STEPS if (step, "envelope.json") in captures]
    bad = flags_true = stderr_env = 0
    digests = {}
    for s in steps:
        try:
            with (s / "envelope.json").open("rb") as stream:
                env = read_envelope(stream)
        except (ValueError, RecursionError):
            bad += 1
        else:
            flags_true += sum(1 for f in FLAGS if env["flags"].get(f) is not False)
            flags_true += env["effect"].get("execution_authorized") is not False
            digests[s.name] = env["data_digest"]
        diag = s / "stderr.diag"
        if (s.name, "stderr.diag") not in captures:
            continue
        for line in diag.read_text(errors="replace").splitlines():
            try:
                v = json.loads(line)
            except ValueError:
                continue
            stderr_env += 1 if isinstance(v, dict) and "event" in v else 0
    exit_one = sum(1 for r in records if r.get("tag") == "cab_step" and r.get("exit_code") == 1)
    obj = {
        "capture_errors": errors,
        "envelopes": len(steps),
        "bad_lines": bad,
        "flags_true": flags_true,
        "exit_one": exit_one,
        "stderr_envelopes": stderr_env,
        "help_digest_equal": digests.get("help") is not None and digests.get("help") == digests.get("verbs"),
        "apply_executed": Path(state_dir).exists(),
    }
    Path(out).write_text(json.dumps(obj, sort_keys=True) + "\n")


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    {"envelopes": envelopes}[cmd](*args)
