"""Kernel, batch and train-sheet assertions. Keep host timings out of identity."""
from collections import Counter
from fractions import Fraction

from freight_checks import check, decode, fields, unique
from readme_meet import actual, duration, geometry, example
from readme_simulations import from_previous, published, reference

COLD = {"resumed": "completed", "continued": "completed", "haulage-resume": "haulage-single",
        "fuel-resume": "fuel-single", "sheet-resume": "work-sheet", "work-resume": "after-work",
        "crew-resume": "crew-held-meet"}
BATCHES = {"ensemble": ("completed", 45), "haulage-batch": ("haulage-single", 46),
           "fuel-batch": ("fuel-single", 51), "crew-batch": ("crew-held-meet", 67),
           "work-batch": ("after-work", 57)}
ROLES = {"owner": (1, 1), "trackage": (2, 2), "haulage": (1, 2)}
CREWS = [("101", "102"), ("201", "202")]


def value(case, flag, default=None):
    return case.args[case.args.index(flag)+1] if flag in case.args else default


def admission(mode, record):
    check("roles.operation", mode, record["operation"])
    check("roles.carriers", [ROLES[mode]]*2,
          [(l["operating_carrier"], l["commercial_carrier"]) for l in record["legs"]])


def roles_are_not_traces(owner, trackage, haulage):
    runs = (owner, trackage, haulage)
    for mode, run in zip(ROLES, runs, strict=True):
        admission(mode, run["admission"])
        check("roles.operator", [ROLES[mode][0]], sorted({u["railroad"] for u in run["usage"]}))
    check("roles.trace", 1, len({r["trace"] for r in runs}))
    for key in ("input_digest", "checkpoint_digest"):
        check("roles." + key, 3, len({r[key] for r in runs}))


def motion(report):
    trains = unique(report["trains"], "train", "consist")
    arrivals = unique(report["car_arrivals"], "car", "arrival")
    d = cars = kg = 0
    for event in report["usage"]:
        train = trains[event["train"]]
        check("usage.mass_kg", train["gross_kg"], event["gross_kg"])
        span = int(event["distance_mm"])
        d += span
        cars += span * train["cars"]
        kg += span * int(train["gross_kg"])
    fields("movement", report["totals"], train_distance_mm=str(d), car_distance_mm=str(cars),
           gross_mass_distance_kg_mm=str(kg))
    if report["status"] == "completed":
        fields("completed", report, pending=0, cars=len(arrivals))
        for key, train in trains.items():
            stops = [a for a in arrivals.values() if a["train"] == key]
            check("arrival.count", train["cars"], len(stops))
            for row in stops:
                check("arrival.key", row["tick_ms"], row["committed_by"]["t"])
            if "planned_tail_clear_ms" in train:
                work = [u for u in report["usage"] if u["train"] == key]
                extra = duration(int(train["length_mm"]), int(train["speed_mm_per_s"]))
                clear = work[-1]["tick_ms"] + extra
                check("actual.clear_ms", [clear]*len(stops), [a["tick_ms"] for a in stops])
                check("retimed.clear_ms", train["planned_tail_clear_ms"], clear)


def assignments(case, report):
    trains = report["trains"]
    if "--equipment" in case.args:
        for rated, train in zip(report["equipment"]["trains"], trains, strict=True):
            fields("clearance", rated, train=train["train"], speed_mm_s=int(train["speed_mm_per_s"]))
            check("clearance.cars", train["cars"], len(rated["cars"]))
            check("clearance.spans", True, bool(rated["spans"]))
    if "--crew" in case.args:
        crew = report["crew"]
        plan = crew.get("plan", crew)
        check("crew.assignment", CREWS, [(c["engineer"], c["conductor"]) for c in plan["coverage"]])
        check("crew.executed", "--crew-pay" in case.args, "actual" in crew)
    if "--power" in case.args:
        first, second = report["power"]["assignments"]
        units = [u["locomotive"] for row in [first, second] for u in row["units"] if u["powered"]]
        check("powered.units", ["101", "101" if case.name == "cycle" else "201"], units)
        if case.name == "cycle":
            fields("sequence", report, schedule_kind="terminal_sequence", siding=None, siding_train=None)
            check("turnaround.ms", True, first["available_after_turnaround_ms"] <= second["departure_ms"])
            check("turnaround.terminal", first["to_anchor"], second["from_anchor"])
    if "--freight" in case.args and case.name != "cycle":
        check("retimed.force", [(10, 1380000, 11080), (9, 450000, 16000)],
              [(t["cars"], int(t["gross_kg"]), int(t["speed_mm_per_s"])) for t in trains])


