"""BDX-0043. Drive actual Shortline jobs, durable v4 cuts and independent folds."""
import argparse
import os
from pathlib import Path
import platform
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_checks import Mismatch, check, decode, encode, fields, sha
from freight_journey import Execution, executable, digest_file, fixture, load, reject, revision, write
from returned_accounts import accounts
from returned_history import CLOSE, DECIDE, DEPART, END, SHIP, TURNAROUND, empty, history
from test_returned_car import MUTANTS, SPOT_FAULTS, activate


BASE = "5925c5b7b9d0c236d25ff2d44fcd9eadbf0466b239f646ba01f69cfc57548754"
FULL = ("initial", "early", "tie", "late", "permuted", "capacity", "repair", "assigned",
        "held", "missing", "occupied", "cutoff")
FIXED = (35_100_002, 35_100_003, DECIDE-2, DECIDE-1, DECIDE, DECIDE+1, CLOSE-1, CLOSE, CLOSE+1)
CUTS = {f"{arm}-{tick}": (arm, tick) for arm in ("early", "tie", "late") for tick in FIXED}
CUTS.update({f"early-{tick}": ("early", tick) for tick in (DEPART-1, DEPART, END-1)})
CUTS.update({f"early-{c}-{d}": ("early", (c, d)) for c in ("arrival", "completed", "reported", "turnaround")
             for d in ("before", "at")})
# Keep the original 35 second-cycle cuts. Also pin the first trip's
# transfer of evidence from the train to the customer one tick later.
FIRST_CUTS = {f"initial-{tick}": ("initial", tick)
              for tick in (35_493_366, 35_493_367, 35_553_367, 35_553_368)}
REFUSE = {"tamper": "return checkpoint", "foreign": "different scenario", "turnaround": "power"}
STEPS = ("initial", *FIRST_CUTS, *SPOT_FAULTS, *FULL[1:], *CUTS, *REFUSE, "pair",
         *(name for name in MUTANTS if name not in SPOT_FAULTS), "coverage")
PLANT = os.environ.get("FRR_RETURN_PLANT", "")


def scenario(arm):
    raw = fixture("returned-car")
    check("fixture.sha256", BASE, sha(raw))
    if arm == "early":
        return raw
    s = decode(raw)
    commercial, site, car = s["commercial"], s["unloading"], s["returned"]
    if arm == "initial":
        s.pop("returned")
        commercial["orders"] = [o for o in commercial["orders"] if o["rfq"] == 71]
        commercial["offers"] = [o for o in commercial["offers"] if o["rfq"]["id"] == 71]
    elif arm in ("tie", "late"):
        site["jobs"][0]["report_lag_ms"] += 1 if arm == "tie" else 2
    elif arm == "permuted":
        for rows in (car["orders"], commercial["orders"], site["jobs"], site["inventory"]):
            rows.reverse()
    elif arm == "capacity":
        s["capacities"][3]["cars"] = 0
    elif arm in ("repair", "assigned"):
        update = empty(1, 35_100_003, DECIDE)
        update["stock" if arm == "assigned" else "mechanical"] = "assigned" if arm == "assigned" else "repair_only"
        car["updated_inventory"] = update
    elif arm == "held":
        s["capacities"][0]["cars"] = 0
        commercial["management"]["settlements"] = []
    elif arm == "missing":
        commercial["fuel"]["opening_values"].pop(0)
    elif arm == "occupied":
        car["train"] = 3
    elif arm == "cutoff":
        car["loading_ms"] += 1
    elif arm == "turnaround":
        s["physical"]["power"]["duties"][3]["turnaround_ms"] = 40_000_000
    else:
        raise ValueError("unknown arm")
    return encode(s)


