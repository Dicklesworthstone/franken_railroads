"""Independent dimensional calculation for the seed-42 passing meet."""
from collections import defaultdict
from heapq import heappop, heappush
from itertools import accumulate

from freight_checks import check, fields, unique


def geometry(topology):
    fields("topology", topology, schema="frr.generated-physical-topology/v1",
           card="gen:shortline-mini/v1", seed="42")
    links = unique(topology["links"], "id", "topology")
    graph = defaultdict(list)
    for key, edge in links.items():
        a, b, length = edge["from"], edge["to"], edge["length_mm"]
        check("topology.mm", True, a != b and length > 0)
        graph[a].append((length, b, key))
        graph[b].append((length, a, key))
    settled = {}
    queue = [(0, topology["yard"], [])]
    while queue:
        dist, here, path = heappop(queue)
        if here in settled:
            continue
        settled[here] = (dist, path)
        for mm, there, key in graph[here]:
            if there not in settled:
                heappush(queue, (dist+mm, there, [*path, key]))
    check("topology.reachable", sorted(topology["anchors"]), sorted(settled))
    sites = unique(topology["sites"], "site", "topology")
    check("topology.sites", ["customer-1", "customer-2", "customer-3", "interchange"], sorted(sites))
    for name, site in sites.items():
        check("shortest_mm." + name, settled[site["anchor"]], (site["distance_mm"], site["links_from_yard"]))
    return [links[key] for key in sites["interchange"]["links_from_yard"]]


def duration(mm, speed):
    return (1000*mm + speed-1) // speed


def engineering(topology):
    main = geometry(topology)
    nodes = [topology["yard"]] + [e["to"] for e in main]
    check("corridor.orientation", nodes[:-1], [e["from"] for e in main])
    (loop,) = [e for e in topology["links"] if e["kind"] == "passing_siding"]
    start, end = nodes.index(loop["from"]), nodes.index(loop["to"])
    check("siding.fit_mm", True, start < end and 250000 <= loop["length_mm"])
    east = main[:start] + [loop] + main[end:]
    west = main[::-1]
    # The westbound head waits at the entry until the shorter train is
    # parked. East waits at its exit until the long train's rear clears.
    def exits(edges, speed):
        return list(accumulate(duration(edge["length_mm"], speed) for edge in edges))

    e, w = exits(east, 15000), exits(west, 12000)
    approach, far = len(main)-end, len(main)-start
    check("turnout.space", True, west[far]["length_mm"] >= 450000)
    wait = max(0, e[start] - w[approach-1])
    w[approach:] = [ms+wait for ms in w[approach:]]
    cleared = w[far-1] + duration(450000, 12000)
    dwell = max(0, cleared - e[start])
    e[start+1:] = [ms+dwell for ms in e[start+1:]]
    check("opposing.rear_ms", True, cleared <= e[start+1] - duration(east[start+1]["length_mm"], 15000))
    exits_ms = [e, w]
    tails = [e[-1]+duration(250000, 15000), w[-1]+duration(450000, 12000)]
    paths = [[s["length_mm"] for s in path] for path in (east, west)]
    combined = sum(paths[0])*600000 + sum(paths[1])*900000
    track = sum(l["length_mm"] for l in topology["links"])
    route = sum(l["length_mm"] for l in main if l["kind"] == "main")
    lead = e[0] + duration(250000, 15000) + tails[1]-w[-2]
    return dict(paths=paths, head_ms=exits_ms, tail_ms=tails, siding=loop["id"],
                route_mm=route, track_mm=track, gross_kg_mm=combined, yard_train_ms=lead)


def example(topology, stdout):
    x = engineering(topology)
    lines = ["Synthetic meet on gen:shortline-mini/v1 (seed 42)", f"Siding {x['siding']} used by the eastbound train"]
    for i, name in enumerate(["eastbound", "westbound"]):
        lines.append(f"{name}: {len(x['paths'][i])} spans, head departure 0 ms, "
                     f"head arrival {x['head_ms'][i][-1]} ms, rear clear {x['tail_ms'][i]} ms")
    lines.extend([f"Yard lead during the meet: 2 entries, 1500000 gross kg, {x['yard_train_ms']} train-ms occupied",
                  f"Route length {x['route_mm']} mm, track length {x['track_mm']} mm",
                  f"Total gross mass-distance: {x['gross_kg_mm']} kg·mm"])
    check("example.engineering_only", lines, stdout.splitlines())
    return x


def actual(topology, report):
    x = engineering(topology)
    fields("siding", report, siding=x["siding"], siding_train=report["trains"][0]["train"],
           topology_digest=topology["topology_digest"], events=45, cars=28)
    for i, (train, sizes) in enumerate(zip(report["trains"], [(250000, 600000, 15000), (450000, 900000, 12000)], strict=True)):
        check("meet.dimensions", sizes, tuple(int(train[k]) for k in ("length_mm", "gross_kg", "speed_mm_per_s")))
        rows = [u for u in report["usage"] if u["train"] == train["train"]]
        check("meet.distance_mm", x["paths"][i], [int(u["distance_mm"]) for u in rows])
        check("meet.head_ms", x["head_ms"][i], [u["tick_ms"] for u in rows])
        arrivals = [c["tick_ms"] for c in report["car_arrivals"] if c["train"] == train["train"]]
        check("meet.clear_ms", [x["tail_ms"][i]] * train["cars"], arrivals)
    check("meet.gross_kg_mm", x["gross_kg_mm"], int(report["totals"]["gross_mass_distance_kg_mm"]))
    return x
