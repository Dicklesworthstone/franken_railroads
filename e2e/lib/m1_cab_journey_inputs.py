"""BDX-0130 independent reader for disconnected Cab journey inputs.

The Rust producer receives only argv and step names. Neither its result nor
the command's exit status is used to build the roster or the expected wire data.
"""

import hashlib
import json
import os
import platform
import re
import shlex
import subprocess
import sys
from pathlib import Path

LIB = Path(__file__).resolve().parent
ROOT = LIB.parents[1]
sys.path.insert(0, str(LIB))
import cab_cli as cab

FIXTURE = ROOT / "crates/frr-cli/tests/fixtures/m1_journey_inputs.json"
PIN = "e556c17a36a3e3724f0df817ca9f258ff260dd7e9747f480b53ac5c084b1998f"
REGISTRY = ROOT / "registries/verbs.toml"
GROUPS = {
    "mini": [3, 4, 5, 10, 11, 12],
    "full": [1, 2, 11, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23],
    "onboard": [4, 5, 6, 7, 8, 9, 10, 14, 15, 17],
    "bad": list(range(1, 7)),
    "protected": [1, 2],
}
IDS = [f"{group}_{i:02}" for group, steps in GROUPS.items() for i in steps]
CONFLICTS = {
    "mini_04", "mini_05", "mini_10", "mini_12", "full_02", "full_11", "full_13",
    "full_15", "full_17", "full_18", "full_19", "full_20", "full_22", "full_23",
    "onboard_05", "onboard_06", "onboard_07", "onboard_08", "onboard_09", "onboard_10", "onboard_17",
}
PRODUCERS = ("FRR_BIN", "FRR_HARNESS_BIN", "FRR_JOURNEY_BIN")
TYPED = "checked == 30 && mismatches == 0"
EVIDENCE = "calls == 38 && violations == 0"
PLANT = "wrong_until_arm"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def compact(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    with Path(path).open("rb") as f:
        h = hashlib.sha256()
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
        return h.hexdigest()


def argv_digest(tokens):
    """SHA-256 of each argument's u64 BE byte length then its UTF-8, excluding executable."""
    h = hashlib.sha256()
    for token in tokens:
        raw = token.encode()
        h.update(len(raw).to_bytes(8, "big"))
        h.update(raw)
    return h.hexdigest()


def write(path, data):
    with path.open("x", encoding="utf-8") as f:
        print(compact(data), file=f)


def read(path):
    return cab.decode_json(path.read_text(encoding="utf-8"))


def cases():
    payload = FIXTURE.read_bytes()
    require(sha(payload) == PIN, f"changed vectors at {FIXTURE}")
    rows = cab.decode_json(payload.decode())["cases"]
    require([c["id"] for c in rows] == IDS and len(IDS) == 38, "journey roster")
    require(len(CONFLICTS) == 21 and CONFLICTS < set(IDS[:30]), "historical shape controls")
    require(len({c["req"] for c in rows}) == len(rows), "duplicated request")
    for group, counts in zip(GROUPS, [(5, 1), (10, 4), (6, 4), (0, 0), (0, 0)]):
        group_rows = [c for c in rows if c["id"].startswith(group + "_")]
        require(tuple(sum(c["exit"] == rc for c in group_rows) for rc in [4, 0]) == counts, group)
    return rows


def steps(rows):
    def artifact(name, predicate):
        return dict(step=name, kind="artifact_step", required=True, stateful=False,
                    object=name + ".json", predicate=predicate)

    result = [artifact("typed_inputs", TYPED)]
    for c in rows:
        predicate = f'event == "{c["event"]}" && req == "{c["req"]}" && effect.execution_authorized == false'
        if c["exit"] == 0:
            predicate += " && data.served == false && data.result == null"
        if c["exit"] != 2:
            predicate += f' && data.verb == "{c["verb"]}"'
        entry = dict(step=c["id"], kind="cab_step", required=True, stateful=False,
                     expected_exit=c["exit"], predicate=predicate)
        if c["refusal"]:
            entry["expected_refusal"] = c["refusal"]
        result.append(entry)
    return result + [artifact("evidence", EVIDENCE)]


def breakdown(rows):
    sources = [ROOT / "Cargo.lock", ROOT / "Cargo.toml", ROOT / "crates/frr-harness/data/criteria.toml",
               LIB / "runner.sh", LIB / "cab_cli.py", Path(__file__).resolve(),
               LIB.parent / "m1_cab_journey_inputs.sh", ROOT / "crates/frr-cli/examples/journey_inputs.rs"]
    for crate in ("frr-cli", "frr-verbs"):
        base = ROOT / "crates" / crate
        sources.append(base / "Cargo.toml")
        sources.extend((base / "src").rglob("*.rs"))
    for name in {row["verb"] for row in rows[:30]}:
        sources.extend(ROOT / f"schemas/verbs/frr.{name}.input.v{n}.json" for n in (1, 2))
    inputs = {str(p.relative_to(ROOT)): file_sha(p) for p in sources}
    binaries = {key: dict(path=os.environ[key], sha256=file_sha(os.environ[key])) for key in PRODUCERS}
    return dict(host=platform.system() + " " + platform.machine(), fixture_sha256=PIN,
                registry_sha256=file_sha(REGISTRY), binaries=binaries,
                source_sha256=sha(compact(inputs).encode()), sources=inputs,
                argv_sha256={c["id"]: argv_digest(c["argv"]) for c in rows})


def plan():
    rows = cases()
    for name in PRODUCERS:
        path = Path(os.environ[name])
        require(path.is_absolute() and path.is_file() and os.access(path, os.X_OK), f"missing executable {path}")
    print(compact(dict(bead="BDX-0130", frr_binary=os.environ["FRR_BIN"],
                       breakdown=breakdown(rows), steps=steps(rows))))


def argv():
    with (Path(os.environ["E2E_RUN_DIR"]) / "argv.nul").open("xb") as stream:
        for row in cases():
            for token in [row["id"], str(len(row["argv"])), *row["argv"]]:
                require("\0" not in token, "NUL in argument")
                stream.write(token.encode() + b"\0")


def conforms(schema, v):
    """Check the precise subset used by these checked-in 2020-12 input schemas."""
    if type(schema) is bool:
        return schema
    known = {"$schema", "$id", "title", "type", "properties", "additionalProperties", "required",
             "oneOf", "not", "enum", "const", "pattern", "items", "minItems", "maxItems",
             "minimum", "maximum", "default", "x-frr-cursor"}
    require(not set(schema) - known, f"unrecognized schema terms {set(schema) - known}")
    kinds = {"object": dict, "array": list, "integer": int, "string": str}
    if "type" in schema and type(v) is not kinds[schema["type"]]:
        return False
    if "const" in schema and compact(v) != compact(schema["const"]):
        return False
    if "enum" in schema and not any(compact(v) == compact(option) for option in schema["enum"]):
        return False
    if "oneOf" in schema and sum(conforms(arm, v) for arm in schema["oneOf"]) != 1:
        return False
    if "not" in schema and conforms(schema["not"], v):
        return False
    if type(v) is dict:
        props = schema.get("properties", {})
        return (set(schema.get("required", ())) <= v.keys()
                and all(conforms(props.get(k, schema.get("additionalProperties", True)), x)
                        for k, x in v.items()))
    if type(v) is str and "pattern" in schema:
        return re.search(schema["pattern"], v) is not None
    if type(v) is list:
        return (schema.get("minItems", 0) <= len(v) <= schema.get("maxItems", len(v))
                and all(conforms(schema.get("items", True), item) for item in v))
    if type(v) is int:
        return schema.get("minimum", v) <= v <= schema.get("maximum", v)
    return True


def pin_producer(run, info):
    """Hold the planned example stable across concurrent batch rebuilds."""
    selected = Path(os.environ["FRR_JOURNEY_BIN"])
    require(selected.is_absolute() and selected.is_file() and os.access(selected, os.X_OK),
            "expected an absolute executable FRR_JOURNEY_BIN")
    binary = selected.resolve(strict=True)
    require(binary.name == "journey_inputs" and not binary.stat().st_mode & 0o002,
            "expected the journey_inputs example without world-write permission")
    require(run.samefile(Path.cwd()), "wrong runner directory")
    with binary.open("rb") as src, Path("journey_inputs").open("xb") as dst:
        for block in iter(lambda: src.read(1024 * 1024), b""):
            dst.write(block)
    require(file_sha("journey_inputs") == info["breakdown"]["binaries"]["FRR_JOURNEY_BIN"]["sha256"],
            "producer changed during setup")
    Path("journey_inputs").chmod(0o500)


def invoke(request):
    plan = read(Path("plan.json"))
    pinned = Path("journey_inputs")
    require(pinned.is_file() and not pinned.is_symlink()
            and file_sha(pinned) == plan["breakdown"]["binaries"]["FRR_JOURNEY_BIN"]["sha256"],
            "pinned Cab producer changed")
    result = subprocess.run(["./journey_inputs"], input=compact(request).encode(), timeout=60,
                            stdout=subprocess.PIPE, check=True)
    return cab.decode_json(result.stdout.decode())


def blake3(strings):
    hashes = invoke({"hash": strings})
    require(len(hashes) == len(strings) and all(re.fullmatch("[0-9a-f]{64}", h) for h in hashes),
            "invalid BLAKE3 result roster")
    return hashes


def difference(step, expected, actual, path):
    if type(expected) is dict and type(actual) is dict:
        for k in sorted(expected.keys() | actual.keys()):
            if k not in expected or k not in actual:
                return dict(step=step, field=f"{path}.{k}", expected=expected.get(k), actual=actual.get(k),
                            absent="expected" if k not in expected else "actual")
            diff = difference(step, expected[k], actual[k], f"{path}.{k}")
            if diff:
                return diff
        return None
    if type(expected) is list and type(actual) is list and len(expected) == len(actual):
        for i, (a, b) in enumerate(zip(expected, actual)):
            diff = difference(step, a, b, f"{path}[{i}]")
            if diff:
                return diff
        return None
    if type(expected) is not type(actual) or expected != actual:
        return dict(step=step, field=path, expected=expected, actual=actual)
    return None


def render_tokens(render, key):
    tokens = shlex.split(render)
    require(tokens and tokens[0] == "frr", "not an frr command")
    if key is not None:
        require(tokens[-2:] == ["--key", "<fresh>"], "missing key substitution")
        tokens[-1] = key
    return tokens[1:]


def compare_inputs(rows, captured, plant):
    """Check each step exactly once. Preserve the raw producer result outside this comparison."""
    require([r["id"] for r in captured] == IDS[:30], "producer roster or order")
    result = []
    for case, row in zip(rows, captured):
        actual = dict(row["observed"])
        name = case["id"]
        if plant == PLANT and name == "mini_04":
            require(actual["input"]["until"] == "next-decision", "wrong pre-plant arm")
            actual["input"] = dict(actual["input"], until="horizon")
        mismatch = difference(name, case["argv"], row["argv"], "argv")
        expected = {k: case[k] for k in ("input", "verb", "event", "req", "exit", "refusal", "projection")}
        expected.update(complete=True, schema="frr." + case["verb"] + ".input/2", roundtrip=case["input"])
        for k, value in expected.items():
            mismatch = mismatch or difference(name, value, actual.get(k), k)
        result.append(dict(id=name, argv_sha256=argv_digest(row["argv"]), input=actual.get("input"),
                           original_shape="conflict" if name in CONFLICTS else "control", mismatch=mismatch))
    return result


def discovery(proof, rows, observed):
    """Reparse every rendered intent and the two help examples per verb in a fresh process."""
    commands, expected = [], []
    entries = proof["entries"]
    require(set(entries) == {c["verb"] for c in rows}, "discovery roster")
    for name, entry in entries.items():
        doc, help_data = entry["doc"], entry["help"]
        schema = read(ROOT / f"schemas/verbs/frr.{name}.input.v2.json")
        require(schema["additionalProperties"] is False and compact(schema) == compact(entry["schema"]),
                f"{name} generated schema drift")
        require(schema["$id"] == doc["input"] == help_data["input_schema"], f"{name} schema identity")
        require(all(doc["grammar"][k] == help_data[k] for k in ("forms", "flags", "bindings")),
                f"{name} grammar documentation")
        require(len(doc["grammar"]["examples"]) == len(help_data["examples"]) == 2, f"{name} examples")
        for i, sample in enumerate(help_data["examples"]):
            example = doc["grammar"]["examples"][i]
            tokens = render_tokens(sample["argv"], None)
            require(tokens == example["tokens"] == sample["tokens"] and conforms(schema, sample["input"])
                    and compact(example["input"]) == compact(sample["input"]), f"{name} example {i}")
            commands.append(dict(id=f"{name}_{i}", argv=tokens))
            expected.append((name, sample["input"]))
    for c, r, item in zip(rows, proof["rows"], observed):
        name, values = c["verb"], c["input"]
        schema = entries[name]["schema"]
        require(conforms(schema, values) and not conforms(schema, dict(values, unauthorized=True)),
                f"{name} wire schema")
        if item["mismatch"]:
            continue
        require(conforms(schema, item["input"]), f"{name} producer schema")
        hint = r["observed"]["fresh"]
        args = hint["args"].copy()
        key = values["key"] if c["exit"] == 4 else None
        if key is not None:
            require("key" not in args, f"{name} reused key")
            args["key"] = key
        require(hint["verb"] == name and hint["schema"] == schema["$id"]
                and hint["missing"] == (["key"] if key else [])
                and compact(args) == compact(values), f"{name} structured intent")
        commands.append(dict(id=c["id"], argv=render_tokens(hint["render"], key)))
        expected.append((name, values))
    replay = invoke({"commands": commands})["rows"]
    require([c["id"] for c in replay] == [c["id"] for c in commands], "round trip roster")
    for (name, values), r in zip(expected, replay):
        got = r["observed"]
        require(got["verb"] == name and got["complete"] is True
                and compact(values) == compact(got["input"]), f"{r['id']} render round trip")
    return replay


def load_plan(run, rows):
    info = read(run / "plan.json")
    require(info["bead"] == "BDX-0130" and info["script"] == "m1_cab_journey_inputs"
            and info["run_id"] == os.environ["E2E_RUN_ID"]
            and info.get("plant", "") == os.environ.get("E2E_PLANT", ""), "Cab run identity")
    require(info["steps"] == steps(rows) and info["breakdown"] == breakdown(rows), "input or plan drift")
    return info


def typed_inputs():
    run = Path(os.environ["E2E_RUN_DIR"])
    rows = cases()
    info = load_plan(run, rows)
    pin_producer(run, info)
    commands = [dict(id=c["id"], argv=c["argv"]) for c in rows[:30]]
    proof = invoke({"commands": commands})
    write(run / "parser_observations.json", proof)
    require(proof["registry_blake3"] == blake3([REGISTRY.read_text()])[0], "stale embedded registry")
    observed = compare_inputs(rows[:30], proof["rows"], info.get("plant"))
    errors = [c["mismatch"] for c in observed if c["mismatch"]]
    replay = discovery(proof, rows[:30], observed)
    write(run / "reparsed.json", replay)
    write(run / "typed_inputs.json", dict(checked=len(observed), mismatches=len(errors),
          first_difference=errors[0] if errors else None, rows=observed,
          expected=str(FIXTURE.relative_to(ROOT)), actual="parser_observations.json",
          replayed=len(replay), conflicts=len(CONFLICTS), controls=30 - len(CONFLICTS)))
    if errors:
        print(compact(errors[0]), file=sys.stderr)


def capture(run, row, record, state, argv_hash):
    name = row["id"]
    step = run / "steps" / name
    require(not step.is_symlink() and {f.name for f in step.iterdir()} == set(cab.CAPTURE_FILES)
            and all(f.is_file() and not f.is_symlink() for f in step.iterdir()), f"{name} file set")
    with (step / "envelope.json").open("rb") as stream:
        env, raw = cab.read_envelope(stream)
    require(env["event"] == row["event"] and env["req"] == row["req"], f"{name} request or event")
    require(env["mode"] == ("shadow" if row["exit"] == 7 else "sim"), f"{name} mode")
    require(set(env["flags"]) == set(cab.FLAGS) and env["effect"]["execution_authorized"] is False
            and all(env["flags"][k] is False and record["flags"][k] is False for k in cab.FLAGS),
            f"{name} flags or execution")
    require(record["verb"] == row["argv"][0] and record["reality"] == "no-claim"
            and record["argv_digest"] == "blake3:" + argv_hash, f"{name} logged command")
    require(record["exit_code"] == row["exit"] and record["refusal_code"] == row["refusal"]
            and env.get("refusal_code", row["refusal"]) == row["refusal"], f"{name} observed outcome")
    if row["refusal"] is None:
        require("refusal" not in env, f"{name} spurious refusal")
    else:
        require(env["refusal"]["code"] == row["refusal"] and env["refusal"]["exit"] == row["exit"],
                f"{name} refusal")
    if row["exit"] == 2:
        require(env["data"]["error"] in ("bad_input", "bad_flag"), f"{name} wrong usage error")
    else:
        require(env["data"]["verb"] == row["verb"], f"{name} verb")
    if row["exit"] == 0:
        require(env["data"]["served"] is False and env["data"]["result"] is None, f"{name} false service")
    diag = (step / "stderr.diag").read_bytes()
    require(state["cab_stderr_sha256"][name] == "sha256:" + sha(diag), f"{name} diagnostics digest")
    require(diag and cab.count_stderr_envelopes(diag.decode().split("\n")) == 0, f"{name} diagnostics")
    return raw, env, sha(diag)


def log_records(run):
    return [cab.decode_json(line) for line in (run / "log.jsonl").read_bytes().splitlines()]


def check_artifact(record, name):
    require(record["tag"] == "artifact_step" and record["step"] == name
            and all(record[k] is None for k in ("verb", "argv_digest", "input_digest", "output_digest",
                                               "exit_code", "refusal_code", "flags", "claim_type", "reality")),
            f"{name} Cab fields")


def evidence():
    run = Path(os.environ["E2E_RUN_DIR"])
    rows = cases()
    info = load_plan(run, rows)
    recorded = log_records(run)
    state = read(run / "runner_state.json")
    require([r["step"] for r in recorded] == ["typed_inputs", *IDS]
            and all(r["verdict"] == "pass" and r["run_id"] == info["run_id"]
                    and r["script"] == info["script"] for r in recorded), "pre-summary record roster")
    check_artifact(recorded[0], "typed_inputs")
    require(all(r["tag"] == "cab_step" for r in recorded[1:]), "Cab step kinds")
    require(set(state["cab_stderr_sha256"]) == set(IDS), "diagnostic inventory")
    typed = read(run / "typed_inputs.json")
    proof = read(run / "parser_observations.json")
    require(typed["checked"] == 30 and typed["mismatches"] == 0 and typed["replayed"] == 52
            and typed["rows"] == compare_inputs(rows[:30], proof["rows"], None), "typed inventory")
    errors, calls, payloads, indexes, contents = [], [], [], [], []
    argv_hashes = blake3([compact([info["frr_binary"], *c["argv"]]) for c in rows])
    input_hashes = blake3([compact(dict(step=c["id"], verb=c["argv"][0], argv_digest="blake3:" + h))
                           for c, h in zip(rows, argv_hashes)])
    for i, (row, record, argv_hash) in enumerate(zip(rows, recorded[1:], argv_hashes)):
        name = row["id"]
        try:
            digest = argv_digest(row["argv"])
            require(info["breakdown"]["argv_sha256"][name] == digest, f"{name} argv")
            require(record["input_digest"] == "blake3:" + input_hashes[i], f"{name} input digest")
            if i < 30:
                handoff = typed["rows"][i]
                require(handoff["id"] == name and handoff["argv_sha256"] == digest
                        and compact(handoff["input"]) == compact(row["input"]), f"{name} dispatch mismatch")
            raw, env, stderr = capture(run, row, record, state, argv_hash)
            payloads.append(raw)
            indexes.append(i)
            contents.append(compact(env["data"]))
            calls.append(dict(step=name, argv_sha256=digest, stdout_sha256=sha(raw),
                              stderr_sha256=stderr, exit=record["exit_code"], refusal=record["refusal_code"]))
        except (KeyError, OSError, TypeError, ValueError) as error:
            errors.append(f"{name} {error}")
    for j in range(0, len(payloads), 14):
        batch = payloads[j:j + 14]
        digests = cab.capture_digests(b"".join(batch))
        require(len(digests) == len(batch), "incomplete envelope digest batch")
        for i, digest in zip(indexes[j:j + 14], digests):
            if digest != recorded[i + 1]["output_digest"]:
                errors.append(f"{IDS[i]} stdout digest")
    for i, payload, digest in zip(indexes, payloads, blake3(contents)):
        if digest != cab.decode_json(payload)["data_digest"]:
            errors.append(f"{IDS[i]} data digest")
    observed = [sum(c["exit"] == x for c in calls) for x in (4, 0, 2, 7)]
    if observed != [21, 9, 6, 2]:
        errors.append(f"wrong exit counts {observed}")
    work = run / "work"
    if {d.name for d in work.iterdir()} != {"home", "state", "config", "runtime", "data", "cache"} or any(
            not d.is_dir() or d.is_symlink() or any(d.iterdir()) for d in work.iterdir()):
        errors.append("client or journal mutation")
    write(run / "evidence.json", dict(calls=len(calls), violations=len(errors), errors=errors,
          observed=observed, commands=calls, first_difference=errors[0] if errors else None))


def verify(directory, status, plant):
    """Only a valid runner decision over this exact roster can earn a pass."""
    run = Path(directory)
    info = read(run / "plan.json")
    result = read(run / "validate_log.json")
    logged = log_records(run)
    require(result["exit_code"] == int(status) and result["verdict"]["verdict"] == "Valid"
            and compact(result["records"]) == compact(logged), "validator or runner log mismatch")
    require(len(logged) == 41 and logged[-1]["tag"] == "summary"
            and [r["step"] for r in logged[:-1]] == ["typed_inputs", *IDS, "evidence"],
            "runner coverage")
    check_artifact(logged[0], "typed_inputs")
    check_artifact(logged[-2], "evidence")
    summary = logged[-1]
    counts = tuple(summary[k] for k in ("passed", "failed", "skipped", "unexecuted"))
    require(info["steps"] == steps(cases()) and info.get("plant", "") == plant
            and summary["bead"] == "BDX-0130" and summary["denominator"] == sum(counts) == 40
            and not summary["faults"], "plan or coverage mismatch")
    require(result["verdict"]["met"] is (status == "0"), "unexpected verdict")
    if plant == PLANT:
        typed = read(run / "typed_inputs.json")
        pack = run / "crash_pack"
        require(status == "2" and counts == (0, 1, 0, 39) and summary["first_failing"] == "typed_inputs"
                and summary["plant"] == PLANT and typed["checked"] == 30 and typed["mismatches"] == 1
                and typed["first_difference"] == dict(step="mini_04", field="input.until",
                                                       expected="next-decision", actual="horizon")
                and read(pack / "bundle.json")["failing_step"] == "typed_inputs"
                and read(pack / "failing_record.json") == logged[0] and read(pack / "plan.json") == info,
                "plant failed to detect exactly mini_04 input.until with crash evidence")
    elif status == "0":
        require(not plant and counts == (40, 0, 0, 0) and summary["first_failing"] is None
                and all(r["verdict"] == "pass" for r in logged[:-1]), "partial success")
    print(compact(summary))


if __name__ == "__main__":
    command, *arguments = sys.argv[1:]
    {"plan": plan, "argv": argv, "typed_inputs": typed_inputs, "evidence": evidence,
     "verify": verify}[command](*arguments)
