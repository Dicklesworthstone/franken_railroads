"""Generate the offline viewer after national.py. No server or CDN required.

Set DATA to the mounted public-2026-12-20 directory and BUILD_SSD to scratch.
The builder uses the sibling franken_threed checkout, its r186 upstream and
local browser-probe package. Python 3.11+, scipy, numpy, Pillow, lxml and the
esbuild CLI are required. From tools/public_rail:

  python3 national.py "$DATA/terrain" --name us
  python3 twin.py "$DATA/terrain/us"

The immutable input folders are the previous field guide, atlas, STB workbooks
and the successful relief.py groups (metadata, units, crossings, national, usgs).
Never re-fetch refused sources. To rebuild choose another new directory name.
"""
import argparse
from fractions import Fraction
from hashlib import sha256
from io import BytesIO
import json
import math
import os
from pathlib import Path
import re
import subprocess
import tarfile

import numpy as np
from PIL import Image

import capture
import catalog
import equipment
import explore
import national
import relief

# Nominal ET44AC geometry, metres. Keep distinct configurations explicit.
LOCO = dict(
    pulling_m=(73*12+8.26)*0.0254, truck_base_m=(13*12+2)*0.0254,
    nominal_lb=427500,
    pulling_source="https://www.bst.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf#page=10",
    height_m=193*.0254, width_m=122.8*.0254, wheel_m=43*.0254,
    envelope_source="https://thedieselshop.us/Data%20ET44AC.HTML",
    lhv_btu_per_gal=128488, lhv_source="https://afdc.energy.gov/fuels/equivalency-methodology")
FUEL = {
    "BNSF": ("750","I8","F","J",11), "CSX": ("750","I11","F","K",14),
    "GTC": ("750-P74","H14","C","J",17), "NS": ("750","I19","F","J",22),
    "SOO/KCSR": ("74 S750","K11","G","M",14), "UP": ("750","J6","G","J",9),
}
CENTER = (-118.538469321649,35.2001094636853)
ARCS = [332326,344162,332533]
RISE = 77*.3048
HERE = Path(__file__).parent


def inches(raw):
    value = raw.replace("‘’","″").replace("’’","″").replace("’","′").replace("”","″")
    for sign,part in [("¼","1/4"),("¾","3/4"),("½","1/2")]:
        value = value.replace(sign,part)
    found = re.fullmatch(r"(\d+)′(?:[- ](\d+(?:\.\d+)?(?:[- ]\d+/\d+)?|\d+/\d+)″)?",value)
    if not found or not int(found[1]):
        raise ValueError(f"unknown feet or inches {raw}")
    parts = re.split("[- ]", found[2] or "0")
    tail = sum(Fraction(v) for v in parts)
    if tail >= 12:
        raise ValueError(f"invalid inch part {raw}")
    return float((12*int(found[1])+tail)*Fraction(254,10000))


def fleet(guide):
    models = []
    loco, = (m for m in guide["models"] if m["id"]=="et44ac")
    spec = loco["published"]
    def rating(name,pattern):
        m = re.search(pattern,spec[name])
        if not m:
            raise ValueError(f"ET44AC rating missing {name}")
        return int(m[1].replace(",",""))
    engine = dict(LOCO, source=loco["source"], ratings=spec,
                  hp=rating("Horsepower (Tractive)",r"([\d,]+) HP"),
                  kw=rating("Horsepower (Tractive)",r"([\d,]+) KW"),
                  max_lb=rating("Weight [Max]",r"([\d,]+) lbs"),
                  continuous_kn=rating("CTE (lbf /KN)",r"([\d,]+) KN"),
                  brake_kn=rating("Max. Dyn. Braking",r"([\d,]+) KN"),
                  usable_gal=rating("Useable Fuel",r"([\d,]+) Gal"),
                  gauge_m=rating("Track Gauge",r"(\d+) mm")/1000)
    for m in guide["models"]:
        if not m["dimensions"]:
            continue
        spec = m["published"]
        size = {k: inches(spec[name]) if name in spec else None for k,name in {
            "width":"Width, Extreme", "height":"Height, Extreme", "centers":"Length, Over Truck Centers",
            "diameter":"Tank, Outside Diameter", "barrel":"Tank, Outside Length"}.items()}
        size["length"] = inches(spec[m["dimensions"]["length_basis"]])
        if abs(size["length"]*1000-m["dimensions"]["length_mm"])>.500001:
            raise ValueError(f"conflicting length {m['id']}")
        models.append(dict(m, size=size))
    return engine,models


