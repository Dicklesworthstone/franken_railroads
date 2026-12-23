/**
 * Finds the line's tunnels in the survey: the rails run on through a hill that the survey shows standing.
 *
 *   bun scripts/tunnels.ts        after scripts/stage_data.ts; writes data/stage/tunnels.json
 *
 * A portal is put where the ground first stands 6.5 m over the rail. That gives twelve tunnels, as many as
 * are left of the first eighteen, and makes Tunnel 9, under the Loop, as long as it's said to be: 428 ft.
 * Their numbers are the survivors' in order from Caliente (trainorders.com, "Tehachapi Tunnels: How many
 * and where?"; railfanguides.us/ca/tehachapi). The numbers between were daylighted or bypassed, most of
 * them after the earthquake of 1952.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { columns, folder, ground, line } from "./survey";

const COVER = 6.5, NUMBERS = [1, 2, 3, 5, 7, 8, 9, 10, 14, 15, 16, 17], NINE = 130.5;
const found: { from: number; to: number; deep: number }[] = [];
let last: [number, number] = [0, 0], open: (typeof found)[number] | null = null;
for (let k = 1; k < columns[0]!.length; k++) {
  const [a, b] = [k - 1, k].map((n) => columns.map((c) => c[n]!)) as [number[], number[]], steps = Math.ceil(b[0]! - a[0]!);
  for (let n = 1; n <= steps; n++) {
    const [s, x, z, h] = a.map((v, i) => v + ((b[i]! - v) * n) / steps) as [number, number, number, number], cover = ground(x, z) - h - COVER;
    const edge = last[0] + ((s - last[0]) * last[1]) / (last[1] - cover);
    if (cover > 0 && !open) found.push((open = { from: edge, to: edge, deep: 0 }));
    if (open && cover <= 0) {
      open.to = edge;
      open = null;
    }
    if (open) open.deep = Math.max(open.deep, cover + COVER);
    last = [s, cover];
  }
}
if (found.length !== NUMBERS.length) throw Error(`The survey shows ${found.length} tunnels: ${found.map((t) => `${t.from.toFixed(0)}-${t.to.toFixed(0)}`).join(", ")}`);
const tunnels = found.map((t, k) => ({ number: NUMBERS[k], from: +t.from.toFixed(1), to: +t.to.toFixed(1) }));
const nine = tunnels.find((t) => t.number === 9)!, [under] = line.cross as [number, number];
if (!(nine.from < under && nine.to > under)) throw Error("Tunnel 9 isn't under the Loop");
if (Math.abs(nine.to - nine.from - NINE) > 6) throw Error(`Tunnel 9 comes out ${(nine.to - nine.from).toFixed(1)} m long`);
writeFileSync(join(folder, "tunnels.json"), `[\n${tunnels.map((t) => `  ${JSON.stringify(t)}`).join(",\n")}\n]\n`);
console.log(found.map((t, k) => `Tunnel ${NUMBERS[k]}: ${(t.to - t.from).toFixed(0)} m from ${t.from.toFixed(0)}, under ${t.deep.toFixed(0)} m`).join("\n"));
