"""BD-0053 e2e helper (`e2e/m0_cab_cli.sh`, step 15): audit every envelope the Cab steps captured.

Usage: cab_cli.py envelopes <run_dir> <state_dir> <out.json>

FRR_HARNESS_BIN must be the absolute path to the trusted frr-harness selected
by e2e/lib/runner.sh. Set it explicitly for standalone replay.

Reads `<run_dir>/steps/<step>/envelope.json` (stdout) and `stderr.diag` (stderr) for each cab step, and
`<run_dir>/log.jsonl` for the logged exit codes, then writes one object:
  bad_lines         captures without exactly one bounded M0 envelope
  flags_true        hard-false flags that are not false, plus envelopes with effect.execution_authorized
  exit_one          cab steps whose logged exit code is 1
  stderr_envelopes  stderr lines that parse as an envelope
  help_digest_equal `frr --help` and `frr verbs` carry the same data_digest
  apply_executed    the refused `doctor apply` executed a repair (its state directory now exists)
  verified_digests  captured stdout lines matching their exact logged BLAKE3 output_digest
  verified_stderr   complete diagnostic files matching the runner's per-step SHA-256 digests
  capture_errors    file inventory, run identity, sequence or planned outcome mismatches
"""

import hashlib
import io
import json
import os
import re
import stat
import subprocess
import sys
from pathlib import Path

FLAGS = ["movement_authority_issued", "track_safety_signoff", "regulatory_compliance_claim", "real_carrier_forecast"]

# BD-0053 inputs in script order, even if a step disappears from both plan and log.
# Each tuple gives the runner verb, event schema and M0 request ID. Derive the ID
# from the script arguments, never from the output under test (frr-cli/out.rs
# req_id: "req-" + first 16 hex digits of BLAKE3 of NUL-joined argv after the
# executable, no trailing NUL). Even --help and verbs have distinct request IDs.
CAB_COMMANDS = {
    "runner_setup": ("bare", "frr.version/1", "req-fa0d448e0f9a0df5"),
    "verbs": ("verbs", "frr.verbs/1", "req-400e09c3c35b4e94"),
    "verbs_decide": ("verbs", "frr.verbs/1", "req-c3a38dbbbd53f1a1"),
    "help": ("bare", "frr.verbs/1", "req-b4404157a43721f0"),
    "verb_help": ("decide", "frr.help/1", "req-0691dd69c9f1f4f7"),
    "robot_docs_budget": ("robot-docs", "frr.robot.docs/1", "req-304b740d50fc23b0"),
    "mutating_refused": ("decide", "frr.decide.commit/1", "req-ec5d4de0806b015b"),
    "release_approve": ("release", "frr.release.approve/1", "req-44be2bcfb3ac637b"),
    "authority_mint": ("authority", "frr.authority.mint/1", "req-b57d65f21bf2d5a4"),
    "unknown_verb": ("no-such-verb", "frr.usage/1", "req-03a6fc76631b6fc9"),
    "consolidated": ("src", "frr.usage/1", "req-1ae29eb30e76536f"),
    "doctor": ("doctor", "frr.doctor/1", "req-c93a58a77d99b75c"),
    "doctor_plan": ("doctor", "frr.doctor.plan/1", "req-3d28ed300a33b230"),
    "doctor_apply_other": ("doctor", "frr.doctor.apply/1", "req-a6faa4fcb357eb84"),
}
CAB_STEPS = tuple(CAB_COMMANDS)
CAPTURE_FILES = ("envelope.json", "stderr.diag")
MAX_ENVELOPE_BYTES = 4 << 20  # Same inclusive stdout limit as frr-harness.
DOCTOR_INPUTS = ("Cargo.lock", "registries/verbs.toml", "registries/licence_positions.toml",
                 "registries/policy_matrix.toml")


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


class CaptureError(ValueError):
    """A fixed, safe explanation of a framing or file-integrity failure."""


def read_exact(stream, size):
    """A short read or a file that grew during capture cannot prove completeness."""
    raw = read_diagnostic(stream, size)
    if len(raw) != size:
        raise CaptureError("capture length changed")
    return bytes(raw)


