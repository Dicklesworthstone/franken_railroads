#!/usr/bin/env python3
"""Week-0 minimal e2e runner core and log validator (BD-0007.3).

`e2e/lib/week0_runner.sh` is a thin bash layer over this file; every record is
written here, so a script never writes its own evidence. Run with `python3 -I`.

Subcommands (all take the run directory first):
  plan     <run> <script> <bead> <step> <object> <predicate> [...]   write plan.json
  plan_file <run> <script> <bead> <tsv> [<group> <value>]          plan.json from a TSV of
           step, object, predicate and optional record-field lines (the 4th column, comma
           separated, names top-level fields of the judged object copied into the step's
           record); with <group> <value> the summary carries `inventory_denominator`:
           judged records counted by <group> then <value>, a failed one as "failed"
  steps    <run> <tsv>                                               judge many command-less
           steps in one process; a failed step does not stop the batch, a fault does
  step     <run> <step> <object> <predicate> [-- <cmd> ...]         run one artifact step
  skip     <run> <step> <reason>                                     record a skip
  interrupt <run> <cause>                                            record an interruption
  finish   <run>                                                     unexecuted + summary
  validate <run>                                                     check a finished log
  eval     <object> <predicate> [child_exit]                         evaluate a predicate

Exit codes follow CV-4: 0 pass / valid and met; 2 a failed, skipped or
unexecuted step; 3 a runner fault or an invalid or incomplete log. Exit 1 is
never used.

Records are BD-0049's shapes (field names from BD-0048): `artifact_step`,
`runner_fault`, `summary`, and the `interruption` record. Week-0 has no `frr`
verb, so the Cab-only fields of an artifact step are always null.
"""

import hashlib
import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime, timezone

RUNNER = "week0-minimal"
EXIT_OK, EXIT_UNMET, EXIT_FAULT = 0, 2, 3

CAB_ONLY = [
    "verb", "argv_digest", "world_digest", "artifact_digest", "input_digest",
    "output_digest", "exit_code", "refusal_code", "flags", "claim_type", "reality",
]
FIELDS = {
    "artifact_step": ["tag", "ts_utc", "run_id", "script", "step", "object", "digest",
                      "predicate", "child_exit", "verdict", "duration_ms", "alloc"] + CAB_ONLY,
    "runner_fault": ["tag", "ts_utc", "run_id", "script", "step", "cause", "phase"],
    "summary": ["tag", "ts_utc", "run_id", "script", "denominator", "passed", "failed",
                "skipped", "unexecuted", "faults", "first_failing", "run_manifest",
                "bead", "replay_refs", "runner"],
    "interruption": ["tag", "ts_utc", "run_id", "script", "step", "cause"],
}
OPTIONAL = {"artifact_step": {"reason"}, "summary": {"plant", "inventory_denominator"},
            "runner_fault": set(), "interruption": set()}
PHASES = {"setup", "launch", "output"}
VERDICTS = {"pass", "fail", "skip", "unexecuted"}
DIGEST_RE = re.compile(r"^sha256:[0-9a-f]{64}$")
BYTE_BUDGET = int(os.environ.get("W0_BYTE_BUDGET", str(1 << 20)))
RESERVED = 8192  # room kept for the summary and one interruption record


class Fault(Exception):
    def __init__(self, phase, cause):
        super().__init__(cause)
        self.phase, self.cause = phase, cause


def now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return "sha256:" + h.hexdigest()


def alloc():
    try:
        load1 = round(os.getloadavg()[0], 2)
    except OSError:
        load1 = None
    return {"cores": os.cpu_count(), "load1": load1}


def paths(run):
    return os.path.join(run, "plan.json"), os.path.join(run, "log.jsonl")


_PLANS = {}


def load_plan(run):
    # plan.json never changes after `plan`, so one process reads it once
    # (a batch of thousands of steps would otherwise re-parse it per step).
    path = paths(run)[0]
    st = os.stat(path)
    key = (path, st.st_mtime_ns, st.st_size)
    if key not in _PLANS:
        with open(path, encoding="utf-8") as f:
            _PLANS[key] = json.load(f)
    return _PLANS[key]


