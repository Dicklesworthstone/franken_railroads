/**
 * One train's route near where it is: the federal file's full shapes of its links, joined, smoothed into a line a
 * train can take, and given heights from the elevation tiles. It answers what the stage's train asks of its world
 * (`at`, `heading`, `base`), so the same rolling stock code runs on any line in the country.
 *
 * Metres, +X east, +Y up, +Z south, from an origin at the train's head when the view opened.
 */
import * as T from "three";
import { tile, type Network, type Tile } from "../national/data";
import type { Group } from "../national/ops";
import { groundScale, lonLat } from "./geo";
import { Heights } from "./tiles";
import type { Relief } from "./relief";
import { gauss, profile, readings } from "./profile";

/** Stations along the line, metres apart. */
export const STEP = 1;
/** Corners in the federal shapes are rounded over about this many metres (one standard deviation). */
const ROUND = 12;
/** Track standard: the speed curves are banked for (mph), and the unbalance freight trains run with (inches). */
const BANKED_MPH = 60, UNBALANCE_IN = 3, MOST_CANT_IN = 5;
/** Between the running rails' centres, metres (4 ft 8.5 in gauge plus a railhead). */
export const RAIL_CENTRES = 1.5;

const tileCache = new Map<string, Tile>();
/** Every link's full shape in the twin's map metres, from the tiles its first points fall in. */
export async function fullShapes(links: Iterable<number>, net: Network, tilesUrl: string, signal: AbortSignal) {
  const want = new Set(links), out = new Map<number, Int32Array>();
  const keys = new Set<string>();
  for (const link of want) {
    const a = net.a[link]!, fx = (net.xy[2 * a]! * net.unit) / net.tile, fy = (net.xy[2 * a + 1]! * net.unit) / net.tile;
    const tx = Math.floor(fx), ty = Math.floor(fy), edge = 40 / net.tile;
    // Nodes are rounded to the map's grid, so a link starting within a few metres of a tile's edge may be filed in
    // the next tile.
    const dx = fx - tx < edge ? -1 : tx + 1 - fx < edge ? 1 : 0, dy = fy - ty < edge ? -1 : ty + 1 - fy < edge ? 1 : 0;
    keys.add(`${tx}_${ty}`);
    if (dx) keys.add(`${tx + dx}_${ty}`);
    if (dy) keys.add(`${tx}_${ty + dy}`);
    if (dx && dy) keys.add(`${tx + dx}_${ty + dy}`);
  }
  const have = new Set(net.tiles.map(([x, y]) => `${x}_${y}`));
  // Full bends are optional. Bound their combined wait, then use the
  // thinned shapes from this same map edition for any missing links.
  const deadline = AbortSignal.any([signal, AbortSignal.timeout(1500)]);
  const loaded = await Promise.all(
    [...keys].filter((k) => have.has(k)).map(async (k) => {
      const url = `${tilesUrl}/${k}.bin.gz`;
      const cached = tileCache.get(url);
      if (cached) return cached;
      const result = await tile(url, deadline).catch(() => null);
      signal.throwIfAborted();
      if (deadline.aborted) return null;
      if (result) tileCache.set(url, result);
      return result;
    }),
  );
  for (const t of loaded) {
    if (!t) continue;
    for (let i = 0; i < t.links.length; i++) {
      const link = t.links[i]!;
      if (want.has(link)) out.set(link, t.points.subarray(2 * t.starts[i]!, 2 * t.starts[i + 1]!));
    }
  }
  return out;
}

/** The thinned shape the map draws, for a link whose tile didn't load. */
function coarse(net: Network, link: number) {
  const a = net.a[link]!, b = net.b[link]!, u = net.unit, p = [net.xy[2 * a]! * u, net.xy[2 * a + 1]! * u];
  for (let i = net.istart[link]!; i < net.istart[link + 1]!; i++) p.push(net.inner[2 * i]! * u, net.inner[2 * i + 1]! * u);
  p.push(net.xy[2 * b]! * u, net.xy[2 * b + 1]! * u);
  return p;
}
export interface Place {
  lon: number;
  lat: number;
  /** Metres above sea level at the origin. */
  height: number;
}

export class Route {
  /** The stage's train places itself relative to this; it stays at the origin here. */
  readonly base = new T.Vector3();
  readonly x: Float64Array;
  readonly y: Float64Array;
  readonly z: Float64Array;
  /** Roll about the direction of travel, radians: positive in a curve to the right, where the left rail is high. */
  readonly bank: Float64Array;
  /** Height of the ground itself under each station, before the line was smoothed through it. */
  readonly ground: Float64Array;
  private supported: Uint8Array;
  readonly length: number;
  /** Route distance (mm, as the twin measures it) and station (m) at each leg's start, and at the window's end. */
  private legMm: Float64Array;
  private legS: Float64Array;
  /** Each leg's link, for the facts about the track a station is on. */
  readonly legLinks: Int32Array;
  readonly simplified: boolean;
  readonly origin: Place;
  readonly scale: number;
  private ox: number;
  private oy: number;

