"""Draws media/network.webp from the project's local rail atlas.

Every line is a link in the FRA/BTS North American Rail Network, read from the
SQLite atlas that tools/public_rail/explore.py builds. Nothing is snapped,
simplified by hand or added. Usage:

    python3 web/scripts/network_map.py <rail.sqlite> <output directory>
"""
import json
import math
import sqlite3
import sys

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

database, out = sys.argv[1], sys.argv[2]
rows = sqlite3.connect(f"file:{database}?mode=ro", uri=True)

# Albers equal-area conic for the contiguous states.
P1, P2, P0, L0 = (math.radians(d) for d in (29.5, 45.5, 37.5, -96.0))
N = (math.sin(P1) + math.sin(P2)) / 2
C = math.cos(P1) ** 2 + 2 * N * math.sin(P1)
R0 = math.sqrt(C - 2 * N * math.sin(P0)) / N


def albers(points):
    """Projects an array of longitude, latitude rows in one step."""
    r = np.sqrt(C - 2 * N * np.sin(np.radians(points[:, 1]))) / N
    t = N * (np.radians(points[:, 0]) - L0)
    return r * np.sin(t), R0 - r * np.cos(t)


W, H, SS = 2000, 1240, 2
west, east, south, north = -0.375, 0.365, -0.215, 0.243
k = min(W * SS / (east - west), H * SS / (north - south))
ox = (W * SS - k * (east - west)) / 2
oy = (H * SS - k * (north - south)) / 2

main = Image.new("L", (W * SS, H * SS))
other = Image.new("L", (W * SS, H * SS))
pens = {True: ImageDraw.Draw(main), False: ImageDraw.Draw(other)}
nets, sizes, flat = [], [], []
count = 0
for net, paths in rows.execute("SELECT net, paths FROM lines"):
    count += 1
    for path in json.loads(paths):
        nets.append(net == "M")
        sizes.append(len(path))
        flat.extend(p[0] for p in path)
        flat.extend(p[1] for p in path)
flat = np.array(flat)
start = 0
for mainline, size in zip(nets, sizes):
    x, y = albers(np.column_stack((flat[start : start + size], flat[start + size : start + 2 * size])))
    start += 2 * size
    x, y = ox + (x - west) * k, oy + (north - y) * k
    if size < 2 or x.max() < 0 or x.min() > W * SS or y.max() < 0 or y.min() > H * SS:
        continue
    # A vertex that moves the pen less than a pixel changes nothing on the picture.
    if size > 3:
        cell = np.rint(x) * 1e5 + np.rint(y)
        keep = np.append(True, cell[1:] != cell[:-1])
        keep[-1] = True
        x, y = x[keep], y[keep]
    pens[mainline].line(np.column_stack((x, y)).ravel().tolist(), fill=255, width=3 if mainline else 2)

main = main.resize((W, H), Image.LANCZOS)
other = other.resize((W, H), Image.LANCZOS)


def ink(mask, colour, gain):
    layer = Image.new("RGB", (W, H), colour)
    return Image.composite(layer, Image.new("RGB", (W, H)), mask.point(lambda v: min(255, int(v * gain))))


picture = ink(other, (150, 84, 58), 0.75)
picture = ImageChops.screen(picture, ink(main.filter(ImageFilter.GaussianBlur(7)), (255, 96, 44), 1.1))
picture = ImageChops.screen(picture, ink(main, (255, 176, 110), 1.0))
alpha = picture.convert("L").point(lambda v: min(255, int(v * 2.4)))
picture.putalpha(alpha)
for name, width in (("network", 1700), ("network-900", 900)):
    size = (width, round(H * width / W))
    picture.resize(size, Image.LANCZOS).save(f"{out}/{name}.webp", quality=74, method=6)
print(json.dumps({"links": count}))
