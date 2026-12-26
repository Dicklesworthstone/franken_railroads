"""BD-0056. Audit live Cab captures and run the enrolled fixture examples."""

import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tomllib

# Also usable under python -I from the runner's artifact directory.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cab_cli as cab

ROOT = Path(__file__).resolve().parents[2]
COMMANDS = {
    "robot_docs": (0, None, "budget.est_tokens > 0 && len(data.verbs) > 0 && len(data.refusals) > 0"),
    "dp_schema": (0, None, 'data.id == "frr.dp.batch/1"'),
    "triage": (0, None, "data.capabilities.missing > 0 && len(next_actions) > 0"),
    "doctor": (4, "RC-618", "data.summary.asupersync_packages == 1 && len(data.checks) > 0"),
    "doctor_plan": (0, None, "data.digest != null && len(data.plan) > 0"),
    "doctor_apply_other": (6, "RC-632", "len(data.executed) == 0"),
    "verbs_decide": (0, None, "data.count > 0 && data.count <= 7"),
    "mutating_refused": (4, "RC-612", 'refusal.retry.kind == "after"'),
    "release_approve": (7, "RC-312", "len(warnings) > 0"),
    "unknown_verb": (2, None, 'data.error == "unknown_verb"'),
}


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def inventory():
    def read(path, key):
        return tomllib.loads((ROOT / path).read_text(encoding="utf-8"))[key]
    verbs = read("registries/verbs.toml", "verb")
    criteria = read("crates/frr-harness/data/criteria.toml", "criterion")
    subjects = {c["criterion"]: c["subject"]["kind"] == "present" for c in criteria}
    return verbs, subjects


def clean_env(run):
    work = run / "work"
    work.mkdir(parents=True, exist_ok=True)
    require(not work.is_symlink() and "FRR_ROBOT" not in os.environ, "unsafe work directory or FRR_ROBOT set")
    for key, name in [("HOME", "home"), ("XDG_STATE_HOME", "state"), ("XDG_CONFIG_HOME", "config")]:
        directory = work / name
        require(os.environ.get(key) == str(directory), f"unexpected {key}")
        directory.mkdir(exist_ok=True)
        require(not directory.is_symlink() and not any(directory.iterdir()), f"nonempty or linked {key}")


def binary_hash(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def flags(env):
    require(set(env["flags"]) == set(cab.FLAGS) and all(v is False for v in env["flags"].values())
            and env["effect"]["execution_authorized"] is False, "unexpected authority")


def plan(run, binary):
    steps = []
    for name, (code, refusal, predicate) in COMMANDS.items():
        if name == "mutating_refused" and os.getenv("E2E_PLANT") == "wrong-refusal":
            refusal = "RC-613"
        steps.append(dict(step=name, kind="cab_step", required=True, expected_exit=code,
                          expected_refusal=refusal, predicate=predicate))
    for name, exit_value, fields in [("examples", "0", ["present", "missing", "unlinked", "examples", "error",
                                                        "doctor_digest", "envelope_error"]),
                                     ("envelopes", "null", ["checked", "doctor_digest", "error"])]:
        steps.append(dict(step=name, kind="artifact_step", required=True, object=name + ".json",
                          predicate=f"child_exit == {exit_value} && ok == true", record=fields))
    details = dict(host=[platform.system(), platform.machine()], setup_fault="")
    try:
        clean_env(run)
        details.update(frr_sha256=binary_hash(binary), harness_sha256=binary_hash(os.environ["FRR_HARNESS_BIN"]))
        child = subprocess.run([binary, "--version"], capture_output=True, check=True, timeout=30)
        version, _ = cab.read_envelope(io.BytesIO(child.stdout))
        flags(version)
        require(version["event"] == "frr.version/1" and cab.count_stderr_envelopes(child.stderr.splitlines()) == 0,
                "invalid version streams")
        details["version"] = version["data"]
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError) as error:
        details["setup_fault"] = str(error)[:400]
    return dict(bead="BD-0056", steps=steps, frr_binary=str(Path(binary).resolve()), breakdown=details,
                plant=os.getenv("E2E_PLANT") or None)


