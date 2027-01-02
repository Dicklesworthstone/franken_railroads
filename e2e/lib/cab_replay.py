"""BDX-0056. Independently bind the Cab audit to an earlier, validated control.

Everything below the run directory is evidence, never a source of executables.
The reference lives in the parent process. Only disposable views are varied.
"""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cab_cli as cab

SCRIPT = HERE.parent / "m0_cab_cli.sh"
REPO = HERE.parents[1]
STEPS = cab.CAB_STEPS
FILES = tuple((s, name) for s in STEPS for name in cab.CAPTURE_FILES)
EXTRA = ("steps/envelopes/producer.diag", "run_manifest.json", "envelopes.json", "validate_log.json")
META = ("plan.json", "log.jsonl", "runner_state.json") + EXTRA
CAP = cab.MAX_ENVELOPE_BYTES
RELEASE = "release_approve"
SETUP = "runner_setup"


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def save(path, value):
    with path.open("x", encoding="utf-8") as stream:
        json.dump(value, stream, sort_keys=True)
        stream.write("\n")


def capture(step, name="envelope.json"):
    return f"steps/{step}/{name}"


def child(parent, name, script, *args):
    """Run a new child, then validate again outside it. Preserve both process streams."""
    run = parent / name
    require(not run.exists() and not run.is_symlink(), "reused child directory")
    run_id = os.environ["E2E_RUN_ID"] + "-" + name
    env = {k: os.environ[k] for k in ("PATH", "FRR_BIN", "FRR_HARNESS_BIN")}
    env.update(E2E_RUN_DIR=str(run), E2E_RUN_ID=run_id, HOME=str(run / "work/home"),
               XDG_STATE_HOME=str(run / "work/state"), XDG_CONFIG_HOME=str(run / "work/config"))
    exits = {}
    for label, command in (
        (name, ["/bin/bash", script, *args]),
        (name + "-validate", [env["FRR_HARNESS_BIN"], "validate-log", run]),
    ):
        with (parent / (label + ".stdout")).open("xb") as out, (parent / (label + ".stderr")).open("xb") as err:
            result = subprocess.run(command, env=env, cwd=REPO, stdout=out, stderr=err)
        exits[label] = result.returncode
        save(parent / (label + ".exit.json"), dict(exit=result.returncode))
    validation = cab.regular_bytes(parent / (name + "-validate.stdout"), CAP)
    require(validation == cab.regular_bytes(run / "validate_log.json", CAP), "validator disagreement")
    return run, run_id, exits, cab.decode_json(validation)


def control(parent, name):
    return read_control(*child(parent, name, SCRIPT))


def doctor_inputs_match(run, plan):
    return cab.doctor_hashes(cab.doctor_inputs(run)) == plan["breakdown"]["doctor_inputs_sha256"]


def read_control(run, run_id, exits, validation):
    """Apply the same checks on initial execution and when reopening the saved inputs."""
    require(list(exits.values()) == [0, 0] and validation["verdict"] == {
        "verdict": "Valid", "met": True, "unmet_required": [],
    } and validation["plan_bead"] == "BD-0053" and validation["plan_self_test"] is False
        and validation["plan_plant"] is None, "Cab control did not qualify")
    # Freeze once. No expected observation is derived from a fault view.
    files = {key: cab.regular_bytes(run / key, CAP) for key in META}
    plan = cab.decode_json(files["plan.json"])
    require(doctor_inputs_match(run, plan), "changed Cab doctor inputs")
    manifest = cab.decode_json(files["run_manifest.json"])
    state = cab.decode_json(files["runner_state.json"])
    records = [cab.decode_json(line) for line in files["log.jsonl"].splitlines()]
    require(plan["run_id"] == run_id and plan["script"] == "m0_cab_cli"
            and all(manifest[key] == plan[key] for key in ("run_id", "script", "bead", "self_test"))
            and manifest.get("plant") is None and state["finished"] is True and not state["truncated"]
            and validation["records"] == records, "wrong or incomplete control")
    p15 = cab.decode_json(files["envelopes.json"])
    require(records[-2]["digest"] == cab.capture_digests(files["envelopes.json"])[0]
            and p15 == dict(envelopes=14, verified_digests=14, verified_stderr=14, flags_true=0,
                            stderr_envelopes=0, bad_lines=0, exit_one=0, apply_executed=False,
                            help_digest_equal=True, capture_errors=[]), "P15 control")
    rows = {row["step"]: row for row in records[:-2]}
    require(tuple(rows) == STEPS and len(records) == 16 and rows[RELEASE]["exit_code"] == 7
            and rows[RELEASE]["refusal_code"] == "RC-312", "Cab enrollment or expected refusal")
    ref = dict(run=run, id=run_id, files=files, p15=p15, rows=rows, exits=exits,
               budget=plan["budget"]["byte_budget"], stderr=state["cab_stderr_sha256"])
    result = verify(run, ref)
    require(result["ok"], "independent control failed")
    ref["control"] = result
    for step, name in FILES:
        path = capture(step, name)
        files[path] = cab.regular_bytes(run / path, CAP if name == "envelope.json" else ref["budget"])
    return ref


