/** Run with bun test test/gym.test.ts. The maps are fixed inputs from the original review.
 * The refusal test runs the local Wasm. The complete fresh worker replay belongs to web_gym_accounting. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { comparison, label, price, scenario, search, selection, Survey, type Point } from "../src/client/gym-search";
import { run } from "../src/client/wasi";
import { maps } from "./gym-maps.json";
import { check, compare, observe, receipt, seeds } from "./gym-oracle";

const point = (cents: number | null): Point =>
  cents === null ? { kind: "refused", code: "RC-410", reason: "Equipment proposal refused." } : { kind: "priced", cents };
const base = maps.find((m) => m.seed === 42)!;
const grid = base.cents.map(point);

function same(id: string, expected: unknown, got: unknown) {
  check(id, expected, got);
  console.log(JSON.stringify({ case: id, expected, observed: got, first_differing_field: null }));
}
function caught(id: string, field: string, run: () => unknown) {
  let difference;
  try {
    run();
  } catch (e: any) {
    if (!e.detail) throw e;
    difference = e.detail;
  }
  expect(difference?.first_differing_field).toBe(field);
  console.log(JSON.stringify({ case: id, ...difference }));
}

test("scout_incumbent_observed", () => {
  same("captured.roster", seeds, maps.map((m) => m.seed));
  for (const { seed, cents } of maps) {
    same(`${seed}.points`, [775, 186], [cents.length, cents.filter((c) => c === null).length]);
    const points = cents.map(point);
    for (const agent of ["greedy", "scout"] as const) {
      const result = observe(agent, 7, points);
      const proof = compare(agent, seed, 7, cents, result);
      same(`${seed}.${agent}.first-read`, true, proof.unique.includes(310));
      if (agent === "scout") {
        expect(proof.originalOmission).toBe(true);
        expect(result.walk.asked.delete(310)).toBe(true);
        caught("omit_incumbent", `${seed}.7.scout.consulted`, () => compare(agent, seed, 7, cents, result));
      }
    }
  }
});

test("scout_existing_start", () => {
  for (const [seed, first] of [[234, true], [54, false]] as const) {
    const result = observe("scout", seed, grid);
    const { unique, path, originalOmission } = compare("scout", 42, seed, base.cents, result);
    const draws = path.slice(0, 24);
    same(`${seed}.revisit`, [true, first, false], [draws.includes(310), draws[0] === 310, originalOmission]);
    const id = `${seed}.distinct`;
    const size = (n: number) => check(id, unique.length, n);
    size(result.walk.asked.size);
    caught("always_add_one", id, () => size(result.walk.asked.size + 1));
    caught("read_entire_map", id, () => size(grid.length));
    caught("repeated_read", id, () => size(result.reads.length));
  }
  const { walk, reads } = observe("scout", 7, grid);
  const draws = walk.path.slice(0, 24);
  same("draws", [24, 23, 2], [draws.length, new Set(draws).size, draws.filter((i) => i === 757).length]);
  const refusedNeighbor = reads.find((i) => i >= 589 && !draws.includes(i));
  expect(refusedNeighbor).toBeDefined();
  expect(walk.asked.has(refusedNeighbor!)).toBe(true);
  expect(reads.filter((i) => i === 583).length).toBeGreaterThan(1);
});

test("policy_trace_identity", () => {
  for (const name of ["greedy", "scout"] as const) {
    const normal = observe(name, 7, grid);
    const reversed: Point[] = [];
    for (let i = 774; i >= 0; --i) reversed[i] = grid[i]!;
    const replay = observe(name, 7, reversed);
    const expected = compare(name, 42, 7, base.cents, normal);
    for (const frames of [1, 3, replay.walk.path.length]) {
      // Replay display frames and inspect the entire terrain without going through the policy callback.
      for (let n = 0; n < replay.walk.path.length; n += frames) replay.walk.path.slice(0, n + frames).forEach((i) => label(reversed[i]));
      reversed.forEach(label);
      check(name + ".display", expected, compare(name, 42, 7, base.cents, replay));
      check(name + ".reads", normal.reads, replay.reads);
    }
    same(name + ".choice", name === "greedy" ? [570, 24809, 61] : [583, 24270, 85], [expected.chosen, expected.cents, expected.unique.length]);
  }
  const shifted = observe("scout", 8, grid);
  caught("extra_random", "42.7.scout.baseline", () => compare("scout", 42, 7, base.cents, shifted));
  const greedy = observe("greedy", 7, grid);
  greedy.walk.best = 579;
  caught("global_cheat", "42.7.greedy.chosen", () => compare("greedy", 42, 7, base.cents, greedy));
  const ties = Array<number>(775).fill(5);
  ties[311] = ties[279] = 2;
  const tie = observe("greedy", 0, ties.map(point));
  same("equal_neighbors", [310, 311], compare("greedy", 0, 0, ties, tie).path);
  tie.walk.path[1] = 279;
  caught("tie_order", "0.0.greedy.path", () => compare("greedy", 0, 0, ties, tie));
});

test("unpriced_has_no_gap", async () => {
  const wasm = new WebAssembly.Module(readFileSync(new URL("../engine/dist/frr.wasm", import.meta.url)));
  const request = (i: number) => {
    const { args, files } = scenario(42, i);
    return run(wasm, args, files);
  };
  const fast = request(749), legal = request(563);
  same("50_then_44", [null, base.cents[563]], [receipt(42, 749, fast), receipt(42, 563, legal)]);
  const refused = price(fast, 42), known = price(legal, 42);
  expect(selection(refused, 24270)).toContain("RC-410. Equipment proposal refused. The track is rated for 44.7 mph");
  expect(selection(known, 24270)).toContain("$");
  same("44.price", point(base.cents[563]!), known);
  const change = (edit: (report: any) => void) => {
    const r = JSON.parse(legal.out);
    edit(r);
    return price({ ...legal, out: JSON.stringify(r) }, 42);
  };
  const failed = new Survey(42);
  await failed.fill(1, async () => { throw Error("test worker failure"); }, () => {});
  const error = failed.points.find((p) => p !== undefined)!;
  const missing = price(undefined, 42);
  const unpaid = change((r) => { r.crew.actual.summary.pay.complete_cost_cents = null; });
  const partial = change((r) => { r.pending = 2; r.status = "paused"; });
  same("grid.outcomes", ["RC-410", "Run failed", "No output", "Pay unavailable", "Unfinished"],
    [refused, error, missing, unpaid, partial].map(label));
  same("worker.stopped", [1, 1, 0], [failed.settled, failed.counts.error, failed.counts.refused]);
  for (const p of [refused, error, missing, unpaid, partial]) {
    for (const text of [selection(p, 0), comparison(p, known), comparison(known, p), comparison(p, p)]) {
      expect(text).not.toMatch(/Infinity|NaN|\$|[Ss]aves|[Bb]oth agents/);
    }
  }
  const all = Array<Point>(775).fill(unpaid);
  const none = (agent: "greedy" | "scout") => all[search(agent, 7, (i) => all[i]).best];
  expect(comparison(none("greedy"), none("scout"))).toContain("No cost comparison");
  const altered = [
    change((r) => r.crew.actual.summary.pay.known_component_cents = "0"),
    change((r) => r.crew.actual.pricing.charges[0].cents++),
    change((r) => r.crew.actual.pricing.charges[0].cents = 0.125),
    change((r) => r.crew.actual.pricing.charges[0].cents = Number.MAX_SAFE_INTEGER),
    price({ ...fast, code: 2 }, 42), price({ ...fast, err: "worker lost" }, 42), price(legal, 57),
  ];
  for (const bad of altered) expect(bad.kind).toBe("error");
  expect(change((r) => r.crew.actual.summary.open++).kind).toBe("partial");
  expect(change((r) => r.crew.actual.summary.released--).kind).toBe("unavailable");
  expect(change((r) => r.crew.actual.summary.pay.basis = "planned").kind).toBe("unavailable");
  for (const field of ["pending", "gaps"]) expect(change((r) => r.crew.actual.pricing[field].push(1)).kind).toBe("unavailable");
  caught("infinity", "copy", () => check("copy", selection(refused, 0), "You are $Infinity away."));
  caught("worker_as_refusal", "error", () => check("error", error.kind, "refused"));
  caught("missing_zero", "missing", () => check("missing", missing.kind, "priced"));
}, 120_000);

test("agent_comparison_direction", () => {
  const answers = [
    [222, 222, "Both agents finish at $2.22 in crew pay."],
    [123, 111, "Scout saves $0.12 in crew pay over Greedy."],
    [0, 123, "Greedy saves $1.23 in crew pay over Scout."],
    [24809, 24270, "Scout saves $5.39 in crew pay over Greedy."],
  ] as const;
  for (const [a, b, words] of answers) {
    same(`${a}.${b}.direction`, words, comparison(point(a), point(b)));
    if (a === b) continue;
    caught("opposite", "winner", () => check("winner", words, comparison(point(b), point(a))));
    caught("false_tie", "tie", () => check("tie", words, comparison(point(a), point(a))));
  }
});

test("seed_change_while_pricing", async () => {
  const old = new Survey(1), current = new Survey(42);
  const stale: number[] = [], active = new Set<number>();
  let deliver!: (r: { code: number; out: string; err: string }) => void;
  const delayed = old.fill(1, () => new Promise((resolve) => { deliver = resolve; }), (i) => stale.push(i));
  old.cancelled = true;
  const answer = (seed: number, cents: number | null) => cents === null
    ? { code: 1, err: "run-physical: RC-410 equipment proposal: EquipmentFault { issue: RequestedSpeed { requested_mm_s: 22352, maximum_mm_s: 20000 } }", out: "" }
    : { code: 0, err: "", out: JSON.stringify({
        schema: "frr.physical-replay/v1", seed: String(seed), status: "completed", pending: 0,
        crew: { actual: {
          pricing: { charges: [{ cents }], gaps: [], pending: [] },
          summary: { expected: 1, reported: 1, released: 1, open: 0, unreported: 0,
            pay: { basis: "synthetic_usd_at_final_release", known_component_cents: String(cents),
              complete_cost_cents: String(cents), components: 1, pending_duties: 0, pricing_gaps: 0 } },
        } },
      }) };
  let visitor = 749;
  await current.fill(3, async (i) => {
    if (i % 3 === 1) await Promise.resolve();
    return answer(42, base.cents[i]!);
  }, (i) => { active.add(i); });
  expect(current.points[visitor]!.kind).toBe("refused");
  visitor = 563;
  deliver(answer(1, 1));
  await delayed;
  const selected = current.points[visitor];
  same("active_generation", [775, 775, 589, 186, 0, 0, 0, point(base.cents[visitor]!)],
    [active.size, current.settled, current.counts.priced, current.counts.refused, current.counts.error, old.settled, stale.length, selected]);
  const winner = search("scout", 7, (i) => current.points[i]);
  expect(winner.asked.has(310)).toBe(true);
  expect(winner.asked.has(winner.best)).toBe(true);
  same("unchanged_choice", [583, 85], [winner.best, winner.asked.size]);
  caught("stale_point", "active.price", () => check("active.price", selected, price(answer(1, 1), 1)));
});
