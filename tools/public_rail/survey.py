"""Offline US reference survey. Keep evidence and derived files on the external drive.

From tools/public_rail with Python 3.11+, lxml and Pillow. An existing BDX-0081
archive is required. For new captures create a survey directory on the USB.
Run expand.py "$DATA/survey" GROUP once per group in order (descriptions,
metadata, models, videos). Do not repeat blocked requests. For each accepted
key run read_marks.py "$DATA/survey" KEY once. It uses macOS Vision via
PyObjC, ffprobe and ffmpeg. The offline export after capture is:

  export DATA=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
  python3 survey.py "$DATA/survey" --name explorer

Open explorer/index.html locally. Search by equipment or place, inspect video
timecodes or export nearby US track alternatives. Original photos stay at
Commons. Dates are as described there, never inferred capture times.
"""
import argparse
from collections import Counter
from contextlib import closing
from hmac import compare_digest
from pathlib import Path
import re
import sqlite3
import sys

from lxml import html
from PIL import Image, ImageDraw

import capture
import catalog
import collect
import cycle
import expand
import explore
import railfan
import read_marks
import service

EXTENT = [-126, 24, -66, 50]
PREFIX = re.compile(r"(?<![A-Z0-9])([A-Z]{2,4})[ -]?([0-9]{4,6})(?![A-Z0-9])")
REVIEW = Path(__file__).with_name("observations.json")


def logs(folder):
    rows = {}
    for row in expand.records(folder):
        name = row["file"]
        if (not re.fullmatch(r"[a-zA-Z0-9_-]+\.(html|json|xml|webm)", name)
                or name in rows or row["accepted"] != (row["status"]=="200" and row["exit"]==0 and row["bytes"]>0)):
            raise ValueError(f"invalid capture {name}")
        rows[name] = row
    return rows


def plain(field):
    value = field.get("value", "")
    return catalog.text(html.fragment_fromstring(value, create_parent=True)) if value else None


def coordinate(meta):
    if not all(k in meta for k in ("GPSLatitude", "GPSLongitude")):
        return None
    lon, lat = (float(meta[k]["value"]) for k in ("GPSLongitude", "GPSLatitude"))
    return list(explore.point(lon, lat))


def photos(folder, pages):
    """Retain all category memberships but count an original by its recorded SHA-1 once."""
    unique = {}
    records = 0
    for name, row in pages.items():
        match = re.fullmatch(r"photos-(\d+)-(\d+).json", name)
        if not match or not row["accepted"]:
            continue
        category = expand.SOURCES["categories"][int(match[1])]
        if match[2] == "0" and row["url"] != expand.metadata_url(category):
            raise ValueError("category mismatch")
        response = capture.decode(catalog.read_page(folder, row), name)
        if "error" in response or "warnings" in response:
            raise ValueError(f"API exception in {name}")
        for item in response.get("query", {}).get("pages", []):
            info, = item["imageinfo"]
            key = info["sha1"]
            if not re.fullmatch("[a-f0-9]{40}", key) or item["ns"] != 6:
                raise ValueError(f"missing file identity in {name}")
            records += 1
            meta = info["extmetadata"]
            link = info["descriptionurl"]
            if not link.startswith(expand.COMMONS+"wiki/File:"):
                raise ValueError("unrecognized description address")
            source = dict(id=item["pageid"], page=link, title=item["title"].removeprefix("File:"),
                          author=plain(meta.get("Artist", {})), date=plain(meta.get("DateTimeOriginal", {})),
                          terms=plain(meta.get("LicenseShortName", {})), point=coordinate(meta))
            photo = unique.setdefault(key, dict(sha1=key, references=[], memberships=[]))
            if source not in photo["references"]:
                photo["references"].append(source)
            photo["memberships"].append(dict(category=category, file=name, sha256=row["sha256"]))
    for photo in unique.values():
        coords = {tuple(s["point"]) for s in photo["references"] if s["point"]}
        photo["point"] = list(next(iter(coords))) if len(coords)==1 else None
        photo["conflict"] = len(coords)>1
    return sorted(unique.values(), key=lambda r:r["sha1"]), records


def candidates(samples):
    """No spelling repair. A full prefix and number must occur in one reading."""
    events = {}
    for sample in samples:
        t = sample["at_ms"]
        for token in sample["readings"]:
            for match in PREFIX.finditer(token["text"].upper()):
                mark = " ".join(match.groups())
                events.setdefault(mark, {}).setdefault(t, token)
    return [dict(mark=mark, times=list(ticks), box=next(iter(ticks.values()))["box"])
            for mark, ticks in events.items()]


def check_times(rows, summary):
    step = summary["step_ms"]
    end = summary["duration_ms"]
    if (step not in (1000,2000) or not rows or len(rows) != summary["count"]
            or not 0 < end-(len(rows)-1)*step <= step+100
            or any(r["at_ms"] != i*step for i,r in enumerate(rows))):
        raise ValueError("invalid or incomplete sample times")


