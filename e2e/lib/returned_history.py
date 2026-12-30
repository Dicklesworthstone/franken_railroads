"""BDX-0043. Hand schedule for the two-car mill example, independent of the planner."""
from freight_checks import check, fields, unique


DECIDE, CLOSE, DEPART, END = 47_000_000, 50_000_000, 57_600_000, 100_000_000
# Locomotive 501 turns for an hour after the return train's rear clear.
TURNAROUND = 3_600_000
SHIP = {8: 2879848715469461626, 81: 17611098368775468217, 82: 5784439901778870826}
# car, incoming setout, pickup, departure, rear clear, customer setout, report delay
INITIAL = [(1, 29_126_136, 30_000_001, 30_600_000, 31_893_367, 33_600_002, 11_899_996),
           (2, 30_026_136, 33_600_001, 34_200_000, 35_493_367, 35_553_367, 600_000)]
SERVICE = dict(section=1, service_day=0, symbol=21)
REFUSALS = {"capacity": ("no_capacity", "loaded_capacity"),
            "assigned": ("already_assigned", "not_empty"), "repair": ("repair_only", "mechanical"),
            "cutoff": ("no_feasible_departure", "loaded_route")}


def key(kind, number):
    return f"{kind:02x}{number:014x}"


def event(t, phase, kind, serial, seq, target=None, round_=0):
    owner = key(kind, serial)
    return dict(t=t, phase=phase, origin=owner, target=target or owner, oseq=seq, round=round_)


def order(e):
    return tuple(e[k] for k in ("t", "round", "phase", "target", "origin", "oseq"))


def empty(car, available, report, yard=3):
    return dict(car=car, available_ms=available, reported_ms=report, yard=yard,
                mechanical="in_service", stock="empty_available", car_type=1, may_serve=[9, 19])


def acknowledged(r, second):
    # Two retries must reproduce the original acknowledgement even after exhaustion.
    schedule = [(6_000, 8, 1, False, 0), (7_000, 8, 1, True, 0)]
    if second:
        schedule += [(44_000_000, 81, 4, False, 1), (44_000_000, 82, 5, False, 0),
                     (44_100_000, 81, 4, True, 0)]
    schedule = [s for s in schedule if s[0] <= r["until_ms"]]
    events = r["commercial"]["events"]
    refused = [(e["at_ms"], e["message"]) for e in events if e["message"]["kind"] == "order_refused"]
    check("demand.declined", [(8000, dict(kind="order_refused", request=9, shipper=17,
                                         reason="capacity_declined"))], refused)
    received = [(e["at_ms"], e["message"]) for e in events if e["message"]["kind"] == "order_ack"]
    check("demand.requests", [(s[0], s[1]) for s in schedule],
          [(t, m["ack"]["request"]) for t, m in received])
    seen = {}
    for (at, request, seq, retry, left), (_, msg) in zip(schedule, received, strict=True):
        label = f"demand.{request}.{at}"
        fields(label, msg, retry=retry, remaining_cars=left)
        ack = msg["ack"]
        first = request == 8
        fields(label, ack, shipment=SHIP[request], committed_by=event(6000 if first else 44_000_000, 7, 6, 1, seq))
        fields(label, msg["order"], id=ack["order"], count=2 if first else 1, car_type=1,
               shipment=str(SHIP[request]), site=9 if first else 19,
               window=dict(start=10_000_000, end=30_000_000) if first else dict(start=DECIDE+1, end=52_000_000))
        if retry:
            check(label+".ack", seen[request]["ack"], ack)
            check(label+".quote", seen[request]["quote"], msg["quote"])
        seen[request] = msg
    unique([m["ack"] for m in seen.values()], "order", "demand")
    return seen


