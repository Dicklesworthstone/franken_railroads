/**
 * Sky and light for a place and a moment: the sun where it is in that sky (geo.ts), coloured by the air it comes
 * through, the moon at night, the sky's own light on everything (an environment map rendered from the sky), and
 * haze that thickens with distance and brightens towards the sun.
 */
import * as T from "three/webgpu";
import { cameraWorldMatrix, dot, exp, float, fog, length, max, mix, normalize, positionView, pow, uniform, vec4 } from "three/tsl";
import { SkyMesh } from "three/addons/objects/SkyMesh.js";
import { moon, sun } from "./geo";

const rad = Math.PI / 180;
/** A direction in the scene from azimuth (from north, clockwise) and elevation, in degrees. +X east, -Z north. */
export function direction(azimuth: number, elevation: number, out = new T.Vector3()) {
  const a = azimuth * rad, e = elevation * rad;
  return out.set(Math.sin(a) * Math.cos(e), Math.sin(e), -Math.cos(a) * Math.cos(e));
}
/**
 * Sunlight after the air: Kasten and Young's air mass, and optical depths for red, green and blue that give a
 * clear sky's white noon and its orange low sun.
 */
function sunlight(elevation: number, out: T.Color) {
  if (elevation < -1) return out.setRGB(0, 0, 0);
  const h = Math.max(elevation, -0.9);
  const m = 1 / (Math.sin(h * rad) + 0.50572 * (h + 6.07995) ** -1.6364);
  const t = [0.1, 0.2, 0.39].map((tau) => Math.exp(-tau * m));
  const fade = Math.min(1, (elevation + 1) / 2);
  return out.setRGB(t[0]! * fade, t[1]! * fade, t[2]! * fade);
}

/** How strongly the sky's light map is drawn on the scene (see set). */
const SKY_LIGHT = 0.3;

export class Sky {
  readonly sky = new SkyMesh();
  readonly light = new T.DirectionalLight(0xffffff, 3);
  readonly moonLight = new T.DirectionalLight(0x9fb4d8, 0);
  readonly toSun = new T.Vector3(0, 1, 0);
  private toMoon = new T.Vector3(0, 1, 0);
  elevation = 45;
  azimuth = 180;
  night = 0;
  private haze = uniform(new T.Color(0.6, 0.7, 0.82));
  private glow = uniform(new T.Color(1, 0.9, 0.7));
  private sunWay = uniform(new T.Vector3(0, 1, 0));
  private thickness = uniform(1 / 8450);
  private envScene = new T.Scene();
  private envSky = new SkyMesh();
  private cube: T.CubeCamera;
  private target: T.CubeRenderTarget;
  private lastEnv = new T.Vector3(0, -2, 0);
  /** The ground's average reflectance, for the light it throws back up; set from the aerial photo when it is in. */
  private albedo = new T.Color(0.15, 0.15, 0.1);
  private groundGlow = uniform(new T.Color());

  constructor(private scene: T.Scene, shadows: boolean) {
    for (const s of [this.sky, this.envSky]) {
      s.scale.setScalar(10000);
      // The sky is drawn first and everything else over it. It puts itself at the far plane (z = w), which with a
      // reversed depth buffer is the near one, so tested against depth it would cover whatever drew before it.
      s.renderOrder = -1e6;
      s.material.depthTest = false;
      s.material.depthWrite = false;
      s.turbidity.value = 2.4;
      s.rayleigh.value = 1.15;
      s.mieCoefficient.value = 0.004;
      s.mieDirectionalG.value = 0.82;
      s.cloudCoverage.value = 0.34;
      s.cloudDensity.value = 0.39;
      s.cloudScale.value = 0.00065;
      s.cloudElevation.value = 0.35;
    }
    this.envSky.showSunDisc.value = 0;
    this.envScene.add(this.envSky);
    // The sky's light map with the ground in it: without it the lower half is more sky, and the undersides of the
    // cars and everything in shade are lit blue from below.
    {
      const m: any = new T.MeshBasicNodeMaterial({ side: T.BackSide, depthTest: false, depthWrite: false });
      m.colorNode = this.groundGlow;
      const floor = new T.Mesh(new T.SphereGeometry(5000, 32, 8, 0, Math.PI * 2, Math.PI / 2 + 0.002, Math.PI / 2), m);
      floor.renderOrder = 1;
      this.envScene.add(floor);
    }
    this.target = new T.CubeRenderTarget(128, { type: T.HalfFloatType, generateMipmaps: true, minFilter: T.LinearMipmapLinearFilter } as any);
    this.cube = new T.CubeCamera(1, 20000, this.target);
    this.envScene.add(this.cube);
    scene.add(this.sky);
    scene.environment = this.target.texture;
    const L = this.light;
    // One shadow map round what the camera looks at, 85 m each way: 8 cm a texel at 2048. (Cascaded shadows
    // turned every shadow caster the haze's colour in this renderer, so they are not used.)
    L.castShadow = shadows;
    L.shadow.mapSize.set(4096, 4096);
    L.shadow.bias = -0.00009;
    L.shadow.normalBias = 0.052;
    const c = L.shadow.camera as T.OrthographicCamera;
    c.left = c.bottom = -85;
    c.right = c.top = 85;
    c.near = 1200;
    c.far = 1800;
    scene.add(L, L.target, this.moonLight, this.moonLight.target);
    // Haze: thicker with distance, brighter and warmer towards the sun, thinner looking up. Distance and
    // direction from the camera-space position, which every mesh (instanced ones too) gets right.
    const far = length(positionView), way = cameraWorldMatrix.mul(vec4(normalize(positionView), 0)).xyz;
    const sunward = pow(max(dot(way, this.sunWay), 0), 7);
    const up = exp(max(way.y, 0).mul(-9));
    const colour = mix(this.haze.rgb, this.glow.rgb, sunward.mul(0.75));
    scene.fogNode = fog(colour, float(1).sub(exp(far.mul(this.thickness).mul(-1))).mul(up.mul(0.75).add(0.25)).min(0.97));
  }