def read_records(run):
    """Parse log.jsonl; a malformed line is returned as an error string."""
    out, errors = [], []
    log = paths(run)[1]
    if not os.path.exists(log):
        return out, errors
    with open(log, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line:
                continue
            try:
                rec = json.loads(line)
            except ValueError as e:
                errors.append(f"line {n}: not JSON ({e})")
                continue
            if not isinstance(rec, dict):
                errors.append(f"line {n}: not an object")
                continue
            out.append(rec)
    return out, errors


def append(run, rec):
    log = paths(run)[1]
    used = os.path.getsize(log) if os.path.exists(log) else 0
    line = json.dumps(rec, sort_keys=False, separators=(",", ":")) + "\n"
    if rec["tag"] not in ("summary", "interruption") and used + len(line) > BYTE_BUDGET - RESERVED:
        raise Fault("output", f"log byte budget {BYTE_BUDGET} exhausted before {rec.get('step')}")
    with open(log, "a", encoding="utf-8") as f:
        f.write(line)


def base(run, tag):
    plan = load_plan(run)
    return {"tag": tag, "ts_utc": now(), "run_id": plan["run_id"], "script": plan["script"]}


# ---------------------------------------------------------------- predicates

TOKEN = re.compile(r'\s*(?:(&&)|(==|!=|>=|<=|>|<)|("(?:[^"\\]|\\.)*")|(-?\d+(?:\.\d+)?)|'
                   r'(len\([A-Za-z_][\w.\[\]]*\))|([A-Za-z_][\w.\[\]]*))')


def tokenize(pred):
    pos, toks = 0, []
    while pos < len(pred):
        if pred[pos:].strip() == "":
            break
        m = TOKEN.match(pred, pos)
        if not m or m.end() == pos:
            raise ValueError(f"cannot parse predicate at {pred[pos:]!r}")
        pos = m.end()
        kinds = ["and", "op", "str", "num", "len", "path"]
        for kind, val in zip(kinds, m.groups()):
            if val is not None:
                toks.append((kind, val))
                break
    return toks


def resolve(ctx, path):
    cur = ctx
    for part in re.findall(r"[A-Za-z_]\w*|\[\d+\]", path):
        if part.startswith("["):
            idx = int(part[1:-1])
            if not isinstance(cur, list) or idx >= len(cur):
                raise KeyError(path)
            cur = cur[idx]
        else:
            if not isinstance(cur, dict) or part not in cur:
                raise KeyError(path)
            cur = cur[part]
    return cur


def operand(ctx, tok):
    kind, val = tok
    if kind == "num":
        return float(val) if "." in val else int(val)
    if kind == "str":
        return json.loads(val)
    if kind == "len":
        v = resolve(ctx, val[4:-1])
        if not hasattr(v, "__len__"):
            raise KeyError(val)
        return len(v)
    if kind == "path":
        if val in ("true", "false", "null"):
            return {"true": True, "false": False, "null": None}[val]
        return resolve(ctx, val)
    raise ValueError(f"unexpected token {val!r}")


def evaluate(ctx, pred):
    """`<operand> <op> <operand>` clauses joined by `&&`. Raises KeyError when
    the object lacks a declared field, ValueError when the predicate is bad."""
    toks = tokenize(pred)
    if not toks:
        raise ValueError("empty predicate")
    clauses, cur = [], []
    for t in toks:
        if t[0] == "and":
            clauses.append(cur)
            cur = []
        else:
            cur.append(t)
    clauses.append(cur)
    result = True
    for c in clauses:
        if len(c) != 3 or c[1][0] != "op":
            raise ValueError(f"clause must be <operand> <op> <operand>: {c}")
        a, b = operand(ctx, c[0]), operand(ctx, c[2])
        op = c[1][1]
        if op in ("==", "!="):
            ok = (a == b) if op == "==" else (a != b)
        else:
            if isinstance(a, bool) or isinstance(b, bool) or not all(isinstance(x, (int, float)) for x in (a, b)):
                raise ValueError(f"{op} needs numbers, got {a!r} and {b!r}")
            ok = {">=": a >= b, "<=": a <= b, ">": a > b, "<": a < b}[op]
        result = result and ok
    return result


def object_context(path, child_exit):
    """The predicate context of an object: a JSON object as is, or, for an e2e
    log (JSON Lines), its summary, counts and the validator verdict."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    try:
        data = json.loads(text)
        ctx = data if isinstance(data, dict) else {"value": data}
    except ValueError:
        lines = [ln for ln in text.splitlines() if ln.strip()]
        try:
            recs = [json.loads(ln) for ln in lines]
        except ValueError as e:
            raise Fault("output", f"object {path} is neither JSON nor JSON Lines: {e}")
        if recs and all(isinstance(r, dict) and "tag" in r for r in recs):
            verdict = validate(os.path.dirname(path))
            if verdict["verdict"] != "Valid":
                raise Fault("output", f"object {path} is not a valid e2e log: {verdict}")
            summaries = [r for r in recs if r.get("tag") == "summary"]
            ctx = {
                "records": len(recs),
                "summary": summaries[-1] if summaries else None,
                "faults": sum(1 for r in recs if r.get("tag") == "runner_fault"),
                "validator": verdict,
            }
        else:
            ctx = {"lines": recs}
    ctx = dict(ctx)
    ctx["child_exit"] = child_exit
    return ctx


# ---------------------------------------------------------------- commands

def cmd_plan(run, script, bead, triples):
    if len(triples) % 3:
        raise Fault("setup", "plan arguments come in <step> <object> <predicate> triples")
    entries = [(triples[i], triples[i + 1], triples[i + 2], [])
               for i in range(0, len(triples), 3)]
    return write_plan(run, script, bead, entries, None)


RESERVED_FIELDS = set(FIELDS["artifact_step"]) | OPTIONAL["artifact_step"] | {"tag"}


def write_plan(run, script, bead, entries, breakdown):
    plan_path, _ = paths(run)
    if os.path.exists(plan_path):
        raise Fault("setup", f"{plan_path} already exists; a run is planned once")
    steps, seen = [], set()
    for step, obj, pred, record in entries:
        try:
            tokenize(pred)
        except ValueError as e:
            raise Fault("setup", f"step {step}: {e}")
        if step in seen:
            raise Fault("setup", f"step {step} planned twice")
        seen.add(step)
        clash = sorted(set(record) & RESERVED_FIELDS)
        if clash:
            raise Fault("setup", f"step {step}: record fields {clash} are runner fields")
        entry = {"step": step, "object": obj, "predicate": pred}
        if record:
            entry["record"] = list(record)
        steps.append(entry)
    plan = {"run_id": os.path.basename(run.rstrip("/")), "script": script, "bead": bead,
            "runner": RUNNER, "steps": steps}
    if breakdown:
        plan["breakdown"] = {"group": breakdown[0], "value": breakdown[1]}
    plant = os.environ.get("E2E_PLANT")
    if plant:
        plan["plant"] = plant
    os.makedirs(run, exist_ok=True)
    with open(plan_path, "w", encoding="utf-8") as f:
        json.dump(plan, f, indent=1)
        f.write("\n")
    return EXIT_OK


def read_tsv(tsv):
    out = []
    with open(tsv, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.rstrip("\n")
            if not line:
                continue
            parts = line.split("\t")
            if len(parts) not in (3, 4):
                raise Fault("setup", f"{tsv} line {n}: expected <step> TAB <object> TAB <predicate> [TAB <fields>]")
            record = [x for x in parts[3].split(",") if x] if len(parts) == 4 else []
            out.append((parts[0], parts[1], parts[2], record))
    return out


def cmd_plan_file(run, script, bead, tsv, breakdown):
    return write_plan(run, script, bead, read_tsv(tsv), breakdown)


_STEP_INDEX = {}


def planned(run, step):
    plan = load_plan(run)
    index = _STEP_INDEX.get(id(plan))
    if index is None:
        index = {s["step"]: s for s in plan["steps"]}
        _STEP_INDEX.clear()
        _STEP_INDEX[id(plan)] = index
    return index.get(step)


def cmd_steps(run, tsv):
    worst = EXIT_OK
    for step, obj, pred, _record in read_tsv(tsv):
        rc = cmd_step(run, step, obj, pred, [])
        if rc == EXIT_FAULT:
            return rc
        worst = max(worst, rc)
    return worst


def record_fault(run, step, phase, cause):
    rec = base(run, "runner_fault")
    rec.update({"step": step, "cause": cause, "phase": phase})
    append(run, rec)
    print(f"[w0] {step}: runner_fault ({phase}) {cause}", file=sys.stderr)
    return EXIT_FAULT


def cmd_step(run, step, obj, pred, cmd):
    p = planned(run, step)
    if p is None:
        return record_fault(run, step, "setup", f"step {step} is not in plan.json")
    if (p["object"], p["predicate"]) != (obj, pred):
        return record_fault(run, step, "setup", f"step {step} differs from its plan entry {p}")
    obj_path = obj if os.path.isabs(obj) else os.path.join(run, obj)
    child_exit = None
    start = time.monotonic()
    if cmd:
        diag_dir = os.path.join(run, "diag")
        os.makedirs(diag_dir, exist_ok=True)
        try:
            proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=run)
        except (FileNotFoundError, PermissionError, OSError) as e:
            return record_fault(run, step, "launch", f"cannot launch {cmd[0]}: {e}")
        child_exit = proc.returncode
        cap = max(0, BYTE_BUDGET - RESERVED)
        with open(os.path.join(diag_dir, f"{step}.log"), "wb") as f:
            f.write(proc.stdout[:cap])
            if len(proc.stdout) > cap:
                f.write(f"\n[w0] diagnostics truncated at {cap} bytes\n".encode())
    duration_ms = int((time.monotonic() - start) * 1000)
    if not os.path.isfile(obj_path):
        return record_fault(run, step, "output", f"object {obj} was not written")
    try:
        ctx = object_context(obj_path, child_exit)
        ok = evaluate(ctx, pred)
    except Fault as f:
        return record_fault(run, step, f.phase, f.cause)
    except KeyError as e:
        return record_fault(run, step, "output", f"object {obj} lacks the declared field {e}")
    except ValueError as e:
        return record_fault(run, step, "output", f"predicate {pred!r} on {obj}: {e}")
    rec = base(run, "artifact_step")
    rec.update({"step": step, "object": obj, "digest": sha256_file(obj_path), "predicate": pred,
                "child_exit": child_exit, "verdict": "pass" if ok else "fail",
                "duration_ms": duration_ms, "alloc": alloc()})
    rec.update({k: None for k in CAB_ONLY})
    for k in p.get("record", []):
        # Copied from the object whose digest this record carries.
        rec[k] = ctx.get(k)
    append(run, rec)
    print(f"[w0] {step}: {rec['verdict']} ({pred}; child_exit={child_exit})", file=sys.stderr)
    return EXIT_OK if ok else EXIT_UNMET


def cmd_skip(run, step, reason):
    p = planned(run, step)
    if p is None:
        return record_fault(run, step, "setup", f"step {step} is not in plan.json")
    if not reason.strip():
        return record_fault(run, step, "setup", "a skip needs a reason")
    rec = base(run, "artifact_step")
    rec.update({"step": step, "object": p["object"], "digest": None, "predicate": p["predicate"],
                "child_exit": None, "verdict": "skip", "reason": reason, "duration_ms": 0,
                "alloc": alloc()})
    rec.update({k: None for k in CAB_ONLY})
    append(run, rec)
    return EXIT_OK


def cmd_interrupt(run, cause):
    recs, _ = read_records(run)
    done = {r.get("step") for r in recs if r.get("tag") in ("artifact_step", "runner_fault")}
    pending = [s["step"] for s in load_plan(run)["steps"] if s["step"] not in done]
    rec = base(run, "interruption")
    rec.update({"step": pending[0] if pending else None, "cause": cause})
    append(run, rec)
    return EXIT_FAULT


def cmd_finish(run):
    # The runner always appends its own summary. A summary a script wrote
    # itself therefore shows up as a second one, and the validator rejects
    # the log (V3); finish never trusts or skips past existing records.
    recs, _ = read_records(run)
    plan = load_plan(run)
    done = {r.get("step") for r in recs if r.get("tag") in ("artifact_step", "runner_fault")}
    for s in plan["steps"]:
        if s["step"] not in done:
            rec = base(run, "artifact_step")
            rec.update({"step": s["step"], "object": s["object"], "digest": None,
                        "predicate": s["predicate"], "child_exit": None, "verdict": "unexecuted",
                        "duration_ms": 0, "alloc": alloc()})
            rec.update({k: None for k in CAB_ONLY})
            append(run, rec)
    recs, _ = read_records(run)
    s = base(run, "summary")
    s.update(counts(plan, recs))
    s.update({"run_manifest": None, "bead": plan["bead"], "replay_refs": [], "runner": RUNNER})
    if "plant" in plan:
        s["plant"] = plan["plant"]
    if "breakdown" in plan:
        s["inventory_denominator"] = breakdown(plan, recs)
    append(run, s)
    v = validate(run)
    print(f"[w0] summary {json.dumps({k: s[k] for k in ('denominator', 'passed', 'failed', 'skipped', 'unexecuted', 'faults', 'first_failing')})} -> {v['verdict']} exit {v['exit']}", file=sys.stderr)
    return v["exit"]


def breakdown(plan, recs):
    """Judged records grouped by the plan's <group> field, then counted by
    their <value> field; a failed record counts as "failed", a skipped or
    unexecuted one under its verdict, and a step that faulted as "fault"."""
    g, v = plan["breakdown"]["group"], plan["breakdown"]["value"]
    wanted = {s["step"] for s in plan["steps"] if g in s.get("record", [])}
    out = {}
    for r in recs:
        if r.get("step") not in wanted:
            continue
        if r.get("tag") == "runner_fault":
            key, group = "fault", "unknown"
        elif r.get("tag") == "artifact_step":
            verdict = r.get("verdict")
            key = str(r.get(v)) if verdict == "pass" else ("failed" if verdict == "fail" else verdict)
            group = str(r.get(g)) if g in r else "unknown"
        else:
            continue
        bucket = out.setdefault(group, {})
        bucket[key] = bucket.get(key, 0) + 1
    return {k: dict(sorted(b.items())) for k, b in sorted(out.items())}


def counts(plan, recs):
    by_step = {r.get("step"): r for r in recs if r.get("tag") in ("artifact_step", "runner_fault")}
    c = {"denominator": len(plan["steps"]), "passed": 0, "failed": 0, "skipped": 0,
         "unexecuted": 0, "faults": 0, "first_failing": None}
    for s in plan["steps"]:
        r = by_step.get(s["step"])
        if r is None:
            continue
        if r["tag"] == "runner_fault":
            c["faults"] += 1
            c["failed"] += 1
        else:
            key = {"pass": "passed", "fail": "failed", "skip": "skipped", "unexecuted": "unexecuted"}.get(r.get("verdict"))
            if key:
                c[key] += 1
        if c["first_failing"] is None and (r["tag"] == "runner_fault" or r.get("verdict") == "fail"):
            c["first_failing"] = s["step"]
    return c


def validate(run):
    """Return {verdict: Valid|Invalid|Incomplete, met, exit, rule?, detail?}."""
    def invalid(rule, detail):
        return {"verdict": "Invalid", "met": False, "exit": EXIT_FAULT, "rule": rule, "detail": detail}

    try:
        plan = load_plan(run)
    except (OSError, ValueError) as e:
        return invalid("plan", f"plan.json missing or unreadable: {e}")
    recs, errors = read_records(run)
    if errors:
        return invalid("V1", errors[0])
    planned_ids = [s["step"] for s in plan.get("steps", [])]
    planned_set = set(planned_ids)
    steps_by_id = {s["step"]: s for s in plan.get("steps", [])}
    for i, r in enumerate(recs):
        tag = r.get("tag")
        if tag not in FIELDS:
            return invalid("V1", f"record {i + 1}: unexpected tag {tag!r}")
        missing = [k for k in FIELDS[tag] if k not in r]
        if missing:
            return invalid("V1", f"record {i + 1} ({tag}): missing {missing}")
        declared = set(steps_by_id.get(r.get("step"), {}).get("record", [])) if tag == "artifact_step" else set()
        extra = set(r) - set(FIELDS[tag]) - OPTIONAL[tag] - declared
        if extra:
            return invalid("V1", f"record {i + 1} ({tag}): undeclared fields {sorted(extra)}")
        if tag == "runner_fault" and r["phase"] not in PHASES:
            return invalid("V1", f"record {i + 1}: phase {r['phase']!r}")
        if tag == "artifact_step":
            if r["verdict"] not in VERDICTS:
                return invalid("V1", f"record {i + 1}: verdict {r['verdict']!r}")
            if r["verdict"] == "skip" and not str(r.get("reason", "")).strip():
                return invalid("V7", f"record {i + 1}: a skip needs a reason")
            if any(r[k] is not None for k in CAB_ONLY):
                return invalid("V1", f"record {i + 1}: a Cab-only field is set on an artifact step")
            if r["digest"] is not None and not DIGEST_RE.match(str(r["digest"])):
                return invalid("V6", f"record {i + 1}: malformed digest {r['digest']!r}")
            if r["verdict"] in ("pass", "fail") and r["digest"] is None:
                return invalid("V6", f"record {i + 1}: a judged step needs a digest")
        if tag in ("artifact_step", "runner_fault") and r.get("step") not in planned_set:
            return invalid("V2", f"record {i + 1}: unplanned step {r.get('step')!r}")
        if r.get("run_id") != plan.get("run_id") or r.get("script") != plan.get("script"):
            return invalid("V1", f"record {i + 1}: run_id or script differs from plan.json")
    step_ids = [r["step"] for r in recs if r["tag"] in ("artifact_step", "runner_fault")]
    seen, dups = set(), set()
    for x in step_ids:
        (dups if x in seen else seen).add(x)
    dup = sorted(dups)
    if dup:
        return invalid("V2", f"step(s) recorded twice: {dup}")
    summaries = [i for i, r in enumerate(recs) if r["tag"] == "summary"]
    if len(summaries) > 1:
        return invalid("V3", f"{len(summaries)} summary records (a script-written summary)")
    if not summaries:
        return {"verdict": "Incomplete", "met": False, "exit": EXIT_FAULT,
                "detail": "no summary: an incomplete run, never a pass"}
    if summaries[0] != len(recs) - 1:
        return invalid("V3", "the summary is not the last record")
    recorded = set(step_ids)
    absent = [s for s in planned_ids if s not in recorded]
    if absent:
        return invalid("V2", f"planned step(s) without a record: {absent}")
    s = recs[-1]
    want = counts(plan, recs)
    for k, v in want.items():
        if s.get(k) != v:
            return invalid("V4", f"summary {k}={s.get(k)!r}, records say {v!r}")
    if s["bead"] != plan.get("bead") or s["runner"] != RUNNER:
        return invalid("V4", "summary bead or runner differs from plan.json")
    if ("plant" in s) != ("plant" in plan) or s.get("plant") != plan.get("plant"):
        return invalid("V4", "summary plant differs from plan.json")
    if ("inventory_denominator" in s) != ("breakdown" in plan) or (
            "breakdown" in plan and s["inventory_denominator"] != breakdown(plan, recs)):
        return invalid("V4", "summary inventory_denominator differs from the records")
    if want["denominator"] == 0:
        return invalid("V5", "a zero-step plan is ineligible")
    if want["faults"]:
        return {"verdict": "Valid", "met": False, "exit": EXIT_FAULT}
    met = want["passed"] == want["denominator"]
    return {"verdict": "Valid", "met": met, "exit": EXIT_OK if met else EXIT_UNMET}


def main(argv):
    if len(argv) < 2:
        print(__doc__, file=sys.stderr)
        return EXIT_FAULT
    cmd, args = argv[1], argv[2:]
    try:
        if cmd == "plan" and len(args) >= 3:
            return cmd_plan(args[0], args[1], args[2], args[3:])
        if cmd == "plan_file" and len(args) in (4, 6):
            return cmd_plan_file(args[0], args[1], args[2], args[3], tuple(args[4:6]) if len(args) == 6 else None)
        if cmd == "steps" and len(args) == 2:
            return cmd_steps(args[0], args[1])
        if cmd == "step" and len(args) >= 4:
            rest = args[4:]
            if rest and rest[0] != "--":
                raise Fault("setup", "step arguments: <run> <step> <object> <predicate> [-- <cmd> ...]")
            return cmd_step(args[0], args[1], args[2], args[3], rest[1:])
        if cmd == "skip" and len(args) == 3:
            return cmd_skip(*args)
        if cmd == "interrupt" and len(args) == 2:
            return cmd_interrupt(*args)
        if cmd == "finish" and len(args) == 1:
            return cmd_finish(args[0])
        if cmd == "validate" and len(args) == 1:
            v = validate(args[0])
            print(json.dumps(v))
            return v["exit"]
        if cmd == "eval" and len(args) in (2, 3):
            child = int(args[2]) if len(args) == 3 else None
            ok = evaluate(object_context(args[0], child), args[1])
            print(json.dumps({"predicate": args[1], "value": ok}))
            return EXIT_OK if ok else EXIT_UNMET
    except Fault as f:
        print(f"[w0] runner_fault ({f.phase}): {f.cause}", file=sys.stderr)
        return EXIT_FAULT
    except (KeyError, ValueError, OSError) as e:
        print(f"[w0] {cmd}: {e}", file=sys.stderr)
        return EXIT_FAULT
    print(__doc__, file=sys.stderr)
    return EXIT_FAULT


if __name__ == "__main__":
    sys.exit(main(sys.argv))
