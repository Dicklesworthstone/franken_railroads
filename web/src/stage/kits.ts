/**
 * Parts cast ahead of time. Casting the train's parts from their distance fields, and thinning them for the far
 * shots, took seven seconds of the page's own thread before the first picture. scripts/kit_bake.mjs records what
 * kit() and thin() make, from this same code, into one file; the page reads it back before the first train is built.
 *
 * The file holds two kinds of entry. A whole part is handed out by kit() instead of being cast. It is worth its
 * bytes only where casting is slow for its size, so the bake keeps the slow ones: the trucks, not the long smooth
 * shell. For every other part the file holds only the thinned versions of its meshes, by their order in the part
 * and checked by their corner counts, and the page casts the part itself and skips the thinning.
 *
 * A whole part is kept only if its materials all exist before any part is made, because the page has to find the
 * same material again; a part that makes its own (the lettered car bodies) is always cast. Each material is found
 * by its type and settings among `surfaces`, in the order they were made.
 */
import * as T from "three";
import { kitStore, owned, surfaces } from "../../../tools/public_rail/forge.js";
import { thinStore } from "./train";

const MAGIC = "FRRKITS2";
/**
 * An array in the file. `same` is set when every element is that one value, and nothing is stored. Arrays of
 * four-byte numbers are stored a byte plane at a time (every first byte, then every second, ...), which gzip packs
 * far tighter than the numbers themselves; it changes no bit of them.
 */
type Bytes = { at: number; n: number; type: string; same?: number; planes?: true; steps?: number };
/**
 * Normals and colours only shade, so they are kept in sixteen-bit steps (1/32767 of a unit normal, 1/65535 of a
 * colour), far finer than any screen shows; positions and indices are kept exactly.
 */
const FINE: Record<string, [low: number, Type: typeof Int16Array | typeof Uint16Array]> = { normal: [-1, Int16Array], color: [0, Uint16Array] };
interface Geo {
  attrs: { name: string; size: number; norm: boolean; data: Bytes }[];
  index: Bytes | null;
  groups: { start: number; count: number; materialIndex?: number }[];
  ud: unknown;
  sphere: number[] | null;
}
interface Node {
  t: "g" | "o" | "m";
  name: string;
  p: number[];
  q: number[];
  s: number[];
  visible: boolean;
  cast: boolean;
  receive: boolean;
  culled: boolean;
  order: number;
  layers: number;
  ud: unknown;
  geo?: number;
  mat?: string | string[];
  c: Node[];
}
/** The thinned versions of one mesh: its place among the part's meshes, its corner count, and an index per error. */
type Thinned = [ordinal: number, corners: number, levels: [error: number, index: Bytes][]];
interface Header {
  source: string;
  /** Whole parts, with their meshes in `geos`. */
  kits: Record<string, Node>;
  geos: Geo[];
  /** Thinned meshes for each part, whole or cast on the page. */
  thinned: Record<string, Thinned[]>;
}

/** A name for each material that exists now, the same on every page made from the same code. */
function materialNames() {
  const count = new Map<string, number>(), names = new Map<T.Material, string>();
  for (const m of surfaces as Set<any>) {
    const sig = [m.type, m.color?.getHexString() ?? "", m.emissive?.getHexString() ?? "", m.roughness ?? "", m.metalness ?? "", m.vertexColors, m.transparent, m.opacity, m.side, m.alphaTest, !!m.map, m.blending, m.depthWrite, Object.keys(m.defines ?? {}).sort().join(",")].join("|");
    const n = count.get(sig) ?? 0;
    count.set(sig, n + 1);
    names.set(m, `${sig}#${n}`);
  }
  return names;
}
/** A part's meshes' geometries, each once, in the order traverse() meets them. */
function geometries(o: T.Object3D) {
  const seen = new Set<T.BufferGeometry>();
  o.traverse((m: any) => m.isMesh && seen.add(m.geometry));
  return [...seen];
}
const ARRAYS: Record<string, unknown> ={ Float32Array, Uint32Array, Uint16Array, Int16Array, Int32Array, Uint8Array, Int8Array };
type Typed = ArrayBufferView & { length: number };

