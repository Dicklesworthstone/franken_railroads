/**
 * Checks the line and the ground beside it, as they're drawn, against the survey, for the whole line:
 *
 *   bun scripts/ground_check.ts
 *
 * - The smoothed line stays by the surveyed one, has no corner a train couldn't take, and keeps cars their length.
 * - No ground stands in the way of a train, on open track or in a tunnel, and none is missing under it.
 * - There's a hill over every tunnel, and no gap in the ground beside its portals.
 * A tunnel that is moved, and a line that isn't smoothed, have to fail, or the check itself is broken.
 */
import { join } from "node:path";
import { BACK, BORE, DEEP, Earthworks, LEVEL } from "../../tools/public_rail/grading.js";
import physics from "../../tools/public_rail/pass_run.js";
import { curve } from "../src/stage/curve";
import { W, columns, folder, ground, line, tiles } from "./survey";

const STEP = 10, SIZE = 1000;
type Row = [number, number, number, number];
const stated = columns[0]!.map((_, k) => columns.map((c) => c[k]!)) as Row[];
stated.at(-1)![0] = line.end;
const surveyed: Row[] = physics.orient({ ...line, path: stated }, false).path;
const smooth = curve(surveyed);
/** The survey counts stations on the flat, and the run counts them along the rail. */
const along = (x: number) => {
  const k = stated.findIndex((p) => p[0] >= x), f = (x - stated[k - 1]![0]) / (stated[k]![0] - stated[k - 1]![0]);
  return surveyed[k - 1]![0] * (1 - f) + surveyed[k]![0] * f;
};
const tunnels: { number: number; from: number; to: number }[] = (await Bun.file(join(folder, "tunnels.json")).json()).map((t: any) => ({ ...t, from: along(t.from), to: along(t.to) }));

/** What's wrong with a line, compared with the surveyed one. */
function bends(path: Row[]) {
  const wrong: string[] = [];
  let far = 0, tight = Infinity, stretch = 0;
  for (let i = 1, k = 0; i < surveyed.length; i++) {
    const [s, x, z] = surveyed[i]!;
    while (k < path.length - 1 && path[k]![0] < s) k++;
    let best = Infinity;
    for (let j = Math.max(1, k - 12); j < Math.min(path.length, k + 12); j++) {
      const [, a, b] = path[j - 1]!, [, u, v] = path[j]!, l = (u - a) ** 2 + (v - b) ** 2, f = Math.max(0, Math.min(1, ((x - a) * (u - a) + (z - b) * (v - b)) / (l || 1)));
      best = Math.min(best, Math.hypot(x - a - f * (u - a), z - b - f * (v - b)));
    }
    far = Math.max(far, best);
    if (best > 4) wrong.push(`the line is ${best.toFixed(1)} m from the survey at ${s.toFixed(0)}`);
  }
  // The angle between one 10 m of track and the next is 10 m over the radius.
  const at = (s: number) => {
    let a = 0, b = path.length - 1;
    while (b - a > 1) (path[(a + b) >> 1]![0] <= s ? (a = (a + b) >> 1) : (b = (a + b) >> 1));
    const f = (s - path[a]![0]) / (path[b]![0] - path[a]![0]);
    return [1, 2].map((k) => path[a]![k]! + (path[b]![k]! - path[a]![k]!) * f) as [number, number];
  };
  for (let s = 20; s < line.end - 20; s += 5) {
    const [p, q, r] = [at(s - 10), at(s), at(s + 10)], turn = Math.atan2(r[1] - q[1], r[0] - q[0]) - Math.atan2(q[1] - p[1], q[0] - p[0]);
    const radius = 10 / Math.abs(((turn + 3 * Math.PI) % (2 * Math.PI)) - Math.PI), long = (Math.hypot(q[0] - p[0], q[1] - p[1]) + Math.hypot(r[0] - q[0], r[1] - q[1])) / 20;
    tight = Math.min(tight, radius);
    stretch = Math.max(stretch, Math.abs(long - 1));
    if (radius < 110) wrong.push(`a radius of ${radius.toFixed(0)} m at ${s}`);
    if (Math.abs(long - 1) > 0.003) wrong.push(`20 m of train is ${(long * 20).toFixed(2)} m of track at ${s}`);
  }
  return { wrong, far, tight, stretch };
}

