"""BDX-0062. Check a warning against the attainable Shortline order outcomes."""

import argparse
import os
import subprocess
import sys
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_checks import Mismatch, check, decode, encode, fields, sha
from freight_journey import Execution, digest_file, executable, load, write
from order_oracle import PIN, Divergence, fixture, native_rows
from order_timing import reference

FE = {"mask": 5, "encoding": 0}
SE = {"mask": 6, "encoding": 2}
PARTITIONS = ("blind", "isolate_prompt", "isolate_next", "isolate_late", "full")
VALUES = (800, 1200, 890, 1290, 1290)
SCORES = {10: 16000, 12: 17960, 15: 20900, 16: 21880, 18: 23840, 19: 24820, 20: 25800}
UNAVAILABLE = {
    "late": "too_late",
    "expired": "expired",
    "private": "not_licensed",
    "absent": "not_delivered",
}
MUTANTS = {
    "drop-tie": ("calibration", "blind.ties.length"),
    "round-net": ("calibration", "accuracy.16.buy"),
    "wrong-bit": ("calibration", "minimum[0].kind"),
    "switch": ("calibration", "delay.8.choice.mask"),
    "late-driver": ("calibration", "partition.3.driver.delivered_ms"),
    "wrong-partition": ("calibration", "partition.3.driver.forecast.kind"),
    "unlicensed": ("calibration", "accuracy.16.study.driver.licensed"),
    "law-stripped": ("calibration", "accuracy.16.study.law"),
    "support-regret": ("calibration", "support_only.worst_regret"),
    "missing-switch-tie": ("calibration", "crossing.optimum.ties.length"),
    "future": ("late", "late.buy"),
    "invent-law": ("support", "support.keys.length"),
    "ignore-fee": ("latency", "latency.buy"),
    "early-101": ("calibration", "policies[26].submitted_ms[2]"),
    "free-look": ("break-even", "break-even.recommendation[0].signal"),
    "leak": ("affordable", "affordable.recommendation[0].keys.length"),
    "flat-fee": ("metered", "metered.fee.numerator"),
}
CUSTOM = (
    *UNAVAILABLE,
    "asymmetric",
    "break-even",
    "affordable",
    "latency",
    "unpriced",
    "support",
    "zero-late",
    "metered",
    "truncated",
    "bad-frequency",
    "bad-law",
    "changed-input",
)
REFUSALS = {
    "bad-frequency": "warning rates must be twentieths from 0 to 20",
    "bad-law": "empty probability law",
    "changed-input": "study requires original Shortline scenario digest",
}
STEPS = ("baseline", "calibration", *CUSTOM, *MUTANTS, "coverage")
PLANT = os.environ.get("FRR_WARNING_PLANT", "")


def request(case):
    study = {
        "source_sha256": PIN,
        "law": [10, 3, 7],
        "mapping_budget": 4096,
        "fee_tenths": [146, 146],
        "latency_tenths": 0,
        "driver": {
            "forecast": {"kind": "late_warning", "sensitivity": 16, "specificity": 16},
            "issued_ms": -3,
            "delivered_ms": -2,
            "expires_ms": 0,
            "licensed": True,
        },
    }
    driver = study["driver"]
    if case == "late":
        driver.update(delivered_ms=0, expires_ms=1)
    elif case == "expired":
        driver["expires_ms"] = -1
    elif case == "private":
        driver["licensed"] = False
    elif case == "absent":
        driver["delivered_ms"] = None
    elif case == "asymmetric":
        driver["forecast"]["specificity"] = 18
    elif case == "break-even":
        study["fee_tenths"] = [147, 147]
    elif case == "latency":
        study["latency_tenths"] = 2
    elif case == "unpriced":
        study["fee_tenths"][1] = None
    elif case == "support":
        study["law"] = None
        study["mapping_budget"] = 64
    elif case == "zero-late":
        study["law"] = [10, 10, 0]
        driver["forecast"] = {"kind": "isolate_late"}
        study["fee_tenths"][1] = None
    elif case == "metered":
        driver["forecast"]["specificity"] = 18
        study["fee_tenths"] = [0, 400]
    elif case == "truncated":
        study["mapping_budget"] = 4095
    elif case == "bad-frequency":
        driver["forecast"]["sensitivity"] = 21
    elif case == "bad-law":
        study["law"] = [0, 0, 0]
    elif case == "changed-input":
        study["source_sha256"] = "0" * 64
    elif case != "affordable":
        raise ValueError(case)
    return study


