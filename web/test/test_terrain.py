"""Local data tests. Run with 'python3 -IB web/test/test_terrain.py'."""

import gzip
import io
import json
import math
from pathlib import Path
import sys
import unittest

import numpy as np
from PIL import Image, TiffImagePlugin

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from terrain_inventory import DATA, albers, geographic, grid, regional_tiles, request, tile_shapes
from terrain_map import sample_mosaic, illumination
from terrain_pack import NODATA, SUSPECT, encode, read_dem, render, suspect, unpack


def pixels(item, samples):
    """Make an actual GeoTIFF, with coordinates independent of the converter."""
    info = TiffImagePlugin.ImageFileDirectory_v2()
    span = 40075016.68557849 / (2**item["z"])
    centre = span * (item["x"] + 1 / 1024) - 20037508.342789244
    north = 20037508.342789244 - span * (item["y"] + 1 / 1024)
    info.tagtype[33922] = info.tagtype[33550] = 12
    info[33922] = (0., 0., 0., centre, north, 0.)
    info[33550] = (span / 512, span / 512, 0.)
    info[34735] = (1, 1, 0, 2, 1025, 0, 1, 2, 3072, 0, 1, 3857)
    info[42113] = "-32768"
    out = io.BytesIO()
    Image.fromarray(samples.astype(np.float32)).save(out, format="TIFF", tiffinfo=info)
    return out.getvalue()


