"""BDX-0085. Build an offline sibling of us-runs from the archived California data."""
import argparse
from base64 import b64encode
from collections import defaultdict
from hashlib import sha256
import math
import os
from pathlib import Path
import re

import numpy as np
from scipy.ndimage import gaussian_filter1d

import capture
import explore
import publish
import relief
import twin


CALIFORNIA = "3fc0e18f8c800db0cf088d239024c5e140de4916a0dcb8d9b381066d6538e385"
VIEWER = "fd90c261bde0cad0952caef36167dfe58ec9297e9259442b484d6b4247b85380"
MOJAVE = "3ab995d2aadd4c9a41896562a51f8632825797ec966a259e2b89b9d9e1b9a7d2"
FIRST, LAST = 319653, 322751
LIMIT = .024
STEP, TILE = 10, 1000


def chain(rows, start, end):
    """A single exact path or a refusal. Never pick a branch by row order."""
    adjacent = defaultdict(list)
    seen = set()
    for row in rows:
        arc, owner, net, subdivision, tracks, miles, a, b, parts, digest = row
        if (arc in seen or a == b or (owner, net, subdivision) != ("UP", "M", "MOJAVE (UP)")
                or not all(type(k) is int and k > 0 for k in (arc, a, b))
                or not math.isfinite(miles) or miles <= 0 or len(parts) != 1
                or len(parts[0]) < 2 or not re.fullmatch("[a-f0-9]{64}", digest)):
            raise ValueError(f"unsupported feature {arc}")
        seen.add(arc)
        for node in (a, b):
            adjacent[node].append(row)
    points, segments = [], []
    node = start
    while node != end:
        choices = [r for r in adjacent[node] if r[0] in seen]
        if len(choices) != 1:
            raise ValueError(f"missing or ambiguous link at {node}")
        arc, _, _, _, tracks, miles, a, b, parts, digest = choices[0]
        seen.remove(arc)
        line = [tuple(p[:2]) for p in parts[0]]  # Ignore regional pixel heights.
        reverse = node == b
        if reverse:
            line.reverse()
        if points and points[-1] != line[0]:
            raise ValueError(f"coordinate gap at node {node}")
        node = a if reverse else b
        points.extend(line[1:] if points else line)
        segments.append(dict(id=arc, source_nodes=[a, b], reverse=reverse, tracks=tracks,
                             miles=miles, page_sha256=digest, last_vertex=len(points)-1))
    if seen or not segments:
        raise ValueError("incomplete corridor")
    return points, segments


def alignment(s, ground, lower, upper):
    """HYPOTHESIS. Smooth in distance, then constrain grades around the loop.

    Two passes compute the least upper and greatest lower Lipschitz envelopes
    of the target heights. Their midpoint is slope bounded. Clipping it into
    the cone from each fixed crossing height preserves the bound on that side.
    """
    if upper <= lower or twin.RISE > LIMIT*(upper-lower):
        raise ValueError("impossible loop separation")
    grid = np.arange(0, s[-1]+STEP, STEP)
    smooth = gaussian_filter1d(np.interp(grid, s, ground), 400/STEP, mode="nearest")
    knots = np.r_[np.arange(0, lower, 500.), lower, upper, np.arange(upper+500, s[-1], 500.), s[-1]]
    target = np.interp(knots, grid, smooth)
    high, low = target.copy(), target.copy()
    for order in (range(1, len(knots)), range(len(knots)-2, -1, -1)):
        for i in order:
            j = i-order.step
            delta = LIMIT*abs(knots[i]-knots[j])
            high[i] = max(high[i], high[j]-delta)
            low[i] = min(low[i], low[j]+delta)
    datum = np.interp(upper, s, ground)
    anchor = np.where(knots <= lower, datum-twin.RISE, datum)
    band = LIMIT*np.abs(knots-np.where(knots <= lower, lower, upper))
    heights = np.clip((high+low)/2, anchor-band, anchor+band)
    return knots, heights


