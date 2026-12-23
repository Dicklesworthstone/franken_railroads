"""BDX-0043. Integer costs from actual work, freight by release, and period cash."""
from collections import Counter
from fractions import Fraction

from freight_checks import check, fields, unique
from returned_history import CLOSE, DEPART, END, SHIP, key, order


# train -> crew pair head, departure, head preparation, rear clear, held arm rear clear
DUTIES = {51: (601, 4_100_000, 900_000, 12_319_942, 12_319_942),
          1: (701, 25_800_000, 300_000, 28_226_135, 27_901_861),
          2: (501, 25_800_000, 900_000, 28_916_122, 28_654_490),
          3: (201, 30_600_000, 900_000, 31_893_367, 31_892_055),
          4: (301, 34_200_000, 900_000, 35_493_367, 35_492_055)}
ACTIVITIES = ("other_mandatory_service", "operating", "securement", "administrative_handover")
HOUR = 3_600_000
ENGINES = {51: 502, 1: 501, 2: 102, 3: 501, 4: 103, 61: 501}


def payroll(r, arm, arrival, entries):
    t = r["until_ms"]
    stages = [r["empty_resources"], r["onward"]]
    jobs = dict(DUTIES)
    if "crews" in r.get("returned", {}):
        stages.append(r["returned"])
        if t >= DEPART-4_500_000:
            jobs[61] = (201, DEPART, 900_000, arrival, None)
    coverage = unique([row for s in stages for row in s["crews"]["coverage"]], "train", "coverage")
    check("crew.trains", sorted(map(str, jobs)), sorted(coverage))
    duties = [row for s in stages for row in s["crews"]["actual_duties"]]
    pay = r["commercial"]["crew_pay"]
    charges = unique(pay["charges"], "leg", "crew.pay")
    pending, prior = [], {}
    cents = 0
    expected_count = 0
    for train, (engineer, depart, prepare, normal, held) in jobs.items():
        label = "crew."+str(train)
        crew = coverage[str(train)]
        clear = held if arm == "held" else normal
        report = depart-prepare
        call = report-(600_000 if train == 1 else HOUR)
        times = (report, depart, clear, clear+600_000, clear+900_000)
        fields(label, crew, engineer=str(engineer), conductor=str(engineer+1), called_ms=call,
               actual_report_ms=report if t >= report else None, report_ms=report, assignment=train,
               assignment_version=1, operate_from_ms=depart if t >= depart else None,
               operate_until_ms=clear if t >= clear else None, release_ms=times[-1] if t >= times[-1] else None)
        members = unique([d for d in duties if d["train"] == key(2, train)], "employee", label)
        check(label+".count", 0 if t < report else 2, len(members))
        if t < report:
            continue
        expected_count += 2
        for employee in (engineer, engineer+1):
            worker = key(8, employee)
            d = members[worker]
            identity = dict(employee=worker, train=key(2, train), assignment=train, assignment_version=1)
            fields(label, d, reported_by=crew["report_event"], released_by=crew["release_event"],
                   assignment=[train, 1])
            if train == 61:
                old = prior[employee]
                fields("crew.return", d, report_terminal=old["release_terminal"], release_terminal=2)
                check("crew.rest", True, old["released_by"]["t"] + 7_200_000 <= call)
                check("crew.history", [q["record"] for q in old["closed"]],
                      [q for q in d["history"]["records"] if q["activity"] != "rest"])
            prior[employee] = d
            length = sum(at <= t for at in times[1:])
            check(label+".segments", length, len(d["closed"]))
            owed = [("start", 0, 100)]
            for j, q in enumerate(d["closed"]):
                start, end = times[j:j+2]
                check(label+".interval", {"activity": ACTIVITIES[j], "from": start, "to": end}, q["record"])
                check(label+".events", (start, end), (q["opened_by"]["t"], q["closed_by"]["t"]))
                owed.append(("activity:"+ACTIVITIES[j], end-start, round(Fraction(3600*(end-start), HOUR))))
            if length < 4:
                fields(label+".current", d["open"], activity=ACTIVITIES[length], **{"from": times[length]})
                pending.append(identity)
                continue
            check(label+".released", None, d["open"])
            for kind, elapsed, amount in owed:
                leg = f"crew:{employee}:{train}:1:{kind}"
                check("crew.paid."+leg, True, leg in charges)
                fields(leg, charges.pop(leg), duty=identity, earned_at=times[-1], earned_by=d["released_by"],
                       kind=kind, quantity_ms=elapsed, cents=amount, rate_id="synthetic-crew", rate_version=1)
                entries[leg] = times[-1], -amount, "crew_pay", "crew:"+str(employee)
                cents += amount
    check("crew.journals", expected_count, len(duties))
    check("crew.spurious_pay", [], sorted(charges))
    fields("crew", pay, recognized_cents=cents, pricing_gaps=[], complete_for_reported_duties=not pending,
           pending_duties=pending)
    check("crew.cost", cents, r["commercial"]["recognized_crew_cost_cents"])
    return cents