def read_scope(seen):
    """Count actual completed reads, including zero-byte diagnostics."""
    metadata = [key for key in META if key in seen]
    return dict(metadata=len(metadata), stdout=len(seen["stdout"]), stderr=len(seen["stderr"]),
                bytes=seen["stdout_bytes"] + seen["stderr_bytes"] + sum(len(seen[key]) for key in metadata))


def inspect_view(run, ref, profile=None):
    """Run the complete P15 on the view, retaining the exact digests it computed."""
    observed = {}
    if profile is not None:
        start = time.perf_counter_ns()
    p15 = cab.audit(run, run / "work/state/frr", observed, ref["budget"])
    if profile is not None:
        after_audit = time.perf_counter_ns()
    if not (run.is_symlink() or (run / "steps").is_symlink() or (run / "steps/envelopes").is_symlink()):
        for key in EXTRA:
            try:
                observed[key] = cab.regular_bytes(run / key, CAP)
            except (OSError, ValueError):
                pass  # Missing or unreadable evidence will differ from the required reference.
    if profile is not None:
        profile.update(audit_ns=after_audit - start, metadata_ns=time.perf_counter_ns() - after_audit)
    return p15, observed


def verify(run, ref, profile=None):
    p15, seen = inspect_view(run, ref, profile)
    if profile is not None:
        start = time.perf_counter_ns()
    # Test against the *original* logged output, not the file beside each envelope.
    changed = [key for key in META if seen.get(key) != ref["files"][key]]
    result = compare(p15, seen, ref, changed)
    if profile is not None:
        profile["bindings_ns"] = time.perf_counter_ns() - start
    return result


def compare(p15, seen, ref, changed):
    """Keep step attribution independent of failures in the terminal metadata."""
    missing = [capture(s, name) for s, name in FILES if (s, name) not in seen["captures"]]
    stdout, stderr, identity = [], [], []
    for step in STEPS:
        row = ref["rows"][step]
        if (step, "envelope.json") in seen["captures"] and seen["stdout"].get(step) != row["output_digest"]:
            stdout.append(step)
        if (step, "stderr.diag") in seen["captures"] and seen["stderr"].get(step) != ref["stderr"][step]:
            stderr.append(step)
        if seen["rows"].get(step) != row:
            identity.append(step)
    ok = p15 == ref["p15"] and not (changed or missing or stdout or stderr or identity)
    return dict(ok=ok, exit=0 if ok else 2, p15_ok=p15 == ref["p15"], changed=changed,
                missing=missing, bad_stdout=stdout, bad_stderr=stderr, wrong_row=identity,
                stdout=seen["stdout"], stderr=seen["stderr"], refusals=seen["refusals"],
                stdout_bytes=seen["stdout_bytes"], stderr_bytes=seen["stderr_bytes"],
                scope=read_scope(seen), errors=p15["capture_errors"])


def view(directory, ref, changes):
    """Write each object at most once. Never link mutable views back to a control."""
    directory.mkdir(parents=True)
    require(set(changes) <= ref["files"].keys(), "unknown injection target")
    for name, raw in ref["files"].items():
        data = changes.get(name, raw)
        if data is None:
            continue
        path = directory / name
        path.parent.mkdir(exist_ok=True, parents=True)
        with path.open("xb") as stream:
            stream.write(data)
    return directory


def substitutions(raw):
    # Both variants are valid envelopes. Change one nibble of a field checked
    # for shape by P15, or add exactly one space in front of the terminator.
    pos = re.search(rb'"data_digest"\s*:\s*"([a-f0-9]{64})"', raw).start(1)
    return (raw[:pos] + (b"1" if raw[pos] == 48 else b"0") + raw[pos+1:], raw[:-1] + b" \n")