def fuel_rows(root):
    rows = []
    for name,(sheet,header,label,col,row) in FUEL.items():
        file,digest,member,*_ = equipment.FILES[name]
        member = "2025 Sch 750 Final.xlsx" if member else None
        data = capture.verified(root.parent/"stb"/file,digest)
        cells = dict(equipment.sheets(data,member,[sheet]))[sheet]
        labels = [cells[f"{label}{i}"].strip().lower() for i in range(row,row+4)]
        if (labels!=["freight","passenger","yard switching","total"]
                or cells[header].strip().lower()!="diesel oil (gallons)"):
            raise ValueError(f"Schedule 750 changed {name}")
        refs = [f"{col}{i}" for i in range(row,row+4)]
        values = [int(cells[key]) if key in cells else None for key in refs]
        if values[0] is None or values[2] is None or sum(v for v in values[:3] if v is not None)!=values[3]:
            raise ValueError(f"Schedule 750 does not reconcile {name}")
        rows.append(dict(name=name,source=equipment.UPLOAD+file,sha256=digest,member=member,
                         sheet=sheet,cells=refs,gallons=values))
    return rows


def local_scale(lat):
    # GRS80 radii of curvature at the origin. Short local tangent approximation.
    e2 = 0.00669438002290
    d = 1-e2*math.sin(math.radians(lat))**2
    k = 6378137*math.pi/180
    return np.array([k*math.cos(math.radians(lat))/math.sqrt(d), k*(1-e2)/d**1.5])


def terrain(root):
    row = relief.ledger(root,"usgs")
    data = national.raw(root,row,"n36w119.tif",relief.USGS)
    if row["n36w119.tif"]["sha256"]!="196033e8792d35b5a25659ce9ce5dbb6378c706ccff2c776b544f6ee322d8905":
        raise ValueError("unexpected 3DEP edition")
    # This pinned one-degree tile has six pixels of overlap on each side.
    Image.MAX_IMAGE_PIXELS = 130_000_000
    with Image.open(BytesIO(data)) as img:
        if (img.size!=(10812,10812) or img.mode!="F" or img.tag_v2[34737]!="NAD83|"
                or tuple(img.tag_v2[34735][8:12])!=(1025,0,1,1)):
            raise ValueError("expected NAD83 area pixels")
        west,north = img.tag_v2[33922][3:5]
        dx,dy = img.tag_v2[33550][:2]
        surface = np.asarray(img)
    def read(xy):
        lon,lat = (np.array(CENTER)+xy/local_scale(CENTER[1])).T
        x = (lon-west)/dx-.5
        y = (north-lat)/dy-.5
        return interpolate(surface,x,y)
    return read


def interpolate(surface,x,y):
    if not np.all((x>=0)&(y>=0)&(x<surface.shape[1]-1)&(y<surface.shape[0]-1)):
        raise ValueError("outside tile")
    ix,iy = x.astype(int),y.astype(int)
    result = np.zeros(x.shape)
    for a in range(2):
        for b in range(2):
            cell = surface[iy+b,ix+a]
            if not np.all(np.isfinite(cell)&(cell>-500)&(cell<9000)):
                raise ValueError("void DEM")
            result += cell*(1-abs(x-ix-a))*(1-abs(y-iy-b))
    return result