def fraction(n, d):
    return {"numerator": n, "denominator": d}


def instruction(signal, policy):
    def action(bit):
        return "defer_once" if policy["encoding"] & bit else "submit_now"

    return {
        "signal": signal,
        "mask": policy["mask"],
        "rule": {"if_reported": action(1), "if_missing": action(2)},
    }


BLIND = [instruction("none", FE)]
BUY = [instruction("ordinary", SE), instruction("warning", FE)]


def policies(baseline):
    timing = reference(native_rows(baseline))
    rows = []
    for i, policy in enumerate(timing["policies"]):
        mask = policy["mask"]
        price = sum(c for bit, c in enumerate([50, 10, 10, 20]) if mask & (1 << bit))
        turns = timing["trajectories"][3 * i : 3 * i + 3]
        waits = policy["submitted_ms"]
        fills = [t["distinct_fills"] for t in turns]
        payoff = [100 * (n - 2) - price - 10 * w for n, w in zip(fills, waits, strict=True)]
        rows.append(
            {
                "policy": {"mask": mask, "encoding": policy["encoding"]},
                "purchase_cost": price,
                "representative": policy["representative"],
                "distinct_fills": fills,
                "payoff": payoff,
                "scenario_sha256": [r["scenario_sha256"] for r in turns],
                "submitted_ms": waits,
            }
        )
    envelope = [max(r["payoff"][j] for r in rows) for j in range(3)]
    check("bound", [80, 70, 40], envelope)
    for row in rows:
        row["regret"] = [top - u for top, u in zip(envelope, row["payoff"], strict=True)]
    check("reachable", 48, sum(r["policy"]["encoding"] == r["representative"] for r in rows))
    return rows


def check_sources(c):
    """A correct payoff table cannot compensate for an unavailable observation."""
    check("law", [10, 3, 7], c["law"])
    check("partitions.length", len(PARTITIONS), len(c["partitions"]))
    for j, (kind, partition) in enumerate(zip(PARTITIONS, c["partitions"], strict=True)):
        driver = {
            "forecast": {"kind": kind},
            "licensed": True,
            "issued_ms": -3,
            "delivered_ms": -2,
            "expires_ms": 0,
        }
        check(f"partition.{j}.driver", driver, partition["driver"])
    check("accuracy.length", len(SCORES), len(c["warnings"]))
    for q, quote in zip(SCORES, c["warnings"], strict=True):
        study = request("affordable")
        study["fee_tenths"] = [150, 150]
        study["driver"]["forecast"].update(sensitivity=q, specificity=q)
        check(f"accuracy.{q}.study", study, quote["study"])


def check_crossing(c):
    # The intersection at 7/20 is stated using twice the original weights.
    # Both expectations are still 40. Only worst regret selects the feeder.
    check("switches", [fraction(7, 20)], [x["p2"] for x in c["switches"]])
    crossing = c["switches"][0]
    check("crossing.value", fraction(1600, 40), crossing["value"])
    check(
        "crossing.optimum",
        {
            "class": "none",
            "mass": 40,
            "state_weights": [20, 6, 14],
            "choice": FE,
            "ties": [FE, SE],
            "rule": BLIND[0]["rule"],
            "regret": [40, 30, 0],
            "submitted_ms": [0, 0, 0],
            "contribution": 1600,
        },
        crossing["optimum"],
    )
    check("support_only", {"choice": FE, "ties": [FE], "worst_regret": 40}, c["support_only"])


