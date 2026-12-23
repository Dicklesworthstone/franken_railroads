// Writes tools/public_rail/gear_teeth.json, the outline of the final drive's teeth as FrankenSim cuts them.
// The 3D models need it before any WebAssembly has loaded.   node web/machines/bake.mjs
import { readFileSync, writeFileSync } from "node:fs";
const here = new URL("./dist/", import.meta.url), out = new URL("../../tools/public_rail/gear_teeth.json", import.meta.url);
const { initSync, GearPair } = await import(new URL("machines.js", here));
initSync({ module: readFileSync(new URL("machines_bg.wasm", here)) });
// As in tools/public_rail/drivetrain.js. Free play is taken off later, a quarter from each flank.
const teeth = { pinion: 20, bull: 83 }, module_m = 0.008, pressure_deg = 20, face_m = 0.14, flank = 12;
// Straight edges across the hollow fillet add metal. With 6 the wheel's tips cut 45 micrometres into it; with 24 they clear.
const fillet = 24;
const pair = new GearPair(teeth.pinion, teeth.bull, new Float64Array([module_m, pressure_deg, 0, 0, face_m, 0]));
/** One side of a tooth from the middle of the gap to the tip: [radius in metres, angle from the tooth's middle]. */
const side = (wheel) => {
  const xy = pair.outline(wheel, flank, fillet), points = fillet + 1 + flank + 1;
  return Array.from({ length: points }, (_, i) => [+Math.hypot(xy[2 * i], xy[2 * i + 1]).toFixed(8), +(-Math.atan2(xy[2 * i + 1], xy[2 * i])).toFixed(9)]);
};
const data = { made_by: "web/machines/bake.mjs with FrankenSim fs_machine::gears", teeth, module_m, pressure_deg, face_m, centers_m: pair.centers_m, contact_ratio: +pair.contact_ratio.toFixed(6), pinion: side(false), bull: side(true) };
writeFileSync(out, JSON.stringify(data).replace(/("(?:pinion|bull)":\[)\[/g, "\n$1[") + "\n");
console.log(`pinion ${data.pinion.length} points a side, bull ${data.bull.length}, centres ${data.centers_m} m`);
