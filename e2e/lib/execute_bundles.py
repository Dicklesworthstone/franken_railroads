"""BDX-0064. Compare the booked day with actual custody, work and release."""

import argparse
import os
import subprocess
import sys
from collections import Counter, defaultdict
from copy import deepcopy
from heapq import heappop, heappush
from itertools import pairwise
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from freight_journey import Execution, digest_file, executable, write
from order_oracle import (
    ARMS,
    EARLY,
    FEEDER,
    LATE,
    PIN,
    Divergence,
    arm_bytes,
    decode,
    encode,
    facts,
    fixture,
    native_rows,
    same,
    sha,
)
from order_oracle_checks import check_arm
from order_timing import INDICES, reference

FILE = Path(__file__).resolve().parents[2] / "fixtures/shortline/execute-bundles.json"
DAY = decode(FILE.read_bytes())["world"]
STAGE, BACK = "preposition", "follow-on"
BITS = {FEEDER: 1, STAGE: 2, EARLY: 4, LATE: 8}
DUTIES = {d["service"]: d for d in DAY["fleet"]}
ACCOUNTS = {a["order"]: a for a in DAY["accounts"]}
DENIALS = {
    "stage_track": (6, STAGE, "protected_track"),
    "feeder_power": (5, FEEDER, "unserviceable_locomotive"),
    "early_crew": (6, EARLY, "crew_hold"),
    "early_power": (5, EARLY, "unserviceable_locomotive"),
    "late_track": (10, LATE, "protected_track"),
    "late_fuel": (9, LATE, "tank_shortage"),
    "late_crew": (9, LATE, "crew_hold"),
    "return_power": (5, BACK, "unserviceable_locomotive"),
    "late_report": (6, BACK, "release_not_observed"),
    "early-train-late-report": (4, BACK, "release_not_observed"),
    "terminal_closed": (5, None, "loading_window"),
    "finish_at_cutoff": (6, None, "missed_close"),
}
BOUNDARIES = ("before_report", "after_reservation", "after_feeder")
IDLE = {"idle-stage": (0, "stage_track"), "idle-late": (4, "late_crew"), "idle-return": (1, "return_power")}
NEGATIVES = {
    "idle-stage": "denial has no scheduled preposition",
    "idle-late": "denial has no booked target",
    "idle-return": "denial has no booked target",
    "merge-customers": "customer relationship differs from the authored crosswalk",
    "reuse-unit": "duplicate named duty or equipment",
    "double-debit": "stale or altered bundle checkpoint",
    "alter-clock": "stale or altered bundle checkpoint",
}
OUTPUT_FAULTS = {
    "clone-car": "custody",
    "free-power": "power",
    "late-load": "loading",
    "double-load-spot": "terminal",
    "double-unload-spot": "terminal",
    "foreign-arrival": "terminal",
    "early-return": "eligibility",
    "lose-bill": "bill",
    "misdate-fuel": "bill",
    "swap-work": "bill",
    "wrong-customer": "customer",
    "drift-101": "timing",
    "invent-fill": "delivery",
    "overlap-track": "track",
}
BINDING = "reference-binding"
PLANTS = {BINDING: "binding", **OUTPUT_FAULTS}
PLANT = os.environ.get("FRR_EXECUTE_BUNDLES_PLANT", "")
STEPS = ("reference", BINDING, *ARMS, *DENIALS, *BOUNDARIES, *NEGATIVES, *OUTPUT_FAULTS, "coverage")


def plan(predicate):
    if PLANT and PLANT not in PLANTS:
        raise ValueError("unknown bundle defect")
    return {
        "bead": "BDX-0064",
        "byte_budget": 64 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "source_sha256": PIN,
            "world_sha256": digest_file(FILE),
            "seed": DAY["seed"],
            "arms": ARMS,
            "denials": DENIALS,
            "checkpoints": BOUNDARIES,
            "refusals": NEGATIVES,
            "plants": PLANTS,
            "reality": "no-claim",
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "fixture_id": PIN,
                "required": True,
                "predicate": predicate,
                "record": ["case_id", "inputs", "expected", "observed", "runs", "first_mismatch", "counts"],
            }
            for n in STEPS
        ],
    }


def read(path):
    return decode(Path(path).read_bytes())


def check_refusal(label, command, reason, code, out, err):
    # Different invalid scenarios share an exit code and sometimes a phrase.
    # A missing customer map cannot prove a mismatched customer was caught.
    same("refusal", label, [2, 0, f"{command}: {reason}\n"], [code, len(out), err])
    return {"refused": reason}


def ask(ex, label, card, refusal=None, command="execute-bundles"):
    data = card if isinstance(card, bytes) else encode(card)
    code, out, err = ex.invoke(label, [command, "--scenario", ex.save(label, data)])
    if refusal is not None:
        return check_refusal(label, command, refusal, code, out, err)
    same("process", label, [0, ""], [code, err])
    return decode(out)


def card(mask, lag=0, wait=0, denial="none", **options):
    return dict(world=DAY, case={"mask": mask, "lag_ms": lag, "wait_ms": wait, "denial": denial}, **options)


def schedule():
    rows = {s["name"]: deepcopy(s) for s in decode(fixture())["timetable"]["services"]}
    for row in rows.values():
        for field in ("cutoff_ms", "depart_ms", "arrive_ms"):
            row[field] += DAY["opening_ms"]
    rows.update({STAGE: DAY["preposition"], BACK: DAY["return_service"]})
    return rows