def stock(ml, cents, unknown=False):
    return dict(millilitres=ml, known_cents=cents, total_cents=None if unknown else cents)


def fuel(r, arm, entries):
    """The opening 501 lot outlasts both cycles. Its second (purchased) lot must stay intact."""
    view, t = r["fuel"], r["until_ms"]
    ledger = r["commercial"]["fuel"]
    missing = arm == "missing"
    volume = {102: 100_000, 103: 100_000, 501: 100_003, 502: 100_003}
    basis = {102: 100_000, 103: 100_000, 501: 0 if missing else 70_001, 502: 70_001}
    source = {n: "opening:pad:2" if n == 502 else f"opening:locomotive:{n}" for n in volume}
    used, rem, latest = Counter(), Counter(), Counter()
    rows = view["events"]
    issued = ledger["issues"]
    unique(issued, "id", "issues")
    keys = [order(e["committed_by"]) for e in rows]
    check("meter.sequence", sorted(set(keys)), keys)
    sent, consumed_cents = 0, 0
    original_rows = 38 if t < 35_489_367 else 40
    check("meter.events", True, len(rows) >= original_rows)
    movements = [(1_000_000, "acquired", 1, "71", None, "100000"),
                 (2_000_000, "refuelled", 2, "81", "502", "100003"),
                 (25_000_000, "refuelled", 1, "82", "501", "20000")]
    check("fuel.supply", movements, [(q["committed_by"]["t"], q["kind"], q["pad"],
          q.get("refuel", q.get("supply")), q.get("locomotive"), q["millilitres"])
          for q in rows if q["kind"] != "consumed"])
    leg = "fuel:supply:71"
    entries[leg] = 1_000_000, -200_000, "fuel_purchase", "fuel-vendor"
    check("fuel.payable", [dict(at_ms=1_000_000, leg=leg, cents=-200_000, party="fuel-vendor",
                                family="fuel_purchase")], ledger["payables"])
    check("fuel.purchase", [dict(committed_by=rows[0]["committed_by"], id="71", leg=leg, pad=1,
                                 supplier="fuel-vendor", value=stock(100_000, 200_000))], ledger["acquisitions"])
    transfers = unique(ledger["transfers"], "id", "transfer")
    check("fuel.transfers", ["81", "82"], sorted(transfers))

    def parts(fragments):
        return [(p["lot"]["id"], p["from_ml"], p["to_ml"], p["cents"], p["basis_known"]) for p in fragments]

    for index, e in enumerate(rows):
        at = e["committed_by"]["t"]
        check("fuel.future", True, at <= t)
        if e["kind"] == "acquired":
            continue
        engine = int(e["locomotive"])
        if e["kind"] == "refuelled":
            pad, lot, ml, cost = (2, source[502], 100_003, 70_001) if engine == 502 else (1, "71", 20_000, 40_000)
            row = transfers[e["refuel"]]
            fields("transfer", row, committed_by=e["committed_by"], pad=pad,
                   locomotive=key(7, engine), value=stock(ml, cost))
            check("transfer.lot", [(lot, 0, ml, cost, True)], parts(row["fragments"]))
            continue
        train = int(e["train"])
        check("fuel.return", index >= original_rows, train == 61)
        fields("fuel.meter", e, kind="consumed", locomotive=str(ENGINES[train]), to_ms=at,
               ml_per_hour="3601", notch=8, light_engine=False)
        start = e["from_ms"]
        check("fuel.custody", True, latest[engine] <= start < at)
        if train == 61:
            check("fuel.return.start", DEPART if index == original_rows else latest[engine], start)
        latest[engine] = at
        ml, rem[engine] = divmod(rem[engine]+3601*(at-start), HOUR)
        check("fuel.meter.ml", str(ml), e["millilitres"])
        lo, hi = used[engine], used[engine]+ml
        check("fuel.opening_lot", True, hi < volume[engine])
        used[engine] = hi
        amount = hi*basis[engine]//volume[engine] - lo*basis[engine]//volume[engine]
        unknown = engine == 501 and missing and ml != 0
        row = issued[sent]
        fields(f"issue.{sent}", row, committed_by=e["committed_by"], train=key(2, train), locomotive=key(7, engine),
               to=at, value=stock(ml, amount, unknown), **{"from": start})
        slices = [(source[engine], lo, hi, None if unknown else amount, not unknown)] if ml else []
        check(f"issue.{sent}.lot", slices, parts(row["fragments"]))
        sent += 1
        consumed_cents += amount
    check("fuel.lines", sent, len(issued))
    expect_move = r.get("returned", {}).get("departure_event") is not None and t > DEPART
    check("fuel.return.usage", expect_move, len(rows) > original_rows)
    tanks = unique(view["tanks"], "locomotive", "tanks")
    check("tanks", sorted(map(str, volume)), sorted(tanks))
    pads = unique(view["pads"], "id", "pads")
    check("fuel.pads", {"1": "80000", "2": "0"}, {n: v["millilitres"] for n, v in pads.items()})
    expected = {1: stock(80_000, 160_000), 2: stock(0, 0)}
    lots = [("1", ("71", 20_000, 100_000, 160_000, True)), (key(7, 501), ("71", 0, 20_000, 40_000, True))]
    for n, original in volume.items():
        ml = original-used[n]+(20_000 if n == 501 else 0)
        fields(f"tank.{n}", tanks[str(n)], millilitres=str(ml), remainder=str(rem[n]), remainder_denominator=HOUR)
        cents = basis[n]-used[n]*basis[n]//original
        unknown = n == 501 and missing
        expected[key(7, n)] = stock(ml, cents+(40_000 if n == 501 else 0), unknown)
        lots.append((key(7, n), (source[n], used[n], original, None if unknown else cents, not unknown)))
    check("fuel.lots", sorted(lots), sorted((str(e["location"]["id"]), parts([e["fragment"]])[0])
                                            for e in ledger["closing_lots"]))
    check("fuel.stocks", len(expected), len(ledger["stocks"]))
    check("fuel.balances", {str(k): v for k, v in expected.items()},
          {str(x["location"]["id"]): x["value"] for x in ledger["stocks"]})
    check("fuel.gaps", ["missing_basis"] if missing else [], sorted({g["kind"] for g in ledger["gaps"]}))
    check("fuel.complete", not missing, ledger["complete"])
    opening = sum(basis.values())
    check("fuel.totals", dict(opening=stock(400_006, opening, missing), acquired=stock(100_000, 200_000),
          consumed=stock(used.total(), consumed_cents, missing),
          closing=stock(500_006-used.total(), opening+200_000-consumed_cents, missing)), ledger["totals"])
    check("fuel.volume", str(used.total()), view["consumed_ml"])
    expense = None if missing else consumed_cents
    check("fuel.expense", expense, r["commercial"]["recognized_modeled_fuel_cost_cents"])
    return expense


