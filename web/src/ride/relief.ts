/** First-party elevation and aerial tiles. The public-source coordinates and
 * checksums are bound at build time, so a stale response cannot move a ridge. */
import { tileXY } from "./geo";
import { TileBank, TileLayer } from "./tiles";

export interface Stop {
  id: string;
  label: string;
  road: string;
  link: number;
  fraction: number;
  lat: number;
  lon: number;
}
export interface Overview {
  west: number;
  north: number;
  width: number;
  height: number;
  sha256: string;
}
export interface ReliefIndex {
  base: string;
  tiles: Record<string, string>;
  stops: Stop[];
  overview: Overview;
}
export interface Asset { url: string; sha256: string }

export async function verified(file: Asset, signal: AbortSignal) {
  const r = await fetch(file.url, {
    signal: AbortSignal.any([signal, AbortSignal.timeout(8000)]),
    priority: file.url.endsWith(".jpg") ? "low" : "auto",
  });
  if (!r.ok) throw Error(`${file.url} HTTP ${r.status}`);
  const bytes = await r.arrayBuffer();
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  signal.throwIfAborted();
  if (Array.from(digest, (b) => b.toString(16).padStart(2, "0")).join("") !== file.sha256)
    throw Error(`Wrong bytes for ${file.url}`);
  return bytes;
}

export async function inflate(data: ArrayBuffer) {
  const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Response(stream).arrayBuffer();
}

const N = 512;
export function decodeRelief(bytes: ArrayBuffer, z: number, x: number, y: number) {
  const data = new Uint8Array(bytes), view = new DataView(bytes), units = data[9];
  if (bytes.byteLength !== 16 + 2 * N * N || new TextDecoder().decode(data.subarray(0, 8)) !== "FRRDEM1\0" ||
      data[8] !== z || view.getUint16(10, true) !== x || view.getUint16(12, true) !== y ||
      (units !== 1 && units !== 16)) throw Error("Wrong elevation grid");
  const base = view.getInt16(14, true);
  const heights = new Float32Array(N * N);
  // Inverse of the two modular differences in terrain_pack.py. Accumulate the
  // row into the unmasked previous row, including the two reserved codes.
  const previous = new Int16Array(N);
  let i = 0;
  for (let row = 0; row < N; row++) {
    let sum = 0;
    for (let col = 0; col < N; col++, i++) {
      const zig = data[16 + i]! | (data[16 + i + N * N]! << 8);
      sum += (zig >>> 1) ^ -(zig & 1);
      previous[col] = previous[col]! + sum;
      const code = previous[col]!;
      heights[i] = code <= -32767 ? NaN : base + code / units;
    }
  }
  return heights;
}

const id = (x: number, y: number) => x * 65536 + y;
const mix = (a: number, b: number, t: number) => t === 0 ? a : t === 1 ? b : a + t * (b - a);

/** Web Mercator fractions, independent of level. Adjacent pixels may belong to
 * four separate files. Never interpolate over a hole or duplicate edge pixels. */
export class Grid {
  readonly tiles = new Map<number, Float32Array>();
  constructor(readonly z: number) {}
  set(x: number, y: number, values: Float32Array) {
    if (values.length !== N * N) throw Error("Wrong relief dimensions");
    this.tiles.set(id(x, y), values);
  }
  sample(u: number, v: number) {
    if (!this.tiles.size) return NaN;
    const x = u * (N << this.z) - 0.5, y = v * (N << this.z) - 0.5;
    const ix = Math.floor(x), iy = Math.floor(y), tx = ix >> 9, ty = iy >> 9;
    const a = this.tiles.get(id(tx, ty));
    if (!a) return NaN;
    const i = ((iy & 511) << 9) + (ix & 511);
    const nextX = (ix & 511) === 511, nextY = (iy & 511) === 511;
    const b = nextX ? this.tiles.get(id(tx + 1, ty)) : a;
    const c = nextY ? this.tiles.get(id(tx, ty + 1)) : a;
    const d = nextX && nextY ? this.tiles.get(id(tx + 1, ty + 1)) : nextX ? b : c;
    const j = ((iy & 511) << 9) + ((ix + 1) & 511);
    const below = nextY ? -511 * N : N;
    return mix(mix(a[i]!, b?.[j] ?? NaN, x - ix), mix(c?.[i + below] ?? NaN, d?.[j + below] ?? NaN, x - ix), y - iy);
  }
}

