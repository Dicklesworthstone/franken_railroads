"""BDX-0082. Use FRR_SURVEY and FRR_SURVEY_REPEAT for the archived December run."""
from collections import Counter
from hashlib import file_digest, sha256
from importlib.util import find_spec
from io import BytesIO
import os
from pathlib import Path
import subprocess
import sys
import unittest

from lxml import html

import capture
import catalog
import collect
import expand
import read_marks
import survey
from test_cycle import XTASK
from test_railfan import RATINGS


def frame(at, *values):
    return dict(at_ms=at, sha256="f"*64, readings=[
        dict(text=value, box=[.2, .3, .4, .1]) for value in values])


class Survey(unittest.TestCase):
    def test_inventory_and_media_origin(self):
        self.assertEqual(len(set(expand.SOURCES["categories"])), 32)
        self.assertEqual(len(set(expand.SOURCES["films"].values())), 12)
        self.assertNotIn("columbus", expand.SOURCES["anchors"])
        self.assertEqual(set(expand.SOURCES["anchors"]) - expand.SOURCES["films"].keys(), set())
        for key in expand.SOURCES["films"]:
            self.assertRegex(key, r"^[a-z-]+$")
        base = "https://upload.wikimedia.org/wikipedia/commons/d/d3/One_movie.webm"
        def original(url):
            return expand.media_url(html.fromstring(f'<div><a href="{url}">Film</a></div>'), "One movie.webm")
        self.assertEqual(original(base+"?download"), base)
        self.assertEqual(collect.capture_host("clip.webm", base), "upload.wikimedia.org")
        for url in [base.replace(".org", ".org.example"), base.replace("https:", "http:"),
                    base.replace("//", "//user@")]:
            with self.assertRaisesRegex(ValueError, "archive host"):
                collect.capture_host("clip.webm", url)
        for path in ["../clip.webm", "/clip.webm", "dir/clip.webm", "a.b.webm"]:
            with self.assertRaisesRegex(ValueError, "output name"):
                collect.capture_host(path, base)
        for url in [base.replace(".org/", ".org.other/"), base.replace("https:", "http:"),
                    base.replace("One", "Two"), base.replace("One", "../One")]:
            with self.assertRaisesRegex(ValueError, "missing WebM"):
                original(url)
        with self.assertRaisesRegex(ValueError, "unregistered film"):
            read_marks.source(Path("."), "../scratch")
        with self.assertRaisesRegex(ValueError, "fresh survey"):
            survey.build(Path("."), "../scratch")
        print("Named films only, exact original basename and HTTPS host, no parent paths.")

    def test_missing_geography_and_dates(self):
        self.assertIsNone(survey.coordinate({}))
        self.assertIsNone(survey.coordinate({"GPSLatitude": {"value": "40"}}))
        self.assertIsNone(survey.plain({}))
        self.assertEqual(survey.plain({"value": "<span>June 2010</span>"}), "June 2010")
        for value in ["NaN", "inf", "-91"]:
            with self.assertRaises(ValueError):
                survey.coordinate({"GPSLatitude": {"value": value}, "GPSLongitude": {"value": "-100"}})
        print("Incomplete GPS and date remain absent, invalid latitude refused.")

    def test_reading_boundaries_and_repeats(self):
        rows = [frame(0, "PPRX 172023", "PPRX172023", "PPRX", "172023", "XPPRX 172023"),
                frame(1000, "PPRX-172023", "PPRX 1720239", "PPRX 17202B"),
                frame(3000, "CAPY 31730", "PPRK 172023"), frame(5000, "PPRX172023")]
        marks = survey.candidates(rows)
        self.assertEqual([(e["mark"], e["times"]) for e in marks],
                         [("PPRX 172023", [0, 1000, 5000]), ("CAPY 31730", [3000]), ("PPRK 172023", [3000])])
        scores = survey.audit(rows, [dict(at_ms=2000, marks=["PPRX 172023", "PPRX 17202"])])
        self.assertEqual([s["literal_hits"] for s in scores], [[0], []])
        self.assertNotIn("review", marks[0])
        print("No concatenating unrelated tokens, spelling repair or same-frame votes. ±2 s literal control.")

    def test_review_bound_to_first_frame(self):
        frames = [frame(0, "PPRX 172023"), frame(1000, "PPRX 172023")]
        event = survey.candidates(frames)
        entry = [0, "PPRX 172023", "match", "f"*64]
        for i, value in enumerate([1000, "PPRK 172023", "probably", "a"*64]):
            altered = entry.copy()
            altered[i] = value
            with self.assertRaisesRegex(ValueError, "no longer applies"):
                survey.apply_review(event, frames, [altered], "first12")
        survey.apply_review(event, frames, [entry], "first12")
        with self.assertRaisesRegex(ValueError, "no longer applies"):
            survey.apply_review(event, frames, [entry], "followup")
        print("Reject stale frame, changed text, unsupported label, wrong timestamp and double review.")

    def test_frame_sequence(self):
        part = b"\xff\xd8data\xff\xd9"
        self.assertEqual(list(read_marks.frames(BytesIO(part*2))), [part, part])
        with self.assertRaisesRegex(ValueError, "truncated"):
            list(read_marks.frames(BytesIO(part[:-1])))
        info = dict(duration_ms=2600, step_ms=2000, count=2)
        survey.check_times([frame(0), frame(2000)], info)
        for times in [[], [0], [0, 0], [0, 2001], [2000, 0], [0, 2000, 4000]]:
            with self.assertRaisesRegex(ValueError, "sample times"):
                survey.check_times([frame(i) for i in times], info)
        with self.assertRaisesRegex(ValueError, "sample times"):
            survey.check_times([frame(0), frame(2000)], dict(info, duration_ms=2000))
        print("Incomplete JPEG, gaps, duplicate, out of order and end-of-movie timestamps refused.")

    def test_limits(self):
        whole = RATINGS.copy()
        whole["Load Limit/Capacity"] = whole.pop("Load Limit")
        self.assertEqual(catalog.dimensions(whole), catalog.dimensions(RATINGS))
        for key in ["Load Limit", "Capacity/Load Limit"]:
            with self.assertRaisesRegex(ValueError, "conflicting"):
                catalog.dimensions({**whole, key: "227,600 lbs"})
        whole["Load Limit/Capacity"] += " per well"
        with self.assertRaisesRegex(ValueError, "whole-car"):
            catalog.dimensions(whole)
        print("Single-car load limit recognized. Conflicting and per-well ratings stay out.")