def enrollment(verbs, subjects):
    entries = []
    seen = set()
    for verb in verbs:
        for example in verb.get("examples", []):
            key = verb["capability"]
            request = example["request"]
            prefix = verb["name"].split(".")
            require(request[:len(prefix)] == prefix and all(isinstance(a, str) and a and "\0" not in a for a in request),
                    "example argv differs from verb")
            require(re.fullmatch("[a-zA-Z0-9_-]+", example["fixture"]), "invalid fixture family")
            require(re.fullmatch("[0-9a-f]{64}", example["golden"]), "invalid golden digest")
            identity = (verb["name"], example["fixture"], tuple(request))
            require(identity not in seen, "duplicate fixture request")
            seen.add(identity)
            entries.append(dict(verb=verb["name"], event=verb["event"], capability=key, present=subjects[key], **example))
    return entries


def verify_examples(expected, observed, missing, reported):
    require(sorted(missing) == sorted(reported) and missing, "incomplete missing-capability list")
    require(len(expected) == len(observed), "dropped or duplicate example")
    for entry, result in zip(expected, observed):
        require(result["entry"] == entry, "example identity changed")
        if entry["present"]:
            require(result["status"] == "passed" and result["exit"] == 0 and result["digest"] == entry["golden"],
                    "fixture example failed or digest mismatch")
        else:
            require(result["status"] == "missing" and result["exit"] is None and result["digest"] is None,
                    "missing example counted as passed")
    require(any(e["present"] for e in expected), "no present-capability fixture example enrolled")


def run_examples(binary, verbs, subjects, result):
    missing = sorted(k for k, present in subjects.items() if not present)
    skip = os.getenv("E2E_PLANT") == "skip-missing-examples"
    result.update(present=sorted(k for k, present in subjects.items() if present),
                  missing=[] if skip else missing, unlinked=sorted(v["name"] for v in verbs if "capability" not in v),
                  examples=[])
    entries = enrollment(verbs, subjects)
    for entry in entries:
        if skip and not entry["present"]:
            continue
        row = dict(entry=entry, status="missing", exit=None, digest=None)
        result["examples"].append(row)
        if entry["present"]:
            fixture = ROOT / "fixtures" / entry["fixture"]
            require(fixture.is_dir() and not fixture.is_symlink(), f"missing fixture {entry['fixture']}")
            child = subprocess.run([binary, *entry["request"]], cwd=fixture, capture_output=True, timeout=60)
            row.update(status="failed", exit=child.returncode)
            raw = child.stdout
            require(len(raw) <= cab.MAX_ENVELOPE_BYTES and raw.endswith(b"\n") and len(raw.splitlines()) == 1,
                    "expected one fixture envelope")
            env = cab.decode_json(raw.decode("utf-8"))
            flags(env)
            require(env["event"] == entry["event"] and env["v"] == 1 and env["reality"] == "no-claim"
                    and env["mode"] in ("sim", "replay") and env["world"] and "refusal" not in env
                    and env["data"].get("served", True) is True, "fixture did not serve the registered world request")
            require(not cab.count_stderr_envelopes(child.stderr.splitlines()), "example envelope on stderr")
            digest, = cab.capture_digests(raw)
            require(re.fullmatch("blake3:[0-9a-f]{64}", digest), "invalid fixture digest")
            row["digest"] = digest.removeprefix("blake3:")
            if child.returncode == 0 and row["digest"] == entry["golden"]:
                row["status"] = "passed"
    verify_examples(entries, result["examples"], missing, result["missing"])


def check_actions(actions):
    for action in actions:
        # Gate attention routes to the harness. The other discovery actions
        # run on the Cab binary itself.
        prefix = "frr-harness " if action["verb"] == "exit-eval" else "frr "
        require(action["verb"] and action["schema"] and action["render"].startswith(prefix)
                and bytes.fromhex(action["args"]).decode() == action["render"], "untyped triage action")
    require(bool(actions), "no triage actions")


