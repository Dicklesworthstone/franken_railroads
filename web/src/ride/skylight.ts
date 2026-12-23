/**
 * Two height maps looked straight down round the camera, each of the highest surface of one set of things:
 *
 * The train, for how much of the sky a surface facing up can see: the ballast and ties under a car see little of it
 * past the car floor 1.2 m above. Only the sky's light is cut (it goes on a material's aoNode, which three applies to
 * indirect light only), so sunlit ballast beside the train is as bright as before. A surface is shaded as far as it
 * faces up: a car side sees half the sky over the horizon whatever its roof hides, so it is not shaded at all.
 *
 * The track bed, for where the land must give way to it. The land's grid is 8 m, so in a cut a triangle running from
 * a point lowered at the track to one up the cut's slope passes over the ballast between; the land is not drawn
 * where the bed is (the bed's edge is tucked a metre into the ground, which closes the seam).
 */
import * as T from "three/webgpu";
import { Discard, Fn, If, float, mix, normalWorld, positionWorld, smoothstep, texture, uniform, vec2, vec4 } from "three/tsl";

/** Layers the train and the track bed are also on, so each map sees only them. */
export const OVER = 6, BED = 7;
/** What is left of the sky's light under a long, low cover such as a car floor: a hand estimate of its view
 * factor (the open sides of a 3.2 m wide floor 1.2 m up), not a measurement. */
const UNDER = 0.2;
const DEPTH = 600;

/** `below`: how far under the centre heights are measured from, kept small because the map holds half floats
 * (steps of 1/1024 of the height). */
function topDown(reach: number, size: number, layer: number, filter: T.MagnificationTextureFilter, below: number) {
  // RGBA though only red is read: drawn into a red-only target, nothing came out.
  const map = new T.RenderTarget(size, size, { type: T.HalfFloatType, minFilter: filter, magFilter: filter });
  const eye = new T.OrthographicCamera(-reach, reach, reach, -reach, 1, 2 * DEPTH);
  eye.up.set(0, 0, -1);
  eye.layers.set(layer);
  const projView = uniform(new T.Matrix4());
  /** The level heights are measured from: the map holds 0 where nothing is. */
  const floor = uniform(0);
  const tall: any = new T.MeshBasicNodeMaterial();
  tall.outputNode = vec4(positionWorld.y.sub(floor), 0, 0, 1);
  tall.fog = false;
  tall.side = T.DoubleSide;
  const at = { x: 0, z: 0, frame: -1e9 };
  return {
    reach,
    floor,
    /** Where this point falls on the map, 0 to 1, and how far inside its edge (0 at the edge). */
    place(builder: any) {
      const clip = projView.mul(vec4(positionWorld, 1));
      const p = clip.xy.mul(0.5).add(0.5);
      const uv = builder.renderer.coordinateSystem === T.WebGPUCoordinateSystem ? vec2(p.x, p.y.oneMinus()) : p;
      return { uv, edge: p.x.min(p.y).min(p.x.oneMinus()).min(p.y.oneMinus()) };
    },
    top: (uv: any) => texture(map.texture, uv).r,
    /** Redraws the map round `centre` if it has moved `every` metres or `frames` frames have passed. */
    draw(renderer: T.WebGPURenderer, scene: T.Scene, centre: T.Vector3, frame: number, every: number, frames: number) {
      // A new renderer has no copy of the previous trip's maps, even at the same coordinates.
      if (frame > 0 && Math.hypot(centre.x - at.x, centre.z - at.z) < every && frame - at.frame < frames) return;
      Object.assign(at, { x: centre.x, z: centre.z, frame });
      eye.position.set(centre.x, centre.y + DEPTH, centre.z);
      eye.lookAt(centre.x, centre.y, centre.z);
      eye.updateMatrixWorld();
      projView.value.multiplyMatrices(eye.projectionMatrix, eye.matrixWorldInverse);
      floor.value = centre.y - below;
      const override = scene.overrideMaterial, background = scene.background, fog = scene.fogNode, before = renderer.getRenderTarget();
      const clear = renderer.getClearColor(new T.Color()), alpha = renderer.getClearAlpha();
      scene.overrideMaterial = tall;
      scene.background = null;
      scene.fogNode = null;
      renderer.setClearColor(0x000000, 0);
      renderer.setRenderTarget(map);
      renderer.render(scene, eye);
      renderer.setRenderTarget(before);
      renderer.setClearColor(clear, alpha);
      scene.overrideMaterial = override;
      scene.background = background;
      scene.fogNode = fog;
    },
  };
}

const train = topDown(80, 512, OVER, T.LinearFilter, 40);
const bed = topDown(900, 2048, BED, T.NearestFilter, 120);

/** The share of the sky's light that reaches a surface here, for its aoNode. */
export const skyOpen = Fn((builder: any) => {
  const { uv, edge } = train.place(builder);
  // Four taps half a metre apart, for a soft edge where the cover ends.
  const step = 0.5 / (2 * train.reach);
  let shade: any = float(0);
  for (const [dx, dy] of [[-step, -step], [step, -step], [-step, step], [step, step]] as const) {
    const top = train.top(uv.add(vec2(dx, dy)));
    shade = shade.add(smoothstep(0.3, 0.9, top.sub(positionWorld.y.sub(train.floor))).mul(top.greaterThan(0.01)));
  }
  return mix(float(1), float(UNDER), shade.mul(0.25).mul(smoothstep(0, 0.04, edge)).mul(normalWorld.y.max(0)));
})();

/** Drops a fragment of land that is where the track bed is, and not under it. For the land's colourNode chain. */
export const giveWay = Fn((builder: any) => {
  const { uv, edge } = bed.place(builder);
  // Only where the bed is a texel each way, so the land never opens beside it.
  const t = 1 / 2048;
  const lowest = bed.top(uv.add(vec2(-t, -t))).min(bed.top(uv.add(vec2(t, -t)))).min(bed.top(uv.add(vec2(-t, t)))).min(bed.top(uv.add(vec2(t, t))));
  If(lowest.greaterThan(0.01).and(edge.greaterThan(0.002)).and(positionWorld.y.sub(bed.floor).greaterThan(lowest.sub(0.6))), () => {
    Discard();
  });
  return float(0);
})();

/** Redraws the maps round what the camera looks at; call before each frame is drawn. */
export function drawMaps(renderer: T.WebGPURenderer, scene: T.Scene, centre: T.Vector3, frame: number) {
  train.draw(renderer, scene, centre, frame, 0, 1);
  bed.draw(renderer, scene, centre, frame, 60, 90);
}
