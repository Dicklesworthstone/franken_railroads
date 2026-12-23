/** Unpacks the mountains around the line and works out how they face and where the sun reaches them. */
import { SUNS } from "../../../tools/public_rail/sky.js";
import { TALL, cover, plant, shadows } from "../../../tools/public_rail/planting.js";

/** Heights on a grid. */
export interface Survey {
  /** The west and north edges and the spacing, in the route's metres, and how many heights each way. */
  west: number;
  north: number;
  step: number;
  wide: number;
  high: number;
  heights: Int16Array;
}
export interface Relief extends Survey {
  kind: "far";
  /** For each height: how far the ground leans east and south, then its afternoon and evening sun. */
  shape: Uint8Array;
  /** For each height: the colour of the tree crowns there, as square roots, and how much of the ground they cover. */
  woods: Uint8Array;
}
/** The trees on one square kilometre, as flora.js takes them. */
export interface Grove {
  kind: "grove";
  i: number;
  j: number;
  trees: { kinds: string[]; kind: Uint8Array; which: Uint8Array; place: Float32Array; who: Float32Array; slope: Float32Array; laid: Float32Array };
}
let land: Relief | null = null;
/** Plants the square kilometre `i` east and `j` south of the route's origin, clear of the track along `path`. */
export function grove(i: number, j: number, path: number[][], on: Survey | null = land): Grove {
  if (!on) throw Error("There is no land to plant yet");
  const { west, north, step, wide, high, heights } = on;
  // Heights from the two triangles that each square of the ground is drawn with.
  const value = (x: number, z: number) => {
    const u = (x - west) / step, v = (z - north) / step, p = Math.floor(u), q = Math.floor(v), a = u - p, b = v - q, k = q * wide + p;
    if (p < 0 || q < 0 || p >= wide - 1 || q >= high - 1) return NaN;
    return a + b < 1 ? (1 - a - b) * heights[k]! + a * heights[k + 1]! + b * heights[k + wide]! : (a + b - 1) * heights[k + wide + 1]! + (1 - a) * heights[k + wide]! + (1 - b) * heights[k + 1]!;
  };
  const slope = (x: number, z: number) => {
    const y = value(x, z), a = (value(x + 3, z) - y) / 3 || 0, b = (value(x, z + 3) - y) / 3 || 0, l = Math.hypot(a, 1, b);
    return [-a / l, 1 / l, -b / l];
  };
  const clear = path.length ? (x: number, z: number) => path.reduce((best, p) => Math.min(best, Math.hypot(p[1]! - x, p[2]! - z)), 36) : undefined;
  const places: any[] = plant({ value, slope, west: i * 1000, north: j * 1000, width: 1000, clear }).places, n = places.length;
  const kinds = [...new Set<string>(places.map((p) => p.kind))];
  const trees = { kinds, kind: new Uint8Array(n), which: new Uint8Array(n), place: new Float32Array(n * 4), who: new Float32Array(n * 4), slope: new Float32Array(n * 3), laid: new Float32Array(n * 8) };
  places.forEach((p, k) => {
    trees.kind[k] = kinds.indexOf(p.kind);
    trees.which[k] = p.which;
    trees.place.set([p.x, p.y, p.z, p.scale], k * 4);
    trees.who.set([0, p.turn, p.tone, p.phase], k * 4);
    trees.slope.set(p.slope, k * 3);
    trees.laid.set(shadows(p.slope, [p.x, p.y, p.z], ((TALL as Record<string, number>)[p.kind] ?? 1) * p.scale, value), k * 8);
  });
  return { kind: "grove", i, j, trees };
}