def regular_bytes(path, limit):
    """Bound regular files before opening, and recheck the actual descriptor."""
    before = path.lstat()
    if not stat.S_ISREG(before.st_mode):
        raise CaptureError("irregular capture")
    if before.st_size > limit:
        raise CaptureError("oversized capture")

    def open_file(name, flags):
        return os.open(name, flags | os.O_NOFOLLOW | os.O_NONBLOCK)

    with open(path, "rb", opener=open_file) as stream:
        current = os.fstat(stream.fileno())
        if not os.path.samestat(before, current) or before.st_size != current.st_size:
            raise CaptureError("capture replaced")
        raw = read_exact(stream, current.st_size)
        if os.fstat(stream.fileno()).st_size != len(raw):
            raise CaptureError("capture length changed")
        return raw


def doctor_inputs(root):
    if root.is_symlink() or (root / "registries").is_symlink():
        raise CaptureError("linked doctor inputs")
    return {key: regular_bytes(root / key, MAX_ENVELOPE_BYTES) for key in DOCTOR_INPUTS}


def doctor_hashes(inputs):
    return {name: hashlib.sha256(raw).hexdigest() for name, raw in inputs.items()}


def prepare_doctor(run):
    """The runner launches Cab steps in the run, which can be outside the checkout."""
    inputs = doctor_inputs(Path(__file__).resolve().parents[2])
    if run.is_symlink():
        raise CaptureError("linked Cab run")
    (run / "registries").mkdir()
    for name, raw in inputs.items():
        with (run / name).open("xb") as output:
            output.write(raw)
    return doctor_hashes(inputs)


def metadata(run, name, evidence):
    raw = regular_bytes(run / name, MAX_ENVELOPE_BYTES)
    if evidence is not None:
        evidence[name] = raw
    return raw.decode("utf-8")


def read_envelope(stream):
    """Validate the M0 wire shape before relying on flags or comparing digests."""
    raw = stream.read(MAX_ENVELOPE_BYTES + 1)
    if not raw:
        raise CaptureError("empty capture")
    if len(raw) > MAX_ENVELOPE_BYTES:
        raise CaptureError("oversized capture")
    if not raw.endswith(b"\n") or len(raw.splitlines()) != 1:
        raise CaptureError("invalid terminator")
    env = decode_json(raw.decode("utf-8"))
    # The M0 CLI adds data_digest to the fields from frr-verbs::Envelope.
    if not isinstance(env, dict) or type(env.get("v")) is not int or env["v"] != 1:
        raise ValueError("invalid envelope version")
    if not all(isinstance(env.get(k), str) and env[k].strip() for k in ("event", "req")):
        raise ValueError("missing envelope identity")
    if env.get("mode") not in ("sim", "shadow") or env.get("reality") != "no-claim":
        raise ValueError("unexpected M0 mode or claim")
    if not all(k in env and env[k] is None for k in ("world", "target", "provider_lane", "certificate")):
        raise ValueError("unexpected M0 context")
    if not all(isinstance(env.get(k), dict) for k in ("flags", "effect", "anchor", "budget", "page", "data")):
        raise ValueError("invalid envelope objects")
    if (env["anchor"].get("belief_rev") != "0000000000000000"
            or env["anchor"].get("snapshot", False) is not None
            or env["effect"].get("release", False) is not None
            or env["page"].get("next_cursor", False) is not None):
        raise ValueError("unexpected M0 state or release")
    budget = env["budget"]
    if (type(budget.get("est_tokens")) is not int or budget["est_tokens"] <= 0
            or budget.get("estimator") != "frr.tokens.utf8div4/1"
            or type(budget.get("truncated")) is not bool):
        raise ValueError("invalid token budget")
    for items in (budget.get("omitted"), env.get("warnings"), env.get("next_actions")):
        if not isinstance(items, list) or not all(isinstance(i, dict) for i in items):
            raise ValueError("invalid envelope lists")
    if not any(w.get("code") == "degraded.read_only" for w in env["warnings"]):
        raise ValueError("missing M0 degraded warning")
    digest = env.get("data_digest")
    if env.get("replayed") is not False:
        raise ValueError("expected an original M0 response")
    if not isinstance(digest, str) or not re.fullmatch("[0-9a-f]{64}", digest):
        raise ValueError("invalid data digest")
    return env, raw


def capture_digests(payload):
    """Use the same native implementation as the recorder, in one bounded batch."""
    # The producer runs in the capture directory. Never search it or PATH for
    # an executable. Only the operator's runner selection may name the binary.
    harness = Path(os.environ.get("FRR_HARNESS_BIN", ""))
    if not harness.is_absolute() or not harness.is_file():
        raise ValueError("expected an absolute FRR_HARNESS_BIN")
    result = subprocess.run([harness, "e2e", "cab-digests"], input=payload,
                            stdout=subprocess.PIPE, check=True)
    if not result.stdout.endswith(b"\n"):
        raise ValueError("incomplete Cab digest response")
    return result.stdout[:-1].decode("ascii").split("\n")