def geometry(topology):
    """An independent shortest-distance calculation over the generated links."""
    sites = {s["site"]: s["anchor"] for s in topology["sites"]}
    yards = {
        1: topology["yard"],
        **{i: sites[f"customer-{c}"] for i, c in enumerate(DAY["yard_customers"], 2)},
    }
    graph = defaultdict(list)
    for link in topology["links"]:
        a, b, n = link["from"], link["to"], link["length_mm"]
        graph[a].append((b, n))
        graph[b].append((a, n))
    routes = {}
    for name, row in schedule().items():
        origin, destination = yards[row["from"]], yards[row["to"]]
        queue, seen = [(0, origin)], set()
        while queue:
            n, at = heappop(queue)
            if at in seen:
                continue
            seen.add(at)
            if at == destination:
                routes[name] = n
                break
            for to, length in graph[at]:
                heappush(queue, (n + length, to))
        same("track", name + ".connected", True, name in routes)
        # A timing lower bound, not a movement or performance certificate.
        span = row["arrive_ms"] - row["depart_ms"] - DAY["terminal"]["setout_ms"]
        same("track", name + ".distance_bound", True, routes[name] + 58000 <= 16 * span)
    return yards, routes


def dated(value):
    """Translate only timestamps. Keep durations and the service day fixed."""
    if isinstance(value, list):
        return [dated(row) for row in value]
    if not isinstance(value, dict):
        return value
    ticks = {
        "available_ms",
        "reported_ms",
        "at_ms",
        "evaluated_at_ms",
        "window_start_ms",
        "window_end_ms",
        "cutoff_ms",
        "depart_ms",
        "arrive_ms",
        "delivery_ms",
        "loaded_ready_ms",
        "loading_start_ms",
        "supplied_ms",
    }
    return {k: v + DAY["opening_ms"] if k in ticks else dated(v) for k, v in value.items()}


def census(ex):
    grid = ask(ex, "grid", fixture(), command="compare-car-orders")
    rows = native_rows(grid)
    for key, row in rows.items():
        check_arm(key, row)
        # Independently replay the desk on the physical clock. Only digest
        # identities may change. Check every decision, refusal, leg, original
        # window, debit and retry, including the late report for car 4.
        absolute = dated(decode(arm_bytes(key)))
        actual = ask(ex, key, absolute, command="assign-car-orders")
        same("absolute_calendar", key, dated(facts(row["report"])), facts(actual))
    code, out, err = ex.invoke(
        "topology", ["gen-topology", "--card", DAY["card"], "--seed", str(DAY["seed"])]
    )
    same("process", "topology", [0, ""], [code, err])
    _, distances = geometry(decode(out))
    traces = reference(rows)["trajectories"]
    fixed = [t for t in traces if t["world"]["encoding"] in (0, 3)]
    filled = sum(t["distinct_fills"] == 3 for t in fixed)
    four = sum(
        any(a["car"] == "4" for o in row["report"]["orders"] for a in o["assignments"])
        for row in rows.values()
    )
    same("census", "unaltered booked controls", [96, 36, 60], [len(fixed), filled, four])
    return {
        "arms": len(rows),
        "absolute_replays": len(rows),
        "three_booked": filled,
        "car_four_booked": four,
        "shortest_mm": distances,
    }


def expected(rows, case):
    mask, lag, wait = case["mask"], case["lag_ms"], case["wait_ms"]
    if case["denial"] == "stage_track":
        mask &= ~2
    row = rows[INDICES[lag, wait, mask]]
    timing = next(
        t
        for t in reference(rows)["trajectories"]
        if t["world"] == {"mask": mask, "lag_ms": lag, "encoding": wait * 3}
    )
    manifest = defaultdict(list)
    if mask & 2:
        manifest[STAGE] = [(None, 3)]
    for order in row["report"]["orders"]:
        for a in order["assignments"]:
            cargo = (int(order["order"]), int(a["car"]))
            if a["empty"]:
                manifest[FEEDER].append(cargo)
            manifest[a["loaded"]["legs"][0]["name"]].append(cargo)
    return timing, manifest


def clock(event):
    return event["t"]


def terminal_spots(report, trains):
    """Rebuild finite spot occupancy from movement and facility events."""
    terms = DAY["terminal"]
    visits = defaultdict(list)
    for job in report["loading"]:
        if job["status"] == "loaded":
            spot = job["spot"]
            same("terminal", "loading spot", True, type(spot) is int and 0 <= spot < terms["loading_spots"])
            visits["load", 7, spot].append((clock(job["start"]), clock(job["finish"]), job["car"]))
    for row in report["deliveries"]:
        service, spot = row["service"], row["spot"]
        train = trains[service]
        site = terms["return_destination_site" if service == BACK else "destination_site"]
        same("terminal", service + ".destination", site, row["site"])
        same("terminal", service + ".spot", True, type(spot) is int and 0 <= spot < terms["delivery_spots"])
        same("terminal", service + ".arrival", train["arrival_event"], row["arrival"])
        same("terminal", service + ".setout", train["custody"][1]["event"], row["setout"])
        start = clock(row["start"])
        placed = start + terms["spot_ms"]
        completed = placed + terms["unload_ms"]
        lag = terms["report_ms"]
        if (
            report["case"]["denial"] == "late_report"
            and service != BACK
            and row["car"] == DAY["follow_on"]["car"]
        ):
            lag = DAY["follow_on"]["decision_ms"] - train["depart_ms"]
        same(
            "terminal",
            service + ".work",
            [clock(row["arrival"]) + terms["setout_ms"], placed, completed, completed + lag],
            [clock(row[k]) for k in ("setout", "placed", "completed", "release")],
        )
        same("terminal", service + ".response", True, clock(row["setout"]) < start)
        visits["unload", site, spot].append((start, completed, row["car"]))
    for resource, intervals in visits.items():
        for (_, finish, prior), (start, _, car) in pairwise(sorted(intervals)):
            same("terminal", f"{resource}: car {prior} before {car}", True, finish <= start)


