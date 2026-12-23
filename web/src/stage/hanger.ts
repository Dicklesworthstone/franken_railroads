/**
 * What holds a traction motor up. It hangs on the axle by two tapered roller bearings and rests its nose on
 * the truck, so its weight, its gears' push and the axle's jolts settle the force at all three. FrankenSim
 * (web/machines) then shares each bearing's force among its rollers. No drawing in here.
 *
 * Metres, newtons and radians: x forwards and y up from the axle's centre, z along it to the right.
 */
import { FINAL, HANGER, MOTOR } from "../../../tools/public_rail/final_drive.js";

const G = 9.80665;
/** Where the gears push on each other. */
const MESH = (-FINAL.centers_m * FINAL.teeth.bull) / (FINAL.teeth.bull + FINAL.teeth.pinion);
const LEAN = Math.tan((FINAL.pressure_deg * Math.PI) / 180);
/** The motor's resistance to pitching and to rolling, as a solid cylinder. */
const PITCH = (MOTOR.kg * MOTOR.radius_m ** 2) / 2, ROLL = MOTOR.kg * (MOTOR.radius_m ** 2 / 4 + MOTOR.long_m ** 2 / 12);

export interface Motion {
  /** Torque on the axle from its gear, positive forwards. */
  torque: number;
  /** Upward acceleration of the axle's centre and of the truck above the motor's nose. */
  axle: number;
  nose: number;
  /** The axle's angular acceleration, positive when its right end is thrown up. */
  roll: number;
}
export interface Push {
  x: number;
  y: number;
}
/** The force on the motor at each bearing, left then right, and up at its nose. */
export function hang({ torque, axle, nose, roll }: Motion): { bearings: [Push, Push]; nose: number } {
  // Pulling forwards, the pinion lifts the back of the axle's gear, and the gear pushes the pinion down and away.
  const down = torque / -MESH, away = Math.abs(down) * LEAN;
  const pitch = (nose - axle - roll * MOTOR.z) / MOTOR.nose_x;
  const heavy = MOTOR.kg * (G + axle + pitch * MOTOR.x + roll * MOTOR.z);
  // Moments about the axle give the nose, then the rest is shared by how far each bearing is from it.
  const held = (MOTOR.x * heavy + MESH * down + PITCH * pitch) / MOTOR.nose_x;
  const up = heavy + down - held, turn = ROLL * roll + MOTOR.z * heavy + FINAL.z * down - MOTOR.z * held;
  const [left, right] = HANGER.at as [number, number], apart = right - left;
  const share = (total: number, moment: number): [number, number] => [(right * total - moment) / apart, (moment - left * total) / apart];
  const [lx, rx] = share(away, FINAL.z * away), [ly, ry] = share(up, turn);
  return { bearings: [{ x: lx, y: ly }, { x: rx, y: ry }], nose: held };
}

/** FrankenSim's `roller_loads`: newtons on each roller, when one of them is straight in line with the load. */
export type Solver = (rollers: number, row: Float64Array, newtons: number) => Float64Array;
export const ROW = new Float64Array([2 * HANGER.pitch, 2 * HANGER.roller, HANGER.long - 0.002, (HANGER.tilt * 180) / Math.PI, HANGER.clearance_m, 6e5]);
/** Load grows as this power of how far a roller is squeezed. */
const POWER = 10 / 9;

/**
 * Newtons on a roller `off` radians round from the line of the load. The solver has its rollers standing still,
 * and here they go round. A roller's squeeze falls with the cosine of its angle, less the clearance, so the
 * solver's busiest roller gives the squeeze at every angle.
 */
export class Sharing {
  private slack: number;
  constructor(private solve: Solver) {
    const q = solve(HANGER.count, ROW, 1e5), [a, b] = [q[0]! ** (1 / POWER), q[1]! ** (1 / POWER)];
    this.slack = (a - b) / (1 - Math.cos((2 * Math.PI) / HANGER.count)) - a;
  }
  under(newtons: number): (off: number) => number {
    if (!(newtons > 1)) return () => 0;
    const most = this.solve(HANGER.count, ROW, newtons)[0]! ** (1 / POWER) + this.slack;
    return (off) => Math.max(0, most * Math.cos(off) - this.slack) ** POWER;
  }
}