def verify_digests(names, records, observed):
    """Never zip a short reply against the original roster or count a partial result."""
    if (not names or len(names) > len(CAB_STEPS) or len(observed) != len(names)
            or len(set(names)) != len(names)
            or any(not re.fullmatch("blake3:[0-9a-f]{64}", digest) for digest in observed)):
        return 0, ["invalid Cab digest response"]
    failures = [f"output digest mismatch: {name}" for name, digest in zip(names, observed)
                if records.get(name, {}).get("output_digest") != digest]
    return len(names) - len(failures), failures


def command_matches(step, env, row):
    """Bind command identity and typed refusal. This does not recompute output_digest."""
    verb, event, request = CAB_COMMANDS[step]
    mode = "shadow" if step in ("release_approve", "authority_mint") else "sim"
    if (row.get("verb") != verb or env["event"] != event or env["req"] != request
            or env["mode"] != mode or env["reality"] != row.get("reality")):
        return False
    flags = row.get("flags")
    if not isinstance(flags, dict) or any(flags.get(f) is not False for f in FLAGS):
        return False
    digest = row.get("output_digest")
    if not isinstance(digest, str) or not re.fullmatch("blake3:[0-9a-f]{64}", digest):
        return False
    # The runner also understands a flat refusal_code. It must never mask a
    # missing or contradictory nested refusal in the actual M0 wire format.
    code = row.get("refusal_code")
    if "refusal_code" not in row or env.get("refusal_code", code) != code:
        return False
    if code is None:
        return "refusal" not in env
    refusal = env.get("refusal")
    return (isinstance(code, str) and re.fullmatch("RC-[0-9]{3}", code) is not None
            and isinstance(refusal, dict) and refusal.get("code") == code
            and type(refusal.get("exit")) is int and refusal["exit"] == row.get("exit_code"))


def read_diagnostic(stream, remaining):
    """Read up to the first excess byte without allocating the whole u64 budget."""
    data = bytearray()
    while len(data) <= remaining:
        chunk = stream.read(min(64 * 1024, remaining - len(data) + 1))
        if not chunk:
            break
        data.extend(chunk)
    return data


def count_stderr_envelopes(lines):
    # Iterate physical lines. str.splitlines() can split a single valid JSON
    # string at an embedded Unicode line separator and hide an envelope.
    count = 0
    for line in lines:
        try:
            value = json.loads(line)
        except ValueError:
            continue
        if isinstance(value, dict) and "event" in value:
            count += 1
    return count


def match_stderr(expected, observed):
    """A masked, complete stream can be empty. A sample cannot prove stream purity."""
    if not isinstance(expected, dict) or set(expected) != set(CAB_STEPS):
        return 0, ["invalid Cab diagnostic evidence"]
    errors = []
    for step, digest in observed.items():
        if expected[step] is None:
            errors.append(f"truncated stderr: {step}")
        elif expected[step] != digest:
            errors.append(f"stderr digest mismatch: {step}")
    return len(observed) - len(errors), errors


