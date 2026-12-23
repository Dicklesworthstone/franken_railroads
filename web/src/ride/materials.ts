/**
 * The rolling stock's materials for the WebGPU renderer. The simulator's models weather their paint, scale their
 * castings and ring their machined steel with WebGL shader hooks, which WebGPU does not run; these are the same
 * recipes in three.js's shading language, reading the same noise picture (forge.js `oxidation`).
 */
import * as T from "three/webgpu";
import {
  abs,
  clamp,
  dot,
  float,
  floor,
  fract,
  fwidth,
  length,
  mix,
  mod,
  normalGeometry,
  normalView,
  positionGeometry,
  positionViewDirection,
  pow,
  smoothstep,
  texture,
  uv,
  varyingProperty,
  vec2,
  vec3,
  vertexColor,
} from "three/tsl";
import { glass, glow, lamps, machined, oxidation, serial, weather } from "../../../tools/public_rail/forge.js";
import { mesh as wires } from "../../../tools/public_rail/locomotive.js";
import { cast } from "../../../tools/public_rail/solids.js";

/**
 * The stage's train tells each instance which vehicle it is through its instance colour (`own`), for the
 * lettering and for each car's own grime. It is not a colour, so these materials don't tint by it.
 */
function untinted<B extends new (...a: any[]) => T.NodeMaterial>(Base: B) {
  return class extends Base {
    setupDiffuseColor(builder: any) {
      const o = builder.object, c = o.instanceColor;
      o.instanceColor = null;
      try {
        (super.setupDiffuseColor as any)(builder);
      } finally {
        o.instanceColor = c;
      }
    }
  };
}
const Standard = untinted(T.MeshStandardNodeMaterial);
const Physical = untinted(T.MeshPhysicalNodeMaterial);
const Basic = untinted(T.MeshBasicNodeMaterial);

const own = () => varyingProperty("vec3", "vInstanceColor").x;
const KEYS = ["color", "roughness", "metalness", "map", "emissive", "emissiveIntensity", "emissiveMap", "normalMap", "normalScale", "roughnessMap", "metalnessMap", "alphaMap", "aoMap", "envMapIntensity", "flatShading", "side", "transparent", "opacity", "alphaTest", "depthWrite", "depthTest", "polygonOffset", "polygonOffsetFactor", "polygonOffsetUnits", "blending", "toneMapped", "visible", "name", "clearcoat", "clearcoatRoughness", "ior", "sheen", "sheenColor", "sheenRoughness", "specularIntensity", "specularColor"];
function copy(from: any, to: any) {
  for (const k of KEYS) {
    if (!(k in from) || !(k in to) || from[k] === undefined) continue;
    const v = from[k];
    if (v && typeof v.clone === "function" && !v.isTexture) to[k] = v.clone();
    else to[k] = v;
  }
  to.vertexColors = from.vertexColors;
  return to;
}
const base = (m: any) => {
  let c: any = m.map ? texture(m.map, uv()) : vec3(1);
  if (m.map) c = c.rgb;
  c = c.mul(vec3(m.color?.r ?? 1, m.color?.g ?? 1, m.color?.b ?? 1));
  return m.vertexColors ? c.mul(vertexColor().rgb) : c;
};

/** Paint: rain streaks, soot and road dust, each vehicle a little different (forge.js `weather`). */
function painted(m: any) {
  const out: any = copy(m, new Standard());
  out.vertexColors = false;
  const buckled = !!m.defines && "BUCKLED" in m.defines;
  const steel = positionGeometry;
  const seed = m.userData?.own ? fract(own().mul(0.618034)) : float(0.37);
  const panel = vec2(steel.x.add(steel.z.mul(buckled ? 2.1 : 1)), steel.y.add(steel.z.mul(0.13))).add(seed.mul(3.11));
  const wash = texture(oxidation, panel.mul(0.267)).rgb, grit = texture(oxidation, panel.mul(0.87)).rgb;
  const rain = smoothstep(0.52, 0.86, wash.b).mul(grit.r.mul(0.75).add(0.25));
  const dust = float(1).sub(smoothstep(0.24, 2.35, steel.y)).mul(wash.r.mul(0.68).add(0.18).add(grit.g.mul(0.14)));
  const soot = smoothstep(0.55, 0.81, wash.r).mul(grit.r.mul(0.6).add(0.4));
  let c: any = base(m).mul(float(0.82).add(grit.r.mul(0.38)).sub(rain.mul(0.47)).sub(soot.mul(0.44))).mul(mix(vec3(1), vec3(1.26, 1.08, 0.89), seed));
  c = mix(c, vec3(0.088, 0.069, 0.051), dust.mul(0.41)).add(vec3(0.042, 0.025, 0.012).mul(rain).mul(grit.g));
  out.colorNode = c;
  if (m.map) out.opacityNode = texture(m.map, uv()).a.mul(m.opacity ?? 1);
  out.roughnessNode = clamp(float(m.roughness).add(grit.g.sub(0.5).mul(0.2)).add(dust.mul(0.6)), 0.2, 0.93);
  // The locomotive's number boards are lit from behind.
  if (m.map && buckled) {
    const u = uv();
    const board = u.x.greaterThan(0.31).and(u.x.lessThan(0.592)).and(u.y.greaterThan(0.56)).and(u.y.lessThan(0.752));
    out.emissiveNode = board.select(c.mul(0.43), vec3(0));
  }
  return out;
}

