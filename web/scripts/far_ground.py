"""Cuts the mountains around the line, for the 3D stage's horizon, out of the archived USGS heights.

    python3 web/scripts/far_ground.py /Volumes/USBNVME16TB/franken_railroads/public-2026-12-20/terrain

Writes data/stage/far.bin: a one-line JSON header (west and north edges, step and size in metres, in the
route's own east and south), then gzipped heights. Each height is the average over its 100 m cell, in
whole metres, kept as its change from its neighbours, low bytes first and then high bytes.
"""
import gzip
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]/"tools/public_rail"))
import twin  # noqa: E402

STEP, FINE = 100, 5
# The archived tile covers longitudes -119 to -118 and latitudes 35 to 36.
WEST, EAST, NORTH, SOUTH = -41900, 48900, -48000, 22100


def main(root):
    dem = twin.terrain(root)
    x, z = np.arange(WEST, EAST+1, STEP), np.arange(NORTH, SOUTH+1, STEP)
    offsets = (np.arange(FINE)-(FINE-1)/2)*STEP/FINE
    total = np.zeros((len(z), len(x)))
    for a in offsets:
        for b in offsets:
            u, v = np.meshgrid(x+a, z+b)
            total += dem(np.column_stack((u.ravel(), -v.ravel()))).reshape(u.shape)
    heights = np.rint(total/FINE**2)
    if not np.all(np.isfinite(heights)) or heights.min() < -100 or heights.max() > 4500:
        raise ValueError(f"unexpected heights {heights.min()} to {heights.max()}")
    h = heights.astype(np.int32)
    guess = np.zeros_like(h)
    guess[0, 1:], guess[1:, 0] = h[0, :-1], h[:-1, 0]
    guess[1:, 1:] = h[1:, :-1]+h[:-1, 1:]-h[:-1, :-1]
    e = h-guess
    code = ((e << 1) ^ (e >> 31)).astype(np.uint16).ravel()
    body = gzip.compress((code & 255).astype(np.uint8).tobytes()+(code >> 8).astype(np.uint8).tobytes(), 9, mtime=0)
    head = json.dumps(dict(west=WEST, north=NORTH, step=STEP, wide=len(x), high=len(z)))+"\n"
    out = HERE.parent/"data/stage/far.bin"
    out.write_bytes(head.encode()+body)
    print(f"{len(x)} by {len(z)} heights from {h.min()} to {h.max()} m in {out.stat().st_size/1024:.0f} KB")


main(Path(sys.argv[1]))