def meter(report, source):
    check("notch8.ml_per_hour", 300001, source["rates"]["ml_per_hour"][8])
    speeds = {t["train"]: int(t["speed_mm_per_s"]) for t in report["trains"]}
    times = Counter()
    for u in report["usage"]:
        times[u["train"]] += duration(int(u["distance_mm"]), speeds[u["train"]])
    checked = report["fuel"]
    events = [e for e in checked["events"] if e["kind"] == "consumed"]
    measured = Counter()
    for event in events:
        fields("fuel.rate", event, ml_per_hour="300001", notch=8)
        measured[event["locomotive"]] += event["to_ms"] - event["from_ms"]
    if report["status"] == "completed":
        check("fuel.power_ms", [times[k] for k in sorted(times)], [measured["101"], measured["201"]])
        check("fuel.travel_ms", 4071417, sum(times.values()))
    whole = remainder = 0
    for ms in measured.values():
        debit, fraction = divmod(ms * 300001, 3600000)
        whole += debit
        remainder += fraction
    opening = sum(t["opening_ml"] for t in source["tanks"])
    added = sum(int(e["millilitres"]) for e in checked["events"] if e["kind"] == "refuelled")
    check("fuel.debits_ml", whole, sum(int(e["millilitres"]) for e in events))
    fields("fuel.summary", checked["summary"], consumed_ml=str(whole), sum_remainders=str(remainder),
           tank_ml=str(opening + added - whole), event_count=len(checked["events"]))


def possession(report):
    work = report["maintenance"]
    expected = [("proposed", 0), ("granted", 0), ("work_started", 60000), ("overrun", 225000),
                ("work_completed", 240000), ("released", 300000)]
    if report["events"] == 10:
        expected = expected[:4]
        fields("overrun", work["summary"], released=0, active=1, overruns=1)
        fields("unmoved", report, pending=47, usage=[], car_arrivals=[])
    check("possession.ms", expected, [(j["stage"], j["committed_by"]["t"]) for j in work["events"]])
    check("no_early_motion", True, all(r["tick_ms"] > 300000 for r in report["usage"]))


def pay(actual, terms, sheet, held, partial):
    summary = actual["summary"]
    released = 0 if partial else 4
    fields("duty", summary, reported=4, released=released, expected=4,
           checks_with_incomplete_history=0, checks_with_violation=0)
    fields("duty.pay", summary["pay"], pricing_gaps=0, pending_duties=4-released)
    posted = {}
    for commit in sheet["commits"]:
        for row in commit["action"].get("pay", []):
            employee = row["employee"]
            check("pay.unique", False, employee in posted)
            posted[employee] = (int(commit["key"]["t"]), row)
    rates = unique(terms["rates"], "employee", "rates")
    charges = {}
    for item in actual["pricing"]["charges"]:
        key = (item["duty"]["employee"], item["kind"])
        check("pay.single_leg", False, key in charges)
        charges[key] = item
    prices, elapsed = {}, 0
    for job in actual["journals"]:
        identity = job["employee"]
        person = str(int(identity[2:], 16))
        rate = rates[person]
        if partial:
            check("pay.open", None, job["released_by"])
            continue
        costs = {"start": rate["start_cents"]}
        table = {r["activity"]: r["cents_per_hour"] for r in rate["activities"]}
        clock = job["reported_by"]["t"]
        quantities = {"start": 0}
        for segment in job["closed"]:
            row = segment["record"]
            check("duty.continuity_ms", [clock, row["to"]], [row["from"], segment["closed_by"]["t"]])
            check("duty.open_ms", clock, segment["opened_by"]["t"])
            ms = row["to"]-clock
            elapsed += ms
            clock = row["to"]
            kind = "activity:" + row["activity"]
            quantities[kind] = ms
            costs[kind] = round(Fraction(ms * table[row["activity"]], 3600000))
        check("release.ms", clock, job["released_by"]["t"])
        for kind, cents in costs.items():
            item = charges.pop((identity, kind))
            fields("pay.charge", item, cents=cents, quantity_ms=quantities[kind], earned_by=job["released_by"],
                   earned_at=clock, rate_id=rate["id"], rate_version=rate["version"])
        prices[person] = sum(costs.values())
        at, row = posted.pop(person)
        check("pay.when", clock, at)
        fields("pay.sheet", row, cost_cents=str(prices[person]),
               components={k: str(v) for k, v in costs.items()})
    check("pay.unmatched", ({}, {}), (charges, posted))
    if not partial:
        check("pay.usd_cent", [8352, 6439, 9732, 7474] if held else [7902, 6089, 9282, 7124],
              [prices[str(p)] for p in (101, 102, 201, 202)])
        check("duty.employee_ms", str(elapsed), summary["closed_employee_ms"])
    check("pay.total_cents", None if partial else str(sum(prices.values())), summary["pay"]["complete_cost_cents"])