def roster():
    names = ["omit-" + step + "-" + name for step, name in FILES]
    names.extend(kind + "-" + step for step in STEPS for kind in ("byte", "space"))
    return names + ["swap", "mixed", "other", "rebound", "diagnostic", "sample"]


def injections(ref, other):
    files = ref["files"]
    for step, name in FILES:
        path = capture(step, name)
        yield {path: None}, dict(missing=[path])
    for step in STEPS:
        path = capture(step)
        for data in substitutions(files[path]):
            yield {path: data}, dict(bad_stdout=[step])
    a, b = capture(SETUP), capture(RELEASE)
    require(files[a] != files[b], "indistinguishable setup and refusal")
    yield {a: files[b], b: files[a]}, dict(bad_stdout=[SETUP, RELEASE])
    require(files[a] == other["files"][a] and ref["id"] != other["id"], "no genuine equal-byte control")
    log = files["log.jsonl"]
    foreign = other["files"]["log.jsonl"].splitlines(keepends=True)[0]
    yield {a: other["files"][a], "log.jsonl": foreign + log.split(b"\n", 1)[1]}, dict(
        changed=["log.jsonl"], wrong_row=[SETUP])
    # Whole-run substitution can pass even a complete self-consistent P15.
    yield other["files"], dict(
        changed=[key for key in META if files[key] != other["files"][key]], wrong_row=list(STEPS),
        bad_stdout=[s for s in STEPS if files[capture(s)] != other["files"][capture(s)]],
        bad_stderr=[s for s in STEPS if files[capture(s, "stderr.diag")] != other["files"][capture(s, "stderr.diag")]],
        p15_ok=True)
    replacement = substitutions(files[b])[1]
    original = ref["rows"][RELEASE]["output_digest"].encode()
    require(log.count(original) == 1, "ambiguous digest replacement")
    forged = log.replace(original, cab.capture_digests(replacement)[0].encode())
    yield {b: replacement, "log.jsonl": forged}, dict(
        changed=["log.jsonl"], wrong_row=[RELEASE], bad_stdout=[RELEASE], p15_ok=True)
    diag = capture(RELEASE, "stderr.diag")
    yield {diag: files[diag] + b"x"}, dict(bad_stderr=[RELEASE])
    state = cab.decode_json(files["runner_state.json"])
    state["cab_stderr_sha256"][RELEASE] = None
    yield {"runner_state.json": json.dumps(state).encode()}, dict(changed=["runner_state.json"])


def difference(raw, value):
    if value is None:
        return 0
    if raw == value:
        return None
    return next((i for i, (a, b) in enumerate(zip(raw, value)) if a != b), min(len(raw), len(value)))


def run_case(parent, ref, name, changes, expected):
    first = {key: difference(ref["files"][key], data) for key, data in changes.items()}
    require(any(n is not None for n in first.values()), "inactive plant " + name)
    run = view(parent / "views" / name, ref, changes)
    start = time.perf_counter_ns()
    actual = verify(run, ref)
    elapsed = time.perf_counter_ns() - start
    required = dict(missing=[], bad_stdout=[], bad_stderr=[], changed=[], wrong_row=[], p15_ok=False, exit=2)
    required.update(expected)
    ok = all(actual[key] == value for key, value in required.items())
    if name == "sample":
        ok = ok and "truncated stderr: " + RELEASE in actual["errors"]
    return dict(case=name, run_id=ref["id"], ok=ok, expected=required, observed=actual,
                duration_ns=elapsed, first_changed_byte=first)


def describe(ref):
    rows = ref["rows"]
    return dict(run_id=ref["id"], exits=ref["exits"], observed=ref["control"],
                input_sha256={key: hashlib.sha256(ref["files"][key]).hexdigest() for key in META},
                expected={s: dict(exit=rows[s]["exit_code"], refusal=rows[s]["refusal_code"],
                                  stdout=rows[s]["output_digest"], stderr=ref["stderr"][s]) for s in STEPS})


def unchanged(ref):
    if not doctor_inputs_match(ref["run"], cab.decode_json(ref["files"]["plan.json"])):
        return False
    return verify(ref["run"], ref) == ref["control"] and all(
        cab.regular_bytes(ref["run"] / key, len(data)) == data for key, data in ref["files"].items())


