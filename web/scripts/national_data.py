"""Cuts the national twin's data from the federal rail network and the railroads' weekly STB reports.

    python3 -I web/scripts/national_data.py <atlas/rail.sqlite> <service/service.sqlite> web/data/national

Writes, under the output folder:
  lines.bin.gz  what the map draws first: every US link in the federal file (235,703), its two nodes, owner, network
              class, track count, the large railroads listed on it as owner or tenant, and its bends thinned to within
              60 m, on a 16 m grid of a conic equal-area map of the lower 48 (Albers, 29.5 N and 45.5 N).
  facts.bin.gz  the rest of each link: the file's link and node numbers, miles, subdivision, yard and flags.
  tiles/      the same links' full shapes, in squares of 200 km, for when the map is close.
  service.json  the large railroads' weekly EP 724 reports: speed by train type, dwell at each named terminal,
              cars on line by type, trains held by type, and carloads originated by commodity.
  terminals.json  each named terminal, found among the federal file's yards by the names below.

Link numbers, lengths, owners, tenants, subdivisions, yard names and track counts are the file's own. Nothing is
written to either database.
"""
import gzip
import json
import math
import re
import sqlite3
import struct
import sys
from pathlib import Path

ROADS = ["BNSF", "UP", "CSXT", "NS", "CN", "CPKC", "AMTK", "KCS", "CP"]
NETS = "AFIMORSTXY"
# The STB reporter names, and the code the federal file uses for the same railroad.
# The federal file's TIMEZONE letters: none, Eastern, Central, Mountain, Pacific, Alaska (K), Hawaii (H), and
# Arizona (Z), which keeps Mountain Standard Time all year.
ZONES = ["", "E", "C", "M", "P", "K", "H", "Z"]
REPORTERS = {"BNSF": "BNSF", "UP": "UP", "CSX": "CSXT", "NS": "NS", "CN": "CN", "CPKC": "CPKC", "CP": "CPKC", "KCS": "CPKC"}