  private constructor(p: { x: Float64Array; z: Float64Array; legMm: Float64Array; legS: Float64Array; legLinks: Int32Array; ox: number; oy: number; scale: number; simplified: boolean }, readonly heights: Heights, readonly relief: Relief) {
    this.x = p.x;
    this.z = p.z;
    this.legMm = p.legMm;
    this.legS = p.legS;
    this.legLinks = p.legLinks;
    this.simplified = p.simplified;
    this.ox = p.ox;
    this.oy = p.oy;
    this.scale = p.scale;
    this.length = (p.x.length - 1) * STEP;
    const [lon, lat] = lonLat(p.ox, p.oy);
    const n = p.x.length;
    this.ground = new Float64Array(n);
    this.y = new Float64Array(n);
    this.bank = new Float64Array(n);
    this.supported = new Uint8Array(n);
    this.origin = { lon, lat, height: 0 };
    this.banking();
  }

  /**
   * Builds the local shapes of `g`. A public tile host never gates the first frame.
   */
  static async build(g: Group, fromMm: number, toMm: number, originMm: number, net: Network, tilesUrl: string, heights: Heights, relief: Relief) {
    let first = 0;
    while (first + 1 < g.links.length && g.at[first + 1]! <= fromMm) first++;
    let last = first;
    while (last + 1 < g.links.length && g.at[last]! < toMm) last++;
    const legs: number[] = [];
    for (let i = first; i <= last; i++) legs.push(i);
    const shapes = await fullShapes(
      legs.map((i) => g.links[i]!),
      net,
      tilesUrl,
      heights.layer.signal,
    );
    heights.layer.signal.throwIfAborted();
    // One polyline, in map metres, with each leg's start.
    const px: number[] = [], py: number[] = [], legAt: number[] = [];
    for (const i of legs) {
      const link = g.links[i]!;
      const s = shapes.get(link) ?? coarse(net, link);
      const n = s.length / 2;
      legAt.push(Math.max(0, px.length - 1));
      for (let k = 0; k < n; k++) {
        const j = g.back[i] ? n - 1 - k : k;
        const x = s[2 * j]!, y = s[2 * j + 1]!;
        if (px.length && Math.abs(px.at(-1)! - x) < 0.01 && Math.abs(py.at(-1)! - y) < 0.01) continue;
        px.push(x);
        py.push(y);
      }
    }
    legAt.push(px.length - 1);
    // Where the origin falls: the same fraction along its leg as the twin's map puts it.
    const originPoint = pointAt(px, py, legAt, legs.map((i) => g.at[i]!).concat(g.at[last + 1] ?? g.mm), originMm);
    const scale = groundScale(originPoint[0], originPoint[1]);
    // Even stations along the joined line, then rounded corners, then even stations again.
    const raw = resample(px, py, legAt, STEP / scale);
    const sx = new Float64Array(raw.x.length), sz = new Float64Array(raw.x.length);
    for (let i = 0; i < raw.x.length; i++) {
      sx[i] = (raw.x[i]! - originPoint[0]) * scale;
      sz[i] = -(raw.y[i]! - originPoint[1]) * scale;
    }
    const rx = gauss(sx, ROUND / STEP), rz = gauss(sz, ROUND / STEP);
    // Rounding shortens the line a little; stations are made even again, and the legs follow their samples.
    const along = new Float64Array(rx.length);
    for (let i = 1; i < rx.length; i++) along[i] = along[i - 1]! + Math.hypot(rx[i]! - rx[i - 1]!, rz[i]! - rz[i - 1]!);
    const total = along[along.length - 1]!, n = Math.max(2, Math.floor(total / STEP) + 1);
    const x = new Float64Array(n), z = new Float64Array(n);
    for (let i = 0, j = 0; i < n; i++) {
      const s = i * STEP;
      while (j + 1 < along.length - 1 && along[j + 1]! < s) j++;
      const f = Math.min(1, Math.max(0, (s - along[j]!) / Math.max(1e-9, along[j + 1]! - along[j]!)));
      x[i] = rx[j]! + (rx[j + 1]! - rx[j]!) * f;
      z[i] = rz[j]! + (rz[j + 1]! - rz[j]!) * f;
    }
    const legMm = Float64Array.from(legs.map((i) => g.at[i]!).concat(g.at[last + 1] ?? g.mm));
    const legS = Float64Array.from(raw.legSample.map((k) => along[Math.min(along.length - 1, k)]!));
    const legLinks = Int32Array.from(legs, i => g.links[i]!);
    const simplified = legLinks.some(link => !shapes.has(link));
    const route = { x, z, legMm, legS, legLinks, ox: originPoint[0], oy: originPoint[1], scale, simplified };
    return new Route(route, heights, relief);
  }