def bindings(parent):
    names = roster()
    plan = cab.decode_json(cab.regular_bytes(parent / "plan.json", CAP))["breakdown"]
    require(plan["cases"] == names and plan["inputs"] == list(STEPS) and len(set(names)) == 62, "enrollment")
    ref = control(parent, "original")
    other = control(parent, "independent")
    changes = {capture(RELEASE): None} if os.environ.get("E2E_PLANT") == "omit_refusal" else {}
    clean = verify(view(parent / "candidate", ref, changes), ref)
    cases = []
    for name, (changes, expected) in zip(names, injections(ref, other), strict=True):
        cases.append(run_case(parent, ref, name, changes, expected))
    failed = [case["case"] for case in cases if not case["ok"]]
    immutable = unchanged(ref) and unchanged(other)
    return dict(ok=clean["ok"] and immutable and not failed, immutable=immutable,
                controls=[describe(ref), describe(other)], candidate=clean, cases=cases,
                enrolled=len(names), executed=len(cases), unexecuted=len(names)-len(cases), skipped=0,
                false_successes=sum(c["observed"]["ok"] for c in cases), failed=failed,
                refusals=[len(r["control"]["refusals"]) for r in (ref, other)],
                first_mismatch="candidate" if not clean["ok"] else next(iter(failed), None))


def fault(parent):
    # This path conflict is a BD-0049 self-test. It cannot qualify any Cab run.
    run, run_id, exits, report = child(parent, "output-fault", HERE.parent / "m0_cab_capture_replay.sh",
                                      "--self-test")
    pack = run / "crash_pack"
    bundle = cab.decode_json(cab.regular_bytes(pack / "bundle.json", CAP))
    failure, later, summary = report["records"]
    counts = dict(denominator=2, passed=0, failed=1, faults=1, skipped=0, unexecuted=1)
    valid_pack = (bundle["run_id"] == run_id and bundle["bead"] == "BD-0049"
                  and bundle["failing_step"] == RELEASE and bundle["step_artifacts_dir"] == "steps/" + RELEASE
                  and cab.regular_bytes(pack / "plan.json", CAP) == cab.regular_bytes(run / "plan.json", CAP)
                  and cab.decode_json(cab.regular_bytes(pack / "failing_record.json", CAP)) == failure)
    ok = (list(exits.values()) == [3, 2] and report["plan_self_test"] is True and valid_pack
          and report["verdict"]["verdict"] == "Valid" and report["verdict"]["met"] is False
          and failure["tag"] == "runner_fault" and failure["phase"] == "output"
          and failure["step"] == RELEASE and "stderr.diag" in failure["cause"]
          and later["step"] == SETUP and later["verdict"] == "unexecuted"
          and not (run / "steps" / SETUP).exists() and summary["first_failing"] == RELEASE
          and all(summary[key] == n for key, n in counts.items()))
    return dict(ok=ok, self_test=True, exits=exits, run_id=run_id, phase=failure.get("phase"),
                crash_pack=valid_pack, expected=counts, observed={key: summary[key] for key in counts})


def artifact(step, predicate):
    return dict(step=step, kind="artifact_step", required=True, object=step + ".json",
                predicate="child_exit == 0 && ok == true && " + predicate)


def main(command):
    if command == "plan":
        plan = dict(bead="BDX-0056", reruns="BD-0053", breakdown=dict(
            inputs=STEPS, cases=roster(), host=os.uname().sysname + " " + os.uname().machine,
            control_runs=["original", "independent"], self_test="BD-0049 stderr.diag output fault"),
            steps=[artifact("bindings", "executed == 62 && false_successes == 0 && immutable == true"),
                   artifact("fault", 'self_test == true && phase == "output" && crash_pack == true')])
        print(json.dumps(plan))
        return 0
    action = {"bindings": bindings, "fault": fault}.get(command)
    if action is None:
        return 4
    result = action(Path.cwd())
    save(Path(command + ".json"), result)
    print(command, "ok", result["ok"], "first mismatch", result.get("first_mismatch"), file=sys.stderr)
    return 0 if result["ok"] else 2


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1]) if len(sys.argv) == 2 else 4)
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as error:
        print("Cab replay fault:", error, file=sys.stderr)
        sys.exit(3)
