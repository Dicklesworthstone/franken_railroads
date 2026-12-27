"""BDX-0045. Replay two real Cab renderings against disposable M0 evidence."""

from collections import Counter
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cab_cli as cab
import cab_exit as gates

REPO = HERE.parents[1]
REGISTRY = REPO / "registries/verbs.toml"
JOURNEY = REPO / "crates/frr-cli/tests/fixtures/m1_journey_inputs.json"
FIXTURE = REPO / "fixtures/exit_eval/m0_fixture"
# Reviewed no-daemon baseline at 3cb3260. A served transition needs its own
# capability witness. A change in the registry alone cannot authorize one.
BASELINE = {
    "unserved": """
        world.list world.show desk.list desk.subscribe desk.pending desk.show desk.watch
        decide.preview decide.explain observe.query observe.reports observe.kpi observe.books
        run.status eval.scorecard eval.detect eval.audit-task eval.compare eval.ledger
        eval.preanalyze org.budget org.trace op.status claim.get effect.status effect.list
        card.build card.voi card.retro econ.cost econ.quote econ.reconcile econ.prospect
        econ.window ledger.project kpi.price-list regime.show regime.audit regime.resolve
        net.project net.replay net.coverage net.rights net.rail-profile net.query net.census
        src.compare src.query infer.query infer.export decide.atlas ns11.replay ns11.render
        ns11.inspect label.read""".split(),
    "refused": """
        world.new world.snapshot world.restore world.close decide.propose decide.commit
        decide.defer run.step run.until run.batch run.cancel eval.qualify org.memo effect.prepare
        demand.fit ledger.certify regime.branch src.register src.poll src.interpret src.admit
        src.candidate infer.run infer.fit recipe.run study.run study.select ns11.build
        ns11.substitute label.naip tfe.propose session.renew""".split(),
    "release": """
        release.approve release.reject release.list authority.mint delegation.grant
        delegation.revoke delegation.kill""".split(),
}
OPS = {"net.rights": ["query", "parity"],
       "src.candidate": ["register", "acquire", "interpret", "compare", "admit"],
       "decide.atlas": ["inspect"]}
SCHEMAS = {v: REPO / f"schemas/verbs/frr.{v}.input.v1.json" for v in OPS}
CASES = ("missing", "empty", "all_met", "required_unmet", "optional_unmet",
         "empty_uses", "string_met", "truncated", "duplicate", "foreign", "ledger_advanced")
CURRENT = ("all_met", "required_unmet", "optional_unmet")
PLANTS = {
    "bad_gate_in_good_envelope": "empty_doctor", "wrong_refusal_caught": "row_release_approve",
    "serve_invalid": "missing_invalid", "renderings_match": "missing_bare",
    "extra_record": "missing_doctor", "no_hidden_effect": "missing_invalid",
    "ledger_write": "missing_invalid", "roster_complete": "audit_roster",
}
CANARY = "synthetic-45-do-not-echo"
DIAGNOSTIC = "frr: no frrd at M0; running read-only (mutating verbs are refused with RC-612)"
OUTCOMES = {"unserved": (0, None), "refused": (4, "RC-612"), "release": (7, "RC-312"),
            "usage": (2, None), "doctor": (4, "RC-618")}
ARTIFACT = "ok == true"


class Mismatch(ValueError):
    """Bounded field names, never untrusted output or credential values."""


def check(condition, field):
    if not condition:
        raise Mismatch(field)


