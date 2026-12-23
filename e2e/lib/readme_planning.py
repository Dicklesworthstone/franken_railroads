"""Check promised service from authored orders, inventory, capacities and clocks."""
from itertools import combinations, product

from freight_checks import check, fields, unique


def shortfall_is_visible(source, report):
    fields("orders", report, schema="frr.car-orders/v1", unique_order_count=3, status="planned",
           requested_cars=3, assigned_cars=2, unfilled_cars=1)
    first, second = report["batches"]
    check("decision.ms", [0, 120000], [first["at_ms"], second["at_ms"]])
    a, b, waiting = first["orders"]
    repeated, c = second["orders"]
    check("retry.retains_commit", dict(a, replayed=True), repeated)
    check("retry.distinct_orders", [a, b, c], report["orders"])
    fields("awaiting", waiting, order="102", status="awaiting_report", evaluated_at_ms=0, reported_ms=120000)
    check("awaiting.no_decision", [], sorted({"assigned_cars", "assignments", "unfilled_cars"}.intersection(waiting)))
    fields("short", b, order="101", unfilled_cars=1, assignments=[])
    fields("blocked", unique(b["rejected"], "car", "101")["3"], reason="empty_capacity")
    stock = unique(source["inventory"], "car", "inventory")
    fields("repair", unique(a["rejected"], "car", "100")["1"], reason="mechanical",
           disposition=stock["1"]["mechanical"])
    fields("repair", stock["1"], mechanical="repair_only")
    for row in [a, b]:
        fields("early", unique(row["rejected"], "car", row["order"])["4"],
               reason="report_unavailable", reported_ms=120000)
    for row, offer, car, arrival in [(a, 0, "2", 6000000), (c, 2, "4", 9600000)]:
        request = source["batches"][0]["orders"][offer]
        fields("order", row, order=str(request["id"]), assigned_cars=1, unfilled_cars=0,
               evaluated_at_ms=request["reported_ms"], status="planned")
        (move,) = row["assignments"]
        check("eligibility.car", car, move["car"])
        check("eligibility.report_ms", True, stock[car]["reported_ms"] <= row["evaluated_at_ms"])
        fields("loading", move, loading_start_ms=request["window_start_ms"],
               loaded_ready_ms=request["window_start_ms"] + request["loading_ms"])
        if car == "2":
            fields("supply", move["empty"], delivery_ms=1800000)
            check("feeder", "empty-feeder", move["empty"]["legs"][0]["name"])
        else:
            check("local", None, move["empty"])
        leg = move["loaded"]["legs"][0]
        check("boarding", True, move["loaded_ready_ms"] < leg["cutoff_ms"])
        check("sale.not_execution", False, "actual_delivery_ms" in row)
        check("delivery.ms", [arrival] * 2, [move["loaded"]["delivery_ms"], leg["arrive_ms"]])
    check("one_debit_per_service", [1, 1, 1], [e["booked_cars"] for e in report["utilization"]])
    return dict(planned=2, unfilled=1, first_legal_report_ms=c["evaluated_at_ms"])