def corridor(root,guide):
    lonlat = []
    previous = None
    for arc in ARCS:
        feature = guide["tracks"][str(arc)]
        p = feature["properties"]
        line, = feature["geometry"]["coordinates"]
        if p["NET"]!="M" or (lonlat and (previous!=p["FRFRANODE"] or line[0]!=lonlat[-1])):
            raise ValueError("unconnected or non-main route")
        previous = p["TOFRANODE"]
        lonlat.extend(line[bool(lonlat):])
    first,last = [i for i,p in enumerate(lonlat) if tuple(p)==CENTER]
    xy = (np.array(lonlat)-CENTER)*local_scale(CENTER[1])
    station = np.r_[0,np.linalg.norm(np.diff(xy,axis=0),axis=1).cumsum()]
    if np.any(np.diff(station)<=0):
        raise ValueError("duplicate station")
    dem = terrain(root)
    heights = dem(xy)
    grade = RISE/(station[last]-station[first])
    # A single terrain height at the repeated XY cannot represent two rail heights.
    # Illustrative constant grade, anchored to ground at the upper traversal.
    rail = heights[last]+(station-station[last])*grade
    points = np.column_stack((station,xy[:,0],-xy[:,1],rail,heights))
    axis = np.arange(-2100,2101,10)
    mesh = np.column_stack((np.tile(axis,len(axis)),np.repeat(-axis,len(axis))))
    grid = np.rint(dem(mesh)*10).astype(int)
    return dict(center=CENTER, arcs=ARCS, path=points.round(4).tolist(), grade=grade,
                cross=[first,last], rise=RISE, n=len(axis), step=10, dm=grid.tolist(),
                source=relief.USGS, landmark="https://www.parks.ca.gov/ListedResources/Detail/508")


F3D = HERE.resolve().parents[2]/"franken_threed"
F3D_REV = "7298f861450f20679ec6d655b6f1a3f2751f9d96"
THREE = F3D/"upstream/three.js"
# The browser-probe package is a local build product. Identify the actual
# bytes independently of the source checkout, which can advance underneath it.
ASSETS = {
    "out/browser-probe/f3d_runtime.js": "d2934289ed111094b52ee03bb8ba7dcfe915994972685f9a331574a0b6597659",
    "out/browser-probe/f3d_runtime_bg.wasm": "9ac90d21ae86273bbde9f8878c0b7abb2cb88d781d0c1bb7b8964209420defed",
}
ORACLE = {
    "build/three.module.js": "9052042d676cb0fdc1ddfefe193053f34b7ac0513a616fdac4535d49987812ea",
    "build/three.core.js": "9edde002b066a9a05676a6127f67735b62baf399bdea529f2f7e31657da769e6",
    "examples/jsm/controls/OrbitControls.js": "3d79d07ecb686b4e5d93232eedab255331c1beef711e13164eaa1f68655a5f2b",
}


def stage_file(path, data):
    try:
        with path.open("xb") as output:
            output.write(data)
    except FileExistsError:
        if path.is_symlink() or not path.is_file() or path.read_bytes() != data:
            raise ValueError(f"changed renderer input {path}") from None


def renderer_source(root):
    """Keep all transitive renderer imports on one revision despite concurrent edits."""
    dest = Path(os.environ["BUILD_SSD"]).resolve(strict=True)/"franken_railroads"/F3D_REV
    dest.mkdir(parents=True, exist_ok=True)
    data = subprocess.check_output([
        "git", "-C", str(root), "archive", "--format=tar", F3D_REV, "LICENSE",
        "tools/ingest/*.mjs", ":(exclude)*.test.mjs"], timeout=60)
    with tarfile.open(fileobj=BytesIO(data)) as archive:
        for item in archive:
            name = Path(item.name)
            if not item.isfile() or (item.name != "LICENSE" and name.parent != Path("tools/ingest")):
                continue
            stage_file(dest/name.name, archive.extractfile(item).read())
    return dest


def probe_inputs(root):
    """Use both pinned files from one real build, even after a probe upgrade."""
    live = root/"out/browser-probe"
    if live.is_symlink() or not live.is_dir():
        raise FileNotFoundError(live)
    backups = sorted(p for p in live.iterdir() if re.fullmatch(r"previous-[0-9]{8}T[0-9]{6}Z", p.name))
    for folder in [live, *backups]:
        files = [(folder/Path(name).name, digest) for name, digest in ASSETS.items()]
        if (folder.is_symlink() or not folder.is_dir()
                or any(p.is_symlink() or not p.is_file() for p, _ in files)):
            continue
        try:
            return {p.name: capture.verified(p, digest) for p, digest in files}
        except (FileNotFoundError, ValueError):
            continue
    raise ValueError(f"{live}: no complete JS and Wasm pair matches the pinned SHA-256 digests")


