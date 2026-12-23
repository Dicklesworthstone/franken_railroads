/** The stage's ground and line, read from data/stage for the scripts that work on them. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const folder = resolve(import.meta.dir, "../data/stage");
const file = readFileSync(join(folder, "ground.bin")), headed = file.readUInt32LE(0);
export const W = 103, tiles = new Map<string, Float32Array>();
let at = 4 + headed;
for (const [key, length] of JSON.parse(file.subarray(4, at).toString()) as [string, number][]) {
  const packed = file.subarray(at, (at += length));
  if (key === "far") continue;
  const bytes = Bun.gunzipSync(packed), raw = new Int16Array(W * W);
  for (let y = 0, k = 0; y < W; y++)
    for (let x = 0; x < W; x++, k++) {
      const z = bytes[k]! | (bytes[k + W * W]! << 8), e = (z >>> 1) ^ -(z & 1);
      raw[k] = e + (x && y ? raw[k - 1]! + raw[k - W]! - raw[k - W - 1]! : x ? raw[k - 1]! : y ? raw[k - W]! : 0);
    }
  tiles.set(key, Float32Array.from(raw, (v) => (v === -32768 ? NaN : v / 10)));
}
/** The surveyed height of a place, or NaN. */
export function ground(x: number, z: number) {
  const i = Math.floor(x / 1000), j = Math.floor(z / 1000), h = tiles.get(`${i},${j}`);
  if (!h) return NaN;
  const u = (x - i * 1000) / 10 + 1, v = (z - j * 1000) / 10 + 1, p = Math.floor(u), q = Math.floor(v), a = u - p, b = v - q, k = q * W + p;
  return a + b < 1 ? (1 - a - b) * h[k]! + a * h[k + 1]! + b * h[k + W]! : (a + b - 1) * h[k + W + 1]! + (1 - a) * h[k + W]! + (1 - b) * h[k + 1]!;
}
export const line = JSON.parse(readFileSync(join(folder, "line.json"), "utf8"));
/** Stations, easts, souths and heights along the line, in metres. */
export const columns: number[][] = line.path.map((c: number[]) => {
  let sum = 0;
  return c.map((d) => (sum += d) / 100);
});
