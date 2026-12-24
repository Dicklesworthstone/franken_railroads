"""BDX-0041. Independent event, terminal, revenue and paired-service checks."""
from collections import Counter
from fractions import Fraction
from hashlib import sha256
import json


FINISH = 100_000_000
HORIZON = 50_000_000
# Governing instants fixed in advance for the six unmodified README inputs.
BOUNDARIES = {
    "terminal-handling": 30_026_135,
    "fuel": 2_000_000,
    "empty-fuel": 11_442_823,
    "empty-power": 10_534_159,
    "empty-crew": 12_342_822,
    "customer-cycle": 35_700_003,
}


class Mismatch(ValueError):
    def __init__(self, field, expected, actual):
        self.record = dict(field=field, expected=expected, actual=actual)
        super().__init__(f"{field}: expected {repr(expected)[:200]}, observed {repr(actual)[:200]}")


def check(field, expected, actual):
    if type(expected) is type(actual):
        if isinstance(expected, dict):
            check(field+".keys", sorted(expected), sorted(actual))
            for k, v in expected.items():
                check(f"{field}.{k}", v, actual[k])
            return
        if isinstance(expected, (list, tuple)):
            check(field+".length", len(expected), len(actual))
            for i, (a, b) in enumerate(zip(expected, actual, strict=True)):
                check(f"{field}[{i}]", a, b)
            return
        if actual == expected:
            return
    raise Mismatch(field, expected, actual)


def fields(label, row, /, **expected):
    # Positional-only, so a checked field may itself be named `label` or `row`
    # (the kernel spike report carries `label="HYPOTHESIS"`).
    for k, v in expected.items():
        if k not in row:
            raise Mismatch(label+"."+k, v, "<missing>")
        check(label+"."+k, v, row[k])


def unique(rows, key, where):
    result = {str(r[key]): r for r in rows}
    check(where+".unique_"+key, len(rows), len(result))
    return result


def sha(raw):
    return sha256(raw).hexdigest()


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def decode(raw):
    def fields_only(pairs):
        result = {}
        for k, v in pairs:
            if k in result:
                raise Mismatch(k, "unique JSON field", "duplicate")
            result[k] = v
        return result
    return json.loads(raw, object_pairs_hook=fields_only)


def header(report, at):
    fields("report", report, schema="frr.boarding-recovery/v2", until_ms=at, reality="no-claim",
           scope="synthetic_physical_onward_carriage_and_delivered_recovery")
    if at == FINISH:
        fields("report", report, status="completed", boarded=2, missed=1, connections_made=2)
        fields("physical", report["physical"], pending_movement_events=0, pending_terminal_events=0)
    elif at in BOUNDARIES.values() or at+1 in BOUNDARIES.values():
        fields("report", report, status="paused")


def service(report, ids):
    """Use the committed destination receipt and the original deadline."""
    srv = report["terminal_service"]
    arrivals = unique(report["onward"]["destination_arrivals"], "car", "arrivals")
    rows = unique(srv["cars"], "car", "terminal_service")
    check("service.denominator", sorted(ids), sorted(rows))
    check("service.arrived_subset", [], sorted(set(arrivals)-set(ids)))
    counts = Counter()
    for car, row in rows.items():
        at = report["until_ms"]
        if car in arrivals:
            receipt = arrivals[car]
            event = receipt["committed_by"]
            fields("arrival."+car, receipt, arrived_ms=event["t"], shipment=row["shipment"],
                   promise=row["promise"], promised_delivery_ms=row["promised_delivery_ms"])
            check("arrival."+car+".visible", True, row["released_ms"] <= event["t"] <= at)
            status = "arrived_late" if event["t"] > row["promised_delivery_ms"] else "arrived_on_time"
        else:
            event = None
            status = ("outside_execution" if car in ("21", "22") else
                      "overdue_without_arrival" if at > row["promised_delivery_ms"] else "awaiting_arrival")
        fields("service."+car, row, status=status, arrival_event=event)
        counts[status] += 1
    check("service.statuses", {k: counts[k] for k in ("arrived_late", "arrived_on_time", "outside_execution",
          "awaiting_arrival", "overdue_without_arrival")}, srv["counts"])
    check("service.released", len(ids), srv["released_cars"])
    return rows