  /** Load only what supports the current train, plus the full span of the fitting kernel
   * (1,560 m either side). Refresh as the train moves, keeping the same coordinate origin. */
  private anchored = false;
  async fitAround(station: number) {
    const p = this.at(station);
    const here = this.lonLat(p.x, p.z);
    // A local 512² level-13 grid has the spacing of a level-14 Terrarium tile.
    // Only request off-site detail when the onboard grid does not cover us.
    // Local arrivals refit the current window on the next frame.
    if (Number.isFinite(this.relief.detail(...here))) return false;
    const points: [number, number][] = [];
    for (let d = 0; d <= 5600; d += 200) {
      for (const offset of d ? [d, -d] : [0]) {
        const p = this.at(station + offset);
        points.push(this.lonLat(p.x, p.z));
      }
    }
    await this.heights.coverPoints(points, 160);
    this.heights.layer.signal.throwIfAborted();
    return this.fit(station);
  }

  detail(lon: number, lat: number) {
    const local = this.relief.detail(lon, lat);
    return Number.isFinite(local) ? local : this.heights.at(lon, lat);
  }

  fit(station: number) {
    const before = this.origin.height;
    if (!this.anchored) {
      for (const offset of [0, 200, -200, 1000, -1000, 5000, -5000]) {
        const p = this.at(station + offset);
        const ll = this.lonLat(p.x, p.z);
        const local = this.detail(...ll);
        const h = Number.isFinite(local) ? local : this.relief.at(...ll);
        if (Number.isFinite(h)) {
          this.origin.height = h;
          this.anchored = true;
          break;
        }
      }
    }
    const ll = (i: number) => this.lonLat(this.x[i]!, this.z[i]!);
    const fit = profile(this.x.length,
      (i) => this.detail(...ll(i)) - this.origin.height,
      (i) => this.relief.at(...ll(i)) - this.origin.height);
    const changed = this.origin.height !== before || fit.y.some((h, i) => h !== this.y[i]);
    this.ground.set(fit.ground);
    this.y.set(fit.y);
    this.supported = fit.valid;
    return changed;
  }

  reading(s: number) {
    return readings(this.y, this.supported, s, this.origin.height);
  }

  /** Degrees of longitude and latitude of a point of the scene. */
  lonLat(x: number, z: number) {
    return lonLat(this.ox + x / this.scale, this.oy - z / this.scale);
  }
  /** Scene x and z of a point of the twin's map. */
  local(mx: number, my: number): [number, number] {
    return [(mx - this.ox) * this.scale, -(my - this.oy) * this.scale];
  }
  /** Ground height in scene metres (relative to the origin's height), or NaN where none is loaded. */
  groundAt(x: number, z: number) {
    const [lon, lat] = this.lonLat(x, z);
    const h = this.detail(lon, lat);
    return (Number.isFinite(h) ? h : this.relief.at(lon, lat)) - this.origin.height;
  }


  /** Curves are banked as the track standard gives for their radius: AREMA's equilibrium less the unbalance. */
  private banking() {
    const n = this.x.length, turn = new Float64Array(n);
    for (let i = 2; i < n - 2; i++) {
      const a = Math.atan2(this.z[i]! - this.z[i - 2]!, this.x[i]! - this.x[i - 2]!), b = Math.atan2(this.z[i + 2]! - this.z[i]!, this.x[i + 2]! - this.x[i]!);
      let d = b - a;
      if (d > Math.PI) d -= 2 * Math.PI;
      if (d < -Math.PI) d += 2 * Math.PI;
      turn[i] = d / (2 * STEP);
    }
    const k = gauss(turn, 20 / STEP);
    for (let i = 0; i < n; i++) {
      const radiusFt = 1 / Math.max(1e-9, Math.abs(k[i]!)) / 0.3048;
      const degree = 5729.58 / radiusFt;
      const inches = Math.max(0, Math.min(MOST_CANT_IN, 0.0007 * degree * BANKED_MPH * BANKED_MPH - UNBALANCE_IN));
      // A curve to the right (the heading turns clockwise seen from above; +z is south) raises the left rail.
      this.bank[i] = Math.sign(k[i]!) * Math.asin((inches * 0.0254) / RAIL_CENTRES);
    }
    const smooth = gauss(this.bank, 30 / STEP);
    this.bank.set(smooth);
  }