/** Watches kit() and thin() and keeps what they make, and how long each part took to cast. */
export function record() {
  const names = materialNames();
  const made = new Map<string, { root: T.Object3D; ms: number; whole: string | null }>();
  const thins = new Map<T.BufferGeometry, Map<number, Uint32Array>>();
  const started: number[] = [];
  kitStore.get = () => void started.push(performance.now());
  kitStore.put = (key: string, root: T.Object3D) => {
    const ms = performance.now() - started.pop()!;
    // Parts cast inside this one are counted in its time as well as their own.
    let whole: string | null = null;
    root.traverse((o: any) => {
      if (whole) return;
      if (!(o.isMesh && o.type === "Mesh") && !o.isGroup && o.type !== "Object3D") whole = `a ${o.type} can't be kept`;
      else if (!o.matrixAutoUpdate) whole = "an object keeps its own matrix";
      else if (o.isMesh) for (const m of [o.material].flat()) if (!names.has(m)) whole = `material ${m.type} is made with the part`;
    });
    made.set(key, { root, ms, whole });
  };
  thinStore.put = (g, error, index) => {
    if (!thins.has(g)) thins.set(g, new Map());
    thins.get(g)!.set(error, index.slice());
  };

  return {
    /** How long each part took and how many bytes it would take whole, with why it can't be kept whole. */
    parts() {
      return [...made].map(([key, { root, ms, whole }]) => ({
        key,
        ms,
        bytes: geometries(root).reduce((s, g) => s + Object.values(g.attributes).reduce((t, a: any) => t + a.array.byteLength, 0) + (g.index?.array.byteLength ?? 0), 0),
        why: whole,
      }));
    },
    /** The file: whole parts for `keys`, thinned meshes for every part. */
    pack(source: string, keys: string[]): Uint8Array {
      const blobs: Uint8Array[] = [];
      let size = 0;
      const put = (a: Typed): Bytes => {
        const type = a.constructor.name, n = a.length, values = a as unknown as ArrayLike<number>;
        if (n && Array.prototype.every.call(values, (v: number) => Object.is(v, values[0]))) return { at: 0, n, type, same: values[0]! };
        const at = size, raw = new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
        let stored = raw;
        const planes = (a as any).BYTES_PER_ELEMENT === 4;
        if (planes) {
          stored = new Uint8Array(raw.length);
          for (let i = 0; i < n; i++) for (let k = 0; k < 4; k++) stored[k * n + i] = raw[i * 4 + k]!;
        }
        blobs.push(stored);
        size += stored.byteLength;
        const pad = (4 - (size % 4)) % 4;
        if (pad) blobs.push(new Uint8Array(pad)), (size += pad);
        return planes ? { at, n, type, planes: true } : { at, n, type };
      };
      /** A normal or colour in sixteen-bit steps, if every value is in its range. Read back as Float32Array. */
      const fine = (a: Float32Array, [lo, Type]: (typeof FINE)[string] & {}): Bytes | null => {
        const top = Type === Int16Array ? 32767 : 65535, q = new Type(a.length);
        for (let i = 0; i < a.length; i++) {
          if (!(a[i]! >= lo && a[i]! <= 1)) return null;
          q[i] = Math.round(a[i]! * top);
        }
        return { ...put(q), steps: top };
      };
      const json = (v: unknown) => JSON.parse(JSON.stringify(v ?? {}));
      const geos: Geo[] = [], geoIndex = new Map<T.BufferGeometry, number>();
      const geometry = (g: T.BufferGeometry) => {
        if (!geoIndex.has(g)) {
          if (Object.keys(g.morphAttributes).length) throw Error("a geometry has morph targets");
          const s = g.boundingSphere;
          geos.push({
            attrs: Object.entries(g.attributes).map(([name, a]: [string, any]) => ({ name, size: a.itemSize, norm: a.normalized, data: (FINE[name] && a.array instanceof Float32Array && fine(a.array, FINE[name]!)) || put(a.array) })),
            index: g.index ? put(g.index.array as Typed) : null,
            groups: g.groups.map((x) => ({ ...x })),
            ud: json(g.userData),
            sphere: s ? [s.center.x, s.center.y, s.center.z, s.radius] : null,
          });
          geoIndex.set(g, geos.length - 1);
        }
        return geoIndex.get(g)!;
      };
      const node = (o: any): Node => ({
        t: o.isMesh ? "m" : o.isGroup ? "g" : "o",
        name: o.name,
        p: o.position.toArray(),
        q: o.quaternion.toArray(),
        s: o.scale.toArray(),
        visible: o.visible,
        cast: o.castShadow,
        receive: o.receiveShadow,
        culled: o.frustumCulled,
        order: o.renderOrder,
        layers: o.layers.mask,
        ud: json(o.userData),
        ...(o.isMesh ? { geo: geometry(o.geometry), mat: Array.isArray(o.material) ? o.material.map((m: T.Material) => names.get(m)!) : names.get(o.material)! } : {}),
        c: o.children.map(node),
      });
      const kits: Record<string, Node> = {}, thinned: Record<string, Thinned[]> = {};
      for (const key of keys) {
        const part = made.get(key);
        if (part && !part.whole) kits[key] = node(part.root);
      }
      for (const [key, { root }] of made) {
        const rows: Thinned[] = [];
        geometries(root).forEach((g, ordinal) => {
          const levels = thins.get(g);
          if (levels?.size) rows.push([ordinal, g.attributes.position!.count, [...levels].map(([e, index]) => [e, put(index)])]);
        });
        if (rows.length) thinned[key] = rows;
      }
      const header = new TextEncoder().encode(JSON.stringify({ source, kits, geos, thinned } satisfies Header));
      const head = 8 + 4 + header.length, pad = (4 - (head % 4)) % 4, out = new Uint8Array(head + pad + size);
      out.set(new TextEncoder().encode(MAGIC), 0);
      new DataView(out.buffer).setUint32(8, header.length + pad, true);
      out.set(header, 12);
      out.fill(0x20, head, head + pad);
      let at = head + pad;
      for (const b of blobs) out.set(b, at), (at += b.byteLength);
      return out;
    },
  };
}

