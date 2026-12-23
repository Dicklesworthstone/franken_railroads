/**
 * The six scenes of the 3D stage: what a visitor can change, what that asks the solver, and the
 * sentence the answer becomes. No drawing happens here, so the build can print the same words.
 */
import type { Request, Trial, Trip } from "./types";

export type Journey = Extract<Trip, { failure: null }>;
export type SceneId = "ride" | "power" | "brakes" | "slide" | "gears" | "lift";
export type ShotName = "loop" | "train" | "chase" | "lead" | "rail" | "air" | "truck" | "coupler" | "rigging" | "gears" | "teeth" | "wheel" | "pair" | "side";
export type Picks = Record<string, string>;
export type Ask = Omit<Extract<Request, { kind: "trial" }>, "id" | "car"> | Omit<Extract<Request, { kind: "trip" }>, "id" | "car">;
export interface Knob {
  id: string;
  label: string;
  options: [value: string, text: string][];
  on: string;
  /** Whether this choice does anything, given the others. */
  when?: (p: Picks) => boolean;
}
export interface Scene {
  id: SceneId;
  name: string;
  /** How big the thing in the picture is, for the scale under the tabs. */
  scale: string;
  say: string;
  knobs: Knob[];
  shots: [ShotName, string][];
  reads: [id: string, label: string, unit: string][];
  /** The finding for the choices the page opens with. The client's first run has to agree with it. */
  first: string;
}

const n0 = (n: number) => Math.round(n).toLocaleString("en-US");
const n1 = (n: number, places = 1) => n.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places });
const kN = (n: number) => n0(n / 1000);

export const CARS: Record<string, [id: string, name: string]> = {
  tank: ["28600-gallon-crude-oil-tank-car", "tank cars"],
  grain: ["5400-grain-covered-hopper", "grain hoppers"],
  coal: ["2900-open-top-hopper", "open hoppers"],
  box: ["60-plate-f-boxcar", "boxcars"],
  gondola: ["52-mill-gondola", "gondolas"],
};
/** Locomotives that suit a train of this many cars. Six and sixty reach all the way around the Loop. */
export const enginesFor = (cars: number) => (cars >= 60 ? 6 : cars >= 36 ? 4 : 3);

