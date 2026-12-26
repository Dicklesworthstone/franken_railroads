/**
 * Numbers the page prints, worked out at build time from the recorded files in data/. Each `must`
 * pins one that appears in the copy, so a new recording can't leave a sentence behind.
 */
import { readFileSync } from "node:fs";
import reader from "../../tools/public_rail/sheet.js";
import crewReader from "../../tools/public_rail/sheet_crew.js";
import line from "../../tools/public_rail/sheet_line.js";
import heldSheet from "../data/held-crew.json";
import normalSheet from "../data/normal-crew.json";
import comparison from "../data/recorded/comparison.json";
import empties from "../data/recorded/empties.json";
import forces from "../data/recorded/forces.json";
import journey from "../data/recorded/journey.json";
import profile from "../data/recorded/profile.json";
import refusals from "../data/recorded/refusals.json";
import speeds from "../data/recorded/speeds.json";
import { totals, type Recording } from "./proof-record";

export function must<T>(what: string, got: T, want: T) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${what} is now ${JSON.stringify(got)}; the page says ${JSON.stringify(want)}.`);
  return got;
}
export const usd = (cents: number, places = 2) =>
  `${cents < 0 ? "−" : ""}$${(Math.abs(cents) / 100).toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places })}`;
/** Milliseconds as 23:56.713, with hours when there are any. */
export function span(ms: number, places = 3) {
  const s = ms / 1000, h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60;
  const rest = (s % 60).toFixed(places).padStart(places ? places + 3 : 2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${rest}` : `${m}:${rest}`;
}
export const hour = (ms: number) => `${String(Math.floor(ms / 3_600_000)).padStart(2, "0")}:${String(Math.floor(ms / 60_000) % 60).padStart(2, "0")}`;

/* ---------- The meet ---------- */
const ACTIVITIES = ["other_mandatory_service", "operating", "securement", "administrative_handover"] as const;
const PHASES = ["Exogenous", "InfraChange", "Release", "Movement", "Grant", "Yard", "Crew", "Decision", "Observe"];
function readRun(sheet: unknown) {
  const model = reader.validate(sheet);
  const plan = line.prepare(model);
  const events: any[] = model.events;
  const end = line.project(plan, events.length);
  const crew = crewReader.crewAt(model, events.length);
  const at = (test: (a: any) => boolean) => Number(events.findLast((e) => test(e.action)).t);
  return {
    events: events.length,
    kinds: events.map((e) => e.action.kind as string),
    moves: events.filter((e) => ["enter", "head_exit", "rear_clear"].includes(e.action.kind)).map((e) => ({ id: `${e.action.kind} ${e.action.train} ${e.action.unit}`, t: Number(e.t) })),
    phases: PHASES.map((name, i) => ({ name, count: events.filter((e) => e.key.phase === i).length })),
    lastClear: at((a) => a.kind === "rear_clear"),
    lastRelease: at((a) => a.kind === "crew" && a.stage === "released"),
    trains: end.trains.map((t: any) => ({ dir: t.dir as "East" | "West", rolling: Number(t.rolling), waiting: Number(t.waiting), fuel: Number(t.fuel) })),
    people: crew.trains.flatMap((t: any) =>
      t.people.map((p: any, i: number) => ({
        dir: t.dir as "East" | "West",
        role: i ? "conductor" : "engineer",
        cost: Number(p.cost),
        parts: { start: Number(p.pay.components.start), ...Object.fromEntries(ACTIVITIES.map((a) => [a, Number(p.pay.components["activity:" + a])])) } as Record<string, number>,
      })),
    ),
    closed: Number(crew.total.closed),
    paid: Number(crew.total.cost),
  };
}
export const held = readRun(heldSheet);
export const plain = readRun(normalSheet);
export const fuel = (r: typeof held) => r.trains.reduce((n: number, t: { fuel: number }) => n + t.fuel, 0);
const movedBy = held.moves.map((m) => m.t - plain.moves.find((p) => p.id === m.id)!.t);
must("Movements that shifted by 300 s", [movedBy.length, movedBy.filter((d) => d === 300_000).length], [45, 45]);
must("Pay without and with the work", [plain.paid, held.paid], [30_397, 31_997]);
must("Fuel", [fuel(plain), fuel(held)], [339_285, 339_285]);
must("Events", [plain.events, held.events], [61, 67]);
must("The westbound's wait", held.trains[1]!.waiting, 1_436_713);
for (const p of held.people) must(`${p.dir} ${p.role}'s pay adds up`, Object.values<number>(p.parts).reduce((a, b) => a + b, 0), p.cost);

/* ---------- Two operating plans ---------- */
const c = comparison as any;
const arrivals = (side: "baseline" | "candidate") => ["1", "2"].map((id) => c.cars.find((x: any) => x.car === id)[side].arrival_event.t as number);
export const plans = {
  arrivals: { one: arrivals("baseline"), two: arrivals("candidate") },
  onTime: { one: c.baseline.counts.arrived_on_time as number, two: c.candidate.counts.arrived_on_time as number },
  low: { one: Number(c.commercial.baseline.liquidity.payments_first.minimum.cash_cents), two: Number(c.commercial.candidate.liquidity.payments_first.minimum.cash_cents) },
  close: { one: Number(c.commercial.closing_cash_cents.baseline), two: Number(c.commercial.closing_cash_cents.candidate) },
  earned: { one: Number(c.commercial.recognized_cents.baseline), two: Number(c.commercial.recognized_cents.candidate) },
  extra: { one: Number(c.commercial.extra_opening_cents.baseline), two: Number(c.commercial.extra_opening_cents.candidate) },
};
must("Arrivals under the two plans", plans.arrivals, { one: [31_893_367, 35_493_367], two: [31_894_680, 31_894_680] });
must("Lowest cash", plans.low, { one: -50_000, two: 10_000 });
must("Closing cash", plans.close, { one: 130_000, two: 130_000 });
must("Extra opening cash", plans.extra, { one: 52_000, two: 0 });

