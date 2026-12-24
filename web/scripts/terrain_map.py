"""Shade the route tiles in the same Albers map metres as the link and train layers."""

import io
import math

import numpy as np
from PIL import Image, ImageFilter

from terrain_inventory import geographic, grid, require, sha

# One texel is 1.6 km across on the map. The national layer fades when zoomed in.
WIDTH, HEIGHT, M = 3584, 2240, 1600
WEST, NORTH = -WIDTH * M / 2, 3_225_600
BLOCK = 128


def sample_mosaic(field, u, v):
    """Bilinear interpolation through pixel centres. All four samples must exist."""
    x, y = np.floor(u).astype(int), np.floor(v).astype(int)
    s, t = u - x, v - y
    inside = (x >= 0) & (x+1 < field.shape[1]) & (y >= 0) & (y+1 < field.shape[0])
    x, y = np.where(inside, x, 0), np.where(inside, y, 0)
    a = field[y, x] * (1-s) + field[y, x+1] * s
    b = field[y+1, x] * (1-s) + field[y+1, x+1] * s
    return np.where(inside, a * (1-t) + b * t, np.nan)


def project(field, origin_x, origin_y):
    """Work one strip at a time. North is up in the texture and the WebGL map."""
    out = np.empty((HEIGHT, WIDTH), np.float32)
    x = WEST + (np.arange(WIDTH) + 0.5) * M
    for start in range(0, HEIGHT, 32):
        y = NORTH - (np.arange(start, min(HEIGHT, start+32))[:, None] + 0.5) * M
        u, v = grid(*geographic(x, y), 8)
        out[start:start+32] = sample_mosaic(field, (u-origin_x)*BLOCK - .5, (v-origin_y)*BLOCK - .5)
    return out


def illumination(z):
    """Light from the northwest. Emphasize slope on the overview only."""
    south, east = np.gradient(z, M/8)
    lambert = (.62 + .55 * (south + east)) / np.sqrt(1 + east**2 + south**2)
    tone = .33 + .11 * np.clip(z / 2400, 0, 1) + .58 * (lambert - .62)
    return np.clip(tone, .04, 1)


def shaded_map(dest, sources, unpack):
    records = []
    for name, source in sources.items():
        if not name.startswith("dem-8-") or not source.get("file"):
            continue
        _, _, x, y = name.removesuffix(".tif").split("-")
        records.append((int(x), int(y), source))
    require(records, "no regional elevations")
    xs, ys, _ = zip(*records)
    x0, y0 = min(xs), min(ys)
    field = np.full(((max(ys)-y0+1)*BLOCK, (max(xs)-x0+1)*BLOCK), np.nan, np.float32)
    for x, y, source in records:
        tile = unpack((dest / source["file"]).read_bytes(), dict(z=8, x=x, y=y))
        strip = tile.reshape(BLOCK, 4, BLOCK, 4)
        count = np.isfinite(strip).sum(axis=(1, 3))
        mean = np.nansum(strip, axis=(1, 3)) / np.maximum(1, count)
        row, col = (y - y0)*BLOCK, (x - x0)*BLOCK
        field[row:row+BLOCK, col:col+BLOCK] = np.where(count >= 8, mean, np.nan)
    z = project(field, x0, y0)
    del field
    # Blur only the coverage edge. Avoid showing square corners as landforms.
    mask = Image.fromarray(np.isfinite(z).astype(np.uint8) * 255)
    opacity = np.asarray(mask.filter(ImageFilter.GaussianBlur(30)), dtype=np.float32) / 255
    feather = np.clip((opacity - .48) * 2.05, 0, 1)
    pixels = np.rint(255 * np.nan_to_num(illumination(z)) * feather).astype(np.uint8)
    buf = io.BytesIO()
    Image.fromarray(pixels).save(buf, format="PNG")
    data = buf.getvalue()
    with (dest / "hills.png").open("xb") as out:
        out.write(data)
    return dict(file="hills.png", sha256=sha(data), west=WEST, north=NORTH,
                width=WIDTH*M, height=HEIGHT*M)
