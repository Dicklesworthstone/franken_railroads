"""Offline NARN structural geography and STB respondent equipment explorer."""
import argparse
from collections import Counter
import heapq
import json
import math
from pathlib import Path
import sqlite3
import sys
from zipfile import BadZipFile

import capture
import equipment

SCOPE = ("Structural US-coded NARN links only. Separately captured layers, all NET codes "
         "unless filtered. No operating, access or dispatch inference. Separate 2025 R-1 "
         "respondent units with no positions or fleet allocation.")
SCHEMA = """
CREATE TABLE nodes(id INTEGER PRIMARY KEY, lon REAL, lat REAL,
                   country TEXT, state TEXT, attrs TEXT, page_sha256 TEXT);
CREATE TABLE lines(id INTEGER PRIMARY KEY, a INTEGER REFERENCES nodes, b INTEGER REFERENCES nodes,
                   state TEXT, net TEXT, miles REAL, owner TEXT, attrs TEXT, paths TEXT, page_sha256 TEXT);
CREATE VIRTUAL TABLE bounds USING rtree(id, west, east, south, north);
CREATE TABLE parties(code TEXT, role TEXT, arc INTEGER REFERENCES lines, slot INTEGER,
                     PRIMARY KEY(code,role,arc,slot)) WITHOUT ROWID;
CREATE TABLE sources(target TEXT PRIMARY KEY, disposition TEXT, endpoint TEXT,
                     captured_ms INTEGER, edit_ms INTEGER, objects INTEGER, manifest_row_sha256 TEXT);
"""


def compact(value):
    return json.dumps(value, separators=(",", ":"), allow_nan=False)


def point(lon, lat):
    if not (-180 <= lon <= 180 and -90 <= lat <= 90):
        raise ValueError(f"invalid geographic point {lon}, {lat}")
    return lon, lat


def network(db, nodes, lines):
    db.executescript(SCHEMA)
    available = set()
    for digest, feature in nodes:
        attrs, geometry = feature["attributes"], feature["geometry"]
        key = attrs["FRANODEID"]
        if type(key) is not int or key in available:
            raise ValueError(f"invalid or duplicate FRANODEID {key}")
        available.add(key)
        db.execute("INSERT INTO nodes VALUES(?,?,?,?,?,?,?)",
                   (key, *point(geometry["x"], geometry["y"]), attrs["COUNTRY"],
                    attrs["STATE"], compact(attrs), digest))

    seen = set()
    for digest, feature in lines:
        attrs = feature["attributes"]
        key = attrs["FRAARCID"]
        if type(key) is not int or key in seen:
            raise ValueError(f"invalid or duplicate FRAARCID {key}")
        seen.add(key)
        if attrs["COUNTRY"] != "US":
            continue
        a, b = attrs["FRFRANODE"], attrs["TOFRANODE"]
        missing = {a, b} - available
        if missing:
            raise ValueError(f"FRAARCID {key}: unresolved endpoints {missing}")
        paths = feature["geometry"]["paths"]
        if not paths or any(len(path) < 2 for path in paths) or not attrs["MILES"] > 0:
            raise ValueError(f"FRAARCID {key}: invalid geometry or mileage")
        west, east, south, north = 180, -180, 90, -90
        for part in paths:
            for p in part:
                lon, lat = point(*p)
                west, east = min(west, lon), max(east, lon)
                south, north = min(south, lat), max(north, lat)
        db.execute("INSERT INTO lines VALUES(?,?,?,?,?,?,?,?,?,?)",
                   (key, a, b, attrs["STATEAB"], attrs["NET"], attrs["MILES"],
                    attrs["RROWNER1"], compact(attrs), compact(paths), digest))
        db.execute("INSERT INTO bounds VALUES(?,?,?,?,?)", (key, west, east, south, north))
        for prefix, count in (("RROWNER", 3), ("TRKRGHTS", 9)):
            for slot in range(1, count + 1):
                code = attrs.get(f"{prefix}{slot}")
                if code:
                    db.execute("INSERT INTO parties VALUES(?,?,?,?)", (code, prefix, key, slot))
    db.executescript("""
        CREATE INDEX starts ON lines(a);
        CREATE INDEX ends ON lines(b);
        CREATE INDEX topology ON lines(id,a,b,miles,net);
        CREATE INDEX states ON lines(state);
        CREATE INDEX node_country ON nodes(country);
        CREATE INDEX node_lat ON nodes(lat);
        CREATE VIEW linked AS SELECT * FROM nodes
            WHERE EXISTS (SELECT 1 FROM lines WHERE a=nodes.id)
               OR EXISTS (SELECT 1 FROM lines WHERE b=nodes.id);
    """)