def comparison(source, before, after, delta):
    horizon = before["until_ms"]
    check("matched.cutoff", horizon, after["until_ms"])
    releases = [(r["release"], r["promised_delivery_ms"]) for b in source["batches"]
                if b["at_ms"] <= horizon for r in b["requests"]]
    ids = [str(r["car"]) for r, _ in releases]
    check("demand", ["1", "2", "21", "22"], ids)
    a, b = (service(side, ids) for side in (before, after))
    expected, paired = [], []
    for release, due in releases:
        car = str(release["car"])
        identity = dict(car=car, shipment=str(release["shipment"]), promise=str(release["promise"]),
                        promised_delivery_ms=due)
        sides = []
        for row in (a[car], b[car]):
            fields("matched."+car, row, **identity)
            sides.append(dict(status=row["status"], arrival_event=row["arrival_event"]))
        x, y = (side["arrival_event"] for side in sides)
        difference = None
        if x is not None and y is not None:
            paired.append(y["t"]-x["t"])
            difference = str(paired[-1])
        expected.append(dict(**identity, baseline=sides[0], candidate=sides[1],
                             candidate_minus_baseline_ms=difference))
    check("matched.cars", expected, delta["cars"])
    fields("matched", delta, schema="frr.terminal-service-comparison/v1", reality="no-claim",
           until_ms=horizon, released_cars=len(ids), both_arrived=len(paired),
           without_paired_arrival=len(ids)-len(paired), paired_total_delta_ms=str(sum(paired)) if paired else None,
           candidate_earlier=sum(v < 0 for v in paired), candidate_later=sum(v > 0 for v in paired),
           unchanged_arrival=paired.count(0))
    for label, row in (("baseline", before), ("candidate", after)):
        fields(label, delta[label], status=row["status"], input_digest=row["input_digest"],
               counts=row["terminal_service"]["counts"])
    if horizon == HORIZON:
        check("documented.deltas", [9_053_557, 5_805_814], paired)
        for row in (before, after):
            states = [(r["car"], r["status"], r["made_connection"]) for r in row["onward"]["executions"]]
            check("connections", [("1", "arrived", True), ("2", "missed", False),
                  ("2", "arrived", True)], states)
    return dict(cars=expected, paired=paired, without_pair=len(ids)-len(paired))


def handling(source, report):
    terms, = source["commercial"]["terminal_handling"]["contracts"]
    physical = unique(report["physical"]["terminal_completions"], "car", "handling")
    book = report["commercial"]["terminal_handling"]
    charges = unique(book["charges"], "leg", "terminal_handling")
    work = {str(r["car"]): r["duration_ms"] for r in source["physical"]["jobs"]}
    check("handling.cars", sorted(work), sorted(physical))
    check("handling.lines", 2*len(work), len(charges))
    check("handling.jobs", len(work), len(book["jobs"]))
    expected = 0
    for car, row in physical.items():
        arrival, start, end = row["arrived_by"], row["started_by"], row["finished_by"]
        took = end["t"]-start["t"]
        check("handling."+car+".work_ms", work[car], took)
        fields("handling."+car, row, work_ms=str(took), queue_ms=str(start["t"]-arrival["t"]),
               train="1", yard=terms["yard"])
        jid = f"03{int(car):014x}"
        job, = [j for j in book["jobs"] if j["car"] == jid]
        fields("job."+car, job, arrival=arrival, started=start, completed=end, work_ms=took,
               server=row["server"], yard=f"0d{row['yard']:08x}", train=f"02{int(row['train']):014x}")
        for kind, ms, value in (("job", 0, terms["per_job_cents"]),
                                ("work", took, round(Fraction(took*terms["cents_per_hour"], 3_600_000)))):
            line, = [v for v in charges.values() if v["kind"] == kind and v["handling"]["car"] == jid]
            fields("handling."+car+"."+kind, line, contract_id=terms["id"], contract_version=terms["version"],
                   payer=terms["payer"], payee=terms["payee"], source=job, quantity_ms=ms, earned_by=end,
                   earned_at=end["t"], cents=value)
            fields("job.identity", line["handling"], car=jid, yard=job["yard"], train=job["train"], arrival=arrival)
            expected += value
    check("handling.nonzero_queue", True, any(int(j["queue_ms"]) > 0 for j in physical.values()))
    check("handling.cost", 3800, expected)
    fields("handling", book, recognized_cents=expected, pending=False, pricing_gaps=[], excluded_jobs=[])
    fields("commercial", report["commercial"], recognized_terminal_handling_cost_cents=expected)
    return expected


