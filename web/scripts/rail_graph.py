"""Cuts a routable piece out of the US rail network for the cross-country figure.

    python3 web/scripts/rail_graph.py <atlas/rail.sqlite> web/media/rails.json

It keeps every main-network link on a shortest path between two of the CITIES below, once over all railroads
and once for each large railroad on the links where the federal file lists it as an owner or a tenant. Link
numbers, lengths, owners, tenants, subdivisions and track counts are the file's own; lengths are millimeters,
converted as tools/public_rail/cycle.py converts them. Nothing is written to the database.
"""
import heapq
import json
import math
import sqlite3
import sys
from decimal import Decimal
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from network_layers import W, H, SS, pixels  # noqa: E402  the map's own projection

ROADS = ["BNSF", "UP", "CSXT", "NS", "CN", "CPKC"]
CITIES = [
    ("Albuquerque", "NM", 35.084, -106.648), ("Amarillo", "TX", 35.213, -101.832), ("Atlanta", "GA", 33.757, -84.398),
    ("Baltimore", "MD", 39.273, -76.633), ("Barstow", "CA", 34.905, -117.026), ("Billings", "MT", 45.781, -108.500),
    ("Birmingham", "AL", 33.513, -86.808), ("Boise", "ID", 43.590, -116.212), ("Boston", "MA", 42.362, -71.117),
    ("Buffalo", "NY", 42.878, -78.848), ("Charlotte", "NC", 35.240, -80.827), ("Cheyenne", "WY", 41.131, -104.815),
    ("Chicago", "IL", 41.838, -87.651), ("Cincinnati", "OH", 39.106, -84.540), ("Cleveland", "OH", 41.488, -81.690),
    ("Dallas", "TX", 32.776, -96.808), ("Denver", "CO", 39.780, -104.985), ("Des Moines", "IA", 41.583, -93.615),
    ("Detroit", "MI", 42.320, -83.090), ("Duluth", "MN", 46.760, -92.120), ("El Paso", "TX", 31.759, -106.494),
    ("Fargo", "ND", 46.877, -96.785), ("Gillette", "WY", 44.292, -105.500), ("Harrisburg", "PA", 40.262, -76.880),
    ("Houston", "TX", 29.768, -95.350), ("Indianapolis", "IN", 39.762, -86.160), ("Jacksonville", "FL", 30.330, -81.690),
    ("Kansas City", "MO", 39.107, -94.610), ("Laredo", "TX", 27.508, -99.515), ("Lincoln", "NE", 40.815, -96.715),
    ("Little Rock", "AR", 34.750, -92.290), ("Los Angeles", "CA", 34.010, -118.220), ("Louisville", "KY", 38.240, -85.770),
    ("Memphis", "TN", 35.120, -90.060), ("Miami", "FL", 25.845, -80.260), ("Milwaukee", "WI", 43.030, -87.920),
    ("Minneapolis", "MN", 44.985, -93.250), ("Mobile", "AL", 30.700, -88.045), ("Nashville", "TN", 36.150, -86.780),
    ("New Orleans", "LA", 29.960, -90.100), ("Newark", "NJ", 40.720, -74.150), ("Norfolk", "VA", 36.870, -76.270),
    ("North Platte", "NE", 41.145, -100.830), ("Oakland", "CA", 37.800, -122.290), ("Oklahoma City", "OK", 35.465, -97.510),
    ("Omaha", "NE", 41.250, -95.925), ("Philadelphia", "PA", 39.950, -75.200), ("Phoenix", "AZ", 33.445, -112.080),
    ("Pittsburgh", "PA", 40.445, -79.990), ("Portland", "OR", 45.540, -122.690), ("Richmond", "VA", 37.530, -77.440),
    ("Reno", "NV", 39.530, -119.800), ("Roanoke", "VA", 37.274, -79.938), ("Sacramento", "CA", 38.585, -121.500),
    ("Salt Lake City", "UT", 40.770, -111.920), ("San Antonio", "TX", 29.420, -98.480), ("Savannah", "GA", 32.080, -81.130),
    ("Seattle", "WA", 47.590, -122.330), ("Shreveport", "LA", 32.500, -93.760), ("Spokane", "WA", 47.655, -117.400),
    ("St. Louis", "MO", 38.620, -90.200), ("Tampa", "FL", 27.960, -82.440), ("Toledo", "OH", 41.640, -83.550),
    ("Tucson", "AZ", 32.225, -110.965),
]


def tree(graph, start):
    best, prev, queue = {start: 0}, {}, [(0, start)]
    while queue:
        cost, here = heapq.heappop(queue)
        if cost != best[here]:
            continue
        for there, w, arc in graph.get(here, ()):
            c = cost + w
            if c < best.get(there, math.inf):
                best[there], prev[there] = c, (here, arc)
                heapq.heappush(queue, (c, there))
    return best, prev


