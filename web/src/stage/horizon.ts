/**
 * The mountains around the line, from the same USGS survey as the ground beside it, averaged over
 * 100-metre cells. They are drawn in blocks that get coarser with distance; the shading keeps all of it.
 * Trees stand on the nearer ones, a square kilometre at a time.
 */
import * as T from "three";
import { growOne, woodland } from "../../../tools/public_rail/flora.js";
import { distantGround, distantLand, hills } from "../../../tools/public_rail/soil.js";
import { REAL } from "./look";
import type { Grove, Relief } from "./relief";

const CELLS = 64, SIZE = 1000;
/** Trees stand this many metres out on a desktop. From there one is about four pixels high. */
const WOODS = 4200;
interface Block {
  mesh: T.Mesh;
  every: number;
}

export class Horizon {
  private blocks = new Map<string, Block>();
  private queue: { key: string; far: number; run: () => void }[] = [];
  private made: T.DataTexture;
  private west: number;
  private north: number;
  private across: number;
  private last = new T.Vector2(Infinity, 0);
  /** Square kilometres with trees, or null while they are asked for. */
  private groves = new Map<string, T.Group | null>();
  /** Square kilometres with finer ground of their own. */
  private fields = new Set<string>();
  private asked: { i: number; j: number }[] = [];
  private busy = false;

