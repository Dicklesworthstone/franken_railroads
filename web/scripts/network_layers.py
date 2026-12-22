"""Draws one transparent layer of the US rail map for each large railroad, plus everybody else.

    python3 web/scripts/network_layers.py <links.pickle> <output directory>

The pickle holds (net, miles, owner, state, first rights holder, paths) for every US link in the atlas that
tools/public_rail/explore.py builds. A layer is white ink on transparency; the page tints it. The miles are
the sum of the published lengths of main-network links with that owner code.
"""
import json
import math
import pickle
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

P1, P2, P0, L0 = (math.radians(d) for d in (29.5, 45.5, 37.5, -96.0))
N = (math.sin(P1) + math.sin(P2)) / 2
C = math.cos(P1) ** 2 + 2 * N * math.sin(P1)
R0 = math.sqrt(C - 2 * N * math.sin(P0)) / N
W, H, SS = 1800, 1116, 2
WEST, EAST, SOUTH, NORTH = -0.375, 0.365, -0.215, 0.243
K = min(W * SS / (EAST - WEST), H * SS / (NORTH - SOUTH))
OX = (W * SS - K * (EAST - WEST)) / 2
OY = (H * SS - K * (NORTH - SOUTH)) / 2
BIG = ["UP", "BNSF", "CSXT", "NS", "CPKC", "CN"]


def pixels(points):
    p = np.array(points)
    r = np.sqrt(C - 2 * N * np.sin(np.radians(p[:, 1]))) / N
    t = N * (np.radians(p[:, 0]) - L0)
    x, y = r * np.sin(t), R0 - r * np.cos(t)
    return OX + (x - WEST) * K, OY + (NORTH - y) * K


def draw(job):
    name, links, out = job
    sheet = Image.new("L", (W * SS, H * SS))
    pen = ImageDraw.Draw(sheet)
    for main, paths in links:
        for path in paths:
            if len(path) < 2:
                continue
            x, y = pixels(path)
            pen.line(np.column_stack((x, y)).ravel().tolist(), fill=255 if main else 105, width=(4 if name != "other" else 3) if main else 2)
    small = sheet.resize((W, H), Image.LANCZOS)
    halo = small.filter(ImageFilter.GaussianBlur(5)).point(lambda v: int(v * 0.5))
    alpha = Image.fromarray(np.maximum(np.array(small.point(lambda v: min(255, int(v * 1.35)))), np.array(halo)))
    for suffix, width in (("", W), ("-900", 900)):
        size = (width, round(H * width / W))
        mask = alpha.resize(size, Image.LANCZOS)
        layer = Image.new("RGBA", size, (255, 255, 255, 0))
        layer.putalpha(mask)
        layer.save(f"{out}/net-{name.lower()}{suffix}.webp", quality=60, alpha_quality=62, method=5)
    return name


def run():
    rows = pickle.load(open(sys.argv[1], "rb"))
    out = sys.argv[2]
    groups = {name: [] for name in [*BIG, "other"]}
    miles = dict.fromkeys(groups, 0.0)
    for net, length, owner, _state, _rights, paths in rows:
        name = owner if owner in BIG else "other"
        groups[name].append((net == "M", paths))
        if net == "M":
            miles[name] += length or 0
    with ProcessPoolExecutor(4) as pool:
        for name in pool.map(draw, [(n, g, out) for n, g in groups.items()]):
            print("drew", name, len(groups[name]), "links", round(miles[name]), "main miles")
    print(json.dumps({k: round(v) for k, v in miles.items()}), "total", round(sum(miles.values())))


if __name__ == "__main__":
    run()
