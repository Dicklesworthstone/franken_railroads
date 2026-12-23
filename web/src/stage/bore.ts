/**
 * What keeps daylight out. In a tunnel it only comes in at the mouths, for everything that is in there, and
 * the camera goes in with the train. Hills in front of the sun shade whatever is behind them.
 */
import * as T from "three";
import { BORE } from "../../../tools/public_rail/grading.js";
import { HILLS, hills } from "../../../tools/public_rail/soil.js";

/** Each tunnel is this many straight legs to the shader, and it knows of the two nearest. */
const LEGS = 16, ROOM = LEGS + 1;
const line = new Float32Array(4 * ROOM * 2);
/** The square of the radius of a round opening as large as the bore. */
const MOUTH = (2 * BORE.half * (BORE.crown - 0.5)) / Math.PI;
/** How much of the light outside gets `deep` metres into a tunnel: the share of the view that the mouth fills. */
const share = (deep: number) => MOUTH / (MOUTH + deep * deep);

for (const name of ["standard", "physical", "lambert", "phong"] as const) Object.assign(T.ShaderLib[name].uniforms, { uBore: { value: line } }, hills);
const f = (v: number) => v.toFixed(3);
Object.assign(T.ShaderChunk, {
  lights_pars_begin: `#define HILL_SHADE
  ${HILLS}
  uniform vec4 uBore[${2 * ROOM}];
  float boreSky=1.,boreSun=1.;
  ${T.ShaderChunk.lights_pars_begin.replace("light.color = directionalLight.color;", "light.color = directionalLight.color * boreSun;")}
  void enterBore(vec3 seen){
    vec3 p=cameraPosition+seen*mat3(viewMatrix);
    for(int k=0;k<${2 * ROOM};k+=${ROOM}){
      vec4 mid=uBore[k+${LEGS / 2}];
      if(mid.w<=0.||distance(mid.xyz,p)>mid.w+12.)continue;
      float best=${f(BORE.half + 0.3)};
      for(int i=k;i<k+${LEGS};i++){
        vec4 a=uBore[i],b=uBore[i+1];
        vec2 u=b.xz-a.xz,q=p.xz-a.xz;
        float l=length(u);
        u/=l;
        float t=clamp(dot(q,u)/l,0.,1.),up=p.y-mix(a.y,b.y,t);
        vec2 off=q-u*l*t;
        if(length(off)>best||up<-2.||up>${f(BORE.crown + 0.2)})continue;
        best=length(off);
        float deep=mix(a.w,b.w,t),far=2.*mid.w-deep;
        boreSky=min(1.,${f(MOUTH)}/(${f(MOUTH)}+deep*deep)+${f(MOUTH)}/(${f(MOUTH)}+far*far));
        #if NUM_DIR_LIGHTS > 0
          // Sunlight is here if a straight line to the sun leaves through the nearer mouth.
          vec3 sun=directionalLights[0].direction*mat3(viewMatrix);
          vec2 side=vec2(-u.y,u.x);
          float go=dot(sun.xz,i-k<${LEGS / 2}?-u:u),run=deep/max(go,1e-3);
          float v=abs(dot(off,side)+run*dot(sun.xz,side)),y=up+run*sun.y;
          boreSun=deep<.05?1.:go<=0.?0.:(1.-smoothstep(${f(BORE.half - 0.05)},${f(BORE.half + 0.05)},v))*(1.-smoothstep(${f(BORE.crown - 0.15)},${f(BORE.crown)},y));
        #endif
      }
    }
    boreSun*=hillSun(p.xz);
  }`,
  lights_fragment_begin: `enterBore(-vViewPosition);\n${T.ShaderChunk.lights_fragment_begin}`,
  lights_fragment_end: `#if defined( RE_IndirectDiffuse )
    irradiance*=boreSky;iblIrradiance*=boreSky;
  #endif
  #if defined( RE_IndirectSpecular )
    radiance*=boreSky;
    #ifdef USE_CLEARCOAT
      clearcoatRadiance*=boreSky;
    #endif
  #endif
  ${T.ShaderChunk.lights_fragment_end}`,
});

type Spot = { s: number; x: number; y: number; z: number };
/** The approaches are watched from this far out, and the camera starts to come in to the track nearer than that. */
const OUT = 90, STEP = 3;