  constructor(
    private land: T.Group,
    private map: Relief,
    /** How far each level of detail reaches, against a desktop's. */
    private fine: number,
    /** Has a square kilometre planted. `wooded` takes the answer. */
    private ask: ((i: number, j: number) => void) | null,
    private spend: (g: { dispose(): void }) => void = (g) => g.dispose(),
  ) {
    const { west, north, step, wide, high, shape, woods } = map;
    const picture = (data: Uint8Array) => {
      const t = new T.DataTexture(data, wide, high);
      t.minFilter = t.magFilter = T.LinearFilter;
      t.needsUpdate = true;
      return t;
    };
    this.west = Math.floor(west / SIZE);
    this.north = Math.floor(north / SIZE);
    this.across = Math.ceil((wide * step) / SIZE) + 1;
    const down = Math.ceil((high * step) / SIZE) + 1;
    this.made = new T.DataTexture(new Uint8Array(this.across * down), this.across, down, T.RedFormat);
    this.made.unpackAlignment = 1;
    this.made.needsUpdate = true;
    distantLand.shape.value = picture(shape);
    // The sun's half of it is for everything in the scene.
    const sunny = hills.uHills.value;
    sunny.dispose();
    Object.assign(sunny, { image: { data: shape, width: wide, height: high }, minFilter: T.LinearFilter, magFilter: T.LinearFilter, needsUpdate: true });
    distantLand.woods.value = picture(woods);
    distantLand.reach.value = WOODS * fine;
    distantLand.box.value.set(west - step / 2, north - step / 2, wide * step, high * step);
    distantLand.made.value = this.made;
    distantLand.tiles.value.set(this.west, this.north, this.across, down);
  }
  /** Says where the hills are now that the scene's origin is at `base`, and whether it's evening. */
  shade(base: T.Vector3, late: number) {
    const [west, north, wide, high] = distantLand.box.value.toArray() as [number, number, number, number];
    hills.uHillBox.value.set(west - base.x, north - base.z, 1 / wide, 1 / high);
    hills.uHillLate.value.x = late;
  }
  /** Leaves out a square kilometre while its own finer ground is there. */
  cut(i: number, j: number, there: boolean) {
    this.fields[there ? "add" : "delete"](`${i},${j}`);
    this.mark(i, j);
  }
  /** Tells the ground's shader what a square kilometre has now. */
  private mark(i: number, j: number) {
    const key = `${i},${j}`, fine = this.fields.has(key), trees = this.groves.get(key);
    if (trees) trees.visible = !fine;
    (this.made.image.data as Uint8Array)[(j - this.north) * this.across + i - this.west] = fine ? 255 : trees ? 128 : 0;
    this.made.needsUpdate = true;
  }
  /** Asks for the trees around a place, nearest first, and drops those left behind. Bare ground has none. */
  private forest(x: number, z: number) {
    if (!this.ask) return;
    const reach = WOODS * this.fine, want: { key: string; i: number; j: number; far: number }[] = [];
    const ci = Math.floor(x / SIZE), cj = Math.floor(z / SIZE), span = Math.ceil(reach / SIZE) + 1;
    for (let i = Math.max(this.west, ci - span); i <= Math.min(this.west + this.across - 1, ci + span); i++)
      for (let j = Math.max(this.north, cj - span); j <= Math.min(this.north + this.made.image.height - 1, cj + span); j++) {
        const far = Math.hypot(Math.max(i * SIZE - x, 0, x - (i + 1) * SIZE), Math.max(j * SIZE - z, 0, z - (j + 1) * SIZE));
        // A little beyond, since the camera isn't where the train is and this is only asked now and then.
        if (far < reach + 700) want.push({ key: `${i},${j}`, i, j, far });
      }
    const keys = new Set(want.map((w) => w.key));
    for (const [key, trees] of this.groves) {
      if (keys.has(key)) continue;
      this.groves.delete(key);
      if (!trees) continue;
      trees.removeFromParent();
      for (const o of trees.children) this.spend((o as T.Mesh).geometry);
      const [i, j] = key.split(",").map(Number) as [number, number];
      this.mark(i, j);
    }
    this.asked = want.filter((w) => !this.groves.has(w.key)).sort((p, q) => p.far - q.far);
    if (!this.busy) this.next();
  }
  private next() {
    const one = this.ask ? this.asked.shift() : undefined;
    this.busy = !!one;
    if (!one) return;
    this.groves.set(`${one.i},${one.j}`, null);
    this.ask!(one.i, one.j);
  }
  /** Stands the trees that were asked for on their ground. */
  wooded(grove: Grove) {
    // Every species is grown before the first trees stand. Grown all at once that is most of a second, so each
    // species gets its own task here, and the stage's idle loop may already have grown some.
    if (growOne()) return void setTimeout(() => this.wooded(grove), 0);
    const { i, j, trees } = grove;
    const key = `${i},${j}`;
    // The train may have left them behind meanwhile.
    if (this.groves.get(key) === null) {
      const group = woodland(trees);
      group.traverse((o: T.Object3D) => o.layers.set(REAL));
      this.groves.set(key, group);
      this.land.add(group);
      group.updateMatrixWorld(true);
      this.mark(i, j);
    }
    this.next();
  }
  /** Plants no more, because nobody is left to do it. */
  retire() {
    this.ask = null;
    this.asked = [];
    this.busy = false;
  }
  /** Takes it all away. */
  clear() {
    this.retire();
    this.queue = [];
    for (const { mesh } of this.blocks.values()) (mesh.removeFromParent(), this.spend(mesh.geometry));
    for (const trees of this.groves.values()) (trees?.removeFromParent(), trees?.children.forEach((o) => this.spend((o as T.Mesh).geometry)));
    this.blocks.clear();
    this.groves.clear();
    this.spend(this.made);
    for (const t of [distantLand.shape, distantLand.woods] as { value: any }[]) this.spend(t.value);
  }
  /** Asks for the blocks as they should be with the train here. */
  need(x: number, z: number) {
    if (this.last.distanceTo(new T.Vector2(x, z)) < 900) return;
    this.last.set(x, z);
    const { west, north, step, wide, high } = this.map, size = CELLS * step;
    this.queue = [];
    for (let a = 0; a * CELLS < wide - 1; a++)
      for (let b = 0; b * CELLS < high - 1; b++) {
        const u = west + a * size, v = north + b * size;
        const far = Math.hypot(Math.max(u - x, 0, x - u - size), Math.max(v - z, 0, z - v - size)) / this.fine;
        // Trees are planted on the full survey, so the ground they stand on has to be all of it.
        const every = far < WOODS + 1600 ? 1 : far < 11000 ? 2 : far < 26000 ? 4 : 8, key = `${a},${b}`;
        if (this.blocks.get(key)?.every !== every) this.queue.push({ key, far, run: () => this.build(a, b, every) });
      }
    this.queue.sort((p, q) => p.far - q.far);
    this.forest(x, z);
  }
  get waiting() {
    return this.queue.length + this.asked.length + Number(this.busy);
  }
  /** Builds a waiting block. Says whether there was one. */
  pump() {
    const one = this.queue.shift();
    one?.run();
    return !!one;
  }
  private build(a: number, b: number, every: number) {
    const { west, north, step, wide, high, heights } = this.map, key = `${a},${b}`;
    const line = (from: number, last: number) => {
      const out: number[] = [];
      for (let k = from; k < Math.min(from + CELLS, last); k += every) out.push(k);
      return [...out, Math.min(from + CELLS, last)];
    };
    const xs = line(a * CELLS, wide - 1), zs = line(b * CELLS, high - 1), w = xs.length, h = zs.length;
    const cx = west + a * CELLS * step, cz = north + b * CELLS * step;
    const position: number[] = [], place: number[] = [], index: number[] = [];
    const add = (i: number, j: number, drop: number) => {
      const x = xs[i]! * step, z = zs[j]! * step;
      position.push(x + west - cx, heights[zs[j]! * wide + xs[i]!]! - drop, z + north - cz);
      place.push(x + west, z + north);
      return position.length / 3 - 1;
    };
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) add(i, j, 0);
    for (let j = 0; j < h - 1; j++)
      for (let i = 0; i < w - 1; i++) {
        const k = j * w + i;
        index.push(k, k + w, k + 1, k + w, k + w + 1, k + 1);
      }
    // A hem below each edge, where a coarser neighbour's edge doesn't quite meet this one.
    const hem = (edge: [number, number][]) => {
      let top = -1, low = -1;
      for (const [i, j] of edge) {
        const t = j * w + i, l = add(i, j, 30 * every);
        if (top >= 0) index.push(top, low, t, low, l, t);
        top = t;
        low = l;
      }
    };
    hem(xs.map((_, i) => [i, 0]));
    hem(xs.map((_, i) => [i, h - 1]));
    hem(zs.map((_, j) => [0, j]));
    hem(zs.map((_, j) => [w - 1, j]));
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.Float32BufferAttribute(position, 3));
    g.setAttribute("place", new T.Float32BufferAttribute(place, 2));
    // The shader reads which way the ground faces from the picture.
    g.setAttribute("normal", new T.Float32BufferAttribute(position.map((_, k) => Number(k % 3 === 1)), 3));
    g.setIndex(index);
    const mesh = new T.Mesh(g, distantGround);
    mesh.position.set(cx, 0, cz);
    mesh.layers.set(REAL);
    const old = this.blocks.get(key)?.mesh;
    old?.removeFromParent();
    if (old) this.spend(old.geometry);
    this.blocks.set(key, { mesh, every });
    this.land.add(mesh);
    mesh.updateMatrixWorld(true);
  }
}
