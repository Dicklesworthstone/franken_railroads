/** Luminous lenses and the small halo immediately outside them. The
 * spotlight that illuminates the line is independent, in ride.ts. */
import * as T from "three/webgpu";
import { glow } from "../../../tools/public_rail/forge.js";
import { REAL } from "../stage/look";

export function headlamps(length: number) {
  const lamps: T.Mesh[] = [];
  const bulb = new T.MeshBasicNodeMaterial({ color: new T.Color(5.2, 4.4, 3.15) });
  const flare = new T.MeshBasicNodeMaterial({
    color: new T.Color(1.6, 1.47, 1.35), map: glow.map, transparent: true, depthWrite: false,
    blending: T.AdditiveBlending, opacity: .59,
  });
  // The front lenses of the same shell as engineMarks() in locomotive.js.
  // Keep the emitters facing the direction of travel even from inside the cab.
  const deck = length / 2 - .668;
  for (const [x, y, z] of [[10.12, 3.315, .12], [10.12, 3.045, .12], [deck, 1.96, .74], [deck, 1.96, -.74]] as const) {
    for (const material of [bulb, flare]) {
      const g = material === bulb ? new T.CircleGeometry(.087, 16) : new T.PlaneGeometry(1.28, 1.28);
      g.rotateY(Math.PI / 2).translate(x + (material === bulb ? .026 : .049), y, z);
      const mesh = new T.Mesh(g, material);
      mesh.layers.set(REAL);
      mesh.matrixAutoUpdate = false;
      lamps.push(mesh);
    }
  }
  return lamps;
}