def load_scan(folder, row):
    summary = capture.decode((folder/"complete.json").read_bytes(), folder)
    if not row["accepted"] or summary["source"] != row["sha256"]:
        raise ValueError("movie and OCR run disagree")
    contents = capture.verified(folder/"frames.jsonl", summary["frames_sha256"])
    frames = [capture.decode(line, folder) for line in contents.splitlines()]
    check_times(frames, summary)
    for f in frames:
        t = f["at_ms"]
        if not (folder/f"{t}.jpg").stat().st_size:
            raise ValueError(f"missing preview {folder}/{t}")
        if f["readings"]:
            capture.verified(folder/f"{t}-text.jpg", f["sha256"])
    return summary, frames


def audit(rows, cues):
    scores = []
    for cue in cues:
        for mark in cue["marks"]:
            expected = re.sub(r"\s", "", mark.upper())
            hits = sorted({r["at_ms"] for r in rows if abs(r["at_ms"]-cue["at_ms"]) <= 2000
                           and any(re.sub(r"\s", "", token["text"].upper()) == expected
                                   for token in r["readings"])})
            scores.append(dict(mark=mark, at_ms=cue["at_ms"], literal_hits=hits))
    return scores


def apply_review(events, frames, reviews, phase):
    """Tie each visual assessment to the first reading and the exact decoded JPEG."""
    by_reading = {(e["times"][0], e["mark"]): e for e in events}
    hashes = {f["at_ms"]: f["sha256"] for f in frames}
    for at, mark, decision, digest in reviews:
        event = by_reading.get((at, mark))
        if (not event or "review" in event or decision not in ("match", "mismatch", "unclear", "stencil")
                or not compare_digest(hashes[at], digest)):
            raise ValueError(f"review no longer applies at {at} ms")
        event.update(review=decision, phase=phase, frame_sha256=digest)


def products(root):
    original, unavailable = catalog.load(root.parent/"railfan")
    folder = root / "models"
    rows = logs(folder)
    seen = {i["source"]["url"] for i in original}
    for row in rows.values():
        name = row["file"]
        if not name.endswith(".html") or name.startswith("section-"):
            continue
        if not row["accepted"]:
            unavailable.append(row)
            continue
        if row["url"] != expand.GBRX+"railcars/"+Path(name).stem+"/" or row["url"] in seen:
            raise ValueError(f"duplicate or unexpected equipment source {name}")
        seen.add(row["url"])
        original.append(catalog.product(catalog.read_page(folder,row),row,"Greenbrier"))
    return sorted(original, key=lambda i:(i["family"],i["id"])), unavailable


def clip(root, key, source, pages, old):
    if key in old:
        item = old[key]
        site = [item["area"],item["lat"],item["lon"],item["radius_m"],item["location_source"]]
        credit = dict(title=item["title"],credit=item["author"],license=item["license"],date=item["source_date"],
                      page=expand.page_url(collect.FILMS[key]), original=source["url"])
        if item["sha256"] != source["sha256"]:
            raise ValueError(f"{key}: old observations belong to another film")
        relative = "../../railfan/films/"
    else:
        site = expand.SOURCES["anchors"].get(key)
        if site:
            site = site[:4]+["https://en.wikipedia.org/wiki/"+site[4]]
        desc = pages[key+".html"]
        credit = expand.attribution(catalog.read_page(root/"commons",desc), expand.SOURCES["films"][key])
        credit["page_sha256"] = desc["sha256"]
        if desc["url"] != credit["page"] or source["url"] != credit["original"]:
            raise ValueError(f"{key}: inconsistent media links")
        relative = "../videos/"
    _, checked = read_marks.source(root, key)
    if checked != source:
        raise ValueError(f"{key}: movie source changed during indexing")
    summary, frames = load_scan(root/key, source)
    marks = candidates(frames)
    if key == "greenhorn":
        selected = [e for multi in (True, False)
                    for e in [r for r in marks if (len(r["times"]) > 1) == multi][:12]]
        apply_review(selected, frames, expand.SOURCES["greenhorn_review"], "first12")
    apply_review(marks, frames, expand.SOURCES["followup_review"].get(key, []), "followup")
    return dict(key=key, url=relative+source["file"], credit=credit, site=site, bytes=source["bytes"],
                matches=marks, controls=audit(frames,old.get(key,{}).get("cues",[])),
                notes={"columbus":"Title and description disagree. Location unresolved. Keep local for review.",
                       "clifton":"Track view from a moving train. No freight identity inferred."}.get(key),
                summary=summary, samples=[dict(at_ms=f["at_ms"], text=[t["text"] for t in f["readings"]])
                                          for f in frames])


