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

/** Only complete, successfully decoded tiles can outlive a ride. A refused request is never retried. */
const refused = new Set<string>();
const blocked = new Set<string>();
export class TileBank<T> {
  private readonly values = new Map<string, T>();
  constructor(private capacity: number, readonly read: (url: string, signal: AbortSignal) => Promise<T>) {}
  get(url: string) {
    const value = this.values.get(url);
    if (value !== undefined) this.keep(url, value);
    return value;
  }
  keep(url: string, value: T) {
    this.values.delete(url);
    this.values.set(url, value);
    if (this.values.size > this.capacity) this.values.delete(this.values.keys().next().value!);
  }
}

/** Queues belong to this view. No previous ride can occupy a slot, even during image decoding. */
export class TileLayer<T> {
  readonly count = { asked: 0, got: 0, cached: 0, pending: 0, missing: 0, cancelled: 0 };
  private waiting: { rank: number; start: () => void }[] = [];
  private open = new Map<string, (value: T | null) => void>();
  private active = new Map<string, Promise<T | null>>();
  private failed = new Set<string>();
  private busy = 0;
  constructor(private bank: TileBank<T>, readonly signal: AbortSignal, private limit = 6) {
    signal.addEventListener("abort", () => {
      this.waiting.length = 0;
      for (const finish of this.open.values()) finish(null);
    }, { once: true });
  }
  get(url: string, rank = 0): Promise<T | null> {
    if (this.signal.aborted || this.failed.has(url)) return Promise.resolve(null);
    const job = this.active.get(url);
    if (job) return job;
    const cached = this.bank.get(url);
    if (cached !== undefined) {
      this.count.cached++;
      return Promise.resolve(cached);
    }
    const pending = new Promise<T | null>((resolve) => {
      this.count.pending++;
      this.open.set(url, (value) => {
        this.open.delete(url);
        this.active.delete(url);
        this.count.pending--;
        if (this.signal.aborted) this.count.cancelled++;
        else if (value === null) {
          this.failed.add(url);
          this.count.missing++;
        } else {
          this.bank.keep(url, value);
          this.count.got++;
        }
        resolve(value);
      });
    });
    this.active.set(url, pending);
    this.waiting.push({ rank, start: () => void this.run(url) });
    this.pump();
    return pending;
  }
  private async run(url: string) {
    this.busy++;
    let value: T | null = null;
    try {
      this.count.asked++;
      value = await this.bank.read(url, this.signal);
    } catch {
      // A fresh ride can recover a transport or decode failure. An explicit refusal is kept below.
    } finally {
      this.open.get(url)?.(value);
      this.busy--;
      this.pump();
    }
  }
  private pump() {
    if (this.busy >= this.limit || !this.waiting.length || this.signal.aborted) return;
    this.waiting.sort((a, b) => a.rank - b.rank);
    this.waiting.shift()!.start();
  }
}

async function picture(url: string, signal: AbortSignal, raw: boolean) {
  const origin = new URL(url).origin;
  if (blocked.has(origin) || refused.has(url)) throw Error("Tile unavailable");
  const response = await fetch(url, { signal: AbortSignal.any([signal, AbortSignal.timeout(8500)]), mode: "cors", credentials: "omit", referrerPolicy: "no-referrer" });
  if (!response.ok) {
    if (response.status >= 400 && response.status < 500) refused.add(url);
    if ([401, 403, 429, 451].includes(response.status)) blocked.add(origin);
    throw Error(`Tile HTTP ${response.status}`);
  }
  const blob = await response.blob();
  signal.throwIfAborted();
  const bitmap = await createImageBitmap(blob, raw ? { colorSpaceConversion: "none", premultiplyAlpha: "none" } : {});
  try {
    signal.throwIfAborted();
    if (bitmap.width !== 256 || bitmap.height !== 256) throw Error("Unexpected tile dimensions");
    const canvas = new OffscreenCanvas(256, 256);
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    context.drawImage(bitmap, 0, 0);
    return context;
  } finally {
    bitmap.close();
  }
}

export function terrarium(bytes: Uint8ClampedArray) {
  if (bytes.length !== 256 * 256 * 4) throw Error("Invalid elevation image");
  const out = new Float32Array(256 * 256);
  let valid = false;
  for (let i = 0; i < out.length; i++) {
    if (bytes[4 * i + 3] !== 255) out[i] = NaN;
    else {
      valid = true;
      out[i] = bytes[4 * i]! * 256 + bytes[4 * i + 1]! + bytes[4 * i + 2]! / 256 - 32768;
    }
  }
  if (!valid) throw Error("Empty elevation image");
  return out;
}
const elevations = new TileBank<Float32Array>(128, async (url, signal) => {
  const g = await picture(url, signal, true);
  return terrarium(g.getImageData(0, 0, 256, 256).data);
});
const images = new TileBank<OffscreenCanvas>(128, async (url, signal) => {
  const g = await picture(url, signal, false);
  if (!g.getImageData(0, 0, 256, 256).data.some((v, i) => (i & 3) === 3 && v !== 0)) throw Error("Empty photo");
  return g.canvas;
});

