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

/** Stations along the line, metres apart. */
export const STEP = 1;
/** Corners in the federal shapes are rounded over about this many metres (one standard deviation). */
const ROUND = 12;
/** Track standard: the speed curves are banked for (mph), and the unbalance freight trains run with (inches). */
const BANKED_MPH = 60, UNBALANCE_IN = 3, MOST_CANT_IN = 5;
/** Between the running rails' centres, metres (4 ft 8.5 in gauge plus a railhead). */
export const RAIL_CENTRES = 1.5;

const tileCache = new Map<string, Promise<Tile | null>>();
/** Every link's full shape in the twin's map metres, from the tiles its first points fall in. */
export async function fullShapes(links: Iterable<number>, net: Network, tilesUrl: string) {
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
  const loaded = await Promise.all(
    [...keys].filter((k) => have.has(k)).map((k) => {
      let p = tileCache.get(k);
      if (!p) tileCache.set(k, (p = tile(`${tilesUrl}/${k}.bin.gz`).catch(() => null)));
      return p;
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

const gauss = (from: Float64Array, sigma: number, weights?: Float64Array) => {
  const n = from.length, r = Math.ceil(sigma * 3), k = Array.from({ length: 2 * r + 1 }, (_, i) => Math.exp(-((i - r) ** 2) / (2 * sigma * sigma)));
  const out = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    let sum = 0, wt = 0;
    for (let j = -r; j <= r; j++) {
      // Mirrored at the ends, so the line keeps its direction there.
      let q = i + j;
      if (q < 0) q = -q;
      if (q >= n) q = 2 * n - 2 - q;
      q = Math.max(0, Math.min(n - 1, q));
      const w = k[j + r]! * (weights ? weights[q]! : 1);
      sum += from[q]! * w;
      wt += w;
    }
    out[i] = wt > 0 ? sum / wt : from[i]!;
  }
  return out;
};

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
  readonly length: number;
  /** Route distance (mm, as the twin measures it) and station (m) at each leg's start, and at the window's end. */
  private legMm: Float64Array;
  private legS: Float64Array;
  /** Each leg's link, for the facts about the track a station is on. */
  readonly legLinks: Int32Array;
  readonly origin: Place;
  readonly scale: number;
  private ox: number;
  private oy: number;

  private constructor(p: { x: Float64Array; z: Float64Array; legMm: Float64Array; legS: Float64Array; legLinks: Int32Array; ox: number; oy: number; scale: number }, readonly heights: Heights) {
    this.x = p.x;
    this.z = p.z;
    this.legMm = p.legMm;
    this.legS = p.legS;
    this.legLinks = p.legLinks;
    this.ox = p.ox;
    this.oy = p.oy;
    this.scale = p.scale;
    this.length = (p.x.length - 1) * STEP;
    const [lon, lat] = lonLat(p.ox, p.oy);
    const n = p.x.length;
    this.ground = new Float64Array(n);
    this.y = new Float64Array(n);
    this.bank = new Float64Array(n);
    const h0 = heights.at(lon, lat);
    this.origin = { lon, lat, height: Number.isFinite(h0) ? h0 : 0 };
    this.profile();
    this.banking();
  }

  /**
   * Builds the route of `g` from `fromMm` to `toMm` along it, with the origin at `originMm`, and fetches the heights
   * under it and `margin` metres either side.
   */
  static async build(g: Group, fromMm: number, toMm: number, originMm: number, net: Network, tilesUrl: string, heights: Heights, margin = 1500) {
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
    );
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
    const route = { x, z, legMm, legS, legLinks: Int32Array.from(legs.map((i) => g.links[i]!)), ox: originPoint[0], oy: originPoint[1], scale };
    // Heights under the line and some way either side of it, nearest the origin first.
    const points: [number, number][] = [];
    for (let i = 0; i < n; i += 250) points.push(lonLat(originPoint[0] + x[i]! / scale, originPoint[1] - z[i]! / scale));
    const [lon0, lat0] = lonLat(originPoint[0], originPoint[1]);
    points.sort((p, q) => Math.hypot(p[0] - lon0, p[1] - lat0) - Math.hypot(q[0] - lon0, q[1] - lat0));
    await heights.coverPoints(points, margin);
    return new Route(route, heights);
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
    return this.heights.at(lon, lat) - this.origin.height;
  }

  /**
   * Heights for the line: through the ground it crosses, but as smooth as a railroad is graded. Valleys under a
   * bridge or a fill and hills a cut goes through are outliers, so each pass weighs them less (Tukey's biweight)
   * and the profile settles on the ground most of the line is on.
   */
  private profile() {
    const n = this.x.length, every = 5, m = Math.ceil((n - 1) / every) + 1;
    const raw = new Float64Array(m);
    let lastGood = NaN;
    for (let i = 0; i < m; i++) {
      const k = Math.min(n - 1, i * every);
      const h = this.groundAt(this.x[k]!, this.z[k]!);
      raw[i] = Number.isFinite(h) ? h : lastGood;
      if (Number.isFinite(h)) lastGood = h;
    }
    // Fill any leading gap.
    const firstGood = raw.findIndex((v) => Number.isFinite(v));
    for (let i = 0; i < m; i++) if (!Number.isFinite(raw[i]!)) raw[i] = firstGood >= 0 ? raw[firstGood]! : 0;
    let prof = gauss(raw, 120 / (every * STEP));
    const weights = new Float64Array(m);
    for (let pass = 0; pass < 4; pass++) {
      for (let i = 0; i < m; i++) {
        const u = (raw[i]! - prof[i]!) / 7;
        weights[i] = Math.abs(u) < 1 ? (1 - u * u) ** 2 : 0.002;
      }
      prof = gauss(raw, 90 / (every * STEP), weights);
    }
    prof = gauss(prof, 40 / (every * STEP));
    for (let i = 0; i < n; i++) {
      const f = i / every, k = Math.min(m - 2, Math.floor(f)), u = f - k;
      this.y[i] = prof[k]! * (1 - u) + prof[k + 1]! * u;
      this.ground[i] = raw[k]! * (1 - u) + raw[k + 1]! * u;
    }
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
  /** Grade at a station, as a fraction. */
  grade(s: number) {
    return (this.sample(this.y, s + 20) - this.sample(this.y, s - 20)) / 40;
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