def diagnostic_total(state, plan, records, producer):
    """Return the admitted Cab bytes at step 15 or after a completed replay."""
    if (any(state[k] is not False for k in ("stopped", "interrupted", "has_runner_fault"))
            or state["first_failing"] is not None or type(state["finished"]) is not bool
            or type(state["truncated"]) is not bool):
        raise ValueError("unsuccessful runner state")
    total = state["sampled_bytes_admitted"]
    if type(total) is not int or not 0 <= total <= plan["budget"]["byte_budget"]:
        raise ValueError("invalid diagnostic count")
    tags = [r["tag"] for r in records]
    cab = ["cab_step"] * len(CAB_STEPS)
    if not state["finished"]:
        # The producer is still running. Its own diagnostics cannot enter
        # the byte count until after this check returns.
        if (tags != cab or state["last_completed_step"] != CAB_STEPS[-1]
                or state["truncated"] or "cab_stderr_sha256" not in state):
            raise ValueError("incomplete Cab steps")
        return total

    if tags != cab + ["artifact_step", "summary"] or state["last_completed_step"] != "envelopes":
        raise ValueError("incomplete terminal log")
    artifact, summary = records[-2:]
    if any(row[key] != plan[key] for row in (artifact, summary) for key in ("script", "run_id")):
        raise ValueError("mixed terminal log")
    if (artifact["step"] != "envelopes" or artifact["object"] != "envelopes.json"
            or artifact["verdict"] != "pass" or type(artifact["child_exit"]) is not int
            or artifact["child_exit"] != 0):
        raise ValueError("unsuccessful final producer")
    counts = {"denominator": len(cab) + 1, "passed": len(cab) + 1,
              "failed": 0, "skipped": 0, "faults": 0, "unexecuted": 0}
    if (summary["first_failing"] is not None
            or any(type(summary[k]) is not int or summary[k] != v for k, v in counts.items())):
        raise ValueError("unsuccessful terminal summary")
    budget = summary["budget"]
    if (type(budget["byte_budget"]) is not int or budget["byte_budget"] != plan["budget"]["byte_budget"]
            or type(budget["sampled_bytes_admitted"]) is not int or budget["sampled_bytes_admitted"] != total
            or budget["truncated"] is not state["truncated"]
            or (state["truncated"] and "cab_stderr_sha256" not in state)
            or producer.is_symlink() or not producer.is_file()):
        raise ValueError("inconsistent terminal budget")
    # With all Cab digests present, a later truncation can belong to the
    # artifact producer alone. Its retained bytes are outside the Cab roster.
    return total - producer.stat().st_size


def verify_stderr(run, plan, records, observed, size, evidence=None):
    try:
        state = decode_json(metadata(run, "runner_state.json", evidence))
        if not isinstance(state, dict):
            raise ValueError("invalid runner state")
        verified = 0
        if "cab_stderr_sha256" in state:
            verified, errors = match_stderr(state["cab_stderr_sha256"], observed)
            if errors:
                return verified, errors  # Preserve exact step attribution.
        producer = run / "steps" / "envelopes" / "producer.diag"
        if diagnostic_total(state, plan, records, producer) != size:
            return 0, ["diagnostic byte count mismatch" if verified else "incomplete historical diagnostics"]
        return verified, []  # Historical totals never grant per-step credit.
    except (KeyError, TypeError, ValueError, RecursionError, OSError):
        return 0, ["invalid Cab diagnostic evidence"]


def capture_errors(plan, records, captures):
    errors = []
    if plan["script"] != "m0_cab_cli" or not isinstance(plan["run_id"], str) or not plan["run_id"].strip():
        errors.append("invalid Cab run identity")
    commands = [s for s in plan["steps"] if s["kind"] == "cab_step"]
    planned = [s["step"] for s in commands]
    logged = [r for r in records if r["tag"] == "cab_step"]
    if planned != list(CAB_STEPS) or any(s.get("required") is not True for s in commands):
        errors.append(f"unexpected Cab plan: {planned}")
    artifacts = [s for s in plan["steps"] if s["kind"] != "cab_step"]
    if (len(artifacts) != 1 or plan["steps"][-1] != artifacts[0]
            or artifacts[0]["kind"] != "artifact_step" or artifacts[0]["step"] != "envelopes"
            or artifacts[0].get("object") != "envelopes.json" or artifacts[0].get("required") is not True):
        errors.append("unexpected final Cab audit step")
    actual = [r["step"] for r in logged]
    if actual != list(CAB_STEPS):
        errors.append(f"unexpected Cab log: {actual}")
        errors.extend(f"duplicate Cab row: {s}" for s in CAB_STEPS if actual.count(s) > 1)
        if any(s not in CAB_STEPS for s in actual):
            errors.append("undeclared Cab row")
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


