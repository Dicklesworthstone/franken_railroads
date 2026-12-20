"""Build offline, region-addressable layers for the public 3D twin.

python3 national.py "$DATA/terrain" --name us
Input files are the completed relief.py captures. Serve no HTTP and keep
working sets on the mounted USB. Every row has a source key or row ordinal.
"""
import argparse
from collections import Counter, defaultdict
from contextlib import closing
import csv
from hashlib import sha256
from io import BytesIO, StringIO
import math
import re

import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

import capture
import explore
import relief

REGIONS = """AL Alabama|AK Alaska|AZ Arizona|AR Arkansas|CA California|CO Colorado|CT Connecticut|DE Delaware|DC District of Columbia|FL Florida|GA Georgia|HI Hawaii|ID Idaho|IL Illinois|IN Indiana|IA Iowa|KS Kansas|KY Kentucky|LA Louisiana|ME Maine|MD Maryland|MA Massachusetts|MI Michigan|MN Minnesota|MS Mississippi|MO Missouri|MT Montana|NE Nebraska|NV Nevada|NH New Hampshire|NJ New Jersey|NM New Mexico|NY New York|NC North Carolina|ND North Dakota|OH Ohio|OK Oklahoma|OR Oregon|PA Pennsylvania|RI Rhode Island|SC South Carolina|SD South Dakota|TN Tennessee|TX Texas|UT Utah|VT Vermont|VA Virginia|WA Washington|WV West Virginia|WI Wisconsin|WY Wyoming"""
STATES = {s[3:].upper(): s[:2] for s in REGIONS.split("|")}
STATES["PUERTO RICO"] = "PR"
RADIUS = 50
EARTH = 6371008.8
SCALE = math.pi*EARTH/180
LINE_FIELDS = "id owner net subdivision tracks miles start end paths source".split()


def write_chunk(folder, key, value):
    if not re.fullmatch("[A-Za-z0-9_-]+", key):
        raise ValueError("invalid layer key")
    data = "window.layers["+explore.compact(key)+"]="+explore.compact(value)+";\n"
    with (folder/(key+".js")).open("xb") as f:
        f.write(data.encode())


def raw(root, ledger, name, url):
    r = ledger[name]
    if r["url"] != url or not r["accepted"]:
        raise ValueError(f"unavailable or changed {name}")
    return capture.verified(root/name, r["sha256"], r["bytes"])