def resources(run, duty, yards, distances, links, occupied):
    name = run["service"]
    trip = schedule()[name]
    same(
        "track",
        name + ".clock",
        [trip[k] for k in ("from", "to", "cutoff_ms", "depart_ms", "arrive_ms")],
        [run[k] for k in ("from", "to", "cutoff_ms", "depart_ms", "due_ms")],
    )
    same(
        "power", name + ".identity", [duty["train"], duty["locomotive"]], [run["train"], run["locomotive"]]
    )
    here, head, distance = yards[run["from"]], run["depart_ms"], 0
    for seq, step in enumerate(run["reserved_track"]):
        where = f"{name}.{seq}"
        link = links[step["link"]]
        same("track", where + ".continuity", [here, head], [step["from"], step["enter_ms"]])
        same(
            "track",
            where + ".geometry",
            sorted([link["from"], link["to"]]),
            sorted([step["from"], step["to"]]),
        )
        same("track", where + ".occupancy", True, head < step["exit_ms"] < step["rear_clear_ms"])
        same("track", where + ".exclusive", True, occupied.get(step["link"], 0) <= head)
        occupied[step["link"]] = step["rear_clear_ms"]
        distance += link["length_mm"]
        here, head = step["to"], step["exit_ms"]
    same("track", name + ".path", [yards[run["to"]], distances[name]], [here, distance])
    if not run["completed"]:
        return
    last = run["reserved_track"][-1]["rear_clear_ms"]
    same(
        "track",
        name + ".execution",
        [str(distance), run["depart_ms"], last],
        [run["distance_mm"], clock(run["departure_event"]), clock(run["arrival_event"])],
    )
    same("custody", name + ".setout", True, last < clock(run["custody"][1]["event"]) <= run["due_ms"])
    same(
        "custody",
        name + ".pickup",
        True,
        run["cutoff_ms"] < clock(run["custody"][0]["event"]) < run["depart_ms"],
    )
    same(
        "consist",
        name,
        180000 + len(run["cars"]) * (30000 if name in (FEEDER, STAGE) else 120000),
        run["planned_gross_kg"],
    )
    (fleet,) = run["power"]["fleet"]
    same(
        "power",
        name + ".custody",
        [str(duty["locomotive"]), True, yards[run["to"]], str(duty["train"])],
        [fleet["locomotive"], fleet["serviceable"], fleet["at_anchor"], fleet["last_train"]],
    )
    (coverage,) = run["crews"]["coverage"]
    same(
        "crew",
        name + ".named",
        [str(duty["engineer"]), str(duty["conductor"]), run["depart_ms"]],
        [coverage["engineer"], coverage["conductor"], coverage["requested_departure_ms"]],
    )
    same(
        "crew",
        name + ".released",
        True,
        coverage["called_ms"] < coverage["report_ms"] < run["depart_ms"] < last < coverage["release_ms"],
    )
    same(
        "crew",
        name + ".commits",
        2,
        sum(row["released_by"] is not None for row in run["crews"]["actual_duties"]),
    )
    (tank,) = run["fuel"]["tanks"]
    consumed, remainder = divmod((head - run["depart_ms"]) * DAY["fuel_rates"]["ml_per_hour"][8], 3600000)
    same(
        "fuel",
        name,
        [consumed, remainder, duty["tank_ml"] - consumed],
        [int(run["fuel"]["consumed_ml"]), int(tank["remainder"]), int(tank["millilitres"])],
    )


