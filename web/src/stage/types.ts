/** What the page and the solver thread say to each other. */
import type { Share } from "./tooth_solver";

export interface TrainSpec {
  engines: number;
  cars: number;
  load: number;
  mph: number;
  rolling: number;
  efficiency: number;
}
export type Request =
  /** A square metre of crushed stone, `n` points to a side. */
  | { kind: "pile"; n: number }
  | { kind: "far"; url: string }
  /** The trees on a square kilometre of the mountains, clear of the track along `path`. Ask the thread that did "far". */
  | { kind: "grove"; i: number; j: number; path: number[][] }
  | { kind: "line"; url: string }
  /** Stress in the final drive's teeth. `play` is their free play in metres. */
  | ({ kind: "teeth" } & Share)
  | { kind: "trial"; id: number; car: string; train: TrainSpec; input: any; fine?: "drive" | "ride" | "slide" }
  | { kind: "trip"; id: number; car: string; train: TrainSpec; stop: boolean };

/** One row per solver step, for the axle in the close-up. */
export interface Fine {
  names: string[];
  dt: number;
  rows: number;
  data: Float32Array;
}
export interface Body {
  unit: number | null;
  car: number | null;
  offset: number;
  length: number;
  /** A car's own model, in a train of mixed cars, and the railroad an engine is painted for. */
  model?: any;
  road?: string;
}
/** Tables hold `frames` rows, 50 a second, each as wide as the thing it counts. */
export interface Trial {
  kind: "trial";
  id: number;
  ms: number;
  steps: number;
  reason: string | null;
  origin: number;
  frames: number;
  period: number;
  seconds: number;
  vehicles: number;
  couplers: number;
  powered: number;
  cars: number;
  order: Body[];
  car: string;
  geometry: { truck_centers_m: number; pitch_m: number };
  speed: Float32Array;
  distance: Float32Array;
  force: Float32Array;
  stroke: Float32Array;
  angle: Float32Array;
  slip: Float32Array;
  peak: { draft_N: number; buff_N: number; draft_link: number | null; buff_link: number | null; draft_s: number | null; buff_s: number | null };
  slack: number;
  peakSlip: number;
  fine?: Fine;
  air?: { cylinder: Float32Array; pipe: Float32Array; stroke: Float32Array; contact: (number | null)[]; drop: (number | null)[] };
  wheels?: { angle: Float32Array; omega: Float32Array; radius: number; axles: { lock: number | null; restart: number | null; slid: number; entry: number | null; exit: number | null }[] };
  drive?: { change: number | null; peak: number; min: number; max: number };
  ride?: { events: { side: "left" | "right"; open: number; back: number | null; gap: number; at: number }[]; entry: number | null; exit: number | null; preload: number; input: any };
}
export type Trip = { kind: "trip"; id: number; ms: number; start: number; end: number } & (
  | { failure: { station_m: number; limit: string } }
  | {
      failure: null;
      stop: number | null;
      at: Float64Array;
      time: Float64Array;
      speed: Float64Array;
      dwell: Float64Array;
      force: Float64Array;
      work: Float64Array;
      seconds: number;
      gallons: number;
      /** Joules at the wheel per gallon burned. */
      joules: number;
      peak: number;
      peakBrake: number;
    }
);