def fulfill(source, report):
    fields("offer", report, status="planned", currency="USD", accepted_orders=2,
           assigned_cars=2, unfilled_cars=1, initial_cars=3)
    release, accepted, first, retry, last, refused = report["commercial_decisions"]
    quote = source["messages"][0]["action"]
    fields("price", release, per_car_cents=str(quote["rate_card"]["linehaul"]["cents"]), status="released")
    fields("commit", accepted, status="accepted", cars_committed=3)
    check("price.usd_cent", "125000", release["per_car_cents"])
    fields("exhausted", refused, status="refused", reason="capacity_declined")
    check("acknowledgement", dict(first, repeated=True, sequence=retry["sequence"], at_ms=retry["at_ms"]), retry)
    for ack, supply in zip((first, last), report["assignments"], strict=True):
        check("offer_expired_order_allowed", True, quote["terms"]["valid"]["end"] < ack["at_ms"]
              < accepted["order_window"]["end"])
        fields("identity", supply, quote=release["quote"], order=ack["order"], shipment=ack["shipment"])
        check("conservation", supply["requested_cars"], len(supply["cars"]) + supply["unfilled_cars"])
        for car in supply["cars"]:
            check("supply.ms", source["planning_at_ms"] + car["bucket"] * source["bucket_ms"], car["planned_supply_ms"])
    check("cars", ["10", "20"], [r["car"] for r in report["assignments"][0]["cars"]])
    check("manifest", [["10", "20"]], [row["cars"] for row in report["movement_manifests"]])
    fields("late", report["assignments"][1], cars=[], shortfall_reason="no_bucket_in_horizon", unfilled_cars=1)
    check("left", [("30", 1)], [(c, j["yard"]) for j in report["closing_stock"] for c in j["cars"]])
    check("planning.cents", 1027, sum(map(int, report["cost_cents"].values())))
    check("planning.total_cents", "1027", report["total_planning_cost_cents"])
    return dict(planning_cents=report["total_planning_cost_cents"], distinct_shipments=len(report["assignments"]))


BOOKED = {
    "dispatch": [("21", 34800000, "junction-express"), ("22", 36600000, "mill-direct"),
                 ("23", None, "capacity_exhausted"), ("25", 29400000, "mill-local"), ("24", None, "no_itinerary")],
    "crews": [("21", 45000000, "valley-relief"), ("22", None, "crew_unavailable"), ("23", None, "no_itinerary")],
    "multistop": [("41", 33000000, "junction-terminal"), ("42", None, "capacity_exhausted"),
                  ("43", 30600000, "mill-junction")],
}


def dispatch(name, report):
    rows = report["bookings"]
    observed = [(b["car"], b.get("delivery_ms"), b["legs"][-1]["name"] if b["status"] == "booked"
                 else b["status"]) for b in rows]
    check("dispatch.outcomes_ms", BOOKED[name], observed)
    served = sum(b["status"] == "booked" for b in rows)
    fields("dispatch", report, status="completed", requested=len(rows), booked=served, unserved=len(rows)-served)
    for b in rows:
        if b["status"] == "booked":
            check("dispatch.arrival", b["legs"][-1]["arrive_ms"], b["delivery_ms"])
    used = report["utilization"]
    check("dispatch.capacity", True, all(r["booked_cars"] + r["available_cars"] == r["capacity_cars"]
                                        and r["available_cars"] >= 0 for r in used))
    if name == "crews":
        quarry, express, relief = report["crew_calls"]
        fields("quarry", quarry, engineer="101", conductor="102", status="staffed")
        fields("express", express, service="river-express", status="unstaffed")
        fields("relief", relief, status="staffed")
        check("express.overlap", True, quarry["report_ms"] <= express["call_ms"] < quarry["release_ms"])
        check("missing", ["river-express"], [x["service"] for x in rows[1]["required_calls"]])
    elif name == "multistop":
        check("section", [(0, 1), (1, 1)], [(r["from_stop"], r["booked_cars"]) for r in used])
    else:
        check("residual", [2, 1, 1], [r["booked_cars"] for r in used])
    return dict(booked=served, outcomes=observed)


def duty(source, report):
    fields("audit", report, scope="authored_synthetic_duty", status="violation")
    first, second = report["employees"]
    fields("off-duty", first, employee_serial=1, status="within_limits")
    check("waiting", [], first["report"]["violations"])
    fields("still_on_duty", second, employee_serial=2, status="violation")
    regime = source["regime"]
    limits = {"tour_duty": regime["max_tour_duty_ms"], "rolling_duty": regime["rolling"]["max_duty_ms"]}
    expected = [dict(clause=kind, at=limit+1, used_ms=limit+1, limit_ms=limit) for kind, limit in limits.items()]
    check("overrun.ms", expected, second["report"]["violations"])
    check("overrun.first", [7, 8], [r["at"] for r in expected])
    return dict(overruns=expected)


