/**
 * The country around the train: USGS ground in one-kilometre tiles, and the track on it. Tiles and
 * track are built as the train nears them and dropped behind it. The look of the ground, scrub,
 * ballast, rail and earthworks is the simulator's (tools/public_rail). Everything is drawn twice: once in
 * daylight, once as the x-ray's map.
 */
import * as T from "three";
import calc from "../../../tools/public_rail/traction.js";
import suspension from "../../../tools/public_rail/suspension.js";
import { landscapeMaterial, meadow, turf } from "../../../tools/public_rail/country.js";
import { formation, lining, portal } from "../../../tools/public_rail/earthworks.js";
import { Earthworks } from "../../../tools/public_rail/grading.js";
import { lay, tieGeometry } from "../../../tools/public_rail/track.js";
import { Bores } from "./bore";
import { curve } from "./curve";
import { Horizon } from "./horizon";
import type { Grove, Relief } from "./relief";
import { REAL, XRAY, contours, ghost, rail as railGlow, route as centerline } from "./look";

const N = 101, W = N + 2, STEP = 10, SIZE = 1000;
const EMPTY = -32768;
const CHUNK = 400;
/** Shrubs are planted this many metres either side of the track. */
const BRUSH = 220;

export const onLayer = (root: T.Object3D, layer: number) => root.traverse((o: T.Object3D) => o.layers.set(layer));
type Tile = { group: T.Group; key: string; i: number; j: number; trees: { resettle(): void } | null };
type Heights = Float32Array;
/** What the page can do, and what it wants built. */
export interface Look {
  /** Spikes, anchors and loose stones near the camera. */
  spikes: boolean;
  /** The map and the glowing track as well. */
  xray?: boolean;
  /** Metres from a place to the nearest yard or building, where nothing should grow. */
  apart?: (x: number, z: number) => number;
  /** Gets what nothing uses any more, for a renderer that may still be drawing with it. */
  spend?: (g: { dispose(): void }) => void;
}

const RAMP = [0x506945, 0x86864d, 0xb1985d, 0xc7ac74, 0xe2c593].map((c) => new T.Color(c));

export class World {
  /** Holds real coordinates; it is moved so the train stays near the renderer's origin. */
  readonly land = new T.Group();
  /** The ground and what grows on it. The track and the tunnels' linings show without it. */
  readonly earth = new T.Group();
  readonly base = new T.Vector3();
  readonly end: number;
  onChange = () => {};
  private tiles = new Map<string, Tile>();
  private heights = new Map<string, Promise<Heights | null>>();
  private ready = new Map<string, Heights>();
  private chunks = new Map<number, T.Group>();
  /** Tiles as they were surveyed, and stretches of track that have no ground of their own yet. */
  private wild = new Map<string, Heights>();
  private bare = new Map<number, { group: T.Group; tiles: string[] }>();
  private dug = new Map<T.Group, T.Group>();
  /** The middle of the track, and the same with a point every ten metres. */
  private path: ReturnType<typeof curve>;
  private loose: ReturnType<typeof curve>;
  private works: Earthworks;
  private bores: Bores;
  private near = new Map<string, number[]>();
  private queue: { key: string; far: number; run: () => void }[] = [];
  private horizon: Horizon | null = null;
  private wanted = new Set<string>();
  private dip: { origin: number; input: any; seats: any } | null = null;

