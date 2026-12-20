"""Offline tests. Set FRR_RAIL_SNAPSHOT to include the external source comparison."""
from hashlib import sha256
import os
from pathlib import Path
import sqlite3
import unittest

import capture
import equipment
import explore


def nodes(*keys):
    for key in keys:
        yield "node-page", {"attributes": {"FRANODEID": key, "COUNTRY": "CA" if key == 4 else "US",
                                           "STATE": "ON" if key == 4 else "NY"},
                            "geometry": {"x": -75 + key/100, "y": 44}}


def link(key, a, b, country="US", net="M"):
    return "line-page", {"attributes": {"FRAARCID": key, "FRFRANODE": a, "TOFRANODE": b,
                                        "COUNTRY": country, "STATEAB": "NY", "MILES": 1,
                                        "NET": net, "RROWNER1": "A", "TRKRGHTS9": "B"},
                         "geometry": {"paths": [[[-75+a/100, 44], [-75+b/100, 44]]]}}


class Archive(unittest.TestCase):
    def test_changed_blob_and_size(self):
        file = Path(__file__)
        data = file.read_bytes()
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            capture.verified(file, sha256(data[::-1]).hexdigest(), len(data))
        with self.assertRaisesRegex(ValueError, "bytes"):
            capture.verified(file, sha256(data).hexdigest(), len(data)+1)
        with self.assertRaisesRegex(ValueError, "page 7: invalid JSON"):
            capture.decode(b'{"attributes":', "page 7")

    def test_object_membership(self):
        def ingest(ids, seen):
            pages = [(str(i), {"spatialReference": {"wkid": 4326},
                               "features": [{"attributes": {"OBJECTID": i}}]}) for i in seen]
            return list(capture.members(ids, pages))

        self.assertEqual(len(ingest([1, 2], [2, 1])), 2)
        for ids, seen in [([1, 1], [1, 2]), ([1, 2], [1]), ([1, 2], [1, 1]), ([1, 2], [1, 3])]:
            with self.subTest(ids=ids, seen=seen), self.assertRaises(ValueError):
                ingest(ids, seen)

    def test_no_local_fallback(self):
        with self.assertRaises(ValueError):
            capture.external(Path(__file__).parent)


