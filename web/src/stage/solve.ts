/**
 * Runs the simulator for the 3D stage. Everything physical here is the simulator's own code from
 * tools/public_rail, unchanged: this file only passes the inputs and packs the answers into arrays.
 */
import axles from "../../../tools/public_rail/axles.js";
import motion from "../../../tools/public_rail/motion.js";
import physics from "../../../tools/public_rail/pass_run.js";
import type { Line } from "./line";
import type { Fine, Request, Trial, Trip } from "./types";

let route: any;
const routed = (l: Line) => (route ??= physics.orient(l.source, false));

/** Where the trials start: the head of the train just past Tehachapi Loop, as in the simulator. */
const ORIGIN = 60_889;

/** What each kind of close-up needs at every step of the solver, for one axle or one locomotive. */
const FINE: Record<string, { names: string[]; read: (a: any) => number[] }> = {
  drive: {
    names: ["angle", "omega", "torque", "rotor", "pinion", "twist"],
    read: ({ wheels: [w] }) => {
      const d = w.drive;
      return [w.angle, w.omega, w.torque, d.phi * RATIO, (d.phi - d.out.stroke) * RATIO, d.out.stroke];
    },
  },
  ride: {
    names: ["angle", "omega", "deck", "pitch", "truck0", "truck1", "tip0", "tip1", "wheel0", "wheel1", "wheel2", "wheel3", "wheel4", "wheel5",
      "deckRoll", "truckRoll0", "truckRoll1", "roll0", "roll1", "roll2", "roll3", "roll4", "roll5", "left", "right", "leftGap", "rightGap", "rotor", "pinion", "torque"],
    read: ({ wheels: [w], ride }) => {
      const { q, roll } = ride.units[0];
      const [l, r] = w.pair, d = w.drive;
      return [w.angle, w.omega, q[0], q[1], q[2], q[4], q[3], q[5], ...q.subarray(6, 12), roll.q[0], roll.q[1], roll.q[2], ...roll.q.subarray(3, 9),
        l.normal, r.normal, l.gap ?? 0, r.gap ?? 0, d ? d.phi * RATIO : 0, d ? (d.phi - d.out.stroke) * RATIO : 0, w.torque];
    },
  },
  slide: {
    names: ["angle", "omega", "speed", "rail"],
    read: ({ freight: { wheels: [w] } }) => [w.angle, w.omega, w.body.v, w.f],
  },
};
const RATIO = 83 / 20;

