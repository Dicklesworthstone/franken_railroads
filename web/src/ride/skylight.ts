/** Under a car floor the ballast and ties see little of the sky. Measure the
 * top of the train looking straight down and attenuate indirect light only.
 * Car sides still see half the sky regardless of what the roof hides. */
import * as T from "three/webgpu";
import { Fn, float, mix, normalWorld, positionWorld, smoothstep, texture, uniform, vec2, vec4 } from "three/tsl";

export const OVER = 6;
const UNDER = .2; // Assumed view factor below a 3.2 m wide floor, 1.2 m up.
const DEPTH = 600, REACH = 80;
const map = new T.RenderTarget(512, 512, { type: T.HalfFloatType, minFilter: T.LinearFilter, magFilter: T.LinearFilter });
const eye = new T.OrthographicCamera(-REACH, REACH, REACH, -REACH, 1, 2 * DEPTH);
eye.up.set(0, 0, -1);
eye.layers.set(OVER);
const projView = uniform(new T.Matrix4());
const floor = uniform(0);
const empty = new T.Color(0);
const tall = new T.MeshBasicNodeMaterial();
tall.outputNode = vec4(positionWorld.y.sub(floor), 0, 0, 1);
tall.fog = false;
tall.side = T.DoubleSide;

export function drawCover(renderer: T.WebGPURenderer, scene: T.Scene, centre: T.Vector3) {
  eye.position.set(centre.x, centre.y + DEPTH, centre.z);
  eye.lookAt(centre.x, centre.y, centre.z);
  eye.updateMatrixWorld();
  projView.value.multiplyMatrices(eye.projectionMatrix, eye.matrixWorldInverse);
  // Keep the height stored in a half float small. Zero marks uncovered ground.
  floor.value = centre.y - 40;
  const override = scene.overrideMaterial, background = scene.background, fog = scene.fogNode;
  const before = renderer.getRenderTarget();
  try {
    scene.overrideMaterial = tall;
    scene.background = empty;
    scene.fogNode = null;
    renderer.setRenderTarget(map);
    renderer.render(scene, eye);
  } finally {
    renderer.setRenderTarget(before);
    scene.overrideMaterial = override;
    scene.background = background;
    scene.fogNode = fog;
  }
}

/** The share of the sky's light that reaches a surface here, for its aoNode. */
export const skyOpen = Fn(() => {
  const p = projView.mul(vec4(positionWorld, 1)).xy.mul(.5).add(.5);
  // TextureNode already compensates for WebGL render targets. Both backends
  // use the same top-left UVs. Flipping twice would shade a reflected train.
  const uv = vec2(p.x, p.y.oneMinus());
  const edge = p.x.min(p.y).min(p.x.oneMinus()).min(p.y.oneMinus());
  const step = .5 / (2 * REACH);
  const cover = (dx: number, dy: number) => {
    const top = texture(map.texture, uv.add(vec2(dx, dy))).r;
    return smoothstep(.3, .9, top.sub(positionWorld.y.sub(floor))).mul(float(top.greaterThan(.01)));
  };
  const shade = cover(-step, -step).add(cover(step, -step)).add(cover(-step, step)).add(cover(step, step));
  return mix(float(1), float(UNDER), shade.mul(.25).mul(smoothstep(0, .04, edge)).mul(normalWorld.y.max(0)));
})();
