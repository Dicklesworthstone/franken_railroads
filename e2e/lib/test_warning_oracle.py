"""Named BDX-0063 controls. Every case starts from a real native grid on stdin."""

import sys
from copy import deepcopy
from functools import partial
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from order_oracle import Divergence, arm_bytes, decode, encode, same, sha
from warning_oracle import (
    ACCURACY,
    KEY,
    LAW,
    PARTITIONS,
    Roster,
    channel,
    check_history,
    compare,
    expand,
    fraction,
    offer,
    search,
    stock,
    trace,
)


def reject(check, where, operation):
    try:
        operation()
    except Divergence as error:
        same(
            "detector",
            "first divergence",
            [check, where],
            [error.record["check"], error.record["where"]],
        )
        return error.record
    raise Divergence("unexpected_pass", where, check, "accepted")


def blind_policy_pair(roster):
    s = offer()
    policy = compare(roster, s)[0]["recommendation"]
    same("control", "precommit masks", [6, 5], [r["mask"] for r in policy])
    original = expand(s, policy)
    check_history(s, policy, original)
    bad = deepcopy(original)
    bad["ordinary", 1]["events"][1]["mask"] = 5
    bad["ordinary", 1]["receipt"] = KEY[1, 0, 5]
    error = reject(
        "investment", "ordinary.1.mask", lambda: check_history(s, policy, bad)
    )
    return {"control": policy, "first_divergence": error}


def binary_rule_counts(roster):
    checks = []
    for kind, expected in zip(PARTITIONS, [800, 1200, 890, 1290, 1290], strict=True):
        signal = channel(kind)
        result = search(roster, signal)
        same("enumeration", kind, 64 ** len(signal), result["visited"])
        same("totals", kind, fraction(expected, 20), result["value"])
        same(
            "permutation", kind, result, search(roster, signal, order=range(63, -1, -1))
        )
        checks.append(
            {
                k: result[k]
                for k in ("visited", "encoded_ties", "distinct_ties", "value")
            }
        )
    same(
        "equivalence",
        "blind",
        [3, 2],
        [checks[0]["encoded_ties"], checks[0]["distinct_ties"]],
    )
    same("bound", "state maxima", [80, 70, 40], roster.envelope)
    merged = sorted({roster.canonical(i) for i in range(64)})
    same("control", "distinct policies", 48, len(merged))
    failure = reject(
        "enumeration",
        "visited",
        lambda: search(roster, channel("isolate_late"), order=merged),
    )
    return {
        "partitions": checks,
        "visited": sum(c["visited"] for c in checks),
        "first_divergence": failure,
    }


def split_invariance(roster):
    split = ((2, 3), (0, 10), (1, 3), (2, 4))
    for kind in PARTITIONS:
        signal = channel(kind)
        same("split", kind, search(roster, signal), search(roster, signal, split))
    unequal = channel("late_warning", 16, 18)
    whole = search(roster, unequal)
    same("split", "asymmetric", whole, search(roster, unequal, split))
    same("split", "asymmetric score", fraction(22860, 400), whole["value"])
    dropped = search(roster, unequal, split[:-1])
    failure = reject(
        "split",
        "weight.numerator",
        lambda: same("split", "weight", whole["value"], dropped["value"]),
    )
    return {
        "before": list(LAW),
        "split": split,
        "preserved_partitions": len(PARTITIONS),
        "noisy": whole["value"],
        "first_divergence": failure,
    }