def discovery(envs, verbs, subjects):
    docs = envs["robot_docs"]["data"]

    def status(verb):
        if "capability" not in verb:
            return "unlinked"
        return "present" if subjects[verb["capability"]] else "missing"

    expected = sorted((v["name"], v.get("capability"), status(v)) for v in verbs)
    observed = sorted((v["verb"], v["capability"], v["capability_status"]) for v in docs["verbs"])
    require(expected == observed and not envs["robot_docs"]["budget"]["truncated"], "incomplete robot-docs verbs")
    rows = tomllib.loads((ROOT / "registries/refusals.toml").read_text())["refusal"]
    # robot-docs is read by actors, so it lists the actor-disclosed rows. Rows disclosed only
    # to callers or bug reports (RC-522, 523, 524, 533, 543 at c5ee34d) stay out of it.
    outward = sorted((f"RC-{r['code']}", r["exit"]) for r in rows if "exit" in r and "actor" in r["disclosure"])
    require(sorted((r["code"], r["exit"]) for r in docs["refusals"]) == outward, "wrong outward refusals")
    # BD-0164 owns the as-yet absent DP-kind registry. Empty discovery must explain why.
    require(docs["dp_kinds"]["status"] == "missing" and docs["dp_kinds"]["owner"] == "BD-0164",
            "unexpected DP-kind inventory")
    schema = envs["dp_schema"]["data"]["schema"]
    require(schema == cab.decode_json((ROOT / "schemas/envelope/frr.dp.batch.v1.json").read_text()),
            "DP batch schema drift")
    props = schema["properties"]
    require(all(props["flags"]["properties"][f]["const"] is False for f in cab.FLAGS)
            and props["effect"]["properties"]["execution_authorized"]["const"] is False,
            "DP schema permits authority")

    triage = envs["triage"]
    caps = triage["data"]["capabilities"]
    for key in ("present", "missing"):
        want = sorted(k for k, present in subjects.items() if present == (key == "present"))
        require(sorted(docs["capabilities"][key]) == sorted(caps[key + "_keys"]) == want
                and caps[key] == len(want), f"incomplete {key} capabilities")
    check_actions(triage["next_actions"])
    decide = envs["verbs_decide"]["data"]
    names = sorted(v["name"] for v in verbs if v["cluster"] == "decide")
    require(sorted(v["verb"] for v in decide["verbs"]) == names and decide["count"] == len(names) <= 7,
            "wrong decide cluster")
    doctor = envs["doctor"]["data"]
    require(doctor["checks"] and all(c["status"] in ("pass", "fail", "missing-capability")
            for c in doctor["checks"]) and doctor["summary"]["asupersync_packages"] == 1, "invalid doctor result")
    digest = envs["doctor_plan"]["data"]["digest"]
    apply = envs["doctor_apply_other"]
    require(re.fullmatch("[0-9a-f]{64}", digest) and apply["data"]["requested"] == "0" * 64 != digest
            and apply["data"]["plan_digest"] == digest and apply["data"]["executed"] == []
            and apply["refusal"]["retry"]["kind"] == "after_refresh", "unsafe or inconsistent doctor apply")
    require(type(envs["mutating_refused"]["refusal"]["retry"]["ms"]) is int, "missing retry interval")
    return digest


