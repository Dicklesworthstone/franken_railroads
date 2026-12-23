/** Scratch probe: how the engine answers when a scenario's knobs move. */
import { readFileSync } from "node:fs";
import { run } from "../src/client/wasi";
const repo = "/Users/jemanuel/projects/franken_railroads";
const S = "fixtures/shortline/";
const file = (p: string) => readFileSync(`${repo}/${p}`, "utf8");
const module = new WebAssembly.Module(readFileSync(`${repo}/web/engine/dist/frr.wasm`));
const J = (p: string) => JSON.parse(file(p));
function meet(o: { seed?: number; hold?: number; east?: any; west?: any; card?: string; tweak?: (f: any) => void; pay?: number }) {
  const freight = J(S + "retimed-freight.json");
  Object.assign(freight.east, o.east); Object.assign(freight.west, o.west);
  const pay = J(S + "replay-crew-pay.json");
  const files: Record<string, string> = { f: JSON.stringify(freight), e: file(S + "replay-equipment.json"), c: file("web/data/meet-duties.json"), p: file(S + "power-pool.json"), u: file(S + "replay-fuel.json"), r: JSON.stringify(pay) };
  const args = ["run-physical", "--card", o.card ?? "shortline-mini/v1", "--seed", String(o.seed ?? 42), "--operation", "haulage", "--freight", "f", "--equipment", "e", "--crew", "c", "--power", "p", "--fuel", "u", "--crew-pay", "r", "--train-sheet", "sheet"];
  if (o.hold !== undefined) { files.w = JSON.stringify({ possessions: [{ id: 17, tracks: "all", window: { start: 0, end: o.hold }, setup_ms: 60000, work_ms: 180000, clearance_ms: 60000 }] }); args.push("--possessions", "w"); }
  return run(module, args, files);
}
const show = (name: string, r: ReturnType<typeof meet>) => {
  if (r.code) return console.log(name, r.ms.toFixed(1), "REFUSED", r.err.slice(0, 230).replace(/\n/g, " "));
  const j = JSON.parse(r.out);
  const sheet = new TextDecoder().decode(r.wrote.sheet);
  console.log(name, r.ms.toFixed(1) + "ms", j.events, "events frontier", (j.frontier_tick_ms / 60000).toFixed(2), "min kind", j.schedule_kind, "sheet", sheet.length, JSON.stringify(j.crew?.actual)?.match(/"total[a-z_]*cents[^,]*/g)?.slice(0, 6), j.trace);
};
for (const h of [undefined, 225000, 300000, 600000, 1200000, 3600000]) show("hold " + h, meet({ hold: h }));
for (const s of [1, 2, 3, 4, 5, 6, 7, 8, 100, 9999]) show("seed " + s, meet({ seed: s }));
for (const s of [1, 2, 3]) show("shortline/v1 seed " + s, meet({ seed: s, card: "shortline/v1" }));
for (const d of [0, 300000, 900000, 1800000, 3600000]) show("west ready " + d, meet({ west: { ready_ms: d } }));
for (const d of [0, 5000, 12000, 18000, 25000]) show("grade " + d, meet({ east: { ruling_grade_ppm: d } }));
for (const d of [1, 3, 5, 8]) show("notch " + d, meet({ east: { notch: d } }));
for (const d of ["wet", "sanded", "poor"]) show("rail " + d, meet({ east: { rail: d } }));
for (const d of [5000, 10000, 20000, 25000]) show("limit " + d, meet({ west: { speed_limit_mm_s: d } }));