def sheet(case, report, inputs):
    path = published(case, "--train-sheet")
    if not path:
        return
    data = decode(path.read_bytes())
    fields("sheet", data, operation=report["admission"]["operation"],
           **{k: report[k] for k in ("input_digest", "topology_digest", "trace", "events", "pending",
                                    "status", "seed", "checkpoint_digest")})
    check("sheet.commits", data["events"], len(data["commits"]))
    times = [int(c["key"]["t"]) for c in data["commits"]]
    check("sheet.ordered_ms", sorted(times), times)
    check("sheet.frontier_ms", report["frontier_tick_ms"], times[-1])
    if "--crew-pay" in case.args:
        pay(report["crew"]["actual"], inputs["--crew-pay"], data,
            "--possessions" in case.args, report["pending"] > 0)
    if case.name in COLD:
        check("sheet.identical", from_previous(COLD[case.name], "--train-sheet"), path.read_bytes())


def snapshot_equivalence(case, report):
    if case.code == 4:
        fields("cut", report, status="cancelled", successful_manifest=False, aggregate=None, worlds=[], errors=[],
               checkpoint_scope="exported-raw-checkpoints")
        fields("cut.receipt", report["receipt"], kind="cancelled")
        fields("cut.progress", report["progress"], active=0, finished=0, enrolled=1)
        (row,) = report["checkpoints"]
        physical = row["physical"]
        checkpoint = published(case, "--checkpoint-dir")
        fields("snapshot", row["checkpoint"], path=str(checkpoint), bytes=checkpoint.stat().st_size,
               digest=physical["checkpoint_digest"])
        fields("cut.physical", physical, seed="42", status="paused", events=int(value(case, "--max-events")))
        check("cut.unfinished", True, physical["pending"] > 0)
        if case.name == "fuel-cut":
            fields("meter.cut", physical["fuel"], consumed_ml="166")
        if case.name == "work-cut":
            fields("work.cut", physical["maintenance"], active=1, overruns=1, released=0)
            fields("work.unmoved", physical["fuel"], consumed_ml="0")
    elif case.name in COLD:
        check("snapshot_equivalence.restored", reference(COLD[case.name]), report)


def same_world(physical, direct):
    fields("world.standalone", physical, **{k: direct[k] for k in (
        "input_digest", "trace", "checkpoint_digest", "totals", "events", "frontier_tick_ms", "topology_digest")})


def batch(case, report):
    fields("batch", report, schema="frr.physical-batch/v1", store_scope="process-local-memory")
    if case.code == 4:
        snapshot_equivalence(case, report)
        return dict(cancelled=True, committed=report["checkpoints"][0]["physical"]["events"])
    standalone, events = BATCHES[case.name]
    fields("batch", report, status="completed", successful_manifest=True, errors=[])
    check("aggregate", True, bool(report["aggregate"]))
    seeds = sorted(map(int, value(case, "--seeds").split(",")))
    check("batch.canonical", seeds, [int(v["seed"]) for v in report["worlds"]])
    fields("batch.progress", report["progress"], enrolled=len(seeds), finished=len(seeds), active=0)
    for row in report["worlds"]:
        p = row["physical"]
        fields("world", p, seed=row["seed"], status="completed", events=events, pending=0)
        check("world.snapshot", row["checkpoint"]["digest"], p["checkpoint_digest"])
        admission(value(case, "--operation", "owner"), row["assignments"]["admission"])
        if "--crew" in case.args:
            check("world.crew", CREWS, [(c["engineer"], c["conductor"]) for c in row["assignments"]["crew"]])
        if "--fuel" in case.args:
            fields("world.fuel", p["fuel"], consumed_ml="339285", tank_ml="4410715",
                   sum_remainders="3171417" if row["seed"] == "42" else "2871416")
        if "--possessions" in case.args:
            fields("world.work", p["maintenance"], released=1, overruns=1)
        if "--crew-pay" in case.args:
            fields("world.pay", p["crew_duties"]["pay"], complete_cost_cents="31997" if row["seed"] == "42" else "32025")
        if row["seed"] == "42" and case.name != "haulage-batch":
            same_world(p, reference(standalone))
    return dict(seeds=seeds, events_per_world=events)


