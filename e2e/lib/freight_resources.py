"""Check the named resource handoff against input rosters and committed journals."""
from collections import Counter, defaultdict, deque
from fractions import Fraction

from freight_checks import check, fields, unique


HOUR = 3_600_000


def crew(source, report):
    rates = unique(source["commercial"]["crew_pay"]["rates"], "employee", "pay")
    rest = source["physical"]["crew"]["roster"]["regimes"][0]["minimum_rest_ms"]
    c = report["commercial"]
    expected = {}
    prior = {}
    phases = [report["onward"]["crews"]]
    if "empty_resources" in report:
        phases.insert(0, report["empty_resources"]["crews"])
    turns = []
    actual = []
    for phase in phases:
        coverage = unique(phase["coverage"], "train", "coverage")
        for tr, pair in coverage.items():
            fields("coverage."+tr, pair, status="released")
            turns.extend([(tr, pair["engineer"]), (tr, pair["conductor"])])
        for duty in sorted(phase["actual_duties"], key=lambda d: d["reported_by"]["t"]):
            employee = str(int(duty["employee"][2:], 16))
            train = str(int(duty["train"][2:], 16))
            check("duty.employee", f"08{int(employee):014x}", duty["employee"])
            check("duty.train", f"02{int(train):014x}", duty["train"])
            pair = coverage[train]
            actual.append((train, employee))
            begin = duty["reported_by"]["t"]
            end = duty["released_by"]["t"]
            fields("coverage."+train, pair, actual_report_ms=begin, release_ms=end)
            if employee in prior:
                when, terminal = prior[employee]
                check("duty.rest."+employee, True, when+rest <= begin)
                check("duty.terminal."+employee, terminal, duty["report_terminal"])
            prior[employee] = end, duty["release_terminal"]
            rate = rates[employee]
            hourly = {r["activity"]: r["cents_per_hour"] for r in rate["activities"]}
            quantities = Counter()
            cursor = begin
            for segment in duty["closed"]:
                r = segment["record"]
                check("duty.segment_start", cursor, r["from"])
                check("duty.segment_end", True, r["to"] >= cursor)
                quantities[r["activity"]] += r["to"]-cursor
                cursor = r["to"]
            check("duty.release", end, cursor)
            assignment, version = duty["assignment"]
            check("assignment", [pair["assignment"], pair["assignment_version"]], [assignment, version])
            duty_id = dict(employee=duty["employee"], train=duty["train"], assignment=assignment,
                           assignment_version=version)
            lines = [("start", 0, rate["start_cents"])]
            lines += [("activity:"+kind, ms, round(Fraction(hourly[kind]*ms, HOUR)))
                      for kind, ms in quantities.items() if kind != "rest"]
            for kind, ms, cents in lines:
                leg = f"crew:{employee}:{assignment}:{version}:{kind}"
                check("pay.unique."+leg, False, leg in expected)
                expected[leg] = dict(leg=leg, duty=duty_id, kind=kind, quantity_ms=ms, cents=cents,
                                     rate_id=rate["id"], rate_version=rate["version"],
                                     earned_at=end, earned_by=duty["released_by"])
    check("crew.turns", sorted(turns), sorted(actual))
    if len(phases) == 2:
        check("crew.returning", ["701", "702"], sorted(k for k, v in Counter(e for _, e in turns).items() if v > 1))
        check("crew.return_train", ["1", "52"], sorted(t for t, e in turns if e == "701"))
    pay = c["crew_pay"]
    check("pay", expected, unique(pay["charges"], "leg", "crew_pay"))
    total = sum(row["cents"] for row in expected.values())
    check("crew.control", (14, 45_978) if len(phases) == 2 else (8, 58_656), (len(turns), total))
    fields("crew_pay", pay, recognized_cents=total, pending_duties=[], pricing_gaps=[])
    fields("commercial", c, recognized_crew_cost_cents=total, revenue_less_crew_cost_cents=c["recognized_cents"]-total)
    return dict(duties=len(turns), crew_cents=total, duty_legs=len(expected))


def movements(report, kind):
    return unique([e["message"] for e in report["commercial"]["events"] if e["message"]["kind"] == kind],
                  "train", kind)