export const SCENES: Scene[] = [
  {
    id: "ride",
    name: "Cross the pass",
    scale: "112 km",
    say: "The line from Bakersfield’s edge to Mojave, on federal track geometry and USGS elevation. Drag the mountain to move the train.",
    knobs: [
      { id: "car", label: "Freight", options: [["tank", "Tank"], ["grain", "Grain"], ["coal", "Hopper"], ["box", "Box"], ["gondola", "Gondola"]], on: "tank" },
      { id: "cars", label: "Cars", options: [["18", "18"], ["36", "36"], ["60", "60"]], on: "60" },
      { id: "cap", label: "Speed cap", options: [["25", "25 mph"], ["35", "35 mph"], ["45", "45 mph"]], on: "45" },
      { id: "stop", label: "At the Loop", options: [["no", "Roll through"], ["yes", "Stop 2 min"]], on: "no" },
    ],
    shots: [["loop", "The Loop"], ["chase", "Chase"], ["rail", "Trackside"], ["air", "Drone"]],
    reads: [["speed", "Speed", "mph"], ["grade", "Grade", "%"], ["fuel", "Diesel so far", "gal"]],
    first: "6 locomotives and 60 tank cars cross in *2 h* on *2,232 gallons*",
  },
  {
    id: "power",
    name: "Spread the power",
    scale: "388 m",
    say: "Full pull, then coasting at 4 s, then half braking at 6 s. The columns are the force in each coupler.",
    knobs: [
      { id: "place", label: "Locomotives", options: [["front", "All in front"], ["spread", "Front, middle, rear"]], on: "spread" },
      { id: "delay", label: "Radio delay", options: [["0", "None"], ["1", "1 s"], ["2", "2 s"], ["4", "4 s"]], on: "4", when: (p) => p.place === "spread" },
      { id: "slack", label: "Coupler slack", options: [["0", "0 mm"], ["12", "12 mm"], ["25", "25 mm"]], on: "12" },
      { id: "load", label: "Cars loaded to", options: [["0", "Empty"], ["0.35", "35%"], ["0.8", "80%"]], on: "0.8" },
    ],
    shots: [["train", "Whole train"], ["air", "Drone"], ["coupler", "Coupler"], ["lead", "Trackside"]],
    reads: [["pull", "Hardest pull", "kN"], ["push", "Hardest squeeze", "kN"], ["speed", "Speed", "mph"]],
    first: "With commands 4 s late, the squeeze reaches *929 kN*. All in front, it peaks at 770",
  },
  {
    id: "brakes",
    name: "Set the air brakes",
    scale: "1.1 km",
    say: "The signal is a pressure drop that travels back through the brake pipe. Each car lights up as its cylinder fills.",
    knobs: [
      { id: "cars", label: "Cars", options: [["6", "6"], ["18", "18"], ["36", "36"], ["60", "60"]], on: "60" },
      { id: "drop", label: "Pressure drop", options: [["6", "6 psi"], ["10", "10 psi"], ["15", "15 psi"]], on: "15" },
      { id: "then", label: "Then", options: [["hold", "Hold"], ["release", "Release at 7 s"], ["isolate", "Cut out a car"]], on: "hold" },
    ],
    shots: [["train", "Whole train"], ["rigging", "Brake cylinder"], ["air", "Drone"], ["lead", "Trackside"]],
    reads: [["braking", "Cars braking", ""], ["head", "First cylinder", "psi"], ["tail", "Last cylinder", "psi"]],
    first: "The last of 60 cars starts braking *7.0 s* after the first",
  },
  {
    id: "slide",
    name: "Lock a wheel",
    scale: "92 cm",
    say: "A braking car runs onto 26 m of slick rail. The gold stripe on the wheel shows whether it’s still turning.",
    knobs: [
      { id: "rail", label: "Rail friction", options: [["0.004", "0.004"], ["0.02", "0.02"], ["0.34", "0.34, dry"]], on: "0.004" },
      { id: "drop", label: "Pressure drop", options: [["6", "6 psi"], ["10", "10 psi"], ["15", "15 psi"]], on: "15" },
      { id: "load", label: "Cars loaded to", options: [["0", "Empty"], ["0.35", "35%"], ["1", "Full"]], on: "0.35" },
    ],
    shots: [["wheel", "Wheel"], ["lead", "Trackside"], ["train", "Whole train"]],
    reads: [["car", "Car speed", "mph"], ["rim", "Wheel rim speed", "mph"], ["slid", "Slid so far", "m"]],
    first: "The wheel stops dead and slides *16.7 m* while the car keeps going",
  },
  {
    id: "gears",
    name: "Reverse the motors",
    scale: "0.6 mm",
    say: "At 4 s the command flips from full pull to full braking. The teeth let go, cross the free play and catch on their other faces. In the x-ray they glow with the stress FrankenSim finds in them.",
    knobs: [
      { id: "gap", label: "Free play between teeth", options: [["0", "None"], ["0.6", "0.6 mm"], ["1.2", "1.2 mm"]], on: "0.6" },
      { id: "shaft", label: "Shaft", options: [["4", "Soft"], ["12", "Standard"], ["24", "Stiff"]], on: "12" },
      { id: "load", label: "Cars loaded to", options: [["0", "Empty"], ["0.35", "35%"], ["1", "Full"]], on: "0.35" },
    ],
    shots: [["gears", "Gears"], ["teeth", "Teeth"], ["truck", "Truck"], ["lead", "Trackside"]],
    reads: [["torque", "Shaft torque", "kN·m"], ["face", "Teeth", ""], ["root", "Root stress", "MPa"]],
    first: "The teeth change sides *145 ms* after the motors reverse",
  },
  {
    id: "lift",
    name: "Lift a wheel",
    scale: "6.5 mm",
    say: "One rail dips and the other stays level. Watch the right wheel, the load on each rail and, in the x-ray, the rollers that carry the motor.",
    knobs: [
      { id: "depth", label: "Dip in the right rail", options: [["2", "2 mm"], ["5", "5 mm"], ["8", "8 mm"], ["10", "10 mm"]], on: "10" },
      { id: "mph", label: "Speed", options: [["18", "18 mph"], ["30", "30 mph"], ["45", "45 mph"], ["60", "60 mph"]], on: "45" },
      { id: "long", label: "Length of the dip", options: [["0.6", "0.6 m"], ["1.2", "1.2 m"], ["2.4", "2.4 m"]], on: "0.6" },
    ],
    shots: [["pair", "Both rails"], ["side", "Right wheel"], ["lead", "Trackside"]],
    reads: [["left", "Left wheel", "kN"], ["right", "Right wheel", "kN"], ["gap", "Under the right wheel", "mm"]],
    first: "The right wheel leaves the rail by *6.5 mm* and lands with *572 kN*",
  },
];
export const scene = (id: SceneId) => SCENES.find((s) => s.id === id)!;
export const opening = (s: Scene): Picks => Object.fromEntries(s.knobs.map((k) => [k.id, k.on]));