def simplify(p, tol):
    if len(p) < 3:
        return p
    (ax, ay), (bx, by) = p[0], p[-1]
    n = math.hypot(bx - ax, by - ay) or 1e-9
    d = [abs((bx - ax) * (ay - y) - (ax - x) * (by - ay)) / n for x, y in p]
    i = max(range(len(p)), key=d.__getitem__)
    return [p[0], p[-1]] if d[i] <= tol else simplify(p[: i + 1], tol)[:-1] + simplify(p[i:], tol)


def main(source, target):
    db = sqlite3.connect(f"file:{source}?mode=ro", uri=True)
    links = {i: (a, b, mi, owner) for i, a, b, mi, owner in db.execute("SELECT id,a,b,miles,owner FROM lines WHERE net='M' AND miles>0 ORDER BY id")}
    listed = {r: {arc for (arc,) in db.execute("SELECT DISTINCT arc FROM parties WHERE code=?", (r,))} for r in ROADS}
    nodes = {i: (lon, lat) for i, lon, lat in db.execute("SELECT id,lon,lat FROM nodes")}

    def graph(keep):
        g = {}
        for arc, (a, b, mi, _) in links.items():
            if a != b and (keep is None or arc in keep):
                w = round(mi * 1_000_000)
                g.setdefault(a, []).append((b, w, arc))
                g.setdefault(b, []).append((a, w, arc))
        return g

    full = graph(None)
    # City stations sit on the connected main network, at the busiest nearby junction.
    reach, _ = tree(full, links[334339][0])
    places = []
    for name, state, lat, lon in CITIES:
        def far(n):
            x, y = nodes[n]
            return math.hypot((x - lon) * math.cos(math.radians(lat)), y - lat)
        near = [n for n in reach if far(n) < 0.12] or [min(reach, key=far)]
        parties = lambda n: len({r for r in ROADS for _, _, arc in full[n] if arc in listed[r]})
        places.append((name, state, max(near, key=lambda n: (parties(n), -far(n)))))
    used = set()
    pairs = {}
    for i, road in enumerate([None, *ROADS]):
        g = graph(listed[road]) if road else full
        count = 0
        for a, (_, _, start) in enumerate(places):
            if start not in g:
                continue
            best, prev = tree(g, start)
            for _, _, end in places[a + 1:]:
                if end not in best:
                    continue
                count += 1
                while end != start:
                    end, arc = prev[end]
                    used.add(arc)
        pairs[road or "all"] = count
        print(road or "all", count, "pairs; links so far", len(used))

    subs, owners, rows = {}, {}, []
    index = {n: k for k, n in enumerate(sorted({x for arc in used for x in links[arc][:2]}))}
    for arc in sorted(used):
        a, b, _, owner = links[arc]
        attrs, paths = map(json.loads, db.execute("SELECT attrs,paths FROM lines WHERE id=?", (arc,)).fetchone())
        mm = round(Decimal(str(attrs["MILES"])) * 1_609_344)
        sub = (attrs["SUBDIV"] or "").strip().title()
        x, y = pixels([p[:2] for path in paths for p in path])
        shape = simplify(list(zip((x / SS).tolist(), (y / SS).tolist())), 0.12)[1:-1]
        # Interior points run from node a to node b, in tenths of a map pixel.
        ends = [pixels([nodes[n]]) for n in (a, b)]
        ax, ay = ends[0][0][0] / SS, ends[0][1][0] / SS
        if shape and math.hypot(x[0] / SS - ax, y[0] / SS - ay) > math.hypot(x[-1] / SS - ax, y[-1] / SS - ay):
            shape.reverse()
        rows.append([arc, index[a], index[b], mm, owners.setdefault(owner or "", len(owners)), subs.setdefault(sub, len(subs)),
                     attrs["TRACKS"] or 1, sum(1 << k for k, r in enumerate(ROADS) if arc in listed[r]),
                     [round(v * 10) for p in shape for v in p]])
    at = [pixels([nodes[n]]) for n in index]
    keep = lambda col: [r[col] for r in rows]
    step = lambda v: [v[0], *(b - a for a, b in zip(v, v[1:]))]
    data = {
        "size": [W, H], "roads": ROADS, "owners": list(owners), "subs": list(subs),
        "cities": [[n, s, index[k]] for n, s, k in places],
        "node": step(list(index)), "x": [round(p[0][0] / SS * 10) for p in at], "y": [round(p[1][0] / SS * 10) for p in at],
        "arc": step(keep(0)), "a": keep(1), "b": keep(2), "mm": keep(3), "owner": keep(4), "sub": keep(5), "tracks": keep(6),
        "listed": keep(7), "shape": {str(i): r[8] for i, r in enumerate(rows) if r[8]},
    }
    text = json.dumps(data, separators=(",", ":"))
    Path(target).write_text(text)
    print(len(rows), "links", round(sum(r[3] for r in rows) / 1_609_344), "miles", len(text), "bytes", pairs)


main(*sys.argv[1:])
