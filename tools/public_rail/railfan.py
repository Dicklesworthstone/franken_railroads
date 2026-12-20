"""Build an offline railfan field guide on the USB atlas (BDX-0081).

From tools/public_rail, with Python 3.11+, lxml, curl, ffprobe and ffmpeg:

  root=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
  # Initial capture only, each group once in a fresh railfan directory.
  for group in railcars locomotives films; do python3 collect.py "$root/railfan" "$group"; done
  python3 railfan.py "$root" --name guide

Open railfan/guide/index.html locally. Pass an exported car JSON to the
existing xtask replay-corridor --scenario command. No user accounts or APIs.
"""
import argparse
from contextlib import closing
from decimal import Decimal
from hashlib import file_digest
from hmac import compare_digest
import math
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
from urllib.parse import unquote

import capture
import catalog
import collect
import cycle
import explore
import service

# Schedule 710 lines grouped for browsing only. A listed type is no evidence
# that a respondent owns the photographed unit or uses it on this line.
R1 = {"tank": [50, 51], "well car": [46], "flatcar": [46, 48, 49],
      "boxcar": [36, 37, 38], "gondola": [39, 40], "locomotive": [1, 3, 4],
      "covered hopper": [41], "open hopper": [42, 43]}
SCOPE = ("Visual readings from individual frames. Times are playback offsets. Dates come from "
         "file descriptions. Counts are simultaneous minima, never summed across cuts. "
         "Locations are search areas around named landmarks. No camera fixes, full routes, "
         "vehicle ownership, cargo or operating authority inferred.")


def nearest(paths, lon, lat):
    """Local east/north projection in meters for small search windows."""
    scale = 6371000 * math.pi / 180
    east = scale * math.cos(math.radians(lat))
    best = math.inf
    for path in paths:
        points = [((x-lon)*east, (y-lat)*scale) for x, y, *_ in path]
        for (x, y), (u, v) in zip(points, points[1:]):
            dx, dy = u-x, v-y
            norm = dx*dx + dy*dy
            fraction = min(1, max(0, -(x*dx+y*dy)/norm)) if norm else 0
            best = min(best, math.hypot(x+fraction*dx, y+fraction*dy))
    return best


def alternatives(db, lon, lat, radius):
    explore.point(lon, lat)
    if not 0 < radius <= 20000 or abs(lat) > 80:
        raise ValueError("expected a bounded local search")
    dy = radius/110000
    dx = dy/math.cos(math.radians(lat))
    rows = []
    for f in explore.box(db, lon-dx, lat-dy, lon+dx, lat+dy)["features"]:
        distance = nearest(f["geometry"]["coordinates"], lon, lat)
        if distance <= radius:
            f["properties"]["anchor_distance_m"] = round(distance, 1)
            rows.append(f)
    return sorted(rows, key=lambda f: (f["properties"]["anchor_distance_m"], f["id"]))


def review(cues, duration, items):
    previous = -1
    if not cues:
        raise ValueError("no reviewed frames")
    for cue in cues:
        at = cue["at_ms"]
        if type(at) is not int or not previous < at < duration:
            raise ValueError(f"duplicate, unordered or out of range frame {at}")
        previous = at
        visible = cue["visible"]
        if any(f not in R1 or type(n) is not int or n <= 0 for f, n in visible.items()):
            raise ValueError(f"invalid visual family or count at {at}")
        if len(set(cue["marks"])) != len(cue["marks"]) or len(cue["marks"]) > sum(visible.values()):
            raise ValueError(f"inconsistent marks at {at}")
        cue["family_examples"] = [i["id"] for i in items if i["family"] in visible]
        if "stencil" in cue:
            stencil = cue["stencil"]
            if (list(visible) != ["tank"] or len(cue["marks"]) != 1
                    or set(stencil) != {"light_lb", "limit_lb"}
                    or any(type(n) is not int or n <= 0 for n in stencil.values())):
                raise ValueError("expected a single marked tank and two whole pound readings")
            cue["sum_lb"] = sum(stencil.values())
            cue["same_weight_pair"] = [
                i["id"] for i in items if i["family"] == "tank" and i["dimensions"]
                and all(i["dimensions"][k] == v for k, v in stencil.items())]
    # Frame lower bounds are never additive. A montage may revisit the same car.
    return {f: max(c["visible"].get(f, 0) for c in cues)
            for f in R1 if any(f in c["visible"] for c in cues)}


