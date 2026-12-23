/**
 * The ground under any US line, read from public tiles in the browser:
 * - heights: the AWS Open Data terrain tiles (Terrarium encoding), whose US source is the USGS 3D Elevation
 *   Program, about 10 m apart (https://registry.opendata.aws/terrain-tiles/);
 * - colour: USGS orthoimagery from The National Map (public domain, https://basemap.nationalmap.gov/).
 * Both are Web Mercator tiles. Nothing here is drawn; this only fetches, decodes and samples.
 */
import { tileLonLat, tileXY } from "./geo";

export const HEIGHTS = (z: number, x: number, y: number) => `https://s3.amazonaws.com/elevation-tiles-prod/terrarium/${z}/${x}/${y}.png`;
export const PHOTOS = (z: number, x: number, y: number) => `https://basemap.nationalmap.gov/arcgis/rest/services/USGSImageryOnly/MapServer/tile/${z}/${y}/${x}`;
/** The finest heights the terrain tiles hold for the US, and the finest photos the imagery service has. */
export const HEIGHT_ZOOM = 14;
export const PHOTO_ZOOM = 16;

/** Few requests at a time, nearest first, so the ground under the train comes before the horizon. */
class Queue {
  private waiting: { run: () => Promise<void>; rank: number }[] = [];
  private busy = 0;
  constructor(private most: number) {}
  add<T>(rank: number, job: () => Promise<T>): Promise<T> {
    return new Promise((resolve, reject) => {
      this.waiting.push({ rank, run: () => job().then(resolve, reject) });
      this.pump();
    });
  }
  private pump() {
    while (this.busy < this.most && this.waiting.length) {
      this.waiting.sort((a, b) => b.rank - a.rank);
      const next = this.waiting.pop()!;
      this.busy++;
      next.run().finally(() => {
        this.busy--;
        this.pump();
      });
    }
  }
}
// One queue per service: they are different hosts, each with its own connections.
const heightQueue = new Queue(8), photoQueue = new Queue(8);

/** Tiles asked for, got and missing, by service: shown when something is missing, and read by the page tests. */
export const tileCount = { heights: { asked: 0, got: 0, missing: 0 }, photos: { asked: 0, got: 0, missing: 0 }, why: "" };
async function picture(url: string, count: { asked: number; got: number; missing: number }, signal?: AbortSignal) {
  count.asked++;
  try {
    const answer = await fetch(url, { signal, mode: "cors" });
    if (!answer.ok) throw Error(`HTTP ${answer.status}`);
    const bitmap = await createImageBitmap(await answer.blob());
    count.got++;
    return bitmap;
  } catch (e) {
    count.missing++;
    if (!tileCount.why) tileCount.why = `${url}: ${(e as Error)?.message ?? e}`;
    throw e;
  }
}

/** Heights in metres for one tile, 256 by 256, or null where the service has none (open sea, outside the US). */
const heightCache = new Map<string, Promise<Float32Array | null>>();
export function heightTile(z: number, x: number, y: number, rank = 0): Promise<Float32Array | null> {
  const key = `${z}/${x}/${y}`;
  let p = heightCache.get(key);
  if (!p) {
    p = heightQueue
      .add(rank, () => picture(HEIGHTS(z, x, y), tileCount.heights))
      .then((bitmap) => {
        const c = new OffscreenCanvas(256, 256), g = c.getContext("2d", { willReadFrequently: true })!;
        g.drawImage(bitmap, 0, 0);
        bitmap.close();
        const px = g.getImageData(0, 0, 256, 256).data, out = new Float32Array(256 * 256);
        for (let i = 0; i < out.length; i++) out[i] = px[i * 4]! * 256 + px[i * 4 + 1]! + px[i * 4 + 2]! / 256 - 32768;
        return out;
      })
      .catch(() => null);
    heightCache.set(key, p);
  }
  return p;
}

/** A photo tile as a bitmap, or null. */
const photoCache = new Map<string, Promise<ImageBitmap | null>>();
export function photoTile(z: number, x: number, y: number, rank = 0): Promise<ImageBitmap | null> {
  const key = `${z}/${x}/${y}`;
  let p = photoCache.get(key);
  if (!p) {
    p = photoQueue.add(rank, () => picture(PHOTOS(z, x, y), tileCount.photos)).catch(() => null);
    photoCache.set(key, p);
  }
  return p;
}

/**
 * Heights over an area, fetched once and then sampled anywhere inside it. Samples between tile pixels are
 * bilinear; pixels on a tile's edge read the next tile, so there are no seams.
 */