def earnings(book, loads, delivered, entries):
    unique(book["charges"], "charge", "billing")
    # Re-key by physical work too. A new leg or journal ID cannot rebill an arrival.
    invoices = [(q["shipment"], q["car"], q["line"]["code"]) for q in book["charges"]]
    check("billing.once", len(invoices), len(set(invoices)))
    charges = unique(book["charges"], "leg", "billing")
    totals = {8: 0, 81: 0}
    for (req, car), (arrival, detention) in delivered.items():
        slip = loads[req, car]
        tons = slip["instruction"]["load_kg"]//1_000
        amounts = [("linehaul", max(80, tons)*1500, arrival["t"], dict(kind="tons", tons=tons)),
                   ("fuel", 200*((3250-3000)//50), arrival["t"], dict(kind="fuel", index_mills=3250, steps=5))]
        if detention:
            placed, done = detention
            check("billing.elapsed", 1_200_000, done-placed)
            amounts.append(("demurrage", 2500, done, dict(kind="detention", days=1, elapsed_ms=done-placed)))
        for code, amount, tick, basis in amounts:
            leg = f"1:17:{req}:{car}:{code}"
            check("billing.missing."+leg, True, leg in charges)
            fields(leg, charges.pop(leg), shipment=SHIP[req], car=car, payer=17, arrival=arrival,
                   itinerary=slip["itinerary"], quote=slip["quote"], revision=car-1, earned_ms=tick,
                   line=dict(code=code, amount_cents=amount, basis=basis))
            totals[req] += amount
            entries[leg] = tick, amount, code, "17"
    check("billing.unearned", [], sorted(charges))
    fields("billing", book, pricing_gaps=[], recognized_cents=sum(totals.values()))
    return totals


def cash(book, t, held, entries):
    invoice = "1:17:8:1:linehaul"
    settlements = [] if held else [
        dict(at_ms=45_000_000, transfer="mill-receipt", kind="cash_moved", cents=80_000, party="17"),
        dict(at_ms=46_000_000, transfer="mill-receipt", kind="cash_applied", cents=60_000, id="apply-1", leg=invoice),
        dict(at_ms=60_000_000, transfer="mill-receipt", kind="cash_applied", cents=20_000, id="apply-2", leg=invoice),
    ]
    ends = sorted({min(t, CLOSE), t})
    periods = book["management"]["periods"]
    check("periods.through", ends, [p["through_ms"] for p in periods])
    previous, balance, credit, amounts = 0, 10_000, 0, {}
    summary = []
    for period, end in zip(periods, ends, strict=True):
        transfers = [v for v in settlements if previous < v["at_ms"] <= end]
        receipt = sum(v["cents"] for v in transfers if v["kind"] == "cash_moved")
        applied = sum(v["cents"] for v in transfers if v["kind"] == "cash_applied")
        credit += receipt-applied
        unapplied = [] if not credit else [dict(transfer="mill-receipt", party="17", moved_at_ms=45_000_000,
                                               original_cents=80_000, remaining_cents=credit)]
        check("cash.settlements", transfers, period["settlements"])
        fields("cash", period, opening_cash_cents=balance, receipts_cents=receipt, payments_cents=0,
               closing_cash_cents=balance+receipt, scheduled_close=end in (CLOSE, END), unapplied=unapplied)
        actual = unique(period["open_items"], "leg", "period")
        earned, cost = 0, 0
        for leg, (tick, value, family, party) in entries.items():
            if tick > end:
                continue
            opening = amounts.get(leg, 0)
            change = value if tick > previous else 0
            paid = applied if leg == invoice else 0
            amounts[leg] = opening + change - paid
            check("period.missing."+leg, True, leg in actual)
            fields("period."+leg, actual.pop(leg), family=family, party=party, recognized_at_ms=tick,
                   opening_cents=opening, recognized_cents=change, cash_applied_cents=paid,
                   written_off_cents=0, closing_cents=amounts[leg])
            earned += max(0, change)
            cost += max(0, -change)
        check("period.spurious", [], sorted(actual))
        balance += receipt
        previous = end
        summary.append(dict(through=end, earned=earned, pay_and_purchase=cost, cash=balance,
                            applied=applied, outstanding=amounts.get(invoice), credit=credit))
    return summary


def accounts(r, arm, loads, delivered, arrival):
    book, entries = r["commercial"], {}
    totals = earnings(book, loads, delivered, entries)
    wages = payroll(r, arm, arrival, entries)
    expense = fuel(r, arm, entries)
    cost = None if expense is None else wages+expense
    pending = book["crew_pay"]["pending_duties"]
    margin = None if cost is None or pending else sum(totals.values())-cost
    fields("operating", book, recognized_operating_cost_cents=cost,
           revenue_less_recorded_operating_cost_cents=margin)
    periods = cash(book, r["until_ms"], arm == "held", entries)
    return dict(earnings_by_request={str(k): v for k, v in totals.items()}, crew_cents=wages,
                fuel_cents=expense, fuel_ml=r["fuel"]["consumed_ml"], margin=margin, periods=periods)
