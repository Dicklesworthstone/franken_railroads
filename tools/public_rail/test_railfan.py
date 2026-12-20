"""Offline field guide tests. FRR_FIELD_GUIDE points to the published guide directory."""
import os
from pathlib import Path
import sqlite3
import subprocess
import unittest

import capture
import catalog
import collect
import cycle
import explore
import railfan
from test_cycle import week, TWELVE_HOURS, XTASK
from test_explore import nodes, link

ROOT = Path(__file__).parent
RATINGS = {"Light Weight": "58,300 lbs", "Load Limit": "227,700 lbs",
           "Gross Rail Load": "286,000 lbs", "Length, Over Couplers": "52′-6″"}


def tank(at):
    return dict(at_ms=at, visible={"tank": 1}, marks=["TEST 1"])


class Products(unittest.TestCase):
    def test_units_and_conflicting_rows(self):
        self.assertEqual(catalog.length_mm("52′-6″"), 16002)
        self.assertEqual(catalog.length_mm("58’-1 ½’’"), 17717)
        self.assertEqual(catalog.length_mm("90′ 4-1/2″"), 27546)
        self.assertEqual(catalog.length_mm("57’-9 1/2”"), 17615)  # 693.5 inches
        for raw in ("12", "50′-12″", "50 meters", "0′"):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                catalog.length_mm(raw)
        doc = catalog.document(b"<table><tr><td>Load</td><td>1</td></tr>"
                               b"<tr><td>Load</td><td>2</td></tr></table>")
        with self.assertRaisesRegex(ValueError, "conflicting"):
            catalog.fields(doc)

    def test_weight_basis_and_articulation(self):
        self.assertEqual(catalog.dimensions(RATINGS)["limit_lb"], 227700)
        for change in ({"Light Weight": "58,300 kg"}, {"Load Limit": "227,700 lbs per well"},
                       {"Gross Rail Load": "285,000 lbs"}, {"Length, Over Pulling Faces": "52′"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                catalog.dimensions(RATINGS | change)
        with self.assertRaisesRegex(ValueError, "length"):
            catalog.dimensions({k:v for k,v in RATINGS.items() if "Length" not in k})
        item = catalog.product(b"<h1>Set</h1>", {"file":"maxi-stack-i-car.html"}, "Greenbrier")
        self.assertIn("Articulated", item["excluded"])
        with self.assertRaisesRegex(ValueError, "single-body"):
            catalog.replay(item, {}, [], 1, 1, 90)

    def test_cycle_and_weight_cap(self):
        item = dict(id="test", dimensions=catalog.dimensions(RATINGS), source=dict(sha256="a"*64))
        route = dict(mm=TWELVE_HOURS, links=[dict(arc=1, mm=TWELVE_HOURS)], policy="owner")
        default = cycle.scenario(route, week(), 1, 0)
        for bad in (0, -1, 101, 90.3):
            with self.assertRaisesRegex(ValueError, "percent"):
                catalog.replay(item, route, [week()], 1, 1, bad)
        sim, result = catalog.replay(item, route, [week()], 1, 1, 90)
        self.assertEqual((sim["tare_kg"], sim["payload_kg"], sim["length_mm"]), (26444, 92954, 16002))
        self.assertEqual(result["train_kg"], 119398)
        self.assertLess(sim["expected_cycle_ms"], default["expected_cycle_ms"])
        self.assertEqual(cycle.scenario(route, week(), 1, 0), default)
        longer = item | dict(dimensions=catalog.dimensions(RATINGS | {"Length, Over Couplers":"70′"}))
        full, late = catalog.replay(longer, route, [week()], 1, 1, 100)
        self.assertEqual((result["shipped"], late["shipped"]), (7, 4))
        self.assertLessEqual(full["tare_kg"]+full["payload_kg"], 286000*catalog.KG_PER_LB)
        self.assertEqual(late["payload_kg"], 4*full["payload_kg"])

    def test_hash_and_capture_scope(self):
        path = ROOT / "observations.json"
        row = dict(file=path.name, url=path.resolve().as_uri(), accepted=True,
                   bytes=path.stat().st_size, sha256="0"*64)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            catalog.read_page(ROOT, row)
        with self.assertRaisesRegex(ValueError, "unavailable"):
            catalog.read_page(ROOT, row | {"accepted":False})
        page = b'<a href="/railcars/a/"></a><a href="//example.org/railcars/b/"></a><a href="/login"></a>'
        self.assertEqual(list(collect.detail_urls(page)), ["https://www.gbrx.com/railcars/a/"])


class Clips(unittest.TestCase):
    def test_repeated_footage_and_bad_times(self):
        films = capture.decode((ROOT / "observations.json").read_bytes(), "observations")
        railfan.distinct(films)
        for key in ("key", "youtube", "sha256"):
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "repeated"):
                railfan.distinct([films[0], films[1] | {key:films[0][key]}])
        for bad in (-1, 1, 2, 3, True, 1.5):
            with self.subTest(at=bad), self.assertRaises(ValueError):
                railfan.review([tank(1), tank(bad)], 2, [])
        with self.assertRaisesRegex(ValueError, "invalid visual"):
            railfan.review([tank(1) | dict(visible={"ET44AC":1})], 2, [])
        with self.assertRaisesRegex(ValueError, "invalid 4K"):
            railfan.frame(None, dict(at_ms=1, crop=[3800,0,100,100]), None, True)

    def test_nonadditive_frames_and_false_weight_match(self):
        a = tank(0) | dict(stencil=dict(light_lb=88200, limit_lb=197800))
        items = [dict(id="a", family="tank", dimensions=dict(light_lb=88400, limit_lb=197600)),
                 dict(id="b", family="boxcar", dimensions=a["stencil"])]
        self.assertEqual(railfan.review([a, tank(100)], 101, items), {"tank":1})
        self.assertEqual((a["sum_lb"], a["family_examples"], a["same_weight_pair"]), (286000, ["a"], []))
        with self.assertRaisesRegex(ValueError, "single marked"):
            railfan.review([a | dict(marks=[])], 101, items)

    def test_segment_parallel_and_no_match(self):
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        db.row_factory = sqlite3.Row
        links = [link(91, 1, 3), link(90, 1, 3)]
        links[0][1]["geometry"]["paths"] = [[[-74.99,44],[-74.98,44.0001],[-74.97,44]]]
        explore.network(db, nodes(1, 3), links)
        rows = railfan.alternatives(db, -74.98, 44, 20)
        self.assertEqual([r["id"] for r in rows], [90, 91])
        self.assertEqual(rows[0]["properties"]["anchor_distance_m"], 0)
        self.assertEqual(railfan.alternatives(db, -74.98, 44.01, 20), [])
        # No imaginary chord between disjoint parts of a multipart arc.
        self.assertGreater(railfan.nearest([[[1,0],[1,0]],[[-1,0],[-2,0]]], 0, 0), 100000)


@unittest.skipUnless(os.getenv("FRR_FIELD_GUIDE"), "set FRR_FIELD_GUIDE for USB integration")
class Archive(unittest.TestCase):
    def setUp(self):
        self.folder = capture.external(os.environ["FRR_FIELD_GUIDE"])
        self.data = capture.decode((self.folder/"guide.json").read_bytes(), self.folder)

    def test_external_changed_source_and_attribution(self):
        films = self.folder.parent / "films"
        rows = catalog.inventory(films)
        source = self.data["videos"][0]
        for bad in ({"author":"unverified"}, {"youtube":"unrelated"}, {"license":"CC0"}):
            with self.subTest(plant=bad), self.assertRaisesRegex(ValueError, "attribution"):
                railfan.clip(films, rows, source | bad, [], None)
        with self.assertRaisesRegex(ValueError, "media identity"):
            railfan.clip(films, rows, source | {"sha256":"0"*64}, [], None)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            catalog.read_page(films, source["page"] | {"sha256":"0"*64})
        with self.assertRaisesRegex(ValueError, "already exists"):
            railfan.build(self.folder.parent.parent, self.folder.name, 90)
        print("Refused changed credit, YouTube ID, license, video and source hashes, existing destination")

    def test_external_guide(self):
        products, refusals = catalog.load(self.folder.parent)
        self.assertEqual(refusals, self.data["refusals"])
        self.assertCountEqual([r["status"] for r in refusals], ["403", "skipped after host refusal"])
        self.assertEqual((len(products), sum(bool(p["dimensions"]) for p in products)), (27, 20))
        self.assertEqual(sum("minus gross" in p.get("excluded", "") for p in products), 3)
        self.assertEqual(len(self.data["schedule"]), 168)
        for item, output in zip(products, self.data["products"], strict=True):
            self.assertEqual(item, {k: output[k] for k in item})
            if not item["dimensions"]:
                self.assertNotIn("scenario", output)
                continue
            scenario = capture.decode((self.folder/output["scenario"]).read_bytes(), item["id"])
            self.assertIn(item["source"]["sha256"], scenario["reference"])
            self.assertEqual(len(scenario["links"]), 1162)
            self.assertEqual(scenario["length_mm"], item["dimensions"]["length_mm"])
            self.assertLessEqual(scenario["tare_kg"]+scenario["payload_kg"],
                                 item["dimensions"]["gross_lb"]*catalog.KG_PER_LB)
            total_mm = sum(link["mm"] for link in scenario["links"]) + scenario["cars"]*scenario["length_mm"]
            # Re-express the last cycle in inches per hour to check the exported time
            # independently of cycle.cycle, including per-leg rounding.
            numerator = total_mm * 10 * 1000 * 3_600_000
            denominator = 254 * 63360 * scenario["milli_mph"]
            leg = (numerator + denominator-1) // denominator
            expected = 2*leg + scenario["destination_ms"] + scenario["origin_ms"]
            self.assertEqual(scenario["expected_cycle_ms"], expected)
            self.assertEqual(scenario["expected_cycle_ms"], output["experiment"]["last_cycle_ms"])
        readings = {}
        for v in self.data["videos"]:
            self.assertTrue(v["alternatives"])
            for c in v["cues"]:
                for name in ("still", "detail"):
                    if name in c:
                        self.assertEqual((self.folder/c[name]).read_bytes()[:2], b"\xff\xd8")
                if "stencil" in c:
                    self.assertEqual(c["same_weight_pair"], [])
                    readings[c["marks"][0]] = c["stencil"]["light_lb"]
        self.assertEqual(readings, {"PPRX 172023":88200, "PPRX 172655":88400})
        print("27 products, 20 scenarios, two different stencils in one video, all frame files")

    def test_external_generic_payload_excess(self):
        rated = [p["dimensions"]["limit_lb"] for p in self.data["products"] if p["dimensions"]]
        photographed = [c["stencil"]["limit_lb"] for v in self.data["videos"]
                        for c in v["cues"] if "stencil" in c]
        self.assertEqual((len(rated), len(photographed)), (20, 2))
        for mass, expected in [(cycle.CAR["payload_kg"], (5, 2)), (80000, (0, 0))]:
            over = tuple(sum(mass > lb*catalog.KG_PER_LB for lb in rows)
                         for rows in (rated, photographed))
            self.assertEqual(over, expected, mass)
            print(f"{mass} kg exceeds {over[0]}/20 model limits and {over[1]}/2 visible LD LMT stencils")

    def test_external_scan_and_track_alternatives(self):
        videos = self.data["videos"]
        self.assertEqual([len(v["scan"]) for v in videos], [114,109])
        for v in videos:
            self.assertEqual([s["at_ms"] for s in v["scan"]], list(range(0, v["duration_ms"], 5000)))
            samples = set()
            for s in v["scan"]:
                data = (self.folder / s["file"]).read_bytes()
                self.assertTrue(data.startswith(b"\xff\xd8") and data.endswith(b"\xff\xd9"), s)
                samples.add(s["file"])
            self.assertEqual(len(samples), len(v["scan"]))
            for f in v["alternatives"]:
                d = railfan.nearest(f["geometry"]["coordinates"], v["lon"], v["lat"])
                self.assertEqual(f["properties"]["anchor_distance_m"], round(d, 1))
                self.assertLessEqual(d, v["radius_m"])
        links = [f["properties"] for f in videos[0]["alternatives"]]
        self.assertEqual(len(links), 6)
        self.assertEqual({r["RROWNER1"] for r in links}, {"UP"})
        self.assertEqual(sum(any(r[f"TRKRGHTS{i}"] == "BNSF" for i in range(1,10))
                             for r in links), 4)
        print("223 five-second samples. Tehachapi has six UP primary listings, four with BNSF rights.")

    @unittest.skipUnless(os.getenv("FRR_FIELD_REPEAT"), "requires a second offline export")
    def test_repeat(self):
        other = capture.external(os.environ["FRR_FIELD_REPEAT"])
        self.assertFalse(other.samefile(self.folder))
        def members(folder):
            return {p.name for p in folder.iterdir() if p.is_file() and not p.name.startswith(".")}
        files = members(self.folder)
        self.assertEqual(files, members(other))
        for name in sorted(files):
            self.assertTrue((other / name).read_bytes() == (self.folder / name).read_bytes(), name)
        print(f"{len(files)} files byte-identical across separate exports")

    @unittest.skipUnless(XTASK.is_file(), "requires paired xtask binary")
    def test_native_catalog_replay(self):
        for item in self.data["products"]:
            if "scenario" not in item:
                continue
            path = self.folder / item["scenario"]
            with self.subTest(model=item["id"]):
                result = capture.decode(subprocess.check_output(
                    [XTASK, "replay-corridor", "--scenario", path], timeout=120), path)
                self.assertEqual(result["cycle_ms"], item["experiment"]["last_cycle_ms"])
                self.assertEqual(result["reality"], "no-claim")