def calibration(c):
    check_sources(c)
    check_crossing(c)
    p = [v["result"] for v in c["partitions"]]
    check("partitions", [fraction(v, 20) for v in VALUES], [v["value"] for v in p])
    check("counts", [64, 4096, 4096, 4096, 192], [v["comparisons"] for v in p])
    fields("blind", p[0]["fallback"], ties=[FE, SE], choice=FE, regret=[40, 30, 0])
    check("minimum", [{"kind": "isolate_late"}], c["least_informative"])
    check("least_classes", 2, c["least_classes"])
    fields("useful", p[3], buy=True, worst_regret=0, gross_gain=fraction(490, 20))
    low, high = p[3]["classes"]
    fields(
        "ordinary",
        low,
        choice=SE,
        state_weights=[10, 3, 0],
        rule={"if_reported": "submit_now", "if_missing": "defer_once"},
    )
    fields("warning", high, choice=FE, state_weights=[0, 0, 7], submitted_ms=[0, 0, 0])
    prompt = {"mask": 6, "encoding": 0}
    for j, expected in enumerate(
        [
            BLIND,
            [instruction("ordinary", FE), instruction("warning", prompt)],
            [instruction("ordinary", FE), instruction("warning", SE)],
            BUY,
            [instruction("green", prompt), instruction("amber", SE), instruction("red", FE)],
        ]
    ):
        check(f"partition.{j}.recommendation", expected, p[j]["recommendation"])
    check("grid", 11, len(c["late_mass"]))
    for k, row in enumerate(c["late_mass"]):
        fields(f"delay.{k}", row, weights=[10, 10 - k, k], value=fraction(max(800, 1500 - 100 * k), 20))
        fields(
            f"delay.{k}",
            row["optimum"],
            choice=SE if k < 7 else FE,
            ties=[FE, SE] if k == 7 else [SE if k < 7 else FE],
        )
    for (q, score), quote in zip(SCORES.items(), c["warnings"], strict=True):
        fields(
            f"accuracy.{q}",
            quote["result"],
            value=fraction(score, 400),
            gross_gain=fraction(score - 16000, 400),
            net_gain=fraction(10 * (score - 22000), 4000),
            buy=score > 22000,
            fee_ceiling=fraction(10 * (score - 16000), 4000),
            recommendation=BUY if score > 22000 else BLIND,
        )
    return {
        "values": [v["value"] for v in p],
        "blind": p[0]["fallback"],
        "classes": p[3]["classes"],
        "first_switch": c["switches"][0],
        "noisy": c["warnings"][3]["result"],
    }