def records(root, name):
    log = relief.ledger(root,"fra")
    count = raw(root, log, name+"-count.csv", relief.projection(name, True))
    (_,), (n,) = csv.reader(StringIO(count.decode()))
    data = raw(root, log, name+".csv", relief.projection(name))
    rows = csv.DictReader(StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    if rows.fieldnames != relief.FIELDS[name].split():
        raise ValueError(f"{name} fields changed")
    size = 0
    for size, row in enumerate(rows, 1):
        if None in row or None in row.values():
            raise ValueError(f"{name} malformed row {size}")
        yield size, row
    if size != int(n) or not size:
        raise ValueError(f"{name} incomplete {size} of {n}")


def coordinates(row):
    if not row["latitude"] or not row["longitude"]:
        return None
    # No correction of stray punctuation, signs or missing leading digits.
    try:
        y,x = float(row["latitude"]),float(row["longitude"])
    except ValueError:
        return None
    if not (-180 <= x <= -59 and 17 < y < 73):
        return None
    return x,y


def marking(prefix, number):
    # Preserve leading zeroes. These are searchable strings, never asserted identities.
    if (not re.fullmatch("[A-Z]{2,4}",prefix) or prefix in {"UNK","UNKN","NA","NONE","XXXX"}
            or not re.fullmatch("[0-9]{1,6}",number) or int(number) in {0,999999}):
        return None
    return prefix+" "+number


def units(root, folder, guide):
    groups = defaultdict(list)
    sightings = defaultdict(list)
    for video in guide["videos"]:
        for match in video["matches"]:
            if match.get("review")=="match":
                sightings[match["mark"]].append(dict(key=video["key"], url=video["url"], credit=video["credit"],
                                                     at=match["times"][0], sha256=match["frame_sha256"]))
    stats = Counter()
    dates = []
    ids = set()
    hits = set()
    for ordinal, r in records(root,"units"):
        stats["reports"] += 1
        if r["date"]:
            dates.append(r["date"][:10])
        marks = defaultdict(list)
        for role in ("firstcar","causingcar"):
            prefix, number = r[role+"initials"], r[role+"number"]
            key = marking(prefix,number)
            if key:
                marks[key].append(role)
            elif prefix or number:
                stats["withheld_fields"] += 1
        if not marks:
            stats["no_mark"] += 1
        for key, roles in marks.items():
            ids.add(key)
            if key in sightings:
                hits.add(key)
            groups[key[0]].append([key,r["date"][:10],r["statename"],r["countyname"],r["reportingrailroadcode"],
                                   r["equipmenttype"],roles,r["reportkey"],ordinal,coordinates(r),
                                   r["reporting_railroad_freight"]])
    for letter in sorted(groups):
        write_chunk(folder,"stock-"+letter,sorted(groups[letter],key=lambda v:(v[0],v[1],v[8])))
    return dict(stats, entries=sum(map(len,groups.values())), strings=len(ids), dates=[min(dates),max(dates)],
                letters=sorted(groups), sightings=sightings, overlaps=sorted(hits))


def terrarium(data):
    with Image.open(BytesIO(data)) as tile:
        if tile.size!=(256,256) or tile.mode!="RGB":
            raise ValueError("expected Terrarium 256x256 RGB")
        rgb = np.asarray(tile,dtype=np.float32)
        return rgb[:,:,0]*256+rgb[:,:,1]+rgb[:,:,2]/256-32768


def mosaic(root):
    log = relief.ledger(root,"tiles")
    keys = relief.inventory(root)
    if set(log) != {relief.tile(*k)[0] for k in keys}:
        raise ValueError("incomplete tile roster")
    tiles = {}
    for z,x,y in keys:
        name,url = relief.tile(z,x,y)
        tiles[x,y] = terrarium(raw(root,log,name,url))
    return tiles


def xyz(p):
    """Unit sphere coordinates, scaled to metres, only for conservative spatial lookup."""
    lon,lat = np.radians(p).T
    return EARTH*np.column_stack((np.cos(lon)*np.cos(lat),np.sin(lon)*np.cos(lat),np.sin(lat)))


def segments(path):
    for (x,y),(u,v) in zip(path,path[1:]):
        # Conservative degree length bound, including high latitudes.
        n = max(1, math.ceil(math.hypot(u-x,v-y)*SCALE/120))
        for j in range(n):
            yield (x+(u-x)*j/n,y+(v-y)*j/n,x+(u-x)*(j+1)/n,y+(v-y)*(j+1)/n)


def nearby(edges, tree, points):
    """All candidate arcs within 50 m by local point-to-segment distance.

    Subsegments are <=120 m. A close point lies within 50+60 m of the
    midpoint, plus search slack. Never snap onto a single preferred line.
    """
    hits = tree.query_ball_point(xyz(points), 115)
    result = [{} for _ in points]
    counts = np.array([len(h) for h in hits])
    if not counts.sum():
        return result
    indices = np.repeat(np.arange(len(points)), counts)
    x,y,u,v,arc = edges[np.concatenate(hits).astype(np.int64)].T
    lon,lat = points[indices].T
    cx = SCALE*np.cos(np.radians(lat))
    px,py = (lon-x)*cx,(lat-y)*SCALE
    dx,dy = (u-x)*cx,(v-y)*SCALE
    norm = dx*dx+dy*dy
    t = np.clip(np.divide(px*dx+py*dy,norm,out=np.zeros_like(px),where=norm>0),0,1)
    dist = np.hypot(px-t*dx,py-t*dy)
    for j in np.flatnonzero(dist <= RADIUS):
        row = result[indices[j]]
        key = int(arc[j])
        row[key] = min(row.get(key,math.inf), round(float(dist[j]),1))
    return result


def crossings(root, folder, edges, owners):
    tree = cKDTree(xyz((edges[:,:2]+edges[:,2:4])/2))
    grouped = defaultdict(list)
    ids = set()
    stats = Counter()
    for number,row in records(root,"crossings"):
        code = STATES.get(row["statename"],"XX")
        point = coordinates(row)
        ids.add(row["crossingid"])
        stats["rows"] += 1
        if not point:
            stats["no_location"] += 1
        if row["crossingclosed"]=="No":
            stats["open"] += 1
            if row["numberofmaintracks"].isdigit() and int(row["numberofmaintracks"])>1:
                stats["multiple_main"] += 1
        grouped[code].append([number,point,list(row.values()),[]])
    sizes = {}
    for code,rows in sorted(grouped.items()):
        located = [r for r in rows if r[1]]
        for start in range(0,len(located),10000):
            part = located[start:start+10000]
            matches = nearby(edges,tree,np.array([r[1] for r in part]))
            for r,hits in zip(part,matches,strict=True):
                for arc,dist in sorted(hits.items(),key=lambda x:(x[1],x[0])):
                    r[3].append([arc,dist,owners[arc]])
                stats["many" if len(hits)>1 else "one" if hits else "outside"] += 1
        write_chunk(folder,"sites-"+code,rows)
        sizes[code] = len(rows)
    return dict(stats, unique_ids=len(ids), states=sizes, radius=RADIUS, fields=relief.FIELDS["crossings"].split())


def rail(root, folder, tiles):
    counts = Counter()
    owners = {}
    sizes = {}
    edge_blocks = []
    with closing(relief.atlas(root)) as db:
        for state, in db.execute("SELECT DISTINCT state FROM lines ORDER BY state"):
            lines = []
            edges = []
            for row in db.execute("SELECT * FROM lines WHERE state=? ORDER BY id",(state,)):
                arc = row["id"]
                attrs = capture.decode(row["attrs"],arc)
                coords = capture.decode(row["paths"],arc)
                owners[arc] = state
                counts["multiple" if (attrs["TRACKS"] or 0)>1 else
                       "single" if attrs["TRACKS"]==1 else "unknown"] += 1
                missing = False
                for path in coords:
                    for edge in segments(path):
                        edges.append((*edge,arc))
                    for p in path:
                        x,y = relief.world(*p,7)
                        tile = tiles.get((int(x),int(y)))
                        counts["vertices"] += 1
                        if tile is None:
                            counts["missing"] += 1
                            missing = True
                            p.append(None)
                        else:
                            p.append(round(float(tile[int(256*y)%256,int(256*x)%256]),2))
                counts["incomplete"] += int(missing)
                lines.append([arc,row["owner"],row["net"],attrs["SUBDIV"],attrs["TRACKS"],row["miles"],
                              row["a"],row["b"],coords,row["page_sha256"]])
            sizes[state] = len(lines)
            edge_blocks.append(np.array(edges))
            write_chunk(folder,"lines-"+state,lines)
    return dict(counts, links=len(owners), states=sizes, fields=LINE_FIELDS), owners, np.concatenate(edge_blocks)


def build(root, name):
    if not re.fullmatch("[A-Za-z0-9_-]+",name):
        raise ValueError("bad export name")
    tiles = mosaic(root)
    folder = root/name
    folder.mkdir()
    stock = units(root,folder,relief.guide(root))
    print("Equipment",stock["strings"],stock["overlaps"],flush=True)
    network,owners,edges = rail(root,folder,tiles)
    print("US geography",network["links"],network["vertices"],flush=True)
    sites = crossings(root,folder,edges,owners)
    results = dict(rail=network, sites=sites, stock=stock, tiles=len(tiles),
                   inputs={group:relief.ledger(root,group) for group in ("tiles","fra","usgs")})
    with (folder/"layers.json").open("x") as f:
        f.write(explore.compact(results))
    return {k:{a:b for a,b in v.items() if a not in ("states","sightings","fields")}
            for k,v in results.items() if k in ("rail","stock","sites")}


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("root",type=capture.external)
    p.add_argument("--name",required=True)
    args = p.parse_args()
    print(build(args.root,args.name))
