"""BDX-0085. Synthetic rejection cases and checks against the real USB builds."""
import copy
from base64 import b64decode
from hashlib import file_digest
import json
import math
import os
from pathlib import Path
from tempfile import mkdtemp
import unittest

import numpy as np

import capture
import mojave
import twin


def feature(arc, a, b, path):
    return [arc, "UP", "M", "MOJAVE (UP)", 1, .5, a, b, [path], "b"*64]


class Checks(unittest.TestCase):
    @unittest.skipUnless(os.getenv("BUILD_SSD"), "requires build scratch")
    def test_separate_verification(self):
        folder = Path(mkdtemp(dir=Path(os.environ["BUILD_SSD"])/"scratch"))
        self.assertEqual(mojave.scratch(folder), folder.resolve())
        for name in ("current", "../current", "verification-0106-final-c"):
            self.assertRaisesRegex(ValueError, "verification|export name", mojave.render,
                                   folder, name, twin.THREE, verify_in=folder)
        link = folder/"link"
        link.symlink_to(folder)
        for outside in (folder/"missing", link, Path(os.environ["BUILD_SSD"])):
            self.assertRaises(ValueError, mojave.scratch, outside)
        (folder/"current").mkdir()
        with (folder/"current/index.html").open("xb") as out:
            out.write(b"active")
        self.assertRaisesRegex(ValueError, "outside the installation", mojave.render,
                               folder, "unmarked-copy", twin.THREE)
        self.assertRaisesRegex(ValueError, "outside the installation", mojave.render,
                               folder, "verification-0106-final-a", twin.THREE, verify_in=folder)
        self.assertEqual((folder/"current/index.html").read_bytes(), b"active")
        print("Separate verification exports exclude live names and unreviewed destinations.")

    @unittest.skipUnless(os.getenv("BUILD_SSD"), "requires build scratch")
    def test_mixed_freight_editions(self):
        source = twin.HERE.parent.parent/"fixtures/shortline"
        twin.check_work_inputs(source)
        folder = Path(mkdtemp(dir=Path(os.environ["BUILD_SSD"])/"scratch"))
        names = ["work-windows.json", "work-boundaries.json", "work-starts.json", "through-freight.json"]
        for name in names:
            case = folder/name.removesuffix(".json")
            case.mkdir()
            for related in names:
                if related != name:
                    (case/related).symlink_to(source/related)
            with (case/name).open("xb") as out:
                out.write((source/name).read_bytes()+b" ")
            with self.assertRaisesRegex(ValueError, name+": SHA-256 mismatch"):
                twin.check_work_inputs(case)
        other = folder/"through_scenarios.js"
        with other.open("xb") as out:
            out.write((twin.HERE/other.name).read_bytes()+b" ")
        with self.assertRaisesRegex(ValueError, "through_scenarios.js: SHA-256 mismatch"):
            twin.check_work_inputs(source, generator=other)
        print("Refused altered native grids and altered scenario generator before bundling.")

    def test_topology(self):
        rows = [feature(1, 1, 2, [[1, 1, 0], [2, 2, 3]]),
                feature(2, 3, 2, [[3, 4, 0], [2, 2, 100]])]
        points, segments = mojave.chain(rows[::-1], 1, 3)
        self.assertEqual(points, [(1, 1), (2, 2), (3, 4)])
        self.assertEqual([a["reverse"] for a in segments], [False, True])
        self.assertEqual(mojave.chain(rows, 3, 1)[0], points[::-1])
        for i, value, reason in [(6, 9, "missing"), (7, 4, "missing"), (2, "F", "unsupported"),
                                 (8, [[[3, 4], [2, 2.00000001]]], "gap"),
                                 (8, [[], []], "unsupported"), (0, 1, "unsupported")]:
            bad = copy.deepcopy(rows)
            bad[1][i] = value
            self.assertRaisesRegex(ValueError, reason, mojave.chain, bad, 1, 3)
        branch = feature(3, 2, 4, [[2, 2], [4, 4]])
        self.assertRaisesRegex(ValueError, "ambiguous", mojave.chain, rows+[branch], 1, 3)
        self.assertRaisesRegex(ValueError, "incomplete", mojave.chain, rows+[branch], 1, 2)
        print("Exact endpoint joins, real reversal and eight malformed chains checked.")

    def test_terrain(self):
        lon, lat = twin.CENTER
        path = [(lon-.02, lat), twin.CENTER, (lon, lat+.01), twin.CENTER, (lon+.02, lat)]
        def fitted(pixel):
            return mojave.chain([feature(1, 1, 2, [[x, y, pixel] for x, y in path])], 1, 2)
        def dem(xy):
            return 900+xy[:, 1]*.12
        r = mojave.profile(*fitted(1200), dem)
        self.assertEqual(r, mojave.profile(*fitted(-30), dem))
        assert_profile(self, r)
        self.assertRaisesRegex(ValueError, "ground", mojave.profile, *fitted(0),
                               lambda xy: np.full(len(xy), np.nan))
        self.assertRaisesRegex(ValueError, "landmark", mojave.profile, path[:3], [], dem)
        self.assertRaisesRegex(ValueError, "duplicate", mojave.profile, path+[path[-1]], [], dem)
        self.assertRaisesRegex(ValueError, "outside tile", twin.interpolate, np.ones((4, 4)),
                               np.array([3.]), np.array([0.]))
        self.assertRaisesRegex(ValueError, "impossible", mojave.alignment, np.array([0., 50.]),
                               np.zeros(2), 0, 50)
        print("Coarse pixels ignored. Void, extent, landmark, zero length and separation checked.")


