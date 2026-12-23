"""Independent, exhaustive checker for the single-car Shortline order experiment.

This module consumes bytes and observations. It never invokes an allocator.
The exhaustive search sees whole assignments. The priority walk sees only
delivered requests, reported inventory and space left by earlier choices.
"""

from collections import Counter
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import re


SOURCE = Path(__file__).resolve().parents[2] / "fixtures/shortline/car-orders.json"
PIN = "18d803261fdaa649d9a50fdac19718db6a0c707f8cd0a519a906f1fe5197ab5e"
FEEDER, EARLY, LATE = "empty-feeder", "mill-loaded", "mill-late-loaded"
ARMS = {
    f"shortline-v1-lag{lag}-wait{wait}-mask{mask:02}": (lag, wait, mask)
    for lag, wait, mask in product(range(3), range(2), range(16))
}


class Divergence(ValueError):
    def __init__(self, check, where, expected, actual):
        self.record = dict(check=check, where=where, expected=expected, actual=actual)
        super().__init__(f"{check} at {where}: expected {str(expected)[:180]}, got {str(actual)[:180]}")


def same(check, where, expected, actual):
    """Fail at the first field, including JSON type and missing/extra keys."""
    if type(expected) is type(actual):
        if isinstance(expected, dict):
            same(check, where + ".keys", sorted(expected), sorted(actual))
            for key, value in expected.items():
                same(check, f"{where}.{key}", value, actual[key])
            return
        if isinstance(expected, list):
            same(check, where + ".length", len(expected), len(actual))
            for i, value in enumerate(expected):
                same(check, f"{where}[{i}]", value, actual[i])
            return
        if expected == actual:
            return
    raise Divergence(check, where, expected, actual)


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def decode(raw):
    def fields(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise Divergence("schema", key, "unique JSON field", "duplicate")
            result[key] = value
        return result

    try:
        return json.loads(raw, object_pairs_hook=fields)
    except (json.JSONDecodeError, UnicodeError) as error:
        raise Divergence("schema", "input", "valid JSON", str(error)) from error


def sha(data):
    return sha256(data).hexdigest()


def fixture():
    raw = SOURCE.read_bytes()
    same("fixture", str(SOURCE), PIN, sha(raw))
    return raw


def arm_bytes(key):
    lag, wait, mask = ARMS[key]
    raw = fixture()
    if mask == wait == 0:
        return raw
    model = decode(raw)
    capacities = {FEEDER: 1, EARLY: 4, LATE: 8}
    for row in model["capacities"]:
        if mask & capacities[row["service"]]:
            row["cars"] += 1
    if mask & 2:
        stock = {r["car"]: r for r in model["inventory"]}
        stock[3].update(yard=2, reported_ms=lag)
    if wait:
        opening = model["batches"][0]
        now, later = [], []
        for order in opening["orders"]:
            (later if order["id"] == 101 else now).append(order)
        opening["orders"] = now
        model["batches"].insert(1, dict(at_ms=wait, orders=later))
    return encode(model)


def native_rows(grid):
    same("roster", "grid", dict(bits=dict(F=1, S=2, E=4, L=8), reality="no-claim",
         schema="frr.shortline-order-interventions/v1", scope="evaluator_only", source_sha256=PIN),
         {k: v for k, v in grid.items() if k != "cases"})
    same("roster", "contexts", list(ARMS), [row["context_id"] for row in grid["cases"]])
    rows = {}
    for row in grid["cases"]:
        key = row["context_id"]
        lag, wait, mask = ARMS[key]
        raw = arm_bytes(key)
        same("arm", key, dict(context_id=key, lag_ms=lag, wait_ms=wait, mask=mask,
             scenario_sha256=sha(raw), scenario_json=raw.decode()),
             {k: v for k, v in row.items() if k not in ("report", "attempts")})
        rows[key] = row
    return rows


def equipment(car, order):
    if car["stock"] != "empty_available":
        return dict(reason="not_empty", stock=car["stock"])
    if car["mechanical"] != "in_service":
        return dict(reason="mechanical", disposition=car["mechanical"])
    if car["car_type"] != order["car_type"]:
        return dict(reason="car_type", required=order["car_type"], actual=car["car_type"])
    if order["site"] not in car["may_serve"]:
        return dict(reason="site_not_permitted", site=str(order["site"]))
    return None


class World:
    """Only three one-section services, five inventory rows and three orders."""

    def __init__(self, raw):
        scenario = decode(raw)
        self.stock = {row["car"]: row for row in scenario["inventory"]}
        self.services = {s["name"]: s for s in scenario["timetable"]["services"]}
        self.capacity = {s["service"]: s["cars"] for s in scenario["capacities"]}
        self.batches = scenario["batches"]
        same("scope", "inventory", [1, 2, 3, 4, 5], sorted(r["car"] for r in scenario["inventory"]))
        same("scope", "services", sorted([FEEDER, EARLY, LATE]),
             sorted(s["name"] for s in scenario["timetable"]["services"]))
        same("scope", "capacities", sorted(self.services), sorted(s["service"] for s in scenario["capacities"]))
        same("scope", "carriers", [101], sorted({s["carrier"] for s in self.services.values()}))
        same("scope", "no transfers", [], scenario["timetable"]["connections"])
        self.requests = {}
        for batch in self.batches:
            tick = batch["at_ms"]
            for order in sorted(batch["orders"], key=lambda o: (o["priority"], o["id"])):
                same("scope", "single-car request", 1, order["count"])
                if tick >= order["reported_ms"]:
                    _, original = self.requests.setdefault(order["id"], (tick, order))
                    same("retry", str(order["id"]), original, order)
        same("scope", "original orders", [100, 101, 102], sorted(self.requests))
        self.eligible = sorted(c for c, car in self.stock.items()
                               if any(not equipment(car, req) for _, req in self.requests.values()))
        self.choices = [None, *product(self.eligible, (EARLY, LATE))]

    def obstruction(self, choices):
        """Joint physical feasibility. No score, tie break or greedy prefix."""
        owners, used = {}, {s: [] for s in self.services}
        for oid, choice in zip(self.requests, choices, strict=True):
            if choice is None:
                continue
            tick, order = self.requests[oid]
            car_id, loaded = choice
            car = self.stock.get(car_id)
            if not car:
                return "unknown_car", oid, car_id
            if car_id in owners:
                return "reuse", oid, (car_id, owners[car_id])
            owners[car_id] = oid
            if car["reported_ms"] > tick:
                return "report_unavailable", oid, (car_id, car["reported_ms"], tick)
            reason = equipment(car, order)
            if reason:
                return reason["reason"], oid, car_id
            available = max(tick, car["available_ms"])
            if car["yard"] != order["loading_yard"]:
                feeder = self.services[FEEDER]
                if (feeder["from"], feeder["to"]) != (car["yard"], order["loading_yard"]):
                    return "positioning", oid, car_id
                if available >= feeder["cutoff_ms"]:
                    return "empty_cutoff", oid, (available, feeder["cutoff_ms"])
                used[FEEDER].append(oid)
                available = feeder["arrive_ms"]
            start = max(available, order["window_start_ms"])
            ready = start + order["loading_ms"]
            if start >= order["window_end_ms"] or ready > order["window_end_ms"]:
                return "loading_window", oid, (start, ready)
            leg = self.services.get(loaded)
            if not leg or (leg["from"], leg["to"]) != (order["loading_yard"], order["destination"]):
                return "movement", oid, loaded
            if ready >= leg["cutoff_ms"]:
                return "loaded_cutoff", oid, (ready, leg["cutoff_ms"])
            used[loaded].append(oid)
            for name, orders in used.items():
                if len(orders) > self.capacity[name]:
                    return "capacity", oid, (name, orders)
        return None

    def census(self, candidates=None):
        """Visit every tuple, including illegal choices and all shortfalls."""
        if candidates is None:
            candidates = product(self.choices, repeat=len(self.requests))
        seen, best, rejected = set(), [], Counter()
        bound = -1
        for trial in candidates:
            if (len(trial) != len(self.requests) or any(c not in self.choices for c in trial)
                    or trial in seen):
                raise Divergence("census", "assignment", "unique in-domain tuple", trial)
            seen.add(trial)
            obstruction = self.obstruction(trial)
            if obstruction:
                rejected[obstruction[0]] += 1
                continue
            filled = sum(c is not None for c in trial)
            if filled > bound:
                best, bound = [], filled
            if filled == bound:
                best.append(trial)
        same("census", "distinct tuples", len(self.choices) ** len(self.requests), len(seen))
        return dict(visited=len(seen), feasible=len(seen) - sum(rejected.values()),
                    rejected=dict(rejected), best=bound, tied=len(best), maximizers=best)


def run_id(s):
    return dict(section=s["section"], service_day=0, symbol=s["symbol"])


def section(s):
    return dict(service=s["name"], from_stop=0, run=run_id(s))


def travel(s):
    leg = {k: s[k] for k in ("name", "from", "to", "block", "carrier", "cutoff_ms",
                              "depart_ms", "arrive_ms")}
    leg.update(run=run_id(s), board_at_stop=0, set_out_at_stop=1, handoff=None)
    return dict(legs=[leg], delivery_ms=s["arrive_ms"])


def available_path(world, order, tick, car, left, owners):
    """Explain one car at this decision only. Residual space is read-only here."""
    if car["car"] in owners:
        return None, dict(reason="reserved", order=str(owners[car["car"]]))
    if tick < car["reported_ms"]:
        return None, dict(reason="report_unavailable", reported_ms=car["reported_ms"])
    rejected = equipment(car, order)
    if rejected:
        return None, rejected

    def route(origin, destination, ready, kind):
        services = sorted((s for s in world.services.values()
                           if s["from"] == origin and s["to"] == destination),
                          key=lambda s: (s["arrive_ms"], s["symbol"]))
        if not services:
            raise Divergence("scope", "direct movement", (origin, destination), None)
        timely = [s for s in services if ready < s["cutoff_ms"]]
        if not timely:
            s = services[0]
            gap = dict(reason="missed_boarding", block=s["block"], stop=0,
                       cutoff_ms=s["cutoff_ms"], run=run_id(s))
            return None, dict(reason=kind + "_route", first_gap=gap, reachable_movements=0)
        for service in timely:
            if left[service["name"]] > 0:
                return travel(service), None
        return None, dict(reason=kind + "_capacity", full_section=section(timely[0]))

    supplied, empty = max(tick, car["available_ms"]), None
    if car["yard"] != order["loading_yard"]:
        empty, rejected = route(car["yard"], order["loading_yard"], supplied, "empty")
        if rejected:
            return None, rejected
        supplied = empty["delivery_ms"]
    start = max(order["window_start_ms"], supplied)
    ready = start + order["loading_ms"]
    if start >= order["window_end_ms"] or ready > order["window_end_ms"]:
        return None, dict(reason="loading_window", earliest_start_ms=start, required_ms=order["loading_ms"],
                          window_start_ms=order["window_start_ms"], window_end_ms=order["window_end_ms"])
    loaded, rejected = route(order["loading_yard"], order["destination"], ready, "loaded")
    if rejected:
        return None, rejected
    return dict(car=str(car["car"]), empty=empty, loaded=loaded, supplied_ms=supplied,
                loading_start_ms=start, loaded_ready_ms=ready, loading_handoff=None), None


def utilization(world, left):
    return [dict(**section(s), capacity_cars=world.capacity[s["name"]],
                 booked_cars=world.capacity[s["name"]] - left[s["name"]], available_cars=left[s["name"]])
            for s in sorted(world.services.values(), key=lambda s: s["symbol"])]


def walk(world):
    """Choose among currently feasible cars, never consulting the census."""
    left, owners, remembered = world.capacity.copy(), {}, {}
    attempts, batches = [], []
    for batch in world.batches:
        tick, orders = batch["at_ms"], []
        for req in sorted(batch["orders"], key=lambda o: (o["priority"], o["id"])):
            oid, before = req["id"], left.copy()
            row = {k: req[k] for k in ("priority", "car_type", "loading_yard", "destination",
                                       "window_start_ms", "window_end_ms")}
            row.update(order=str(oid), requested_cars=1, evaluated_at_ms=tick, replayed=False,
                       **{k: str(req[k]) for k in ("shipment", "site", "promise")})
            if oid in remembered:
                row = dict(remembered[oid], replayed=True)
                state = "replayed"
            elif req["reported_ms"] > tick:
                row.update(status="awaiting_report", reported_ms=req["reported_ms"])
                state = "pending"
            else:
                choices, rejected = [], []
                for car_id, car in sorted(world.stock.items()):
                    path, reason = available_path(world, req, tick, car, left, owners)
                    if reason:
                        rejected.append(dict(car=str(car_id), **reason))
                    else:
                        choices.append((path["supplied_ms"], car_id, path))
                picked = []
                if choices:
                    _, car_id, path = min(choices)
                    owners[car_id] = oid
                    picked.append(path)
                    for trip in (path["empty"], path["loaded"]):
                        if trip:
                            left[trip["legs"][0]["name"]] -= 1
                row.update(status="planned", assigned_cars=len(picked), unfilled_cars=1-len(picked),
                           rejected=rejected, assignments=picked)
                state = "filled" if picked else "accepted_shortfall"
                remembered[oid] = row
            orders.append(row)
            attempts.append(dict(order=str(oid), site=str(req["site"]), shipment=str(req["shipment"]),
                                 promise=str(req["promise"]), reported_ms=req["reported_ms"],
                                 submitted_ms=tick, evaluated_at_ms=row["evaluated_at_ms"], state=state,
                                 remaining_before=before, remaining_after=left.copy()))
        batches.append(dict(at_ms=tick, orders=orders, utilization=utilization(world, left)))
    count = len(owners)
    expected = dict(schema="frr.car-orders/v1", reality="no-claim", status="planned",
                    scope="terminal_supply_and_loaded_itineraries",
                    policy="ascending_priority_then_order_id;earliest_feasible_supply_then_car",
                    suitability="declared_site_permission_and_exact_car_type",
                    requested_cars=3, assigned_cars=count, unfilled_cars=3-count, unique_order_count=3,
                    batches=batches, orders=[remembered[k] for k in sorted(remembered)],
                    utilization=utilization(world, left))
    return expected, attempts


def choice(row):
    if not row["assignments"]:
        return None
    same("cardinality", row["order"], 1, len(row["assignments"]))
    assignment = row["assignments"][0]
    return int(assignment["car"]), assignment["loaded"]["legs"][0]["name"]


def digest(value, where):
    if not isinstance(value, str) or not re.fullmatch("[0-9a-f]{64}", value):
        raise Divergence("receipt", where, "64 lowercase hex digits", value)


def facts(report):
    """Strip only opaque hashes after checking each receipt and exact reuse.

    An order permutation changes the input digest. Its physical outcomes,
    including all dated sections and all failed attempts, must stay equal.
    """
    result = decode(encode(report))
    for field in ("input_digest", "timetable_digest"):
        digest(result.pop(field), field)
    accepted = {}
    for batch in result["batches"]:
        for row in batch["orders"]:
            if row["status"] == "awaiting_report":
                continue
            oid = row["order"]
            if oid in accepted:
                same("retry", oid, dict(accepted[oid], replayed=True), row)
            else:
                accepted[oid] = row
    same("final_book", "orders", [accepted[k] for k in sorted(accepted)], result["orders"])
    for row in result["orders"] + [r for b in result["batches"] for r in b["orders"]]:
        for assignment in row.get("assignments", []):
            for trip in (assignment["empty"], assignment["loaded"]):
                if trip:
                    for field in ("itinerary_digest", "checked_path_digest"):
                        digest(trip.pop(field), row["order"] + "." + field)
    return result


def inspect(raw, report, *, baseline=None, attempts=None, candidates=None):
    """The frozen arm key, never the observed result, sets the optimality rule."""
    if baseline is not None:
        same("source", baseline, sha(arm_bytes(baseline)), sha(raw))
        if attempts is None:
            raise Divergence("attempts", baseline, "five recorded requests", None)
    world = World(raw)
    if baseline is not None:
        same("equipment", baseline, [2, 3, 4], world.eligible)
    census = world.census(candidates)
    if baseline is not None:
        same("census", baseline, 343, census["visited"])
    by_id = {int(row["order"]): row for row in report["orders"]}
    same("originals", "order ids", sorted(world.requests),
         sorted(int(row["order"]) for row in report["orders"]))
    picked = tuple(choice(by_id[oid]) for oid in world.requests)
    obstruction = world.obstruction(picked)
    if obstruction:
        check, order, detail = obstruction
        raise Divergence(check, str(order), "feasible", detail)
    expected, history = walk(world)
    for oid, actual in zip(world.requests, picked, strict=True):
        planned = next(r for r in expected["orders"] if int(r["order"]) == oid)
        same("selection", str(oid), choice(planned), actual)
    if attempts is not None:
        same("attempts", "ordered attempts", history, attempts)
    same("book", "report", expected, facts(report))
    count = sum(c is not None for c in picked)
    if baseline is not None:
        same("optimum", baseline, census["best"], count)
    return dict(**census, chosen=picked, filled=count, gap=census["best"] - count,
                eligible=world.eligible, feasible_selection=True, selection_matches=True,
                baseline=baseline is not None, attempts=history)