export function trial(l: Line, r: Extract<Request, { kind: "trial" }>): Trial {
  const model = l.cars.find((c) => c.id === r.car)!;
  const began = performance.now();
  const base = physics.evaluate(routed(l), l.engine, model, r.train);
  let fine: Fine | undefined;
  let audit: ((a: any) => void) | undefined;
  if (r.fine) {
    const { names, read } = FINE[r.fine]!;
    const dt = r.input.dt_s ?? axles.defaults.dt_s;
    const rows = Math.round((r.input.duration_s ?? axles.defaults.duration_s) / dt);
    const data = new Float32Array(rows * names.length);
    fine = { names, dt, rows: 0, data };
    audit = (a) => {
      data.set(read(a), fine!.rows * names.length);
      fine!.rows++;
    };
  }
  const run = axles.simulate(route, base, l.engine, model, r.train, ORIGIN, r.input, audit);
  const ms = performance.now() - began;
  const { frames, order } = run;
  const n = frames.length;
  const table = (width: number, of: (f: any) => ArrayLike<number>) => {
    const out = new Float32Array(n * width);
    frames.forEach((f: any, k: number) => out.set(of(f), k * width));
    return out;
  };
  const vehicles = order.length, couplers = vehicles - 1, powered = frames[0].axles.length, cars = r.train.cars;
  const out: Trial = {
    kind: "trial",
    id: r.id,
    ms,
    steps: run.steps,
    reason: run.reason,
    origin: ORIGIN,
    frames: n,
    period: run.frame_period_s,
    seconds: frames[n - 1].seconds,
    vehicles,
    couplers,
    powered,
    cars,
    order: order.map((b: any) => ({ unit: b.unit, car: b.car ?? null, offset: b.offset, length: b.length })),
    car: r.car,
    geometry: { truck_centers_m: run.geometry.truck_centers_m, pitch_m: run.geometry.pitch_m },
    speed: table(1, (f) => [f.speed_mps]),
    distance: table(vehicles, (f) => f.vehicles.distance_m),
    force: table(couplers, (f) => f.vehicles.force_N),
    stroke: table(couplers, (f) => f.vehicles.stroke_m),
    angle: table(powered, (f) => f.axles.map((a: any) => a.angle_rad)),
    slip: table(powered, (f) => f.axles.map((a: any) => a.slip_mps)),
    peak: run.coupling.peak,
    slack: run.coupling.slack_m,
    peakSlip: run.peak_slip_mps,
    fine,
  };
  if (run.air)
    out.air = {
      cylinder: table(cars, (f) => f.air.cylinder_Pa),
      pipe: table(cars, (f) => f.air.pipe_Pa),
      stroke: table(cars, (f) => f.air.stroke_m),
      contact: run.air.taps.map((t: any) => t.contact_s),
      drop: run.air.taps.map((t: any) => t.drop_s),
    };
  if (run.freight)
    out.wheels = {
      angle: table(4 * cars, (f) => f.freight.angle_rad),
      omega: table(4 * cars, (f) => f.freight.omega_rad_s),
      radius: run.freight.radius_m,
      axles: run.freight.axles.map((a: any) => ({ lock: a.lock_s, restart: a.restart_s, slid: a.locked_m, entry: a.entry_s, exit: a.exit_s })),
    };
  if (run.drive) out.drive = { change: run.drive.axles[0].first_change_s, peak: run.drive.axles[0].peak_abs_Nm, min: run.drive.axles[0].min_Nm, max: run.drive.axles[0].max_Nm };
  if (run.ride) {
    const a = run.ride.units[0].axles[0];
    out.ride = {
      events: (run.ride.unilateral?.events ?? []).filter((e: any) => e.unit === 1 && e.axle === 1)
        .map((e: any) => ({ side: e.side, open: e.open_s, back: e.return_s, gap: e.peak_gap_m, at: e.peak_s })),
      entry: a.entry_s,
      exit: a.exit_s,
      preload: frames[0].axles[0].pair?.left.normal_N ?? frames[0].axles[0].normal_N / 2,
      input: r.input.ride,
    };
  }
  return out;
}

/** A run over the whole line under a speed cap. The rows are the planner's own; time and force between them follow its rule. */
export function trip(l: Line, r: Extract<Request, { kind: "trip" }>): Trip {
  const model = l.cars.find((c) => c.id === r.car)!;
  const began = performance.now();
  const steady = physics.evaluate(routed(l), l.engine, model, r.train);
  const stop = r.stop ? { station_m: route.cross[1], dwell_s: 120 } : null;
  const run = motion.plan(steady, l.engine, r.train, stop);
  const ms = performance.now() - began;
  if (!run.trace) return { kind: "trip", id: r.id, ms, failure: run.failure, start: run.start, end: run.end };
  const { rows } = run.trace;
  const column = (k: number) => Float64Array.from(rows, (row: number[]) => row[k]!);
  const at = column(0), force = column(4);
  const work = new Float64Array(rows.length);
  for (let i = 1; i < rows.length; i++) work[i] = work[i - 1]! + Math.max(0, force[i - 1]!) * (at[i]! - at[i - 1]!);
  return {
    kind: "trip", id: r.id, ms, failure: null, start: run.start, end: run.end, stop: stop?.station_m ?? null,
    at, time: column(1), speed: column(2), dwell: column(3), force, work,
    seconds: run.total.seconds, gallons: run.total.traction_diesel_US_gal, joules: run.total.traction_kWh * 3.6e6 / run.total.traction_diesel_US_gal,
    peak: run.peak, peakBrake: run.peakBrake,
  };
}