def frame(movie, cue, target, detail=False):
    at = cue["at_ms"]
    vf = "scale=1280:-2"
    if detail:
        x, y, w, h = cue["crop"]
        if (any(type(n) is not int or n % 2 for n in (x, y, w, h))
                or min(x, y) < 0 or min(w, h) <= 0 or x+w > 3840 or y+h > 2160):
            raise ValueError(f"invalid 4K crop at {at}")
        vf = f"crop={w}:{h}:{x}:{y}"
    name = f"{movie.stem}-{at}" + ("-detail" if detail else "") + ".jpg"
    subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-nostdin", "-n", "-threads", "4",
                    "-ss", f"{at}ms", "-protocol_whitelist", "file", "-i", str(movie),
                    "-vf", vf, "-frames:v", "1", "-q:v", "1", str(target / name)],
                   check=True, timeout=90)
    if (target / name).stat().st_size == 0:
        raise ValueError(f"empty frame at {at}")
    return name


def filmstrip(movie, duration, target):
    """First decoded frame at or after each five-second mark, including time zero."""
    times = range(0, duration, 5000)
    name = movie.stem + "-scan-"
    subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-nostdin", "-n", "-threads", "5",
                    "-protocol_whitelist", "file", "-i", str(movie), "-an", "-filter_threads", "2",
                    "-vf", r"select=gte(t\,selected_n*5),scale=320:180", "-fps_mode", "vfr",
                    "-start_number", "0", "-q:v", "3", str(target / (name+"%04d.jpg"))],
                   check=True, timeout=1200)
    indexed = [dict(at_ms=t, file=f"{name}{i:04d}.jpg") for i, t in enumerate(times)]
    if (len(list(target.glob(name+"*.jpg"))) != len(times)
            or any((target / r["file"]).stat().st_size == 0 for r in indexed)):
        raise ValueError(f"incomplete visual index for {movie.stem}")
    return indexed


def clip(folder, media, info, items, db):
    key = info["key"]
    page = media[key+".html"]
    movie = media[key+".webm"]
    filename = collect.FILMS[key]
    doc = catalog.document(catalog.read_page(folder, page))
    urls = [url.split("?utm_")[0] for url in doc.xpath("//a/@href")]
    rows = [catalog.text(r) for r in doc.xpath("//tr")]
    if (page["url"] != "https://commons.wikimedia.org/wiki/File:"+filename
            or "https://www.youtube.com/watch?v="+info["youtube"] not in urls
            or not any(url.removeprefix("https:").startswith(info["license"].removeprefix("https:"))
                       for url in urls)
            or "Author "+info["author"] not in rows or "Date "+info["source_date"] not in rows
            or info["title"] not in catalog.text(doc)
            or movie["url"] not in urls or unquote(movie["url"].split("/")[-1]) != filename):
        raise ValueError(f"{key}: check attribution and original media link")
    path = folder / movie["file"]
    if (not movie["accepted"] or path.stat().st_size != movie["bytes"]
            or movie["sha256"] != info["sha256"]):
        raise ValueError(f"{key}: unexpected media identity")
    with path.open("rb") as f:
        if not compare_digest(file_digest(f, "sha256").hexdigest(), info["sha256"]):
            raise ValueError(f"{key}: changed media bytes")
    metadata = capture.decode(subprocess.check_output([
        "ffprobe", "-v", "error", "-protocol_whitelist", "file", "-select_streams", "v:0",
        "-show_entries", "stream=width,height,r_frame_rate,codec_name:format=duration",
        "-of", "json", str(path)], timeout=60), path)
    stream, = metadata["streams"]
    if (stream["width"], stream["height"]) != (3840, 2160):
        raise ValueError(f"{key}: require the original 4K video")
    duration = int(Decimal(metadata["format"]["duration"])*1000)
    minima = review(info["cues"], duration, items)
    links = alternatives(db, info["lon"], info["lat"], info["radius_m"])
    return dict(info, video=movie, page=page, duration_ms=duration, stream=stream,
                max_visible=minima, alternatives=links)


