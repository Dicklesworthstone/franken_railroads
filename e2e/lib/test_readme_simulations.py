"""Executable negative controls for BDX-0053, also selected by FRR_README_PLANT.

A control first checks the unmodified document, argv or captured native
report. Only a rejection at the intended field counts as a detection.
"""

from copy import deepcopy
from dataclasses import replace

from freight_checks import Mismatch, check, decode
from readme_commands import BY_NAME, ROOT, inventory, validate
from readme_freight import compare, observed_not_planned
from readme_physical import roles_are_not_traces, snapshot_equivalence
from readme_planning import shortfall_is_visible
from readme_simulations import prepared, reference


def invocation_identity(plant):
    markdown = (ROOT/"README.md").read_text(encoding="utf-8")
    locations = inventory(markdown)
    if plant == "drop-occurrence":
        # Same fixture three times, different horizons and dependencies.
        key = "executed-cut"
        offset = 0
    elif plant == "drop-continuation":
        key = "equipped"
        offset = 1
    else:
        key = "through-central"
        offset = -1
    lines = markdown.splitlines(keepends=True)
    index = locations[key]-1+offset
    if plant == "drop-loop-day":
        lines[index] = lines[index].replace("central no-work", "central")
    else:
        lines.pop(index)
    return "invocation_identity."+key+".line-", inventory, markdown, "".join(lines)


def bounded_arguments(plant):
    case = BY_NAME["paused"]
    changed = list(case.args)
    if plant == "shell-operator":
        changed += ["&&", "echo", "injected"]
    else:
        changed[changed.index("--report")+1] = "../paused.json"
    return "bounded_arguments.argv", validate, case, replace(case, args=tuple(changed))


def order_mutation(plant):
    report = reference("orders")
    source = decode(prepared(BY_NAME["orders"].args[1]))
    bad = deepcopy(report)
    if plant == "double-retry":
        bad["unique_order_count"] += 1
        field = "orders.unique_order_count"
    elif plant == "early-car":
        # Alter both copies, so equality between two views cannot catch this.
        for order in (bad["orders"][2], bad["batches"][1]["orders"][1]):
            order["evaluated_at_ms"] -= 1
        field = "order.evaluated_at_ms"
    else:
        bad["unfilled_cars"] = 0
        field = "orders.unfilled_cars"
    return field, lambda x: shortfall_is_visible(source, x), report, bad


def snapshot_mutation(plant):
    stale = plant == "stale-checkpoint"
    case = BY_NAME["resumed" if stale else "limited"]
    report = reference(case.name)
    bad = deepcopy(report)
    if stale:
        bad["checkpoint_digest"] = reference("paused")["checkpoint_digest"]
        field = "snapshot_equivalence.restored.checkpoint_digest"
    else:
        bad["aggregate"] = reference("ensemble")["aggregate"]
        field = "cut.aggregate"
    return field, lambda x: snapshot_equivalence(case, x), report, bad


def service_mutation(plant):
    if plant == "planned-arrival":
        report = reference("physical")
        bad = deepcopy(report)
        row = bad["terminal_service"]["cars"][0]
        row["arrival_event"]["t"], row["promised_delivery_ms"] = (
            row["promised_delivery_ms"], row["arrival_event"]["t"])
        return "delivery.1.promised_delivery_ms", observed_not_planned, report, bad
    case = BY_NAME["extra-server"]
    inputs = {"--baseline": decode(prepared(case.args[1]))}
    report = reference(case.name)
    bad = deepcopy(report)
    bad["commercial"]["recognized_operating_cost_cents"]["candidate"] = "0"
    return ("comparison.recognized_operating_cost_cents.candidate",
            lambda x: compare(case, inputs, x), report, bad)


def role_mutation(plant):
    owner, trackage, report = (reference(k) for k in ("completed", "trackage", "haulage-meet"))
    bad = deepcopy(report)
    if plant == "same-trace-owner":
        bad["admission"]["legs"][0]["commercial_carrier"] = 1
        field = "roles.carriers"
    else:
        bad["checkpoint_digest"] = owner["checkpoint_digest"]
        field = "roles.checkpoint_digest"
    return field, lambda x: roles_are_not_traces(owner, trackage, x), report, bad


GROUPS = {
    "invocation_identity": (invocation_identity, ("drop-occurrence", "drop-continuation", "drop-loop-day")),
    "bounded_arguments": (bounded_arguments, ("shell-operator", "parent-output")),
    "shortfall_is_visible": (order_mutation, ("double-retry", "early-car", "erase-shortfall")),
    "snapshot_equivalence": (snapshot_mutation, ("stale-checkpoint", "successful-cancellation")),
    "observed_not_planned": (service_mutation, ("planned-arrival", "missing-is-zero")),
    "roles_are_not_traces": (role_mutation, ("same-trace-owner", "wrong-owner-checkpoint")),
}
NEGATIVE = {key: (name, fn) for name, (fn, plants) in GROUPS.items() for key in plants}


def exercise(plant, activate=False):
    name, build = NEGATIVE[plant]
    field, predicate, control, changed = build(plant)
    predicate(control)
    check("plant.activated."+plant, True, control != changed)
    try:
        predicate(changed)
    except Mismatch as error:
        where = error.record["field"]
        check("plant.field."+plant, True, where == field or where.startswith((field+".", field+"["))
              or (field.endswith("line-") and where.startswith(field)))
        if activate:
            raise
        return dict(test=name, plant=plant, clean=True, activated=True, rejected_at=where)
    raise Mismatch("unexpected_pass", field, "accepted")
