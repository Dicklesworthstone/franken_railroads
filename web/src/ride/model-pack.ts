/** The moving frames in scripts/ride_cast.ts. The compact integer arrays
 * are converted once, never per instance or per frame. */
import { inflate, verified, type Asset } from "./relief";

export type StockIndex = Record<string, Asset>;
export interface Gear { x: number[]; radius: number }
export interface Piece {
  name: string;
  position: Float32Array;
  normal: Float32Array;
  color: Float32Array;
  index: Uint16Array | Uint32Array;
  uv?: Float32Array;
  texture?: string;
}
export interface Model { parts: Piece[]; gear: Gear[] }
interface Header {
  road: string;
  family?: string;
  gear: Gear[];
  parts: { name: string; vertices: number; indices: number; offset: number; texture?: string }[];
}

export function readModel(bytes: ArrayBuffer, key: string): Model {
  const view = new DataView(bytes);
  if (bytes.byteLength < 8 || view.getUint32(0) !== 0x46525231) throw Error("Not a ride model");
  const size = view.getUint32(4, true), start = 4 * Math.ceil((size + 8) / 4);
  if (start >= bytes.byteLength) throw Error("Bad ride model size");
  const h: Header = JSON.parse(new TextDecoder().decode(new Uint8Array(bytes, 8, size)));
  const id = h.family ?? (h.road || "running");
  if (id !== key || !Array.isArray(h.parts) || !h.parts.length || !Array.isArray(h.gear) ||
      h.gear.length !== (key === "running" ? 2 : 0))
    throw Error(`Wrong rolling stock for ${key}`);
  const required = key === "running" ?
    ["engine", "car"].flatMap(type => ["back0", "front0", "wheel0", "back1", "front1", "wheel1"].map(p => type + "-" + p)) :
    ["body0", "body1", "body2"];
  if (h.road) required.push("glass");
  for (const name of required)
    if (h.parts.filter(p => p.name === name && !p.texture).length !== 1) throw Error(`Invalid ${key} part ${name}`);
  for (const [k, g] of h.gear.entries())
    if (!(Number.isFinite(g.radius) && g.radius > 0 && g.x.length === 3 - k && g.x.every(Number.isFinite)))
      throw Error("Invalid running gear");
  let at = start;
  const parts = h.parts.map(({ name, offset, vertices: n, indices, texture }): Piece => {
    if (at !== start + offset || !Number.isSafeInteger(n) || !(n > 0) ||
        !Number.isSafeInteger(indices) || indices % 3 || indices <= 0) throw Error("Bad ride mesh header");
    if (texture && texture !== "road" && texture !== "serial" && !texture.startsWith("data:image/webp;base64,"))
      throw Error("Unexpected lettering source");
    const position = Float32Array.from(new Int16Array(bytes, at, n * 3), (p) => p / 1000);
    const normal = Float32Array.from(new Int8Array(bytes, at + n * 6, n * 3), (v) => v / 127);
    const color = Float32Array.from(new Uint8Array(bytes, at + n * 9, n * 3), (v) => (v / 255) ** 2);
    at += n * 12;
    const uv = texture ? Float32Array.from(new Uint16Array(bytes, at, n * 2), (v) => v / 65535) : undefined;
    if (uv) at += n * 4;
    const index = new (n < 65536 ? Uint16Array : Uint32Array)(bytes, at, indices);
    if (index.some((x) => x >= n)) throw Error("Corner outside ride mesh");
    at = 4 * Math.ceil((at + index.byteLength) / 4);
    return { name, position, normal, color, uv, texture, index };
  });
  if (at !== bytes.byteLength) throw Error("Unaccounted ride model bytes");
  return { parts, gear: h.gear };
}

/** Cache only verified source bytes. Each trip owns and disposes its GPU resources. */
const available = new Map<string, Model>();
export async function rollingModels(index: StockIndex, keys: string[], signal: AbortSignal) {
  const models = new Map<string, Model>();
  await Promise.all([...new Set(["running", ...keys])].map(async (key) => {
    const entry = index[key];
    if (!entry) throw Error(`Missing model for ${key}`);
    const address = `${key}:${entry.sha256}`;
    const cached = available.get(address);
    if (cached) {
      models.set(key, cached);
      return;
    }
    const bytes = await inflate(await verified(entry, signal));
    signal.throwIfAborted();
    const model = readModel(bytes, key);
    available.set(address, model);
    models.set(key, model);
  }));
  signal.throwIfAborted();
  return models;
}
