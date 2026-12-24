/** Ground contact under plants, in addition to directional sun shadows.
 * This approximates how much diffuse skylight reaches the soil. It only
 * affects the surface material, never the photographs or height samples. */
import * as T from "three/webgpu";
import { float, positionWorld, texture, uniform } from "three/tsl";

const N = 512;
export class Shade {
  private centre = uniform(new T.Vector2());
  private field = new Uint8Array(N * N);
  private image = new T.DataTexture(this.field, N, N, T.RedFormat);
  /** Leave some light under even the thickest canopy. */
  readonly gain;

  constructor(private meter = 2) {
    this.image.minFilter = this.image.magFilter = T.LinearFilter;
    const light = texture(this.image, positionWorld.xz.sub(this.centre).mul(meter / N).add(.5)).r;
    this.gain = light.mul(.72).add(float(.28));
  }
  begin(x: number, z: number) {
    this.centre.value.set(x, z);
    this.field.fill(255);
    this.image.needsUpdate = true;
  }
  circle(x: number, z: number, radius: number, darkness: number) {
    const a = (x - this.centre.value.x) * this.meter + N / 2, b = (z - this.centre.value.y) * this.meter + N / 2;
    const r = Math.max(1.45, this.meter * radius);
    if (a - r < 1 || a + r > N - 2 || b - r < 1 || b + r > N - 2) return;
    for (let j = Math.floor(b - r); j <= b + r; j++) for (let i = Math.floor(a - r); i <= a + r; i++) {
      const d = ((j + .5 - b) ** 2 + (i + .5 - a) ** 2) / (r * r);
      if (d >= 1) continue;
      const k = j * N + i;
      this.field[k] = Math.round(this.field[k]! * (1 - darkness * (1 - d) ** 2));
    }
  }
  dispose() { this.image.dispose(); }
}
