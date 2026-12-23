/** The browser gym reuses one measured map. Only a policy's own cost reads count toward its effort. */
import { PLAN, cards, line, why } from "./plan";
import type { Run } from "./wasi";

export const LEAVE = Array.from({ length: 31 }, (_, i) => i * 2);
export const LIMIT = Array.from({ length: 25 }, (_, i) => 26 + i);
export const W = LEAVE.length, H = LIMIT.length, START = 10 * W;
export const plan = (i: number) => `+${LEAVE[i % W]} min, ${LIMIT[Math.floor(i / W)]} mph`;
export function scenario(seed: number, i: number) {
  const inputs = { ...PLAN, seed, leave: LEAVE[i % W]!, limit: LIMIT[Math.floor(i / W)]! };
  return line(cards(inputs), seed, ["--max-events", "4096"]);
}

export type Point =
  | { kind: "priced"; cents: number }
  | { kind: "refused"; code: string; reason: string }
  | { kind: "error" | "partial" | "unavailable" | "missing" };
type Reply = Pick<Run, "code" | "out" | "err">;

export function price(answer: Reply | undefined, seed: number): Point {
  if (!answer) return { kind: "missing" };
  if (answer.code !== 0) {
    const code = /^run-physical: (RC-\d+)\b/.exec(answer.err)?.[1];
    if (answer.code === 1 && code === "RC-410" && !answer.out && answer.err.startsWith("run-physical: RC-410 equipment proposal:")) {
      const detail = why(answer.err);
      return { kind: "refused", code, reason: `Equipment proposal refused. ${detail.say}` };
    }
    return { kind: "error" };
  }
  if (!answer.out?.trim()) return { kind: "missing" };
  let report;
  try {
    report = JSON.parse(answer.out);
  } catch {
    return { kind: "error" };
  }
  if (report?.schema !== "frr.physical-replay/v1" || report.seed !== String(seed)) return { kind: "error" };
  if (report.status === "paused" || report.pending > 0) return { kind: "partial" };
  if (report.status !== "completed" || report.pending !== 0) return { kind: "error" };
  const actual = report.crew?.actual, summary = actual?.summary, pay = summary?.pay, pricing = actual?.pricing;
  if (summary?.open > 0 || summary?.unreported > 0) return { kind: "partial" };
  if (!Number.isSafeInteger(summary?.expected) || summary.expected <= 0 ||
      summary.open !== 0 || summary.unreported !== 0 ||
      summary.reported !== summary.expected || summary.released !== summary.expected ||
      pay?.basis !== "synthetic_usd_at_final_release" || pay.complete_cost_cents == null ||
      !Array.isArray(pricing?.charges) || !pricing.charges.length ||
      !Array.isArray(pricing.pending) || pricing.pending.length || !Array.isArray(pricing.gaps) || pricing.gaps.length ||
      pay.pending_duties !== 0 || pay.pricing_gaps !== 0 || pay.components !== pricing.charges.length) {
    return { kind: "unavailable" };
  }
  let cents = 0;
  for (const charge of pricing.charges) {
    if (!Number.isSafeInteger(charge?.cents) || charge.cents < 0) return { kind: "error" };
    cents += charge.cents;
    if (!Number.isSafeInteger(cents)) return { kind: "error" };
  }
  return String(cents) === pay.complete_cost_cents && pay.known_component_cents === pay.complete_cost_cents
    ? { kind: "priced", cents } : { kind: "error" };
}

const random = (seed: number) => () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
export type Agent = "greedy" | "scout";
export interface Walk {
  path: number[];
  best: number;
  asked: Set<number>;
}