export async function relief(url: string): Promise<Relief> {
  const r = await fetch(url);
  if (!r.ok) throw Error(`The mountains answered ${r.status}`);
  return mountains(new Uint8Array(await r.arrayBuffer()));
}
export async function mountains(bytes: Uint8Array<ArrayBuffer>): Promise<Relief> {
  return clothe(await unpack(bytes));
}
export async function unpack(bytes: Uint8Array<ArrayBuffer>): Promise<Survey> {
  const end = bytes.indexOf(10);
  const { west, north, step, wide, high } = JSON.parse(new TextDecoder().decode(bytes.subarray(0, end)));
  const data = new Uint8Array(await new Response(new Blob([bytes.subarray(end + 1)]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  const n = wide * high, heights = new Int16Array(n);
  if (data.length !== 2 * n) throw Error("The mountains are incomplete");
  for (let y = 0, k = 0; y < high; y++)
    for (let x = 0; x < wide; x++, k++) {
      const z = data[k]! | (data[k + n]! << 8), e = (z >>> 1) ^ -(z & 1);
      heights[k] = e + (x && y ? heights[k - 1]! + heights[k - wide]! - heights[k - wide - 1]! : x ? heights[k - 1]! : y ? heights[k - wide]! : 0);
    }
  return { west, north, step, wide, high, heights };
}
/** Works out how the land lies towards the sun, and what woods it carries. */
export function clothe({ west, north, step, wide, high, heights }: Survey): Relief {
  const n = wide * high;
  const shape = new Uint8Array(n * 4), woods = new Uint8Array(n * 4);
  // Finest near level ground, where a low sun shows every fold.
  const lean = (v: number) => Math.round(127.5 * (1 + Math.sign(v) * Math.sqrt(Math.abs(v))));
  for (let y = 0, k = 0; y < high; y++)
    for (let x = 0; x < wide; x++, k++) {
      const a = Math.max(0, x - 1), b = Math.min(wide - 1, x + 1), c = Math.max(0, y - 1), d = Math.min(high - 1, y + 1);
      const dx = (heights[y * wide + a]! - heights[y * wide + b]!) / ((b - a) * step), dz = (heights[c * wide + x]! - heights[d * wide + x]!) / ((d - c) * step), l = Math.hypot(dx, 1, dz);
      shape[k * 4] = lean(dx / l);
      shape[k * 4 + 1] = lean(dz / l);
      const [share, ...hue] = cover(west + x * step, north + y * step, heights[k]!, [dx / l, 1 / l, dz / l]) as [number, number, number, number];
      woods.set([...hue.map((c) => 255 * Math.sqrt(c)), 255 * share], k * 4);
    }
  const top = heights.reduce((m, v) => Math.max(m, v), 0);
  [SUNS.day, SUNS.late].forEach(([sx, sy, sz]: number[], which: number) => {
    const flat = Math.hypot(sx!, sz!), ux = sx! / flat, uz = sz! / flat, rise = sy! / flat;
    const reach: number[] = [];
    for (let t = 1.5; t < 330; t = Math.max(t + 1, t * 1.09)) reach.push(t);
    for (let y = 0, k = 0; y < high; y++)
      for (let x = 0; x < wide; x++, k++) {
        const h = heights[k]!;
        // How far the sun clears the skyline, as an angle.
        let clear = 1;
        for (const t of reach) {
          const ray = h + t * step * rise;
          if (ray > top || clear < -0.006) break;
          const u = x + ux * t, v = y + uz * t, i = Math.floor(u), j = Math.floor(v);
          if (i < 0 || j < 0 || i >= wide - 1 || j >= high - 1) break;
          const p = j * wide + i, a = u - i, b = v - j;
          const g = (heights[p]! * (1 - a) + heights[p + 1]! * a) * (1 - b) + (heights[p + wide]! * (1 - a) + heights[p + wide + 1]! * a) * b;
          clear = Math.min(clear, (ray - g) / (t * step));
        }
        const f = Math.min(1, Math.max(0, (clear + 0.006) / 0.012));
        shape[k * 4 + 2 + which] = 255 * f * f * (3 - 2 * f);
      }
  });
  const made: Relief = { kind: "far", west, north, step, wide, high, heights, shape, woods };
  // The page is handed the arrays themselves, so planting needs heights of its own.
  land = { ...made, heights: heights.slice() };
  return made;
}