def obligations(report):
    """Rebuild incurred work from movement events, independently of the cash totals."""
    prices = DAY["prices_usd_cents"]
    charges = {}

    def add(service, kind, orders, units, price, at, evidence):
        key = (service, kind, tuple(sorted(orders)))
        same("bill", str(key) + ".unique", False, key in charges)
        charges[key] = (units, prices[price] * units, at, evidence)

    calendar = schedule()
    for service, bit in {**BITS, BACK: 0}.items():
        if bit and not report["case"]["mask"] & bit:
            continue
        duty = DUTIES[service]
        promise = {
            "unit": duty["locomotive"],
            "engineer": duty["engineer"],
            "conductor": duty["conductor"],
            "train": duty["train"],
            "capacity": duty["car_limit"],
            "depart_ms": calendar[service]["depart_ms"],
            "arrive_ms": calendar[service]["arrive_ms"],
        }
        add(service, "commitment", [], 1, service.replace("-", "_"), DAY["prepare_ms"], promise)
    for train in report["trains"]:
        name = train["service"]
        if "crews" in train:
            (call,) = train["crews"]["coverage"]
            events = [duty["reported_by"] for duty in train["crews"]["actual_duties"]]
            add(name, "crew_call", train["orders"], 1, "crew_call", call["called_ms"], events)
            fuel = int(train["fuel"]["consumed_ml"])
            if fuel:
                events = [
                    [e["committed_by"], int(e["millilitres"]), e["unit"]] for e in train["fuel"]["events"]
                ]
                same("bill", name + ".meter", fuel, sum(e[1] for e in events))
                add(name, "fuel_ml", train["orders"], fuel, "per_ml", clock(events[-1][0]), events)
        for work in train.get("custody", []):
            add(
                name,
                work["action"],
                train["orders"],
                len(train["cars"]),
                "switch_per_car",
                clock(work["event"]),
                work["event"],
            )
    services = {
        o: r["service"] for r in report["reservations"] if r["service"] != FEEDER for o in r["orders"]
    }
    for job in report["loading"]:
        if job["status"] == "loaded":
            add(
                services[job["order"]],
                "load",
                [job["order"]],
                1,
                "load_per_car",
                clock(job["finish"]),
                job["finish"],
            )
    if "assignment" in report["follow_on"]:
        finish = report["follow_on"]["finish"]
        add(BACK, "load", [103], 1, "load_per_car", clock(finish), finish)
    for row in report["deliveries"]:
        add(
            row["service"],
            "unload",
            [row["source"]["order"]],
            1,
            "unload_per_car",
            clock(row["completed"]),
            row["completed"],
        )
    for oid in map(int, report["backlog"]):
        add(
            BACK if oid == 103 else "original",
            "backlog",
            [oid],
            1,
            "backlog_per_order",
            DAY["horizon_ms"],
            {"order": oid, "reason": report["backlog"][str(oid)]},
        )
    ledger = report["obligations"]
    operating, returning, unpaid = prices["opening"], prices["follow_on_opening"], 0
    ids = set()
    same(
        "bill",
        "price basis",
        ["USD_cent", operating, returning],
        [ledger["unit"], ledger["opening"], ledger["follow_on_opening"]],
    )
    sequence = [(r["at_ms"], r["id"]) for r in ledger["entries"]]
    same("bill", "chronology", sorted(sequence), sequence)
    for row in ledger["entries"]:
        key = (row["service"], row["kind"], tuple(sorted(row["orders"])))
        same("bill", row["id"], True, row["id"] not in ids and bool(row["source"]) and key in charges)
        ids.add(row["id"])
        evidence = row["source"]
        if row["kind"] == "fuel_ml":
            evidence = [[e["committed_by"], e["kind"]["millilitres"], e["kind"]["unit"]] for e in evidence]
        same(
            "bill",
            row["id"] + ".incurred",
            list(charges.pop(key)),
            [row["quantity"], row["amount_cents"], row["at_ms"], evidence],
        )
        same("bill", row["id"] + ".paid", row["kind"] != "backlog", row["cleared"])
        same("bill", row["id"] + ".horizon", True, DAY["prepare_ms"] <= row["at_ms"] <= DAY["horizon_ms"])
        if not row["cleared"]:
            unpaid += row["amount_cents"]
        elif row["service"] == BACK:
            returning -= row["amount_cents"]
        else:
            operating -= row["amount_cents"]
    same("bill", "unmatched", [], list(map(str, charges)))
    same(
        "bill",
        "cash and unpaid",
        [operating, returning, unpaid],
        [ledger["cash"], ledger["follow_on_cash"], ledger["unpaid"]],
    )