/** Cast and forged steel: scale, grease, and dust where it can lie (solids.js). */
function castSteel(m: any) {
  const out: any = copy(m, new Standard());
  out.vertexColors = false;
  const turns = !!m.defines?.TURNS, patchy = !!m.defines?.PATCHY;
  const p = positionGeometry, nrm = normalGeometry;
  const f0 = pow(abs(nrm.normalize()), vec3(4));
  const facing = f0.div(f0.x.add(f0.y).add(f0.z));
  const skin = (k: number, o: any = vec2(0)) =>
    texture(oxidation, p.zy.mul(k).add(o)).rgb.mul(facing.x).add(texture(oxidation, p.xz.mul(k).add(o)).rgb.mul(facing.y)).add(texture(oxidation, p.xy.mul(k).add(o)).rgb.mul(facing.z));
  let broad: any = skin(0.41), tight: any = skin(2.3);
  if (turns) broad = texture(oxidation, vec2(length(p.xy).mul(1.7), 0.37)).rgb.mul(0.7).add(broad.mul(0.3));
  if (patchy) {
    broad = vec3(skin(0.9, vec2(0.31)).r, skin(0.9, vec2(0.31)).r, 0);
    const t2 = skin(1.7, vec2(0.13));
    tight = vec3(mix(t2.r, skin(5.3, vec2(0.57)).g, 0.5), t2.g, t2.b);
  }
  const grime = smoothstep(0.42, 0.8, broad.r), dusty = smoothstep(0.35, 0.95, nrm.y).mul(tight.r.mul(0.65).add(0.35));
  let c: any = base(m).mul(float(0.66).add(tight.r.mul(0.62)).sub(grime.mul(0.3)));
  if (patchy) c = mix(c, c.mul(vec3(1.42, 0.99, 0.7)), smoothstep(0.38, 0.66, skin(1.3, vec2(0.77)).r).mul(float(1).sub(dusty)).mul(0.6));
  c = mix(c, c.mul(vec3(1.45, 0.94, 0.66)), smoothstep(0.5, 0.78, broad.b).mul(float(1).sub(dusty)).mul(0.55));
  if (!turns) c = mix(c, vec3(0.2, 0.158, 0.112), dusty.mul(0.52));
  out.colorNode = c;
  out.roughnessNode = clamp(float(m.roughness).add(tight.g.sub(0.5).mul(0.3)).add(dusty.mul(0.2)).sub(grime.mul(0.22)), 0.3, 0.97);
  return out;
}

/** Turned and cut steel with a film of oil: rings round each part's own axis (forge.js `machined`). */
function machinedSteel(m: any) {
  const out: any = copy(m, new Physical());
  out.vertexColors = false;
  const p = positionGeometry, face = p.xy.add(p.z.mul(vec2(0.37, 0.31)));
  const film = texture(oxidation, face.mul(1.72)).rgb, grit = texture(oxidation, face.mul(8.3)).rgb;
  const along = length(uv()).add(p.z);
  const rings = texture(oxidation, vec2(along.mul(9), 0.37)).g.add(texture(oxidation, vec2(along.mul(37), 0.71)).g).sub(1);
  const stain = smoothstep(0.5, 0.92, film.r.mul(0.8).add(grit.g.mul(0.2)));
  let c: any = base(m).mul(float(0.78).add(film.r.mul(0.2)).add(grit.g.mul(0.1)).add(rings.mul(0.16)));
  c = mix(c, vec3(0.09, 0.066, 0.042), stain.mul(0.5));
  out.colorNode = c;
  out.roughnessNode = clamp(float(m.roughness).add(stain.mul(0.2)).add(grit.g.sub(0.5).mul(0.14)).sub(rings.mul(0.12)), 0.2, 0.7);
  out.metalnessNode = float(m.metalness).mul(float(1).sub(stain.mul(0.45)));
  return out;
}