/* ---------- Asking the solver ---------- */
const train = { load: 0.8, mph: 18, rolling: 0.002, efficiency: 0.33 };
const alone = { mid: 0, rear: 0, after: 0, loading: 0, delay_s: 0, changes: [] as [number, number][] };
const drive = { clearance_mm: 0.6, stiffness_Nm_rad: 12e6, damping_Nms_rad: 24_000 };
const single = { ...train, engines: 1, cars: 6 };

export function ask(id: SceneId, p: Picks): Ask {
  switch (id) {
    case "ride": {
      const cars = +p.cars!;
      return { kind: "trip", train: { ...train, engines: enginesFor(cars), cars, mph: +p.cap! }, stop: p.stop === "yes" };
    }
    case "power": {
      // With 36 or more cars behind one group of locomotives the model's draft gears run out of travel, so this train has 18.
      const spread = p.place === "spread";
      return {
        kind: "trial",
        train: { ...train, engines: 3, cars: 18, load: +p.load! },
        input: {
          coupling: { slack_m: +p.slack! / 1000, stiffness_factor: 1 },
          power: { ...alone, ...(spread ? { mid: 1, rear: 1, after: 9, delay_s: +p.delay! } : {}), changes: [[4, 0], [6, -0.5]] },
        },
      };
    }
    case "brakes": {
      const cars = +p.cars!;
      return {
        kind: "trial",
        train: { ...train, engines: 3, cars },
        input: { command: 0, coupling: { slack_m: 0.012, stiffness_factor: 1 }, power: alone, air: { drop_psi: +p.drop!, cutout: p.then === "isolate" ? cutout(cars) : 0, release: p.then === "release" } },
      };
    }
    case "slide":
      return {
        kind: "trial",
        train: { ...single, load: +p.load! },
        fine: "slide",
        input: { command: 0, patch_mu: +p.rail!, coupling: { slack_m: 0.012, stiffness_factor: 1 }, power: alone, air: { drop_psi: +p.drop!, cutout: 0, release: false }, freight: { inertia_kg_m2: 220 } },
      };
    case "gears":
      return {
        kind: "trial",
        train: { ...single, load: +p.load! },
        fine: "drive",
        input: { duration_s: 6, coupling: { slack_m: 0.012, stiffness_factor: 1 }, power: { ...alone, changes: [[4, -1]] }, drive: { ...drive, clearance_mm: +p.gap!, stiffness_Nm_rad: +p.shaft! * 1e6 } },
      };
    case "lift": {
      const mph = +p.mph!, long = +p.long!;
      return {
        kind: "trial",
        train: { ...single, load: 0.35, mph },
        fine: "ride",
        // Long enough for the leading axle to reach the dip 18 m ahead, cross it and settle.
        input: {
          command: 0,
          duration_s: Math.ceil((22 + long) / (mph * 0.44704) + 0.6),
          coupling: { slack_m: 0.012, stiffness_factor: 1 },
          power: alone,
          patch_side: "left",
          drive,
          ride: { damping: 1, length_m: long, depth_mm: +p.depth!, side: "right", rail_k_factor: 1, rail_c_factor: 1, unilateral: true },
        },
      };
    }
  }
}
/** The car whose brakes are cut out: one third of the way back. */
export const cutout = (cars: number) => Math.max(2, Math.round(cars / 3));
/** A second run that gives the finding something to be measured against, or null when the run is its own yardstick. */
export function against(id: SceneId, p: Picks): Picks | null {
  if (id === "power" && p.place === "spread") return { ...p, place: "front" };
  if (id === "ride" && p.stop === "yes") return { ...p, stop: "no" };
  return null;
}