@unittest.skipUnless(os.getenv("FRR_SURVEY"), "requires USB field guide")
class ArchiveSurvey(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.guide = capture.external(os.environ["FRR_SURVEY"])
        cls.root = cls.guide.parent
        path = cls.guide/"survey.json"
        cls.data = capture.decode(path.read_bytes(), path)

    def test_capture_scope(self):
        commons = survey.logs(self.root/"commons")
        videos = survey.logs(self.root/"videos")
        self.assertEqual(self.data["missing"], [dict(key="iowa", reason="HTTP 429"),
                                              dict(key="university-park", reason="not attempted")])
        self.assertEqual([r["status"] for r in self.data["api_status"]], ["200"]*10 + ["429"])
        self.assertEqual(list(videos)[-1], "iowa.webm")
        self.assertFalse(videos["iowa.webm"]["accepted"])
        self.assertFalse(commons["photos-10-0.json"]["accepted"])
        for log in (commons, videos):
            self.assertEqual(len({r["url"] for r in log.values()}), len(log))
        for key, title in expand.SOURCES["films"].items():
            row = commons[key+".html"]
            source = catalog.read_page(self.root/"commons", row)
            credit = expand.attribution(source, title)
            self.assertEqual(credit["page"], row["url"])
            self.assertTrue(credit["credit"])
            self.assertTrue(credit["date"])
            # Commons also encodes the underscore as an HTML entity.
            doc = catalog.document(source)
            label, = doc.xpath('//*[@class="licensetpl_short"]')
            label.drop_tree()
            with self.assertRaisesRegex(ValueError, "license"):
                expand.attribution(html.tostring(doc, encoding="utf-8"), title)
        print("12 description pages, attribution required. Both 429 responses excluded, skipped film retained.")

    def test_photo_provenance_and_geometry(self):
        photos = self.data["photos"]
        self.assertEqual(len(photos), 262)
        self.assertEqual(len({p["sha1"] for p in photos}), 262)
        self.assertEqual(sum(len(p["memberships"]) for p in photos), 270)
        self.assertEqual(sum(not p["point"] for p in photos), 113)
        self.assertEqual(sum(bool(p["near"]) for p in photos), 148)
        self.assertEqual(sum(len(p["near"]) > 1 for p in photos), 95)
        self.assertEqual(len(self.data["stats"]["states"]), 29)
        self.assertEqual(len(self.data["tracks"]), 1268)
        for p in photos:
            self.assertTrue(p["references"])
            if not p["point"]:
                self.assertEqual(p["near"], [])
        for rec in photos+self.data["videos"]:
            self.assertEqual(rec["near"], sorted(rec["near"], key=lambda a:(a[1], a[0])))
            for arc, distance in rec["near"]:
                self.assertLessEqual(distance, rec["radius_m"])
                self.assertEqual(self.data["tracks"][str(arc)]["properties"]["FRAARCID"], arc)
        print("270 memberships, 262 originals, 113 without GPS, 1 outside radius, 95 ambiguous. 1,268 links.")

    def test_video_samples_and_review(self):
        videos = self.data["videos"]
        self.assertEqual(len({v["summary"]["source"] for v in videos}), 12)
        self.assertEqual(sum(len(v["samples"]) for v in videos), 1868)
        self.assertEqual(sum(bool(v["near"]) for v in videos), 11)
        self.assertEqual(sum(len(v["controls"]) for v in videos), 8)
        self.assertEqual(sum(bool(c["literal_hits"]) for v in videos for c in v["controls"]), 3)
        events = [m for v in videos for m in v["matches"]]
        self.assertEqual(len(events), 134)
        for v in videos:
            path = (self.guide/v["url"]).resolve()
            self.assertTrue(path.is_relative_to(self.root.parent))
            self.assertEqual(path.stat().st_size, v["bytes"])
            survey.check_times(v["samples"], v["summary"])
            for mark in v["matches"]:
                t = mark["times"][0]
                jpeg = self.root/v["key"]/f"{t}-text.jpg"
                self.assertEqual(sha256(jpeg.read_bytes()).hexdigest(), mark["frame_sha256"])
        first = [e for e in events if e["phase"]=="first12"]
        self.assertEqual(len(first), 24)
        self.assertEqual(Counter(e["review"] for e in first if len(e["times"])>1), {"match": 12})
        self.assertEqual(Counter(e["review"] for e in first if len(e["times"])==1),
                         {"match": 5, "mismatch": 6, "unclear": 1})
        self.assertEqual(Counter(e["review"] for e in events),
                         {"match": 72, "mismatch": 50, "unclear": 7, "stencil": 5})
        self.assertEqual(Counter(e["review"] for e in events if len(e["times"])>1),
                         {"match": 46, "mismatch": 2, "stencil": 1})
        print("134 first crops with source hashes, 72 matches. 46/49 repeated, 26/85 single, pilot 3/8.")

    @unittest.skipUnless(sys.platform == "darwin" and find_spec("objc"), "requires macOS Vision and PyObjC")
    def test_real_optical_reading(self):
        reader = read_marks.vision()
        with self.assertRaisesRegex(ValueError, "Vision request failed"):
            reader(b"bad data")
        sample = (self.root/"greenhorn/150000-text.jpg").read_bytes()
        readings = [r["text"] for r in reader(sample)]
        for literal in ("PPRX 172023", "197800 LB", "88200 LB"):
            self.assertIn(literal, readings)
        print("Vision rejected corrupt input and read the number and two pound stencils at 150 s.")

    def test_payloads_and_cycles(self):
        models = self.data["models"]
        self.assertEqual(len(models), 78)
        self.assertEqual(len({m["source"]["url"] for m in models}), 78)
        self.assertEqual(sum(bool(m["dimensions"]) for m in models), 64)
        for model in models:
            if model["family"] == "well car":
                self.assertEqual(bool(model["dimensions"]), model["id"].startswith("53-"))
            if not model["dimensions"]:
                self.assertNotIn("scenario", model)
                self.assertTrue(model["excluded"])
                continue
            limits = model["dimensions"]
            path = self.guide/model["scenario"]
            run = capture.decode(path.read_bytes(), path)
            self.assertIn(model["source"]["sha256"], run["reference"])
            self.assertEqual(len(run["links"]), 1162)
            self.assertEqual(run["cars"], 25)
            self.assertEqual(run["length_mm"], limits["length_mm"])
            self.assertEqual(run["payload_kg"], limits["limit_lb"]*45359237*9//10**9)
            self.assertLessEqual((run["tare_kg"]+run["payload_kg"])*10**8, limits["gross_lb"]*45359237)
            mm = sum(link["mm"] for link in run["links"])+25*run["length_mm"]
            speed = run["milli_mph"]*1609344
            leg = (mm*3600000000+speed-1)//speed
            self.assertEqual(run["expected_cycle_ms"], run["origin_ms"]+run["destination_ms"]+leg*2)
        print("64/78 replay inputs reconcile masses and round trips. Two articulated sets excluded.")

    @unittest.skipUnless(os.getenv("FRR_SURVEY_REPEAT"), "requires second USB export")
    def test_independent_export(self):
        other = capture.external(os.environ["FRR_SURVEY_REPEAT"])
        self.assertFalse(other.samefile(self.guide))
        def digests(path):
            result = {}
            for file in path.iterdir():
                if file.is_file() and not file.name.startswith("."):
                    with file.open("rb") as source:
                        result[file.name] = file_digest(source, "sha256").hexdigest()
            return result
        files = digests(self.guide)
        self.assertEqual(len(files), 67)
        self.assertEqual(files, digests(other))
        print("Two builds from the same captured media and OCR. All 67 files identical.")

    @unittest.skipUnless(XTASK.is_file(), "requires paired xtask binary")
    def test_native_survey(self):
        for model in self.data["models"]:
            if "scenario" not in model:
                continue
            with self.subTest(model=model["id"]):
                path = self.guide/model["scenario"]
                result = capture.decode(subprocess.check_output(
                    [XTASK, "replay-corridor", "--scenario", path], timeout=120), path)
                self.assertEqual(result["cycle_ms"], model["experiment"]["last_cycle_ms"])
                self.assertEqual(result["reality"], "no-claim")