  private sample(arr: Float64Array, s: number) {
    const f = Math.max(0, Math.min(this.x.length - 1, s / STEP)), i = Math.min(this.x.length - 2, Math.floor(f)), u = f - i;
    return arr[i]! * (1 - u) + arr[i + 1]! * u;
  }
  /** The railhead at a station: the middle of the track, at the height of the rails. */
  at(s: number, out = new T.Vector3()) {
    return out.set(this.sample(this.x, s), this.sample(this.y, s), this.sample(this.z, s));
  }
  heading(s: number, out = new T.Vector3()) {
    const a = this.at(s - 2), b = this.at(s + 2, out);
    return b.sub(a).normalize();
  }
  /** Roll about the direction of travel at a station, radians (see `bank`). */
  roll(s: number) {
    return this.sample(this.bank, s);
  }
  groundUnder(s: number) {
    return this.sample(this.ground, s);
  }
  /** The station of a distance along the twin's route, and back. */
  station(mm: number) {
    const { legMm, legS } = this;
    let lo = 0, hi = legMm.length - 2;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (legMm[mid]! <= mm) lo = mid;
      else hi = mid - 1;
    }
    const f = (mm - legMm[lo]!) / Math.max(1, legMm[lo + 1]! - legMm[lo]!);
    return legS[lo]! + f * (legS[lo + 1]! - legS[lo]!);
  }
  mm(s: number) {
    const { legMm, legS } = this;
    let lo = 0, hi = legS.length - 2;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (legS[mid]! <= s) lo = mid;
      else hi = mid - 1;
    }
    const f = (s - legS[lo]!) / Math.max(1e-9, legS[lo + 1]! - legS[lo]!);
    return legMm[lo]! + f * (legMm[lo + 1]! - legMm[lo]!);
  }
  /** The federal link under a station. */
  linkAt(s: number) {
    let lo = 0, hi = this.legS.length - 2;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (this.legS[mid]! <= s) lo = mid;
      else hi = mid - 1;
    }
    return this.legLinks[lo]!;
  }
}
/** A polyline resampled every `step` map metres, keeping where each leg starts. */
function resample(px: number[], py: number[], legAt: number[], step: number) {
  const x: number[] = [px[0]!], y: number[] = [py[0]!], legSample: number[] = [0];
  let leg = 1, carry = 0;
  for (let i = 0; i + 1 < px.length; i++) {
    const dx = px[i + 1]! - px[i]!, dy = py[i + 1]! - py[i]!, d = Math.hypot(dx, dy);
    let at = step - carry;
    while (at <= d) {
      x.push(px[i]! + (dx * at) / d);
      y.push(py[i]! + (dy * at) / d);
      at += step;
    }
    carry = d - (at - step);
    while (leg < legAt.length && legAt[leg]! <= i + 1) {
      legSample.push(x.length - 1);
      leg++;
    }
  }
  if (Math.hypot(x.at(-1)! - px.at(-1)!, y.at(-1)! - py.at(-1)!) > 1e-6) {
    x.push(px.at(-1)!);
    y.push(py.at(-1)!);
    legSample[legSample.length - 1] = x.length - 1;
  }
  while (legSample.length < legAt.length) legSample.push(x.length - 1);
  return { x, y, legSample };
}

/** The map point a route distance falls at, a fraction along its leg by polyline length, as the twin draws it. */
function pointAt(px: number[], py: number[], legAt: number[], legMm: number[], mm: number): [number, number] {
  let leg = 0;
  while (leg + 1 < legMm.length - 1 && legMm[leg + 1]! <= mm) leg++;
  const f = Math.max(0, Math.min(1, (mm - legMm[leg]!) / Math.max(1, legMm[leg + 1]! - legMm[leg]!)));
  const a = legAt[leg]!, b = legAt[leg + 1]!;
  let total = 0;
  for (let i = a; i < b; i++) total += Math.hypot(px[i + 1]! - px[i]!, py[i + 1]! - py[i]!);
  let want = f * total;
  for (let i = a; i < b; i++) {
    const d = Math.hypot(px[i + 1]! - px[i]!, py[i + 1]! - py[i]!);
    if (want <= d) return [px[i]! + ((px[i + 1]! - px[i]!) * want) / Math.max(1e-9, d), py[i]! + ((py[i + 1]! - py[i]!) * want) / Math.max(1e-9, d)];
    want -= d;
  }
  return [px[b]!, py[b]!];
}