def returns(source, report):
    state = report["unloading"]
    seen = unique(state["inventory"], "car", "returned")
    prior = unique(source["unloading"]["inventory"], "car", "prior")
    released = unique(report["commercial"]["released_cars"], "car", "loads")
    jobs = unique(source["unloading"]["jobs"], "car", "jobs")
    check("return.identity", sorted(jobs), sorted(seen))
    check("return.order", ["1", "2"], [r["car"] for r in state["cars"]])
    previous, total = 0, 0
    for row in state["cars"]:
        car = row["car"]
        job = jobs[car]
        load = released[car]
        start, placed, end, known = (row[k+"_event"]["t"] for k in ("started", "placed", "completed", "reported"))
        check("return."+car+".spot", True, start >= max(row["setout_event"]["t"], previous))
        check("return."+car+".clock", [job["spot_ms"], job["unload_ms"], job["report_lag_ms"]],
              [placed-start, end-placed, known-end])
        kg = load["instruction"]["load_kg"]
        fields("return."+car, row, status="released_empty", spot=0, site=job["site"], remaining_load_kg=0,
               unloaded_kg=kg, release_to_empty_ms=str(end-load["released_ms"]), arrival_event=load["arrival"],
               shipment=load["shipment"], promise=load["promise"], itinerary=load["itinerary"])
        check("inventory."+car, dict(prior[car], yard=row["yard"], available_ms=end, reported_ms=known), seen[car])
        previous, total = end, total+kg
    fields("unloading", state, reported_empty_cars=2, unloaded_cars=2, occupied_spots=0,
           unloaded_kg=str(total), pending=False)
    return dict(unloaded_kg=total, returned=sorted(seen))


def revenue(source, report):
    commercial = report["commercial"]
    rates = source["commercial"]["offers"][0]["rate"]
    tariff, index = rates["linehaul"], rates["fuel"]
    tons = max(tariff["minimum_tons"], tariff["weight_kg"]//1000)
    mean = round(Fraction(sum(index["weekly_mills"]), len(index["weekly_mills"])))
    steps = (mean-index["strike_mills"])//index["step_mills"]
    billed = dict(linehaul=tariff["cents"]*tons, fuel=steps*index["basis"]["miles"]*index["basis"]["cents_per_step"])
    if "demurrage" in rates:
        billed["demurrage"] = rates["demurrage"]["first_cents"]
    loads = unique(commercial["released_cars"], "car", "released")
    arrives = service(report, ["1", "2", "21", "22"])
    check("released.cars", ["1", "2"], sorted(loads))
    check("charges.count", 2*len(billed), len(commercial["charges"]))
    ledger = {}
    for car, row in loads.items():
        event = arrives[car]["arrival_event"]
        fields("released."+car, row, arrival=event, shipment=arrives[car]["shipment"], promise=arrives[car]["promise"])
        for kind, amount in billed.items():
            charge, = [r for r in commercial["charges"] if r["car"] == int(car) and r["line"]["code"] == kind]
            when = event["t"]
            if kind == "demurrage":
                unload, = [r for r in report["unloading"]["cars"] if r["car"] == car]
                when = unload["completed_event"]["t"]
                fields("demurrage.basis", charge["line"]["basis"], days=1, elapsed_ms=when-unload["placed_event"]["t"])
            fields("charge."+car+"."+kind, charge, earned_ms=when, arrival=event, shipment=int(row["shipment"]),
                   itinerary=row["itinerary"], quote=row["quote"])
            check("charge."+car+"."+kind+".amount", amount, charge["line"]["amount_cents"])
            ledger[charge["leg"]] = (when, amount)
    total = 2*sum(billed.values())
    fields("commercial", commercial, recognized_cents=total, pending=False, currency="USD")
    return total, ledger


def cash(source, report, gross, ledger):
    commercial = report["commercial"]
    config = source["commercial"]["management"]
    for key in ("crew_pay", "terminal_handling"):
        for row in commercial.get(key, {}).get("charges", []):
            ledger[row["leg"]] = (row["earned_at"], -row["cents"])
    for row in commercial.get("fuel", {}).get("payables", []):
        ledger[row["leg"]] = (row["at_ms"], row["cents"])
    periods = commercial["management"]["periods"]
    check("management.closes", config["close_ms"], [p["through_ms"] for p in periods])
    for p in periods:
        cutoff = p["through_ms"]
        cashflows = [r for r in config["settlements"] if r["at_ms"] <= cutoff]
        closing = config["opening_cash_cents"] + sum(r["cents"] for r in cashflows if r["kind"] == "cash_moved")
        check("cash."+str(cutoff), closing, p["closing_cash_cents"])
        items = unique(p["open_items"], "leg", "open_items")
        check("leg.coverage", sorted(k for k, v in ledger.items() if v[0] <= cutoff), sorted(items))
        for leg, item in items.items():
            at, value = ledger[leg]
            applied = sum(r["cents"] for r in cashflows if r["kind"] == "cash_applied" and r["leg"] == leg)
            balance = value - applied if value > 0 else value + applied
            fields("ledger."+leg, item, closing_cents=balance, recognized_at_ms=at)
    costs = sum(commercial.get(k, 0) for k in ("recognized_crew_cost_cents",
                "recognized_modeled_fuel_cost_cents", "recognized_terminal_handling_cost_cents"))
    if "recognized_operating_cost_cents" in commercial:
        fields("operating", commercial, recognized_operating_cost_cents=costs,
               revenue_less_recorded_operating_cost_cents=gross-costs)
    return dict(gross_cents=gross, priced_cents=costs, closing_cash_cents=closing, legs=len(ledger))
