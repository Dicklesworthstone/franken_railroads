"""Prepare and fetch the bounded public terrain inventory for the national train view.

The three commands are separate. 'plan' reads the actual map and writes a dated inventory.
'capture' uses that exact inventory on the build drive. Only 'capture' uses the network.
terrain_pack.py consumes the saved files offline. See web/README.md for provenance.
"""

import argparse
import datetime
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import struct
import sys
import time
import urllib.error
import urllib.request

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from national_data import C, LON0, N, R, RHO0, albers

DATA = Path(__file__).resolve().parents[1] / "data/national"
HEIGHTS = "https://s3.amazonaws.com/elevation-tiles-prod/geotiff"
IMAGES = "https://basemap.nationalmap.gov/arcgis/rest/services/USGSImageryOnly/MapServer/tile"
AGENT = "frr-terrain/0.1"
# Pick a point on a real shape, never put the train at the nominal landmark.
# A link number is the zero-based index used by the web map. Both direction and
# progress along this link matter when the same place is approached from the east.
STOPS = (
    ("donner", "Donner Pass", "UP", -120.291, 39.314),
    ("iowa", "Southern Iowa", "BNSF", -93.2402, 40.9727),
    ("horseshoe", "Horseshoe Curve", "NS", -78.4859, 40.4967),
    ("glacier", "Marias Pass", "BNSF", -113.6131, 48.2770),
    ("tehachapi", "Tehachapi", "BNSF", -118.5372, 35.1996),
    ("cajon", "Cajon Pass", "UP", -117.4719, 34.3060),
)


def require(ok, why):
    if not ok:
        raise ValueError(why)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def tile_shapes(data):
    """Undo the byte planes and signed differences in national_data.Packer."""
    raw = gzip.decompress(data)
    require(raw[:8] == b"FRRNET2\0", "map format")
    base = 12 + struct.unpack_from("<I", raw, 8)[0]
    header = json.loads(raw[12:base])
    require(header["unit"] == 1, "expected whole map metres")

    def unpack(name, step):
        start, length, fmt, delta = header["arrays"][name]
        require(fmt == "i" and delta == step and length % step == 0, "bad plane " + name)
        planes = np.frombuffer(raw, np.uint8, length * 4, base + start).reshape(4, length)
        return planes.T.copy().view("<i4").reshape(-1, step).cumsum(axis=0)

    links = unpack("links", 1).ravel()
    starts = unpack("starts", 1).ravel()
    points = unpack("points", 2)
    require(len(starts) == len(links) + 1 and starts[0] == 0 and starts[-1] == len(points)
            and (np.diff(starts) >= 2).all(), "invalid shape boundaries")
    for link, start, end in zip(links, starts, starts[1:], strict=False):
        yield int(link), points[start:end]


def geographic(x, y):
    """Inverse of the map's Albers projection, in radians."""
    rho = np.hypot(x, RHO0 - y)
    lon = LON0 + np.arctan2(x, RHO0 - y) / N
    lat = np.arcsin((C - (rho * N / R)**2) / (2 * N))
    return lon, lat


def grid(lon, lat, zoom):
    n = 2**zoom
    return (lon / math.pi + 1) * n / 2, (1 - np.arcsinh(np.tan(lat)) / math.pi) * n / 2


