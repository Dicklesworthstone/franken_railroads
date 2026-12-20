"""BDX-0083 opt-in bulk capture on the USB archive. No network during builds or tests."""
import argparse
from collections import Counter
from datetime import datetime, timezone
from hashlib import file_digest, sha256
import math
import os
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
import time
from urllib.parse import urlencode, urlsplit

import capture
import explore

USGS = "https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/n36w119/USGS_13_n36w119.tif"
TILES = "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/"
DOT = "https://data.transportation.gov/"
DATASETS = {"crossings": "m2f8-22s6", "units": "85tf-25kj"}
FIELDS = {
    "units": "reportkey date reportingrailroadcode statename countyname equipmenttype "
             "firstcarinitials firstcarnumber firstcarposition firstcarloaded causingcarinitials "
             "causingcarnumber causingcarposition causingcarloaded latitude longitude reporting_railroad_freight",
    "crossings": "crossingid crossingidsuffix revisiondate railroadcode statename countyname cityname street "
                 "railroadsubdivision crossingtype crossingposition crossingclosed reportstatus latitude longitude "
                 "numberofmaintracks numberofsidingtracks numberofyardtracks numberofindustrytracks numberoftransittracks "
                 "maximumtimetablespeed tracksignaled reporting_railroad_freight",
}
SURVEY = "8067981dfbd46beb468d82720ee6b990f5291e718c51181f1d1a2e86767f953c"


def guide(root):
    path = root.parent/"survey/american-freight/survey.json"
    return capture.decode(capture.verified(path, SURVEY), path)


def world(lon, lat, z):
    explore.point(lon, lat)
    if abs(lat) > 85:
        raise ValueError("outside Mercator coverage")
    return ((lon+180)/360*2**z, (1-math.asinh(math.tan(math.radians(lat)))/math.pi)*2**(z-1))


def atlas(root):
    source = root.parent/"atlas/rail.sqlite"
    data = source.read_bytes()
    if sha256(data).hexdigest() != "bdb134ec541881a75214f6f8bd1ffb89118ddae1aee9ebf67dd80857f421d19c":
        raise ValueError("atlas changed")
    db = sqlite3.connect(":memory:")
    db.deserialize(data)
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA query_only=ON")
    return db


def inventory(root):
    # Long ferry links have huge bounding rectangles. Request only tiles with actual vertices.
    db = atlas(root)
    try:
        keys = Counter()
        for arc, paths in db.execute("SELECT id,paths FROM lines ORDER BY id"):
            for path in capture.decode(paths,arc):
                for lon,lat in path:
                    x,y = world(lon,lat,7)
                    keys[(7,int(x),int(y))] += 1
        return [key for key,_ in keys.most_common(220)]
    finally:
        db.close()


def tile(z, x, y):
    return f"{z}-{x}-{y}.png", TILES+f"{z}/{x}/{y}.png"


def projection(name, count=False):
    query = {"$select": "count(*) as total"} if count else {
        "$select": ",".join(FIELDS[name].split()), "$limit": 1_000_000}
    return DOT+"resource/"+DATASETS[name]+".csv?"+urlencode(query)


def federal(root, name):
    rows = ledger(root,"fra")
    meta = rows[name+".json"]
    content = capture.decode(capture.verified(root/meta["file"],meta["sha256"]),name)
    if content["id"] != DATASETS[name] or not set(FIELDS[name].split()) <= {
            c["fieldName"] for c in content["columns"]}:
        raise ValueError(f"FRA schema change for {name}")
    transfer(root,"fra",[(name+"-count.csv",projection(name,True),1000),
                         (name+".csv",projection(name),250_000_000)])


def ledger(root, group):
    path = root/(group+".jsonl")
    rows = {}
    for line in path.read_bytes().splitlines() if path.is_file() else []:
        r = capture.decode(line, path)
        name = r["file"]
        if name in rows or not re.fullmatch(r"[a-z0-9_-]+\.(png|tif|json|csv)", name):
            raise ValueError("invalid capture name")
        if r["accepted"] != (r["status"]=="200" and r["exit"]==0 and r["bytes"]>0):
            raise ValueError("capture result inconsistent")
        rows[name] = r
    return rows


def transfer(root, group, files):
    root = capture.external(root)
    rows = ledger(root, group)
    for name, url, limit in files:
        if not re.fullmatch(r"[a-z0-9_-]+\.(png|tif|json|csv)", name) or not (
                url == USGS or url.startswith(TILES) or url.startswith(DOT)):
            raise ValueError("unregistered source")
        if name in rows:
            if rows[name]["url"] != url:
                raise ValueError(f"changed request {name}")
            continue
        if any(r["status"] in ("401","403","429") and urlsplit(r["url"]).netloc == urlsplit(url).netloc
               for r in rows.values()):
            raise ValueError(f"host suspended before {name}")
        dest = root/name
        headers = root/(name+".headers")
        if dest.exists() or headers.exists() or dest.is_symlink() or headers.is_symlink():
            raise ValueError(f"retain partial {name}")
        if shutil.disk_usage(root).free < 10**10+limit:
            raise OSError("insufficient external capacity")
        time.sleep(1.25)
        at = datetime.now(timezone.utc).isoformat()
        proc = subprocess.run(["curl","-q","--proto","=https","--user-agent","frr-archive/0.1",
                               "--silent","--show-error","--max-time","900","--max-filesize",str(limit),
                               "--dump-header",str(headers),"--write-out","%{http_code}",
                               "--output",str(dest),"--",url], text=True, stdout=subprocess.PIPE, timeout=930)
        size,digest = 0,None
        if dest.is_file():
            size = dest.stat().st_size
            with dest.open("rb") as f:
                digest = file_digest(f,"sha256").hexdigest()
        ok = proc.returncode==0 and proc.stdout=="200" and size>0
        row = dict(file=name, url=url, fetched=at, status=proc.stdout, exit=proc.returncode,
                   bytes=size, sha256=digest, accepted=ok)
        with (root/(group+".jsonl")).open("a") as f:
            print(explore.compact(row), file=f, flush=True)
            os.fsync(f.fileno())
        rows[name] = row
        if len(rows)%20 == 1 or not ok or group!="tiles":
            print(len(rows), name, proc.stdout, size, flush=True)
        if not ok:
            raise ValueError(f"capture stopped at {name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=capture.external)
    parser.add_argument("group", choices=["usgs","metadata","national",*DATASETS])
    args = parser.parse_args()
    if args.group=="usgs":
        transfer(args.root,"usgs",[("n36w119.tif",USGS,750_000_000)])
    elif args.group=="metadata":
        transfer(args.root,"fra",[(key+".json",DOT+"api/views/"+code+".json",3_000_000)
                                  for key,code in DATASETS.items()])
    elif args.group in DATASETS:
        federal(args.root, args.group)
    else:
        ids = inventory(args.root)
        print("National tiles", len(ids), flush=True)
        transfer(args.root,"tiles",[(*tile(*key),1_000_000) for key in ids])
