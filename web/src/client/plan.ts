/**
 * The two-train meet as a plan with levers. The scenario files are the repository's own; a lever edits one
 * value in one of them, and `cargo xtask run-physical` does the rest.
 */
import equipment from "../../../fixtures/shortline/replay-equipment.json";
import freight from "../../../fixtures/shortline/retimed-freight.json";
import fuel from "../../../fixtures/shortline/replay-fuel.json";
import pay from "../../../fixtures/shortline/replay-crew-pay.json";
import power from "../../../fixtures/shortline/power-pool.json";
import duties from "../../data/meet-duties.json";
import { command, type Answer, type Files } from "./engine";
import { crewAt, load, ms, viewOf, type Run } from "./run";

export interface Levers {
  seed: number;
  /** Minutes that track work keeps the whole line, from the planned departure. */
  work: number;
  /** Minutes the westbound leaves after the eastbound. */
  leave: number;
  /** Speed limit for both trains, mph. */
  limit: number;
  /** Ruling grade against the eastbound, tenths of a percent. */
  grade: number;
  /** Throttle notch, 1 to 8. */
  notch: number;
}
export const PLAN: Levers = { seed: 42, work: 0, leave: 0, limit: 36, grade: 12, notch: 8 };
/** The scenario file says 16 m/s, which is 35.8 mph. */
const speed = (mph: number) => (mph === 36 ? 16_000 : Math.round(mph * 447.04));

type Card = Record<string, any>;
export interface Cards {
  freight: Card;
  equipment: Card;
  crew: Card;
  power: Card;
  fuel: Card;
  pay: Card;
  work: Card | null;
}
export function cards(l: Levers): Cards {
  const c = structuredClone({ freight, equipment, crew: duties, power, fuel, pay, work: null }) as unknown as Cards;
  for (const train of [c.freight.east, c.freight.west]) Object.assign(train, { speed_limit_mm_s: speed(l.limit), notch: l.notch });
  c.freight.east.ruling_grade_ppm = l.grade * 1000;
  c.freight.west.ready_ms = l.leave * 60_000;
  if (l.work) c.work = { possessions: [job(17, l.work * 60_000)] };
  return c;
}
export const job = (id: number, length: number) => {
  const setup = Math.min(60_000, length / 5);
  return { id, tracks: "all", window: { start: 0, end: Math.min(225_000, length * 0.75) }, setup_ms: setup, work_ms: length - 2 * setup, clearance_ms: setup };
};
const NAMES: [card: keyof Cards, flag: string, file: string][] = [
  ["freight", "--freight", "freight.json"],
  ["equipment", "--equipment", "equipment.json"],
  ["crew", "--crew", "crew.json"],
  ["power", "--power", "power.json"],
  ["fuel", "--fuel", "fuel.json"],
  ["pay", "--crew-pay", "pay.json"],
  ["work", "--possessions", "work.json"],
];
export function line(c: Cards, seed: number, extra: string[] = []) {
  const files: Files = {};
  const args = ["run-physical", "--card", "shortline-mini/v1", "--seed", String(seed), "--operation", "haulage"];
  for (const [card, flag, file] of NAMES)
    if (c[card]) {
      files[file] = JSON.stringify(c[card]);
      args.push(flag, file);
    }
  return { args: [...args, ...extra], files };
}

