"""README freight checks. The booked itinerary and the actual car have different clocks."""
from collections import Counter
from fractions import Fraction

from freight_checks import check, fields, unique, cash, revenue, handling, returns, comparison
from freight_journey import digest_file, load
from freight_resources import crew, power, fuel
from readme_simulations import published, reference

THROUGH = {
    # Existing reports in evidence-0106/through, recorded before BDX-0053.
    "through-central": (25, 11, 9, "7e54fb0b791889af9ccf961798fee17b7e60f3d9aa65bfc8b7b1992004fc0c57"),
    "through-no-work": (29, 2, 2, "643ffb7c5b2d81c807d5ac1a01143c52f7fee1872cd4a0d67fcb72fac387f8a3"),
}


def observed_not_planned(report):
    """Only the committed destination receipt can prove arrival."""
    service = report["terminal_service"]
    rows = unique(service["cars"], "car", "terminal_service")
    physical = report.get("onward", {})
    actual = unique(physical.get("destination_arrivals", []), "car", "actual")
    check("delivery.unknown", [], sorted(set(actual)-set(rows)))
    statuses = Counter()
    for car, row in rows.items():
        key = "delivery." + car
        receipt = actual.get(car)
        if receipt is not None:
            event = receipt["committed_by"]
            tick = event["t"]
            fields(key, receipt, arrived_ms=tick, shipment=row["shipment"], promise=row["promise"],
                   promised_delivery_ms=row["promised_delivery_ms"])
            check(key + ".causal_ms", True, row["released_ms"] <= tick <= report["until_ms"])
            check(key + ".actual_event", event, row["arrival_event"])
            late = max(0, tick-row["promised_delivery_ms"])
            fields(key, row, actual_lateness_ms=str(late), status="arrived_late" if late else "arrived_on_time")
            (run,) = [e for e in physical["executions"] if e["car"] == car and e["arrival_event"] == event]
            check(key + ".departure", True, run["made_connection"] and run["departure_event"]["t"] < tick)
        else:
            fields(key, row, actual_lateness_ms=None, arrival_event=None)
            check(key + ".unserved", True, row["status"] in
                  ("outside_execution", "awaiting_arrival", "overdue_without_arrival"))
        statuses[row["status"]] += 1
    check("service.count", len(rows), service["released_cars"])
    check("service.counts", {k: statuses[k] for k in ("arrived_late", "arrived_on_time", "outside_execution",
                                                     "awaiting_arrival", "overdue_without_arrival")}, service["counts"])
    return rows


def journeys(case, report, source):
    name = case.name
    until = int(case.args[case.args.index("--until-ms")+1])
    cut = "--checkpoint" in case.args
    fields("freight", report, schema="frr.boarding-recovery/v2", until_ms=until, reality="no-claim",
           status="paused" if cut else "completed")
    if cut:
        checkpoint = load(published(case, "--checkpoint"))
        fields("checkpoint", checkpoint, schema="frr.boarding-recovery-snapshot/v3",
               until_ms=until, input=report["input_digest"])
    if case.previous:
        check("resume.cold", reference(name.removesuffix("-resume")), report)
    rows = observed_not_planned(report)
    wanted = set()
    for batch in source["batches"]:
        if batch["at_ms"] <= until:
            for request in batch["requests"]:
                car = request["release"]
                key = str(car["car"])
                wanted.add(key)
                fields("demand." + key, rows[key], promise=str(car["promise"]), shipment=str(car["shipment"]),
                       promised_delivery_ms=request["promised_delivery_ms"])
    if "commercial" in source:
        wanted.update(("1", "2"))
    check("service.population", sorted(wanted), sorted(rows))
    for miss in report["delivered_reports"]:
        check("report.visible_ms", True, miss["arrived_ms"] <= miss["observed_ms"] <= miss["delivered_ms"] <= until)
    check("revisions", report["replacements"], len(report["history"]))
    if name.startswith(("executed", "connection", "physical")):
        executed = name.startswith("executed")
        missed = "20" if executed else "2"
        check("connection.report_count", int(not cut), len(report["delivered_reports"]))
        fields("missed", rows[missed], promised_delivery_ms=34800000,
               current_planned_delivery_ms=34800000 if cut else 38400000)
        choices = unique(report["boarding_outcomes"], "car", "close")
        fields("close", choices[missed], status="missed", ready_event=None)
        check("cutoff.ms", 30000000, choices[missed]["close_event"]["t"])
        if not cut:
            (miss,) = report["delivered_reports"]
            fields("report", miss, car=missed, arrived_ms=29880000 if executed else 28226135,
                   ready_ms=30360000 if executed else 30026135, delivered_ms=31200000 if executed else 30926135)
        if name.startswith("connection"):
            check("handoff.eligible_ms", 29940000, choices["1"]["ready_event"]["t"])
        if not name.startswith("physical"):
            check("plan.not_realized", True, all(row["status"] == "outside_execution" for row in rows.values()))
    if "physical" in report:
        for job in report["physical"]["terminal_completions"]:
            start = job["started_by"]["t"]
            check("terminal.work_ms", int(job["work_ms"]), job["finished_by"]["t"]-start)
            check("terminal.queue_ms", int(job["queue_ms"]), start-job["arrived_by"]["t"])
    if "onward" in report:
        onward(name, report)
    result = dict(boarded=report["boarded"], missed=report["missed"], replacements=report["replacements"],
                  realized=report["terminal_service"]["counts"])
    if name in THROUGH:
        made, missed, replaced, digest = THROUGH[name]
        fields("through", report, boarded=made, missed=missed, replacements=replaced)
        check("through.cmp", digest, digest_file(name + "-runs/native.stdout"))
    if "commercial" in source:
        result.update(commercial(name, source, report))
    return result