def distinct(records):
    for field in ("key", "youtube", "sha256"):
        if len({r[field] for r in records}) != len(records):
            raise ValueError(f"repeated footage by {field}")
    if set(r["key"] for r in records) != set(collect.FILMS):
        raise ValueError("incomplete clip inventory")


def build(root, name, percent):
    if not re.fullmatch(r"[A-Za-z0-9_-]+", name):
        raise ValueError("expected a new directory name")
    folder = capture.external(root / "railfan")
    target = folder / name
    if target.exists():
        raise ValueError(f"{target} already exists")
    films = capture.external(folder / "films")
    items, refusals = catalog.load(folder)
    media = catalog.inventory(films)
    observations = Path(__file__).with_name("observations.json")
    reviews = capture.decode(observations.read_bytes(), observations)
    distinct(reviews)
    with closing(explore.opened(root / "atlas")) as db, closing(service.opened(root / "service")) as stb:
        db.deserialize((root / "atlas/rail.sqlite").read_bytes())
        stb.deserialize((root / "service/service.sqlite").read_bytes())
        videos = [clip(films, media, r, items, db) for r in reviews]
        route = cycle.corridor(db, "primary_owner")
        weeks = cycle.observations(stb)
        equipment = [dict(r) for r in db.execute("SELECT * FROM equipment ORDER BY respondent,line")]
        sources = [dict(r) for r in stb.execute("SELECT * FROM source ORDER BY name")]
    cars, fleet = 25, 300
    generic = cycle.scenario(route, weeks[-1], cars, 0)
    files = {}
    for item in items:
        if item["dimensions"]:
            simulation, stats = catalog.replay(item, route, weeks, cars, fleet, percent)
            filename = item["id"]+".json"
            files[filename] = explore.compact(simulation)
            item.update(scenario=filename, experiment=stats)
    run = dict(origin=route["origin"], destination=route["destination"], links=len(route["links"]),
               week=weeks[-1], weeks=len(weeks), service_sources=sources, network_sources=route["sources"],
               fleet=fleet, cars=cars, percent=percent, generic_ms=generic["expected_cycle_ms"],
               scope=cycle.SCOPE)
    target.mkdir()
    for video in videos:
        path = films / video["video"]["file"]
        print(f"Indexing {path.name}", file=sys.stderr, flush=True)
        video["scan"] = filmstrip(path, video["duration_ms"], target)
        for cue in video["cues"]:
            cue["still"] = frame(path, cue, target)
            if "crop" in cue:
                cue["detail"] = frame(path, cue, target, True)
    data = dict(scope=SCOPE, videos=videos, products=items, refusals=refusals, run=run,
                schedule=equipment, schedule_lines=R1)
    files["guide.json"] = explore.compact(data)
    template = Path(__file__).with_name("railfan.html").read_text()
    if template.count("__GUIDE__") != 1:
        raise ValueError("expected one guide data slot")
    files["index.html"] = template.replace("__GUIDE__", files["guide.json"].replace("<", "\\u003c"))
    for filename, body in files.items():
        with (target / filename).open("x", encoding="utf-8") as f:
            f.write(body)
    return dict(folder=str(target), products=len(items), scenarios=sum("scenario" in i for i in items),
                unavailable=len(refusals), frames=sum(len(v["cues"]) for v in videos),
                alternatives={v["key"]:len(v["alternatives"]) for v in videos})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=capture.external)
    parser.add_argument("--name", required=True)
    parser.add_argument("--percent", type=int, default=90, help="hypothetical percent of rated load by weight")
    args = parser.parse_args()
    try:
        print(explore.compact(build(args.root, args.name, args.percent)))
    except (OSError, KeyError, ValueError, sqlite3.Error, subprocess.SubprocessError) as error:
        sys.exit(f"field guide: {error}")