def equipment(source, report):
    low, high = report["routes"]
    load = max(y for _, y in source["cars"][1]["loaded_outline_mm"])
    heights = [max(y for _, y in s["clearance"]["free_outline_mm"]) for s in source["spans"][1:]]
    check("clearance.mm", [4400, 4650, 5300], [heights[0], load, heights[1]])
    fields("direct", low, status="refused", refusal_code="RC-410")
    fields("obstruction", low["issue"], reason="clearance_exceeded")
    fields("canopy", low["issue"]["span"], id=2)
    fields("vehicle", low["issue"]["vehicle"], car="102", consist_index=1)
    fields("bypass", high, status="admitted")
    for actual, proposed in zip(high["spans"], source["routes"][1]["passages"], strict=True):
        fields("bypass.span", actual, speed_mm_s=6000, occupied_ms=proposed["occupied_ms"])
        check("bypass.span.id", proposed["span"], actual["span"]["id"])
        check("bypass.speed_mm_s", True, proposed["speed_mm_s"] <= actual["conditions"][0]["speed_limit_mm_s"])
    return dict(load_mm=load, overheads_mm=heights)


def yard(source, report):
    fields("yard", report, status="overloaded")
    (conflict,) = report["conflicts"]
    (track,) = source["tracks"]
    _, reduced, restored = track["supply"]
    jobs = source["jobs"]
    start = max(reduced["from_ms"], *(j["from_ms"] for j in jobs))
    end = min(restored["from_ms"], *(j["to_ms"] for j in jobs))
    check("overlap.ms", (30600000, 32400000), (start, end))
    fields("conflict", conflict, track=track["id"], from_ms=start, to_ms=end, available_slots=1,
           required_slots=str(sum(j["slots"] for j in jobs)))
    check("participants", sorted(j["name"] for j in jobs), sorted(j["name"] for j in conflict["contributors"]))
    return dict(from_ms=start, to_ms=end, available_slots=conflict["available_slots"])


def tracks(source, report):
    fields("tracks", report, status="optimal", cost_unit=source["cost_unit"])
    fields("search", report["search"], complete=True)
    jobs = source["jobs"]
    check("co_storage", True, all(not t["co_storage"] for t in source["tracks"]))
    sizes = {b["id"]: b["length_mm"] for b in source["blocks"]}
    # The four classification jobs allow only exclusive storage. Enumerate
    # the small Cartesian product independently of the solver's pruning.
    legal = []
    for choices in product(*(j["options"] for j in jobs)):
        if any(a["track"] == b["track"] and max(x["from_ms"], y["from_ms"]) < min(x["to_ms"], y["to_ms"])
               for (x, a), (y, b) in combinations(zip(jobs, choices, strict=True), 2)):
            continue
        legal.append((sum(c["cost"] for c in choices), [c["track"] for c in choices]))
    value, chosen = min(legal)
    result = report["allocation"]
    check("best.points", (9, [2, 1, 1, 2]), (value, chosen))
    check("allocation", (value, chosen), (int(result["total_cost"]), [a["track"] for a in result["assignments"]]))
    for t in result["peak_length"]:
        peak = max(sizes[j["block"]] for j, n in zip(jobs, chosen, strict=True) if n == t["track"])
        check("track.peak_mm", peak, t["used_mm"])
        check("track.clearance", True, peak <= t["clear_mm"])
    return dict(total_points=value, tracks=chosen)


def recover(name, report):
    staffed = name == "recover-crews"
    replacement = "junction-evening" if staffed else "junction-recovery"
    due = 41400000 if staffed else 38400000
    fields("recovery", report, status="completed", scope="finite_timetable_planning", replacements=1,
           refused_reports=1, repeated_reports=1)
    first, second = report["active"]
    (old,) = report["history"]
    fields("original", old, car="20", planned_delivery_ms=34800000)
    fields("rebooked", first, car="20", built_at_ms=31200000, promised_delivery_ms=34800000,
           planned_delivery_ms=due, predicted_lateness_ms=str(due-34800000), promise=old["promise"])
    fields("prior", second, car="21", planned_delivery_ms=due)
    check("order", True, second["built_at_ms"] < first["built_at_ms"])
    check("service", [replacement] * 2, [a["legs"][-1]["name"] for a in (first, second)])
    fields("remaining", unique(report["utilization"], "service", "capacity")[replacement], booked_cars=2)
    if staffed:
        fields("missing", unique(report["crew_calls"], "service", "calls")["junction-recovery"], status="unstaffed")
    return dict(promised_ms=old["planned_delivery_ms"], predicted_ms=due)