def verify(report, case, rows, topology):
    same(
        "schema",
        "arm",
        [
            "frr.execute-bundles/v1",
            "evaluator_only",
            "no-claim",
            case,
            "complete",
            PIN,
            DAY["id"],
            DAY["seed"],
            topology["topology_digest"],
            DAY["opening_ms"],
            DAY["horizon_ms"],
        ],
        [
            report[k]
            for k in (
                "schema",
                "scope",
                "reality",
                "case",
                "through",
                "source_sha256",
                "world",
                "seed",
                "topology",
                "opening_ms",
                "horizon_ms",
            )
        ],
    )
    timing, manifest = expected(rows, case)
    same("timing", "book", timing, report["decision"]["timing"])
    same("customer", "mapping", DAY["accounts"], report["accounts"])
    denial = case["denial"]
    blocked, reason = DENIALS[denial][1:] if denial in DENIALS else (None, None)
    same(
        "refusal",
        "typed",
        [[blocked, reason]] if blocked else [],
        [[r["service"], r["reason"]] for r in report["refusals"]],
    )
    same("custody", "staged", STAGE in manifest, report["staged"])
    source = decode(fixture())
    stock = {car["car"]: car["yard"] for car in source["inventory"]}
    reports = [
        {
            "car": c["car"],
            "yard": 2 if c["car"] == 3 and STAGE in manifest else c["yard"],
            "reported_ms": DAY["opening_ms"]
            + (case["lag_ms"] if c["car"] == 3 and STAGE in manifest else c["reported_ms"]),
        }
        for c in source["inventory"]
    ]
    same("timing", "delivered stock", reports, report["decision"]["reports"])
    capacities = {r["service"]: r["cars"] for r in source["capacities"]}
    expected_debits = {
        s: [n + int(bool(case["mask"] & BITS[s])), sorted(oid for oid, _ in manifest[s])]
        for s, n in capacities.items()
    }
    actual = {r["service"]: [r["capacity"], sorted(r["orders"])] for r in report["reservations"]}
    same("booking", "frozen capacity", expected_debits, {k: v for k, v in actual.items() if k != BACK})
    same(
        "booking",
        "all debits",
        True,
        all(r["booked"] == len(r["orders"]) <= r["capacity"] for r in report["reservations"]),
    )
    same("booking", "unique", len(actual), len(report["reservations"]))
    # Empty cars never reaching the mill remain backlogged. Finishing at the
    # early cutoff misses that train, while a later departure can still run.
    lost = {oid for oid, _ in manifest[FEEDER]} if blocked == FEEDER else set()
    valid = {oid for s in (EARLY, LATE) for oid, _ in manifest[s] if oid not in lost}
    loaded = set()
    owner = {}
    for job in report["loading"]:
        oid = job["order"]
        owner[oid] = job["car"]
        same("loading", "status", "no_window" if denial == "terminal_closed" else "loaded", job["status"])
        if job["status"] == "loaded":
            loaded.add(oid)
            start, finish = clock(job["start"]), clock(job["finish"])
            same(
                "loading",
                str(oid),
                [True, 600000, 90000],
                [
                    DAY["opening_ms"] + 1800000 <= start < finish <= DAY["opening_ms"] + 3600000,
                    finish - start,
                    job["payload_kg"],
                ],
            )
            if denial == "finish_at_cutoff":
                same("loading", "equality", schedule()[EARLY]["cutoff_ms"], finish)
    same("loading", "eligible", sorted(valid), sorted(owner))
    same("loading", "unique", len(owner), len(report["loading"]))
    booked = {oid: (service, car) for service in (EARLY, LATE) for oid, car in manifest[service]}
    same("loading", "identity", True, all(owner[o] == booked[o][1] for o in owner))
    if denial == "finish_at_cutoff":
        lost.update(oid for oid, _ in manifest[EARLY])
    moves = {o for o in loaded - lost if booked[o][0] != blocked}
    returning = any(booked[o][1] == 4 for o in moves) and denial != "late_report"
    same("eligibility", "return reservation", returning, BACK in actual)
    if returning:
        manifest[BACK] = [(103, 4)]
        same("eligibility", "one paid place", [1, [103]], actual[BACK])
        if blocked != BACK:
            moves.add(103)
    if reason in ("loading_window", "missed_close"):
        same("refusal", "terminal reason", True, reason in report["backlog"].values())
    same("delivery", "orders", sorted(moves), report["delivered"])
    same("delivery", "retained backlog", sorted(set(ACCOUNTS) - moves), sorted(map(int, report["backlog"])))
    expected_boarding = {}
    for s in (FEEDER, EARLY, LATE, BACK):
        for oid, car in manifest[s]:
            expected_boarding[s, oid] = (car, s in (FEEDER, BACK) or oid in loaded - lost)
    for b in report["boardings"]:
        pair = (b["service"], b["order"])
        same("booking", str(pair), list(expected_boarding.pop(pair)), [b["car"], b["boarded"]])
        same("booking", str(pair) + ".time", schedule()[b["service"]]["cutoff_ms"], clock(b["close"]))
        same("booking", str(pair) + ".eligible", b["boarded"], b["ready"] is not None)
        if b["boarded"]:
            same("booking", str(pair) + ".proof", True, clock(b["ready"]) < clock(b["close"]))
    same("booking", "omissions", [], list(expected_boarding))
    yards, distances = geometry(topology)
    links = {row["id"]: row for row in topology["links"]}
    occupied, used, moved = {}, set(), set()
    assigned_to = {}
    for train in report["trains"]:
        service = train["service"]
        duty = DUTIES[service]
        same("custody", "single departure", False, service in used)
        used.add(service)
        expected_cars = [
            (o, c) for o, c in manifest[service] if service not in (EARLY, LATE) or o in loaded - lost
        ]
        same("custody", service + ".cars", sorted(c for _, c in expected_cars), sorted(train["cars"]))
        if service != STAGE:
            same(
                "custody",
                service + ".owners",
                sorted(expected_cars),
                sorted(zip(train["orders"], train["cars"], strict=True)),
            )
        same(
            "consist",
            service + ".limit",
            True,
            0 < len(train["cars"]) <= train["limit"] <= duty["car_limit"],
        )
        same("refusal", service + ".result", service != blocked, train["completed"])
        resources(train, duty, yards, distances, links, occupied)
        for event in train.get("custody", []):
            same("custody", "carrier", DAY["physical_owner"], event["custodian"])
            if event["action"] == "pickup":
                for car in train["cars"]:
                    same("custody", str(car) + ".origin", train["from"], stock.pop(car, None))
                    assigned_to[car] = train["train"]
            else:
                same("custody", "action", "setout", event["action"])
                for car in train["cars"]:
                    same("custody", str(car) + ".train", train["train"], assigned_to.pop(car, None))
                    stock[car] = train["to"]
        if train["completed"]:
            moved.add(service)
    required = {
        s
        for s in (STAGE, FEEDER, EARLY, LATE, BACK)
        if s != blocked and any(s not in (EARLY, LATE) or oid in loaded - lost for oid, _ in manifest[s])
    }
    same("custody", "operated trains", sorted(required), sorted(moved))
    actual_roster = report["cars"]
    same("custody", "all five", list(range(1, 6)), sorted(c["car"] for c in actual_roster))
    loaded_stock = {owner[o] for o in loaded - moves}
    if returning and 103 not in moves:
        loaded_stock.add(4)
    for row in actual_roster:
        car = row["car"]
        same(
            "custody",
            str(car),
            [stock.get(car), assigned_to.get(car), 90000 if car in loaded_stock else 0],
            [row["yard"], row["train"], row["load_kg"]],
        )
    same(
        "delivery",
        "one completion",
        sorted(moves),
        sorted(r["source"]["order"] for r in report["deliveries"]),
    )
    released = None
    for row in report["deliveries"]:
        oid = row["source"]["order"]
        same("customer", "original", ACCOUNTS[oid], row["source"])
        service, car = booked[oid] if oid != 103 else (BACK, 4)
        same(
            "delivery",
            str(oid),
            [service, car, True, 90000],
            [row["service"], row["car"], row["settlement_eligible"], row["unloaded_kg"]],
        )
        times = [clock(row[k]) for k in ("arrival", "setout", "start", "placed", "completed", "release")]
        same("delivery", "causal", True, all(a < b for a, b in pairwise(times)))
        if car == 4 and oid != 103:
            released = times[-1]
    follow = report["follow_on"]
    terminal_spots(report, {train["service"]: train for train in report["trains"]})
    if returning:
        same("eligibility", "delivered report", released, clock(follow["release"]))
        rule = DAY["follow_on"]
        same(
            "eligibility",
            "approved continuation",
            [103, rule["car"], "delivered" if 103 in moves else "backlog", rule["decision_ms"]],
            [follow["order"], follow["car"], follow["status"], clock(follow["decision"])],
        )
        same(
            "eligibility",
            "return work",
            [True, rule["loading_ms"]],
            [
                rule["window_start_ms"]
                <= clock(follow["placed"])
                < clock(follow["finish"])
                <= rule["window_end_ms"],
                clock(follow["finish"]) - clock(follow["placed"]),
            ],
        )
        same(
            "eligibility",
            "time",
            True,
            released < clock(follow["decision"]) < clock(follow["placed"]) < clock(follow["finish"]),
        )
    elif denial == "late_report":
        same("eligibility", "missing release", "release_not_observed", follow["status"])
        same("eligibility", "no hindsight", True, clock(follow["decision"]) < released)
    else:
        same("eligibility", "missing supply", "no_delivered_release", follow["status"])
    obligations(report)
    return {
        "delivered": sorted(moves),
        "failed": sorted(set(ACCOUNTS) - moves),
        "trains": sorted(moved),
        "cash": report["obligations"]["cash"],
        "arrears": report["obligations"]["unpaid"],
        "refusals": report["refusals"],
        "ledger_rows": len(report["obligations"]["entries"]),
    }