  constructor(
    scene: T.Scene,
    readonly route: any,
    private gauge: number,
    /** Where the tiles are, or what gives one: 103 heights each way, one row more than the tile on every side. */
    private ground: string | ((key: string) => Heights),
    private known: Set<string>,
    tunnels: { number: number; from: number; to: number }[],
    private light: Look,
    /** The ground as it was surveyed, with nothing dug or built up and nothing growing. */
    private bald = false,
  ) {
    scene.add(this.land);
    this.land.add(this.earth);
    // The x-ray sees through the hills: once the map is drawn, nothing on it hides what comes after.
    const lens = new T.Mesh(new T.PlaneGeometry(1e-6, 1e-6), new T.MeshBasicMaterial({ colorWrite: false, depthWrite: false }));
    lens.onBeforeRender = (renderer) => renderer.clearDepth();
    lens.renderOrder = -1;
    lens.frustumCulled = false;
    lens.layers.set(XRAY);
    if (light.xray) scene.add(lens);
    this.end = route.end;
    this.path = curve(route.path);
    this.loose = this.path.filter((_, i) => i % 4 === 0 || i === this.path.length - 1);
    this.works = new Earthworks(this.path.filter((_, i) => i % 2 === 0 || i === this.path.length - 1), tunnels, this.natural);
    this.bores = new Bores(tunnels, (s) => this.at(s));
    this.loose.forEach(([, x, z]: number[], k: number) => {
      // It has earthworks beside it and shrubs further out, so it belongs to every tile within reach.
      for (const i of new Set([Math.floor((x! - BRUSH) / SIZE), Math.floor((x! + BRUSH) / SIZE)]))
        for (const j of new Set([Math.floor((z! - BRUSH) / SIZE), Math.floor((z! + BRUSH) / SIZE)])) {
          const key = `${i},${j}`;
          if (!this.near.has(key)) this.near.set(key, []);
          this.near.get(key)!.push(k);
        }
    });
  }

  /** The railhead at a station, in metres east, up and south of the line's own origin. */
  at(s: number) {
    const [x, y, z] = calc.pose(this.path, Math.min(this.end, Math.max(0, s)));
    return new T.Vector3(x, y, z);
  }
  heading(s: number) {
    const a = this.at(s - 2), b = this.at(s + 2);
    return b.sub(a).normalize();
  }
  /** Moves the scene's origin when the train has gone far from it. Says whether it moved. */
  settle(p: T.Vector3) {
    if (p.distanceToSquared(this.base) < 600 * 600 && this.base.lengthSq()) return false;
    this.base.copy(p).round();
    this.land.position.copy(this.base).negate();
    this.land.updateMatrixWorld(true);
    return true;
  }

  /** Puts the scene's origin at a place, for a view that keeps still while the land goes by. */
  stand(p: T.Vector3) {
    this.base.copy(p);
    this.land.position.copy(p).negate();
    this.land.updateMatrixWorld(true);
  }

  /** The surveyed height of a place, or NaN. Each square of the survey is two flat triangles, as it is drawn. */
  private natural = (x: number, z: number) => {
    const i = Math.floor(x / SIZE), j = Math.floor(z / SIZE), h = this.wild.get(`${i},${j}`);
    if (!h) return NaN;
    const u = (x - i * SIZE) / STEP + 1, v = (z - j * SIZE) / STEP + 1, p = Math.floor(u), q = Math.floor(v), a = u - p, b = v - q, k = q * W + p;
    return a + b < 1 ? (1 - a - b) * h[k]! + a * h[k + 1]! + b * h[k + W]! : (a + b - 1) * h[k + W + 1]! + (1 - a) * h[k + W]! + (1 - b) * h[k + 1]!;
  };
  /**
   * Keeps the camera `room` metres off the ground, and takes it through tunnels with the train. A view from
   * farther off stays above the hill. Returns how much of the daylight gets to what it sees, and whether it's
   * near a tunnel's walls.
   */
  keep(eye: T.Vector3, seen: T.Vector3, room: number): [day: number, close: boolean] {
    const { base, bores } = this, way = eye.distanceTo(seen) < 60 ? bores.follow(eye, seen, base, room) : null;
    if (!way?.inside) eye.y = Math.max(eye.y, (this.works.shape(eye.x + base.x, eye.z + base.z) || -Infinity) + room - base.y);
    bores.show(eye, base);
    return [way?.day ?? 1, !!way];
  }

  /** Dips the rails for the wheel-lift trial, where the solver has them. */
  setDip(origin: number, input: any | null) {
    if (JSON.stringify(input) === JSON.stringify(this.dip?.input ?? null)) return;
    const was = this.dip;
    this.dip = input && { origin, input, seats: suspension.seats(this.path, origin, input) };
    // Track is laid again where the dip is now, and where it was.
    for (const k of new Set([was, this.dip].flatMap((d) => (d ? [Math.floor(d.origin / CHUNK), Math.floor(d.origin / CHUNK) + 1] : [])))) {
      const old = this.chunks.get(k);
      if (!old) continue;
      this.drop(old);
      this.chunks.delete(k);
      this.bare.delete(k);
    }
  }