/* ---------- What happened ---------- */
const PSI = 6894.757;
/** Minutes, or hours and minutes. */
export const spanOf = (s: number) => {
  const m = Math.round(s / 60);
  return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`;
};
/** The lightest and heaviest the right front wheel gets after a moment, from every step of the solver. */
function load(run: Trial, after = 0): { least: number; most: number } {
  const { names, rows, data, dt } = run.fine!, w = names.length, c = names.indexOf("right");
  let least = Infinity, most = 0;
  for (let k = Math.max(0, Math.floor(after / dt) - 1); k < rows; k++) {
    const v = data[k * w + c]!;
    least = Math.min(least, v);
    most = Math.max(most, v);
  }
  return { least, most };
}

/** The one-line result, with the part that answers the question between asterisks. */
export function finding(id: SceneId, p: Picks, run: Trial | Trip, other: Trial | Trip | null): string {
  if (run.kind === "trip") {
    const what = `${enginesFor(+p.cars!)} locomotives and ${p.cars} ${CARS[p.car!]![1]}`;
    if (run.failure) return `At ${p.cap} mph ${what} can’t hold the pass. They stall at *km ${n1(run.failure.station_m / 1000)}*`;
    if (other?.kind === "trip" && !other.failure) return `Stopping for two minutes costs *${n1((run.seconds - other.seconds) / 60)} minutes* and *${n1(run.gallons - other.gallons)} gallons* to get going again`;
    return `${what[0]!.toUpperCase()}${what.slice(1)} cross in *${spanOf(run.seconds)}* on *${n0(run.gallons)} gallons*`;
  }
  switch (id) {
    case "power": {
      const { draft_N: pull, buff_N: push } = run.peak;
      if (p.place === "front") return `With all the power in front, one coupler pulls *${kN(pull)} kN* and the train squeezes to *${kN(push)} kN*`;
      const base = (other as Trial).peak;
      if (push > base.buff_N) return `With commands ${p.delay} s late, the squeeze reaches *${kN(push)} kN*. All in front, it peaks at ${kN(base.buff_N)}`;
      return `Spreading the power cuts the hardest pull by *${n0(100 * (1 - pull / base.draft_N))}%*, from ${kN(base.draft_N)} to ${kN(pull)} kN`;
    }
    case "brakes": {
      const cars = +p.cars!, on = run.air!.contact.filter((t): t is number => t !== null);
      if (p.then === "isolate") {
        const cut = cutout(cars), rest = cars - cut, behind = run.air!.contact.slice(cut).filter((t) => t !== null).length;
        if (!behind) return `Car ${cut} is cut out, and after *12 seconds* a ${p.drop} psi drop hasn’t braked a car behind it`;
        return `Car ${cut} is cut out, and *${behind === rest ? `all ${rest}` : `${behind} of the ${rest}`}* cars behind it still brake`;
      }
      if (!on.length) return "The drop is too gentle to press a shoe within *12 seconds*";
      const first = Math.min(...on), last = Math.max(...on);
      if (on.length < cars) return `After 12 seconds, *${on.length} of ${cars}* cars have started braking`;
      const gap = last - first;
      return `The last of ${cars} cars starts braking *${gap < 1 ? `${n0(gap * 1000)} ms` : `${n1(gap)} s`}* after the first`;
    }
    case "slide": {
      const a = run.wheels!.axles[0]!;
      if (a.lock === null) return "The wheel *keeps turning* all the way across";
      return `The wheel stops dead and slides *${n1(a.slid)} m* while the car keeps going`;
    }
    case "gears": {
      const d = run.drive!;
      if (d.change === null) return "The teeth *never change sides* in this run";
      return `The teeth change sides *${n0((d.change - 4) * 1000)} ms* after the motors reverse`;
    }
    default: {
      const events = run.ride!.events.filter((e) => e.side === "right");
      if (!events.length) return `The wheel stays on the rail. Its load falls from ${kN(run.ride!.preload)} to *${kN(load(run).least)} kN*`;
      // The dip can press the wheel harder before it lifts than after, so only the time since it came back counts.
      const back = Math.min(...events.map((e) => e.back ?? Infinity)), lifts = `The right wheel leaves the rail by *${n1(Math.max(...events.map((e) => e.gap)) * 1000)} mm*`;
      return back === Infinity ? lifts : `${lifts} and lands with *${kN(load(run, back).most)} kN*`;
    }
  }
}

/** Which part of the run plays, and how fast. Fast events are slowed until they can be followed. */
export function clock(id: SceneId, run: Trial): { from: number; to: number; rate: (t: number) => number } {
  if (id === "gears") {
    const end = (run.drive!.change ?? 4.3) + 0.08;
    return { from: 3.3, to: 5.6, rate: (t) => (t > 3.96 && t < end ? 0.03 : 0.6) };
  }
  if (id === "lift") {
    const { entry, exit } = run.ride!;
    const a = entry ?? run.seconds / 2, b = exit ?? a + 0.1;
    return { from: Math.max(0, a - 0.12), to: Math.min(run.seconds, b + 0.34), rate: (t) => (t > a - 0.02 && t < b + 0.12 ? 0.025 : 0.08) };
  }
  if (id === "slide") return { from: 1, to: run.seconds, rate: () => 1 };
  return { from: 0, to: run.seconds, rate: () => 1 };
}
/** What the crew is doing, in the runs that follow a script. */
export function doing(id: SceneId, p: Picks, t: number): string {
  if (id === "power") return t < 4 ? "Full pull" : t < 6 ? "Coasting" : "Half braking";
  if (id === "brakes") return t < 1 ? "Rolling" : p.then === "release" && t >= 7 ? "Brakes released" : `Pipe down ${p.drop} psi`;
  if (id === "slide") return t < 1 ? "Rolling" : `Pipe down ${p.drop} psi`;
  if (id === "gears") return t < 4 ? "Full pull" : "Full braking";
  return "";
}
export { PSI };