def first_cycle(r, arm):
    """All enrolled horizons start after pickup of both initial loads."""
    t, on, u = r["until_ms"], r["onward"], r["unloading"]
    held = arm == "held"
    incoming = unique(r["physical"]["car_arrivals"], "car", "incoming")
    transfers = on["committed_transfers"]
    check("handoff.count", 0 if held else 4, len(transfers))
    arrivals = unique(on["destination_arrivals"], "car", "destination")
    departures = unique(on["car_departures"], "car", "departures")
    expected, journal, inventory, delivered = [], [], {}, {}
    busy = finished = started = 0
    cars = unique(u["cars"], "car", "customer")
    check("customer.cars", ["1", "2"], sorted(cars))
    for car, off, pick, dep, arrival, setout, delay in INITIAL:
        label, idx, train = f"first.{car}", str(car), car+2
        row = cars[idx]
        fields(label, row, shipment=str(SHIP[8]), promise="4", site=19, yard=3)
        if held:
            check(label+".held", False, idx in departures)
        else:
            fields(label+".inbound", incoming[idx], train="1", committed_by=event(28_226_135, 2, 2, 1, 23))
            for n, (tick, owner, seq) in enumerate(((off, 1, 26+car), (pick, train, 21))):
                switch = transfers[2*(car-1)+n]
                fields(label+".switch", switch, at_ms=tick, train=str(owner),
                       terminal_anchor=incoming[idx]["terminal_anchor"], custodian=1,
                       committed_by=event(tick, 5, 2, owner, seq),
                       set_out=[] if n else [idx], pick_up=[idx] if n else [])
            fields(label+".outbound", departures[idx], train=str(train), committed_by=event(dep, 3, 2, train, 0))
            journal.extend([incoming[idx]["committed_by"], transfers[2*car-2]["committed_by"],
                            transfers[2*car-1]["committed_by"], departures[idx]["committed_by"]])
        placed, done = setout+300_001, setout+1_500_001
        if car == 1:
            delay += {"tie": 1, "late": 2}.get(arm, 0)
        ticks = (arrival, setout, setout+1, placed, done, done+delay)
        keys = [event(arrival, 2, 2, train, 20), event(setout, 5, 2, train, 22)]
        keys += [event(tick, 5, 1, 19, 4*(car-1)+j) for j, tick in enumerate(ticks[2:])]
        # The destination reports a train arrival immediately. Its customer
        # projection binds the earlier setout to a car only when spotting
        # starts. The public setout key still carries the original time.
        visible = [k for j, k in enumerate(keys)
                   if not held and k["t"] <= t and (j != 1 or t >= setout+1)]
        journal.extend(visible)
        milestones = ("arrival", "setout", "started", "placed", "completed", "reported")
        for kind, k in zip(milestones, keys, strict=True):
            check(label+"."+kind, k if k in visible else None, row[kind+"_event"])
        if visible:
            expected.append(idx)
            fields(label+".arrival", arrivals[idx], arrived_ms=arrival, shipment=str(SHIP[8]),
                   promise="4", revision=car-1, committed_by=keys[0])
        state = {0: "awaiting_destination", 1: "awaiting_customer_spot", 3: "spotting",
                 4: "unloading", 5: "empty_unreported", 6: "released_empty"}[len(visible)]
        present, unloaded = len(visible) >= 3, len(visible) >= 5
        fields(label, row, status=state, custodian=1 if present else None, train=str(train) if present else None,
               spot=0 if present else None, tare_kg=30_000 if present else None,
               remaining_load_kg=(0 if unloaded else 90_000) if present else None,
               unloaded_kg=90_000 if unloaded else None)
        busy += int(present and not unloaded)
        finished += int(unloaded)
        started += int(len(visible) >= 4)
        if len(visible) == 6:
            inventory[car] = empty(car, done, done+delay)
        if visible:
            delivered[(8, car)] = (keys[0], (placed, done) if unloaded else None)
    check("destination.coverage", expected, sorted(arrivals))
    fields("customer", u, occupied_spots=busy, placed_cars=started, unloaded_cars=finished,
           unloaded_kg=str(finished*90_000), reported_empty_cars=len(inventory))
    return journal, inventory, delivered