export function search(agent: Agent, seed: number, read: (i: number) => Point | undefined): Walk {
  const asked = new Set<number>(), path: number[] = [];
  let best = START;
  function cost(i: number) {
    const point = read(i);
    asked.add(i);
    return point?.kind === "priced" ? point.cents : Infinity;
  }
  function climb(at: number) {
    for (;;) {
      path.push(at);
      if (cost(at) < cost(best)) best = at;
      const c = at % W, r = Math.floor(at / W);
      const options = [c ? at - 1 : -1, c < W - 1 ? at + 1 : -1, r ? at - W : -1, r < H - 1 ? at + W : -1];
      const next = options.reduce((a, b) => (b >= 0 && cost(b) < cost(a) ? b : a), at);
      if (next === at) return;
      at = next;
    }
  }
  if (agent === "greedy") climb(START);
  else {
    const roll = random(seed);
    const tries = Array.from({ length: 24 }, () => Math.floor(roll() * W * H));
    for (const i of tries) {
      path.push(i);
      if (cost(i) < cost(best)) best = i;
    }
    // Stable sort keeps the first draw on a tie, including two unpriced points.
    for (const i of [...new Set(tries)].sort((a, b) => cost(a) - cost(b)).slice(0, 3)) climb(i);
    path.push(best);
  }
  return { best, path, asked };
}

const dollars = (cents: number) => `$${Math.floor(cents / 100)}.${String(cents % 100).padStart(2, "0")}`;
export function label(p?: Point) {
  switch (p?.kind) {
    case "priced": return dollars(p.cents);
    case "refused": return p.code;
    case "error": return "Run failed";
    case "partial": return "Unfinished";
    case "unavailable": return "Pay unavailable";
    case "missing": return "No output";
    default: return "Waiting";
  }
}
function explain(p?: Point) {
  switch (p?.kind) {
    case "refused": return `${p.code}. ${p.reason}`;
    case "error": return "Engine error. The run couldn’t be verified.";
    case "partial": return "The run stopped before it finished.";
    case "unavailable": return "The run finished without a complete crew bill.";
    case "missing": return "No engine output for this plan.";
    default: return label(p);
  }
}
export function comparison(greedy?: Point, scout?: Point) {
  if (greedy?.kind !== "priced" || scout?.kind !== "priced") {
    return [greedy?.kind !== "priced" && `Greedy — ${explain(greedy)}`,
            scout?.kind !== "priced" && `Scout — ${explain(scout)}`, "No cost comparison."].filter(Boolean).join(" ");
  }
  const gap = greedy.cents - scout.cents;
  if (gap === 0) return `Both agents finish at ${label(scout)} in crew pay.`;
  return `${gap > 0 ? "Scout" : "Greedy"} saves ${dollars(Math.abs(gap))} in crew pay over ${gap > 0 ? "Greedy" : "Scout"}.`;
}
export function selection(p: Point | undefined, best?: number) {
  if (p?.kind !== "priced") return explain(p);
  if (best === undefined) return `Your crew bill is ${label(p)}.`;
  return p.cents === best ? `Your plan matches the lowest crew bill of ${label(p)}.`
    : `The lowest crew bill is ${dollars(best)}. Yours costs ${dollars(p.cents - best)} more.`;
}

/** Leave at most one outstanding request per thread. A new grid gets its own state,
 * and never has to remove another figure's jobs from the shared worker queue. */
export class Survey {
  readonly points = new Array<Point | undefined>(W * H).fill(undefined);
  readonly counts = { priced: 0, refused: 0, partial: 0, unavailable: 0, missing: 0, error: 0 };
  settled = 0;
  cancelled = false;
  constructor(readonly seed: number) {}

  async fill(threads: number, ask: (i: number) => Promise<Reply | undefined>, show: (i: number) => void) {
    const order = Array.from(this.points.keys());
    const roll = random(this.seed);
    for (let i = order.length; i-- > 1; ) {
      const j = Math.floor(roll() * (i + 1));
      [order[i], order[j]] = [order[j]!, order[i]!];
    }
    let cursor = 0, stopped = false;
    const work = async () => {
      while (!stopped && !this.cancelled && cursor < order.length) {
        const i = order[cursor++]!;
        let point: Point;
        try {
          point = price(await ask(i), this.seed);
        } catch {
          // A broken worker or failed download is not a decision by the engine.
          // Let in-flight requests settle, without starting hundreds more.
          point = { kind: "error" };
          stopped = true;
        }
        if (this.cancelled) return;
        this.points[i] = point;
        this.counts[point.kind]++;
        this.settled++;
        show(i);
      }
    };
    await Promise.all(Array.from({ length: threads }, work));
  }
}