export interface Outcome {
  run: Run;
  clear: number;
  waits: [east: number, west: number];
  pay: number;
  fuel: number;
}
export function outcome(sheet: string): Outcome {
  const run = load(JSON.parse(sheet));
  const n = run.events.length;
  const end = viewOf(run, n);
  return {
    run,
    clear: ms(run.events.findLast((e) => e.action.kind === "rear_clear")!.t),
    waits: end.trains.map((t: any) => Number(t.waiting)) as [number, number],
    pay: Number(crewAt(run, n).total.cost),
    fuel: Number(end.trains.reduce((a: bigint, t: any) => a + t.fuel, 0n)),
  };
}
export interface Trial {
  answer: Answer;
  args: string[];
  outcome?: Outcome;
  refusal?: Refusal;
}
export async function trial(l: Levers, first = true): Promise<Trial> {
  return attempt(cards(l), l.seed, first);
}
export async function attempt(c: Cards, seed: number, first = true): Promise<Trial> {
  const { args, files } = line(c, seed, ["--train-sheet", "sheet.json"]);
  const answer = await command(args, files, first);
  return answer.code ? { answer, args, refusal: why(answer.err) } : { answer, args, outcome: outcome(answer.text("sheet.json")) };
}

/* ---------- Refusals ---------- */
export interface Refusal {
  /** What went wrong, in a sentence. */
  say: string;
  /** Two or three words for a small label. */
  short: string;
  /** The part of the message that says so. */
  key: string;
  /** Which check stopped it. */
  gate: "track" | "crew" | "power" | "fuel" | "fit" | "roster";
}
const liters = (ml: string) => `${(+ml / 1000).toLocaleString("en-US", { minimumFractionDigits: 3 })} L`;
const RULES: [RegExp, Refusal["gate"], string, (m: RegExpExecArray) => string][] = [
  [/clause: TourDuty, at: Tick\(-?\d+\), used_ms: (\d+), limit_ms: (\d+)/, "crew", "Out of hours", (m) => `The crew would still be driving at its ${+m[2]! / 3_600_000}-hour limit. The check catches it at the first millisecond over.`],
  [/ExpiredCertificate/, "crew", "Lapsed certificate", () => "A conductor’s certificate runs out before departure, so the train is held."],
  [/HistoryMissing \{ clause: MinimumRest \}/, "crew", "No rest on record", () => "Nobody can show that this engineer has rested, so the train is held."],
  [/reason: Territory/, "crew", "Doesn’t know the line", () => "The conductor isn’t qualified on this territory, so the train is held."],
  [/available_ml=(\d+) required_ml=(\d+)/, "fuel", "Tank too low", (m) => `The locomotive has ${liters(m[1]!)} left and the next section needs ${liters(m[2]!)}. It stops before it enters.`],
  [/PowerShortfall \{[^}]*required: (\d+), eligible: (\d+)/, "power", "No locomotive", () => "The westbound needs one locomotive and none is fit for service."],
  [/CannotSustainMovement\((\w+)\)/, "power", "Can’t climb the grade", (m) => `The ${m[1]!.toLowerCase()}bound can’t pull its loads up this grade, so it never leaves the yard.`],
  [/AxleLoad \{ axle: \d+, actual_kg: (\d+), maximum_kg: (\d+) \}/, "fit", "Axle too heavy", (m) => `An axle carries ${+m[1]! / 1000} tonnes and the track is rated for ${+m[2]! / 1000}.`],
  [/ClearanceExceeded \{ edge: \d+ \}/, "fit", "Too tall", () => "A loaded car would strike the top of the clearance outline."],
  [/issue: RequestedSpeed \{[^}]*\}/, "fit", "Over the speed limit", () => "The track is rated for 44.7 mph, and the plan asks for more."],
  [/DuplicateLocation\(EntityKey\(\d+\)\)/, "roster", "Car in two places", () => "The same freight car is on both trains."],
  [/Conflict \{ resource: Track/, "track", "Track already taken", () => "Two jobs want the same track at the same time. The first one has it."],
];
export function why(message: string): Refusal {
  for (const [rule, gate, short, say] of RULES) {
    const m = rule.exec(message);
    if (m) return { say: say(m), short, gate, key: m[0] };
  }
  const code = /RC-\d+/.exec(message)?.[0];
  return { say: "The engine turned this plan down before it ran.", short: code ?? "Refused", gate: "roster", key: code ?? message.split(":")[0]! };
}