  /** Asks for the ground and track around stations `from` to `to`, nearest first. */
  need(from: number, to: number, reach: number) {
    const points: T.Vector3[] = [];
    for (let s = from; s <= to + 1; s += Math.max(100, (to - from) / 8)) points.push(this.at(Math.min(s, to)));
    const want = new Map<string, number>();
    const span = Math.ceil(reach / SIZE);
    for (const p of points) {
      const ci = Math.floor(p.x / SIZE), cj = Math.floor(p.z / SIZE);
      for (let i = ci - span; i <= ci + span; i++)
        for (let j = cj - span; j <= cj + span; j++) {
          const dx = Math.max(i * SIZE - p.x, 0, p.x - (i + 1) * SIZE), dz = Math.max(j * SIZE - p.z, 0, p.z - (j + 1) * SIZE);
          const far = Math.hypot(dx, dz), key = `${i},${j}`;
          if (far < reach && this.known.has(key)) want.set(key, Math.min(far, want.get(key) ?? Infinity));
        }
    }
    this.wanted = new Set(want.keys());
    for (const [key, tile] of this.tiles) if (!want.has(key)) (this.drop(tile.group), this.tiles.delete(key), this.horizon?.cut(tile.i, tile.j, false));
    this.horizon?.need(points[0]!.x, points[0]!.z);
    this.queue = this.queue.filter((q) => q.key.startsWith("t") || want.has(q.key));
    // What was asked for before is as far away as it is now.
    for (const q of this.queue) if (want.has(q.key)) q.far = want.get(q.key)! + 60;
    for (const [key, far] of want) {
      if (this.tiles.has(key) || this.queue.some((q) => q.key === key)) continue;
      const put = (h: Heights | null) => {
        if (!h || this.tiles.has(key) || !this.wanted.has(key) || this.queue.some((q) => q.key === key)) return;
        this.queue.push({ key, far: far + 60, run: () => this.lay(key, h) });
        this.onChange();
      };
      if (typeof this.ground === "string") void this.fetch(key).then(put);
      else {
        if (!this.ready.has(key)) this.ready.set(key, this.grade(key, this.ground(key)));
        put(this.ready.get(key)!);
      }
    }
    // Track: everything under the train at once, then ahead and behind, as far as the ground goes. The line comes
    // back past itself, and the ground there is left open for its earthworks however far along it is.
    const tracks = new Map<number, number>();
    for (let k = Math.max(0, Math.floor((from - reach * 1.6) / CHUNK)); k <= Math.floor(Math.min(this.end - 1, to + reach * 1.6) / CHUNK); k++) tracks.set(k, Math.max(from - (k + 1) * CHUNK, k * CHUNK - to, 0));
    for (const [key, far] of want)
      for (const n of this.near.get(key) ?? []) {
        const k = Math.floor(Math.min(this.end - 1, this.loose[n]![0]) / CHUNK);
        if (!tracks.has(k)) tracks.set(k, far + 30);
      }
    for (const [k, group] of this.chunks) if (!tracks.has(k)) (this.drop(group), this.chunks.delete(k), this.bare.delete(k));
    this.queue = this.queue.filter((q) => !q.key.startsWith("t") || tracks.has(+q.key.slice(1)));
    for (const [k, far] of tracks) {
      const key = `t${k}`, asked = this.queue.find((q) => q.key === key);
      if (asked) asked.far = far;
      else if (!this.chunks.has(k)) this.queue.push({ key, far, run: () => this.track(k) });
    }
    this.queue.sort((a, b) => a.far - b.far);
  }
  /** Whether there is track from station `from` to `to` yet. */
  laid(from: number, to: number) {
    for (let k = Math.floor(Math.max(0, from) / CHUNK); k <= Math.floor(Math.min(this.end - 1, to) / CHUNK); k++) if (!this.chunks.has(k)) return false;
    return true;
  }
  /** Builds what is waiting until `ms` have gone by. Says whether anything was built. */
  pump(ms: number) {
    const stop = performance.now() + ms;
    let built = false;
    while (this.queue.length && (!built || performance.now() < stop)) {
      this.queue.shift()!.run();
      built = true;
    }
    while ((!built || performance.now() < stop) && this.horizon?.pump()) built = true;
    return built;
  }
  get waiting() {
    return this.queue.length + (this.horizon?.waiting ?? 0);
  }
  /** Puts the mountains around it all. */
  surround(far: Relief, fine: number, ask: (what: { i: number; j: number; path: number[][] }) => void) {
    this.horizon = new Horizon(this.earth, far, fine, this.bald ? null : (i, j) => ask({ i, j, path: this.around(`${i},${j}`) }), this.light.spend);
    for (const { i, j } of this.tiles.values()) this.horizon.cut(i, j, true);
    this.horizon.need(this.base.x, this.base.z);
    this.onChange();
  }
  /** Moves the hills' shade with the scene's origin, and picks the evening's or the afternoon's. */
  shade(dusk: boolean) {
    this.horizon?.shade(this.base, Number(dusk));
  }
  /** Takes in trees the mountains asked for, or null if no more will come. */
  wooded(trees: Grove | null) {
    if (trees) this.horizon?.wooded(trees);
    else this.horizon?.retire();
    this.onChange();
  }
  /** Takes it all out of the scene. */
  clear() {
    this.queue = [];
    this.wanted.clear();
    for (const { group } of this.tiles.values()) this.drop(group);
    for (const group of this.chunks.values()) this.drop(group);
    this.horizon?.clear();
    this.land.removeFromParent();
  }
  /** Settles once the ground under and beside the given stretch can be drawn. */
  async load(from: number, to: number, reach: number) {
    this.need(from, to, reach);
    await Promise.all([...this.wanted].map((key) => this.fetch(key)));
  }