def summary(db):
    # Sequential scans avoid hundreds of thousands of random USB reads
    # when joining both ends of every link to the node table.
    countries = dict(db.execute("SELECT id,country FROM nodes"))
    ends, codes, unresolved = set(), Counter(), 0
    for a, b, net in db.execute("SELECT a,b,net FROM lines"):
        ends.update((a, b))
        codes[net] += 1
        if a not in countries or b not in countries:
            unresolved += 1
    linked = Counter()
    for k in ends:
        if k in countries:
            linked[countries[k]] += 1
    return {
        "sources": [dict(r) for r in db.execute("SELECT * FROM sources ORDER BY target")],
        "us_links": sum(codes.values()),
        "us_nodes": sum(c == "US" for c in countries.values()),
        "linked_nodes_by_country": linked,
        "links_by_net": codes,
        "unresolved": unresolved,
        "filings": [dict(r) for r in db.execute("""
            SELECT respondent,year, max(in_service) FILTER (WHERE line=10) AS locomotives_incl_aux,
                   max(in_service) FILTER (WHERE line=53) AS freight_cars_excl_cabooses
            FROM equipment GROUP BY respondent,year ORDER BY respondent""")],
    }


def build(root, target):
    # Validate the entire source set in memory. Only expose rail.sqlite after
    # reading the fresh on-volume copy back and checking its integrity.
    folder = capture.external(root / "narn")
    rows = capture.layers(folder / "sources.jsonl")
    db = sqlite3.connect(":memory:")
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA temp_store=MEMORY")
    db.execute("PRAGMA foreign_keys=ON")
    network(db, capture.features(folder, rows[capture.NODES][1]),
            capture.features(folder, rows[capture.LINES][1]))
    for key, (_, row) in rows.items():
        version = row["upstream"]["ArcGis"]
        db.execute("INSERT INTO sources VALUES(?,?,?,?,?,?,?)",
                   (key, row["disposition"], row["endpoint"], row["retrieved_at"],
                    version["data_last_edit_after"], version["object_ids"], capture.ROWS[key]))
    equipment.ingest(db, capture.external(root / "stb"))
    result = summary(db)
    if not result["us_links"] or result["unresolved"]:
        raise ValueError("empty or incomplete endpoint coverage")
    db.execute("PRAGMA user_version=1")
    db.commit()
    target.mkdir()
    partial = target / "building.sqlite"
    out = sqlite3.connect(partial)
    try:
        out.execute("PRAGMA journal_mode=MEMORY")
        out.execute("PRAGMA temp_store=MEMORY")
        db.backup(out)
        if (out.execute("PRAGMA integrity_check").fetchall() != [("ok",)]
                or out.execute("PRAGMA foreign_key_check").fetchone()):
            raise ValueError("on-disk integrity check failed")
    finally:
        db.close()
        out.close()
    partial.rename(target / "rail.sqlite")
    return result


def opened(target):
    path = capture.external(target) / "rail.sqlite"
    db = sqlite3.connect(path.as_uri() + "?mode=ro&immutable=1", uri=True)
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA temp_store=MEMORY")
    db.execute("PRAGMA mmap_size=1073741824")
    if db.execute("PRAGMA user_version").fetchone()[0] != 1:
        raise ValueError(f"{path}: unsupported schema")
    return db


def node(db, key):
    row = db.execute("SELECT * FROM nodes WHERE id=?", (key,)).fetchone()
    if not row:
        raise ValueError(f"unknown FRANODEID {key}")
    return {"type": "Feature", "id": key,
            "properties": {**capture.decode(row["attrs"], f"node {key}"), "page_sha256": row["page_sha256"]},
            "geometry": {"type": "Point", "coordinates": [row["lon"], row["lat"]]}}


def line(db, key):
    row = db.execute("SELECT attrs,paths,page_sha256 FROM lines WHERE id=?", (key,)).fetchone()
    if not row:
        raise ValueError(f"unknown US FRAARCID {key}")
    return {"type": "Feature", "id": key,
            "properties": {**capture.decode(row["attrs"], f"link {key}"), "page_sha256": row["page_sha256"]},
            "geometry": {"type": "MultiLineString", "coordinates": capture.decode(row["paths"], f"link {key}")}}


def box(db, west, south, east, north):
    point(west, south)
    point(east, north)
    if west >= east or south >= north:
        raise ValueError("expected west south east north")
    matches = db.execute("""SELECT id FROM bounds WHERE east>=? AND north>=? AND west<=? AND south<=?
                            ORDER BY id LIMIT 5001""", (west, south, east, north)).fetchall()
    if len(matches) > 5000:
        raise ValueError("over 5000 intersecting bounding boxes, select a smaller window")
    return {"type": "FeatureCollection", "features": [line(db, r[0]) for r in matches]}


def nearby(db, lon, lat):
    point(lon, lat)
    # Rank linked points within a half-degree window by spherical distance.
    def distance(x, y):
        a = math.sin(math.radians(y - lat) / 2) ** 2
        b = math.cos(math.radians(lat)) * math.cos(math.radians(y))
        return 12742000 * math.asin(math.sqrt(a + b * math.sin(math.radians(x - lon) / 2) ** 2))

    rows = db.execute("""SELECT id,lon,lat FROM linked WHERE lat BETWEEN ? AND ?
                         AND lon BETWEEN ? AND ?""", (lat-.5, lat+.5, lon-.5, lon+.5))
    ranked = heapq.nsmallest(10, rows, key=lambda r: (distance(r[1], r[2]), r[0]))
    return {"nodes": [{"metres": round(distance(x, y), 1), "node": node(db, k)} for k, x, y in ranked]}