export class Heights {
  private tiles = new Map<string, Float32Array | null>();
  constructor(readonly z = HEIGHT_ZOOM) {}
  /** Fetches every tile under a box of longitudes and latitudes. */
  async cover(w: number, s: number, e: number, n: number, rank = 0) {
    const [x0, y0] = tileXY(w, n, this.z), [x1, y1] = tileXY(e, s, this.z);
    const jobs: Promise<void>[] = [];
    for (let x = Math.floor(x0); x <= Math.floor(x1); x++)
      for (let y = Math.floor(y0); y <= Math.floor(y1); y++) {
        const key = `${x}/${y}`;
        if (this.tiles.has(key)) continue;
        jobs.push(heightTile(this.z, x, y, rank).then((t) => void this.tiles.set(key, t)));
      }
    await Promise.all(jobs);
  }
  /** Fetches the tiles within `margin` metres of each point, nearest the first point first. */
  async coverPoints(points: [number, number][], margin: number) {
    const jobs: Promise<void>[] = [];
    points.forEach(([lon, lat], i) => {
      const dLat = margin / 111_000, dLon = margin / (111_000 * Math.cos((lat * Math.PI) / 180));
      const [x0, y0] = tileXY(lon - dLon, lat + dLat, this.z), [x1, y1] = tileXY(lon + dLon, lat - dLat, this.z);
      for (let x = Math.floor(x0); x <= Math.floor(x1); x++)
        for (let y = Math.floor(y0); y <= Math.floor(y1); y++) {
          const key = `${x}/${y}`;
          if (this.tiles.has(key)) continue;
          this.tiles.set(key, null);
          jobs.push(heightTile(this.z, x, y, i).then((t) => void this.tiles.set(key, t)));
        }
    });
    await Promise.all(jobs);
  }
  has(lon: number, lat: number) {
    const [tx, ty] = tileXY(lon, lat, this.z);
    return this.tiles.has(`${Math.floor(tx)}/${Math.floor(ty)}`);
  }
  private pixel(px: number, py: number) {
    const tx = Math.floor(px / 256), ty = Math.floor(py / 256);
    const t = this.tiles.get(`${tx}/${ty}`);
    if (!t) return NaN;
    return t[(py - ty * 256) * 256 + (px - tx * 256)]!;
  }
  /** Height in metres above sea level, or NaN where no tile is loaded. */
  at(lon: number, lat: number) {
    const [tx, ty] = tileXY(lon, lat, this.z);
    const fx = tx * 256 - 0.5, fy = ty * 256 - 0.5;
    const ix = Math.floor(fx), iy = Math.floor(fy), u = fx - ix, v = fy - iy;
    const a = this.pixel(ix, iy), b = this.pixel(ix + 1, iy), c = this.pixel(ix, iy + 1), d = this.pixel(ix + 1, iy + 1);
    return (a * (1 - u) + b * u) * (1 - v) + (c * (1 - u) + d * u) * v;
  }
}

/** The photo tiles under a box, drawn into one canvas, and where the box's corners fall on it (0 to 1). */
export async function photoPatch(w: number, s: number, e: number, n: number, z: number, rank = 0, signal?: AbortSignal) {
  const [x0, y0] = tileXY(w, n, z), [x1, y1] = tileXY(e, s, z);
  const tx0 = Math.floor(x0), ty0 = Math.floor(y0), tx1 = Math.floor(x1), ty1 = Math.floor(y1);
  const cols = tx1 - tx0 + 1, rows = ty1 - ty0 + 1;
  const canvas = new OffscreenCanvas(cols * 256, rows * 256), g = canvas.getContext("2d")!;
  let any = false;
  await Promise.all(
    Array.from({ length: cols * rows }, async (_, i) => {
      const x = tx0 + (i % cols), y = ty0 + Math.floor(i / cols);
      const bitmap = await photoTile(z, x, y, rank);
      if (signal?.aborted || !bitmap) return;
      g.drawImage(bitmap, (x - tx0) * 256, (y - ty0) * 256);
      any = true;
    }),
  );
  /** Where a longitude and latitude fall on the canvas, 0 to 1 across and down. */
  const uv = (lon: number, lat: number): [number, number] => {
    const [x, y] = tileXY(lon, lat, z);
    return [(x - tx0) / cols, (y - ty0) / rows];
  };
  return { canvas: any ? canvas : null, uv, corner: tileLonLat(tx0, ty0, z) };
}