# Each named terminal and how to find it among the federal file's yard names: the railroad's own links whose YARDNAME
# matches the pattern in that state. Where a report names a yard the file doesn't, `near` gives a yard name that is the
# same terminal under the file's name (for example North Platte is Bailey Yard). The position is the middle of the
# links found.
TERMINALS = {
    "BNSF": {"Barstow, CA": ("BARSTOW", "CA"), "Denver, CO": ("31ST STREET|GLOBEVILLE|RENNICK", "CO"), "Fort Worth, TX": ("ALLIANCE|SAGINAW|FORT WORTH|NORTH YARD", "TX"),
             "Galesburg, IL": ("GALESBURG", "IL"), "Kansas City, KS": ("ARGENTINE|MURRAY", "KS|MO"), "Lincoln, NE": ("HOBSON|LINCOLN", "NE"), "Memphis, TN": ("TENNESSEE YARD|MEMPHIS", "TN"),
             "Northtown, MN": ("NORTHTOWN", "MN"), "Pasco, WA": ("PASCO", "WA"), "Tulsa, OK": ("CHEROKEE|TULSA", "OK")},
    "UP": {"Chicago (Proviso), IL": ("PROVISO", "IL"), "Fort Worth, TX": ("DAVIDSON|CENTENNIAL|FORT WORTH", "TX"), "Houston (Englewood), TX": ("ENGLEWOOD", "TX"),
           "Livonia, LA": ("LIVONIA", "LA"), "North Little Rock, AR": ("NORTH LITTLE ROCK|JENKS", "AR"), "North Platte East, NE": ("BAILEY|NORTH PLATTE", "NE"),
           "North Platte West, NE": ("BAILEY|NORTH PLATTE", "NE"), "Pine Bluff, AR": ("PINE BLUFF|SIMMS", "AR"), "Roseville, CA": ("ROSEVILLE|J R DAVIS|DAVIS", "CA"),
           "Santa Teresa": ("SANTA TERESA|STRAUSS", "NM"), "West Colton, CA": ("WEST COLTON|COLTON", "CA")},
    "CSXT": {"Baltimore, MD": ("BAYVIEW|CURTIS BAY|BALTIMORE", "MD"), "Chicago, IL": ("BARR|CHICAGO|59TH", "IL"), "Cincinnati, OH": ("QUEENSGATE", "OH"), "Indianapolis, IN": ("AVON|HAWTHORNE", "IN"),
             "Jacksonville, FL": ("MONCRIEF|DUVAL|JACKSONVILLE", "FL"), "Louisville, KY": ("OSBORN|LOUISVILLE", "KY"), "Nashville, TN": ("RADNOR", "TN"), "Rocky Mount, NC": ("ROCKY MOUNT|EMERSON", "NC"),
             "Selkirk, NY": ("SELKIRK", "NY"), "Toledo, OH": ("STANLEY|WALBRIDGE|TOLEDO", "OH"), "Waycross, GA": ("RICE|WAYCROSS", "GA")},
    "NS": {"ALLENTOWN": ("EAST PENN|ALLENTOWN", "PA"), "ATLANTA": ("INMAN|ATLANTA", "GA"), "BELLEVUE": ("BELLEVUE", "OH"), "BIRMINGHAM": ("NORRIS|BIRMINGHAM", "AL"), "CHATTANOOGA": ("DEBUTTS|CHATTANOOGA", "TN"),
           "CONWAY": ("CONWAY", "PA"), "DECATUR": ("DECATUR", "IL"), "ELKHART": ("ELKHART", "IN"), "LINWOOD": ("SPENCER|LINWOOD", "NC"), "MACON": ("BROSNAN|MACON", "GA"),
           "HARRISBURG": ("ENOLA|HARRISBURG|RUTHERFORD", "PA"), "ROANOKE": ("SHAFFERS|ROANOKE", "VA")},
    "CN": {"BATON ROUGE": ("BATON ROUGE|ANCHORAGE", "LA"), "CHAMPAIGN": ("CHAMPAIGN", "IL"), "FOND DU LAC": ("SHOPS|FOND DU LAC", "WI"), "GEISMAR": ("GEISMAR", "LA"), "JACKSON": ("JACKSON", "MS"),
           "KIRK YARD": ("KIRK", "IN"), "MARKHAM": ("MARKHAM", "IL"), "MEMPHIS": ("JOHNSTON|HARRISON|MEMPHIS", "TN"), "PROCTOR": ("PROCTOR", "MN"), "STEVENS POINT": ("STEVENS POINT|STEVENS", "WI")},
    "CPKC": {"Bensenville": ("BENSENVILLE", "IL"), "Harvey": ("HARVEY", "ND"), "Jackson": ("JACKSON", "MS"), "Kansas City": ("KNOCHE|KANSAS CITY", "MO|KS"), "Laredo": ("SANCHEZ|LAREDO", "TX"),
             "Meridian": ("MERIDIAN", "MS"), "Nahant": ("NAHANT", "IA"), "New Orleans": ("NEW ORLEANS|AVONDALE", "LA"), "Shreveport Yard": ("DERAMUS|SHREVEPORT", "LA"), "St. Paul": (r"ST\.? PAUL YARD|PIG.?S EYE", "MN")},
}

# Albers equal-area conic for the lower 48 (NAD83 parameters), on a sphere of the GRS80 authalic radius. Metres.
R = 6371007.2
P1, P2, LAT0, LON0 = map(math.radians, (29.5, 45.5, 23.0, -96.0))
N = (math.sin(P1) + math.sin(P2)) / 2
C = math.cos(P1) ** 2 + 2 * N * math.sin(P1)
RHO0 = R * math.sqrt(C - 2 * N * math.sin(LAT0)) / N