  private fetch(key: string) {
    let h = this.heights.get(key);
    if (!h) {
      h = this.download(key)
        .then((bytes) => {
          const out = this.grade(key, unpack(bytes));
          this.ready.set(key, out);
          return out;
        })
        .catch((error) => {
          console.warn(error);
          this.heights.delete(key);
          return null;
        });
      this.heights.set(key, h);
    }
    return h;
  }
  /** A tile's bytes. A request that fails or stalls is made twice more. */
  private async download(key: string) {
    for (let left = 2; ; left--)
      try {
        const r = await fetch(`${this.ground}/${key.replace(",", "_")}.bin`, { signal: AbortSignal.timeout(12_000) });
        if (!r.ok || !r.body) throw Error(`Ground tile ${key} answered ${r.status}`);
        return new Uint8Array(await new Response(r.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
      } catch (error) {
        if (!left) throw error;
        await new Promise((next) => setTimeout(next, 1500));
      }
  }
  private distance = new Map<string, Float32Array>();
  /** Corners of tiles where the earthworks beside the track are the ground. */
  private covered = new Map<string, Uint8Array>();
  /** Fits a tile's ground to the earthworks beside the track, which are drawn on their own. */
  private grade(key: string, natural: Float32Array) {
    this.wild.set(key, natural);
    if (this.bald) {
      this.distance.set(key, new Float32Array(W * W).fill(55));
      this.covered.set(key, new Uint8Array(W * W));
      return natural;
    }
    const [i, j] = key.split(",").map(Number) as [number, number];
    const west = i * SIZE - STEP, north = j * SIZE - STEP;
    const height = natural.slice(), dist = new Float32Array(W * W).fill(55);
    for (const k of this.near.get(key) ?? []) {
      const [, x, z] = this.loose[k]!, cx = (x - west) / STEP, cy = (z - north) / STEP;
      for (let y = Math.max(0, Math.floor(cy) - 5); y <= Math.min(W - 1, cy + 6); y++)
        for (let u = Math.max(0, Math.floor(cx) - 5); u <= Math.min(W - 1, cx + 6); u++) dist[y * W + u] = Math.min(dist[y * W + u]!, Math.hypot(cx - u, cy - y) * STEP);
    }
    const covered = new Uint8Array(W * W);
    dist.forEach((d, at) => {
      if (d > 50) return;
      const x = west + (at % W) * STEP, z = north + Math.floor(at / W) * STEP;
      height[at] = this.works.graded(x, z, natural[at]!);
      covered[at] = +this.works.covers(x, z);
    });
    this.distance.set(key, dist);
    this.covered.set(key, covered);
    return height;
  }
  /** Shapes the ground along the stretches of track that have all of the survey they need by now. */
  private dress() {
    for (const [k, { group, tiles }] of this.bare) {
      if (!tiles.every((key) => this.tiles.has(key))) continue;
      this.bare.delete(k);
      const from = k * CHUNK, to = Math.min(this.end, from + CHUNK), at = (s: number) => this.at(s), heading = (s: number) => this.heading(s);
      const parts = [formation(this.works, from, to, at, heading, group.position)];
      for (const p of this.works.portals) if (p.s >= from && p.s < to) parts.push(portal(this.works, p, group.position));
      const dug = new T.Group();
      dug.position.copy(group.position);
      dug.add(...parts);
      onLayer(dug, REAL);
      this.earth.add(dug);
      this.dug.set(group, dug);
      dug.updateMatrixWorld(true);
    }
  }

  private lay(key: string, h: Heights) {
    if (this.tiles.has(key)) return;
    const [i, j] = key.split(",").map(Number) as [number, number];
    const west = i * SIZE, north = j * SIZE;
    const inner = new Float32Array(N * N), dist = new Float32Array(N * N);
    const wide = this.distance.get(key)!, covered = this.covered.get(key)!;
    for (let k = 0; k < N * N; k++) {
      const o = (Math.floor(k / N) + 1) * W + (k % N) + 1;
      inner[k] = h[o]!;
      dist[k] = wide[o]!;
    }
    const geometry = skin(h, covered), color = new Float32Array(N * N * 3), c = new T.Color();
    for (let k = 0; k < N * N; k++) {
      const up = geometry.attributes.normal!.getY(k), f = Math.max(0, Math.min(3.999, (4 * (inner[k]! - 180)) / 1100)), r = Math.floor(f) || 0;
      c.copy(RAMP[r]!).lerp(RAMP[r + 1]!, f - r || 0).multiplyScalar(1 - 0.65 * Math.sqrt(1 - up * up));
      color.set([c.r, c.g, c.b], k * 3);
    }
    geometry.setAttribute("color", new T.BufferAttribute(color, 3));
    geometry.setAttribute("uv", new T.BufferAttribute(new Float32Array(N * N * 2), 2));
    const group = new T.Group();
    const mesh = new T.Mesh(geometry);
    turf(mesh, west, north, N, STEP);
    mesh.position.set(west + SIZE / 2, 0, north + SIZE / 2);
    // A fringe that hung into a tunnel would be seen from inside it.
    group.add(mesh, hem(mesh, west, north, (x, z) => this.works.under(x, z, 16) !== null));
    const scenery = new T.Group();
    const trees = this.bald ? null : meadow(scenery, inner, dist, STEP, N, west, north, this.around(key), { brush: BRUSH, apart: this.light.apart, ground: (x: number, z: number) => this.works.shape(x, z) });
    group.add(scenery);
    onLayer(group, REAL);
    if (this.light.xray) {
      // The map is of the land as surveyed.
      const map = new T.Mesh(skin(this.wild.get(key)!), contours);
      map.position.copy(mesh.position);
      map.layers.set(XRAY);
      map.renderOrder = -2;
      group.add(map);
    }
    this.earth.add(group);
    group.updateMatrixWorld(true);
    this.tiles.set(key, { group, key, i, j, trees });
    // Shadows from the tiles around it may end on this one.
    for (let u = i - 1; u <= i + 1; u++) for (let v = j - 1; v <= j + 1; v++) this.tiles.get(`${u},${v}`)?.trees?.resettle();
    this.horizon?.cut(i, j, true);
    this.dress();
  }
  /** Runs of the path that pass near a tile, which is all the scrub needs to keep clear of. */
  private around(key: string) {
    const list = this.near.get(key) ?? [];
    return list.length ? this.loose.slice(Math.max(0, list[0]! - 2), list.at(-1)! + 3) : [];
  }

  private track(k: number) {
    if (this.chunks.has(k)) return;
    const group = new T.Group(), xray = new T.Group();
    const from = k * CHUNK, to = Math.min(this.end, from + CHUNK);
    const dip = this.dip && this.dip.origin < to && this.dip.origin + 60 > from ? this.dip.seats : null;
    const bed = (s: number) => {
      const p = this.at(s);
      if (dip) p.y += dip.rise(s);
      return p;
    };
    const all: number[][] = dip?.path ?? this.path;
    let a = 0, b = all.length;
    while (a < all.length - 1 && all[a + 1]![0]! < from - 1) a++;
    while (b > 1 && all[b - 2]![0]! > to + 1) b--;
    const { rails, ties } = lay(group, {
      from, to, gauge: this.gauge, fine: this.light.spikes,
      knots: all.slice(a, b).map((p) => p[0]!),
      at: bed,
      heading: (s: number) => this.heading(s),
      slope: dip?.difference ? (s: number) => (2 * dip.difference(s)) / (this.gauge + 0.0746) : undefined,
    });
    if (this.light.xray) {
      // The same rails and ties, sharing the geometry.
      for (const rail of rails) xray.add(new T.Mesh(rail.geometry, railGlow));
      const faint = new T.InstancedMesh(tieGeometry(), ghost.tie, ties.count);
      faint.instanceMatrix = ties.instanceMatrix;
      xray.add(faint);
      const middle: T.Vector3[] = [];
      for (let s = from; s < to; s += 8) middle.push(bed(s).sub(group.position));
      middle.push(bed(to).sub(group.position));
      xray.add(new T.Line(new T.BufferGeometry().setFromPoints(middle), centerline));
    }
    for (const t of this.works.tunnels) {
      const [a, b] = [Math.max(from, t.from), Math.min(to, t.to)];
      if (b <= a) continue;
      const inside = lining(t, a, b, (s: number) => this.at(s), (s: number) => this.heading(s), group.position);
      group.add(inside);
      if (!this.light.xray) continue;
      const outside = inside.geometry.clone();
      // The x-ray sees it from outside.
      outside.index!.array.reverse();
      xray.add(new T.Mesh(outside, ghost.tie));
    }
    // The ground beside it, up to 40 m out, waits for all the tiles it lies on.
    const under = new Set<string>();
    for (let s = from; s <= to; s += 40) {
      const { x, z } = this.at(s);
      for (const u of [-40, 40]) for (const v of [-40, 40]) under.add(`${Math.floor((x + u) / SIZE)},${Math.floor((z + v) / SIZE)}`);
    }
    if (!this.bald) this.bare.set(k, { group, tiles: [...under].filter((key) => this.known.has(key)) });
    for (const o of [...group.children, ...xray.children] as any[]) if (o.isInstancedMesh) o.computeBoundingSphere();
    onLayer(group, REAL);
    onLayer(xray, XRAY);
    if (this.light.xray) group.add(xray);
    this.land.add(group);
    group.updateMatrixWorld(true);
    this.chunks.set(k, group);
    this.dress();
  }

  private drop(group: T.Group) {
    group.removeFromParent();
    const gone = new Set<{ dispose(): void }>(), dug = this.dug.get(group);
    this.dug.delete(group);
    dug?.removeFromParent();
    for (const root of [group, dug]) root?.traverse((o: any) => {
      if (o.isInstancedMesh) gone.add(o);
      if (o.geometry && !o.geometry.userData.kept) gone.add(o.geometry);
      if (o.material && !landscapeMaterial(o.material) && !o.material.userData.kept) gone.add(o.material);
    });
    for (const g of gone) this.light.spend ? this.light.spend(g) : g.dispose();
  }
}

/** A tile's surface, less the squares with a corner that something else covers. */
function skin(h: Heights, covered?: Uint8Array) {
  const position = new Float32Array(N * N * 3), normal = new Float32Array(N * N * 3), index: number[] = [];
  const at = (x: number, y: number) => (y + 1) * W + x + 1, has = (o: number) => Number.isFinite(h[o]!) && !covered?.[o];
  for (let y = 0, k = 0; y < N; y++)
    for (let x = 0; x < N; x++, k++) {
      const o = at(x, y), m = h[o]!, or = (v: number) => (Number.isFinite(v) ? v : m);
      const dx = (or(h[o - 1]!) - or(h[o + 1]!)) / (2 * STEP), dz = (or(h[o - W]!) - or(h[o + W]!)) / (2 * STEP), l = Math.hypot(dx, 1, dz);
      position.set([x * STEP - SIZE / 2, Number.isFinite(m) ? m : 0, y * STEP - SIZE / 2], k * 3);
      normal.set([dx / l || 0, 1 / l || 1, dz / l || 0], k * 3);
      if (x === N - 1 || y === N - 1 || !has(o + 1) || !has(o + W)) continue;
      if (has(o)) index.push(k, k + N, k + 1);
      if (has(o + W + 1)) index.push(k + N, k + N + 1, k + 1);
    }
  const g = new T.BufferGeometry();
  g.setAttribute("position", new T.BufferAttribute(position, 3));
  g.setAttribute("normal", new T.BufferAttribute(normal, 3));
  g.setIndex(index);
  return g;
}

/** A fringe below a tile's edges, for where the coarser ground beyond doesn't quite meet it. */
function hem(tile: T.Mesh, west: number, north: number, skip: (x: number, z: number) => boolean) {
  const from = tile.geometry.attributes.position!, facing = tile.geometry.attributes.normal!;
  const position: number[] = [], normal: number[] = [], place: number[] = [], index: number[] = [];
  for (const side of [0, 1, 2, 3])
    for (let n = 0; n < N; n++) {
      const x = side < 2 ? n : side === 2 ? 0 : N - 1, y = side < 2 ? side * (N - 1) : n, k = y * N + x;
      for (const drop of [0, 25]) {
        position.push(from.getX(k), from.getY(k) - drop, from.getZ(k));
        normal.push(facing.getX(k), facing.getY(k), facing.getZ(k));
        place.push(west + x * STEP, north + y * STEP);
      }
      const a = position.length / 3 - 2;
      // Wound to be seen from outside the tile.
      if (n && !skip(west + x * STEP, north + y * STEP)) index.push(...(side === 1 || side === 2 ? [a - 2, a - 1, a, a - 1, a + 1, a] : [a - 2, a, a - 1, a - 1, a, a + 1]));
    }
  const g = new T.BufferGeometry();
  g.setAttribute("position", new T.Float32BufferAttribute(position, 3));
  g.setAttribute("normal", new T.Float32BufferAttribute(normal, 3));
  g.setAttribute("place", new T.Float32BufferAttribute(place, 2));
  g.setIndex(index);
  const mesh = new T.Mesh(g, tile.material);
  mesh.position.copy(tile.position);
  return mesh;
}

function unpack(bytes: Uint8Array) {
  if (bytes.length !== 2 * W * W) throw Error("A ground tile is incomplete");
  const raw = new Int16Array(W * W), out = new Float32Array(W * W);
  for (let y = 0, k = 0; y < W; y++)
    for (let x = 0; x < W; x++, k++) {
      const z = bytes[k]! | (bytes[k + W * W]! << 8), e = (z >>> 1) ^ -(z & 1);
      const guess = x && y ? raw[k - 1]! + raw[k - W]! - raw[k - W - 1]! : x ? raw[k - 1]! : y ? raw[k - W]! : 0;
      raw[k] = guess + e;
      out[k] = raw[k] === EMPTY ? NaN : raw[k]! / 10;
    }
  return out;
}
export { alignment } from "./align";