def profile(points, segments, dem):
    crossings = [i for i, p in enumerate(points) if p == twin.CENTER]
    if len(crossings) != 2:
        raise ValueError("expected two passes through the landmark")
    # Match the original loop's local tangent plane, including its scale.
    xy = (np.asarray(points)-twin.CENTER)*twin.local_scale(twin.CENTER[1])
    steps = np.linalg.norm(np.diff(xy, axis=0), axis=1)
    if not np.all(np.isfinite(steps) & (steps > 0)):
        raise ValueError("invalid or duplicate station")
    original = np.r_[0., steps.cumsum()]
    lower, upper = original[crossings]
    stations = np.union1d(original, np.arange(0., original[-1], STEP))
    def sample(s):
        pos = np.column_stack([np.interp(s, original, axis) for axis in xy.T])
        heights = dem(pos)
        if not np.all(np.isfinite(heights)):
            raise ValueError("invalid ground")
        return pos, heights
    _, raw = sample(stations)
    knots, rail = alignment(stations, raw, lower, upper)
    stations = np.union1d(stations, knots)
    pos, raw = sample(stations)
    model = np.interp(stations, knots, rail)
    # Keep precise chainages. Rounding stations can collapse a short segment.
    path = np.column_stack((stations, pos[:, 0], -pos[:, 1], model, raw))
    result = dict(path=path.tolist(), knots=np.column_stack((knots, rail)).tolist(),
                  cross=[lower, upper], rise=twin.RISE, grade_limit=LIMIT,
                  center=twin.CENTER, scale=twin.local_scale(twin.CENTER[1]).tolist(),
                  vertices=len(points), raw_offset_max_m=float(np.max(np.abs(model-raw))),
                  arcs=[dict(r, end_m=original[r["last_vertex"]]) for r in segments])
    return result


def terrain_tiles(path, dem):
    # 3 x 3 local tiles around the head, one copy per tile in the whole file.
    # Include both sides of grid seams. No interpolation across a void.
    keys = set()
    for _, x, z, *_ in path:
        i, j = math.floor(x/TILE), math.floor(z/TILE)
        keys.update((i+a, j+b) for a in (-1, 0, 1) for b in (-1, 0, 1))
    axis = np.arange(0, TILE+1, STEP)
    offsets = np.column_stack((np.tile(axis, len(axis)), np.repeat(axis, len(axis))))
    tiles = {}
    for i, j in sorted(keys):
        xy = (offsets + [i*TILE, j*TILE])*[1, -1]
        lon, lat = (twin.CENTER + xy/twin.local_scale(twin.CENTER[1])).T
        inside = (lon >= -119) & (lon <= -118) & (lat >= 35) & (lat <= 36)
        # Omit boundary triangles outside the one-degree footprint.
        values = np.full(len(xy), -32768, dtype="<i2")
        dm = np.rint(dem(xy[inside])*10)
        if not np.all(np.isfinite(dm) & (np.abs(dm) < 32768)):
            raise ValueError("outside decimetre range")
        values[inside] = dm.astype("<i2")
        tiles[f"{i},{j}"] = b64encode(values.tobytes()).decode("ascii")
    return dict(size=TILE, step=STEP, tiles=tiles)


def build(root):
    data = capture.verified(root/"us-runs/lines-CA.js", CALIFORNIA)
    prefix = b'window.layers["lines-CA"]='
    if not data.startswith(prefix) or not data.endswith(b";\n"):
        raise ValueError("invalid California export")
    rows = capture.decode(data[len(prefix):-2], "California")
    group = [r for r in rows if r[1:4] == ["UP", "M", "MOJAVE (UP)"]
             and all(-118.994 < x < -118.006 and 35.006 < y < 35.994
                     for line in r[8] for x, y, _ in line)]
    if len(group) != 44:
        raise ValueError(f"expected 44 in-bounds features, got {len(group)}")
    points, arcs = chain(group, FIRST, LAST)
    dem = twin.terrain(root)
    route = profile(points, arcs, dem)
    route.update(layer_sha256=CALIFORNIA, dem_sha256=relief.ledger(root, "usgs")["n36w119.tif"]["sha256"],
                 source=relief.USGS, net="M", owner="UP", subdivision="MOJAVE (UP)",
                 schema="frr.mojave-profile/v1", measured_grade=None, rail_elevation_m=None,
                 hypothesis="400 m Gaussian smoothing, 500 m grade sections, 2.4% bound, 77 ft loop",
                 columns=["horizontal_m", "east_m", "south_m", "hypothetical_rail_m", "dem_m"])
    return dict(route=route, terrain=terrain_tiles(route["path"], dem))


