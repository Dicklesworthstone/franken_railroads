/** BDX-0112. Read the browser's raw commands, not a second invocation in place of the figure. */
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync, gzipSync } from "node:zlib";
import { spawnSync } from "node:child_process";
import { price, scenario, type Point } from "../src/client/gym-search";
import { maps } from "../test/gym-maps.json";
import { check, compare, observe, receipt, seeds } from "../test/gym-oracle";

const [step, output, source] = process.argv.slice(2) as [string, string, string];
const hash = (data: string | Uint8Array) => createHash("sha256").update(data).digest("hex");
const save = (path: string, value: unknown) => writeFileSync(path, JSON.stringify(value) + "\n", { flag: "wx" });
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const cents = (p: Point) => p.kind === "priced" ? p.cents : null;
const file = (dir: string, id: number) => join(dir, `worker-${id}.ndjson.gz`);
const money = (n: number) => `$${(n / 100).toFixed(2)}`;
const plan = (i: number) => `+${(i % 31) * 2} min, ${26 + Math.floor(i / 31)} mph`;
const evidence: Record<string, unknown> = {};
let checked = 0, first: unknown = null, violations = 0;
const native = process.env.FRR_NATIVE!;
const controls: number[][] = [];

interface Reply {
  id: number;
  args: string[];
  files: Record<string, string>;
  run: { code: number; out: string; err: string; wrote: object };
  started: number;
  finished: number;
  visibleSeed: string;
  delayed?: boolean;
}
function replay(row: Reply, seed: number, index: number) {
  const dir = join(output, `native-${seed}-${index}`);
  mkdirSync(dir);
  for (const [name, data] of Object.entries(row.files)) writeFileSync(join(dir, name), data, { flag: "wx" });
  save(join(dir, "argv.json"), row.args);
  const result = spawnSync(native, row.args, { cwd: dir, timeout: 120_000, maxBuffer: 8 << 20 });
  if (result.error) throw result.error;
  writeFileSync(join(dir, "stdout"), result.stdout, { flag: "wx" });
  writeFileSync(join(dir, "stderr"), result.stderr, { flag: "wx" });
  const expected = [row.run.code, hash(row.run.out), hash(row.run.err)];
  const actual = [result.status, hash(result.stdout), hash(result.stderr)];
  save(join(dir, "streams.json"), { expected, actual });
  check(`native.${seed}.${index}`, expected, actual);
  controls.push([seed, index, row.run.code]);
}

/** Decode the submitted inputs independently of the page's readout and shuffled order. */
function replies(id: number, roster: number[], crossCheck: boolean) {
  const days = new Map<number, Map<number, Point>>(roster.map((seed) => [seed, new Map()]));
  const seen = new Set<number>();
  const lines = gunzipSync(readFileSync(file(output, id))).toString("utf8").trimEnd().split("\n");
  let late = 0;
  for (const line of lines) {
    const row: Reply = JSON.parse(line);
    const seed = Number(row.args[4]), day = days.get(seed);
    if (!day) throw Error(`unexpected railroad ${seed}`);
    const { west, east } = JSON.parse(row.files["freight.json"]!);
    const mph = Math.round(west.speed_limit_mm_s / 447.04);
    const col = west.ready_ms / 120_000;
    const index = (mph - 26) * 31 + col;
    const field = `worker.${seed}.${index}`;
    check(field + ".index", true, Number.isInteger(col) && col >= 0 && col < 31 && mph >= 26 && mph <= 50);
    check(field + ".speed", [west.speed_limit_mm_s, east.speed_limit_mm_s], Array(2).fill(mph === 36 ? 16000 : Math.round(mph * 447.04)));
    check(field + ".unique", true, !seen.has(row.id) && !day.has(index) && row.finished >= row.started);
    seen.add(row.id);
    const expected = scenario(seed, index);
    check(field + ".argv", expected.args, row.args);
    check(field + ".input", hash(JSON.stringify(expected.files)), hash(JSON.stringify(row.files)));
    check(field + ".writes", [], Object.keys(row.run.wrote));
    const amount = receipt(seed, index, row.run), point = price(row.run, seed);
    check(field + ".price", amount, cents(point));
    check(field + ".status", amount === null ? "RC-410" : "priced", point.kind === "refused" ? point.code : point.kind);
    check(field + ".reviewed", maps.find((m) => m.seed === seed)!.cents[index], amount);
    if (row.delayed) {
      check(field + ".superseded", [57, "7"], [seed, row.visibleSeed]);
      late++;
    }
    if (crossCheck && (index === 570 || index === 749)) replay(row, seed, index);
    day.set(index, point);
    if (crossCheck) checked++;
  }
  check("late", step === "present_policy" ? 1 : 0, late);
  const result = new Map<number, Point[]>();
  for (const [seed, day] of days) {
    if (step === "present_policy" && seed === 57) {
      check("superseded.requests", true, day.size > 0 && day.size <= 775);
      evidence.superseded = day.size;
      continue;
    }
    const points = Array.from({ length: 775 }, (_, i) => day.get(i)!);
    check(`${seed}.totals`, [775, 589, 186], [day.size, ...["priced", "refused"].map((kind) => points.filter((p) => p?.kind === kind).length)]);
    result.set(seed, points);
    if (crossCheck) save(join(output, `map-${seed}.json`), { seed, points, raw: hash(readFileSync(file(output, id))) });
  }
  return result;
}