def plan(predicate):
    if PLANT and PLANT not in MUTANTS:
        raise ValueError("unknown returned-car plant")
    enrolled = {arm: sha(scenario(arm)) for arm in (*FULL, "turnaround")}
    check("enrollment", (12, 38, 4, 3, 13, 72, 72),
          (len(FULL), len(CUTS), len(FIRST_CUTS), len(REFUSE), len(MUTANTS), len(STEPS), len(set(STEPS))))
    check("native enrollment", 141, sum(expected(n)["native"] for n in STEPS))
    return dict(bead="BDX-0043", byte_budget=8*1024*1024, plant=PLANT or None,
                breakdown=dict(inputs=enrolled, checkpoints={**FIRST_CUTS, **CUTS}, native=141, refused=REFUSE,
                               shipments={str(n): str(s) for n, s in SHIP.items()}, declined=[9],
                               cars=[1, 2], trains=[51, 1, 2, 3, 4, 61], second_departure=DEPART,
                               mutants={k: fn.__name__ for k, fn in MUTANTS.items()}),
                steps=[dict(step=n, object=n+".json", kind="artifact_step", required=True,
                            predicate=predicate, fixture_id="synthetic-return-"+n,
                            record=["case_id", "expected", "observed", "inputs", "runs",
                                    "first_mismatch", "counts"]) for n in STEPS])


def trip(ex, name, path, tick, resume=None, refusal=None):
    output = ex.root/(name+".checkpoint")
    check("checkpoint.new", False, output.exists())
    args = ["run-freight", "--scenario", path, "--until-ms", str(tick), "--checkpoint", str(output)]
    if resume:
        original = digest_file(resume)
        ex.log["inputs"][str(resume)] = original
        args.extend(["--resume", str(resume)])
    code, stdout, err = ex.invoke(name, args)
    if resume:
        check("resume.immutable", original, digest_file(resume))
    if refusal:
        reject(["run-freight:", refusal], code, stdout, err, output.exists())
        return None
    check(name+".native", [0, ""], [code, err])
    report = decode(stdout)
    check(name+".horizon", tick, report["until_ms"])
    check(name+".snapshot", True, output.is_file())
    ex.log["runs"][-1].update(checkpoint=str(output), checkpoint_sha256=digest_file(output))
    version = 3 if ex.log["case_id"] == "initial" or ex.log["case_id"] in FIRST_CUTS else 4
    snap = load(output)
    fields(name+".saved", snap, schema=f"frr.boarding-recovery-snapshot/v{version}", until_ms=tick,
           input=report["input_digest"])
    if version == 3:
        check("initial.snapshot", False, "returned" in snap)
    else:
        v = report["returned"]
        fields(name+".return", snap["returned"], assignment=v.get("assignment"),
               decision=v.get("decision_event"), release=v.get("release_event"))
    return report, output


def full(arm):
    return load(arm+"-runs/full.stdout")


def fold(report, arm, arrival=None):
    rows, delivered, events = history(report, arm, arrival)
    v = report.get("returned", {})
    at = arrival or (v.get("arrival_event") or {}).get("t")
    cents = accounts(report, arm, rows, delivered, at)
    return dict(tick=report["until_ms"], status=report["status"], digest=report["checkpoint_digest"],
                events=events, stock=report["unloading"]["inventory"], accounts=cents,
                releases=[[req, car, q["shipment"]] for (req, car), q in sorted(rows.items())],
                decision={k: v[k] for k in ("status", "requests", "winner", "release_event", "decision_event",
                          "orders", "unfilled_cars", "reason", "capacity", "train") if k in v})


def restart(ex, arm, cut):
    expected = full(arm)
    v = {} if arm == "initial" else expected["returned"]
    at = (v.get("arrival_event") or {}).get("t")
    if isinstance(cut, tuple):
        label, side = cut
        if label == "turnaround":
            cut = v["arrival_event"]["t"] + TURNAROUND - int(side == "before")
        else:
            row = v if label == "arrival" else v["destination"]
            cut = row[label+"_event"]["t"] - int(side == "before")
    path = ex.save("scenario", scenario(arm))
    prefix, checkpoint = trip(ex, "cut", path, cut)
    observation = fold(prefix, arm, at)
    same, repeated = trip(ex, "same", path, cut, checkpoint)
    check("same", prefix, same)
    check("same.observation", observation, fold(same, arm, at))
    check("same.snapshot", digest_file(checkpoint), digest_file(repeated))
    end, resumed = trip(ex, "end", path, END, checkpoint)
    check("resume", expected, end)
    check("resume.observation", fold(expected, arm), fold(end, arm))
    check("resume.snapshot", digest_file(arm+"-runs/full.checkpoint"), digest_file(resumed))
    return dict(prefix=observation, same=same["checkpoint_digest"], full=expected["checkpoint_digest"],
                resumed=end["checkpoint_digest"])