def route(db, start, end, nets=(), primary_owner=None, owner=None, listed_party=None):
    """Deterministic shortest undirected paths. Edge weights are source miles
    rounded per link to a millionth, ties settled by node ID then FRAARCID."""
    graph = {}
    filters = {name: code for name, code in (("primary_owner", primary_owner), ("owner", owner),
                                             ("listed_party", listed_party)) if code is not None}
    if len(filters) > 1:
        raise ValueError("choose one party filter")
    allowed = None
    if filters:
        code = next(iter(filters.values()))
        rows = db.execute("SELECT role,slot,arc FROM parties WHERE code=?", (code,))
        allowed = {arc for role, slot, arc in rows if listed_party is not None
                   or (role == "RROWNER" and (owner is not None or slot == 1))}
    for key, a, b, miles, net in db.execute("SELECT id,a,b,miles,net FROM lines ORDER BY id"):
        if (nets and net not in nets) or (allowed is not None and key not in allowed):
            continue
        weight = round(miles * 1_000_000)
        graph.setdefault(a, []).append((b, weight, key))
        graph.setdefault(b, []).append((a, weight, key))
    for key in (start, end):
        if key not in graph:
            raise ValueError(f"no selected US link at FRANODEID {key}")
    queue = [(0, start)]
    best, previous = {start: 0}, {}
    while queue:
        cost, here = heapq.heappop(queue)
        if cost != best[here]:
            continue
        if here == end:
            nodes, arcs = [end], []
            while here != start:
                here, arc = previous[here]
                nodes.append(here)
                arcs.append(arc)
            return {"miles": cost / 1_000_000, "links": len(arcs), "net_filter": list(nets),
                    **filters,
                    "franodeids": nodes[::-1], "fraarcids": arcs[::-1]}
        for there, weight, arc in graph[here]:
            updated = cost + weight
            if updated < best.get(there, math.inf):
                best[there] = updated
                previous[there] = here, arc
                heapq.heappush(queue, (updated, there))
    raise ValueError(f"disconnected FRANODEIDs {start} and {end}")


def query(db, args):
    match args.action:
        case "summary":
            return summary(db)
        case "line":
            return line(db, args.id)
        case "node":
            return node(db, args.id)
        case "box":
            return box(db, *args.bounds)
        case "near":
            return nearby(db, *args.point)
        case "route":
            travel = route(db, args.start, args.end, args.net, args.primary_owner, args.owner, args.listed_party)
            if args.geojson:
                travel.update(type="FeatureCollection",
                              features=[line(db, k) for k in travel["fraarcids"]])
            return travel
        case "fleet":
            rows = db.execute("SELECT * FROM equipment WHERE respondent=? ORDER BY line",
                              (args.respondent,))
            return {"index": equipment.INDEX, "rows": [dict(r) for r in rows]}


def main():
    parser = argparse.ArgumentParser(description=__doc__, epilog=SCOPE)
    parser.add_argument("--root", type=capture.external, required=True)
    parser.add_argument("--name", default="snapshot", help="new or existing build directory name")
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("build")
    commands.add_parser("summary")
    for item in ("line", "node"):
        commands.add_parser(item).add_argument("id", type=int)
    commands.add_parser("box", help="intersecting bounds, west south east north").add_argument(
        "bounds", type=float, nargs=4)
    commands.add_parser("near", help="nearby linked nodes, longitude latitude").add_argument(
        "point", type=float, nargs=2)
    path = commands.add_parser("route", help="structural path by FRANODEID")
    path.add_argument("start", type=int)
    path.add_argument("end", type=int)
    path.add_argument("--net", action="append", default=[], help="include NET code (repeatable)")
    parties = path.add_mutually_exclusive_group()
    parties.add_argument("--primary-owner", help="match RROWNER1")
    parties.add_argument("--owner", help="match any recorded owner slot")
    parties.add_argument("--listed-party", help="match any owner or TRKRGHTS slot, no access inference")
    path.add_argument("--geojson", action="store_true")
    commands.add_parser("fleet").add_argument("respondent", choices=equipment.FILES)
    args = parser.parse_args()
    if not args.name or args.name in (".", "..") or Path(args.name).name != args.name:
        parser.error("expected a single directory name under the selected root")
    target = args.root / args.name
    if args.action == "build":
        if target.exists():
            parser.error(f"{target} already exists, use a fresh --name")
        result = build(args.root, target)
    else:
        db = opened(target)
        try:
            result = query(db, args)
        finally:
            db.close()
    print(compact({"scope": SCOPE, **result}))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, sqlite3.Error, BadZipFile) as error:
        sys.exit(f"public rail: {error}")
