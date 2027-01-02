"""Independent offline consumer of the BDX-0126 scheduler outputs."""
import copy
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import subprocess
import sys


STEPS = {"bind_rosters": "bind", "apply_typed_events": "run", "compare_resume": "resume"}
CASES = list(itertools.product(("through", "relief"), ("none", "40", "67"),
                               ("quiet", "disrupted")))
MISMATCH = 'InvalidSnapshot("replay configuration mismatch")'
ROOT = Path(__file__).resolve().parents[2]
DIGEST = re.compile(r"[0-9a-f]{64}")


def plan():
    predicate = ("child_exit == 0 && violations == 0 && checked == planned "
                 f"&& planned == {len(CASES)} && len(cases) == {len(CASES)}")
    return dict(bead="BDX-0126", breakdown=dict(cases=CASES, fixture="synthetic", tick_ms=1),
                steps=[dict(step=step, kind="artifact_step", object=step + ".json",
                            required=True, predicate=predicate) for step in STEPS])


def sha(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def save(path, data):
    with path.open("xb") as stream:
        stream.write(data)
    return sha(data)


def check(field, actual, expected):
    if actual != expected:
        raise Difference(field, repr(expected)[:180], repr(actual)[:180])


class Difference(Exception):
    """A named mismatch is a valid unmet result. A broken producer is a fault."""


def entity(kind, serial):
    return f"{kind:02x}00{serial:012x}"


def event_order(key):
    return tuple(key[f] for f in ("t", "round", "phase", "target", "origin", "oseq"))


def expected_events(case):
    _, notice, disruption = case
    # Values below come from the authored schedule. No Rust decoder is used.
    rows = []

    def train(tick, n, tag, number=None, width=4, turn=0):
        target = entity(2, n)
        body = bytes([1, 0xb1, tag]) + bytes.fromhex(target)
        if number is not None:
            body += number.to_bytes(width, "big")
        phase = 2 if tag == 2 else 3
        rows.append((tick, turn, phase, target, body.hex()))

    def external(tick, target, tag, n, width):
        body = bytes([8, 0xb1, tag]) + n.to_bytes(width, "big")
        rows.append((tick, 0, 0, target, body.hex()))

    for n, start, unit in [(1, 20, 11), (2, 25, 13), (3, 25, 14)]:
        train(start, n, 0)
        train(start, n, 1, unit)
    external(30, entity(1, 7), 1, 4, 4)
    employee = entity(8, 1)
    external(45, employee, 2, int(employee, 16), 8)
    if notice != "none":
        external(int(notice), entity(1, 7), 4, 0, 4)
        external(70, entity(1, 7), 4, 1, 4)
    if disruption == "disrupted":
        external(60, entity(2, 2), 0, 91, 4)
        external(60, entity(2, 3), 3, 5, 1)
        train(60, 2, 3)
        train(60, 3, 3)
    train(65, 1, 4, 2, 16)
    train(65, 1, 1, 12)
    train(65, 1, 5, 23, turn=1)
    train(68, 1, 2, 11)
    train(90, 1, 4, 3, 16)
    train(94, 1, 2, 12)
    return sorted(rows, key=lambda row: row[:4])


def check_bind(case, data):
    check("limits", data["limits"], [64, 1 << 20])
    binding = data["binding"]
    check("header", binding[:5], ["frr-kernel/passage", 0xb1, 1, entity(1, 7), data["physical"]])
    check("crossing", binding[5], [[[0, 0, 0, 23], 11, [0] * 15 + [1], [0] * 15 + [2], "Us", "Ca"]])
    check("roster_count", len(binding[6]), 1)
    duty = binding[6][0]
    check("roster", len(duty["reliefs"]), int(case[0] == "relief"))
    outgoing, incoming = entity(8, 1), entity(8, 2)
    expected_history = [(outgoing, -100, -10, "Us"), (outgoing, -10, 20, "Us")]
    if case[0] == "relief":
        expected_history.append((incoming, 45, 65, "Ca"))
        relief = duty["reliefs"][0]
        check("relief_cause", event_order(relief["physical"]),
              (65, 0, 3, entity(2, 1), entity(2, 1), 1))
        check("relief_start", (relief["incoming"]["employee"], relief["incoming"]["from"]),
              (incoming, 65))
    check("history_intervals",
          [(r["employee"], r["from"], r["to"], r["jurisdiction"]) for r in duty["prior"]],
          expected_history)
    check("prior_rest", duty["prior"][0]["activity"]["Rest"]["accommodation"], True)
    check("prior_service", [r["activity"] for r in duty["prior"][1:]],
          ["AdministrativeHandover"] * (len(expected_history) - 1))
    check("document_count", len(binding[9]), 0 if case[1] == "none" else 2)
    check("initial", bool(DIGEST.fullmatch(data["initial"])), True)
    planned = [(t, phase, target, bytes(body).hex())
               for t, phase, target, body, physical in binding[10]]
    expected = [(t, phase, target, body)
                for t, _, phase, target, body in expected_events(case)
                if not body.startswith(("01b103", "01b105"))]
    check("planned_inputs", planned, expected)


def check_run(case, data, bound):
    result = data["result"]
    events = result["events"]
    rows = [(*event_order(e["key"])[:4], bytes(e["body"]).hex()) for e in events]
    expected = expected_events(case)
    check("events", len(rows), len(expected))
    keys = [event_order(e["key"]) for e in events]
    sequence = 0
    for i, (row, wanted) in enumerate(zip(rows, expected)):
        check(f"event[{i}]", row, wanted)
        # Only the stop and passage reactions are authored by their train.
        # All other requests share the scenario's canonical origin sequence.
        reaction = wanted[4].startswith(("01b103", "01b105"))
        origin = (wanted[3], 0) if reaction else (entity(1, 7), sequence)
        check(f"key[{i}]", keys[i], (*wanted[:4], *origin))
        if not reaction:
            sequence += 1
    check("key_order", keys, sorted(set(keys)))
    check("cut_count", len(data["cuts"]), len(expected) + 1)
    check("opening", data["cuts"][0][0], bound["initial"])
    check("final", data["cuts"][-1][0], result["checkpoint"])
    check("trace", bool(DIGEST.fullmatch(result["trace"])), True)
    effects = result["effects"]
    crossings = [(k, value["Passage"]) for k, value in effects if "Passage" in value]
    check("boundary_count", len(crossings), 1)
    key, passage = crossings[0]
    check("physical_tick", passage["physical"]["t"], 65)
    check("physical_key", event_order(passage["physical"]), (65, 0, 3, entity(2, 1), entity(2, 1), 1))
    check("route", (passage["unit"], passage["step"], passage["crossing"]), (11, 0, [0, 0, 0, 23]))
    check("arrival", event_order(passage["arrival"]), keys[rows.index(next(
        row for row in rows if row[0] == 65 and row[4].startswith("01b104")))])
    check("boundary", event_order(key), next(k for k in keys if k[:2] == (65, 1)))
    journal = result["journal"]
    check("history", journal["prior"], bound["binding"][6][0]["prior"])
    check("closed_count", len(journal["closed"]), 1)
    before, after = journal["closed"][0], journal["open"]["facts"]
    check("employees", [before["employee"], after["employee"]],
          [entity(8, 1), entity(8, 2 if case[0] == "relief" else 1)])
    check("tour", [before["tour"], after["tour"]], [1, 7 if case[0] == "relief" else 1])
    check("jurisdictions", [before["jurisdiction"], after["jurisdiction"]], ["Us", "Ca"])
    check("endpoints", [before["from"], before["to"], after["from"], after["to"]], [20, 65, 65, 90])
    elapsed = [record["to"] - record["from"] for record in [before, after]]
    check("duty_ms", elapsed, [45, 25])
    check("lost_ms", 70 - sum(elapsed), 0)
    check("no_release", [before["release"], after["release"]], [None, None])
    check("opening_cause", journal["open"]["opened_by"], key)
    check("partition", passage["partition"]["closed"], before)
    check("opened", passage["partition"]["opened"], dict(opened_by=key, facts=dict(after, to=65)))
    stops = [(k, e) for k, e in effects if "Passage" not in e]
    check("disturbances", len(stops), 4 if case[2] == "disrupted" else 0)
    if stops:
        for i, kind in enumerate(["Infrastructure", "Emergency"]):
            source, held = stops[i]
            stop, began = stops[i + 2]
            check("cause", list(held["Held"]), [kind])
            check("source", held["Held"][kind]["source"], source)
            check("held_target", event_order(source)[:4], (60, 0, 0, entity(2, i + 2)))
            check("stop_target", event_order(stop)[:4], (60, 0, 3, entity(2, i + 2)))
            check("stop_cause", began["StopBegan"], held["Held"])
            check("effect_keys", event_order(source) in keys and event_order(stop) in keys, True)
        check("change", stops[0][1]["Held"]["Infrastructure"]["change"], 91)
        check("unit", stops[0][1]["Held"]["Infrastructure"]["unit"], 13)
        check("emergency", stops[1][1]["Held"]["Emergency"]["class"], "Derailment")
    return dict(key=key, variant="BorderPassage", elapsed_ms=elapsed, boundaries=1,
                extra_boundaries=0, lost_ms=70 - sum(elapsed), trace=result["trace"])


def check_resume(data, previous):
    check("swap", data["swap"], MISMATCH)
    check("legacy", data["legacy"], MISMATCH)
    cuts = previous["cuts"]
    check("resumes", len(data["restored"]), len(cuts))
    for i, (resume, (digest, _)) in enumerate(zip(data["restored"], cuts)):
        check(f"cut[{i}]", (resume["cut"], resume["digest"], resume["reencoded"]), (i, digest, True))
        for name, value in previous["result"].items():
            check(f"cut[{i}].{name}", resume["result"][name], value)
    return dict(cuts=len(cuts), trace=previous["result"]["trace"])


def mutate(plant, data):
    if plant in ("swap_table", "legacy"):
        data["swap" if plant == "swap_table" else "legacy"] = "accepted"
    elif plant == "drop_cut":
        data["restored"].pop(1)
    else:
        result = data["result"]
        effects = result["effects"]
        if plant == "clearance_split":
            effects[-1][1]["Passage"]["physical"]["t"] = 40
        elif plant == "duplicate":
            effects.append(copy.deepcopy(effects[-1]))
        elif plant == "same_employee":
            result["journal"]["open"]["facts"]["employee"] = entity(8, 1)
        elif plant == "lose_tick":
            result["journal"]["open"]["facts"]["from"] += 1
        elif plant == "alias_cause":
            effects[1][1] = copy.deepcopy(effects[0][1])
        else:
            raise ValueError("unknown plant")


def execute(step, binary, plant):
    mode = STEPS[step]
    work = Path("passage")
    work.mkdir(exist_ok=True)
    binary_digest = sha(Path(binary).read_bytes())
    inputs = {name: sha((ROOT / name).read_bytes()) for name in
              ["fixtures/kernel/border_and_disruption.rs", "xtask/src/border_and_disruption.rs",
               "e2e/kernel_border_and_disruption_payloads.sh", "e2e/lib/kernel_border_and_disruption.py",
               "crates/frr-kernel/src/passage.rs", "crates/frr-kernel/src/passage/codec.rs",
               "crates/frr-kernel/src/passage/world.rs", "crates/frr-kernel/src/passage/activity.rs",
               "crates/frr-kernel/src/scheduler.rs", "crates/frr-kernel/src/movement/arrivals.rs",
               "crates/frr-core/src/key.rs", "registries/zero_delay_edges.toml"]}
    cases = []
    errors = []
    altered = 0
    for i, case in enumerate(CASES):
        label = "-".join(case)
        args = [binary, "border-replay", mode, *case]
        prior = {}
        payload = b""
        if mode != "bind":
            prior_step = "bind_rosters" if mode == "run" else "apply_typed_events"
            prior_report = json.loads(Path(prior_step + ".json").read_bytes())
            ref = prior_report["cases"][i]
            raw = (work / (label + "." + STEPS[prior_step] + ".stdout")).read_bytes()
            if (sha(raw) != ref["output"] or label != ref["label"] or
                    prior_report["binary"] != binary_digest or prior_report["sources"] != inputs):
                raise ValueError("changed producer or preceding output: " + label)
            prior = json.loads(raw)
            if mode == "resume":
                payload = json.dumps(prior["cuts"], separators=(",", ":")).encode()
        env = {k: v for k, v in os.environ.items() if k != "E2E_PLANT"}
        run = subprocess.run(args, env=env, input=payload, capture_output=True, check=False)
        base = work / (label + "." + mode)
        output = save(Path(str(base) + ".stdout"), run.stdout)
        diagnostic = save(Path(str(base) + ".stderr"), run.stderr)
        if run.returncode:
            raise RuntimeError(f"{label} producer exited {run.returncode}, see {base}.stderr")
        data = json.loads(run.stdout)
        entry = dict(label=label, output=output, stderr=diagnostic, replay=str(base) + ".stdout",
                     input=sha(json.dumps(args[1:]).encode() + b"\0" + payload), identity=data["identity"])
        apply = (plant and case == ("relief", "40", "disrupted") and mode != "bind"
                 and (mode == "resume") == (plant in {"swap_table", "legacy", "drop_cut"}))
        if apply:
            mutate(plant, data)
            altered += 1
            entry["candidate"] = save(Path(str(base) + ".candidate"), json.dumps(data).encode())
            print("MUTANT_ACTIVATED", plant, label, file=sys.stderr)
        try:
            check("codec", data["codec"], 0xb1)
            check("version", data["table_version"], 1)
            check("world", bool(DIGEST.fullmatch(data["identity"])), True)
            if prior:
                for field in ("identity", "physical"):
                    check(field, data[field], prior[field])
            if mode == "bind":
                check_bind(case, data)
            elif mode == "run":
                entry.update(check_run(case, data, prior))
            else:
                entry.update(check_resume(data, prior))
        except Difference as exc:
            field, expected, actual = exc.args
            errors.append(dict(case=label, field=field, expected=expected, actual=actual))
            print("first difference", errors[-1], file=sys.stderr)
        cases.append(entry)
    if len({entry["identity"] for entry in cases}) != len(CASES):
        errors.append(dict(field="duplicate world"))
    report = dict(planned=len(CASES), checked=len(cases), violations=len(errors), errors=errors,
                  binary=binary_digest, sources=inputs, cases=cases, plant=plant, activated=altered)
    save(Path(step + ".json"), (json.dumps(report, indent=2) + "\n").encode())


if __name__ == "__main__":
    if sys.argv[1:] == ["plan"]:
        print(json.dumps(plan()))
    else:
        execute(*sys.argv[1:])