function walks() {
  const faults = { set: 0, unconsulted: 0, changedWinner: 0, unpricedAsPriced: 0 };
  let omissions = 0, buffer = "";
  const traces = join(output, "observed.ndjson.gz");
  for (const seed of seeds) {
    const map = read(join(source, `map-${seed}.json`));
    check("raw." + seed, [seed, hash(readFileSync(file(source, seed)))], [map.seed, map.raw]);
    const points: Point[] = map.points;
    const costs = points.map(cents), expected = maps.find((m) => m.seed === seed)!.cents;
    faults.unpricedAsPriced += costs.filter((c, i) => expected[i] === null && c !== null).length;
    check("source." + seed, expected, costs);
    for (let chance = 0; chance < 5000; chance++) {
      const one = (agent: "greedy" | "scout") => {
        const sample = observe(agent, chance, points);
        if (agent === "scout" && seed === 42 && chance === 7 && process.env.E2E_PLANT === "omit_incumbent") {
          check("plant.precondition", [true, 85], [sample.walk.asked.has(310), sample.walk.asked.size]);
          sample.walk.asked.delete(310);
        }
        const actual = new Set(sample.reads);
        if (actual.size !== sample.walk.asked.size || [...actual].some((i) => !sample.walk.asked.has(i))) faults.set++;
        if (!actual.has(sample.walk.best)) faults.unconsulted++;
        const proof = compare(agent, seed, chance, costs, sample);
        if (proof.originalOmission) omissions++;
        return { ...proof, reads: sample.reads };
      };
      try {
        const greedy = one("greedy"), scout = one("scout");
        buffer += JSON.stringify({ seed, chance, greedy, scout }) + "\n";
      } catch (error: any) {
        const d = error.detail;
        if (!d) throw error;
        if (d.first_differing_field.endsWith(".chosen")) faults.changedWinner++;
        first ??= d;
        violations++;
        buffer += JSON.stringify({ seed, chance, mismatch: d }) + "\n";
      }
      checked++;
      if (chance % 250 === 249) {
        appendFileSync(traces, gzipSync(buffer, { level: 2 }), { flag: checked === 250 ? "wx" : "a" });
        buffer = "";
      }
    }
  }
  if (!violations) check("old_counter", 29130, omissions);
  Object.assign(evidence, { grids: seeds.length, reusedMapPairs: checked, policyWalks: 2 * checked, omissions, faults });
}