def onward(name, report):
    world = report["onward"]
    journeys = world["executions"]
    made = sum(x["made_connection"] for x in journeys)
    fields("connections", report, connections_made=made, boarded=made, missed=len(journeys)-made)
    dispatched = unique(world["dispatch"], "train", "dispatch")
    for key, row in dispatched.items():
        wait = [int(row[k+"_wait_ms"]) for k in ("traffic", "crew", "power")]
        if row["departure_event"] is not None:
            check("dispatch."+key+".wait_ms", True, min(wait) >= 0)
            check("dispatch."+key+".departed_ms", row["requested_departure_ms"] + sum(wait),
                  row["departure_event"]["t"])
    arrived = {row["car"]: row["arrived_ms"] for row in world["destination_arrivals"]}
    # A fixture clock is independent of both arms' own projections.
    if name in ("physical", "physical-resume", "powered", "equipment-trip"):
        check("onward.terminal_ms", {"1": 31893367, "2": 35493367}, arrived)
    elif name == "physical-cut":
        check("onward.in_flight", (1, {}), (made, arrived))
    elif name in ("congested", "crewed"):
        check("traffic.wait_ms", str(40005814-34200000), dispatched["4"]["traffic_wait_ms"])
        check("traffic.arrivals_ms", {"1": 40946924, "2": 41299181}, arrived)
    elif name in ("crew-held", "actual-crew"):
        check("crew.wait_ms", str(90*60000), dispatched["3"]["crew_wait_ms"])
        check("crew.arrivals_ms", {"1": 46346924, "2": 46699181}, arrived)
    elif name == "power-held":
        check("power.wait_ms", str(31826135-30600000), dispatched["3"]["power_wait_ms"])
        check("power.arrivals_ms", {"1": 33119502, "2": 35493367}, arrived)
    elif name == "multileg":
        check("legs.served", (3, 1, {"1": 39309451}), (made, report["missed"], arrived))
    elif name in ("multileg-recovery", "held-recovery"):
        check("legs.recovered", (4, 1, 1), (made, report["missed"], report["replacements"]))
        check("recovery.arrival_ms", 56509451 if name == "held-recovery" else 45909451, arrived["2"])
    elif name == "reentrant":
        jobs = world["terminal_completions"]
        check("return.completed", (8, 7, {"1": 62133747, "2": 62133747}), (made, len(jobs), arrived))
        first, last = jobs[-2:]
        check("return.fifo", ["1", "2"], [first["car"], last["car"]])
        check("return.capacity", first["finished_by"]["t"], last["started_by"]["t"])
        check("return.queue_ms", True, int(last["queue_ms"]) > int(first["queue_ms"]) > 0)
    if name in ("cross-carrier", "haulage", "positioning"):
        tenant = name == "cross-carrier"
        roles = [(2 if tenant else 1, 2, "trackage" if tenant else "haulage")]*2
        if name == "positioning":
            roles.append((1, 1, "owner"))
            move, = world["locomotive_positioning"]
            fields("positioning", move, train="5", status="arrived")
            check("positioning.train_ms", (34000000, 35290742),
                  (move["departure_event"]["t"], move["arrival_event"]["t"]))
            check("positioning.reuse", "3", unique(world["power"]["fleet"], "locomotive", "fleet")["103"]["last_train"])
        check("rights", sorted(roles), sorted((v["operating_carrier"], v["commercial_carrier"], v["right_kind"])
                                             for v in world["operating"]))
        transfer, = world["interchange"]["custody_transfers"]
        fields("custody", transfer, car="1", from_carrier=1, to_carrier=2, custody_on="delivery_with_documentation")
        check("custody.document_ms", 31000000, transfer["committed_by"]["t"])
        check("custody.arrivals", {"1": 41893367}, arrived)
    if name == "crewed":
        roster = world["crews"]
        check("scheduled.calls", 4, len(roster["coverage"]))
        check("scheduled.only", False, "actual_duties" in roster)
    if name == "actual-crew" or "relief" in name:
        crews = world["crews"]
        chain = name.endswith("-chain")
        count = 10 if chain else 8
        check("duties.closed", (count, count), (len(crews["actual_duties"]), len(crews["actual_duty_audits"])))
        for job in crews["actual_duties"]:
            check("release."+job["employee"], True,
                  job["open"] is None and job["reported_by"]["t"] < job["released_by"]["t"] <= report["until_ms"])
        changes = [(2, 601, 602)] if chain else []
        if "relief" in name:
            changes.append((4, 501, 502))
        check("relief.change", changes,
              [(a["after_step"], int(a["incoming_engineer"][2:], 16), int(a["incoming_conductor"][2:], 16))
               for a in crews["reliefs"]])
        check("relief.transport", int(chain or name == "transported-relief"), len(crews.get("transports", [])))
        check("relief.return", 3 if name == "returning-relief-chain" else 0, len(crews.get("release_transports", [])))
        for ride in crews.get("transports", []) + crews.get("release_transports", []):
            check("relief.travel_ms", True, ride["departed_by"]["t"] < ride["arrived_by"]["t"])
    if name == "powered":
        check("power.reuse", {"101": "3", "102": "2", "103": "4"},
              {e["locomotive"]: e["last_train"] for e in world["power"]["fleet"]})
    if name == "equipment-trip":
        trains = unique(world["equipment"]["trains"], "train", "equipment")
        for key, n in zip("1234", (8, 7, 7, 7), strict=True):
            check("equipment."+key+".entries", list(range(n)), [v["step"] for v in trains[key]["entries"]])
            check("equipment."+key+".spans", n, trains[key]["entered_spans"])
        for car, train in (("1", "3"), ("2", "4")):
            check("equipment."+car+".conserved", True, car in trains["1"]["cars"] and car in trains[train]["cars"])