def compact(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def sha(obj):
    return gates.digest(compact(obj).encode())


def read(path):
    return cab.decode_json(Path(path).read_text(encoding="utf-8"))


def write(path, raw):
    with Path(path).open("xb") as stream:
        stream.write(raw)


def expected_roster():
    # §26.10 / BD-0087.3 corrects the seed class of exactly one row.
    # A bare probe still has no register to read and must return served=false.
    return Counter((v, "unserved" if v == "regime.branch" else kind)
                   for kind, names in BASELINE.items() for v in names)


def roster_complete(rows):
    check(Counter(rows) == expected_roster(), "registry row identities and classes")


def classify(v):
    if v.get("frr_handler", True) is False:
        check(v.get("refusals") == [{"code": 312, "exit": 7}], "release path registration")
        return "release"
    return "unserved" if v["kind"] == "read" else "refused"


def call(name, argv, kind, event, **expect):
    code, refusal = OUTCOMES.get(kind, (0, None))
    predicate = f'event == "{event}" && effect.execution_authorized == false'
    if kind == "unserved":
        predicate += " && data.served == false && data.result == null"
    if kind == "usage":
        predicate += f' && data.error == "{expect["error"]}"'
    return dict(step=name, argv=argv, kind=kind, event=event, exit=code, refusal=refusal,
                predicate=predicate, **expect)


def usage(name, args, error="bad_input", **kw):
    return call(name, args, "usage", "frr.usage/1", error=error, **kw)


def valid(name, v, args, op=None):
    return call(name, args, classify(v), v["event"], verb=v["name"], op=op,
                capability=v.get("capability"), mode=v["modes"][0])


def arguments(v, op=None):
    # Supply required keys, even where a partial M0 probe is also accepted.
    args = v["name"].split(".")
    if op:
        args.append(op)
    if v["takes_key"]:
        args.extend(["--key", CANARY])
    return args


def enroll():
    reg = tomllib.loads(REGISTRY.read_text(encoding="utf-8"))
    roster_complete([(v["name"], classify(v)) for v in reg["verb"]])
    by_name = {v["name"]: v for v in reg["verb"]}
    check({v["name"]: [o["name"] for o in v["ops"]] for v in reg["verb"] if v.get("ops")} == OPS,
          "operation roster")
    groups = {}
    for i, case in enumerate(CASES):
        v = by_name[list(OPS)[i % len(OPS)]]
        groups[case] = [
            call(case + "_bare", [], "bare", "frr.triage/1"),
            call(case + "_doctor", ["doctor"], "doctor", "frr.doctor/1"),
            call(case + "_plan", ["doctor", "plan"], "plan", "frr.doctor.plan/1"),
            call(case + "_next", ["next"], "next", "frr.next/1"),
            usage(case + "_invalid", arguments(v, "unregistered")),
        ]

    ops = groups["operations"] = []
    for verb, source in SCHEMAS.items():
        v, schema = by_name[verb], read(source)
        names = schema["properties"]["op"]["enum"]
        check(schema["$id"] == v["input"] and names == OPS[verb] and "op" in schema["required"]
              and ("key" in schema["required"]) == v["takes_key"], "operation schema")
        words = verb.split(".")
        prefix = words[-1] + "_"
        op = names[0]
        ops.extend([
            call(prefix + "schema", ["robot", "schema", v["input"]], "schema",
                 "frr.robot.schema/1", verb=verb),
            call(prefix + "help", words + ["--help"], "help", "frr.help/1", verb=verb),
            usage(prefix + "unknown", arguments(v, "unregistered")),
            usage(prefix + "missing", arguments(v)),
            usage(prefix + "extra", arguments(v, op) + [op]),
            usage(prefix + "typo", arguments(v, op) + ["--typo", "1"]),
            usage(prefix + "op_flag", arguments(v) + ["--op", op]),
        ])
        for flag in v["flags"]:
            check(flag[2:] in schema["properties"], "schema flag")
            group = prefix + flag[2:]
            # A flag value that looks like an operation must be consumed once.
            ops.extend([
                valid(group + "_value", v, [words[0], flag, names[-1], *arguments(v, op)[1:]], op),
                usage(group + "_consumed", arguments(v) + [flag, op]),
                usage(group + "_absent", arguments(v, op) + [flag]),
                usage(group + "_repeat", arguments(v, op) + [flag, "x", flag, "y"], "bad_flag"),
            ])
        for other in names[1:]:
            ops.append(valid(prefix + other, v, arguments(v, other), other))
    for spelling in ("net.milepost", "src.promote", "src.candidates", "src.candidate.admit",
                     "decide.atlas.inspect"):
        target, = [row for row in reg["consolidated"] if row["spelling"] == spelling]
        # Dotted consolidated spellings are usage errors. Tokenized subcommands
        # such as "src candidate admit" are separately enrolled valid operations.
        args = [spelling] if "op" in target else spelling.split(".")
        ops.append(usage("hint_" + spelling.replace(".", "_"), args, "consolidated_spelling",
                         target=target))
    ops.extend([usage("empty_key", ["src", "candidate", "register", "--key", ""]),
                valid("release_reserved", by_name["release.approve"], ["release", "approve", "d:x"]),
                valid("no_daemon", by_name["decide.commit"],
                      ["decide", "commit", "dp:7c2:0041", "--expect-rev", "1", "--key", CANARY])])

    # Use complete BDX-0130 examples for /2. Empty discovery probes do not
    # exercise the required fields, even when they share an exit code.
    typed = {}
    for c in read(JOURNEY)["cases"]:
        if "input" in c and c["exit"] in (0, 4):
            typed.setdefault(c["verb"], [a for a in c["argv"] if a != "--robot"])
    rows = groups["roster"] = []
    for v in reg["verb"]:
        name = v["name"]
        op = OPS.get(name, [None])[0]
        args = typed[name] if v.get("forms") else arguments(v, op)
        check(args[:2] == name.split("."), "registry spelling")
        rows.append(valid("row_" + re.sub("[.-]", "_", name), v, args, op))
    return groups


def inventory():
    sources = [REGISTRY, JOURNEY, *SCHEMAS.values(), *[p for p in FIXTURE.rglob("*") if p.is_file()]]
    files = {p.relative_to(REPO).as_posix(): gates.digest(p.read_bytes()) for p in sources}
    frr, harness = map(lambda key: Path(os.environ[key]).resolve(strict=True), ("FRR_BIN", "FRR_HARNESS_BIN"))
    check(frr.with_name("frr-harness").samefile(harness), "doctor requires the selected sibling evaluator")
    return dict(files=files, binaries={"frr": gates.digest(frr.read_bytes()),
                                       "frr-harness": gates.digest(harness.read_bytes())})


def artifact(name):
    return dict(kind="artifact_step", step=name, required=True, object=name + ".json", predicate=ARTIFACT)


def plan(groups):
    steps, requests = [], {}
    for group, calls in groups.items():
        steps.append(artifact("prepare_" + group))
        for c in calls:
            step = c["step"]
            check(step not in requests, "duplicate Cab request")
            requests[step] = dict(group=group, argv_sha256=sha(c["argv"]), kind=c["kind"],
                                  verb=c.get("verb"), op=c.get("op"))
            steps.append(dict(kind="cab_step", step=step, required=True, predicate=c["predicate"],
                              expected_exit=c["exit"], expected_refusal=c["refusal"]))
        steps.append(artifact("audit_" + group))
    plant = os.environ.get("E2E_PLANT", "")
    check(not plant or plant in PLANTS, "unknown E2E_PLANT")
    inputs = inventory()
    breakdown = dict(inputs=inputs, requests=requests, input_sha256=sha([inputs, requests]),
                     case_count=len(requests), cases=Counter(c["kind"] for c in requests.values()),
                     registry=dict(Counter(kind for _, kind in expected_roster().elements())),
                     variants=list(CASES), plant=plant, plant_step=PLANTS.get(plant))
    return dict(bead="BDX-0045", steps=steps, frr_binary=os.environ["FRR_BIN"], breakdown=breakdown)


def dispatch(groups):
    # NUL framing preserves explicit empty values. Only fixed, public test
    # arguments go to the shell. Never interpret rendered output as a command.
    with Path("argv.nul").open("xb") as out:
        for group, calls in groups.items():
            for kind, name, args in [("prepare", group, [])] + [
                    ("cab", c["step"], c["argv"]) for c in calls] + [("audit", group, [])]:
                for token in [kind, name, str(len(args)), *args]:
                    check("\0" not in token, "invalid argument")
                    out.write(token.encode() + b"\0")


def snapshot():
    # Include even an empty directory (e.g. the first step of a journal
    # write). Refuse links. Snapshots contain relative names and hashes only.
    tree = {}
    for name in ("docs", "registries", "client"):
        root = Path(name)
        for p in (root, *root.rglob("*")):
            check(not p.is_symlink() and (p.is_dir() or p.is_file()), "unexpected filesystem object")
            tree[p.as_posix()] = "dir" if p.is_dir() else gates.digest(p.read_bytes())
    return tree


def no_hidden_effect(before, after):
    for key in sorted(before.keys() | after.keys()):
        if before.get(key) != after.get(key):
            raise Mismatch("side effect at " + key)


def advance(ledger):
    # Append a *valid* required use to the same hash chain. Leave the Met
    # report and its referenced decisions intact, one position behind.
    path = ledger / "uses/M0/GATE-FIX-B.md"
    src = ledger / "uses/M0-fixture/GATE-FIX-B.md"
    write(path, src.read_bytes().replace(b"M0-fixture", b"M0"))
    index = ledger / "_index.jsonl"
    last = index.read_bytes().splitlines()[-1]
    row = dict(filed_at="2026-12-03T18:01:00Z", path=path.relative_to(ledger).as_posix(),
               prev="sha256:" + gates.digest(last), sha256="sha256:" + gates.digest(path.read_bytes()),
               supersedes=None)
    with index.open("ab") as stream:
        stream.write((compact(row) + "\n").encode())


def process(argv, stem, robot):
    child = subprocess.run(argv, env=dict(os.environ, FRR_ROBOT=str(int(robot))),
                           capture_output=True, timeout=60)
    check(CANARY.encode() not in child.stdout + child.stderr, "exposed credential")
    write(str(stem) + ".stdout", child.stdout)
    write(str(stem) + ".stderr", child.stderr)
    return child


def prepare(group, root):
    if group == CASES[0]:
        Path("registries").mkdir()
        shutil.copyfile(REGISTRY, "registries/verbs.toml")
    repo = root / "repo"
    ledger = gates.prepare(repo, group)
    report = ledger / "reports/exit-eval-M0.json"
    result = dict(variant=group)
    if group in CASES and group != "missing":
        milestone = "M0-fixture" if group == "foreign" else "M0"
        args = [os.environ["FRR_HARNESS_BIN"], "exit-eval", milestone, "--ledger", str(ledger)]
        generated = process([*args, "--report", str(report)], root / "evaluate", True)
        check(generated.returncode == 0 and generated.stderr.startswith(b"[frr-harness] exit-eval"),
              "evaluator production")
        original = read(report)
        verdict = "Unmet" if group in ("required_unmet", "foreign") else "Met"
        check(original == cab.decode_json(generated.stdout) and original["milestone"] == milestone
              and original["verdict"] == verdict, "evaluator verdict")
        result.update(original=verdict, position=original["position"], original_sha256=gates.digest(report.read_bytes()))
        if group == "ledger_advanced":
            advance(ledger)
        elif group not in (*CURRENT, "foreign"):
            gates.corrupt(group, ledger, report, original)
        before = gates.snapshot(ledger)
        verified = process([args[0], "exit-eval", "M0", "--ledger", str(ledger), "--verify"],
                           root / "verify", True)
        check(gates.snapshot(ledger) == before, "verification mutated ledger")
        if group in CURRENT:
            check(verified.returncode == 0 and not verified.stderr and
                  bool(cab.decode_json(verified.stdout)["report_digest"]), "verification of current report")
        else:
            check(verified.returncode == 3 and not verified.stdout and
                  verified.stderr.startswith(b"exit-eval verification failed:"), "verification of invalid report")
            if group == "ledger_advanced":
                check(b"historical exit report" in verified.stderr, "ledger did not advance")
        result.update(verify_exit=verified.returncode, report_sha256=gates.digest(report.read_bytes()))
    # Runner children always start in the run directory. Expose exactly this
    # variant there, and retain the entire tree after both views are checked.
    check(not os.path.lexists("docs"), "occupied fixture path")
    (repo / "docs").rename("docs")
    tree = snapshot()
    write(root / "before.json", compact(tree).encode())
    return dict(result, before_sha256=sha(tree))


def gate_status(case):
    if case == "missing":
        return "missing-capability"
    return "pass" if case in ("all_met", "optional_unmet") else "fail"


def check_gate(case, kind, env):
    data, actions = env["data"], env["next_actions"]
    status, current = gate_status(case), case in CURRENT
    expected = [] if status == "pass" else [
        "frr-harness exit-eval M0" + (" --verify" if not current and case != "missing" else "")]
    evidence = case in ("required_unmet", "optional_unmet", "foreign")

    def explanation(item):
        check(item["missing"] == ["CheckKey: check-b"] and
              any("check-b" in s for s in item["would_meet"]), "unmet explanation")

    if kind == "doctor":
        rows = [r for r in data["checks"] if r["class"] == "gate"]
        check(len(rows) == (2 if case == "required_unmet" else 1), "doctor gate count")
        check(all(r["status"] == status and r["current"] is current for r in rows),
              "doctor gate status")
        if case != "foreign":
            check(rows[0]["id"] == "milestone.M0.exit_uses" and
                  len(rows[0]["optional_unmet"]) == int(case == "optional_unmet"), "doctor use summary")
        if evidence:
            explanation(rows[0]["optional_unmet"][0] if case == "optional_unmet" else rows[-1]["predicate"])
        check([a["render"] for a in actions if a["verb"] == "doctor-plan"] == ["frr doctor plan"],
              "doctor plan suggestion")
    elif kind == "plan":
        repair = dict(action="create_dir", path=str(Path(os.environ["XDG_STATE_HOME"]) / "frr"),
                      check="state_dir.present")
        check(data["plan"] == [repair] and re.fullmatch("[a-f0-9]{64}", data["digest"]), "repair scope")
        check([a["render"] for a in actions] == ["frr doctor apply " + data["digest"]], "repair digest")
        return
    elif kind == "bare":
        rows = [r for r in data["attention"] if r["source"] == "gates_near_threshold"]
        check(data["milestone"] == "M0" and len(rows) == 1, "bare attention")
        row = rows[0]
        check(row["current"] is current and row["exit_uses"] == status and
              row["status"] == ("present" if current else status), "bare gate status")
        check(len(row["items"]) == int(evidence), "bare use count")
        if evidence:
            explanation(row["items"][0])
            if current:
                check(row["items"][0]["optional"] is (case == "optional_unmet"), "optional use")
    else:
        check(data["intents"] == [{k: a[k] for k in ("verb", "render", "why")} for a in actions],
              "next intent rendering")
    check([a["render"] for a in actions if a["verb"] == "exit-eval"] == expected, "exit suggestion")


def compare_views(views):
    check(views["bare"]["next_actions"] == views["next"]["next_actions"], "triage and next disagree")
    proposed = [dict(r["repair"], check=r["id"]) for r in views["doctor"]["data"]["checks"]
                if r["status"] == "fail" and r["repair"] is not None]
    check(proposed == views["plan"]["data"]["plan"], "doctor and plan disagree")


def check_response(c, env, case):
    kind, data = c["kind"], env["data"]
    check(env["event"] == c["event"], "event")
    check(env["mode"] == c.get("mode", "sim"), "mode")
    check(set(env["flags"]) == set(cab.FLAGS) and all(x is False for x in env["flags"].values())
          and env["effect"]["execution_authorized"] is False, "execution authority")
    refusal = env.get("refusal", {})
    check(("refusal" in env) == bool(c["refusal"]) and refusal.get("code") == c["refusal"]
          and env.get("refusal_code", c["refusal"]) == c["refusal"]
          and (not refusal or refusal["exit"] == c["exit"]), "refusal code")
    for action in env["next_actions"]:
        check(action["schema"] and bytes.fromhex(action["args"]).decode() == action["render"],
              "typed next action")
    if kind in ("bare", "doctor", "plan", "next"):
        check_gate(case, kind, env)
    elif kind == "usage":
        check(data.get("served", False) is False and data.get("result") is None, "invalid operation served")
        check(data["error"] == c["error"] and data["detail"].strip(), "usage error")
        if "target" in c:
            target = c["target"]
            words = ["frr", *target["verb"].split(".")]
            words.extend(target[k] for k in ("op", "flag") if k in target)
            check(data["spelling"] == target["spelling"] and data["hint_verb"] == target["verb"]
                  and data["hint_flag"] == target.get("flag") and data["hint_op"] == target.get("op")
                  and [a["render"] for a in env["next_actions"]] == [" ".join(words)], "consolidated hint")
    elif kind == "schema":
        check(data["schema"] == read(SCHEMAS[c["verb"]]), "embedded operation schema")
    elif kind == "help":
        check(data["verb"] == c["verb"] and data["input_schema"] == read(SCHEMAS[c["verb"]])["$id"]
              and any(f["field"] == "op" for f in data["inputs"]) and len(data["examples"]) == 2,
              "operation help")
    else:
        check(data["verb"] == c["verb"] and data["op"] == c["op"] and data["why"].strip(),
              "dispatched operation")
        if kind == "unserved":
            check(data["served"] is False and data["result"] is None, "unserved read")
            check(data["capability"] == c["capability"] and data["capability_status"] in
                  (("present", "missing") if c["capability"] else ("unlinked",)), "capability")
        else:
            check(data.get("served", False) is False and data.get("result") is None, "refused operation served")


def display(value):
    if isinstance(value, str):
        return value
    if value is None:
        return "-"
    if isinstance(value, list) and all(not isinstance(t, (dict, list)) for t in value):
        return ", ".join(map(display, value))
    return None if isinstance(value, (dict, list)) else compact(value)


def human_data(value, pad=""):
    items = value.items() if isinstance(value, dict) else ((None, x) for x in value)
    for key, item in items:
        head = pad + ("-" if key is None else key + ":")
        scalar = display(item)
        if scalar is not None:
            yield head + " " + scalar
        else:
            yield head
            yield from human_data(item, pad + "  ")


def renderings_match(env, stdout):
    digest = "data_digest " + env["data_digest"]
    check([line for line in stdout.splitlines() if line.startswith("data_digest ")] == [digest],
          "human data_digest")
    lines = ["frr " + env["event"]]
    lines.extend(f'warning {w["code"]}: {w["detail"]}' for w in env["warnings"])
    if "refusal" in env:
        r = env["refusal"]
        lines.extend([f'refused {r["code"]} (exit {r["exit"]}): {r["meaning"]}',
                      f'  retry {compact(r["retry"])}  repair {r["repair"] or ""}'])
    check(env["budget"]["truncated"] is False, "truncated answer")
    lines.extend(human_data(env["data"]))
    lines.extend(f'next: {a["render"]}  ({a["why"]})' for a in env["next_actions"])
    check(stdout == "\n".join([*lines, digest, ""]), "human content")


def diagnostics(code, raw):
    check(code != 1 and re.fullmatch(re.escape(DIAGNOSTIC) + rf"\nfrr: exit {code} after [0-9]+ ms\n",
                                     raw.decode("utf-8")), "degraded diagnostic")


def captured(c, record, state, case):
    name = c["step"]
    root = Path("steps") / name
    check(not root.is_symlink() and {p.name for p in root.iterdir()} == set(cab.CAPTURE_FILES)
          and all(p.is_file() and not p.is_symlink() for p in root.iterdir()), "capture files")
    with (root / "envelope.json").open("rb") as stream:
        env, raw = cab.read_envelope(stream)
    diag = (root / "stderr.diag").read_bytes()
    check(CANARY.encode() not in raw + diag, "exposed credential")
    check(record["tag"] == "cab_step" and record["step"] == name and record["exit_code"] == c["exit"]
          and record["refusal_code"] == c["refusal"] and record["reality"] == "no-claim"
          and record["flags"] == env["flags"], "robot record")
    check(state["cab_stderr_sha256"][name] == "sha256:" + gates.digest(diag), "diagnostic digest")
    diagnostics(record["exit_code"], diag)
    check_response(c, env, case)
    return env, raw, diag


def plant_defect(plant, c, case, env, raw, human, before):
    # First validate the live pair. Corrupt only this fresh run, leaving the
    # original robot and human captures untouched for comparison.
    if plant in ("no_hidden_effect", "ledger_write"):
        path = (Path("client/state/invalid.key") if plant == "no_hidden_effect"
                else Path("docs/delivery/receipts/unexpected.json"))
        write(path, b"{}")
        no_hidden_effect(before, snapshot())
    elif plant == "extra_record":
        cab.read_envelope(io.BytesIO(raw + raw))
    elif plant == "renderings_match":
        renderings_match(env, human.replace(env["data_digest"], "0" * 64))
    else:
        changed = cab.decode_json(raw)
        if plant == "bad_gate_in_good_envelope":
            for row in changed["data"]["checks"]:
                if row["class"] == "gate":
                    row.update(current=True, status="pass")
        elif plant == "wrong_refusal_caught":
            changed["refusal"].update(code="RC-612", exit=4)
        elif plant == "serve_invalid":
            changed["data"]["served"] = True
        else:
            raise RuntimeError("unknown negative control")
        mutated, _ = cab.read_envelope(io.BytesIO((compact(changed) + "\n").encode()))
        check_response(c, mutated, case)


def audit(group, calls, root, plan_doc, result):
    logs = [cab.decode_json(line) for line in Path("log.jsonl").read_bytes().splitlines()]
    state = read("runner_state.json")
    ids = [r["step"] for r in plan_doc["steps"]]
    check([r["step"] for r in logs] == ids[:ids.index("audit_" + group)] and
          all(r["verdict"] == "pass" and r["run_id"] == plan_doc["run_id"] for r in logs),
          "complete ordered log prefix")
    before = read(root / "before.json")
    check(sha(before) == read("prepare_" + group + ".json")["before_sha256"], "initial snapshot")
    no_hidden_effect(before, snapshot())
    info = plan_doc["breakdown"]
    plant = info["plant"]
    records = logs[-len(calls):]
    rows, payloads, views = [], [], {}
    for c, record in zip(calls, records, strict=True):
        name = result["checking"] = c["step"]
        env, raw, diag = captured(c, record, state, group)
        if group in CASES:
            views[c["kind"]] = env
        payloads.append(raw)
        human = process([os.environ["FRR_BIN"], *c["argv"]], root / name, False)
        check(human.returncode == c["exit"], "human exit")
        diagnostics(human.returncode, human.stderr)
        stdout = human.stdout.decode("utf-8")
        renderings_match(env, stdout)
        no_hidden_effect(before, snapshot())
        data = env["data"]
        rows.append(dict(step=name, variant=group, predicate=c["predicate"], flags=env["flags"],
                         kind=c["kind"], expected_exit=c["exit"], actual_exit=record["exit_code"],
                         expected_refusal=c["refusal"], refusal=record["refusal_code"],
                         served=data.get("served"), data_digest=env["data_digest"], verb=data.get("verb"),
                         human_exit=human.returncode, human_sha256=gates.digest(human.stdout),
                         human_stderr_sha256=gates.digest(human.stderr), stderr_sha256=gates.digest(diag),
                         output_digest=record["output_digest"]))
        if name == info["plant_step"]:
            result["activated"] = plant
            plant_defect(plant, c, group, env, raw, stdout, before)
    digests = []
    for start in range(0, len(payloads), len(cab.CAB_STEPS)):
        digests.extend(cab.capture_digests(b"".join(payloads[start:start + len(cab.CAB_STEPS)])))
    check(digests == [r["output_digest"] for r in rows], "recorded robot bytes")
    if group in CASES:
        compare_views(views)
    if group == "roster":
        checked = [(r["verb"], r["kind"]) for r in rows]
        roster_complete(checked)
        if plant == "roster_complete":
            result.update(activated=plant, checking="audit_roster")
            checked[checked.index(("release.list", "release"))] = ("world.list", "unserved")
            roster_complete(checked)
    result.update(rows=rows, checked=len(rows), refusals=sum(r["refusal"] is not None for r in rows),
                  unserved=sum(r["served"] is False for r in rows), after_sha256=sha(snapshot()))
    keep = root / "repo/docs"
    check(not os.path.lexists(keep), "occupied evidence path")
    Path("docs").rename(keep)


def main(action, group=None):
    groups = enroll()
    if action == "plan":
        dispatch(groups)
        write("spec.json", compact(plan(groups)).encode())
        return
    name = action + "_" + group
    doc = read("plan.json")
    info = doc["breakdown"]
    check(Path.cwd().samefile(os.environ["E2E_RUN_DIR"]), "runner directory")
    root = Path("variants") / group
    result = dict(ok=False, variant=group, activated=None, first_mismatch=None)
    try:
        if action == "prepare":
            root.mkdir(parents=True)
            result.update(prepare(group, root))
        elif action == "audit":
            audit(group, groups[group], root, doc, result)
        else:
            raise RuntimeError("unknown producer")
        if group == "roster" and action == "audit":
            check(info == plan(groups)["breakdown"], "enrolled inputs changed")
        result["ok"] = True
    except (ValueError, KeyError, TypeError, IndexError) as exc:
        field = str(exc) if isinstance(exc, (Mismatch, cab.CaptureError)) else type(exc).__name__
        result["first_mismatch"] = dict(step=result.get("checking", name), field=field)
        print(compact(result["first_mismatch"]), file=sys.stderr)
    write(name + ".json", (compact(result) + "\n").encode())


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("fixture assertions must be enabled")
    main(*sys.argv[1:])