def regional_tiles(segments):
    """Circle of visible ground, plus the half-pixel border used for interpolation.

    The longest segment in the shapes exceeds 8 km. Subdivide in the same map
    metres the ride interpolates, then cover the distance to the two midpoints
    with a 66 m margin (64 m × 1.03 for projection scale). Each circle fits within
    half a tile in this latitude range. Check the tile under the train and the
    three candidates across its nearest horizontal and vertical edges.
    """
    p, q = segments[:, 0], segments[:, 1]
    subdivisions = np.maximum(1, np.ceil(np.hypot(*(q - p).T) / 128).astype(int))
    length = subdivisions + 1
    indices = np.repeat(np.arange(len(p)), length)
    j = np.arange(len(indices)) - np.repeat(np.cumsum(length) - length, length)
    xy = p[indices] + (q - p)[indices] * (j / subdivisions[indices])[:, None]
    lon, lat = geographic(*xy.T)
    require(np.all((lat > 0) & (lat < math.pi / 3)), "route outside supported latitudes")
    u, v = grid(lon, lat, 8)
    a, b = np.floor(u), np.floor(v)
    keys = set(np.unique(a * 256 + b).astype(int).tolist())
    radius = 24_066 / R
    scale = 2 * math.pi / 256
    edge = 0.5 / 512  # a neighbouring pixel may be needed at the outer edge
    # Nearest longitude and latitude interval of each candidate. For a fixed
    # longitude the maximum dot product is at atan(tan(lat) / cos(delta)).
    for i, k in ((1, 0), (0, 1), (1, 1)):
        x = a + i * np.where(u - a < .5, -1, 1)
        y = b + k * np.where(v - b < .5, -1, 1)
        delta = np.maximum(0, np.abs(u - (x + .5)) - .5 - edge) * scale
        north = np.arctan(np.sinh(math.pi - scale * (y - edge)))
        south = np.arctan(np.sinh(math.pi - scale * (y + 1 + edge)))
        close = np.clip(np.arctan2(np.sin(lat), np.cos(lat) * np.cos(delta)), south, north)
        dot = np.sin(lat) * np.sin(close) + np.cos(lat) * np.cos(close) * np.cos(delta)
        keys.update(np.unique((x * 256 + y)[dot >= math.cos(radius)]).astype(int).tolist())
    return {divmod(key, 256) for key in keys}


def nearest(stop, tracks):
    name, label, road, lon, lat = stop
    target = np.array(albers(lon, lat))
    best = None
    for link, shape in tracks.items():
        # The inexpensive rectangle test also skips yards in other states.
        if np.any(target < shape.min(0) - 3000) or np.any(target > shape.max(0) + 3000):
            continue
        start, direction = shape[:-1], np.diff(shape, axis=0)
        length = np.hypot(*direction.T)
        fraction = np.clip(((target - start) * direction).sum(1) / np.maximum(length**2, 1), 0, 1)
        points = start + direction * fraction[:, None]
        distance = np.hypot(*(points - target).T)
        j = int(distance.argmin())
        if best is None or (distance[j], link) < best[:2]:
            at = (length[:j].sum() + fraction[j] * length[j]) / length.sum()
            best = float(distance[j]), link, float(at), geographic(*points[j])
    require(best and best[0] < 3000, "no service near " + name)
    _, link, progress, (x, y) = best
    return dict(id=name, label=label, road=road, link=link, fraction=progress,
                lon=math.degrees(x), lat=math.degrees(y))


def request(kind, zoom, x, y):
    if kind == "dem":
        require(zoom in (8, 12, 13), "unlisted height level")
        url = f"{HEIGHTS}/{zoom}/{x}/{y}.tif"
        ext = "tif"
    else:
        require(kind == "aerial" and zoom in (13, 15), "unlisted imagery")
        url = f"{IMAGES}/{zoom}/{y}/{x}"
        ext = "jpg"
    return dict(kind=kind, z=zoom, x=x, y=y, url=url, file=f"{kind}-{zoom}-{x}-{y}.{ext}")


