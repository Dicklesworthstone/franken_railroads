"""BD-0053 e2e helper (`e2e/m0_cab_cli.sh`, step 15): audit every envelope the Cab steps captured.

Usage: cab_cli.py envelopes <run_dir> <state_dir> <out.json>

Reads `<run_dir>/steps/<step>/envelope.json` (stdout) and `stderr.diag` (stderr) for each cab step, and
`<run_dir>/log.jsonl` for the logged exit codes, then writes one object:
  bad_lines         stdout lines that are not an envelope object with a `flags` object
  flags_true        hard-false flags that are not false, plus envelopes with effect.execution_authorized
  exit_one          cab steps whose logged exit code is 1
  stderr_envelopes  stderr lines that parse as an envelope
  help_digest_equal `frr --help` and `frr verbs` carry the same data_digest
  apply_executed    the refused `doctor apply` executed a repair (its state directory now exists)
  capture_errors    missing or unexpected files, inconsistent step sequence or mixed run
"""

import json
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


def capture_errors(plan, records, captures):
    errors = []
    planned = [s["step"] for s in plan["steps"] if s["kind"] == "cab_step" and s["required"]]
    logged = [r for r in records if r["tag"] == "cab_step"]
    if planned != list(CAB_STEPS):
        errors.append(f"unexpected Cab plan: {planned}")
    actual = [r["step"] for r in logged]
    if actual != list(CAB_STEPS):
        errors.append(f"unexpected Cab log: {actual}")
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
    plan = json.loads((run / "plan.json").read_text())
    records = [json.loads(x) for x in (run / "log.jsonl").read_text().splitlines() if x.strip()]
    captures = {
        (p.name, name) for p in (run / "steps").iterdir() for name in CAPTURE_FILES
        if not p.is_symlink() and (p / name).is_file() and not (p / name).is_symlink()
    }
    steps = [run / "steps" / step for step in CAB_STEPS if (step, "envelope.json") in captures]
    bad = flags_true = stderr_env = 0
    digests = {}
    for s in steps:
        lines = (s / "envelope.json").read_text(errors="replace").splitlines()
        if len(lines) != 1:
            bad += max(1, len(lines))
        for line in lines:
            try:
                env = json.loads(line)
            except ValueError:
                bad += 1
                continue
            if not isinstance(env, dict) or not isinstance(env.get("flags"), dict):
                bad += 1
                continue
            flags_true += sum(1 for f in FLAGS if env["flags"].get(f) is not False)
            flags_true += 1 if (env.get("effect") or {}).get("execution_authorized") is not False else 0
            digests[s.name] = env.get("data_digest")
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
        "capture_errors": capture_errors(plan, records, captures),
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