def films(root, pages):
    old = {r["key"]:r for r in capture.decode(REVIEW.read_bytes(), REVIEW)}
    pilot = logs(root.parent/"railfan/films")
    added = logs(root/"videos")
    missing, videos, seen = [], [], set()
    for key in [*old, *expand.SOURCES["films"]]:
        row = (pilot if key in old else added).get(key+".webm")
        if not row or not row["accepted"]:
            missing.append(dict(key=key, reason="HTTP "+row["status"] if row else "not attempted"))
            continue
        if row["sha256"] in seen:
            raise ValueError(f"duplicate video {key}")
        seen.add(row["sha256"])
        videos.append(clip(root,key,row,pages,old))
    return videos, missing


def index_tracks(db, photoset, videos):
    """A GPS tag or regional landmark is a query point, never a train position."""
    lines = {}
    for record in [*photoset, *videos]:
        record["near"] = []
        if record.get("site"):
            _, lat, lon, radius, _ = record["site"]
        elif record.get("point"):
            lon, lat = record["point"]
            radius = 250
        else:
            continue
        record["radius_m"] = radius
        for feature in railfan.alternatives(db, lon, lat, radius):
            arc = feature["id"]
            distance = feature["properties"].pop("anchor_distance_m")
            record["near"].append([arc,distance])
            lines.setdefault(arc,feature)
    return lines


def backdrop(db, target):
    """Rasterize main track as a locator beneath the clickable CONUS points."""
    west,south,east,north = EXTENT
    surface = Image.new("RGB", (2040,1160), "#102e33")
    pen = ImageDraw.Draw(surface)
    for (paths,) in db.execute("SELECT paths FROM lines WHERE net='M' ORDER BY id"):
        for path in capture.decode(paths,"main track"):
            points = [((x-west)*2040/(east-west), (north-y)*1160/(north-south)) for x,y,*_ in path]
            if len(points)>1:
                pen.line(points,fill="#497679",width=1)
    with (target/"network.png").open("xb") as f:
        surface.save(f,format="PNG")


def build(root, name):
    if not re.fullmatch("[a-zA-Z0-9_-]+",name) or (root/name).exists():
        raise ValueError("choose a fresh survey directory")
    pages = logs(root/"commons")
    photo, memberships = photos(root/"commons",pages)
    videos, missing = films(root,pages)
    models, refused = products(root)
    atlas, stb = root.parent/"atlas",root.parent/"service"
    with closing(explore.opened(atlas)) as db, closing(service.opened(stb)) as observations:
        db.deserialize((atlas/"rail.sqlite").read_bytes())
        observations.deserialize((stb/"service.sqlite").read_bytes())
        routes = index_tracks(db,photo,videos)
        route = cycle.corridor(db,"primary_owner")
        weeks = cycle.observations(observations)
        target = root/name
        target.mkdir()
        backdrop(db,target)
    for model in models:
        if model["dimensions"]:
            replay, stats = catalog.replay(model,route,weeks,25,300,90)
            model.update(scenario=model["id"]+".json",experiment=stats)
            with (target/model["scenario"]).open("x") as f:
                f.write(explore.compact(replay))
    marked = [m for v in videos for m in v["matches"]]
    controls = [c for v in videos for c in v["controls"]]
    totals = dict(video_count=len(videos), video_bytes=sum(v["bytes"] for v in videos),
                  sampled=sum(len(v["samples"]) for v in videos), candidates=len(marked),
                  repeated=sum(len(m["times"])>1 for m in marked),
                  reviewed=Counter(m["review"] for m in marked if "review" in m),
                  pilot=len(controls), pilot_exact=sum(bool(c["literal_hits"]) for c in controls),
                  sites=sum(bool(v["near"]) for v in videos), memberships=memberships,
                  photos=len(photo), gps=sum(bool(p["point"]) for p in photo),
                  located=sum(bool(p["near"]) for p in photo),
                  states=sorted({routes[p["near"][0][0]]["properties"]["STATEAB"]
                                 for p in photo if p["near"]}),
                  arcs=len(routes), designs=len(models), eligible=sum("scenario" in m for m in models))
    data = dict(videos=videos,missing=missing,photos=photo,models=models,refusals=refused,
                tracks=routes, extent=EXTENT, stats=totals,
                api_status=[dict(file=r["file"],status=r["status"]) for r in pages.values()
                            if r["file"].endswith(".json")],
                experiment=dict(links=len(route["links"]), weeks=len(weeks), last=weeks[-1],
                                scope=cycle.SCOPE, origin=route["origin"],destination=route["destination"]))
    with (target/"survey.json").open("x") as f:
        f.write(explore.compact(data))
    return totals


def render(folder):
    payload=(folder/"survey.json").read_text()
    template=Path(__file__).with_name("survey.html").read_text()
    if template.count("__SURVEY__") != 1:
        raise ValueError("missing survey data slot")
    with (folder/"index.html").open("x") as f:
        f.write(template.replace("__SURVEY__",payload.replace("<","\\u003c")))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root",type=capture.external)
    parser.add_argument("--name",required=True)
    args=parser.parse_args()
    try:
        result = build(args.root,args.name)
        render(args.root/args.name)
        print(explore.compact(result))
    except (OSError,KeyError,ValueError,sqlite3.Error) as error:
        sys.exit(f"survey: {error}")