const fileOf = (key: string) => {
  const [url, sha256] = key.split("#");
  return { url: url!, sha256: sha256! };
};
const demBank = new TileBank<Float32Array>(32, async (key, signal) => {
  const file = fileOf(key), match = /\/dem-(\d+)-(\d+)-(\d+)\.bin\.gz$/.exec(file.url);
  if (!match) throw Error("Invalid elevation address");
  const bytes = await inflate(await verified(file, signal));
  signal.throwIfAborted();
  return decodeRelief(bytes, +match[1]!, +match[2]!, +match[3]!);
});
const imageBank = new TileBank<OffscreenCanvas>(32, async (key, signal) => {
  const image = await createImageBitmap(new Blob([await verified(fileOf(key), signal)], { type: "image/jpeg" }));
  try {
    signal.throwIfAborted();
    if (image.width !== 256 || image.height !== 256) throw Error("Wrong photo dimensions");
    const c = new OffscreenCanvas(256, 256);
    c.getContext("2d")!.drawImage(image, 0, 0);
    return c;
  } finally {
    image.close();
  }
});

export type Photo = { x: number; y: number; z: number; image: OffscreenCanvas };

export class Relief {
  readonly region = new Grid(8);
  readonly hills = new Grid(12);
  readonly fine = new Grid(13);
  readonly pictures = new Map<string, Photo>();
  readonly elevation: TileLayer<Float32Array>;
  readonly imagery: TileLayer<OffscreenCanvas>;
  private requested = new Set<string>();
  private centre?: Promise<void>;
  revision = 0;
  painted = 0;

  constructor(readonly index: ReliefIndex, readonly signal: AbortSignal) {
    this.elevation = new TileLayer(demBank, signal, 4);
    this.imagery = new TileLayer(imageBank, signal, 4);
  }

  /** One regional tile often covers a whole ride. Fetch neighbours only inside
   * this horizon, and don't enqueue an entire continent for one train. */
  cover(lon: number, lat: number) {
    const [u, v] = tileXY(lon, lat, 0);
    const jobs: Promise<void>[] = [];
    for (const z of [8, 15, 13, 12]) {
      const scale = 2 ** z;
      const x = Math.floor(u * scale), y = Math.floor(v * scale);
      const region = z === 8;
      const reach = region ? (24_500 * scale / (40_075_016 * Math.cos(lat * Math.PI / 180))) : 2;
      const grid = region ? this.region : z === 12 ? this.hills : this.fine;
      const offsets = [0, -1, 1, -2, 2];
      for (const dx of offsets) for (const dy of offsets) {
        const a = x + dx, b = y + dy;
        if (Math.abs(a + .5 - u * scale) > reach + .5 || Math.abs(b + .5 - v * scale) > reach + .5) continue;
        const rank = dx * dx + dy * dy;
        const request = (file: string) => {
          if (this.requested.has(file)) return null;
          const hash = this.index.tiles[file];
          if (!hash) return null;
          this.requested.add(file);
          return `${this.index.base}/${file}#${hash}`;
        };
        const key = request(`dem-${z}-${a}-${b}.bin.gz`);
        if (key) {
          const job = this.elevation.get(key, rank + (region ? -20 : z === 12 ? 4 : 0)).then((data) => {
            if (!data || this.signal.aborted) return;
            grid.set(a, b, data);
            this.revision++;
          });
          if (region && !rank) this.centre ??= job;
          jobs.push(job);
        }
        const photo = request(`aerial-${z}-${a}-${b}.jpg`);
        if (photo) jobs.push(this.imagery.get(photo, rank + (z === 15 ? 0 : 3)).then((image) => {
          if (!image || this.signal.aborted) return;
          this.pictures.set(photo, { x: a, y: b, z, image });
          this.painted++;
        }));
      }
    }
    return Promise.all(jobs);
  }

  /** The GPU can finish compiling just ahead of the local decoder. Give only
   * the regional tile under the train a short head start on the first draw.
   * Neither missing data, neighbouring grids nor a stalled host can hold it. */
  async beforeDraw() {
    if (!this.centre || !this.elevation.count.pending) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      await Promise.race([this.centre, new Promise<void>((resolve) => { timer = setTimeout(resolve, 200); })]);
    } finally {
      clearTimeout(timer);
    }
  }

  /** Fine measurements support the fitted readout. The coarser layers are for
   * drawing terrain and never certify an elevation or a track gradient. */
  detail(lon: number, lat: number) {
    return this.fine.sample(...tileXY(lon, lat, 0));
  }
  background(u: number, v: number) {
    const h = this.hills.sample(u, v);
    return Number.isFinite(h) ? h : this.region.sample(u, v);
  }
  at(lon: number, lat: number) {
    const [u, v] = tileXY(lon, lat, 0);
    const h = this.fine.sample(u, v);
    return Number.isFinite(h) ? h : this.background(u, v);
  }
}