/** Has kit() and thin() take parts from `file` before casting them. Returns how many whole parts it holds. */
export function install(file: ArrayBuffer, source: string) {
  const bytes = new Uint8Array(file);
  if (new TextDecoder().decode(bytes.subarray(0, 8)) !== MAGIC) throw Error("That isn't a file of parts");
  const length = new DataView(file).getUint32(8, true), base = 12 + length;
  const header = JSON.parse(new TextDecoder().decode(bytes.subarray(12, base))) as Header;
  if (header.source !== source) throw Error("The parts were cast from other code");
  const materials = new Map([...materialNames()].map(([m, name]) => [name, m]));
  const view = (b: Bytes) => {
    const Type = ARRAYS[b.type] as any;
    if (!Type) throw Error(`unknown array ${b.type}`);
    if (b.same !== undefined) return new Type(b.n).fill(b.same);
    if (!b.planes) return new Type(file, base + b.at, b.n);
    const out = new Type(b.n), to = new Uint8Array(out.buffer), n = b.n;
    const from = bytes.subarray(base + b.at, base + b.at + 4 * n);
    for (let k = 0; k < 4; k++) for (let i = 0, j = k * n; i < n; i++, j++) to[i * 4 + k] = from[j]!;
    return out;
  };
  const made = new Map<number, T.BufferGeometry>(), thinned = new WeakMap<T.BufferGeometry, Map<number, Uint32Array>>();
  function geometry(i: number) {
    let g = made.get(i);
    if (g) return g;
    const d = header.geos[i]!;
    g = new T.BufferGeometry();
    for (const a of d.attrs) {
      let data = view(a.data);
      if (a.data.steps) data = Float32Array.from(data, (v: number) => Math.max(-1, v / a.data.steps!));
      g.setAttribute(a.name, new T.BufferAttribute(data, a.size, a.norm));
    }
    if (d.index) g.setIndex(new T.BufferAttribute(view(d.index), 1));
    for (const x of d.groups) g.addGroup(x.start, x.count, x.materialIndex);
    g.userData = structuredClone(d.ud) as any;
    if (d.sphere) g.boundingSphere = new T.Sphere(new T.Vector3(d.sphere[0], d.sphere[1], d.sphere[2]), d.sphere[3]);
    owned.add(g);
    made.set(i, g);
    return g;
  }
  /** The part, or null if one of its materials no longer exists, in which case it is cast. */
  function build(n: Node): T.Object3D | null {
    let o: T.Object3D;
    if (n.t === "m") {
      const mats = [n.mat!].flat().map((name) => materials.get(name));
      if (mats.includes(undefined)) return null;
      o = new T.Mesh(geometry(n.geo!), Array.isArray(n.mat) ? (mats as T.Material[]) : mats[0]!);
    } else o = n.t === "g" ? new T.Group() : new T.Object3D();
    o.name = n.name;
    o.position.fromArray(n.p);
    o.quaternion.fromArray(n.q);
    o.scale.fromArray(n.s);
    o.visible = n.visible;
    o.castShadow = n.cast;
    o.receiveShadow = n.receive;
    o.frustumCulled = n.culled;
    o.renderOrder = n.order;
    o.layers.mask = n.layers;
    o.userData = structuredClone(n.ud) as any;
    for (const c of n.c) {
      const child = build(c);
      if (!child) return null;
      o.add(child);
    }
    return o;
  }
  /** Hands each of a part's meshes its thinned versions, if its corner count is the one they were made for. */
  function thin(key: string, root: T.Object3D) {
    const rows = header.thinned[key];
    if (!rows) return;
    const gs = geometries(root);
    for (const [ordinal, corners, levels] of rows) {
      const g = gs[ordinal];
      if (g && g.attributes.position!.count === corners && !thinned.has(g)) thinned.set(g, new Map(levels.map(([e, b]) => [e, view(b) as Uint32Array])));
    }
  }
  kitStore.get = (key: string) => {
    const n = header.kits[key], root = n && build(n);
    if (root) thin(key, root);
    return root ?? undefined;
  };
  kitStore.put = thin;
  thinStore.get = (g, error) => thinned.get(g)?.get(error);
  return Object.keys(header.kits).length;
}
