/** An independent reader for the six synthetic crew-cost maps. Never bundled into the site. */
import { search, type Agent, type Point, type Walk } from "../src/client/gym-search";

export const seeds = [1, 7, 42, 57, 1007, 95301];
// [Greedy index, cents, distinct reads, Scout reads]. Scout selected index 583 at 24,270 cents in all six.
const controls = [
  [569, 24613, 58, 84], [570, 24790, 61, 85], [570, 24809, 61, 85],
  [569, 24762, 58, 87], [570, 24758, 61, 77], [570, 24869, 63, 74],
];

export function check(field: string, expected: unknown, actual: unknown) {
  if (JSON.stringify(expected) !== JSON.stringify(actual)) {
    const detail = { first_differing_field: field, expected, observed: actual };
    throw Object.assign(Error(JSON.stringify(detail)), { detail });
  }
}

export function receipt(seed: number, i: number, reply: { code: number; out: string; err: string }) {
  const id = `grid.${seed}.${i}`;
  if (i >= 589) {
    const requested = Math.round((26 + Math.floor(i / 31)) * 447.04);
    check(id + ".refusal", [1, "", true, true], [reply.code, reply.out,
      reply.err.startsWith("run-physical: RC-410 equipment proposal: EquipmentFault {"),
      reply.err.includes(`issue: RequestedSpeed { requested_mm_s: ${requested}, maximum_mm_s: 20000 }`)]);
    return null;
  }
  check(id + ".exit", 0, reply.code);
  const report = JSON.parse(reply.out);
  check(id + ".run", ["completed", 0, String(seed), 19], [report.status, report.pending, report.seed, report.cars]);
  const { summary, pricing } = report.crew.actual;
  check(id + ".release", [4, 4, 0, 0, 0], [summary.expected, summary.released, summary.open, pricing.pending.length, pricing.gaps.length]);
  check(id + ".basis", ["synthetic_usd_at_final_release", 20], [summary.pay.basis, pricing.charges.length]);
  let cents = 0n;
  for (const charge of pricing.charges) {
    check(id + ".cents", true, Number.isSafeInteger(charge.cents) && charge.cents >= 0);
    cents += BigInt(charge.cents);
  }
  check(id + ".sum", [String(cents), true], [summary.pay.complete_cost_cents, Number.isSafeInteger(Number(cents))]);
  return Number(cents);
}

const sorted = (s: Set<number>) => [...s].sort((a, b) => a - b);
export function observe(name: Agent, seed: number, map: Point[]) {
  const reads: number[] = [];
  const walk = search(name, seed, (i) => {
    reads.push(i);
    if (!map[i]) throw Error(`missing policy input ${i}`);
    return map[i];
  });
  return { walk, reads };
}

/** Reconstruct the original draw order independently. Keep an extra set for the previous
 * counter (draws and the entire neighborhood, without an incumbent-only comparison). */
function reference(name: Agent, seed: number, costs: (number | null)[]) {
  const path: number[] = [], previous = new Set<number>();
  const value = (i: number) => costs[i] ?? Infinity;
  let choice = 310;
  const consider = (i: number) => {
    previous.add(i);
    path.push(i);
    if (value(i) < value(choice)) choice = i;
  };
  const descend = (start: number) => {
    let x = start;
    for (;;) {
      consider(x);
      const row = Math.floor(x / 31), col = x % 31;
      let cheapest = x;
      for (const [dc, dr] of [[-1, 0], [1, 0], [0, -1], [0, 1]] as const) {
        if (row + dr < 0 || row + dr >= 25 || col + dc < 0 || col + dc >= 31) continue;
        const n = x + dc + 31 * dr;
        previous.add(n);
        if (value(n) < value(cheapest)) cheapest = n;
      }
      if (cheapest === x) break;
      x = cheapest;
    }
  };
  if (name === "greedy") descend(310);
  else {
    const starts: number[] = [];
    for (let n = 1; n <= 24; ++n) {
      const a = (seed + 1831565813 * n) >>> 0;
      let b = Math.imul(a ^ (a >>> 15), a | 1);
      b ^= b + Math.imul(b ^ (b >>> 7), b | 61);
      const x = Math.floor(((b ^ (b >>> 14)) >>> 0) * 775 / 2 ** 32);
      consider(x);
      if (starts.includes(x)) continue;
      // Insertion after ties preserves first draw order, even for refusals.
      const before = starts.findIndex((y) => value(x) < value(y));
      starts.splice(before < 0 ? starts.length : before, 0, x);
    }
    starts.slice(0, 3).forEach(descend);
    path.push(choice);
  }
  return { best: choice, path, previous };
}

export function compare(name: Agent, railroad: number, seed: number, costs: (number | null)[], result: { walk: Walk; reads: number[] }) {
  const { walk, reads } = result, id = `${railroad}.${seed}.${name}`;
  const ref = reference(name, seed, costs);
  const unique = sorted(new Set(reads));
  check(id + ".consulted", unique, sorted(walk.asked));
  check(id + ".count", unique.length, walk.asked.size);
  check(id + ".baseline", sorted(new Set([...ref.previous, 310])), unique);
  check(id + ".path", ref.path, walk.path);
  check(id + ".chosen", ref.best, walk.best);
  check(id + ".witness", true, unique.includes(walk.best));
  const cents = costs[walk.best];
  if (seed === 7 && seeds.includes(railroad)) {
    const control = controls[seeds.indexOf(railroad)]!;
    check(id + ".reviewed", name === "greedy" ? control.slice(0, 3) : [583, 24270, control[3]], [walk.best, cents, unique.length]);
  }
  return { chosen: walk.best, cents, unique, path: walk.path, originalOmission: !ref.previous.has(310) };
}