def power(source, report):
    card = source["physical"]["power"]
    stage = report["empty_resources"]
    depart = movements(report, "empty_departure_report")
    arrive = movements(report, "empty_arrival_report")
    empty = unique(stage["power"]["fleet"], "locomotive", "empty.fleet")
    loaded = unique(report["onward"]["power"]["fleet"], "locomotive", "loaded.fleet")
    units = unique(card["units"], "id", "fleet")
    for fleet in (empty, loaded):
        check("fleet", sorted(units), sorted(fleet))
    turns = unique(card["duties"], "train", "duties")
    assigned = {str(a["train"]): str(a["units"][0]["locomotive"]) for a in card["assignments"]}
    check("engine.501", ["50", "52", "1", "3"], [t for t, unit in assigned.items() if unit == "501"])
    check("empty.coverage", ["50", "51", "52"], sorted(arrive))
    check("empty.starts", sorted(arrive), sorted(depart))
    location = {k: (v["yard"], v["available_ms"]) for k, v in units.items()}
    for tr, row in sorted(depart.items(), key=lambda pair: pair[1]["committed_by"]["t"]):
        unit = assigned[tr]
        yard, available = location[unit]
        start = row["committed_by"]["t"]
        event = arrive[tr]["arrival_by"]["t"]
        fields("empty.departure."+tr, row, basis="physical_replay", source=stage["source"], **{"from": yard})
        fields("empty.arrival."+tr, arrive[tr], cars=row["cars"], to=row["to"], source=stage["source"])
        check("empty.ready."+tr, True, available <= start < event)
        location[unit] = (row["to"], event+turns[tr]["turnaround_ms"])
    for unit, last in [("501", "52"), ("502", "51")]:
        fields("empty."+unit, empty[unit], available_ms=location[unit][1], last_train=last, status="available")
    check("power.phase", stage["source"], report["onward"]["power"]["previous_phase_source"])
    check("power.unused", empty["502"], loaded["502"])
    onward = unique(report["onward"]["destination_arrivals"], "car", "loaded.arrivals")
    for car, train in (("1", "3"), ("2", "4")):
        fields("loaded."+train, loaded[assigned[train]], last_train=train, status="available",
               available_ms=onward[car]["committed_by"]["t"]+turns[train]["turnaround_ms"])
    check("handoff", True, stage["completed"] and stage["completed_ms"] <= min(
          r["released_ms"] for r in report["commercial"]["released_cars"]))
    return dict(duties=assigned, reused=["501"], train_52_at=depart["52"]["committed_by"]["t"])


def stock(ml, cents):
    return dict(millilitres=ml, known_cents=cents, total_cents=cents)