def inventory():
    raw = (DATA / "routes.json").read_bytes()
    routes = [r for r in json.loads(raw)["routes"] if r["miles"] >= 50]
    require(len(routes) == 616, "review the route change before another capture")
    roads = {}
    for route in routes:
        for v in route["legs"]:
            roads.setdefault(abs(v) - 1, set()).add(route["road"])
    shapes, hashes, tiles = {}, {}, set()
    for file in sorted((DATA / "tiles").glob("*.bin.gz")):
        blob = file.read_bytes()
        hashes[file.name] = sha(blob)
        segments = []
        for link, shape in tile_shapes(blob):
            if link not in roads:
                continue
            require(link not in shapes, f"duplicate link {link}")
            shapes[link] = shape
            segments.append(np.stack([shape[:-1], shape[1:]], axis=1))
        if segments:
            tiles.update(regional_tiles(np.concatenate(segments)))
    require(shapes.keys() == roads.keys(), "unresolved train links")
    stops = [nearest(s, {i: v for i, v in shapes.items() if s[2] in roads[i]}) for s in STOPS]
    files = {}

    def add(kind, z, x, y):
        row = request(kind, z, int(x), int(y))
        files[row["file"]] = row

    # Include the first-view locations up front so the format can be inspected
    # on a small sample before starting the rest. Never repeat a source URL.
    centres = [(math.radians(s["lon"]), math.radians(s["lat"])) for s in stops]
    for lon, lat in centres:
        x, y = map(math.floor, grid(lon, lat, 8))
        require((x, y) in tiles, "landmark outside measured area")
        add("dem", 8, x, y)
    for kind, z in (("dem", 13), ("dem", 12), ("aerial", 15), ("aerial", 13)):
        for lon, lat in centres:
            cx, cy = map(math.floor, grid(lon, lat, z))
            for dx in (0, -1, 1):
                for dy in (0, -1, 1):
                    add(kind, z, cx + dx, cy + dy)
    for x, y in sorted(tiles):
        add("dem", 8, x, y)
    return dict(routes_sha256=sha(raw), shapes_sha256=hashes, routes=len(routes), links=len(shapes),
                points=sum(map(len, shapes.values())), margin_m=24000,
                regional=len(tiles), stops=stops, files=list(files.values()))


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def fetch(folder, item, opener):
    """Open one new file once. Retain refusals and truncated bytes separately from successes."""
    path = folder / item["file"]
    row = {"file": path.name, "at": utc(), "status": None}
    request = urllib.request.Request(item["url"], headers={"User-Agent": AGENT})
    with path.open("xb") as out:
        try:
            try:
                response = opener.open(request, timeout=45)
            except urllib.error.HTTPError as exc:
                response = exc  # preserve the error response itself
            with response:
                row.update(status=response.code, media=response.headers.get_content_type(),
                           modified=response.headers.get("Last-Modified"))
                while chunk := response.read(64 * 1024):
                    out.write(chunk)
                    require(out.tell() <= 8_388_608, "oversized tile")
                declared = response.headers.get("Content-Length")
                require(not declared or int(declared) == out.tell(), "short response")
                if response.code == 200:
                    require(row["media"].startswith(("image/", "application/octet-stream")), "unexpected response")
                    require(out.tell() > 0, "empty tile")
        except Exception as exc:
            row["error"] = str(exc)
    row.update(size=path.stat().st_size, sha256=sha(path.read_bytes()))
    return row


def capture(folder, plan, kind, limit):
    """Capture only previously unattempted entries. Stop on an unexpected response."""
    require(folder.is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()), "capture requires BUILD_SSD")
    stored = json.loads((folder / "inventory.json").read_bytes())
    require(stored["inventory"] == plan and stored["agent"] == AGENT, "inventory mismatch")
    log = folder / "captures.jsonl"
    rows = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []

    def check(row):
        require(row["status"] in (200, 404) and "error" not in row,
                f"stopped on {row['file']}, {row['status']} {row.get('error', '')}")

    previous = set()
    for row in rows:
        check(row)
        require(row["file"] not in previous, "duplicate capture")
        previous.add(row["file"])
    todo = [i for i in plan["files"] if i["file"] not in previous and (kind is None or i["kind"] == kind)]
    require(not any((folder / i["file"]).exists() for i in todo), "preserve incomplete capture")
    opener = urllib.request.build_opener(NoRedirect)
    with log.open("a", encoding="utf-8") as out:
        for i, item in enumerate(todo[:limit], 1):
            if previous or i > 1:
                time.sleep(1.05)
            row = fetch(folder, item, opener)
            print(json.dumps(row), file=out, flush=True)
            print(i, row["file"], row["status"], row["size"], flush=True)
            check(row)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("plan", "capture"))
    parser.add_argument("directory", type=Path)
    parser.add_argument("--kind", choices=["dem", "aerial"])
    parser.add_argument("--limit", type=int)
    args = parser.parse_args()
    require(args.limit is None or args.limit > 0, "limit must be positive")
    plan = inventory()
    folder = args.directory.resolve()
    if args.command == "plan":
        folder.mkdir()
        with (folder / "inventory.json").open("x", encoding="utf-8") as out:
            json.dump(dict(created=utc(), agent=AGENT, inventory=plan), out, indent=2, allow_nan=False)
            out.write("\n")
        print(len(plan["files"]), "unique files,", plan["regional"], "regional tiles")
    else:
        capture(folder, plan, args.kind, args.limit)


if __name__ == "__main__":
    main()