def maintenance_pay(terms, report):
    # Four incoming employees wait 10 min more, two later wait 10 min less.
    # A shorter recovery consist changes two employees' rounded operating pay.
    duties = report["onward"]["crews"]["actual_duties"]
    check("maintenance.duties", 8, len(duties))
    rates = unique(terms["crew_pay"]["rates"], "employee", "maintenance.rates")
    book = report["commercial"]
    actual = unique(book["crew_pay"]["charges"], "leg", "maintenance.pay")
    expected = {}
    for d in duties:
        employee = str(int(d["employee"][2:], 16))
        rate = rates[employee]
        wages = {a["activity"]: a["cents_per_hour"] for a in rate["activities"]}
        prefix = "crew:{}:{}:{}:".format(employee, *d["assignment"])
        release = d["released_by"]["t"]
        expected[prefix+"start"] = (0, rate["start_cents"], release)
        quantities = Counter()
        for segment in d["closed"]:
            activity = segment["record"]
            quantities[activity["activity"]] += activity["to"] - activity["from"]
        check(prefix+"service_ms", release - d["reported_by"]["t"], sum(quantities.values()))
        for label, ms in quantities.items():
            if label != "rest":
                cents = round(Fraction(ms*wages[label], 3_600_000))
                expected[prefix+"activity:"+label] = (ms, cents, release)
    check("maintenance.earned", expected, {k: (c["quantity_ms"], c["cents"], c["earned_at"]) for k, c in actual.items()})
    total = sum(c[1] for c in expected.values())
    check("maintenance.extra_cents", 4*600-2*600-2, total-reference("crew-pay")["commercial"]["recognized_crew_cost_cents"])
    fields("maintenance.cost", book, recognized_crew_cost_cents=total,
           revenue_less_crew_cost_cents=book["recognized_cents"]-total)


