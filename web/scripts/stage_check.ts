/**
 * Solves every combination of choices the 3D stage offers and prints the sentence each one gives.
 * Fails if the solver refuses one, or if the sentence a scene opens with, the size on its tab or the times
 * on the brake question's card aren't what the solver and the vehicle data say.
 *   bun scripts/stage_check.ts [scene …] [--list]
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { BRAKING } from "../src/art";
import { CARS, SCENES, against, ask, clock, finding, opening, type Picks, type SceneId } from "../src/stage/scenes";
import { loadLine } from "../src/stage/line";
import { trial, trip } from "../src/stage/solve";

const data = readFileSync(join(import.meta.dir, "../data/stage/line.json"), "utf8");
const line = await loadLine(`data:application/json,${encodeURIComponent(data)}`);
const done = new Map<string, ReturnType<typeof trip> | ReturnType<typeof trial>>();
/** The run a second choice is measured against comes up many times, so each answer is kept. */
const solve = (id: SceneId, p: Picks) => {
  const request: any = { ...ask(id, p), id: 0, car: CARS[p.car ?? "tank"]![0] };
  const key = JSON.stringify(request);
  if (!done.has(key)) done.set(key, request.kind === "trip" ? trip(line, request) : trial(line, request));
  return done.get(key)!;
};
/** The size printed on a scene's tab: the line, the train, the wheel, the free play between teeth, or the lift. */
function size(id: SceneId, run: any) {
  const raw = JSON.parse(data), asked = ask(id, opening(SCENES.find((s) => s.id === id)!)) as any;
  if (id === "ride") return `${Math.round(raw.end / 1000)} km`;
  if (id === "slide") return `${Math.round(run.wheels.radius * 200)} cm`;
  if (id === "gears") return `${asked.input.drive.clearance_mm} mm`;
  if (id === "lift") return `${(Math.max(...run.ride.events.map((e: any) => e.gap)) * 1000).toFixed(1)} mm`;
  const { engines, cars } = asked.train;
  const length = engines * raw.engine.pulling_m + cars * raw.cars.find((c: any) => c.id === CARS.tank![0]).size.length;
  return length < 1000 ? `${Math.round(length)} m` : `${(length / 1000).toFixed(1)} km`;
}
let bad = 0, count = 0, slowest = 0;
const only = process.argv.slice(2).filter((a) => !a.startsWith("--"));
for (const id of only) if (!SCENES.some((s) => s.id === id)) throw Error(`There is no scene called ${id}`);
for (const s of SCENES.filter((s) => !only.length || only.includes(s.id))) {
  let all: Picks[] = [{}];
  for (const k of s.knobs) all = all.flatMap((p) => (!k.when || k.when(p) ? k.options.map(([v]) => ({ ...p, [k.id]: v })) : [{ ...p, [k.id]: k.on }]));
  const said = new Map<string, Picks[]>();
  for (const p of all) {
    count++;
    try {
      const run = solve(s.id, p), rival = against(s.id, p);
      slowest = Math.max(slowest, run.ms);
      if (run.kind === "trial") {
        if (run.reason) throw Error(`Stopped early: ${run.reason}`);
        const c = clock(s.id, run);
        if (!(c.from >= 0 && c.to > c.from && c.to <= run.seconds + 1e-9)) throw Error(`Bad window ${c.from} to ${c.to} of ${run.seconds}`);
      }
      const words = finding(s.id, p, run, rival && solve(s.id, rival));
      if (/NaN|undefined|Infinity/.test(words)) throw Error(words);
      said.set(words, [...(said.get(words) ?? []), p]);
      if (JSON.stringify(p) === JSON.stringify(opening(s))) {
        const real = size(s.id, run);
        console.log(`${s.id} tab: ${s.scale}${real === s.scale ? "" : `, but it is ${real}`}`);
        if (real !== s.scale) bad++;
        console.log(`${s.id} opens with: ${words}`);
        if (words !== s.first) (bad++, console.log(`  but the page says: ${s.first || "(nothing)"}`));
        if (s.id === "brakes" && run.kind === "trial") {
          const real = [0, 9, 19, 29, 39, 49, 59].map((i) => +run.air!.contact[i]!.toFixed(3));
          if (JSON.stringify(real) !== JSON.stringify(BRAKING)) (bad++, console.log(`  the question card has ${BRAKING.join(", ")} s, but it is ${real.join(", ")}`));
        }
      }
    } catch (error) {
      bad++;
      console.log(`${s.id} ${JSON.stringify(p)}: ${(error as Error).message}`);
    }
  }
  if (process.argv.includes("--list")) for (const [w, ps] of said) console.log(`  ${w}  <- ${ps.map((p) => Object.values(p).join("/")).join(" ")}`);
}
console.log(`${count} combinations, ${bad} problems, slowest solve ${Math.round(slowest)} ms`);
process.exit(bad ? 1 : 0);
