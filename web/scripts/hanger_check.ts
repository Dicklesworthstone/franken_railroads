/**
 * Checks the forces that hold a traction motor up (src/stage/hanger.ts) and how its rollers share them.
 *   bun scripts/hanger_check.ts
 * The forces must balance about points picked at random, under pushes and jolts picked at random. The shares
 * must be FrankenSim's own wherever it gives one, and must add up to the load as the rollers go round.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { FINAL, HANGER, MOTOR } from "../../tools/public_rail/final_drive.js";
import { initSync, roller_loads } from "../machines/dist/machines.js";
import { ROW, Sharing, hang, type Motion } from "../src/stage/hanger";

initSync({ module: readFileSync(join(import.meta.dir, "../machines/dist/machines_bg.wasm")) });
let seed = 7;
const any = (size: number) => ((seed = (seed * 48271) % 2147483647) / 2147483647 - 0.5) * 2 * size;
type V3 = [number, number, number];

/** What's left over when every force and turning effect on the motor is added up about `p`, as a share of the largest. */
function left(m: Motion, p: V3, nose_x = MOTOR.nose_x) {
  const { bearings, nose } = hang(m), { kg, radius_m: r, long_m: l } = MOTOR;
  const [a, b] = bearings, tooth = (m.torque * (FINAL.teeth.bull + FINAL.teeth.pinion)) / (FINAL.centers_m * FINAL.teeth.bull);
  const tip = (m.nose - m.axle - m.roll * MOTOR.z) / MOTOR.nose_x;
  // The jolts count as forces on the motor's middle that push back.
  const forces: [V3, V3][] = [
    [[0, 0, HANGER.at[0]!], [a.x, a.y, 0]],
    [[0, 0, HANGER.at[1]!], [b.x, b.y, 0]],
    [[nose_x, 0, MOTOR.z], [0, nose, 0]],
    [[(-FINAL.centers_m * FINAL.teeth.bull) / (FINAL.teeth.bull + FINAL.teeth.pinion), 0, FINAL.z], [-Math.abs(tooth) * Math.tan((FINAL.pressure_deg * Math.PI) / 180), -tooth, 0]],
    [[MOTOR.x, 0, MOTOR.z], [0, -kg * (9.80665 + m.axle + tip * MOTOR.x + m.roll * MOTOR.z), 0]],
  ];
  const sum = [0, 0, kg * (r * r / 4 + (l * l) / 12) * m.roll, 0, -((kg * r * r) / 2) * tip];
  let size = 1;
  for (const [at, f] of forces) {
    const [x, y, z] = at.map((v, i) => v - p[i]!) as V3;
    sum[0]! += f[0];
    sum[1]! += f[1];
    sum[2]! += y * f[2] - z * f[1];
    sum[3]! += z * f[0] - x * f[2];
    sum[4]! += x * f[1] - y * f[0];
    size = Math.max(size, Math.hypot(...f));
  }
  return Math.max(...sum.map(Math.abs)) / size;
}
const cases = Array.from({ length: 2000 }, () => [{ torque: any(3e4), axle: any(300), nose: any(30), roll: any(400) }, [any(2), any(2), any(2)]] as [Motion, V3]);
const worst = Math.max(...cases.map(([m, p]) => left(m, p)));
if (worst > 1e-9) throw Error(`The forces on the motor don't balance: ${worst}`);
const planted = Math.max(...cases.map(([m, p]) => left(m, p, MOTOR.nose_x + 0.05)));
if (planted < 1e-3) throw Error("A nose drawn 5 cm out of place went unseen");
console.log(`ok   the motor: ${cases.length} cases balance to ${worst.toExponential(1)}; planted: a nose 5 cm out leaves ${planted.toFixed(2)}`);

const shares = new Sharing(roller_loads), n = HANGER.count, step = (2 * Math.PI) / n;
let off = 0, drift = 0;
for (const newtons of [1e4, 3e4, 1e5, 2e5]) {
  const own = roller_loads(n, ROW, newtons), on = shares.under(newtons);
  own.forEach((q, i) => (off = Math.max(off, Math.abs(q - on(i * step)) / own[0]!)));
  for (let phase = 0; phase < 1; phase += 0.05) {
    let carried = 0;
    for (let i = 0; i < n; i++) carried += on((i + phase) * step) * Math.cos((i + phase) * step) * Math.cos(HANGER.tilt);
    drift = Math.max(drift, Math.abs(carried / newtons - 1));
  }
}
if (off > 1e-9) throw Error(`The rollers' shares differ from FrankenSim's by ${off}`);
if (drift > 0.03) throw Error(`The rollers carry ${(100 * drift).toFixed(1)}% more or less than the load`);
console.log(`ok   the rollers: FrankenSim's shares to ${off.toExponential(1)}, and within ${(100 * drift).toFixed(1)}% of the load wherever they are`);