def pair():
    initial, early = full("initial"), full("early")
    source = decode(scenario("early"))
    prior = initial["commercial"]
    observed = {}
    for arm in ("early", "tie", "late"):
        other = decode(scenario(arm))
        other["unloading"]["jobs"][0]["report_lag_ms"] = 11_899_996
        check("pair.inputs", source, other)
        r = full(arm)
        for key in ("physical", "empty_resources", "boarding_outcomes", "committed_readiness", "history"):
            check("pair."+key, initial[key], r[key])
        for key in ("committed_transfers", "car_departures", "destination_arrivals", "crews", "power"):
            check("pair."+key, initial["onward"][key], r["onward"][key])
        cars = r["unloading"]["cars"]
        originals = initial["unloading"]["cars"]
        for group in (cars, originals):
            check("pair.cars", ["1", "2"], [c["car"] for c in group])
        check("pair.physical", [dict(c, reported_event=None) for c in originals],
              [dict(c, reported_event=None) for c in cars])
        check("pair.unchanged_second", originals[1], cars[1])
        check("pair.fuel_prefix", initial["fuel"]["events"], r["fuel"]["events"][:40])
        book = r["commercial"]
        check("pair.first_loads", prior["released_cars"], [q for q in book["released_cars"] if q["request"] == 8])
        check("pair.first_earnings", prior["charges"], [q for q in book["charges"] if q["shipment"] == SHIP[8]])
        check("pair.period", prior["management"]["periods"][0], book["management"]["periods"][0])
        state = r["returned"]
        observed[arm] = [cars[0]["completed_event"]["t"], cars[0]["reported_event"]["t"],
                         state["status"], state.get("winner"), state["unfilled_cars"], book["recognized_cents"]]
    check("pair.binding", {"early": [35_100_003, DECIDE-1, "released_empty", "81", 1, 415_500],
                           "tie": [35_100_003, DECIDE, "released_empty", "81", 1, 415_500],
                           "late": [35_100_003, DECIDE+1, "backlog", None, 2, 277_000]}, observed)
    a, b = fold(early, "early"), fold(full("permuted"), "permuted")
    # The assignment and checkpoint bind source bytes. Compare the decisions
    # by request and the committed work, including every affected cent.
    for x in (a, b):
        x.pop("digest")
        x["decision"]["requests"].sort()
        x["decision"]["orders"].sort(key=lambda q: q["order"])
    check("permuted.outcome", a, b)
    return observed


def expected(name):
    if name in FULL:
        return dict(arm=name, native=1, until_ms=END, input_sha256=sha(scenario(name)))
    if name in FIRST_CUTS:
        return dict(arm="initial", cut=FIRST_CUTS[name][1], native=3, resume_to=END)
    if name in CUTS:
        return dict(arm=CUTS[name][0], cut=CUTS[name][1], native=3, resume_to=END)
    if name in REFUSE:
        return dict(native=1, refusal_exit=2, stderr_contains=REFUSE[name], output_bytes=0, checkpoint=False)
    if name in MUTANTS:
        return dict(native=0, plant=name, test=MUTANTS[name].__name__, rejected=True)
    if name == "pair":
        return dict(native=0, first_completion=35_100_003, reports=[DECIDE-1, DECIDE, DECIDE+1])
    return dict(enrolled=72, total_native=141, refusals=3, activated=13, native=0)


def coverage(binary):
    digest, count, denied, detected = digest_file(binary), 0, 0, 0
    for name in STEPS[:-1]:
        log = load(name+".json")
        fields(name, log, case_id=name, ok=True, binary_sha256=digest, first_mismatch=None)
        check(name+".native_count", expected(name)["native"], len(log["runs"]))
        if name in MUTANTS:
            fields(name, log["observed"], activated=True, test=MUTANTS[name].__name__)
            detected += 1
        for path, value in log["inputs"].items():
            check(name+".input."+path, value, digest_file(path))
        for run in log["runs"]:
            count += 1
            denied += int(run["raw_exit"] == 2)
            check(name+".raw_exit", 2 if name in REFUSE else 0, run["raw_exit"])
            for key in ("stdout", "stderr") if name in REFUSE else ("stdout", "stderr", "checkpoint"):
                check("file."+run[key], run[key+"_sha256"], digest_file(run[key]))
    check("coverage", (141, 3, 13), (count, denied, detected))
    return dict(native=count, refusals=denied, activated=detected)