def validate(case, report, expected):
    fields(
        "report",
        report,
        schema="frr.shortline-report-warning/v1",
        source_sha256=PIN,
        scope="evaluator_only",
        reality="no-claim",
        unit="synthetic_utility",
        bits={"F": 1, "S": 2, "E": 4, "L": 8},
        tie_break=["least_worst_regret", "mask", "encoding"],
        envelope=[80, 70, 40],
        purchase_ms=-1,
        order=["signal_delivery", "investment", "opening_stock", "submission"],
    )
    check("policies", expected, report["policies"])
    if case == "calibration":
        return calibration(report["calibration"])
    check("study", request(case), report["study"])
    result = report["result"]
    if case in UNAVAILABLE:
        fields(
            case,
            result,
            status="unavailable",
            reason=UNAVAILABLE[case],
            buy=False,
            value=fraction(800, 20),
            recommendation=BLIND,
        )
        fields(case + ".fallback", result["fallback"], choice=FE, ties=[FE, SE])
        check(case + ".no_signal", False, "classes" in result)
    elif case == "support":
        check(
            case,
            {
                "status": "support_only",
                "criterion": "worst_regret",
                "recommendation": BLIND,
                "fallback": {"choice": FE, "worst_regret": 40, "ties": [FE]},
            },
            result,
        )
    elif case == "truncated":
        check(case, {"status": "unresolved", "reason": "incomplete_coverage", "required": 4096}, result)
    elif case == "unpriced":
        check(case, {"status": "unresolved", "reason": "unpriced_branch"}, result)
    elif case == "zero-late":
        fields(case, result, value=fraction(1500, 20), buy=False, recommendation=[instruction("none", SE)])
        fields("zero", result["classes"][1], mass=0, ties=[], choice=None)
    elif case == "metered":
        fields(
            case,
            result,
            value=fraction(22860, 400),
            fee=fraction(138 * 400, 4000),
            net_gain=fraction(13400, 4000),
            buy=True,
            recommendation=BUY,
        )
        fields(case + ".warning", result["classes"][1], state_weights=[20, 6, 112], mass=138)
    else:
        score = 22860 if case == "asymmetric" else 21880
        price = 147 if case == "break-even" else 146
        delay = 2 if case == "latency" else 0
        net = 10 * (score - 16000) - 400 * (price + delay)
        fields(
            case,
            result,
            status="compared",
            value=fraction(score, 400),
            fee=fraction(400 * price, 4000),
            net_gain=fraction(net, 4000),
            buy=net > 0,
            chosen_value=fraction(160000 + max(net, 0), 4000),
            recommendation=BUY if net > 0 else BLIND,
        )
    return result


def mutant(name):
    case, _ = MUTANTS[name]
    report = load(case + "-runs/report.stdout")
    expected = policies(load("baseline-runs/report.stdout"))
    return detect(name, report, expected)


def detect(name, report, expected):
    case, target = MUTANTS[name]
    validate(case, report, expected)
    changed = deepcopy(report)
    c = changed.get("calibration")
    if name == "drop-tie":
        c["partitions"][0]["result"]["fallback"]["ties"].pop()
    elif name == "round-net":
        c["warnings"][3]["result"]["buy"] = True
    elif name == "wrong-bit":
        c["least_informative"][0]["kind"] = "isolate_next"
    elif name == "switch":
        c["late_mass"][8]["optimum"]["choice"] = SE
    elif name == "late-driver":
        c["partitions"][3]["driver"]["delivered_ms"] = 1
    elif name == "wrong-partition":
        c["partitions"][3]["driver"]["forecast"]["kind"] = "isolate_next"
    elif name == "unlicensed":
        c["warnings"][3]["study"]["driver"]["licensed"] = False
    elif name == "law-stripped":
        c["warnings"][3]["study"]["law"] = None
    elif name == "support-regret":
        c["support_only"]["worst_regret"] = 0
    elif name == "missing-switch-tie":
        c["switches"][0]["optimum"]["ties"].pop()
    elif name in ("future", "ignore-fee"):
        changed["result"]["buy"] = True
    elif name == "invent-law":
        changed["result"]["value"] = fraction(120, 3)
    elif name == "early-101":
        changed["policies"][26]["submitted_ms"][2] = 0
    elif name == "free-look":
        changed["result"]["recommendation"][0]["signal"] = "warning"
    elif name == "leak":
        changed["result"]["recommendation"][0]["lag_ms"] = 0
    elif name == "flat-fee":
        changed["result"]["fee"]["numerator"] = 400 * 400
    check("activation", True, sha(encode(changed)) != sha(encode(report)))
    try:
        validate(case, changed, expected)
    except Mismatch as e:
        check("detector", target, e.record["field"])
        if PLANT == name:
            raise
        return {"activated": True, "detector": target, "first_divergence": e.record}
    raise Mismatch("unexpected_pass", target, "accepted")


def expectation(name):
    return {"exit": 2 if name in REFUSALS else 0, "detector": MUTANTS.get(name, (None, None))[1]}