def albers(lon, lat):
    t = N * (math.radians(lon) - LON0)
    rho = R * math.sqrt(max(0.0, C - 2 * N * math.sin(math.radians(lat)))) / N
    return rho * math.sin(t), RHO0 - rho * math.cos(t)


def thin(points, tol):
    """Douglas-Peucker on projected points, keeping both ends."""
    if len(points) < 3:
        return points
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        i, j = stack.pop()
        (ax, ay), (bx, by) = points[i], points[j]
        dx, dy = bx - ax, by - ay
        l2 = dx * dx + dy * dy
        far, at = -1.0, -1
        for k in range(i + 1, j):
            px, py = points[k]
            if l2 == 0:
                d = math.hypot(px - ax, py - ay)
            else:
                u = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / l2))
                d = math.hypot(px - ax - u * dx, py - ay - u * dy)
            if d > far:
                far, at = d, k
        if far > tol:
            keep[at] = True
            stack += [(i, at), (at, j)]
    return [p for p, k in zip(points, keep) if k]


class Packer:
    """Little-endian arrays after a JSON header, gzipped. Each array starts on four bytes. An array may be stored as
    differences from the value `delta` places before it, and arrays of wider numbers are stored a byte plane at a time
    (every first byte, then every second byte, ...), which is what lets gzip find the repeats."""

    def __init__(self):
        self.parts, self.size, self.index = [], 0, {}

    def add(self, name, fmt, values, delta=0):
        values = list(values)
        if delta:
            values = values[:delta] + [values[i] - values[i - delta] for i in range(delta, len(values))]
            fmt = {"I": "i", "H": "h"}.get(fmt, fmt)
        data = struct.pack(f"<{len(values)}{fmt}", *values)
        width = struct.calcsize(fmt)
        if width > 1:
            data = b"".join(data[k::width] for k in range(width))
        self.index[name] = [self.size, len(values), fmt, delta]
        self.parts.append(data)
        self.size += len(data)
        pad = (-self.size) % 4
        if pad:
            self.parts.append(b"\0" * pad)
            self.size += pad

    def write(self, path, header):
        head = json.dumps({**header, "arrays": self.index}, separators=(",", ":")).encode()
        head += b" " * ((-(12 + len(head))) % 4)
        raw = b"FRRNET2\0" + struct.pack("<I", len(head)) + head + b"".join(self.parts)
        with open(path, "wb") as f:
            f.write(gzip.compress(raw, 9, mtime=0))


