/**
 * The country around the train: USGS ground in one-kilometre tiles, and the track on it. Tiles and
 * track are built as the train nears them and dropped behind it. The look of the ground, scrub,
 * ballast and rail is the simulator's (tools/public_rail/country.js); the graded shoulder beside the
 * track follows its mojave.js. Everything is drawn twice: once in daylight, once as the x-ray's map.
 */
import * as T from "three";
import calc from "../../../tools/public_rail/traction.js";
import suspension from "../../../tools/public_rail/suspension.js";
import { landscapeMaterial, meadow, railhead, roadbed, sleeper, spikeHeads, timbering, turf } from "../../../tools/public_rail/country.js";
import { REAL, XRAY, contours, ghost, rail as railGlow, route as centerline } from "./look";

const N = 101, W = N + 2, STEP = 10, SIZE = 1000;
const EMPTY = -32768;
const CHUNK = 400;
const TIE = 0.62;

export const onLayer = (root: T.Object3D, layer: number) => root.traverse((o: T.Object3D) => o.layers.set(layer));
type Tile = { group: T.Group; key: string; i: number; j: number };
type Heights = Float32Array;

const RAMP = [0x506945, 0x86864d, 0xb1985d, 0xc7ac74, 0xe2c593].map((c) => new T.Color(c));

export class World {
  /** Holds real coordinates; it is moved so the train stays near the renderer's origin. */
  readonly land = new T.Group();
  readonly base = new T.Vector3();
  readonly end: number;
  onChange = () => {};
  private tiles = new Map<string, Tile>();
  private heights = new Map<string, Promise<Heights | null>>();
  private ready = new Map<string, Heights>();
  private chunks = new Map<number, T.Group>();
  private near = new Map<string, number[]>();
  private queue: { key: string; far: number; run: () => void }[] = [];
  private wanted = new Set<string>();
  private dip: { origin: number; input: any; seats: any } | null = null;
  private spikes = new Set<T.InstancedMesh>();
  private tie = sleeper();
  private cube = new T.BoxGeometry();
  private plate = new T.MeshStandardMaterial({ color: 0x473629, roughness: 0.76 });

  constructor(
    scene: T.Scene,
    readonly route: any,
    private gauge: number,
    private ground: string,
    private known: Set<string>,
    private light: { grass: number; spikes: boolean },
  ) {
    scene.add(this.land);
    this.end = route.end;
    route.path.forEach(([, x, z]: number[], k: number) => {
      // A point grades the ground up to 55 m away, so it belongs to every tile within reach.
      for (const i of new Set([Math.floor((x! - 65) / SIZE), Math.floor((x! + 65) / SIZE)]))
        for (const j of new Set([Math.floor((z! - 65) / SIZE), Math.floor((z! + 65) / SIZE)])) {
          const key = `${i},${j}`;
          if (!this.near.has(key)) this.near.set(key, []);
          this.near.get(key)!.push(k);
        }
    });
  }

