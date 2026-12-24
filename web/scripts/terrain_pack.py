"""Convert the saved national terrain tiles to small, independently readable web assets.

No network. GeoTIFF pixel i,j is a point at (x+(i+1/2)/512, y+(j+1/2)/512).
Heights are metres. Keep integer grids exact, round floating grids to 1/16 m,
and flag suspected spikes separately from missing observations. Photography
stays in its original JPEG bytes.
"""

import argparse
import gzip
import io
import json
import math
from pathlib import Path
import struct
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from terrain_inventory import AGENT, HEIGHTS, IMAGES, inventory, require, sha
from terrain_map import shaded_map

HEADER = struct.Struct("<8sBBHHh")
MAGIC = b"FRRDEM1\0"
SIDE = 512
NODATA, SUSPECT = -32768, -32767


def read_dem(data, item):
    """Check the CRS, sample conventions and *actual location*, before conversion."""
    with Image.open(io.BytesIO(data)) as im:
        require(im.format == "TIFF" and im.size == (SIDE, SIDE), "not a terrain tile")
        tags = im.tag_v2
        directory = tags[34735]
        keys = {directory[i]: directory[i+1:i+4] for i in range(4, len(directory), 4)}
        require(keys[3072] == (0, 1, 3857) and keys[1025] == (0, 1, 2), "expected Web Mercator point samples")
        extent = math.pi * 6378137
        step = extent * 2 / ((2 ** item["z"]) * SIDE)
        corner = (0, 0, 0, (item["x"] * SIDE + 0.5) * step - extent,
                  extent - (item["y"] * SIDE + 0.5) * step, 0)
        require(np.allclose(tags[33550], [step, step, 0], rtol=0, atol=1e-7)
                and np.allclose(tags[33922], corner, rtol=0, atol=1e-5), "location does not match tile address")
        require((tags[258], tags[339]) in (((16,), (2,)), ((32,), (3,))), "expected signed or floating sample")
        heights = np.array(im, dtype=np.float64)
        null = float(tags[42113])
        if im.mode == "F":
            null = float(np.float32(null))
        heights[heights == null] = np.nan
        return heights, (16 if im.mode == "F" else 1)


def suspect(heights, zoom):
    """Exclude single-pixel excursions from the view. Preserve the original file.

    One real Sierra tile jumps from 1,899 to -4,079 m in one pixel. Reject only
    an isolated jump with multiple neighbours, never a sign, colour or a zero.
    Use a smaller bound at the finer ground spacing. Without nearby evidence,
    mark no spike. The mask is a visual quality rule, not a survey correction.
    """
    threshold = 500 if zoom == 8 else 125
    padded = np.pad(heights, 1, constant_values=np.nan)
    valid = np.isfinite(heights)
    known = np.zeros(heights.shape, dtype=np.uint8)
    close = np.zeros_like(known)
    for row in range(3):
        for col in range(3):
            if row == col == 1:
                continue
            other = padded[row:row+heights.shape[0], col:col+heights.shape[1]]
            known += np.isfinite(other)
            close += np.abs(other - heights) <= threshold
    return valid & (known >= 3) & (close == 0)


def encode(heights, item, units):
    require(heights.shape == (SIDE, SIDE) and units in (1, 16), "wrong raster or precision")
    missing = ~np.isfinite(heights)
    skip = suspect(heights, item["z"])
    values = ~missing & ~skip
    valid = heights[values]
    centre = int(round((valid.max() + valid.min()) / 2)) if valid.size and units > 1 else 0
    samples = np.rint((valid - centre) * units)
    require(np.all(samples > SUSPECT) and np.all(samples <= 32767), "unrepresentable elevation")
    require(np.all(np.abs(centre + samples / units - valid) <= (0.5 / units if units > 1 else 0)),
            "loss at declared precision")
    raw = np.full_like(heights, NODATA, dtype="<i2")
    raw[skip] = SUSPECT
    raw[values] = samples
    # Mixed second differences, modulo 2^16. Gentle slopes give small errors
    # of either sign. Zig-zag coding leaves almost the whole high plane blank.
    diff = raw.copy()
    diff[1:] -= raw[:-1]
    diff[:, 1:] -= diff[:, :-1].copy()
    zigzag = ((diff << 1) ^ (diff >> 15)).astype("<u2")
    header = HEADER.pack(MAGIC, item["z"], units, item["x"], item["y"], centre)
    planes = zigzag.ravel().view(np.uint8).reshape(-1, 2).T.tobytes()
    meta = dict(units_per_metre=units, missing=int(missing.sum()), suspect=int(skip.sum()))
    return gzip.compress(header + planes, compresslevel=6, mtime=0), meta