def offers(v, t, shortage, capacity):
    count = int(shortage is None)
    check("return.capacity", dict(service="mill-return", day=0, from_stop=0, issued=capacity,
                                  prior=0, available=capacity, reserved=count), v["capacity"])
    rows = unique(v["orders"], "order", "return.orders")
    check("return.orders", ["81", "82"], sorted(rows))
    for request in (81, 82):
        row = rows[str(request)]
        assigned = count if request == 81 else 0
        label = "return."+str(request)
        fields(label, row, shipment=str(SHIP[request]), site="19", car_type=1, promise=str(request),
               status="planned", loading_yard=3, destination=2, priority=request-81, replayed=False,
               window_start_ms=DECIDE+1, window_end_ms=52_000_000, evaluated_at_ms=DECIDE,
               requested_cars=1, assigned_cars=assigned, unfilled_cars=1-assigned)
        check(label+".allocation", assigned, len(row["assignments"]))
        if assigned:
            award = row["assignments"][0]
            fields("award", award, car="1", supplied_ms=DECIDE, loading_start_ms=DECIDE+1,
                   loaded_ready_ms=CLOSE-1, empty=None, loading_handoff=None)
            check("award.leg", [{"arrive_ms": 64_000_000, "block": 61, "board_at_stop": 0,
                                 "carrier": 1, "cutoff_ms": CLOSE, "depart_ms": DEPART,
                                 "from": 3, "handoff": None, "name": "mill-return", "run": SERVICE,
                                 "set_out_at_stop": 1, "to": 2}], award["loaded"]["legs"])
            check("award.rejected", [], row["rejected"])
        elif count:
            check("return.backlog", [dict(car="1", order="81", reason="reserved")], row["rejected"])
        else:
            check(label+".rejections", 1, len(row["rejected"]))
            fields(label, row["rejected"][0], car="1", reason=shortage[1])
    retry = None if t < DECIDE+1 else dict(at_ms=DECIDE+1, reserved=count,
                                           orders=[dict(row, replayed=True) for row in v["orders"]])
    check("return.retry", retry, v.get("retry"))


def decision(r, arm, inventory, journal):
    t = r["until_ms"]
    section = unique(r["utilization"], "service", "sections")["mill-return"]
    capacity = int(arm != "capacity")
    decision_key = event(DECIDE, 7, 6, 1, 7, target=key(3, 1))
    release = r["unloading"]["cars"]
    first = next(row for row in release if row["car"] == "1")
    reported = first["reported_event"]
    eligible = bool(reported and order(reported) < order(decision_key))
    shortage = REFUSALS.get(arm)
    reserved = int(t >= DECIDE and arm != "initial" and eligible and not shortage and arm != "occupied")
    fields("return.section", section, run=SERVICE, capacity_cars=capacity, from_stop=0,
           booked_cars=reserved, available_cars=capacity-reserved)
    v = r.get("returned")
    if arm == "initial":
        check("initial.only", None, v)
        return False
    if t < DECIDE:
        check("return.unseen", dict(status="awaiting_decision", pending=True), v)
        return False
    journal.append(decision_key)
    fields("return", v, decision_event=decision_key, car="1", requested_cars=2, unfilled_cars=2-reserved)
    check("return.requests", ["81", "82"], sorted(v["requests"]))
    check("return.delivered", reported if eligible else None, v.get("release_event"))
    if eligible:
        fields("return", v, first_completion=first["completed_event"], first_custodian=1)
        if arm in ("repair", "assigned"):
            inventory[1]["mechanical" if arm == "repair" else "stock"] = "repair_only" if arm == "repair" else "assigned"
            inventory[1]["reported_ms"] = DECIDE
        if arm != "occupied":
            offers(v, t, shortage, capacity)
    if not reserved:
        reason = ("release_not_observed" if not eligible else "train_already_used" if arm == "occupied"
                  else shortage[0])
        allowed = {"status", "reason", "car", "pending", "requested_cars", "unfilled_cars", "requests", "decision_event"}
        if eligible:
            allowed.update(("release_event", "first_completion", "first_custodian"))
        if shortage and eligible:
            allowed.update(("orders", "retry", "capacity"))
        check("backlog.leak", [], sorted(set(v)-allowed))
        fields("return.blocked", v, status="backlog", reason=reason, pending=False)
        return False
    fields("award", v, winner="81", custodian=1, equipment=dict(tare_kg=30_000, length_mm=21_000,
                                                                car_type=1, site=19, origin_yard=3))
    check("award.assignment", 32, len(bytes.fromhex(v["assignment"])))
    inventory.pop(1)
    return True


