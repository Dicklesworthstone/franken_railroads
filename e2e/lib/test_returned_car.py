"""Run each BDX-0043 detector on a passing native observation, then on one damaged copy."""
from copy import deepcopy

from freight_checks import Mismatch, check, encode, sha
from returned_history import SHIP, event


SPOT_FAULTS = {"early-train-id": 35_493_367, "early-setout": 35_553_367, "hidden-setout": 35_553_368}


def customer_spot_visibility(name, r):
    car = next(c for c in r["unloading"]["cars"] if c["car"] == "2")
    if name == "early-train-id":
        car["train"] = "4"
        return "first.2.train"
    car["setout_event"] = event(35_553_367, 5, 2, 4, 22) if name == "early-setout" else None
    return "first.2.setout"


def late_report_is_binding(name, r):
    if name == "future-release":
        # The real late report exists at end of day. The decision could not have seen it.
        v = r["returned"]
        v["release_event"] = next(c["reported_event"] for c in r["unloading"]["cars"] if c["car"] == "1")
        return "return.delivered"
    events = r["commercial"]["events"]
    events.remove(next(e for e in events if e["message"].get("ack", {}).get("request") == 82))
    return "demand.requests.length"


def recompute_by_release(name, r):
    book = r["commercial"]
    if name == "duplicate-earning":
        charges = book["charges"]
        row = deepcopy(next(c for c in charges if c["leg"] == "1:17:8:1:linehaul"))
        row["charge"] = next(i for i in range(1, len(charges)+2) if all(c["charge"] != i for c in charges))
        row["leg"] += ":again"
        charges.append(row)
        return "billing.once"
    if name == "erased-pay":
        charges = book["crew_pay"]["charges"]
        leg = "crew:601:51:1:start"
        charges.remove(next(q for q in charges if q["leg"] == leg))
        return "crew.paid."+leg
    if name == "changed-cash":
        leg = "1:17:8:1:linehaul"
        items = book["management"]["periods"][1]["open_items"]
        next(q for q in items if q["leg"] == leg)["cash_applied_cents"] += 1
        return "period."+leg+".cash_applied_cents"
    rows = r["returned"]["orders"]
    rows.remove(next(o for o in rows if o["order"] == "82"))
    return "return.orders.length"


def one_physical_car(name, r):
    if name == "overlap":
        r["returned"]["location"]["train"] = "61"
        return "custody.return.keys.length"
    if name == "reset-stock":
        tank = next(t for t in r["fuel"]["tanks"] if t["locomotive"] == "501")
        tank["millilitres"] = "100003"
        return "tank.501.millilitres"
    next(q for q in r["unloading"]["cars"] if q["car"] == "1")["shipment"] = str(SHIP[81])
    return "first.1.shipment"


def resumption_is_identical(_name, r):
    # Only exchange two events. All account balances and even the asserted digest stay fixed.
    rows = r["events"]
    rows[0], rows[1] = rows[1], rows[0]
    return "resume.events[0].at_ms"


MUTANTS = {**dict.fromkeys(SPOT_FAULTS, customer_spot_visibility),
           "future-release": late_report_is_binding, "missing-order": late_report_is_binding,
           "duplicate-earning": recompute_by_release, "erased-backlog": recompute_by_release,
           "erased-pay": recompute_by_release, "changed-cash": recompute_by_release,
           "overlap": one_physical_car, "reset-stock": one_physical_car,
           "shipment": one_physical_car, "reordered": resumption_is_identical}


def activate(name, report, verify, propagate=False):
    verify(report)
    damaged = deepcopy(report)
    test = MUTANTS[name]
    where = test(name, damaged)
    control, planted = sha(encode(report)), sha(encode(damaged))
    check("plant.activated", True, control != planted)
    try:
        verify(damaged)
    except Mismatch as error:
        check("plant.assertion", where, error.record["field"])
        if propagate:
            raise
        return dict(test=test.__name__, control=control, planted=planted, detector=where,
                    mismatch=error.record, activated=True)
    raise Mismatch("unexpected_pass", where, "accepted")