/** Wire screens 5 mm thick on 20 mm centres, averaging out with distance (locomotive.js `mesh`). */
function screen(m: any) {
  const out: any = copy(m, new Standard());
  out.vertexColors = false;
  const at = uv().mul(50), w = fwidth(at).max(vec2(1e-4));
  const wire = mix(smoothstep(w.negate().add(0.375), w.add(0.375), abs(fract(at).sub(0.5))), vec2(0.25), smoothstep(0.3, 0.9, w));
  out.colorNode = base(m).mul(mix(0.1, 1, float(1).sub(float(1).sub(wire.x).mul(float(1).sub(wire.y)))));
  return out;
}

/** Window glass: both faces reflect by Fresnel's law, and what it lets through shows behind it. */
function pane(m: any) {
  const out: any = copy(m, new Physical());
  out.vertexColors = false;
  out.colorNode = vec3(0.012, 0.014, 0.016);
  out.roughness = 0.03;
  out.metalness = 0;
  const cos = abs(dot(normalView, positionViewDirection));
  const one = float(0.04).add(pow(float(1).sub(cos), 5).mul(0.96)), both = one.mul(2).div(one.add(1));
  const through = vertexColor().rgb;
  out.opacityNode = float(1).sub(float(1).sub(both).mul(dot(through, vec3(1 / 3))));
  out.transparent = true;
  out.depthWrite = false;
  return out;
}

/** Lettering: each vehicle's own number from the stencil sheet, chosen by `own` (forge.js `stencils`). */
function stencil(m: any) {
  const out: any = copy(m, new Standard());
  out.vertexColors = false;
  const k = own();
  const at = uv().add(vec2(mod(k, 4), float(15).sub(floor(k.div(4))))).div(vec2(4, 16));
  const t = texture(m.map, at);
  out.colorNode = t.rgb.mul(vec3(m.color.r, m.color.g, m.color.b));
  out.opacityNode = t.a;
  return out;
}

/** Lamps glow: bright enough that the bloom finds them. */
function lamp(m: any) {
  const out: any = copy(m, new Basic());
  out.vertexColors = false;
  out.colorNode = base(m).mul(6);
  out.toneMapped = true;
  return out;
}
function halo(m: any) {
  const out: any = copy(m, new Basic());
  const facing = dot(normalView, positionViewDirection);
  out.colorNode = texture(m.map, uv()).rgb.mul(3);
  out.opacityNode = texture(m.map, uv()).a.mul(smoothstep(0.23, 0.91, facing)).mul(0.79);
  out.transparent = true;
  out.depthWrite = false;
  out.blending = T.AdditiveBlending;
  return out;
}

function plain(m: any) {
  if (m.isMeshBasicMaterial) return copy(m, new Basic());
  if (m.isMeshPhysicalMaterial) return copy(m, new Physical());
  if (m.isMeshStandardMaterial || m.isMeshLambertMaterial || m.isMeshPhongMaterial) return copy(m, new Standard());
  return m;
}

const made = new WeakMap<object, any>();
/** The WebGPU version of one of the models' materials, made once. */
export function convert(m: any) {
  if (!m || m.isNodeMaterial) return m;
  let out = made.get(m);
  if (out) return out;
  const hook = m.onBeforeCompile;
  if (m === glass || hook === glass.onBeforeCompile) out = pane(m);
  else if (m === lamps) out = lamp(m);
  else if (m === glow) out = halo(m);
  else if (m === serial || hook === serial.onBeforeCompile) out = stencil(m);
  else if (hook === weather || m.userData?.own || (m.defines && "BUCKLED" in m.defines)) out = painted(m);
  else if (hook === cast.onBeforeCompile) out = castSteel(m);
  else if (m === machined || hook === machined.onBeforeCompile) out = machinedSteel(m);
  else if (m === wires || hook === wires.onBeforeCompile) out = screen(m);
  else out = plain(m);
  made.set(m, out);
  return out;
}
/** Swaps every mesh's material under `root` for its WebGPU version. */
export function convertAll(root: T.Object3D) {
  root.traverse((o: any) => {
    if (!o.isMesh || !o.material) return;
    o.material = Array.isArray(o.material) ? o.material.map(convert) : convert(o.material);
  });
}