def shift_traffic(topology, report, meet):
    check("traffic.unchanged", reference("completed"), {k: v for k, v in report.items() if k != "traffic"})
    traffic = report["traffic"]
    fields("traffic", traffic, route_length_mm=str(meet["route_mm"]), track_length_mm=str(meet["track_mm"]))
    links = unique(topology["links"], "id", "traffic.topology")
    yard = geometry(topology)[0]["id"]
    intervals = [(0, meet["head_ms"][0][0] + duration(250000, 15000), 600000),
                 (meet["head_ms"][1][-2], meet["tail_ms"][1], 900000)]
    total = 0
    for row, (start, end) in zip(traffic["windows"], [(0, 300000), (300000, 86400000)], strict=True):
        fields("traffic.window", row, start_ms=start, end_ms=end, status="complete")
        spans = unique(row["spans"], "link", "traffic")
        check("traffic.footprint", sorted(links), sorted(spans))
        unique(row["spans"], "unit", "traffic")
        kg_mm = train_ms = 0
        for key, span in spans.items():
            fields("traffic.link", span, kind=links[key]["kind"], length_mm=str(links[key]["length_mm"]))
            exits = [u for u in report["usage"] if u["unit"] == span["unit"] and start <= u["tick_ms"] < end]
            distance = sum(int(u["gross_kg"]) * int(u["distance_mm"]) for u in exits)
            fields("traffic.usage", span, head_exits=len(exits), gross_mass_distance_kg_mm=str(distance))
            kg_mm += distance
            train_ms += int(span["occupied_ms"])
        fields("traffic.totals", row, gross_mass_distance_kg_mm=str(kg_mm), train_span_ms=str(train_ms))
        total += kg_mm
        entered = [kg for a, _, kg in intervals if start <= a < end]
        occupied = sum(max(0, min(b, end) - max(a, start)) for a, b, _ in intervals)
        fields("traffic.yard", spans[yard], occupied_ms=str(occupied), entries=len(entered),
               entered_gross_kg=str(sum(entered)))
    check("traffic.partition", meet["gross_kg_mm"], total)


def check_physical(case, inputs, report):
    if case.command == "gen-topology":
        return dict(links=len(report["links"]), main_mm=sum(e["length_mm"] for e in geometry(report)))
    if case.command == "shortline_meet":
        return example(reference("topology"), report)
    if case.command == "run-physical-batch":
        return batch(case, report)
    stop = value(case, "--max-events")
    fields("single", report, schema="frr.physical-replay/v1", seed="42", card="gen:shortline-mini/v1",
           status="paused" if stop else "completed")
    if stop:
        check("cut.events", int(stop), report["events"])
        check("cut.pending", True, report["pending"] > 0)
    mode = value(case, "--operation", "owner")
    admission(mode, report["admission"])
    assignments(case, report)
    motion(report)
    if "--fuel" in case.args:
        meter(report, inputs["--fuel"])
    if "--possessions" in case.args:
        possession(report)
    if "--freight" not in case.args and not stop:
        topology = reference("topology")
        meet = actual(topology, report)
        if case.name == "shift-traffic":
            shift_traffic(topology, report, meet)
    if case.name == "haulage-meet":
        roles_are_not_traces(reference("completed"), reference("trackage"), report)
    if case.name == "haulage-single":
        # The README runs this batch first and the individual replay second.
        worlds = unique(reference("haulage-batch")["worlds"], "seed", "haulage")
        same_world(worlds["42"]["physical"], report)
    if case.name in ("after-work", "work-sheet", "crew-held-meet"):
        before = reference({"after-work": "before-work", "work-sheet": "base-sheet",
                            "crew-held-meet": "crew-normal"}[case.name])
        check("unchanged.tanks", before["fuel"]["tanks"], report["fuel"]["tanks"])
        previous = unique(before["car_arrivals"], "car", "counterfactual")
        check("work.delay_ms", [300000]*19, [a["tick_ms"]-previous[a["car"]]["tick_ms"]
                                             for a in report["car_arrivals"]])
    snapshot_equivalence(case, report)
    sheet(case, report, inputs)
    return dict(events=report["events"], cars=report["cars"], operation=mode,
                trace=report["trace"], gross_kg_mm=report["totals"]["gross_mass_distance_kg_mm"])