def fuel(source, report):
    """Independently meter each engine, then debit immutable FIFO lot intervals."""
    physical = source["physical"]["fuel"]
    values = source["commercial"]["fuel"]
    assignments = {str(a["train"]): str(a["units"][0]["locomotive"])
                   for a in source["physical"]["power"]["assignments"]}
    view = report["fuel"]
    book = report["commercial"]["fuel"]
    check("fuel.phase", view, report["onward"]["fuel"])
    empty = "empty_resources" in report
    if empty:
        prefix = report["empty_resources"]["fuel"]["events"]
        check("fuel.prefix", prefix, view["events"][:len(prefix)])
        check("fuel.handoff", report["empty_resources"]["completed_ms"], view["handoff_ms"])
    check("fuel.series", ["50", "52", "1", "3"] if empty else ["1", "3"],
          list(dict.fromkeys(r["train"] for r in view["events"] if r["kind"] == "consumed"
                             and r["locomotive"] == ("501" if empty else "101"))))

    def key(row):
        loc = row["location"]
        if loc["kind"] == "pad":
            return "pad", loc["id"]
        serial = int(loc["id"][2:], 16)
        fields("fuel.location", loc, kind="locomotive", id=f"07{serial:014x}")
        return "locomotive", serial

    basis = {(v["location"]["kind"], v["location"]["id"]): v["total_cents"]
             for v in values["opening_values"]}
    lots = {}
    bins = defaultdict(deque)
    opening = 0
    for kind, rows, id_key in [("pad", physical["pads"], "id"), ("locomotive", physical["tanks"], "locomotive")]:
        for row in rows:
            loc = (kind, row[id_key])
            ml = row["opening_ml"]
            opening += ml
            bins[loc] = deque()
            if ml:
                name = f"opening:{kind}:{row[id_key]}"
                lots[name] = ml, basis[loc]
                bins[loc].append((name, 0, ml))

    def cost(name, lo, hi):
        volume, value = lots[name]
        return hi*value//volume - lo*value//volume

    def take(loc, amount):
        parts = []
        while amount:
            check("fuel.stock."+str(loc), True, bool(bins[loc]))
            name, lo, hi = bins[loc].popleft()
            stop = min(lo+amount, hi)
            parts.append((name, lo, stop, cost(name, lo, stop)))
            amount -= stop-lo
            if stop != hi:
                bins[loc].appendleft((name, stop, hi))
        return parts

    def fragment(row):
        check("fuel.known", True, row["basis_known"])
        return row["lot"]["id"], row["from_ml"], row["to_ml"], row["cents"]

    purchases = unique(physical["supplies"], "id", "purchases")
    prices = unique(values["supplies"], "id", "prices")
    refuels = unique(physical["refuels"], "id", "refuels")
    acquired = unique(book["acquisitions"], "id", "acquisitions")
    moved = unique(book["transfers"], "id", "transfers")
    invoices = unique(book["payables"], "leg", "payables")
    issued = iter(book["issues"])
    fractions, latest = Counter(), Counter()
    paid = consumed = used = purchased = lines = 0
    for event in view["events"]:
        kind = event["kind"]
        tick = event["committed_by"]["t"]
        if kind == "acquired":
            name = event["supply"]
            s, p = purchases.pop(name), prices.pop(name)
            ml, cents = s["millilitres"], p["total_cents"]
            leg = "fuel:supply:"+name
            fields("fuel.purchase", event, pad=s["pad"], millilitres=str(ml))
            check("fuel.delivery", s["at_ms"], tick)
            fields("fuel.acquired", acquired.pop(name), leg=leg, supplier=p["supplier"], pad=s["pad"],
                   committed_by=event["committed_by"], value=stock(ml, cents))
            fields("fuel.payable", invoices.pop(leg), party=p["supplier"], cents=-cents,
                   at_ms=tick, family="fuel_purchase")
            bins[("pad", s["pad"])].append((name, 0, ml))
            lots[name] = ml, cents
            purchased += ml
            paid += cents
            continue
        engine = int(event["locomotive"])
        loc = "locomotive", engine
        if kind == "refuelled":
            name = event["refuel"]
            r = refuels.pop(name)
            check("refuel", [r["locomotive"], r["at_ms"], r["pad"], str(r["millilitres"])],
                  [engine, tick, event["pad"], event["millilitres"]])
            ml = r["millilitres"]
            row = moved.pop(name)
            parts = take(("pad", r["pad"]), ml)
            bins[loc].extend((n, a, b) for n, a, b, _ in parts)
            fields("fuel.transfer", row, pad=r["pad"])
        else:
            check("fuel.kind", "consumed", kind)
            train = event["train"]
            check("fuel.duty", assignments[train], str(engine))
            start = event["from_ms"]
            check("fuel.interval", True, latest[engine] <= start < tick)
            latest[engine] = tick
            rates = physical["rates"]
            rate = rates["ml_per_hour"][event["notch"]]
            fields("fuel.rate", event, ml_per_hour=str(rate), rate_id=rates["id"],
                   rate_version=rates["version"], to_ms=tick)
            ml, fractions[engine] = divmod(fractions[engine]+(tick-start)*rate, HOUR)
            check("fuel.ml", str(ml), event["millilitres"])
            parts = take(loc, ml)
            row = next(issued, None)
            check("fuel.issue_present", True, row is not None)
            fields("fuel.issue", row, train=f"02{int(train):014x}", to=tick, **{"from": start})
            consumed += ml
            used += sum(p[3] for p in parts)
            lines += 1
        fields("fuel.line", row, committed_by=event["committed_by"], locomotive=f"07{engine:014x}",
               value=stock(ml, sum(p[3] for p in parts)))
        check("fuel.lot", parts, [fragment(r) for r in row["fragments"]])
    check("fuel.leftovers", [0]*7, [len(x) for x in (prices, purchases, refuels, acquired, moved, invoices,
                                                  list(issued))])
    tanks = unique(view["tanks"], "locomotive", "tanks")
    pads = unique(view["pads"], "id", "pads")
    stocks = {key(v): v["value"] for v in book["stocks"]}
    check("fuel.stock_rows", len(bins), len(book["stocks"]))
    check("fuel.tank_count", len(physical["tanks"]), len(tanks))
    check("fuel.pad_count", len(physical["pads"]), len(pads))
    check("fuel.locations", sorted(bins), sorted(stocks))
    slices = []
    for loc, balance in bins.items():
        ml = sum(b-a for _, a, b in balance)
        cents = sum(cost(n, a, b) for n, a, b in balance)
        slices.extend((loc, (n, a, b, cost(n, a, b))) for n, a, b in balance)
        check("fuel.stock."+str(loc), stock(ml, cents), stocks[loc])
        if loc[0] == "locomotive":
            fields("tank", tanks[str(loc[1])], millilitres=str(ml), remainder=str(fractions[loc[1]]),
                   remainder_denominator=HOUR)
        else:
            check("pad", str(ml), pads[str(loc[1])]["millilitres"])
    check("fuel.closing_lots", sorted(slices), sorted((key(r), fragment(r["fragment"])) for r in book["closing_lots"]))
    start_value = sum(basis.values())
    fields("fuel.book", book, complete=True, gaps=[], pending=False)
    check("fuel.totals", dict(opening=stock(opening, start_value), acquired=stock(purchased, paid),
          consumed=stock(consumed, used), closing=stock(opening+purchased-consumed, start_value+paid-used)),
          book["totals"])
    check("fuel.debits", (8620, 6919) if empty else (6649, 10343), (consumed, used))
    check("fuel.consumed", str(consumed), view["consumed_ml"])
    check("fuel.cost", used, report["commercial"]["recognized_modeled_fuel_cost_cents"])
    return dict(issues=lines, consumed_ml=consumed, fuel_cents=used, original_lots=len(lots))