def corrupt(name, result):
    """A fresh result must pass before its planted defect can be credited."""
    out = deepcopy(result)
    if name == "clone-car":
        out["cars"].append(dict(out["cars"][2], yard=1))
    elif name == "free-power":
        out["trains"][0]["power"]["fleet"][0]["serviceable"] = False
    elif name == "late-load":
        out["loading"][0]["finish"]["t"] += 1200001
    elif name == "double-load-spot":
        a, b, *_ = out["loading"]
        b["spot"] = a["spot"]
    elif name == "double-unload-spot":
        a, b = [row for row in out["deliveries"] if row["service"] == EARLY]
        b["spot"] = a["spot"]
    elif name == "foreign-arrival":
        out["deliveries"][0]["arrival"]["t"] -= 1
    elif name == "early-return":
        out["follow_on"]["decision"] = deepcopy(out["follow_on"]["release"])
    elif name == "lose-bill":
        out["obligations"]["entries"] = [
            r
            for r in out["obligations"]["entries"]
            if not (r["service"] == STAGE and r["kind"] == "commitment")
        ]
    elif name == "misdate-fuel":
        next(r for r in out["obligations"]["entries"] if r["kind"] == "fuel_ml")["at_ms"] += 1
    elif name == "swap-work":
        a, b, *_ = [r for r in out["obligations"]["entries"] if r["kind"] == "load"]
        a["source"], b["source"] = b["source"], a["source"]
    elif name == "wrong-customer":
        out["deliveries"][0]["source"]["customer"] += 1
    elif name == "drift-101":
        out["decision"]["timing"]["submitted_ms"] = 1
    elif name == "invent-fill":
        out["delivered"].append(103)
    elif name == "overlap-track":
        out["trains"][0]["reserved_track"][0]["enter_ms"] += 1
    else:
        raise ValueError(name)
    same("activation", name, True, out != result)
    return out


class SavedRuns:
    """Replay the scenario builder against private capture bytes, without launching a child."""

    def __init__(self, binary, log):
        self.binary, self.log = binary, log
        self.step = log["case_id"]
        self.inputs = {}
        self.index = 0

    def save(self, name, raw):
        path = f"{self.step}-runs/{name}.json"
        same("binding", path + ".duplicate", False, path in self.inputs)
        self.inputs[path] = sha(raw)
        same("input", path, self.inputs[path], digest_file(path))
        return path

    def invoke(self, name, args):
        where = f"{self.step}.{self.index}"
        if self.index >= len(self.log["runs"]):
            raise Divergence("binding", where, name, "missing child")
        run = self.log["runs"][self.index]
        self.index += 1
        same("binding", where + ".command", [str(self.binary), *args], run["command"])
        elapsed = run["elapsed_ns"]
        same("binding", where + ".duration", True, type(elapsed) is int and elapsed > 0)
        streams = {}
        for stream in ("stdout", "stderr"):
            path = f"{self.step}-runs/{name}.{stream}"
            same("binding", where + "." + stream, path, run[stream])
            streams[stream] = Path(path).read_bytes()
            same("digest", path, run[stream + "_sha256"], sha(streams[stream]))
        # ask() and census() inspect the raw code, diagnostic and data
        # together, including the exact reason for each required refusal.
        return run["raw_exit"], streams["stdout"], streams["stderr"].decode()