def page(source, model, three):
    payload = source.split('id="payload">', 1)[1].split("</script>", 1)[0]
    html = (twin.HERE/"twin.html").read_text().replace("__DATA__", payload)
    js = twin.bundle(three).decode()
    tag = '<script src="studio.js"></script>'
    if html.count(tag) != 1 or "</script" in js.lower():
        raise ValueError("unexpected script boundary")
    packed = explore.compact(model).replace("<", "\\u003c")
    html = html.replace(tag, '<script type="application/json" id="relief">'+packed+'</script>\n<script>'+js+'</script>')
    html = html.replace('href="layers.json"', 'href="../us-runs/layers.json"').replace(
        'href="corridor.json"', 'href="../us-runs/corridor.json"')
    # Identify the entire unmarked offline page, including the embedded
    # data, renderer and controls. Never use a build date as an identity.
    marker = '<span id="edition">'
    if html.count(marker) != 1:
        raise ValueError("missing or duplicated edition marker")
    identity = sha256(html.encode()).hexdigest()
    return html.replace(marker, f'<span id="edition" data-build="{identity}">').encode()


def repack(path):
    """Recover only the two JSON inputs from the byte-pinned BDX-0085 export."""
    source = capture.verified(publish.source_path(path, MOJAVE), MOJAVE).decode()
    packed = source.split('id="relief">', 1)[1].split("</script>", 1)[0]
    model = capture.decode(packed.encode(), path)
    model["standalone"] = True
    return source, model


def inputs(root, repack_from=None):
    if repack_from is not None:
        return repack(repack_from)
    path = publish.source_path(root/"us-runs/index.html", VIEWER)
    return capture.verified(path, VIEWER).decode(), build(root)


def scratch(path):
    """Build verification pages away from user-facing launchers and archives."""
    folder = Path(path)
    base = (Path(os.environ["BUILD_SSD"])/"scratch").resolve(strict=True)
    if folder.is_symlink() or not folder.is_dir() or not folder.resolve().is_relative_to(base):
        raise ValueError("expected an existing build scratch directory")
    return folder.resolve(strict=True)


def render(root, name, three, repack_from=None, verify_in=None):
    if not re.fullmatch("[A-Za-z0-9_-]+", name):
        raise ValueError("bad export name")
    if verify_in is not None:
        if not publish.REPEAT.fullmatch(name):
            raise ValueError("use a verification-XXXX-final-a or -b name for scratch builds")
        folder = scratch(verify_in)/name
    else:
        folder = root/name
    if folder.exists():
        raise FileExistsError(folder)
    if (folder.parent/"current/index.html").exists() or (folder.parent/"Start.html").exists():
        raise ValueError("keep new exports outside the installation with --verify-in")
    source, model = inputs(root, repack_from)
    route = model["route"]
    print(len(route["arcs"]), "links", len(route["path"]), "samples", route["path"][-1][0],
          "m", len(model["terrain"]["tiles"]), "tiles", route["raw_offset_max_m"], "m max residual",
          flush=True)
    content = page(source, model, three)
    folder.mkdir()
    with (folder/"index.html").open("xb") as output:
        output.write(content)
    print(folder/"index.html", len(content), sha256(content).hexdigest(), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--repack-from", type=Path,
                        help="build a standalone corridor from the original BDX-0085 index.html")
    parser.add_argument("--verify-in", type=scratch, help="stage a verification pair under BUILD_SSD/scratch")
    parser.add_argument("--name", required=True)
    parser.add_argument("--three", type=Path, default=twin.THREE)
    args = parser.parse_args()
    root = args.root.resolve(strict=True) if args.repack_from else capture.external(args.root)
    render(root, args.name, args.three.resolve(), args.repack_from, args.verify_in)
