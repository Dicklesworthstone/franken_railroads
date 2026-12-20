"""Replay finite shipper car supply on a structural NARN corridor, offline."""
import argparse
import base64
from datetime import date, timedelta
from decimal import Decimal, ROUND_HALF_UP
import gzip
import heapq
from pathlib import Path
import sqlite3
import sys

import capture
import explore
import service

DAY = 86_400_000
ORIGIN = (326106, "BARSTOW YARD", "CA")
DESTINATION = (393401, "GALESBURG", "IL")
CAR = dict(tare_kg=30_000, payload_kg=90_000, length_mm=20_000)
SCOPE = ("Hypothetical car cycles on separately captured US NARN links. No active service, "
         "lane speed, track authority or private fleet inferred. EP724 system manifest speed "
         "and terminal means are fixed proxies at departure for both legs. Historical sensitivity "
         "only. The consolidated edition can include later revisions.")


def corridor(db, policy):
    for node, name, state in (ORIGIN, DESTINATION):
        rows = db.execute("""SELECT attrs FROM lines WHERE (a=? OR b=?)
                             AND owner='BNSF' AND state=?""", (node, node, state))
        if not any(capture.decode(r[0], node)["YARDNAME"] == name for r in rows):
            raise ValueError(f"missing published yard endpoint {node} at {name}")
    start, end = ORIGIN[0], DESTINATION[0]
    filters = {} if policy == "unrestricted" else {policy: "BNSF"}
    route = explore.route(db, start, end, ["M"], **filters)
    links, states, parts = [], [], []
    roles = {"primary": 0, "additional_owner": 0, "rights_only": 0, "unlisted": 0}
    nodes = route["franodeids"]
    for arc, a, b in zip(route["fraarcids"], nodes[:-1], nodes[1:], strict=True):
        row = explore.line(db, arc)
        props = row["properties"]
        if props["RROWNER1"] == "BNSF":
            role = "primary"
        elif "BNSF" in (props["RROWNER2"], props["RROWNER3"]):
            role = "additional_owner"
        elif any(props[f"TRKRGHTS{i}"] == "BNSF" for i in range(1,10)):
            role = "rights_only"
        else:
            role = "unlisted"
        roles[role] += 1
        if ((policy == "primary_owner" and role != "primary")
                or (policy == "owner" and role in ("rights_only", "unlisted"))
                or (policy == "listed_party" and role == "unlisted")
                or props["NET"] != "M" or
                {props["FRFRANODE"], props["TOFRANODE"]} != {a, b}):
            raise ValueError(f"broken owner or topology at {arc}")
        mm = round(Decimal(str(props["MILES"])) * 1_609_344)
        links.append(dict(arc=arc, **{"from": a, "to": b}, mm=mm))
        if not states or states[-1] != props["STATEAB"]:
            states.append(props["STATEAB"])
        parts.extend(row["geometry"]["coordinates"])
    return dict(links=links, states=states, mm=sum(l["mm"] for l in links),
                origin=ORIGIN, destination=DESTINATION, policy=policy, roles=roles, geometry=parts,
                sources=[dict(r) for r in db.execute("SELECT * FROM sources ORDER BY target")])


def scaled(raw, scale):
    if raw is None or service.numeric(raw) is None:
        raise ValueError("missing observation, refusing to impute")
    return int((Decimal(raw)*scale).to_integral_value(rounding=ROUND_HALF_UP))


def observations(db):
    calendar = [r[0] for r in db.execute("SELECT week FROM weeks ORDER BY week")]
    weeks = {week: {"week": week, "cells": {}} for week in calendar}
    for number, variable, unit, key, scale in (
        (8, "Manifest", "mph", "milli_mph", 1000),
        (10, "Barstow, CA", "hours", "origin_ms", 3_600_000),
        (13, "Galesburg, IL", "hours", "destination_ms", 3_600_000),
    ):
        rows = db.execute("SELECT * FROM service WHERE rownum=? ORDER BY week", (number,))
        for row in rows:
            week = weeks[row["week"]]
            if (row["reporter"], row["variable"], row["unit"]) != ("BNSF", variable, unit) or key in week:
                raise ValueError(f"unexpected series at {row['cell']}")
            week[key] = scaled(row["raw"], scale)
            week["cells"][key] = row["cell"]
            if week[key] < 0 or (key == "milli_mph" and not week[key]):
                raise ValueError(f"invalid observation at {row['cell']}")
    if not calendar or any(len(w["cells"]) != 3 for w in weeks.values()):
        raise ValueError("missing speed or terminal observation")
    return list(weeks.values())