export class Bores {
  private runs: { from: number; to: number; spots: Spot[]; legs: number[][] }[];
  constructor(tunnels: { from: number; to: number }[], private at: (s: number) => T.Vector3) {
    this.runs = tunnels.map(({ from, to }) => {
      const n = Math.ceil((to - from + 2 * OUT) / STEP);
      const spots = Array.from({ length: n + 1 }, (_, i) => {
        const s = from - OUT + ((to - from + 2 * OUT) * i) / n, { x, y, z } = at(s);
        return { s, x, y, z };
      });
      const legs = Array.from({ length: ROOM }, (_, i) => {
        const p = at(from + ((to - from) * i) / LEGS);
        return [p.x, p.y, p.z, ((to - from) * Math.min(i, LEGS - i)) / LEGS];
      });
      return { from, to, spots, legs };
    });
  }
  /** Tells the shader about the tunnels near a place. */
  show(eye: T.Vector3, base: T.Vector3) {
    const far = (r: { legs: number[][] }) => Math.hypot(r.legs[LEGS / 2]![0]! - eye.x - base.x, r.legs[LEGS / 2]![2]! - eye.z - base.z);
    const two = this.runs.map((r) => ({ r, d: far(r) })).filter((v) => v.d < 2500).sort((a, b) => a.d - b.d);
    for (let k = 0; k < 2; k++)
      for (let i = 0; i < ROOM; i++) {
        const p = two[k]?.r.legs[i];
        line.set(p ? [p[0]! - base.x, p[1]! - base.y, p[2]! - base.z, p[3]!] : [0, 0, 0, 0], 4 * (k * ROOM + i));
      }
  }
  private nearest(spots: Spot[], x: number, z: number) {
    let best = Infinity, found = { s: 0, y: 0, side: 0, off: Infinity };
    for (let i = 1; i < spots.length; i++) {
      const a = spots[i - 1]!, b = spots[i]!, u = b.x - a.x, w = b.z - a.z, l = Math.hypot(u, w);
      const t = T.MathUtils.clamp(((x - a.x) * u + (z - a.z) * w) / (l * l), 0, 1), dx = x - a.x - u * t, dz = z - a.z - w * t, off = Math.hypot(dx, dz);
      if (off < best) (best = off), (found = { s: a.s + (b.s - a.s) * t, y: a.y + (b.y - a.y) * t, side: (dz * u - dx * w) / l, off });
    }
    return found;
  }
  /**
   * Brings the camera into the bore when it's looking at a train there. What it loses to the side it makes up
   * along the track, so that it stays as far off as it was. Returns how much of the daylight gets to the
   * train and whether the camera is inside, or null when there's no tunnel about.
   */
  follow(eye: T.Vector3, seen: T.Vector3, base: T.Vector3, room: number) {
    for (const { from, to, spots } of this.runs) {
      const a = spots[spots.length >> 1]!;
      if (Math.hypot(a.x - seen.x - base.x, a.z - seen.z - base.z) > (to - from) / 2 + OUT + 10) continue;
      const it = this.nearest(spots, seen.x + base.x, seen.z + base.z), up = seen.y + base.y - it.y;
      if (it.off > 6 || up < -2 || up > 9) continue;
      const me = this.nearest(spots, eye.x + base.x, eye.z + base.z), wide = Math.abs(me.side), way = me.s < it.s ? -1 : 1;
      const out = (s: number) => Math.max(from - s, s - to, 0), half = (s: number) => BORE.half - 0.55 + 0.9 * out(s);
      const day = out(it.s) ? 1 : Math.min(1, share(it.s - from) + share(to - it.s));
      if (me.s < spots[0]!.s + 1 || me.s > spots.at(-1)!.s - 1) return { day, inside: false };
      let low = 0, high = wide;
      for (let k = 0; k < 24 && wide > half(me.s); k++) {
        const shift = (low + high) / 2;
        if (shift < Math.sqrt(Math.max(0, wide ** 2 - half(me.s + way * shift) ** 2))) low = shift;
        else high = shift;
      }
      const s = wide > half(me.s) ? me.s + way * high : me.s, p = this.at(s), d = this.at(s + 1).sub(this.at(s - 1)).setY(0).normalize();
      const side = T.MathUtils.clamp(me.side, -half(s), half(s)), arch = BORE.crown - BORE.radius + Math.sqrt((BORE.radius - 0.6) ** 2 - Math.min(Math.abs(side), BORE.half - 0.55) ** 2);
      const height = T.MathUtils.clamp(eye.y + base.y - me.y, room - 0.81, arch + 0.9 * out(s));
      eye.set(p.x - d.z * side, p.y + height, p.z + d.x * side).sub(base);
      return { day, inside: !out(s) };
    }
    return null;
  }
}