def main(rail_db, service_db, out_dir):
    out = Path(out_dir)
    (out / "tiles").mkdir(parents=True, exist_ok=True)
    db = sqlite3.connect(f"file:{rail_db}?mode=ro", uri=True)
    node_ids, node_xy = {}, []
    lower48 = [math.inf, math.inf, -math.inf, -math.inf]
    for nid, lon, lat in db.execute("SELECT id, lon, lat FROM nodes ORDER BY id"):
        node_ids[nid] = len(node_xy)
        node_xy.append(albers(lon, lat))
        # The box the map opens on: the lower 48, without Alaska, Hawaii and the lines in Canada and Mexico.
        if -125 <= lon <= -66.5 and 24.3 <= lat <= 49.1:
            x, y = node_xy[-1]
            lower48 = [min(lower48[0], x), min(lower48[1], y), max(lower48[2], x), max(lower48[3], y)]
    rights = {}
    for code, arc in db.execute("SELECT code, arc FROM parties"):
        if code in ROADS:
            rights[arc] = rights.get(arc, 0) | (1 << ROADS.index(code))
    owners, subs, yards, states = {}, {"": 0}, {"": 0}, {"": 0}
    cols = {k: [] for k in ("arc", "a", "b", "owner", "net", "tracks", "flags", "rights", "sub", "yard", "zone", "state", "miles", "istart")}
    inner, tile_links = [], {}
    TILE, UNIT = 200_000, 16  # tile side and overview grid, metres
    for arc, a, b, owner, net, miles, attrs, paths in db.execute("SELECT id, a, b, owner, net, miles, attrs, paths FROM lines ORDER BY id"):
        at = json.loads(attrs)
        shape = [albers(lon, lat) for lon, lat in json.loads(paths)[0]]
        owner = owner or ""
        if owner not in owners:
            owners[owner] = len(owners)
        sub = at.get("SUBDIV") or ""
        yard = at.get("YARDNAME") or ""
        subs.setdefault(sub, len(subs))
        yards.setdefault(yard, len(yards))
        cols["arc"].append(arc)
        cols["a"].append(node_ids[a])
        cols["b"].append(node_ids[b])
        cols["owner"].append(owners[owner])
        cols["net"].append(NETS.index(net) if net in NETS else 255)
        cols["tracks"].append(min(255, int(at.get("TRACKS") or 0)))
        cols["flags"].append((1 if at.get("STRACNET") else 0) | (2 if at.get("PASSNGR") else 0))
        cols["rights"].append(rights.get(arc, 0) | ((1 << ROADS.index(owner)) if owner in ROADS else 0))
        cols["sub"].append(subs[sub])
        cols["yard"].append(yards[yard])
        # The file's time zone letter, so that the 3D view can light each place at its own clock time.
        zone = at.get("TIMEZONE") or ""
        cols["zone"].append(ZONES.index(zone) if zone in ZONES else 0)
        cols["state"].append(states.setdefault(at.get("STATEAB") or "", len(states)))
        cols["miles"].append(miles or 0.0)
        thinned = thin(shape, 60.0)
        cols["istart"].append(len(inner) // 2)
        for x, y in thinned[1:-1]:
            inner += [round(x / UNIT), round(y / UNIT)]
        tx, ty = math.floor(shape[0][0] / TILE), math.floor(shape[0][1] / TILE)
        tile_links.setdefault((tx, ty), []).append((len(cols["arc"]) - 1, shape))
    cols["istart"].append(len(inner) // 2)
    n = len(cols["arc"])
    # Nodes are numbered in the order the links first reach them, so that neighbours sit near each other in the file
    # and their differences stay small. A link's shape is its two nodes with its own bends between.
    order = {}
    for i in range(n):
        for end in (cols["a"][i], cols["b"][i]):
            order.setdefault(end, len(order))
    by_new = sorted(order, key=order.get)
    file_ids = sorted(node_ids, key=node_ids.get)
    p = Packer()
    for name, fmt in (("owner", "H"), ("net", "B"), ("tracks", "B"), ("rights", "H")):
        p.add(name, fmt, cols[name])
    p.add("a", "I", [order[v] for v in cols["a"]], 1)
    p.add("b", "I", [order[v] for v in cols["b"]], 1)
    p.add("istart", "I", cols["istart"], 1)
    p.add("inner", "i", inner, 2)
    p.add("nodes", "i", [round(c / UNIT) for old in by_new for c in node_xy[old]], 2)
    f = Packer()
    f.add("arc", "I", cols["arc"], 1)
    f.add("nodeid", "I", [file_ids[old] for old in by_new], 1)
    f.add("miles", "I", [round(m * 1000) for m in cols["miles"]])
    for name, fmt in (("flags", "B"), ("sub", "H"), ("yard", "H"), ("zone", "B"), ("state", "B")):
        f.add(name, fmt, cols[name])
    tiles = []
    for (tx, ty), links in sorted(tile_links.items()):
        t = Packer()
        ids, starts, pts = [], [], []
        for i, shape in links:
            ids.append(i)
            starts.append(len(pts) // 2)
            pts += [round(c) for xy in shape for c in xy]
        starts.append(len(pts) // 2)
        t.add("links", "I", ids, 1)
        t.add("starts", "I", starts, 1)
        t.add("points", "i", pts, 2)
        t.write(out / "tiles" / f"{tx}_{ty}.bin.gz", {"tile": [tx, ty], "unit": 1})
        tiles.append([tx, ty])
    p.write(out / "lines.bin.gz", {
        "links": n, "nodes": len(by_new), "inner": len(inner) // 2, "unit": UNIT, "tile": TILE, "tiles": tiles, "tolerance": 60,
        "projection": "Albers equal-area conic, standard parallels 29.5 and 45.5 N, origin 23 N 96 W, sphere 6371007.2 m",
        "roads": ROADS, "nets": NETS, "owners": list(owners), "lower48": [round(v) for v in lower48],
    })
    f.write(out / "facts.bin.gz", {"links": n, "miles": "thousandths of a mile", "subs": list(subs), "yards": list(yards), "zones": ZONES, "states": list(states)})
    print(f"{n} links, {len(by_new)} nodes, {len(inner) // 2} bends kept, {len(tiles)} tiles", file=sys.stderr)

    # Terminals: the middle of the reporting railroad's own yard links whose name matches, in that state.
    found = {}
    for road, named in TERMINALS.items():
        bit = 1 << ROADS.index(road)
        for name, (pattern, states) in named.items():
            rx, st = re.compile(pattern, re.I), set(states.split("|"))
            xs, ys, count = 0.0, 0.0, 0
            for arc, owner, state, yard, paths in db.execute(
                "SELECT id, owner, state, json_extract(attrs,'$.YARDNAME'), paths FROM lines WHERE json_extract(attrs,'$.YARDNAME') IS NOT NULL"
                f" AND state IN ({','.join('?' * len(st))})", tuple(st)):
                if not rx.search(yard) or not (rights.get(arc, 0) & bit or owner == road):
                    continue
                for lon, lat in json.loads(paths)[0]:
                    x, y = albers(lon, lat)
                    xs, ys, count = xs + x, ys + y, count + 1
            found.setdefault(road, {})[name] = {"x": round(xs / count / UNIT), "y": round(ys / count / UNIT), "points": count} if count else None
    missing = [f"{r}: {n}" for r, d in found.items() for n, v in d.items() if v is None]
    (out / "terminals.json").write_text(json.dumps(found, separators=(",", ":")))
    print(f"terminals found: {sum(v is not None for d in found.values() for v in d.values())}; missing: {missing}", file=sys.stderr)

    # The weekly reports.
    sv = sqlite3.connect(f"file:{service_db}?mode=ro", uri=True)
    weeks = [w for (w,) in sv.execute("SELECT week FROM weeks ORDER BY week")]
    col_of = {c: weeks.index(w) for c, w in sv.execute("SELECT col, week FROM weeks")}
    series = {}

    def take(measure_like, key):
        for rownum, reporter, variable, detail in sv.execute("SELECT rownum, reporter, variable, detail FROM series WHERE measure LIKE ?", (measure_like,)):
            if reporter not in REPORTERS:
                continue
            vals = [None] * len(weeks)
            for col, value in sv.execute("SELECT col, value FROM readings WHERE rownum = ?", (rownum,)):
                if col in col_of and value is not None:
                    vals[col_of[col]] = round(value, 2)
            if any(v is not None for v in vals):
                series.setdefault(reporter, {}).setdefault(key, {})[" / ".join(x for x in (variable, detail) if x)] = vals

    take("Average Train Speed%", "speed")
    take("Average Terminal Dwell Time%", "dwell")
    take("Cars On Line%", "online")
    take("Weekly Average Number of Trains Holding%", "held")
    take("Weekly Carloads By 22%", "carloads")
    sources = [dict(zip(("name", "url", "captured_ms", "sha256"), row)) for row in sv.execute("SELECT name, url, captured_ms, sha256 FROM source")]
    (out / "service.json").write_text(json.dumps({"weeks": weeks, "reporters": REPORTERS, "source": sources, "series": series}, separators=(",", ":")))
    print(f"{len(weeks)} weeks, {sum(len(v) for r in series.values() for v in r.values())} series", file=sys.stderr)


if __name__ == "__main__":
    main(*sys.argv[1:4])