def commercial(name, source, report):
    terms = source["commercial"]
    book = report["commercial"]
    if name in ("possession", "formed-freight"):
        arrivals = unique(report["onward"]["destination_arrivals"], "car", "delivered")
        if name == "possession":
            rule, = source["physical"]["possessions"]
            start = rule["window"]["start"]
            finish = start + rule["setup_ms"] + rule["work_ms"]
            events = report["physical"]["maintenance"]["events"]
            expected = [("proposed", start), ("granted", start), ("work_started", start+rule["setup_ms"]),
                        ("work_completed", finish), ("overrun", rule["window"]["end"]),
                        ("released", finish+rule["clearance_ms"])]
            check("maintenance.events_ms", expected, [(e["stage"], e["committed_by"]["t"]) for e in events])
            check("maintenance.delivered", ["1"], list(arrivals))
            maintenance_pay(terms, report)
            check("maintenance.overdue", "overdue_without_arrival",
                  unique(report["terminal_service"]["cars"], "car", name)["2"]["status"])
        else:
            check("formation.before", [[], []], [t["cars"] for t in source["physical"]["onward"]])
            check("formation.served", ["1", "2"], sorted(arrivals))
            check("formation.moves", ["3", "4"], [t["train"] for t in report["onward"]["dispatch"]])
        legs = {}
        for car, receipt in arrivals.items():
            lines = unique([c for c in book["charges"] if c["car"] == int(car)], "leg", "billed."+car)
            check("billed."+car, {"linehaul": 90*1500, "fuel": 1000},
                  {v["line"]["code"]: v["line"]["amount_cents"] for v in lines.values()})
            check("billed."+car+".count", 2, len(lines))
            for leg, line in lines.items():
                fields("earned."+car, line, earned_ms=receipt["arrived_ms"], arrival=receipt["committed_by"])
                legs[leg] = (line["earned_ms"], line["line"]["amount_cents"])
        gross = 136000*len(arrivals)
        fields("billed", book, recognized_cents=gross, currency="USD")
        check("billed.enrollment", 2*len(arrivals), len(book["charges"]))
    else:
        gross, legs = revenue(source, report)
    if name in ("crew-pay", "terminal-handling", "empty-crew"):
        crew(source, report)
    if name in ("fuel", "empty-fuel"):
        fuel(source, report)
    if name == "empty-power":
        power(source, report)
    if name == "terminal-handling":
        handling(source, report)
    if name == "customer-cycle":
        returns(source, report)
    if "supply" in terms:
        supply = terms["supply"]
        ms = supply["loading_sites"][0]["load_ms"]
        delay = supply["instructions"][0]["instruction_delay_ms"]
        for row in book["released_cars"]:
            details = row["instruction"]
            load = details["loading"]
            finished = load["placed_ms"] + ms
            fields("loading."+row["car"], load, completed_ms=finished, load_kg=90000)
            check("instructions."+row["car"], finished+delay, row["released_ms"])
        times = (17020000, 23920000) if name in ("mill-supply", "formed-freight") else (
            (17020000, 19339943) if name in ("empty-supply", "customer-cycle") else (18462823, 18462823))
        check("loading.released_ms", times, tuple(r["released_ms"] for r in book["released_cars"]))
    return cash(source, report, gross, legs)


def paired_amounts(book, column, a, b):
    def cents(value):
        return None if value is None else str(value)
    fields("comparison."+column, book[column], baseline=cents(a), candidate=cents(b),
           candidate_minus_baseline=None if a is None or b is None else str(b-a))