  /** The railhead at a station, in metres east, up and south of the line's own origin. */
  at(s: number) {
    const [x, y, z] = calc.pose(this.route.path, Math.min(this.end, Math.max(0, s)));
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

  /** Bare ground height under a point, for keeping the camera above it. */
  floor(x: number, z: number) {
    const i = Math.floor(x / SIZE), j = Math.floor(z / SIZE);
    const h = this.ready.get(`${i},${j}`);
    if (!h) return -Infinity;
    const u = (x - i * SIZE) / STEP + 1, v = (z - j * SIZE) / STEP + 1, a = Math.floor(u), b = Math.floor(v);
    const f = (p: number, q: number) => h[q * W + p]!;
    const y = (f(a, b) * (a + 1 - u) + f(a + 1, b) * (u - a)) * (b + 1 - v) + (f(a, b + 1) * (a + 1 - u) + f(a + 1, b + 1) * (u - a)) * (v - b);
    return Number.isFinite(y) ? y : -Infinity;
  }

  /** Dips the rails for the wheel-lift trial, where the solver has them. */
  setDip(origin: number, input: any | null) {
    if (JSON.stringify(input) === JSON.stringify(this.dip?.input ?? null)) return;
    const was = this.dip;
    this.dip = input && { origin, input, seats: suspension.seats(this.route.path, origin, input) };
    // Track is laid again where the dip is now, and where it was.
    for (const k of new Set([was, this.dip].flatMap((d) => (d ? [Math.floor(d.origin / CHUNK), Math.floor(d.origin / CHUNK) + 1] : [])))) {
      const old = this.chunks.get(k);
      if (!old) continue;
      this.drop(old);
      this.chunks.delete(k);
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
    for (const [key, tile] of this.tiles) if (!want.has(key)) (this.drop(tile.group), this.tiles.delete(key));
    this.queue = this.queue.filter((q) => q.key.startsWith("t") || want.has(q.key));
    for (const [key, far] of want) {
      if (this.tiles.has(key) || this.queue.some((q) => q.key === key)) continue;
      void this.fetch(key).then((h) => {
        if (!h || this.tiles.has(key) || !this.wanted.has(key) || this.queue.some((q) => q.key === key)) return;
        this.queue.push({ key, far: far + 60, run: () => this.lay(key, h) });
        this.onChange();
      });
    }
    // Track: everything under the train at once, then ahead and behind, as far as the ground goes.
    const lo = Math.max(0, Math.floor((from - reach * 1.6) / CHUNK)), hi = Math.floor(Math.min(this.end - 1, to + reach * 1.6) / CHUNK);
    for (const [k, group] of this.chunks) if (k < lo || k > hi) (this.drop(group), this.chunks.delete(k));
    this.queue = this.queue.filter((q) => !q.key.startsWith("t") || (+q.key.slice(1) >= lo && +q.key.slice(1) <= hi));
    for (let k = lo; k <= hi; k++) {
      const key = `t${k}`;
      const far = Math.max(from - (k + 1) * CHUNK, k * CHUNK - to, 0);
      if (!this.chunks.has(k) && !this.queue.some((q) => q.key === key)) this.queue.push({ key, far, run: () => this.track(k) });
    }
    this.queue.sort((a, b) => a.far - b.far);
  }
  /** Draws the smallest track hardware only beside the camera. */
  detail(eye: T.Vector3, reach: number) {
    for (const s of this.spikes) s.visible = s.userData.at.distanceTo(eye) < reach;
  }
  /** Builds what is waiting until `ms` have gone by. Says whether anything was built. */
  pump(ms: number) {
    const stop = performance.now() + ms;
    let built = false;
    while (this.queue.length && (!built || performance.now() < stop)) {
      this.queue.shift()!.run();
      built = true;
    }
    return built;
  }
  get waiting() {
    return this.queue.length;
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
          const out = this.grade55(key, unpack(bytes));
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
  /** Cuts and fills the ground to meet the roadbed. Under the upper crossing the hill is left alone. */
  private grade55(key: string, natural: Float32Array) {
    const [i, j] = key.split(",").map(Number) as [number, number];
    const west = i * SIZE - STEP, north = j * SIZE - STEP;
    const height = natural.slice(), dist = new Float32Array(W * W).fill(55);
    const below = this.route.cross[0];
    for (const k of this.near.get(key) ?? []) {
      const [s, x, z, h] = this.route.path[k];
      if (Math.abs(s - below) < 75) continue;
      const cx = (x - west) / STEP, cy = (z - north) / STEP;
      for (let y = Math.max(0, Math.floor(cy) - 5); y <= Math.min(W - 1, cy + 6); y++)
        for (let u = Math.max(0, Math.floor(cx) - 5); u <= Math.min(W - 1, cx + 6); u++) {
          const at = y * W + u, d = Math.hypot(cx - u, cy - y) * STEP;
          if (d >= dist[at]!) continue;
          dist[at] = d;
          const w = Math.min(1, (55 - d) / 35);
          height[at] = natural[at]! * (1 - w) + (h - 0.81) * w;
        }
    }
    this.distance.set(key, dist);
    return height;
  }

  private lay(key: string, h: Heights) {
    if (this.tiles.has(key)) return;
    const [i, j] = key.split(",").map(Number) as [number, number];
    const west = i * SIZE, north = j * SIZE;
    const geometry = new T.BufferGeometry();
    const position = new Float32Array(N * N * 3), normal = new Float32Array(N * N * 3), color = new Float32Array(N * N * 3);
    const inner = new Float32Array(N * N), dist = new Float32Array(N * N);
    const wide = this.distance.get(key)!;
    const c = new T.Color();
    for (let y = 0, k = 0; y < N; y++)
      for (let x = 0; x < N; x++, k++) {
        const o = (y + 1) * W + x + 1, m = h[o]!;
        const or = (v: number) => (Number.isFinite(v) ? v : m);
        inner[k] = m;
        dist[k] = wide[o]!;
        const dx = (or(h[o - 1]!) - or(h[o + 1]!)) / (2 * STEP), dz = (or(h[o - W]!) - or(h[o + W]!)) / (2 * STEP), l = Math.hypot(dx, 1, dz);
        position.set([x * STEP - SIZE / 2, Number.isFinite(m) ? m : 0, y * STEP - SIZE / 2], k * 3);
        normal.set([dx / l, 1 / l, dz / l], k * 3);
        const f = Math.max(0, Math.min(3.999, (4 * (m - 180)) / 1100)), r = Math.floor(f) || 0;
        c.copy(RAMP[r]!).lerp(RAMP[r + 1]!, f - r || 0).multiplyScalar(1 - 0.65 * Math.min(1, Math.hypot(dx, dz) / l));
        color.set([c.r, c.g, c.b], k * 3);
      }
    const index: number[] = [];
    for (let y = 0; y < N - 1; y++)
      for (let x = 0; x < N - 1; x++) {
        const a = y * N + x, b = a + N;
        if (Number.isFinite(inner[a]! + inner[b]! + inner[a + 1]!)) index.push(a, b, a + 1);
        if (Number.isFinite(inner[b]! + inner[b + 1]! + inner[a + 1]!)) index.push(b, b + 1, a + 1);
      }
    geometry.setAttribute("position", new T.BufferAttribute(position, 3));
    geometry.setAttribute("normal", new T.BufferAttribute(normal, 3));
    geometry.setAttribute("color", new T.BufferAttribute(color, 3));
    geometry.setAttribute("uv", new T.BufferAttribute(new Float32Array(N * N * 2), 2));
    geometry.setIndex(index);
    const group = new T.Group();
    const mesh = new T.Mesh(geometry);
    turf(mesh, west, north, N, STEP);
    mesh.position.set(west + SIZE / 2, 0, north + SIZE / 2);
    group.add(mesh);
    const scenery = new T.Group();
    meadow(scenery, inner, dist, STEP, N, west, north, this.around(key));
    scenery.traverse((o: any) => {
      if (o.isLOD) o.levels[1].distance = this.light.grass;
    });
    group.add(scenery);
    onLayer(group, REAL);
    const map = new T.Mesh(geometry, contours);
    map.position.copy(mesh.position);
    map.layers.set(XRAY);
    group.add(map);
    this.land.add(group);
    group.updateMatrixWorld(true);
    this.tiles.set(key, { group, key, i, j });
  }
  /** Runs of the path that pass near a tile, which is all the scrub needs to keep clear of. */
  private around(key: string) {
    const list = this.near.get(key) ?? [];
    return list.length ? this.route.path.slice(Math.max(0, list[0]! - 2), list.at(-1)! + 3) : [];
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
    const all = dip?.path ?? this.route.path;
    let a = 0, b = all.length;
    while (a < all.length - 1 && all[a + 1][0] < from - 1) a++;
    while (b > 1 && all[b - 2][0] > to + 1) b--;
    roadbed(group, all.slice(a, b), from, to, bed, (s: number) => this.heading(s), this.gauge, dip?.difference);
    const first = Math.ceil(from / TIE), last = Math.ceil(to / TIE);
    const ties = new T.InstancedMesh(this.tie, timbering, last - first);
    const plates = new T.InstancedMesh(this.cube, this.plate, ties.count * 2);
    const tie = new T.Object3D(), foot = new T.Object3D(), shade = new T.Color();
    tie.scale.set(0.2, 0.15, 2.62);
    foot.scale.set(0.185, 0.016, 0.34);
    ties.receiveShadow = plates.receiveShadow = true;
    for (let n = 0; n < ties.count; n++) {
      const s = (first + n) * TIE;
      tie.position.copy(bed(s));
      tie.position.y -= 0.24;
      tie.quaternion.copy(alignment(this.heading(s)));
      if (dip?.difference) tie.rotateX(-Math.atan((2 * dip.difference(s)) / (this.gauge + 0.074)));
      tie.updateMatrix();
      ties.setMatrixAt(n, tie.matrix);
      ties.setColorAt(n, shade.setScalar(0.54 + 0.68 * (0.5 + 0.5 * Math.sin((first + n) * 783.31))));
      for (const side of [-1, 1]) {
        foot.position.set(0, 0.083, (side * (this.gauge + 0.074)) / 2).applyQuaternion(tie.quaternion).add(tie.position);
        foot.quaternion.copy(tie.quaternion);
        foot.updateMatrix();
        plates.setMatrixAt(2 * n + (side + 1) / 2, foot.matrix);
      }
    }
    group.add(ties, plates);
    // Spike heads only matter up close, so each short stretch of them can be switched off.
    if (this.light.spikes)
      for (let n = 0; n < plates.count; n += 160) {
        const heads = spikeHeads(plates, n, Math.min(plates.count, n + 160));
        heads.userData.at = this.at((first + n / 2 + 40) * TIE);
        heads.visible = false;
        this.spikes.add(heads);
        group.add(heads);
      }
    // The same rails and ties for the x-ray, sharing the geometry.
    for (const mesh of [...group.children] as any[]) {
      if (mesh.isInstancedMesh) continue;
      const steel = mesh.material === railhead || !mesh.material.map;
      if (steel) xray.add(new T.Mesh(mesh.geometry, railGlow));
    }
    const faint = new T.InstancedMesh(this.tie, ghost.tie, ties.count);
    faint.instanceMatrix = ties.instanceMatrix;
    xray.add(faint);
    const middle: T.Vector3[] = [];
    for (let s = from; s < to; s += 8) middle.push(bed(s));
    middle.push(bed(to));
    xray.add(new T.Line(new T.BufferGeometry().setFromPoints(middle), centerline));
    for (const o of [...group.children, ...xray.children] as any[]) if (o.isInstancedMesh) o.computeBoundingSphere();
    onLayer(group, REAL);
    onLayer(xray, XRAY);
    group.add(xray);
    this.land.add(group);
    group.updateMatrixWorld(true);
    this.chunks.set(k, group);
  }

  private drop(group: T.Object3D) {
    group.removeFromParent();
    const gone = new Set<{ dispose(): void }>();
    group.traverse((o: any) => {
      this.spikes.delete(o);
      if (o.isInstancedMesh) gone.add(o);
      if (o.geometry && o.geometry !== this.tie && o.geometry !== this.cube) gone.add(o.geometry);
      if (o.material && !landscapeMaterial(o.material) && o.material !== this.plate && !o.material.userData.kept) gone.add(o.material);
    });
    for (const g of gone) g.dispose();
  }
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
const UP = new T.Vector3(), RIGHT = new T.Vector3(), BASIS = new T.Matrix4();
/** Turns +X to run along the track, with the ties level across it. */
export function alignment(dir: T.Vector3, out = new T.Quaternion()) {
  RIGHT.set(-dir.z, 0, dir.x).normalize();
  UP.crossVectors(RIGHT, dir);
  return out.setFromRotationMatrix(BASIS.makeBasis(dir, UP, RIGHT));
}