def accuracy_endpoints(roster):
    observed = []
    for q, value in zip(
        ACCURACY, [16000, 17960, 20900, 21880, 23840, 24820, 25800], strict=True
    ):
        result, witness = compare(roster, offer(rates=(q, q), fees=(150, 150)))
        same("accuracy", str(q), fraction(value, 400), result["value"])
        same("gain", str(q), fraction(value - 16000, 400), result["gross_gain"])
        same("paid", str(q), value > 22000, result["buy"])
        same("pairs", str(q), 4096, witness["visited"])
        observed.append({"q": q, "gross": result["gross_gain"], "buy": result["buy"]})
    for tenths in (146, 147, 148):
        result = compare(roster, offer(rates=(16, 16), fees=(tenths, tenths)))[0]
        same("strict_price", str(tenths), tenths < 147, result["buy"])
    same(
        "late",
        "retroactive purchase",
        "too_late",
        compare(roster, offer(delivered_ms=0))[0]["reason"],
    )
    coin = search(roster, channel("late_warning", 10, 10))
    leaked = search(roster, channel("late_warning", 20, 20))
    failure = reject(
        "accuracy",
        "coin.numerator",
        lambda: same("accuracy", "coin", coin["value"], leaked["value"]),
    )
    # Under (10, 3, 7), S+E versus F+E adds 10*40 + 3*30 on the two
    # earlier states and loses 7*70 on the late one. These offset exactly.
    # Conditioning gives opposite signed differences in the two cells.
    # Exhaust all policies to check that no third rule beats this envelope,
    # including when swapping the meanings of the two signals is profitable.
    same("accuracy", "fixed F+E", [40, 40, 40], roster.rows[4 * 5]["payoff"])
    same("accuracy", "adaptive S+E", [80, 70, -30], roster.rows[4 * 6 + 2]["payoff"])
    visited = uninformative = 0
    for sensitivity in range(21):
        for specificity in range(21):
            label = f"{sensitivity}/{specificity}"
            delta = sensitivity + specificity - 20
            study = offer(rates=(sensitivity, specificity))
            result, witness = compare(roster, study)
            same("pairs", label, 4096, witness["visited"])
            same("gain", label, fraction(490 * abs(delta), 400), result["gross_gain"])
            same(
                "value", label, fraction(16000 + 490 * abs(delta), 400), result["value"]
            )
            same("bound", label, fraction(1290, 20), result["full_information"])
            same("purchase", label, delta != 0, result["buy"])
            masks = [6, 5] if delta > 0 else [5, 6] if delta < 0 else [5]
            same(
                "purchase",
                label + ".masks",
                masks,
                [p["mask"] for p in result["recommendation"]],
            )
            visited += witness["visited"]
            uninformative += delta == 0
    same("pairs", "rate grid", [441 * 4096, 21], [visited, uninformative])
    return {
        "accuracy": observed,
        "fee_boundary_tenths": 147,
        "first_divergence": failure,
        "rate_pairs": visited // 4096,
        "visited": visited,
        "uninformative": uninformative,
    }


def zero_mass_state(roster):
    s = offer(law=(10, 10, 0), fees=(0, None))
    result, witness = compare(roster, s)
    empty = result["classes"][1]
    same(
        "support",
        "empty",
        [0, None, []],
        [empty["mass"], empty["choice"], empty["ties"]],
    )
    same("value", "unsupported late state", fraction(1500, 20), result["value"])
    same("action", "never buy", False, result["buy"])
    same("support", "empty action", 1, len(witness["instructions"]))
    changed, weighted = compare(roster, offer(law=(10, 10, 1), fees=(0, None)))
    same(
        "charge",
        "reachable",
        {"status": "unresolved", "reason": "unpriced_branch"},
        changed,
    )
    failure = reject(
        "support",
        "late mass",
        lambda: same(
            "support", "late mass", empty["mass"], weighted["classes"][1]["mass"]
        ),
    )
    unsupported = compare(roster, offer(law=None))[0]
    same(
        "support",
        "unknown prior",
        [40, False],
        [unsupported["fallback"]["worst_regret"], "value" in unsupported],
    )
    return {
        "unreachable": empty,
        "unsupported": unsupported,
        "added_mass": changed,
        "first_divergence": failure,
    }


def receipt_misbinding(roster):
    key, other = KEY[0, 0, 5], KEY[0, 0, 9]
    raw = arm_bytes(key)
    correct = roster.books[key]["report"]
    substitute = roster.books[other]["report"]
    same(
        "control",
        "fills",
        [3, 3],
        [correct["assigned_cars"], substitute["assigned_cars"]],
    )
    roster.bind(key, raw, correct)
    roster.bind(other, arm_bytes(other), substitute)
    failure = reject(
        "binding", key + ".input_digest", lambda: roster.bind(key, raw, substitute)
    )
    return {"arms": [key, other], "filled": 3, "first_divergence": failure}


def exhaustion_is_unresolved(roster):
    signal = channel("isolate_late")
    complete = search(roster, signal, budget=4096)
    short = search(roster, signal, budget=4095)
    same("control", "entire search", fraction(1290, 20), complete["value"])
    same(
        "budget",
        "last pair",
        {"status": "unresolved", "visited": 4095, "required": 4096},
        short,
    )
    failure = reject(
        "budget",
        "publication",
        lambda: same("budget", "publication", complete["status"], short["status"]),
    )
    return {
        "complete": complete["visited"],
        "partial": short,
        "first_divergence": failure,
    }