class Terrain(unittest.TestCase):
    def test_terrain_projection(self):
        for x, y in ((42, 97), (61, 96), (72, 96)):
            lon = x * 360 / 256 - 180
            lat = math.degrees(math.atan(math.sinh(math.pi * (1 - y/128))))
            here = np.array(albers(lon, lat))
            actual = grid(*geographic(*here), 8)
            np.testing.assert_allclose(actual, (x, y), atol=1e-10, rtol=0)
            # Four cells meet on the pixel seam. Both ends of the line can
            # be outside the circle while an interior point intersects it.
            ends = np.array([[here + [-42_000, -10], here + [42_000, 10]]])
            tiles = regional_tiles(ends)
            self.assertEqual(tiles, {(x-1, y-1), (x, y-1), (x-1, y), (x, y)})
            self.assertLess(grid(*geographic(*(here + [0, 500])), 8)[1], y)
        print("terrain_projection: 3 independent seams, 12 cells and north direction")

    def test_geo_reference(self):
        item = request("dem", 13, 1358, 3121)
        samples = np.indices((512, 512))[0].astype(float) / 19 - 10
        samples[5, 7] = NODATA
        raw = pixels(item, samples)
        before, units = read_dem(raw, item)
        self.assertEqual(units, 16)
        self.assertTrue(np.isnan(before[5, 7]))
        with self.assertRaisesRegex(ValueError, "location"):
            render({**item, "y": item["y"] - 1}, raw)
        name, data, quality = render(item, raw)
        after = unpack(data, item)
        self.assertTrue(name.endswith(".bin.gz"))
        self.assertEqual(quality["missing"], 1)
        self.assertEqual(quality["suspect"], 0)
        self.assertEqual(after[190, 0], 0)
        self.assertEqual(after[0, 0], -10)
        np.testing.assert_allclose(before, after, rtol=0, atol=1/32, equal_nan=True)
        with self.assertRaisesRegex(ValueError, "incorrect"):
            unpack(data, {**item, "x": 1803})
        print("georeference: rejected changed Y before packing and changed X after; error ≤ 1/32 m")

    def test_terrain_support(self):
        item = request("dem", 8, 61, 96)
        samples = np.full((512, 512), 1900.0)
        samples[20:40, :] = -15
        samples[:, 181:231] = 0
        samples[304:411, 270:420] = np.nan
        samples[80, 50] = -4079
        samples[81, 50] = 4231
        data, quality = encode(samples, item, 1)
        self.assertEqual(quality, dict(units_per_metre=1, missing=107*150, suspect=2))
        # Independent per-pixel predictor reversal, including negative jumps
        # across a 16-bit wrap at the missing-value boundary.
        raw = gzip.decompress(data)
        count = 512 * 512
        above = [0] * 512
        actual = []
        for i in range(count):
            word = raw[16+i] + 256*raw[16+count+i]
            delta = -(word//2)-1 if word & 1 else word//2
            j = i % 512
            previous = above[j]
            carried = (above[j-1] - corner) if j else 0
            v = (delta + previous + carried + 32768) % 65536 - 32768
            actual.append(v)
            corner = previous
            above[j] = v
        samples[np.isnan(samples)] = NODATA
        samples[80:82, 50] = SUSPECT
        np.testing.assert_array_equal(actual, samples.ravel())
        self.assertFalse(suspect(np.full((3, 3), np.nan), 8).any())
        with self.assertRaises((gzip.BadGzipFile, EOFError)):
            unpack(data[:-5], item)
        print("terrain_support: 262144 cells, including true zero, negative, withheld and absent")

    def test_map_shade(self):
        slope = np.array([[-15., 0., 20.], [0., 0., 30.], [5., 20., 45.]])
        self.assertAlmostEqual(float(sample_mosaic(slope, .5, .5)), -3.75)
        self.assertTrue(float(illumination(slope)[1, 1]) > float(illumination(slope[::-1, ::-1])[1, 1]))
        slope[1, 1] = np.nan
        self.assertTrue(np.isnan(sample_mosaic(slope, .5, .5)))
        self.assertTrue(np.isnan(sample_mosaic(slope, .5, -.2)))

    def test_terrain_support_along_actual_routes(self):
        """Check all four pixel addresses, including across tile boundaries.

        Count masked pixels separately. A complete file roster by itself
        cannot establish that the route samples have usable elevations.
        """
        root = DATA / "relief"
        sources = json.loads((root / "sources.json").read_bytes())["sources"]
        present = np.zeros((256, 256), dtype=bool)
        stride = 256 * 512
        holes = []
        for name, source in sources.items():
            if not name.startswith("dem-8-") or source["status"] != 200:
                continue
            x, y = map(int, name.removesuffix(".tif").split("-")[-2:])
            samples = unpack((root / source["file"]).read_bytes(), request("dem", 8, x, y))
            present[y, x] = True
            row, col = np.where(~np.isfinite(samples))
            holes.extend(((512 * y + row) * stride + 512 * x + col).tolist())
        routes = [r for r in json.loads((DATA / "routes.json").read_bytes())["routes"] if r["miles"] >= 50]
        expected = {abs(v) - 1 for r in routes for v in r["legs"]}
        checked, gaps = set(), set()
        count = unsupported = 0
        for file in sorted((DATA / "tiles").glob("*.bin.gz")):
            points, ids = [], []
            for link, shape in tile_shapes(file.read_bytes()):
                if link not in expected:
                    continue
                self.assertNotIn(link, checked)
                checked.add(link)
                points.append(shape)
                ids.extend([link] * len(shape))
            if not points:
                continue
            # Include each shape vertex once. Insert interior samples so
            # consecutive locations are separated by at most 100 map metres.
            xy = np.concatenate(points)
            links = np.asarray(ids)
            d = np.diff(xy, axis=0, append=xy[-1:])
            d[:-1][links[:-1] != links[1:]] = 0
            pieces = np.maximum(1, np.ceil(np.hypot(*d.T) / 100).astype(int))
            ix = np.repeat(np.arange(len(xy)), pieces)
            fraction = (np.arange(len(ix)) - (np.cumsum(pieces) - pieces)[ix]) / pieces[ix]
            lon, lat = geographic(*(xy[ix] + d[ix] * fraction[:, None]).T)
            i, j = (np.floor(t * 512 - .5).astype(np.int64) for t in grid(lon, lat, 8))
            masked = np.zeros(len(ix), dtype=bool)
            for u, v in ((i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)):
                self.assertTrue(present[v >> 9, u >> 9].all(), f"missing tile for {file.name}")
                masked |= np.isin(v * stride + u, holes)
            count += len(ix)
            unsupported += int(masked.sum())
            gaps.update(links[ix[masked]].tolist())
        self.assertEqual(checked, expected)
        affected = sum(any(abs(v) - 1 in gaps for v in r["legs"]) for r in routes)
        print(f"terrain_support: {len(routes)} routes, {len(checked)} links, {unsupported}/{count} "
              f"samples touch a masked cell on links {sorted(gaps)} and {affected} routes")
        self.assertEqual((len(routes), len(checked), int(present.sum())), (616, 24636, 398))
        # The archived edition has two known gaps. Replacing withheld
        # elevations with zero would incorrectly grant those links support.
        self.assertEqual((count, unsupported, gaps, affected), (1186259, 12, {98217, 217257}, 18))

    def test_public_addresses(self):
        self.assertEqual(request("aerial", 15, 5435, 12487)["url"].split("/")[-3:], ["15", "12487", "5435"])
        self.assertEqual(request("dem", 8, 42, 97)["url"].split("/")[-3:], ["8", "42", "97.tif"])
        for kind, zoom in (("aerial", 16), ("dem", 14), ("unknown", 15)):
            with self.assertRaises(ValueError):
                request(kind, zoom, 42, 97)


if __name__ == "__main__":
    unittest.main(verbosity=2)