def execute(r, inventory, delivered, journal, arrival):
    """Only the rear clear is data dependent. Bind it to crew, power and the fresh full run.

    The fuel ledger closes at each management close (CLOSE and END). The last close is
    still scheduled movement work, so the return stays pending after its report and
    after the turnaround, until END."""
    t, v = r["until_ms"], r["returned"]
    if arrival is None:
        arrival = v["arrival_event"]["t"]
    check("train.positive_transit", True, DEPART < arrival < END-2_160_001)
    setout, placed, done, report = [arrival+d for d in (60_000, 360_001, 1_560_001, 2_160_001)]
    turnaround = arrival + TURNAROUND
    events = [
        ("placement", event(DECIDE+1, 5, 1, 19, 8)),
        ("loaded", event(CLOSE-1, 5, 1, 19, 9)),
        ("instruction", event(CLOSE-1, 7, 6, 1, 8, target=key(3, 1))),
        ("readiness", event(CLOSE-1, 5, 1, 0, 2, round_=1)),
        ("boarding", event(CLOSE, 5, 1, 0, 1)),
    ]
    for kind, e in events:
        check("reload."+kind, e if t >= e["t"] else None, v.get(kind+"_event"))
        if t >= e["t"]:
            journal.append(e)
    if t < CLOSE-1:
        check("reload.premature_shipment", None, v.get("shipment"))
    else:
        fields("reload", v, shipment=str(SHIP[81]))
    where = ({"train": "61"} if CLOSE < t < setout else
             dict(yard=3 if t <= CLOSE else 2, external_custodian=1))
    check("custody.return", where, v["location"])
    states = [(DECIDE, "assigned"), (DECIDE+1, "loading"), (CLOSE-1, "awaiting_close"),
              (CLOSE, "boarded"), (CLOSE+1, "picked_up"), (DEPART, "in_transit"),
              (arrival, "delivered"), (setout, "set_out"), (setout+1, "spotting"),
              (placed, "unloading"), (done, "empty_unreported"), (report, "released_empty")]
    fields("reload", v, status=max(s for s in states if s[0] <= t)[1], pending=t < max(report, END),
           remaining_load_kg=90_000 if CLOSE-1 <= t < done else 0,
           occupied_spots=int(DECIDE < t < CLOSE-1 or setout < t < done))
    if t < CLOSE:
        check("reload.premature_movement", [], sorted(set(v) & {"train", "movement_trace", "destination",
              "pickup_event", "departure_event", "arrival_event", "setout_event", "power", "crews"}))
        return
    fields("return.train", v, train="61")
    coverage = unique(v["crews"]["coverage"], "train", "return.crew")
    check("return.crew.train", ["61"] if t >= DEPART-4_500_000 else [], sorted(coverage))
    for name, at, phase in (("pickup", CLOSE+1, 5), ("departure", DEPART, 3),
                            ("arrival", arrival, 2), ("setout", setout, 5)):
        e = v[name+"_event"]
        check("train."+name+".visible", t >= at, e is not None)
        if e:
            fields("train."+name, e, t=at, phase=phase, origin=key(2, 61), target=key(2, 61), round=0)
            journal.append(e)
    if coverage:
        fields("train.crew", coverage["61"], requested_departure_ms=DEPART, departure_event=v["departure_event"],
               clearance_event=v["arrival_event"])
    if t >= arrival:
        fields("train.engine", unique(v["power"]["fleet"], "locomotive", "power")["501"],
               last_train="61", available_ms=turnaround)
        delivered[(81, 1)] = (v["arrival_event"], (placed, done) if t >= done else None)
    dest = v["destination"]
    fields("destination", dest, site=29, yard=2, unloaded_kg=90_000 if t >= done else None)
    for name, at, seq in (("placed", placed, 1), ("completed", done, 2), ("reported", report, 3)):
        e = event(at, 5, 1, 29, seq)
        check("destination."+name, e if t >= at else None, dest[name+"_event"])
        if t >= at:
            journal.append(e)
    if t >= report:
        inventory[1] = empty(1, done, report, yard=2)