function state(view: any, points: Point[], seed: number, chance = 7, fast = false) {
  const { name, width } = view;
  check(name + ".ready", ["done", "done", "775", 0, "Send them again"], [view.state, view.engine, view.count, view.spinning, view.action]);
  check(name + ".labels", ["589 priced · 186 refused · 0 errors", [String(seed), String(chance)], ["polite", "polite"]],
    [view.census, view.seeds, view.live]);
  check(name + ".layout", [0, true], [view.overflow, view.bounds.length === 6 && view.bounds.every(([l, r, h, d]: number[]) =>
    l! >= 0 && r! <= width && r! > l! && h! > 0 && d! <= 1)]);
  const costs = points.map(cents);
  function confirm(agent: "greedy" | "scout") {
    const proof = compare(agent, seed, chance, costs, observe(agent, chance, points));
    check(name + "." + agent, [money(proof.cents!), plan(proof.chosen), `${proof.unique.length} plans read`], view[agent]);
    return proof.cents!;
  }
  const gap = confirm("greedy") - confirm("scout");
  const words = gap > 0 ? `Scout saves ${money(gap)} in crew pay over Greedy.`
    : gap < 0 ? `Greedy saves ${money(-gap)} in crew pay over Scout.` : `Both agents finish at ${view.scout[0]} in crew pay.`;
  check(name + ".winner", words, view.comparison);
  check(name + ".sliders", ["+10 min", fast ? "50 mph" : "44 mph"], view.levers);
  const i = fast ? 749 : 563, amount = costs[i];
  const min = Math.min(...costs.filter((c): c is number => c != null));
  check(name + ".visitor", [fast ? "RC-410" : money(amount!), plan(i), "Selected plan"], view.visitor);
  check(name + ".reason", fast
    ? "RC-410. Equipment proposal refused. The track is rated for 44.7 mph, and the plan asks for more."
    : `The lowest crew bill is ${money(min)}. Yours costs ${money(amount! - min)} more.`, view.selection);
}
function browser() {
  const { visits, assets, version } = read(join(output, "browser.json"));
  const keyboard = step === "keyboard_recovery", grid = step === "price_grid";
  check("widths", keyboard ? [1366, 390] : [1366], visits.map((v: any) => v.width));
  const wasm = Object.keys(assets).filter((p) => /^\/assets\/frr\..+\.wasm$/.test(p));
  check("wasm", [1, hash(readFileSync(new URL("../engine/dist/frr.wasm", import.meta.url)))], [wasm.length, assets[wasm[0]!]]);
  for (const v of visits) {
    const { states, width } = v;
    check("browser", [[], [], grid || keyboard, true], [v.errors, v.blocked, v.reduced, v.workers.some((w: string) => !!assets[w])]);
    if (grid) {
      const order = [42, ...seeds.filter((seed) => seed !== 42)];
      check("grids", order, states.map((s: any) => Number(s.seeds[0])));
      for (const [i, seed] of order.entries()) {
        const points = replies(seed, [seed], true).get(seed)!;
        check("requests." + seed, 775, states[i].calls);
        state(states[i], points, seed);
      }
      check("native", seeds.flatMap((seed) => [[seed, 570, 0], [seed, 749, 1]]), controls.sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]!));
      Object.assign(evidence, { controls, submissions: checked, grids: order.length, priced: 589 * order.length, refused: 186 * order.length });
    } else {
      const days = replies(width, keyboard ? [42] : [42, 57, 7], false);
      const day = days.get(42)!;
      const usual = ["default", "refused", "restored"];
      check("sequence", keyboard ? ["failure", ...usual] : [...usual, "busy", "changed", "reused"], states.map((s: any) => s.name));
      const get = (name: string) => states.find((s: any) => s.name === name);
      for (const name of usual) {
        state(get(name), day, 42, 7, name === "refused");
        check("default.count", 775, get(name).calls);
      }
      if (keyboard) {
        const lost = get("failure"), count = Number(lost.count);
        check("interruption", [true, "failed", "failed", "Retry grid", true, 0, 0],
          [v.damaged >= 1, lost.state, lost.engine, lost.action, count > 0 && count <= 6, lost.calls, lost.spinning]);
        check("errors", `0 priced · 0 refused · ${count} errors · ${775 - count} unsubmitted`, lost.census);
        check("no_ranking", false, /Infinity|NaN|\$|[Ss]aves/.test([lost.comparison, lost.selection, ...lost.greedy, ...lost.scout].join(" ")));
      } else {
        const busy = get("busy"), changed = get("changed"), reused = get("reused");
        check("reset", ["busy", ["57", "7"], true, "—", "—"], [busy.state, busy.seeds, Number(busy.count) < 775, busy.greedy[0], busy.scout[0]]);
        check("late.sequence", ["hold", "release", "late"], v.events.map((e: any) => e.stage));
        check("late.seed", [1, "7"], [new Set(v.events.map((e: any) => e.id)).size, v.events[2].seed]);
        state(changed, days.get(7)!, 7, 7, true);
        state(reused, days.get(7)!, 7, 234, true);
        check("search_only", [1550 + Number(evidence.superseded), changed.calls], [changed.calls, reused.calls]);
      }
      checked++;
    }
  }
  Object.assign(evidence, { version, wasm, visits: visits.map((v: any) => ({ width: v.width, damaged: v.damaged, workers: v.workers })) });
}
try {
  if (step === "count_observations") walks();
  else browser();
} catch (e: any) {
  if (!e.detail) throw e;
  violations++;
  first ??= e.detail;
}
save(join(output, "checks.json"), { step, checked, violations, first, evidence });