/** What's wrong with the ground beside a line with these tunnels. */
function stands(bored: typeof tunnels) {
  const works = new Earthworks(smooth.filter((_, i) => i % 2 === 0 || i === smooth.length - 1), bored, ground), wrong: string[] = [];
  let looked = 0, least = Infinity;
  const corners = new Map<string, number>();
  /** The coarse ground that is drawn at a place, or null where it's left to the earthworks. */
  const coarse = (x: number, z: number) => {
    const p = Math.floor(x / STEP), q = Math.floor(z / STEP), a = x / STEP - p, b = z / STEP - q;
    const corner = (u: number, v: number) => {
      const key = `${u},${v}`;
      let y = corners.get(key);
      if (y === undefined) {
        const e = u * STEP, n = v * STEP, h = tiles.get(`${Math.floor(e / SIZE)},${Math.floor(n / SIZE)}`);
        y = !h || works.covers(e, n) ? NaN : works.graded(e, n, ground(e, n));
        corners.set(key, y);
      }
      return y;
    };
    const y = a + b < 1 ? (1 - a - b) * corner(p, q) + a * corner(p + 1, q) + b * corner(p, q + 1) : (a + b - 1) * corner(p + 1, q + 1) + (1 - a) * corner(p, q + 1) + (1 - b) * corner(p + 1, q);
    return Number.isFinite(y) ? y : null;
  };
  for (let i = 4; i < smooth.length - 4; i += 4) {
    const [s, x, z, rail] = smooth[i]!, u = smooth[i + 1]![1] - smooth[i - 1]![1], w = smooth[i + 1]![2] - smooth[i - 1]![2], l = Math.hypot(u, w);
    const inside = bored.find((t) => s > t.from + 0.5 && s < t.to - 0.5), mouth = bored.some((t) => Math.abs(s - t.from) <= 0.5 || Math.abs(s - t.to) <= 0.5);
    if (mouth) continue;
    for (const side of [-LEVEL + 0.1, -BORE.half, 0, BORE.half, LEVEL - 0.1]) {
      const e = x - (w / l) * side, n = z + (u / l) * side, y = works.shape(e, n) - rail, rough = coarse(e, n);
      looked++;
      if (inside) {
        const deep = Math.min(s - inside.from, inside.to - s);
        if (Math.abs(side) > BORE.half) continue;
        least = Math.min(least, y - BORE.crown);
        if (!(y > BORE.crown)) wrong.push(`${(y - BORE.crown).toFixed(1)} m of hill over tunnel ${inside.number} at ${s.toFixed(0)}`);
        // Past the made ground behind a portal, only the coarse ground is drawn, or the earthworks of a track above.
        if (rough === null ? deep > BACK && !works.beside(e, n).length : rough - rail > -DEEP && rough - rail < BORE.crown) wrong.push(`coarse ground ${rough === null ? "missing over" : "in"} tunnel ${inside.number} at ${s.toFixed(0)}, ${side} m to the side`);
      } else {
        if (Math.abs(y + DEEP) > 0.06) wrong.push(`the ground is ${y.toFixed(2)} m from the rail at ${s.toFixed(0)}, ${side} m to the side`);
        if (rough !== null) wrong.push(`coarse ground on the track at ${s.toFixed(0)}`);
      }
    }
  }
  for (const p of works.portals)
    for (const way of [-1, 1]) {
      for (const into of [0.02, 0.3, 1.2])
        for (const side of [0, 1.4, 2.7]) {
          const y = works.shape(...(Earthworks.from(p, into, way * side) as [number, number])) - p.y;
          if (!(y > BORE.crown)) wrong.push(`ground ${y.toFixed(1)} m over the rail in the mouth of tunnel ${p.number}`);
        }
      const { end } = works.wing(p, way), name = `the ${p.way > 0 ? "first" : "second"} portal of tunnel ${p.number}`;
      let step = 0, where = 0, bank = 0;
      for (let u = 3; u < 34; u += 0.5) {
        const front = works.shape(...(Earthworks.from(p, -0.05, way * u) as [number, number])), back = works.shape(...(Earthworks.from(p, 0.05, way * u) as [number, number]));
        // The wall holds back what's behind it, and has to reach down into what's before it.
        if (u > end + 0.3 && Math.abs(front - back) > step) (step = Math.abs(front - back)), (where = u);
        if (u < end && front < p.y - 2.5) bank = u;
      }
      if (step > 0.5) wrong.push(`a step of ${step.toFixed(1)} m beside ${name}, ${way * where} m to the side`);
      if (bank) wrong.push(`${name} doesn't reach the ground ${way * bank} m to the side`);
    }
  return { wrong, looked, least };
}

const report = (what: string, wrong: string[]) => {
  console.log(`${wrong.length ? "FAIL" : "ok  "} ${what}`);
  wrong.slice(0, 6).forEach((w) => console.log(`     ${w}`));
  if (wrong.length > 6) console.log(`     and ${wrong.length - 6} more`);
  return !wrong.length;
};
const b = bends(smooth), g = stands(tunnels);
const good = [
  report(`the line: within ${b.far.toFixed(1)} m of the survey, no radius under ${b.tight.toFixed(0)} m, cars within ${(b.stretch * 100).toFixed(2)}% of their length`, b.wrong),
  report(`the ground: ${g.looked} places on ${(line.end / 1000).toFixed(0)} km of line and in ${tunnels.length} tunnels, at least ${g.least.toFixed(1)} m of hill over the bore`, g.wrong),
];
const moved = stands(tunnels.map((t) => (t.number === 9 ? { ...t, from: t.from + 60, to: t.to + 60 } : t))).wrong.length, sharp = bends(surveyed).wrong.length;
console.log(`${moved && sharp ? "ok  " : "FAIL"} planted: moving Tunnel 9 by 60 m gives ${moved} faults, and the line as surveyed ${sharp}`);
process.exit(good.every(Boolean) && moved && sharp ? 0 : 1);