def replay(binary, binary_sha256, name, prior, read_bytes=Path.read_bytes):
    """Rebuild each request from its declared case before opening the saved streams."""
    fields(
        name,
        prior,
        case_id=name,
        ok=True,
        first_mismatch=None,
        binary_sha256=binary_sha256,
        expected=expectation(name),
    )
    if name in MUTANTS:
        fields(name, prior, inputs={}, runs=[])
        fields(name, prior["observed"], activated=True, detector=MUTANTS[name][1])
        check(name + ".observed", mutant(name), prior["observed"])
        return

    check(name + ".runs", 1, len(prior["runs"]))
    attempt = prior["runs"][0]
    root = Path(name + "-runs")
    scenario = root / "source.json"
    stdout, stderr = root / "report.stdout", root / "report.stderr"
    command = "compare-car-orders" if name == "baseline" else "report-warning"
    fields(
        name,
        attempt,
        command=[str(binary), command, "--scenario", str(scenario)],
        stdout=str(stdout),
        stderr=str(stderr),
        raw_exit=expectation(name)["exit"],
    )
    elapsed = attempt["elapsed_ns"]
    check(name + ".duration", True, type(elapsed) is int and elapsed > 0)
    digest = sha(source(name))
    check(name + ".inputs", {str(scenario): digest}, prior["inputs"])
    check(name + ".scenario", digest, sha(read_bytes(scenario)))
    raw, diagnostic = read_bytes(stdout), read_bytes(stderr)
    fields(name, attempt, stdout_sha256=sha(raw), stderr_sha256=sha(diagnostic))
    actual = verify(name, attempt["raw_exit"], raw, diagnostic.decode())
    check(name + ".observed", actual, prior["observed"])


def produce(binary, step, log, prior):
    if step in MUTANTS:
        return mutant(step)
    if step == "coverage":
        check("coverage.roster", list(STEPS[:-1]), [p["case_id"] for p in prior])
        done = []
        for name, entry in zip(STEPS[:-1], prior, strict=True):
            replay(binary, log["binary_sha256"], name, entry)
            done.append(entry)
            check(name + ".counts", counts(name, done), entry["counts"])
        fields(
            "coverage",
            done[-1]["counts"],
            native_children=2 + len(CUSTOM),
            raw_exit_2=len(REFUSALS),
            refusals=len(REFUSALS),
            activated=len(MUTANTS),
        )
        return {
            "cases": len(STEPS),
            "native": 2 + len(CUSTOM),
            "refusals": len(REFUSALS),
            "activated": len(MUTANTS),
        }
    ex = Execution(binary, log)
    command = "compare-car-orders" if step == "baseline" else "report-warning"
    code, raw, err = ex.invoke("report", [command, "--scenario", ex.save("source", source(step))])
    return verify(step, code, raw, err)


def verify(step, code, raw, err):
    if step in REFUSALS:
        check("refused", 2, code)
        check("unpublished", 0, len(raw))
        check("diagnostic", f"report-warning: {REFUSALS[step]}\n", err)
        return {"refused": REFUSALS[step]}
    check("native", [0, ""], [code, err])
    report = decode(raw)
    if step == "baseline":
        table = policies(report)
        return {
            "encodings": len(table),
            "trajectories": len(table) * 3,
            "reliable": table[20],
            "staged": table[26],
        }
    return validate(step, report, policies(load("baseline-runs/report.stdout")))


def source(name):
    return encode(request(name)) if name in CUSTOM else fixture()


def plan(predicate):
    if PLANT and PLANT not in MUTANTS:
        raise ValueError("unknown warning plant")
    return {
        "bead": "BDX-0062",
        "byte_budget": 8 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "source_sha256": PIN,
            "policies": 64,
            "states": 3,
            "native": 2 + len(CUSTOM),
            "partitions": list(VALUES),
            "noise": list(SCORES),
            "refusals": REFUSALS,
            "mutants": MUTANTS,
            "studies": {case: sha(source(case)) for case in CUSTOM},
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "fixture_id": PIN,
                "required": True,
                "predicate": predicate,
                "record": ["case_id", "expected", "observed", "inputs", "runs", "first_mismatch", "counts"],
            }
            for n in STEPS
        ],
    }