def audit(run, state_dir, evidence=None, byte_limit=None):
    """P15 for both the producer and replay. Retain observations only on request."""
    captures = set()
    try:
        folders = run / "steps"
        if run.is_symlink() or folders.is_symlink():
            raise ValueError("linked capture root")
        captures = {
            (p.name, name) for p in folders.iterdir() for name in CAPTURE_FILES
            if not p.is_symlink() and not (p / name).is_symlink() and (p / name).is_file()
        }
        plan = decode_json(metadata(run, "plan.json", evidence))
        records = [decode_json(x) for x in metadata(run, "log.jsonl", evidence).split("\n") if x.strip()]
        errors = capture_errors(plan, records, captures)
        for step in CAB_STEPS:
            for name in CAPTURE_FILES:
                if (step, name) not in captures and (
                        (folders / step).is_symlink() or (folders / step / name).is_symlink()):
                    errors.append(f"symlink: {step}/{name}")
        byte_budget = plan["budget"]["byte_budget"]
        if (type(byte_budget) is not int or not 0 <= byte_budget < 2**64
                or (byte_limit is not None and byte_budget > byte_limit)):
            raise ValueError("invalid run budget")
    except (AttributeError, KeyError, TypeError, ValueError, RecursionError, OSError):
        errors = ["invalid Cab plan or log"]
        plan, records, byte_budget = {}, [], 0
    by_step = {r["step"]: r for r in records
               if r["tag"] == "cab_step" and isinstance(r["step"], str)}
    steps = [run / "steps" / step for step in CAB_STEPS if (step, "envelope.json") in captures]
    bad = flags_true = stderr_env = verified = 0
    digests = {}
    # Only complete, single-line captures enter this buffer. Keep their names
    # alongside them so one omitted or malformed record cannot shift the rest.
    payload = bytearray()
    names = []
    observed = {}
    refusals = {}
    for s in steps:
        try:
            raw = regular_bytes(s / "envelope.json", MAX_ENVELOPE_BYTES)
            env, raw = read_envelope(io.BytesIO(raw))
        except (ValueError, RecursionError, OSError) as error:
            bad += 1
            # Keep payloads and operating-system messages out of the report.
            cause = str(error) if isinstance(error, CaptureError) else "invalid capture"
            errors.append(f"{cause}: {s.name}/envelope.json")
        else:
            payload.extend(raw)
            names.append(s.name)
            refusal = env.get("refusal")
            if isinstance(refusal, dict):
                code = refusal.get("code")
                if isinstance(code, str) and re.fullmatch("RC-[0-9]{3}", code):
                    refusals[s.name] = code
            if s.name in by_step and not command_matches(s.name, env, by_step[s.name]):
                errors.append(f"mismatched Cab capture: {s.name}")
            flags_true += sum(1 for f in FLAGS if env["flags"].get(f) is not False)
            flags_true += env["effect"].get("execution_authorized") is not False
            digests[s.name] = env["data_digest"]
    diagnostics = {}
    diag_size = 0
    for step in CAB_STEPS:
        if (step, "stderr.diag") not in captures:
            continue
        try:
            raw = regular_bytes(run / "steps" / step / "stderr.diag", byte_budget - diag_size)
            diag_size += len(raw)
            diagnostics[step] = "sha256:" + hashlib.sha256(raw).hexdigest()
            # Split raw bytes before decoding. Unicode separators in a JSON
            # string must not obscure the enclosing event.
            stderr_env += count_stderr_envelopes(line.decode("utf-8", errors="replace")
                                                 for line in raw.splitlines())
        except (OSError, OverflowError, RecursionError, ValueError):
            errors.append(f"unreadable {step}/stderr.diag")
    verified_stderr, failures = verify_stderr(run, plan, records, diagnostics, diag_size, evidence)
    errors.extend(failures)
    if names:
        try:
            values = capture_digests(payload)
            verified, failures = verify_digests(names, by_step, values)
            if len(names) == len(values):
                observed = dict(zip(names, values))
            errors.extend(failures)
        except (OSError, subprocess.CalledProcessError, ValueError):
            errors.append("Cab digest computation failed")
    exit_one = sum(1 for r in records if r.get("tag") == "cab_step" and r.get("exit_code") == 1)
    obj = {
        "capture_errors": errors,
        "envelopes": len(steps),
        "verified_digests": verified,
        "verified_stderr": verified_stderr,
        "bad_lines": bad,
        "flags_true": flags_true,
        "exit_one": exit_one,
        "stderr_envelopes": stderr_env,
        "help_digest_equal": digests.get("help") is not None and digests.get("help") == digests.get("verbs"),
        "apply_executed": Path(state_dir).exists(),
    }
    if evidence is not None:
        evidence.update(rows=by_step, stdout=observed, stderr=diagnostics, refusals=refusals,
                        captures=captures, stdout_bytes=len(payload), stderr_bytes=diag_size)
    return obj


def envelopes(run_dir, state_dir, out):
    obj = audit(Path(run_dir), state_dir)
    Path(out).write_text(json.dumps(obj, sort_keys=True) + "\n")


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    if cmd == "prepare-doctor":
        run, = args
        print(json.dumps(prepare_doctor(Path(run)), sort_keys=True))
    else:
        {"envelopes": envelopes}[cmd](*args)