def compare(case, inputs, report):
    name = case.name
    source = inputs["--baseline"]
    if name == "paired":
        return comparison(source, reference("physical"), reference("congested"), report)
    cutoff = int(case.args[case.args.index("--until-ms")+1])
    early = name in ("extra-server", "collections")
    spot = name == "cycle-spot"
    if spot:
        fields("intervention", report["intervention"], kind="add_unloading_spot", site=19,
               baseline_spots=1, candidate_spots=2)
    else:
        fields("intervention", report["intervention"], kind="add_handling_server", yard=2,
               baseline_servers=1, candidate_servers=2)
    changes = [0, 0] if spot else [31894680-31893367] + ([] if early else [31894680-35493367])
    fields("comparison", report, schema="frr.terminal-service-comparison/v1", until_ms=cutoff,
           reality="no-claim", released_cars=4, both_arrived=len(changes), without_paired_arrival=4-len(changes),
           paired_total_delta_ms=str(sum(changes)), candidate_earlier=sum(v < 0 for v in changes),
           candidate_later=sum(v > 0 for v in changes), unchanged_arrival=changes.count(0))
    cars = unique(report["cars"], "car", "comparison")
    check("comparison.population", ["1", "2", "21", "22"], sorted(cars))
    for i, (car, row) in enumerate(sorted(cars.items())):
        x, y = (row[side]["arrival_event"] for side in ("baseline", "candidate"))
        if i < len(changes):
            check("paired."+car+".actual_ms", changes[i], y["t"]-x["t"])
            check("paired."+car+".delta_ms", str(changes[i]), row["candidate_minus_baseline_ms"])
        else:
            check("paired."+car+".missing", (None, None), (x, row["candidate_minus_baseline_ms"]))
            check("paired."+car+".single", early and car == "2", y is not None)
    book = report["commercial"]
    for column in ("recognized_crew_cost_cents", "recognized_modeled_fuel_cost_cents",
                   "recognized_terminal_handling_cost_cents", "recognized_operating_cost_cents",
                   "revenue_less_recorded_operating_cost_cents"):
        paired_amounts(book, column, None, None)
    terms = source["commercial"]
    cash_before = terms["management"]["opening_cash_cents"]
    cash_after = cash_before
    total = 2*136000
    applied_before = applied_after = 0
    if name in ("collections", "reserve"):
        coll, = terms["collections"]
        paid = 31894680 + coll["pay_after_ms"]
        row, = book["candidate"]["collections"]
        fields("collections", row, earned_ms=31894680, received_ms=paid, applied_ms=paid+coll["apply_after_ms"],
               instructed_cents=coll["cents"], leg=coll["leg"])
        if name == "collections":
            cash_after += coll["cents"]
            applied_after = coll["cents"]
        else:
            move = terms["management"]["settlements"][-1]
            low = cash_before+move["cents"]
            floor = max(0, terms["cash_floor_cents"]-low)
            paired_amounts(book, "extra_opening_cents", floor, 0)
            minimum = book["baseline"]["liquidity"]["payments_first"]["minimum"]
            fields("reserve.minimum", minimum, at_ms=move["at_ms"], cash_cents=str(low), transfers=[move["transfer"]])
            applied_before = applied_after = coll["cents"]+80000
            cash_before = cash_after = low + applied_before
    if name.startswith("cycle-"):
        total += 2*2500
        applied_before = applied_after = 80000
        cash_before += applied_before
        cash_after += applied_after
        unloading = report["unloading"]
        fields("cycle", unloading, cars_with_jobs=2, same_site=2)
        for side in ("baseline", "candidate"):
            fields("cycle."+side, unloading[side], reported_empty_cars=2, unloaded_kg=str(2*90000), occupied_spots=0)
        for kind, key in (("placement", "placed_event"), ("physical_empty", "completed_event"),
                          ("empty_report", "reported_event")):
            deltas = []
            for car in ("1", "2"):
                pair = cars[car]["unloading"]
                ms = pair["candidate"][key]["t"]-pair["baseline"][key]["t"]
                check("cycle."+car+"."+kind+"_ms", str(ms), pair["candidate_minus_baseline_ms"][kind])
                deltas.append(ms)
            check("cycle.2."+kind+"_ms", 0 if spot else 34954681-37053368, deltas[-1])
            fields("cycle."+kind, unloading[kind], paired=2, without_pair=0, paired_total_delta_ms=str(sum(deltas)))
    first = 136000 if early else total
    paired_amounts(book, "recognized_cents", first, total)
    paired_amounts(book, "receivables_cents", first-applied_before, total-applied_after)
    paired_amounts(book, "closing_cash_cents", cash_before, cash_after)
    return dict(paired_ms=changes, without_pair=4-len(changes), closing_cents=[cash_before, cash_after])


def corridor(source, report):
    fields("corridor", report, schema="frr.corridor-replay/v1", reality="no-claim",
           cycle_ms=source["expected_cycle_ms"])
    distance = sum(link["mm"] for link in source["links"])
    arcs = [link["arc"] for link in source["links"]]
    for side in ("loaded", "empty"):
        kg = source["tare_kg"] + (source["payload_kg"] if side == "loaded" else 0)
        fields("corridor."+side, report[side], arcs=arcs if side == "loaded" else arcs[::-1],
               cars_arrived=source["cars"], distance_mm=distance, car_mm=str(source["cars"]*distance),
               gross_kg_mm=str(kg*source["cars"]*distance))
    return dict(distance_mm=distance, cycle_ms=report["cycle_ms"], cars=source["cars"])


def check_freight(case, inputs, report):
    if case.command == "replay-corridor":
        return corridor(inputs["--scenario"], report)
    if case.command == "compare-freight":
        return compare(case, inputs, report)
    check("command", "run-freight", case.command)
    return journeys(case, report, inputs["--scenario"])