def render_flags(three, root=F3D):
    inputs = probe_inputs(root)
    for name, digest in ORACLE.items():
        capture.verified(three/name, digest)
    renderer = renderer_source(root)
    # A concurrent probe build may rotate the live directory between checking
    # it and invoking esbuild. Give the bundler the exact bytes just verified.
    pin = sha256("".join(ASSETS.values()).encode("ascii")).hexdigest()
    package = renderer.parent/("browser-probe-"+pin)
    package.mkdir(exist_ok=True)
    if package.is_symlink():
        raise ValueError(f"unexpected package link {package}")
    for name, data in inputs.items():
        stage_file(package/name, data)
    return ["--bundle", "--format=iife", "--minify", "--loader:.wasm=binary", "--loader:.bin=binary", "--loader:.toml=text",
            "--define:import.meta.url=undefined",
            "--alias:f3d-renderer="+str(renderer/"three_renderer.mjs"),
            "--alias:f3d-package="+str(package),
            "--alias:three="+str(three/"build/three.module.js"),
            "--alias:rail-orbit="+str(three/"examples/jsm/controls/OrbitControls.js")]


def check_work_inputs(root, *, generator=HERE/"through_scenarios.js"):
    """Fail before packaging if the native grid and its source cards diverge."""
    book = json.loads(capture.verified(root/"work-windows.json",
                                       "f2f40a3ea658a6c791e97e4df4fcacb9a0377dcdb8d164817911fcd633be579d"))
    edges = json.loads(capture.verified(root/"work-boundaries.json",
                                        "7d59ce6141a0f60069da94b4378b80431de6a5a5415e78779fd164fc466a39cc"))
    starts = json.loads(capture.verified(root/"work-starts.json",
                                         "a0ce7bacf429a24a258ed669acc0fafb1b71cc3427f01035cb711d675d7e3dc0"))
    freight = json.loads(capture.verified(root/"through-freight.json",
                                           "9fd3be1e12a0e9d6979874d03439844b6e6677c1601b72f88fdb305c6ea20cb8"))
    capture.verified(generator, freight["scenarios"])
    if freight["schema"] != "frr.through-freight/v1" or freight["untilMs"] != 49_200_000:
        raise ValueError("unexpected through freight experiment")
    for key in ("inputs", "xtaskSha256"):
        if freight[key] != book[key]:
            raise ValueError("through freight and incoming grid differ on "+key)
    if freight["blocks"].keys() != book["blocks"].keys() or book["blocks"].keys() != starts["blocks"].keys():
        raise ValueError("operating territories differ")
    for site, block in freight["blocks"].items():
        if (block["work"] != book["blocks"][site]["sha256"] or
                block["minutes"] != starts["blocks"][site]["sha256"]):
            raise ValueError("different incoming movement evidence for "+site)
    for key in ("inputs", "xtaskSha256", "crewSha256"):
        if not edges[key] == starts[key] == book[key]:
            raise ValueError("work experiments differ on "+key)
    for card in ("retimed-freight", "replay-equipment", "power-pool", "replay-fuel", "replay-crews", "replay-crew-pay"):
        capture.verified(root/(card+".json"), book["inputs"][card])


def bundle(three):
    check_work_inputs(HERE.parent.parent/"fixtures/shortline")
    built = subprocess.check_output(["esbuild", str(HERE/"twin.js"), *render_flags(three)], timeout=90)
    notices = [subprocess.check_output(["git", "-C", str(F3D), "show", F3D_REV+":LICENSE"], timeout=30),
               (three/"LICENSE").read_bytes()]
    return b"/*\n"+b"\n".join(notices)+b"\n*/\n"+built


def render(folder, three):
    root = folder.parent
    layers = capture.decode((folder/"layers.json").read_bytes(),folder)
    guide = relief.guide(root)
    loco,models = fleet(guide)
    route = corridor(root,guide)
    payload = dict(route=route,engine=loco,models=models,fuel=fuel_rows(root),**layers)
    page = (HERE/"twin.html").read_text().replace("__DATA__",explore.compact(payload).replace("<","\\u003c"))
    script = bundle(three)
    for name,data in [("corridor.json",explore.compact(route).encode()),("studio.js",script),("index.html",page.encode())]:
        with (folder/name).open("xb") as f:
            f.write(data)
    print(folder/"index.html",len(models),"rated models",len(route["path"]),"vertices")


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder",type=capture.external)
    parser.add_argument("--three",type=Path,default=THREE)
    args = parser.parse_args()
    render(args.folder,args.three.resolve())