def produce(binary, step, log):
    if step == "coverage":
        return coverage(binary)
    if step == "pair":
        return pair()
    if step in MUTANTS:
        if step in SPOT_FAULTS:
            prefix = load(f"initial-{SPOT_FAULTS[step]}-runs/cut.stdout")
            return activate(step, prefix, lambda v: fold(v, "initial"), step == PLANT)
        if step == "reordered":
            original = full("early")
            resumed = load(f"early-{CLOSE}-runs/end.stdout")
            return activate(step, resumed, lambda v: check("resume", original, v), step == PLANT)
        arm = "late" if step == "future-release" else "early"
        return activate(step, full(arm), lambda v: fold(v, arm), step == PLANT)
    ex = Execution(binary, log)
    if step in FIRST_CUTS:
        return restart(ex, *FIRST_CUTS[step])
    if step in CUTS:
        return restart(ex, *CUTS[step])
    if step in REFUSE:
        checkpoint = Path(f"early-{CLOSE}-runs/cut.checkpoint")
        if step == "tamper":
            altered = load(checkpoint)
            check("tamper.assignment", True, isinstance(altered["returned"]["assignment"], str))
            altered["returned"]["assignment"] = "00"*32
            checkpoint = Path(ex.save("altered", encode(altered)))
        elif step == "turnaround":
            checkpoint = None
        arm = {"foreign": "late", "tamper": "early"}.get(step, step)
        trip(ex, step, ex.save("scenario", scenario(arm)), END, checkpoint, REFUSE[step])
        return dict(refused=REFUSE[step])
    report, _ = trip(ex, "full", ex.save("scenario", scenario(step)), END)
    return fold(report, step)


def run(binary, step):
    log = dict(case_id=step, expected=expected(step), first_mismatch=None, observed=None,
               binary_sha256=digest_file(binary), source_head=revision(), ok=False, inputs={}, runs=[],
               host=[platform.system(), platform.machine()], profile=binary.parent.name)
    status = 2
    try:
        log["observed"] = produce(binary, step, log)
        log["ok"], status = True, 0
    except Mismatch as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (KeyError, IndexError, StopIteration, TypeError, ValueError) as error:
        log["first_mismatch"] = dict(field="schema", error=str(error))
        print(f"{step}: {error}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as error:
        status = 3
        log["first_mismatch"] = dict(field="infrastructure", error=str(error))
        print(f"{step}: {error}", file=sys.stderr)
    index = STEPS.index(step)
    prior = [load(n+".json") for n in STEPS[:index] if Path(n+".json").is_file()] + [log]
    errors = [s["first_mismatch"] or {} for s in prior]
    runs = [run for s in prior for run in s["runs"]]
    log["counts"] = dict(enrolled=len(STEPS), executed=len(prior), native=len(runs),
                         failed=sum(not s["ok"] for s in prior), skipped=0,
                         missing=index+1-len(prior), unexecuted=len(STEPS)-index-1,
                         refusals=sum(r["raw_exit"] == 2 for r in runs),
                         activated=sum(s["case_id"] in MUTANTS and s["ok"] for s in prior),
                         false_successes=sum(e.get("field") == "unexpected_pass" or
                                             (e.get("field") == "refusal.exit" and e.get("actual") == 0)
                                             for e in errors))
    write(step+".json", encode(log)+b"\n")
    return status


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "plan":
        print(encode(plan(sys.argv[2])).decode())
        return 0
    if len(sys.argv) == 4 and sys.argv[1] == "step" and sys.argv[3] in STEPS:
        return run(executable(sys.argv[2]), sys.argv[3])
    print("usage: returned_car.py plan PREDICATE | step /path/to/xtask STEP", file=sys.stderr)
    return 4


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, subprocess.SubprocessError, argparse.ArgumentTypeError, ValueError) as fault:
        print(f"returned-car setup: {fault}", file=sys.stderr)
        sys.exit(3)
