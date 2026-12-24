/** Reproducible surface detail at train scale. The photographic input is
 * metres per pixel, too coarse to describe a rail seat or individual rocks. */
import * as T from "three/webgpu";
import { float, positionWorld, texture, vec3 } from "three/tsl";
import { oxidation } from "../../../tools/public_rail/forge.js";

/** An angular fracture pattern, periodic in both directions. Sample it at
 * two different scales to break up the repeating edges of the ballast. */
function gravel() {
  const cells = 32, width = 8, size = cells * width;
  const bed = new Uint8Array(size * size * 4);
  let state = 18793;
  const roll = () => (state = Math.imul(state, 48271) >>> 0) / 4294967296;
  const seeds = Array.from({ length: cells * cells }, () =>
    [.08 + .84 * roll(), .08 + .84 * roll(), .4 + roll() * .55, .85 + roll() * .3] as const);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const i = Math.floor(x / width), j = Math.floor(y / width);
    let first = Infinity, second = Infinity, albedo = 0, shade = 0;
    for (let dy = j - 1; dy <= j + 1; dy++) for (let dx = i - 1; dx <= i + 1; dx++) {
      const [u, v, light, stretch] = seeds[(dy & 31) * cells + (dx & 31)]!;
      const a = (x / width - dx - u) * stretch, b = (y / width - dy - v) / stretch;
      const d = a * a + b * b;
      if (d < first) {
        second = first;
        first = d;
        albedo = light;
        shade = Math.max(.2, 1 + .9 * a - .7 * b);
      } else second = Math.min(second, d);
    }
    const edge = Math.min(1, 6 * (second - first)), k = (y * size + x) * 4;
    bed[k] = Math.min(255, 244 * albedo * (.18 + .82 * edge) * shade * (.8 + .4 * roll()));
    bed[k + 1] = Math.round(255 * roll());
    bed[k + 2] = Math.floor(255 * albedo);
    bed[k + 3] = 255;
  }
  const map = new T.DataTexture(bed, size, size);
  map.wrapS = map.wrapT = T.RepeatWrapping;
  map.generateMipmaps = true;
  map.anisotropy = 4;
  map.minFilter = T.LinearMipmapLinearFilter;
  map.magFilter = T.LinearFilter;
  map.needsUpdate = true;
  return map;
}

export const aggregate = gravel();

/** Use one world-space surface on both sides of the graded shoulder. The
 * ballast ribbon can enter the terrain between any two terrain vertices. */
const scree = texture(aggregate, positionWorld.zx.mul(.43)).r;
const dust = texture(oxidation, positionWorld.xz.mul(.095)).rgb;
export const shoulder = vec3(.172, .137, .101).mul(float(.43).add(scree.mul(.55)).add(dust.r.mul(.57)));