def replay(ex, step, log, fixture_sha256, expected, perform):
    """Derive commands, inputs and outputs from the declared case, never from its run list."""
    same(
        "coverage",
        step,
        [step, True, None, ex.log["binary_sha256"], fixture_sha256, DAY["seed"], decode(encode(expected))],
        [
            log[k]
            for k in (
                "case_id",
                "ok",
                "first_mismatch",
                "binary_sha256",
                "fixture_sha256",
                "seed",
                "expected",
            )
        ],
    )
    saved = SavedRuns(ex.binary, log)
    observed = perform(saved, step)
    same("binding", step + ".children", saved.index, len(log["runs"]))
    same("binding", step + ".inputs", saved.inputs, log["inputs"])
    same("binding", step + ".observed", decode(encode(observed)), log["observed"])
    return observed


def verify_counts(log, steps, children, plants, refusals, denials=None):
    """Only fully reopened prefixes can reach coverage."""
    end = steps.index(log["case_id"]) + 1
    done = set(steps[:end])
    expected = {
        "enrolled": len(steps),
        "executed": end,
        "passed": end,
        "failed": 0,
        "missing": 0,
        "unexecuted": len(steps) - end,
        "skipped": 0,
        "native_children": sum(children.values()),
        "activated": len(done.intersection(plants)),
        "refusals": len(done.intersection(refusals)),
        "unexpected_pass": 0,
    }
    if denials is not None:
        expected["service_denials"] = len(done.intersection(denials))
    same("denominator", log["case_id"], expected, log["counts"])


def check_reference(ex, verify, force):
    """A valid digest alone does not bind a child to its original investment."""
    clean = read("reference.json")
    verify(ex, "reference", clean)
    same("control", "reference children", 98, len(clean["runs"]))
    failures = {}
    for defect, location in [
        ("omitted", "97"),
        ("extra", "children"),
        ("reordered", "1.command[3]"),
        ("command", "1.command[1]"),
        ("input", "1.command[3]"),
        ("output", "1.stdout"),
        ("duration", "1.duration"),
        ("result", "observed.absolute_replays"),
    ]:
        changed = deepcopy(clean)
        runs = changed["runs"]
        first, second = runs[1:3]
        if defect == "omitted":
            runs.pop()
        elif defect == "extra":
            runs.append(deepcopy(first))
        elif defect == "reordered":
            runs[1:3] = [second, first]
        elif defect == "command":
            first["command"][1] = "compare-car-orders"
        elif defect == "input":
            first["command"][-1] = second["command"][-1]
        elif defect == "output":
            for field in ("stdout", "stdout_sha256"):
                first[field] = second[field]
        elif defect == "duration":
            first["elapsed_ns"] = -1
        else:
            changed["observed"]["absolute_replays"] = 0
        same("activation", defect, True, clean != changed)
        try:
            verify(ex, "reference", changed)
        except Divergence as error:
            same(
                "detector",
                defect,
                ["binding", "reference." + location],
                [error.record["check"], error.record["where"]],
            )
            if force:
                raise
            failures[defect] = error.record
        else:
            raise Divergence("unexpected_pass", defect, "binding", "accepted")
    return {
        "check": "binding",
        "control": sha(encode(clean)),
        "rejected": failures,
        "first_divergence": failures["omitted"],
    }


def expectation(step):
    return {
        "raw_exit": 2 if step in NEGATIVES else 0,
        "detector": PLANTS.get(step),
        "denial": DENIALS.get(step),
    }


def replay_case(ex, step, log):
    return replay(ex, step, log, digest_file(FILE), expectation(step), perform)


def coverage(ex):
    total = Counter()
    complete, returned = [], []
    for step in STEPS[:-1]:
        log = read(step + ".json")
        target = replay_case(ex, step, log)
        total.update(run["raw_exit"] for run in log["runs"])
        verify_counts(log, STEPS, total, PLANTS, NEGATIVES, DENIALS)
        if step in ARMS:
            if {100, 101, 102}.issubset(target["delivered"]):
                complete.append(step)
            if 103 in target["delivered"]:
                returned.append(step)
        elif step in PLANTS:
            same("detector", step, PLANTS[step], log["observed"]["first_divergence"]["check"])
        elif step in BOUNDARIES:
            same(
                "resume",
                step,
                digest_file(step + "-runs/cold.stdout"),
                digest_file(step + "-runs/resumed.stdout"),
            )
    same("denominator", "96 arms and documented controls", [36, 60], [len(complete), len(returned)])
    # 98 reference + 96 arms + 12 denials + 3 x 3 restarts + 2 saved prefixes + 7 refusals.
    same("denominator", "successful and refused children", {0: 217, 2: 7}, dict(total))
    return {
        "arms": len(ARMS),
        "three_delivered": len(complete),
        "returns": len(returned),
        "failed": 0,
        "negative_controls": len(PLANTS),
        "denials": len(DENIALS),
        "refusals": total[2],
        "checkpoints": len(BOUNDARIES),
        "children": sum(total.values()),
    }