class Network(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.db.row_factory = sqlite3.Row
        self.addCleanup(self.db.close)

    def test_endpoints_and_duplicates(self):
        for ids, links, fault in [
            ([1], [link(3, 1, 4)], "unresolved"),
            ([1, 1], [], "duplicate FRANODEID"),
            ([1, 4], [link(2, 1, 4), link(2, 4, 1)], "duplicate FRAARCID"),
        ]:
            with self.subTest(fault=fault), self.assertRaisesRegex(ValueError, fault):
                db = sqlite3.connect(":memory:")
                self.addCleanup(db.close)
                explore.network(db, nodes(*ids), links)

    def test_border_spatial_and_parties(self):
        explore.network(self.db, nodes(1, 2, 4), [link(9, 1, 4), link(10, 2, 4, "CA")])
        self.assertEqual(explore.node(self.db, 4)["properties"]["COUNTRY"], "CA")
        self.assertEqual(explore.nearby(self.db, -74.98, 44)["nodes"][0]["node"]["id"], 1)
        matches = explore.box(self.db, -74.995, 43.9, -74.95, 44.1)["features"]
        self.assertEqual([f["id"] for f in matches], [9])
        self.assertEqual(matches[0]["properties"]["page_sha256"], "line-page")
        self.assertEqual(matches[0]["geometry"]["coordinates"], link(9, 1, 4)[1]["geometry"]["paths"])
        self.assertEqual([tuple(r) for r in self.db.execute("SELECT * FROM parties ORDER BY code")],
                         [("A", "RROWNER", 9, 1), ("B", "TRKRGHTS", 9, 9)])
        with self.assertRaisesRegex(ValueError, "unknown US"):
            explore.line(self.db, 10)

    def test_tied_paths_and_disconnection(self):
        explore.network(self.db, nodes(1, 2, 3, 4, 5, 6), [
            link(8, 1, 3), link(7, 3, 4), link(9, 2, 1), link(6, 2, 1),
            link(10, 2, 4), link(12, 5, 6), link(11, 4, 1, net="F"),
        ])
        self.assertEqual(explore.route(self.db, 1, 4)["fraarcids"], [11])
        result = explore.route(self.db, 1, 4, ["M"])
        self.assertEqual((result["fraarcids"], result["franodeids"]), ([6, 10], [1, 2, 4]))
        self.assertEqual(explore.route(self.db, 4, 1, ["M"])["fraarcids"], [10, 6])
        with self.assertRaisesRegex(ValueError, "disconnected"):
            explore.route(self.db, 1, 6)
        with self.assertRaisesRegex(ValueError, "no selected"):
            explore.route(self.db, 99, 99)


class Equipment(unittest.TestCase):
    def test_two_service_columns_and_blanks(self):
        self.assertEqual(equipment.counts(["12", "3", "11", "4"]), (12, 3, 11, 4, 15))
        self.assertIsNone(equipment.counts([None]*3)[-1])
        self.assertEqual(equipment.counts(["0"]*3)[-1], 0)
        for values in (["12", "3", "11", None], ["1", "0", "1.5"], ["-1", "1", "0"]):
            with self.subTest(values=values), self.assertRaises(ValueError):
                equipment.counts(values)

    def test_line_class_unit_and_total_errors(self):
        layout = ("test", 1, "LMN")
        cells = {"L1": "(h)", "M1": "(i)", "N1": "(j)"}
        for n in range(1, 11):
            cells[f"B{n+1}"] = str(n)
            if n in (1, 5, 8, 10):
                cells[f"L{n+1}"] = cells[f"N{n+1}"] = "8"
        self.assertEqual(len(list(equipment.schedule(cells, layout, True))), 10)
        for mutation in ({"N1": "(k)"}, {"B4": "2"}, {"L11": "9", "N11": "9"}):
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                list(equipment.schedule(cells | mutation, layout, True))


@unittest.skipUnless(os.getenv("FRR_RAIL_SNAPSHOT"), "external captures not selected")
class PublicSnapshot(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.path = capture.external(os.environ["FRR_RAIL_SNAPSHOT"])
        cls.db = explore.opened(cls.path)
        cls.addClassCleanup(cls.db.close)

    def test_published_geometry_and_counts(self):
        info = explore.summary(self.db)
        self.assertEqual([s["objects"] for s in info["sources"]], [302774, 250204])
        self.assertEqual((info["us_links"], info["unresolved"]), (235703, 0))
        self.assertEqual(info["linked_nodes_by_country"], {"US": 197517, "CA": 7, "MX": 1})
        for feature, attribute in [(explore.line(self.db, 522795), "FRAARCID"),
                                   (explore.node(self.db, 414657), "FRANODEID")]:
            attrs = feature["properties"]
            key = attrs.pop("page_sha256")
            page = capture.decode(capture.verified(self.path.parent / "narn" / key, key), key)
            raw, = [r for r in page["features"] if r["attributes"][attribute] == feature["id"]]
            self.assertEqual(attrs, raw["attributes"])
            geo = raw["geometry"]
            expected = geo["paths"] if "paths" in geo else [geo["x"], geo["y"]]
            self.assertEqual(feature["geometry"]["coordinates"], expected)

    def test_chicago_la_continuity(self):
        result = explore.route(self.db, 414657, 321401, ["M"])
        self.assertEqual(result, explore.route(self.db, 414657, 321401, ["M"]))
        self.assertEqual((result["links"], result["miles"]), (1049, 2115.254948))
        nodes = result["franodeids"]
        self.assertEqual((nodes[0], nodes[-1]), (414657, 321401))
        for key, a, b in zip(result["fraarcids"], nodes[:-1], nodes[1:], strict=True):
            props = explore.line(self.db, key)["properties"]
            self.assertEqual((props["NET"], {props["FRFRANODE"], props["TOFRANODE"]}),
                             ("M", {a, b}), key)

    def test_filing_totals(self):
        # Independent transcription of line 10(j) and 53(k,l) from pp. 66, 69.
        expected = {"BNSF": (6688, 70716), "CSX": (3420, 43985), "GTC": (1112, 14676+1160),
                    "NS": (3210, 36444), "SOO/KCSR": (954, 23614), "UP": (6964, 53790)}
        self.assertEqual(self.db.execute("SELECT count(*) FROM equipment").fetchone()[0], 168)
        for respondent, pair in expected.items():
            rows = self.db.execute("""SELECT in_service FROM equipment WHERE respondent=?
                                   AND line IN (10,53) ORDER BY line""", (respondent,))
            self.assertEqual(tuple(r[0] for r in rows), pair, respondent)