  /** Puts the sun and the moon where they are over (lon, lat) at a moment, and lights the scene by them. */
  set(lon: number, lat: number, utcMs: number) {
    const s = sun(lon, lat, utcMs), m = moon(lon, lat, utcMs);
    this.elevation = s.elevation;
    this.azimuth = s.azimuth;
    direction(s.azimuth, s.elevation, this.toSun);
    for (const k of [this.sky, this.envSky]) k.sunPosition.value.copy(this.toSun);
    this.sunWay.value.copy(this.toSun);
    const c = sunlight(s.elevation, new T.Color());
    this.light.color.copy(c).multiplyScalar(1 / Math.max(0.001, Math.max(c.r, c.g, c.b)));
    this.light.intensity = 4.15 * Math.max(c.r, c.g, c.b);
    this.light.visible = s.elevation > -1;
    // Night begins as the sun goes six degrees under (civil twilight's end) and is whole by eighteen.
    this.night = Math.min(1, Math.max(0, (-s.elevation - 1) / 11));
    direction(m.azimuth, m.elevation, this.toMoon);
    this.moonLight.intensity = m.elevation > 0 ? 0.11 * m.lit * this.night : 0;
    this.lightGround(s.elevation, m.elevation);
    // The horizon's colour: day blue-white, gold at a low sun, then twilight's grey-violet and night.
    const day = new T.Color(0.62, 0.71, 0.82), gold = new T.Color(0.95, 0.66, 0.42), dusk = new T.Color(0.2, 0.19, 0.27), dark = new T.Color(0.006, 0.008, 0.014);
    const e = s.elevation, h = new T.Color();
    if (e > 12) h.copy(day);
    else if (e > 0) h.copy(gold).lerp(day, e / 12);
    else if (e > -6) h.copy(dusk).lerp(gold, (e + 6) / 6);
    else h.copy(dark).lerp(dusk, Math.max(0, (e + 14) / 8));
    this.haze.value.copy(h);
    this.glow.value.copy(e > -4 ? gold.clone().lerp(new T.Color(1, 0.95, 0.85), Math.min(1, Math.max(0, e / 25))) : h);
    // At full strength the drawn sky's light washes out the shaded sides (on a clear day the sky gives roughly a
    // fifth to a tenth of the sun's light); 0.3 is chosen by eye to keep that contrast, not measured.
    this.scene.environmentIntensity = SKY_LIGHT;
  }

  /** Sets the ground's average colour (linear), as the photo gives it, and remakes the sky's light. */
  setGround(albedo: T.Color) {
    this.albedo.copy(albedo);
    this.lightGround(this.elevation, this.moonElevation);
    this.lastEnv.set(0, -2, 0);
  }
  private moonElevation = -90;
  /**
   * The ground as the light map shows it: its albedo under the sun and moon, plus a fifth again for the sky's own
   * light on it (a clear day's share), divided by the strength the map is later drawn at so that, drawn, it comes
   * out as bright as the lit ground on screen. The photo's colours stand in for reflectance, which they are not
   * exactly.
   */
  private lightGround(sunElevation: number, moonElevation: number) {
    this.moonElevation = moonElevation;
    const up = (e: number) => Math.max(0, Math.sin((e * Math.PI) / 180));
    const e = new T.Color().copy(this.light.color).multiplyScalar(this.light.visible ? this.light.intensity * up(sunElevation) : 0);
    e.add(new T.Color().copy(this.moonLight.color).multiplyScalar(this.moonLight.intensity * up(moonElevation)));
    this.groundGlow.value.copy(this.albedo).multiply(e).multiplyScalar(1.2 / Math.PI / SKY_LIGHT);
  }

  /** Keeps the sky round the camera, aims the light, and remakes the sky's light on the scene when the sun moves. */
  follow(camera: T.Camera, renderer: T.WebGPURenderer, target: T.Vector3) {
    this.sky.position.copy(camera.position);
    this.light.target.position.copy(target);
    this.light.position.copy(target).addScaledVector(this.toSun, 1500);
    this.moonLight.target.position.copy(target);
    this.moonLight.position.copy(target).addScaledVector(this.toMoon, 1000);
    if (this.scene.environment && this.lastEnv.distanceTo(this.toSun) > 0.004) {
      this.lastEnv.copy(this.toSun);
      this.cube.update(renderer as any, this.envScene);
    }
  }

  dispose() {
    this.target.dispose();
    this.light.shadow.dispose();
    this.moonLight.shadow.dispose();
    this.sky.geometry.dispose();
    this.sky.material.dispose();
    this.envScene.traverse((o) => {
      if (o instanceof T.Mesh) {
        o.geometry.dispose();
        for (const m of [o.material].flat()) m.dispose();
      }
    });
  }
}