def assert_profile(test, route):
    s, x, z, model, ground = np.asarray(route["path"]).T
    test.assertTrue(np.all(np.diff(s) > 0))
    test.assertLessEqual(max(np.diff(s)), 10)
    np.testing.assert_allclose(np.hypot(np.diff(x), np.diff(z)), np.diff(s), atol=1e-8)
    knots, h = np.asarray(route["knots"]).T
    test.assertLessEqual(max(abs(np.diff(h)/np.diff(knots))), .024+1e-12)
    np.testing.assert_allclose(model, np.interp(s, knots, h), atol=1e-8, rtol=0)
    a, b = np.searchsorted(s, route["cross"])
    test.assertEqual((x[a], z[a], ground[a]), (x[b], z[b], ground[b]))
    test.assertAlmostEqual(model[b]-model[a], 77*.3048)
    test.assertEqual(model[b], ground[b])
    test.assertEqual(max(abs(model-ground)), route["raw_offset_max_m"])


def assert_tiles(test, route, terrain):
    test.assertEqual((terrain["size"], terrain["step"]), (1000, 10))
    grids = {}
    for key, value in terrain["tiles"].items():
        raw = b64decode(value, validate=True)
        grids[tuple(map(int, key.split(",")))] = np.frombuffer(raw, dtype="<i2").reshape(101, 101)
    test.assertEqual(len(grids), 380)
    for (i, j), tile in grids.items():
        if (i+1, j) in grids:
            np.testing.assert_array_equal(tile[:, -1], grids[i+1, j][:, 0])
        if (i, j+1) in grids:
            np.testing.assert_array_equal(tile[-1, :], grids[i, j+1][0, :])
    required = set()
    for _, x, z, _, ground in route["path"]:
        i, j = math.floor(x/1000), math.floor(z/1000)
        required.update((i+a, j+b) for a in (-1, 0, 1) for b in (-1, 0, 1))
        y, u = math.floor(z/10)-j*100, math.floor(x/10)-i*100
        test.assertFalse(np.any(grids[i, j][y:y+2, u:u+2] == -32768))
        if x == 0 and z == 0:
            test.assertAlmostEqual(grids[i, j][y, u]/10, ground, delta=.05)
    test.assertEqual(required, set(grids))


def verified_export(key):
    if os.getenv("FRR_CHECK_ROOT"):
        root = mojave.scratch(os.environ["FRR_CHECK_ROOT"])
        page = mojave.scratch(os.environ[key])
        if page.parent != root or not mojave.publish.REPEAT.fullmatch(page.name):
            raise ValueError("expected a named verification page under FRR_CHECK_ROOT")
        return page
    return capture.external(os.environ[key])


@unittest.skipUnless(os.getenv("FRR_TWIN"), "requires the offline Mojave export")
class Corridor(unittest.TestCase):
    def test_archive(self):
        folder = verified_export("FRR_TWIN")
        html = (folder/"index.html").read_bytes()
        data = json.loads(html.split(b'id="relief">', 1)[1].split(b"</script>", 1)[0])
        route = data["route"]
        assert_profile(self, route)
        assert_tiles(self, route, data["terrain"])
        self.assertEqual(len(route["arcs"]), 44)
        self.assertEqual((route["vertices"], len(route["path"])), (2671, 14006))
        self.assertAlmostEqual(route["path"][-1][0], 112330.10511, places=4)
        self.assertIsNone(route["measured_grade"])
        self.assertIsNone(route["rail_elevation_m"])
        root = capture.external(os.environ["FRR_LEGACY_ROOT"]) if os.getenv("FRR_CHECK_ROOT") else folder.parent
        self.assertEqual(route["layer_sha256"], mojave.CALIFORNIA)
        raw = capture.verified(root/"us-runs/lines-CA.js", route["layer_sha256"])
        rows = {row[0]: row for row in json.loads(raw.split(b"=", 1)[1][:-2])}
        node, previous, vertices = 319653, None, []
        for arc in route["arcs"]:
            row = rows.pop(arc["id"])
            self.assertEqual(row[1:4], ["UP", "M", "MOJAVE (UP)"])
            self.assertEqual(row[4:8], [arc["tracks"], arc["miles"], *arc["source_nodes"]])
            self.assertEqual(row[9], arc["page_sha256"])
            a, b = row[6:8]
            line, = row[8]
            if arc["reverse"]:
                a, b, line = b, a, line[::-1]
            self.assertEqual(a, node)
            if previous is not None:
                self.assertEqual(line[0][:2], previous)
            vertices.extend(p[:2] for p in line[int(previous is not None):])
            node, previous = b, line[-1][:2]
        self.assertEqual(node, 322751)
        xy = (np.asarray(vertices)-route["center"])*route["scale"]
        exported = {(p[1], -p[2]) for p in route["path"]}
        self.assertTrue(all(tuple(p) in exported for p in xy))
        print("44/44 links, 2671 original vertices, 14006 terrain samples, 380 local tiles.")

    @unittest.skipUnless(os.getenv("FRR_TWIN_REPEAT"), "requires the second export")
    def test_repeat(self):
        a, b = [verified_export(key) for key in ("FRR_TWIN", "FRR_TWIN_REPEAT")]
        self.assertFalse((a/"index.html").samefile(b/"index.html"))
        self.assertFalse(a.samefile(b))
        expected = {"index.html"}
        for folder in (a, b):
            self.assertEqual({p.name for p in folder.iterdir() if not p.name.startswith(".")}, expected)
        for name in sorted(expected):
            with (a/name).open("rb") as first, (b/name).open("rb") as second:
                digest = file_digest(first, "sha256").hexdigest()
                self.assertEqual(digest, file_digest(second, "sha256").hexdigest(), name)
                print(name, digest)