def previous(name):
    """Only a structurally readable attempt may contribute to a prefix count."""
    entry = load(name + ".json")
    check(name + ".record", True, isinstance(entry, dict))
    check(name + ".case_id", name, entry["case_id"])
    check(name + ".ok", True, isinstance(entry["ok"], bool))
    fault = entry["first_mismatch"]
    check(name + ".first_mismatch", True, fault is None or isinstance(fault, dict))
    runs = entry["runs"]
    check(name + ".runs", True, isinstance(runs, list) and all(isinstance(r, dict) for r in runs))
    return entry


def exited(run, expected):
    return type(run.get("raw_exit")) is int and run["raw_exit"] == expected


def confirmed_refusal(entry):
    case = entry["case_id"]
    return (
        case in REFUSALS
        and entry["ok"] is True
        and entry["first_mismatch"] is None
        and entry.get("observed") == {"refused": REFUSALS[case]}
        and len(entry["runs"]) == 1
        and exited(entry["runs"][0], 2)
    )


def counts(step, done):
    index = STEPS.index(step)
    runs = [r for entry in done for r in entry["runs"]]
    passed = sum(p["ok"] is True for p in done)
    return {
        "enrolled": len(STEPS),
        "executed": len(done),
        "passed": passed,
        "failed": len(done) - passed,
        "native_children": len(runs),
        "raw_exit_2": sum(exited(r, 2) for r in runs),
        "refusals": sum(confirmed_refusal(p) for p in done),
        "unexpected_pass": sum(
            (p["first_mismatch"] or {}).get("field") == "unexpected_pass"
            or (p["case_id"] in REFUSALS and any(exited(r, 0) for r in p["runs"]))
            for p in done
        ),
        "activated": sum(p["ok"] is True and p["case_id"] in MUTANTS for p in done),
        "skipped": 0,
        "missing": index + 1 - len(done),
        "unexecuted": len(STEPS) - index - 1,
    }


def run(binary, step):
    log = {
        "case_id": step,
        "inputs": {},
        "runs": [],
        "expected": expectation(step),
        "binary_sha256": digest_file(binary),
        "observed": None,
        "first_mismatch": None,
        "ok": False,
    }
    prior = []
    failure_exit = 2
    try:
        for key in STEPS[: STEPS.index(step)]:
            if Path(key + ".json").is_file():
                prior.append(previous(key))
        log["observed"] = produce(binary, step, log, prior)
        log["ok"] = True
    except (Mismatch, Divergence) as e:
        log["first_mismatch"] = e.record
        print(f"{step}: {e}", file=sys.stderr)
    except (ValueError, TypeError, IndexError, KeyError) as e:
        log["first_mismatch"] = {"field": "schema", "error": str(e)}
        print(f"{step}: {e}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as e:
        log["first_mismatch"] = {"field": "infrastructure", "error": str(e)}
        print(f"{step}: {e}", file=sys.stderr)
        failure_exit = 3
    log["counts"] = counts(step, [*prior, log])
    write(step + ".json", encode(log) + b"\n")
    return 0 if log["ok"] else failure_exit


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "plan":
        print(encode(plan(sys.argv[2])).decode())
        return 0
    if len(sys.argv) == 4 and sys.argv[1] == "step" and sys.argv[3] in STEPS:
        return run(executable(sys.argv[2]), sys.argv[3])
    print("usage: report_warning.py plan PREDICATE | step /path/to/xtask STEP", file=sys.stderr)
    return 4


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (argparse.ArgumentTypeError, OSError, subprocess.SubprocessError, ValueError) as e:
        print(f"warning setup: {e}", file=sys.stderr)
        sys.exit(3)
