"""BDX-0083. Offline measurements and capture checks for the December archive."""
from hashlib import file_digest
from io import BytesIO
import os
from pathlib import Path
import unittest

import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

import capture
import national
import publish
import relief
import twin


class Methods(unittest.TestCase):
    def test_grid_and_missing(self):
        self.assertEqual(relief.world(0,0,7),(64,64))
        self.assertRaises(ValueError,relief.world,0,89,7)
        with BytesIO() as image:
            Image.new("RGB",(256,256),(127,252,128)).save(image,"PNG")
            self.assertEqual(national.terrarium(image.getvalue())[0,0],-3.5)
        surface = np.array([[2,4],[6,8]])
        def read(x,y):
            return twin.interpolate(surface,np.array([x]),np.array([y]))[0]
        self.assertAlmostEqual(read(.25,.5),4.5)
        self.assertRaises(ValueError,read,-.01,0)
        surface[1,1] = -999999
        self.assertRaisesRegex(ValueError,"void",read,.3,.3)
        print("Signed terrain, interpolation, out-of-bounds and DEM void tested.")

    def test_independent_segments(self):
        # Parallel lines and a point in the middle of a long link, far from either endpoint.
        paths = {12:[(-118.5,35),(-118.4,35)], 14:[(-118.5,35.0006),(-118.4,35.0006)]}
        edges = np.array([(*s,arc) for arc,path in paths.items() for s in national.segments(path)])
        tree = cKDTree(national.xyz((edges[:,:2]+edges[:,2:4])/2))
        points = np.array([[-118.45,35.0003],[-118.45,35],[-118.45,35.002]])
        result = national.nearby(edges,tree,points)
        self.assertEqual(result,[{12:33.4,14:33.4},{12:0},{}])
        print("50 m candidate search preserved parallel links, one exact and one outside.")

    def test_no_guessed_identity(self):
        self.assertEqual(national.marking("UP","000134"),"UP 000134")
        for key in [("","135"),("UP","000000"),("UNK","555555"),("UP","ABC"),("MOW","999999")]:
            self.assertIsNone(national.marking(*key))
        for x,y in [("0.0","0.0"),("-94.796982°","29.307720°"),("-10.44523","42.7"),("","")]:
            self.assertIsNone(national.coordinates(dict(longitude=x,latitude=y)))
        print("Report strings preserve zeroes. Null positions, stray punctuation and placeholders withheld.")

    def test_dimensions(self):
        self.assertAlmostEqual(twin.inches("10’-7 ¾’’"),127.75*.0254)
        self.assertAlmostEqual(twin.inches("62′-1/8”"),744.125*.0254)
        for raw in ["4 m","12′-15″","50","6′-7?″"]:
            self.assertRaises(ValueError,twin.inches,raw)
        print("Fractional inch measurements and impossible dimensions checked.")