def releases(r, acknowledgements, delivered, reloaded):
    schedule = [(8, 1, 10_300_000, 17_020_000), (8, 2, 12_619_943, 19_339_943)]
    if reloaded and r["until_ms"] >= CLOSE-1:
        schedule.append((81, 1, DECIDE+1, CLOSE-1))
    loads = r["commercial"]["released_cars"]
    check("releases.ids", sorted((req, str(car)) for req, car, _, _ in schedule),
          sorted((v["request"], v["car"]) for v in loads))
    out = {(v["request"], int(v["car"])): v for v in loads}
    for req, car, place, release in schedule:
        who = req, car
        row = out[who]
        ack = acknowledgements[req]
        billed, episode = delivered.get(who, (None, None))
        label = f"release.{req}.{car}"
        fields(label, row, shipment=str(SHIP[req]), promise="4" if req == 8 else "81",
               released_ms=release, order=ack["ack"]["order"], quote=ack["quote"], arrival=billed)
        detention = None if episode is None else dict(placed_ms=episode[0], released_ms=episode[1])
        check(label+".detention", detention, row["detention"]["episode"])
        slip = row["instruction"]
        origin, dest, site, ready = (1, 3, 9, release-120_000) if req == 8 else (3, 2, 19, release)
        fields(label+".instruction", slip, car=key(3, car), shipment=SHIP[req], load_kg=90_000,
               order=row["order"], origin=origin, destination=dest, payer=17, released_ms=release, ready_ms=ready)
        fields(label+".loading", slip["loading"], placed_ms=place, completed_ms=ready,
               site=site, origin=origin, load_kg=90_000, car=key(3, car), order=row["order"], shipment=SHIP[req])
        if req == 81:
            v = r["returned"]
            winner = unique(v["orders"], "order", "return")["81"]["assignments"][0]
            fields(label, row, assignment=v["assignment"], itinerary=winner["loaded"]["itinerary_digest"])
            check(label+".physical_load", v["loaded_event"], slip["loading"]["recorded_by"])
            check(label+".issued", v["instruction_event"], slip["instructions_by"])
    return out


def history(r, arm, arrival=None):
    initial = arm == "initial"
    scope = "physical_onward_carriage_and_delivered_recovery" if initial else "freight_with_one_returned_car"
    fields("report", r, reality="no-claim", schema="frr.boarding-recovery/v2",
           scope="synthetic_"+scope, status="completed" if r["until_ms"] == END and arm != "held" else "paused")
    acks = acknowledged(r, not initial)
    journal, inventory, delivered = first_cycle(r, arm)
    reloaded = decision(r, arm, inventory, journal)
    if reloaded:
        execute(r, inventory, delivered, journal, arrival)
    check("inventory.current", [inventory[i] for i in sorted(inventory)], r["unloading"]["inventory"])
    loads = releases(r, acks, delivered, reloaded)
    return loads, delivered, sorted(journal, key=order)