def cycle(week, mm, cars, dwell_cut, car=CAR):
    if not 0 <= dwell_cut <= 100 or mm <= 0 or not 1 <= cars <= 500:
        raise ValueError("invalid cut, distance or cars")
    duration = (mm + cars * car["length_mm"]) * 3_600_000_000
    leg = -(-duration // (week["milli_mph"] * 1_609_344))
    origin = week["origin_ms"] * (100-dwell_cut) // 100
    destination = week["destination_ms"] * (100-dwell_cut) // 100
    return dict(leg_ms=leg, origin_ms=origin, destination_ms=destination,
                expected_cycle_ms=leg*2 + origin + destination)


def scenario(route, week, cars, dwell_cut, car=CAR):
    times = cycle(week, route["mm"], cars, dwell_cut, car)
    times.pop("leg_ms")
    ref = (f"STB EP724 Sheet1 {week['week']} {','.join(week['cells'].values())}, "
           f"{dwell_cut}% assumed dwell reduction, NET M filter {route['policy']}")
    return dict(schema="frr.structural-cycle/v1", reference=ref, links=route["links"],
                cars=cars, milli_mph=week["milli_mph"], **car, **times)


def simulate(weeks, mm, cars, fleet, cut, car=CAR):
    """One fixed-size departure opportunity per day. A missed lot is lost.
    Units become available after both clearances and both terminal intervals.
    A second queue with unlimited cars measures minimum starting supply.
    """
    if fleet < 0 or not weeks:
        raise ValueError("invalid fleet or empty calendar")
    pending, unconstrained, history = [], [], []
    shipped = returned = missed = peak = 0
    first = date.fromisoformat(weeks[0]["week"])
    for i, w in enumerate(weeks):
        if date.fromisoformat(w["week"]) != first + timedelta(weeks=i):
            raise ValueError("require consecutive weekly observations")
        times = cycle(w, mm, cars, cut, car)
        duration = times["expected_cycle_ms"]
        trips, refused, released = [], [], 0
        for day in range(i*7, i*7+7):
            now = day*DAY
            while unconstrained and unconstrained[0] <= now:
                heapq.heappop(unconstrained)
            heapq.heappush(unconstrained, now+duration)
            peak = max(peak, len(unconstrained)*cars)
            while pending and pending[0] <= now:
                heapq.heappop(pending)
                returned += cars
                released += cars
            if fleet - len(pending)*cars >= cars:
                heapq.heappush(pending, now+duration)
                shipped += cars
                trips.append({"departure_ms": now, "available_ms": now+duration})
            else:
                missed += cars
                refused.append(now)
        tied = len(pending)*cars
        if (shipped-returned != tied or not 0 <= tied <= fleet
                or shipped+missed != (i+1)*7*cars):
            raise ValueError("car or demand conservation failed")
        history.append(dict(week=w["week"], **times, dispatched=trips, missed_ms=refused,
                            released=released, available=fleet-tied, tied=tied))
    return dict(cut_percent=cut, requested=len(weeks)*7*cars, shipped=shipped,
                missed=missed, returned=returned, outstanding=shipped-returned,
                minimum_no_misses=peak, pending_ms=sorted(pending), history=history)


def compare(route, weeks, cars=25, fleet=300, cut=20):
    baseline, change = [simulate(weeks, route["mm"], cars, fleet, c) for c in (0, cut)]
    sensitivity = []
    for c in sorted({0, 10, 20, 30, 40, cut}):
        for size in sorted({max(0, fleet+i*cars) for i in range(-2, 3)}):
            run = simulate(weeks, route["mm"], cars, size, c)
            sensitivity.append({k: run[k] for k in ("cut_percent", "missed", "minimum_no_misses",
                                                     "outstanding")} | {"fleet": size})
    return dict(scope=SCOPE, cars_per_day=cars, fleet=fleet, car=CAR,
                weeks=weeks, baseline=baseline, change=change, sensitivity=sensitivity,
                extra_carloads=change["shipped"]-baseline["shipped"],
                fleet_difference=baseline["minimum_no_misses"]-change["minimum_no_misses"],
                route={k: v for k, v in route.items() if k != "geometry"})


def dashboard(db, geometries, result):
    # A compact rectangular matrix retains gaps and original sheet row IDs.
    metrics = []
    weeks = list(db.execute("SELECT week,col FROM weeks ORDER BY week"))
    order = [col for _, col in weeks]
    for row in db.execute("SELECT * FROM series ORDER BY rownum"):
        values = dict(db.execute("SELECT col,value FROM readings WHERE rownum=?", (row["rownum"],)))
        metrics.append(dict(row, values=[values[col] for col in order]))
    local = [dict(r) for r in db.execute("SELECT * FROM local_service ORDER BY end,pk")]
    data = explore.compact(dict(result=result, geometries=geometries, metrics=metrics,
                                dates=[list(row) for row in weeks], local=local))
    encoded = base64.b64encode(gzip.compress(data.encode(), compresslevel=5, mtime=0)).decode()
    template = Path(__file__).with_name("service.html").read_text()
    if template.count("__DATA__") != 1:
        raise ValueError("expected one service data slot")
    return template.replace("__DATA__", encoded)


def export(folder, atlas, name, cars, fleet, cut):
    if not name or name in (".", "..") or Path(name).name != name:
        raise ValueError("expected single directory name")
    target = folder / name
    if target.exists():
        raise ValueError(f"{target} already exists")
    # Read each immutable snapshot sequentially for this bulk export. Thousands
    # of small random reads on a USB disk are considerably more expensive.
    db, network = service.opened(folder), explore.opened(atlas)
    for connection, path in ((db,folder/"service.sqlite"), (network,atlas/"rail.sqlite")):
        connection.deserialize(path.read_bytes())
    weeks = observations(db)
    routes = {policy: corridor(network, policy)
              for policy in ("primary_owner", "owner", "listed_party", "unrestricted")}
    result = compare(routes["primary_owner"], weeks, cars, fleet, cut)
    alternatives, geometries, files = {}, {}, {}
    for name, route in routes.items():
        geometries[name] = route["geometry"]
        item = {k: v for k, v in route.items() if k != "geometry"}
        for policy, reduction in (("baseline", 0), ("change", cut)):
            run = simulate(weeks, route["mm"], cars, fleet, reduction)
            item[policy] = {key: value for key, value in run.items() if key != "history"}
            prefix = "" if name == "primary_owner" else name+"-"
            files[prefix+policy+".json"] = explore.compact(scenario(route, weeks[-1], cars, reduction))
        alternatives[name] = item
    result["alternatives"] = alternatives
    result["service_sources"] = [dict(r) for r in db.execute("SELECT * FROM source ORDER BY name")]
    files["cycles.json"] = explore.compact(result)
    files["service.html"] = dashboard(db, geometries, result)
    network.close()
    db.close()
    target.mkdir()
    for filename, data in files.items():
        with (target / filename).open("x", encoding="utf-8") as f:
            f.write(data)
    print(explore.compact(dict(folder=str(target), weeks=len(weeks), links=len(result["route"]["links"]),
                               extra_carloads=result["extra_carloads"],
                               fleet_difference=result["fleet_difference"])))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=capture.external)
    parser.add_argument("atlas", type=capture.external)
    parser.add_argument("--name", required=True)
    parser.add_argument("--cars", type=int, default=25)
    parser.add_argument("--fleet", type=int, default=300)
    parser.add_argument("--cut", type=int, default=20)
    args = parser.parse_args()
    try:
        export(args.folder, args.atlas, args.name, args.cars, args.fleet, args.cut)
    except (OSError, ValueError, KeyError, sqlite3.Error) as error:
        sys.exit(f"corridor experiment: {error}")