def unpack(tile, item):
    """Read the same grid for the map in projected coordinates."""
    raw = gzip.decompress(tile)
    tag, zoom, units, x, y, origin = HEADER.unpack_from(raw)
    require(tag == MAGIC and units in (1, 16) and (zoom, x, y) == (item["z"], item["x"], item["y"]),
            "incorrect relief tile")
    data = np.frombuffer(raw, np.uint8, offset=HEADER.size).reshape(2, SIDE, SIDE)
    code = data[0].astype(np.int32) + data[1] * np.int32(256)
    d = (code >> 1) ^ -(code & 1)
    grid = d.cumsum(axis=0).cumsum(axis=1).astype(np.int16)
    return np.where(grid > SUSPECT, origin + grid.astype(np.float32) / units, np.nan)


def checked_file(folder, item, row):
    data = (folder / item["file"]).read_bytes()
    require(len(data) == row["size"] and sha(data) == row["sha256"], "source bytes changed")
    require(row["status"] in (200, 404) and "error" not in row, "invalid response")
    return data


def render(item, data):
    if item["kind"] == "dem":
        samples, units = read_dem(data, item)
        encoded, meta = encode(samples, item, units)
        check = unpack(encoded, item)
        support = np.isfinite(samples) & ~suspect(samples, item["z"])
        require(np.array_equal(support, np.isfinite(check)), "support mask changed")
        require(np.all(np.abs(samples[support] - check[support]) <= (0.5/units if units > 1 else 0)),
                "packed elevations differ")
        return item["file"].removesuffix(".tif") + ".bin.gz", encoded, meta
    with Image.open(io.BytesIO(data)) as image:
        require(image.format == "JPEG" and image.size == (256, 256) and image.mode == "RGB",
                "expected a 256 pixel USGS photograph")
        image.load()
    return item["file"], data, {}


def build(folder, dest):
    stored = json.loads((folder / "inventory.json").read_bytes())
    plan = stored["inventory"]
    require(plan == inventory() and stored["agent"] == AGENT, "the saved inventory does not match this map")
    responses = [json.loads(b) for b in (folder / "captures.jsonl").read_bytes().splitlines()]
    records = {row["file"]: row for row in responses}
    require(len(responses) == len(records) == len(plan["files"]), "incomplete or repeated source")
    dest.mkdir()
    sources = {}
    for item in plan["files"]:
        row = records[item["file"]]
        data = checked_file(folder, item, row)
        source = dict(url=item["url"], retrieved=row["at"], sha256=row["sha256"], status=row["status"])
        sources[item["file"]] = source
        if row["status"] != 200:
            continue
        name, payload, info = render(item, data)
        with (dest / name).open("xb") as out:
            out.write(payload)
        source.update(file=name, tile_sha256=sha(payload), size=len(payload), **info)

    # The web build binds the served files to the route edition and source digests.
    manifest = dict(format="FRRDEM1", projection="EPSG:3857", width=SIDE, unit="m",
                    overview=shaded_map(dest, sources, unpack),
                    routes_sha256=plan["routes_sha256"], shapes_sha256=plan["shapes_sha256"],
                    stops=plan["stops"], regional=plan["regional"], sources=sources,
                    terrain=HEIGHTS, aerial=IMAGES, attribution=[
                        "Mapzen Terrain Tiles via AWS Open Data. USGS 3DEP, GMTED2010 and SRTM, NOAA ETOPO1.",
                        "Contains information licensed under the Open Government Licence – Canada.",
                        "INEGI, Continental relief, 2016.",
                        "Map services and data available from U.S. Geological Survey, National Geospatial Program.",
                        "https://github.com/tilezen/joerd/blob/master/docs/attribution.md",
                        "https://open.canada.ca/en/open-government-licence-canada",
                        "https://www.usgs.gov/faqs/what-are-terms-uselicensing-map-services-and-data-national-map"])
    with (dest / "sources.json").open("x", encoding="utf-8") as out:
        json.dump(manifest, out, sort_keys=True, separators=(",", ":"), allow_nan=False)
        out.write("\n")
    print(len(sources), "sources,", sum("file" in s for s in sources.values()), "available,",
          sum(s.get("size", 0) for s in sources.values()), "encoded bytes")
    return manifest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    build(args.capture, args.output)