@unittest.skipUnless(os.getenv("FRR_TWIN"), "requires mounted 3D archive")
class USArchive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.path = capture.external(os.environ["FRR_TWIN"])
        cls.root = cls.path.parent
        cls.meta = capture.decode((cls.path/"layers.json").read_bytes(),"layers")

    def shard(self,key):
        path = self.path/(key+".js")
        text = path.read_text()
        prefix = 'window.layers["'+key+'"]='
        self.assertTrue(text.startswith(prefix) and text.endswith(";\n"))
        return capture.decode(text[len(prefix):-2],path)

    def test_track_and_sites(self):
        rail,sites = self.meta["rail"],self.meta["sites"]
        self.assertEqual((rail["links"],rail["vertices"],rail["incomplete"]),(235703,3461673,0))
        self.assertEqual(rail["unknown"]+rail["multiple"]+rail["single"],rail["links"])
        self.assertEqual(len(rail["states"]),51)
        self.assertEqual(sum(rail["states"].values()),rail["links"])
        self.assertEqual(sites["unique_ids"],438993)
        self.assertEqual(sites["rows"],439004)
        self.assertEqual(sum(sites[k] for k in ["one","many","outside","no_location"]),sites["rows"])
        self.assertEqual((sites["many"],sites["open"],sites["multiple_main"]),(69737,242715,22665))
        ca = self.shard("sites-CA")
        record, = (row for row in ca if row[0]==968)
        self.assertEqual(record[2][0],"029466D")
        self.assertEqual(record[3],[[338450,2.2,"CA"],[522099,40.7,"CA"]])
        missing, = (row for row in ca if row[0]==136)
        self.assertEqual((missing[1],missing[3]),(None,[]))
        links = self.shard("lines-CA")
        self.assertEqual(len(links),17126)
        self.assertTrue({338450,522099,*twin.ARCS}<={r[0] for r in links})
        self.assertTrue(all(len(v)==3 and v[-1] is not None for r in links for p in r[8] for v in p))
        print("National link, elevation and Form 71 totals. Two real Bakersfield candidates plus missing location.")

    def test_identity_overlap(self):
        stock = self.meta["stock"]
        self.assertEqual((stock["reports"],stock["strings"],stock["no_mark"]),(225826,200287,13798))
        self.assertEqual(stock["overlaps"],["DTTX 726030","SHPX 201691"])
        for mark,place in zip(stock["overlaps"],["GEORGIA","MISSOURI"],strict=True):
            video, = stock["sightings"][mark]
            crop = self.root.parent/"survey"/video["key"]/(str(video["at"])+"-text.jpg")
            capture.verified(crop,video["sha256"])
            row, = (r for r in self.shard("stock-"+mark[0]) if r[0]==mark)
            self.assertEqual(row[2],place)
            self.assertIsNone(row[9])
        print("Two exact text overlaps, both report coordinates absent. No trajectory inferred.")

    def test_tehachapi(self):
        route = capture.decode((self.path/"corridor.json").read_bytes(),"corridor")
        a,b = (route["path"][i] for i in route["cross"])
        self.assertEqual(a[1:3],b[1:3])
        self.assertEqual(a[4],b[4])
        self.assertAlmostEqual(b[3]-a[3],77*.3048,places=4)
        self.assertAlmostEqual((b[3]-a[3])/(b[0]-a[0]),route["grade"],places=7)
        self.assertEqual(len(route["dm"]),421**2)
        self.assertEqual(route["arcs"],[332326,344162,332533])
        self.assertAlmostEqual(route["dm"][len(route["dm"])//2]/10,b[4],delta=.051)
        print("Same plan position and terrain, two rail levels 77 ft apart. Explicit constant grade.")

    def test_published_fuel_and_models(self):
        entries = twin.fuel_rows(self.root)
        self.assertEqual([r["gallons"][3] for r in entries],
                         [1154352589,374417322,106517349,365659299,143214581,936795602])
        self.assertIsNone(entries[0]["gallons"][1])
        self.assertEqual(entries[1]["gallons"][1],0)
        e,models = twin.fleet(relief.guide(self.root))
        self.assertEqual((e["kw"],e["max_lb"],e["usable_gal"],e["continuous_kn"]),(3255,432000,4800,739))
        self.assertEqual(len(models),64)
        self.assertEqual(sum(bool(m["size"]["height"] and m["size"]["width"]) for m in models),60)
        print("Six actual Schedule 750 totals. 60 complete extreme dimensions and four partial.")

    @unittest.skipUnless(os.getenv("FRR_TWIN_REPEAT"), "requires another offline export")
    def test_repeat(self):
        other = capture.external(os.environ["FRR_TWIN_REPEAT"])
        self.assertFalse(self.path.samefile(other))
        def files(folder):
            found = {p.name: p for p in folder.iterdir() if not p.name.startswith(".") and p.is_file()}
            index = found["index.html"]
            if publish.regular(index) == publish.launcher("../current/index.html"):
                original = publish.source_path(index, publish.LEGACY[folder.name])
                self.assertNotEqual(original, index)
                found["index.html"] = found.pop(original.name)
            return found
        names = files(other)
        own = files(self.path)
        self.assertEqual(names.keys(),own.keys())
        self.assertEqual(len(names),len(self.meta["rail"]["states"])+len(self.meta["sites"]["states"])+
                         len(self.meta["stock"]["letters"])+4)
        for name in sorted(names):
            with names[name].open("rb") as a, own[name].open("rb") as b:
                self.assertEqual(file_digest(a,"sha256").digest(),file_digest(b,"sha256").digest(),name)
        print(len(names),"byte-identical files from separate 3D builds.")