def parameters(step):
    if step in DENIALS:
        return card(DENIALS[step][0], denial="late_report" if step == "early-train-late-report" else step)
    lag, wait, mask = ARMS[step]
    return card(mask, lag, wait)


def perform(ex, step):
    if step == "reference":
        return census(ex)
    if step == BINDING:
        return check_reference(ex, replay_case, PLANT == BINDING)
    if step == "coverage":
        return coverage(ex)
    rows = native_rows(read("reference-runs/grid.stdout"))
    topology = read("reference-runs/topology.stdout")
    if step in ARMS or step in DENIALS:
        config = parameters(step)
        return verify(ask(ex, "day", config), config["case"], rows, topology)
    if step in NEGATIVES:
        bad = deepcopy(card(6))
        if step in IDLE:
            mask, denial = IDLE[step]
            bad = card(mask, denial=denial)
        elif step == "merge-customers":
            bad["world"]["accounts"][1]["customer"] = 81
        elif step == "reuse-unit":
            bad["world"]["fleet"][2]["locomotive"] = 501
        else:
            state = ask(ex, "saved", card(6, through="after_reservation"))
            if step == "double-debit":
                entries = state["obligations"]["entries"]
                entries.append(deepcopy(entries[0]))
            else:
                state["decision"]["opening_ms"] += 1
            bad["resume"] = state
        return ask(ex, "bad", bad, refusal=NEGATIVES[step])
    if step in BOUNDARIES:
        config = card(6, lag=1, wait=1)
        if step == "after_feeder":
            config["case"]["denial"] = "early_crew"
        saved = ask(ex, "saved", dict(config, through=step))
        same("cursor", step, step, saved["through"])
        if step == "before_report":
            same("cursor", step, None, saved["decision"])
        same(
            "cursor",
            step + ".trains",
            [STAGE, FEEDER] if step == "after_feeder" else [STAGE],
            [t["service"] for t in saved["trains"]],
        )
        cold = ask(ex, "cold", config)
        resumed = ask(ex, "resumed", dict(config, resume=saved))
        same("resume", step, cold, resumed)
        return verify(resumed, config["case"], rows, topology)
    control = read(INDICES[0, 0, 6] + "-runs/day.stdout")
    verify(control, card(6)["case"], rows, topology)
    mutant = corrupt(step, control)
    ex.save("planted", encode(mutant))
    try:
        verify(mutant, card(6)["case"], rows, topology)
    except Divergence as error:
        same("detector", step, PLANTS[step], error.record["check"])
        if PLANT == step:
            raise
        return {"first_divergence": error.record, "positive_control": sha(encode(control))}
    raise Divergence("unexpected_pass", step, PLANTS[step], "accepted")


def run(binary, step):
    index = STEPS.index(step)
    log = {
        "case_id": step,
        "inputs": {},
        "expected": expectation(step),
        "runs": [],
        "first_mismatch": None,
        "observed": None,
        "ok": False,
        "binary_sha256": digest_file(binary),
        "fixture_sha256": digest_file(FILE),
        "seed": DAY["seed"],
    }
    try:
        log["observed"] = perform(Execution(binary, log), step)
        log["ok"] = True
    except Divergence as error:
        log["first_mismatch"] = error.record
        print(f"{step}: {error}", file=sys.stderr)
    except (KeyError, IndexError, TypeError, ValueError) as error:
        log["first_mismatch"] = {"check": "schema", "where": step, "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as error:
        log["first_mismatch"] = {"check": "infrastructure", "where": step, "error": str(error)}
        print(f"{step}: {error}", file=sys.stderr)
    seen = [read(n + ".json") for n in STEPS[:index] if Path(n + ".json").is_file()] + [log]
    log["counts"] = {
        "enrolled": len(STEPS),
        "executed": len(seen),
        "passed": sum(r["ok"] for r in seen),
        "failed": sum(not r["ok"] for r in seen),
        "skipped": 0,
        "missing": index + 1 - len(seen),
        "unexecuted": len(STEPS) - index - 1,
        "refusals": sum(r["ok"] and r["case_id"] in NEGATIVES for r in seen),
        "service_denials": sum(r["ok"] and r["case_id"] in DENIALS for r in seen),
        "native_children": sum(len(r["runs"]) for r in seen),
        "activated": sum(r["ok"] and r["case_id"] in PLANTS for r in seen),
        "unexpected_pass": sum(
            (r["first_mismatch"] or {}).get("check") == "unexpected_pass"
            or (r["case_id"] in NEGATIVES and bool(r["runs"]) and r["runs"][-1]["raw_exit"] == 0)
            for r in seen
        ),
    }
    write(step + ".json", encode(log) + b"\n")
    if (log["first_mismatch"] or {}).get("check") == "infrastructure":
        return 3
    return 0 if log["ok"] else 2


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("plan").add_argument("predicate")
    step = actions.add_parser("step")
    step.add_argument("binary", type=executable)
    step.add_argument("name", choices=STEPS)
    args = parser.parse_args()
    if args.action == "plan":
        print(encode(plan(args.predicate)).decode())
        return 0
    return run(args.binary, args.name)


if __name__ == "__main__":
    sys.exit(main())