def future_stock(roster):
    s = offer(rates=(16, 16))
    policy = compare(roster, s)[0]["recommendation"]
    original = expand(s, policy)
    check_history(s, policy, original)
    first, second = (original["ordinary", lag]["events"] for lag in [1, 2])
    same("twins", "delivered histories", first, second)
    same(
        "twins",
        "future",
        ["yard2", "unreported"],
        [stock(6, lag, 1)["car_3"] for lag in (1, 2)],
    )
    bad = deepcopy(original)
    bad["ordinary", 2]["events"][3]["action"] = "submit_now"
    future = reject(
        "submission", "ordinary.2.action", lambda: check_history(s, policy, bad)
    )
    leaked = deepcopy(original)
    leaked["ordinary", 2]["events"][2]["lag"] = 2
    leak = reject(
        "opening_stock",
        "ordinary.2.keys.length",
        lambda: check_history(s, policy, leaked),
    )
    return {
        "history_sha256": sha(encode(first)),
        "first_divergence": future,
        "leak": leak,
    }


def event_order(roster):
    s = offer()
    policy = compare(roster, s)[0]["recommendation"]
    paths = expand(s, policy)
    check_history(s, policy, paths)
    row = paths["ordinary", 0]["events"]
    row[0], row[1] = row[1], row[0]
    failure = reject(
        "signal_delivery",
        "ordinary.0.keys.length",
        lambda: check_history(s, policy, paths),
    )
    return {"control": trace(policy[0], 0), "first_divergence": failure}


def branch_binding(log, verify):
    """Keep stream digests intact while altering calls or their interpretation."""
    verify(log)
    same("control", "offered branches", 54, len(log["runs"]))
    failures = {}
    for fault, where in (
        ("duplicate", "53.command[3]"),
        ("swap_inputs", "0.command[3]"),
        ("wrong_command", "0.command[1]"),
        ("swap_outputs", "0.stdout"),
        ("reverse", "0.command[3]"),
        ("missing_time", "0.duration"),
        ("zero_time", "0.duration"),
        ("boolean_time", "0.duration"),
        ("switch_advice", "observed.blind.advisory[0].rule.if_reported"),
        ("raise_gain", "observed.blind.gross.numerator"),
        ("swap_receipt", "observed.blind.offered_branches[0].book"),
    ):
        changed = deepcopy(log)
        runs = changed["runs"]
        first, last = runs[0]["command"], runs[-1]["command"]
        if fault == "duplicate":
            runs[-1] = runs[0]
        elif fault == "swap_inputs":
            first[-1], last[-1] = last[-1], first[-1]
        elif fault == "wrong_command":
            first[1] = "report-warning"
        elif fault == "swap_outputs":
            for field in ("stdout", "stdout_sha256"):
                runs[0][field], runs[1][field] = runs[1][field], runs[0][field]
        elif fault == "reverse":
            runs.reverse()
        elif fault == "missing_time":
            runs[0].pop("elapsed_ns")
        elif fault == "zero_time":
            runs[0]["elapsed_ns"] = 0
        elif fault == "boolean_time":
            runs[0]["elapsed_ns"] = True
        elif fault == "switch_advice":
            changed["observed"]["blind"]["advisory"][0]["rule"]["if_reported"] = (
                "defer_once"
            )
        elif fault == "raise_gain":
            changed["observed"]["blind"]["gross"]["numerator"] += 1
        else:
            branches = changed["observed"]["blind"]["offered_branches"]
            branches[0]["book"] = branches[1]["book"]
        failures[fault] = reject(
            "binding", "fresh-branches." + where, partial(verify, changed)
        )
    return {
        "control": len(log["runs"]),
        "rejected": failures,
        "first_divergence": failures["duplicate"],
    }


CASES = {
    fn.__name__: fn
    for fn in (
        blind_policy_pair,
        binary_rule_counts,
        split_invariance,
        accuracy_endpoints,
        zero_mass_state,
        receipt_misbinding,
        exhaustion_is_unresolved,
        future_stock,
        event_order,
    )
}


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in (*CASES, "all"):
        sys.exit("usage: test_warning_oracle.py CASE < native-grid.json")
    checked = Roster(decode(sys.stdin.buffer.read()))
    selected = CASES if sys.argv[1] == "all" else {sys.argv[1]: CASES[sys.argv[1]]}
    for name, fn in selected.items():
        print(encode({"test": name, "observed": fn(checked)}).decode())
