/**
 * Stress in the final drive's teeth, by FrankenSim (web/machines) in the visitor's browser: three teeth of
 * each gear, for a unit push at places spread along the flank. The slow half of teeth.ts, for a thread of its own.
 */
import wasm from "../../machines/dist/machines_bg.wasm" with { type: "file" };
import init, { GearPair } from "../../machines/dist/machines.js";
import { FINAL, RIM } from "../../../tools/public_rail/final_drive.js";

/** One gear's mesh, a pitch of it, and its stress for each place it can be pushed. */
export interface Field {
  columns: number;
  rows: number;
  floor: number;
  nodes: Float64Array;
  stress: Float32Array;
}
export interface Fields {
  pinion: Field;
  bull: Field;
}
/** How many places along a flank are solved. */
export const PLACES = 8;
/** Cells across a tooth, up its fillet, up its flank and down through its rim. */
export const CELLS = [16, 8, 9, 4] as const;

let started: Promise<unknown> | null = null;
/** Loads FrankenSim's gear solver, once in each thread. */
export const ready = () => (started ??= init({ module_or_path: new URL(wasm, import.meta.url) }));
/** The pair of gears with `play` metres of free play between their teeth. */
export const pair = (play: number) =>
  new GearPair(FINAL.teeth.pinion, FINAL.teeth.bull, new Float64Array([FINAL.module_m, FINAL.pressure_deg, 0, 0, FINAL.face_m, play]));

/** One thread's share: the pushes on one gear from `from` up to `to`. */
export interface Share {
  play: number;
  wheel: boolean;
  from: number;
  to: number;
}
export async function solveTeeth({ play, wheel, from, to }: Share): Promise<Field> {
  await ready();
  const gears = pair(play);
  const f = gears.stress(wheel, new Uint32Array(CELLS), wheel ? RIM.bull : RIM.pinion, PLACES, from, to);
  const { columns, rows, floor, nodes, stress } = f;
  f.free();
  gears.free();
  return { columns, rows, floor, nodes, stress };
}
/** Has four threads solve both gears. `solve` runs one share on a thread. */
export async function shareTeeth(play: number, solve: (share: Share) => Promise<Field>): Promise<Fields> {
  const half = PLACES / 2;
  const gear = async (wheel: boolean): Promise<Field> => {
    const [low, high] = await Promise.all([solve({ play, wheel, from: 0, to: half }), solve({ play, wheel, from: half, to: PLACES })]);
    const stress = new Float32Array(low.stress.length + high.stress.length);
    stress.set(low.stress);
    stress.set(high.stress, low.stress.length);
    return { ...low, stress };
  };
  const [pinion, bull] = await Promise.all([gear(false), gear(true)]);
  return { pinion, bull };
}