def audit_envelopes(run, verbs, subjects, result):
    spec = cab.decode_json((run / "plan.json").read_text())
    state = cab.decode_json((run / "runner_state.json").read_text())
    records = [cab.decode_json(line) for line in (run / "log.jsonl").read_bytes().splitlines()]
    require(spec["script"] == "m0_fresh_agent" and spec["bead"] == "BD-0056"
            and [s["step"] for s in spec["steps"]] == [*COMMANDS, "examples", "envelopes"]
            and all(s["required"] is True for s in spec["steps"]), "invalid fresh-agent plan")
    require(binary_hash(spec["frr_binary"]) == spec["breakdown"]["frr_sha256"]
            and binary_hash(os.environ["FRR_HARNESS_BIN"]) == spec["breakdown"]["harness_sha256"],
            "binary changed during run")
    require([r["step"] for r in records] == list(COMMANDS), "incomplete Cab roster")
    events = {"robot_docs": "frr.robot.docs/1", "triage": "frr.triage/1", "dp_schema": "frr.robot.schema/1"}
    envs, diagnostics, data = {}, {}, bytearray()
    remaining = spec["budget"]["byte_budget"]
    for row in records:
        name = row["step"]
        code, refusal, _ = COMMANDS[name]
        require(row["tag"] == "cab_step" and row["verdict"] == "pass" and row["run_id"] == spec["run_id"]
                and row["script"] == spec["script"] and row["exit_code"] == code and row["refusal_code"] == refusal,
                f"{name} wrong outcome")
        folder = run / "steps" / name
        require(not folder.is_symlink() and all(not (folder / f).is_symlink() for f in cab.CAPTURE_FILES),
                f"{name} linked capture")
        with (folder / "envelope.json").open("rb") as stream:
            env, raw = cab.read_envelope(stream)
        flags(env)
        require(row["flags"] == env["flags"], f"{name} wrong logged flags")
        if name in events:
            require(env["event"] == events[name] and "refusal" not in env, f"wrong event for {name}")
        else:
            require(cab.command_matches(name, env, row), f"wrong command for {name}")
        envs[name] = env
        data.extend(raw)
        with (folder / "stderr.diag").open("rb") as stream:
            diag = cab.read_diagnostic(stream, remaining)
        remaining -= len(diag)
        require(remaining >= 0 and not cab.count_stderr_envelopes(diag.splitlines()), f"{name} invalid stderr")
        diagnostics[name] = "sha256:" + hashlib.sha256(diag).hexdigest()
    require(state["truncated"] is False and diagnostics == state["cab_stderr_sha256"]
            and spec["budget"]["byte_budget"] - remaining == state["sampled_bytes_admitted"],
            "incomplete diagnostics")
    digests = cab.capture_digests(data)
    checked, errors = cab.verify_digests(list(envs), {r["step"]: r for r in records}, digests)
    require(not errors and checked == len(COMMANDS), f"incomplete envelope audit {errors}")
    result.update(checked=checked, digests=dict(zip(envs, digests)), doctor_digest=discovery(envs, verbs, subjects))
    require(not (run / "work/state/frr").exists(), "refused apply wrote state")


def audit(run, binary):
    verbs, subjects = inventory()
    # Save both observations before step 11 can stop the runner. Only the
    # runner may count the final artifact step as executed.
    envelopes = dict(ok=False, error=None)
    examples = dict(ok=False, error=None)
    for name, operation, arg, result in [("envelopes", audit_envelopes, run, envelopes),
                                         ("examples", run_examples, binary, examples)]:
        try:
            operation(arg, verbs, subjects, result)
            result["ok"] = True
        except (OSError, ValueError, KeyError, TypeError, AttributeError, RecursionError, subprocess.SubprocessError) as error:
            result["error"] = str(error)
            print(f"{name}: {error}", file=sys.stderr)
        if name == "examples":
            result.update(doctor_digest=envelopes.get("doctor_digest"), envelope_error=envelopes["error"])
        with (run / (name + ".json")).open("x", encoding="utf-8") as output:
            print(json.dumps(result, sort_keys=True), file=output)
    return 0 if examples["ok"] else 2


if __name__ == "__main__":
    action, executable = sys.argv[1:]
    directory = Path(os.environ["E2E_RUN_DIR"])
    if action == "plan":
        print(json.dumps(plan(directory, executable), sort_keys=True))
    elif action == "audit":
        sys.exit(audit(directory, executable))
    else:
        sys.exit(3)