def distribute(source, report):
    fields("empties", report, status="planned", currency="USD")
    fields("hoppers", report["cars"], initial=5, requested=7, delivered=5, unfilled=2, closing=0)
    moves = unique(report["movements"], "move_id", "use")
    short = unique(report["shortfalls"], "order_id", "unfilled")
    movement = sum(moves[str(m["id"])]["cars"]*m["move_minor_per_car"] for m in source["moves"])
    unmet = sum(short[str(o["id"])]["unfilled_cars"]*o["penalty_minor_per_unfilled_car"] for o in source["orders"])
    check("split", [(2, 3), (3, 2)], [(a["yard"]["id"], a["cars"]) for a in report["deliveries"]])
    check("cost.usd_cent", (600, 2000), (movement, unmet))
    fields("cost", report["cost_minor"], movement=str(movement), unfilled_orders=str(unmet), holding="0")
    check("cost.total", str(movement+unmet), report["total_cost_minor"])
    return dict(movement_cents=movement, shortage_cents=unmet)


def shared(source, report):
    fields("shared", report, status="planned", currency="USD", policy="ascending_priority_then_pool_id")
    totals = {str(m["id"]): [0, 0, 0] for m in source["shared_moves"]}
    cost = 0
    for pool, plan, expected in zip(source["pools"], report["pools"], [["11"], ["11", "12"]], strict=True):
        rates = {str(m["move_id"]): m["move_minor_per_car"] for m in pool["eligible_moves"]}
        check("pool.moves", expected, [r["move_id"] for r in plan["movements"]])
        fields("pool.cars", plan["cars"], delivered=len(expected), unfilled=0)
        for row in plan["movements"]:
            check("load.count", 1, row["cars"])
            cost += rates[row["move_id"]]
            load = totals[row["move_id"]]
            load[0] += 1
            load[1] += pool["car_length_mm"]
            load[2] += pool["car_gross_kg"]
    for used, limit in zip(report["shared_moves"], source["shared_moves"], strict=True):
        cars, length, kg = totals[used["move_id"]]
        fields("shared.load", used, cars=cars, length_mm=length, gross_kg=kg)
        check("shared.bounds", True, cars <= limit["capacity_cars"] and
              length <= limit["capacity_mm"] and kg <= limit["capacity_kg"])
    check("shared.cost_cents", (450, "450"), (cost, report["total_cost_minor"]))
    return dict(cost_cents=cost, loads=totals)


def check_plan(case, inputs, report):
    source, name = inputs["--scenario"], case.name
    if name != "duty":
        check("reality", "no-claim", report["reality"])
    if name in BOOKED:
        return dispatch(name, report)
    if name in ("recover", "recover-crews"):
        return recover(name, report)
    if name in ("trip", "weekday"):
        day = 7 if name == "weekday" else 0
        arrival = day * 86400000 + 34800000
        fields("trip", report, car="20", status="planned", planned_delivery_ms=arrival)
        a, b = report["legs"]
        fields("local", a, name="mill-local", handoff=15, to=2)
        fields("express", b, name="junction-express", arrive_ms=arrival)
        check("service.day", [day, day], [a["run"]["service_day"], b["run"]["service_day"]])
        return dict(day=day, arrival_ms=arrival)
    return {"orders": shortfall_is_visible, "fulfillment": fulfill, "duty": duty, "equipment": equipment,
            "yard": yard, "tracks": tracks, "empties": distribute, "shared": shared}[name](source, report)