/* ---------- The two cars ---------- */
const j = journey as any;
const ready = Object.fromEntries(j.committed_readiness.map((r: any) => [r.car, r.event.t])) as Record<string, number>;
const arrived = Object.fromEntries(j.onward.destination_arrivals.map((r: any) => [r.car, r.arrived_ms])) as Record<string, number>;
const leaves = Object.fromEntries(j.onward.car_departures.map((r: any) => [r.car, r.committed_by.t])) as Record<string, number>;
const inbound = Object.fromEntries(j.physical.car_arrivals.map((r: any) => [r.car, r.committed_by.t])) as Record<string, number>;
const first = j.history[0].legs;
export const cars = {
  depart: first[0].depart_ms as number,
  cutoff: first[1].cutoff_ms as number,
  promise: j.history[0].promised_delivery_ms as number,
  yard: inbound["1"]!,
  one: { ready: ready["1"]!, leaves: leaves["1"]!, arrives: arrived["1"]! },
  two: { ready: ready["2"]!, leaves: leaves["2"]!, arrives: arrived["2"]!, rebooked: j.delivered_reports[0].delivered_ms as number },
};
must("Car 2 missed the cutoff by", cars.two.ready - cars.cutoff, 26_135);
must("Car 2 arrived after car 1 by", cars.two.arrives - cars.one.arrives, 3_600_000);
must("Car 2 was late by", cars.two.arrives - cars.promise, 693_367);

/* ---------- Empty cars ---------- */
export interface Empties { cars: number; elevator: number; mill: number; left: number; moves: number; penalties: number; total: number }
export const emptyRuns: Empties[] = Object.entries(empties as any).map(([n, r]: [string, any]) => {
  const to = (id: number) => r.deliveries.filter((d: any) => d.yard.id === id).reduce((s: number, d: any) => s + d.cars, 0);
  return { cars: +n, elevator: to(2), mill: to(3), left: r.cars.closing, moves: +r.cost_minor.movement, penalties: +r.cost_minor.unfilled_orders, total: +r.total_cost_minor };
});
must("Five empties", emptyRuns[4], { cars: 5, elevator: 3, mill: 2, left: 0, moves: 600, penalties: 2000, total: 2600 });

/* ---------- Refused plans ---------- */
export const refused = refusals as Record<string, { exit: number; stderr: string[] }>;
must("Exit codes", Object.values(refused).map((r) => r.exit), [0, 1, 1, 1, 1, 1]);

/* ---------- Physics ---------- */
export const force = Object.fromEntries(Object.entries((forces as any).plans).map(([k, v]: [string, any]) => [k, v.peak])) as Record<"head" | "sync" | "late1" | "late4", { pull: number; push: number }>;
export const corridor = profile as { knots: [number, number][]; loop_m: [number, number]; rise_m: number; features: number };

/* ---------- Public data ---------- */
export const MILES: Record<string, number> = { UP: 24_982, BNSF: 24_092, CSX: 15_940, NS: 14_305, CPKC: 5_869, CN: 5_635, Others: 41_772 };
export const totalMiles = Object.values(MILES).reduce((a, b) => a + b, 0);
export const bigShare = Math.round((100 * (totalMiles - MILES.Others!)) / totalMiles);
must("Share of the six", bigShare, 68);
export const weeks = (speeds as any).weeks as string[];
/** The average of a railroad's weekly speeds in one year, to a tenth. */
export const meanSpeed = (road: string, year: string) => {
  const v = ((speeds as any).mph[road] as (number | null)[]).filter((n, i): n is number => n !== null && weeks[i]!.startsWith(year));
  return Math.round((10 * v.reduce((a, b) => a + b, 0)) / v.length) / 10;
};
must("Weeks", [weeks.length, weeks[0], weeks.at(-1)], [505, "2017-03-29", "2026-11-25"]);

/** How long the westbound's head, then only its rear, held section 7. */
const heldModel = reader.validate(heldSheet);
const west = [...heldModel.trains.values()].find((r: any) => r.dir === "West") as any;
const seven = west.spans[west.route.indexOf(7)];
const tick = (i: number) => Number(heldModel.events[i - 1].t);
export const section7 = { head: tick(seven.exit) - tick(seven.enter), rear: tick(seven.clear) - tick(seven.exit) };
must("The rear's hold on section 7", section7.rear, 1_449_901);

/* ---------- The agent interface ---------- */
/** The registry has 64-bit limits that JavaScript can't hold, so only the three fields used here are read. */
const field = (row: string, key: string) => new RegExp('^' + key + ' = "(.+)"$', "m").exec(row)![1]!;
export const verbs = readFileSync(new URL("../../registries/verbs.toml", import.meta.url), "utf8")
  .split("\n[[verb]]\n")
  .slice(1)
  .map((row) => ({ name: field(row, "name"), cluster: field(row, "cluster"), kind: field(row, "kind") }));
must("Verbs", verbs.length, 94);
must("What the effect cluster can do", verbs.filter((v) => v.cluster === "effect").map((v) => v.name), ["effect.prepare", "effect.status", "effect.list"]);

/* ---------- The recorded runs ---------- */
export const recordingBytes = readFileSync(new URL("../data/recorded/parity.json", import.meta.url));
export const comparisons: Recording = JSON.parse(recordingBytes.toString("utf8"));
export const documented = comparisons.runs;
export const coverage = totals(comparisons);
export const digestOf = (command: string) => documented.find((r) => r.args.join(" ") === command)!.sha256;