export class RideTiles {
  readonly heights: TileLayer<Float32Array>;
  readonly photos: TileLayer<OffscreenCanvas>;
  constructor(readonly signal: AbortSignal) {
    this.heights = new TileLayer(elevations, signal);
    this.photos = new TileLayer(images, signal);
  }
  get counts() {
    return { heights: this.heights.count, photos: this.photos.count };
  }
}
/**
 * Heights over an area, fetched once and then sampled anywhere inside it. Samples between tile pixels are
 * bilinear; pixels on a tile's edge read the next tile, so there are no seams.
 */
export class Heights {
  private tiles = new Map<string, Float32Array | null>();
  private decoded = 0;
  private loading = new Map<string, Promise<void>>();
  constructor(readonly layer: TileLayer<Float32Array>, readonly z = HEIGHT_ZOOM) {}
  /** Include the half pixel beyond the edge needed by bilinear interpolation. A simultaneous
   * request for a neighbor waits for its actual decode, including on the failure path. */
  async cover(w: number, s: number, e: number, n: number, rank = 0) {
    const [x0, y0] = tileXY(w, n, this.z), [x1, y1] = tileXY(e, s, this.z);
    const jobs: Promise<void>[] = [];
    for (let x = Math.floor(x0 - 0.5 / 256); x <= Math.floor(x1 + 0.5 / 256); x++)
      for (let y = Math.floor(y0 - 0.5 / 256); y <= Math.floor(y1 + 0.5 / 256); y++) {
        const key = `${x}/${y}`;
        if (this.tiles.has(key)) continue;
        let job = this.loading.get(key);
        if (!job) {
          job = this.layer.get(HEIGHTS(this.z, x, y), rank).then((tile) => {
            this.loading.delete(key);
            if (!this.layer.signal.aborted) {
              this.tiles.set(key, tile);
              if (tile) this.decoded++;
            }
          });
          this.loading.set(key, job);
        }
        jobs.push(job);
      }
    await Promise.all(jobs);
  }
  async coverPoints(points: [number, number][], margin: number) {
    await Promise.all(points.map(([lon, lat], i) => {
      const dLat = margin / 111_000, dLon = dLat / Math.cos((lat * Math.PI) / 180);
      return this.cover(lon - dLon, lat - dLat, lon + dLon, lat + dLat, i / points.length - 2);
    }));
  }
  private pixel(px: number, py: number) {
    const tx = Math.floor(px / 256), ty = Math.floor(py / 256);
    const t = this.tiles.get(`${tx}/${ty}`);
    if (!t) return NaN;
    return t[(py - ty * 256) * 256 + (px - tx * 256)]!;
  }
  /** Height in metres above sea level, or NaN where no tile is loaded. */
  at(lon: number, lat: number) {
    if (!this.decoded) return NaN;
    const [tx, ty] = tileXY(lon, lat, this.z);
    const fx = tx * 256 - 0.5, fy = ty * 256 - 0.5;
    const ix = Math.floor(fx), iy = Math.floor(fy), u = fx - ix, v = fy - iy;
    const a = this.pixel(ix, iy), b = this.pixel(ix + 1, iy), c = this.pixel(ix, iy + 1), d = this.pixel(ix + 1, iy + 1);
    const mix = (x: number, y: number, t: number) => t === 0 ? x : t === 1 ? y : x * (1 - t) + y * t;
    return mix(mix(a, b, u), mix(c, d, u), v);
  }
}

/** The photo tiles under a box, drawn into one canvas, and where the box's corners fall on it (0 to 1). */
export async function photoPatch(layer: TileLayer<OffscreenCanvas>, w: number, s: number, e: number, n: number, z: number, rank = 0) {
  const [x0, y0] = tileXY(w, n, z), [x1, y1] = tileXY(e, s, z);
  const tx0 = Math.floor(x0), ty0 = Math.floor(y0), tx1 = Math.floor(x1), ty1 = Math.floor(y1);
  const cols = tx1 - tx0 + 1, rows = ty1 - ty0 + 1;
  let canvas: OffscreenCanvas | null = null;
  const loaded = new Set<number>();
  await Promise.all(
    Array.from({ length: cols * rows }, async (_, i) => {
      const x = tx0 + (i % cols), y = ty0 + Math.floor(i / cols);
      const bitmap = await layer.get(PHOTOS(z, x, y), rank);
      if (layer.signal.aborted || !bitmap) return;
      canvas ??= new OffscreenCanvas(cols * 256, rows * 256);
      canvas.getContext("2d")!.drawImage(bitmap, (x - tx0) * 256, (y - ty0) * 256);
      loaded.add(i);
    }),
  );
  /** Where a longitude and latitude fall on the canvas, 0 to 1 across and down. */
  const uv = (lon: number, lat: number): [number, number] => {
    const [x, y] = tileXY(lon, lat, z);
    return [(x - tx0) / cols, (y - ty0) / rows];
  };
  const covers = (lon: number, lat: number) => {
    const [x, y] = tileXY(lon, lat, z);
    return x >= tx0 && x < tx1 + 1 && y >= ty0 && y < ty1 + 1 && loaded.has((Math.floor(y) - ty0) * cols + Math.floor(x) - tx0);
  };
  return { canvas: canvas as OffscreenCanvas | null, uv, covers, loaded: loaded.size, total: cols * rows, corner: tileLonLat(tx0, ty0, z) };
}
