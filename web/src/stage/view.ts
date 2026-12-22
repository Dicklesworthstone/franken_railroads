/**
 * The picture: one canvas drawn in two passes, daylight on the left of the divider and the x-ray on
 * the right, from the same train, camera and instant. Nothing is drawn while the stage is off screen
 * or when nothing on it has changed.
 */
import * as T from "three";
import { daylight, footprint } from "../../../tools/public_rail/country.js";
import { INK, REAL, XRAY } from "./look";
import { Rig } from "./rig";

export interface Quality {
  pixels: number;
  shadow: number;
}

export class View {
  readonly canvas = document.createElement("canvas");
  readonly scene = new T.Scene();
  readonly rig = new Rig();
  readonly renderer: T.WebGLRenderer;
  /** Pixels on the right covered by the controls. The subject is centered in what's left. */
  inset = 0;
  /** Where the divider is, from 0 (all x-ray) to 1 (all daylight). */
  split = 1;
  dusk = false;
  /** Called before each drawing with the seconds since the last one. Says whether to keep going. */
  tick: (seconds: number, now: number) => boolean = () => false;
  after: () => void = () => {};
  lead: T.Object3D | null = null;
  span: [tail: number, head: number] = [0, 0];
  lamp = new T.PointLight(0xfff1d8, 0, 5);
  /** The browser may take the graphics context away, as phones do in the background, and give it back later. */
  onLost = () => {};
  onBack = () => {};
  private lost = false;
  frames = 0;
  private light: any;
  private haze = new T.FogExp2(0xc1c9cb, 0.00098);
  private width = 0;
  private height = 0;
  private ratio = 1;
  private seen = false;
  private request = 0;
  private last = 0;
  /** Seconds between drawings and the share of them that came late, both smoothed, and how many there have been at this size. */
  private mean = 1 / 60;
  private late = 0;
  private count = 0;
  /** What there was before the last cut in pixels, until it's clear whether the cut helped. */
  private before: { mean: number; pixels: number } | null = null;
  private bearable = 0.022;
  private dirty = true;

  constructor(
    private host: HTMLElement,
    private quality: Quality,
  ) {
    this.renderer = new T.WebGLRenderer({ canvas: this.canvas, antialias: true, alpha: false, powerPreference: "high-performance" });
    const r = this.renderer;
    r.outputColorSpace = T.SRGBColorSpace;
    r.toneMapping = T.ACESFilmicToneMapping;
    r.toneMappingExposure = 1.08;
    r.shadowMap.enabled = quality.shadow > 0;
    r.shadowMap.type = T.PCFShadowMap;
    r.shadowMap.autoUpdate = false;
    r.autoClear = false;
    r.info.autoReset = false;
    const sky = new T.HemisphereLight(0xeaf6ff, 0xd2b792, 1.3), sun = new T.DirectionalLight(0xfff3d9, 2.65);
    this.scene.add(sky, sun, this.lamp);
    this.light = daylight(this.scene, sun, sky);
    if (quality.shadow) sun.shadow.mapSize.set(quality.shadow, quality.shadow);
    // Both passes share the lights; the sky belongs to the daylight one.
    this.scene.traverse((o: any) => (o.isLight ? o.layers.enableAll() : o.isMesh && o.layers.set(REAL)));
    this.scene.fog = this.haze;
    this.scene.matrixWorldAutoUpdate = false;
    this.rig.camera.layers.set(REAL);
    this.canvas.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      cancelAnimationFrame(this.request);
      this.request = 0;
      this.lost = true;
      this.onLost();
    });
    // The renderer rebuilds its own state first, because its listener was added first.
    this.canvas.addEventListener("webglcontextrestored", () => {
      this.lost = false;
      this.onBack();
      this.wake();
    });
    host.prepend(this.canvas);
    new ResizeObserver(() => this.resize()).observe(host);
    new IntersectionObserver((changes) => {
      this.seen = changes.at(-1)!.isIntersecting;
      this.wake();
    }).observe(host);
    document.addEventListener("visibilitychange", () => this.wake());
  }
  private resize() {
    const w = this.host.clientWidth, h = this.host.clientHeight;
    if (!w || !h) return;
    this.width = w;
    this.height = h;
    const most = Math.sqrt(this.quality.pixels / (w * h));
    this.ratio = Math.min(devicePixelRatio || 1, 2, most);
    this.renderer.setPixelRatio(this.ratio);
    this.renderer.setSize(w, h, false);
    this.draw();
  }
  get size() {
    return [this.width, this.height] as const;
  }
  /** Asks for one more drawing. */
  wake = () => {
    this.dirty = true;
    if (!this.request && this.seen && !this.lost && !document.hidden) {
      this.last = 0;
      this.request = requestAnimationFrame(this.loop);
    }
  };
  /** Draws now, for the first picture and for a resize, which would otherwise flash. */
  draw() {
    this.step(performance.now(), 0);
  }
  private loop = (now: number) => {
    this.request = 0;
    const gap = this.last ? (now - this.last) / 1000 : 0;
    this.last = now;
    this.dirty = false;
    const again = this.step(now, Math.min(0.1, gap));
    this.pace(gap);
    if ((again || this.dirty || this.rig.moving) && this.seen && !this.lost && !document.hidden) this.request = requestAnimationFrame(this.loop);
    else this.last = 0;
  };
  /**
   * If the device can't keep up, draw fewer pixels before dropping frames. A phone saving its battery
   * refreshes 30 times a second whatever is drawn, and gains nothing from that, so it gets them back.
   */
  private pace(gap: number) {
    if (!gap || gap > 0.25) return;
    this.mean += (gap - this.mean) * 0.05;
    this.late += (Number(gap > this.bearable) - this.late) * 0.05;
    if (++this.count < 60) return;
    const { before, mean, quality } = this;
    this.before = null;
    if (before && mean > before.mean * 0.92) {
      quality.pixels = before.pixels;
      this.bearable = mean * 1.3;
    } else if (this.late > 0.6 && quality.pixels > 500_000) {
      this.before = { mean, pixels: quality.pixels };
      quality.pixels = Math.min(quality.pixels, this.width * this.height * this.ratio ** 2) * 0.72;
    } else return;
    this.count = this.late = 0;
    this.resize();
  }
  private step(now: number, seconds: number) {
    if (!this.width || this.lost) return false;
    const more = this.tick(seconds, now);
    const { renderer: r, scene, rig, width: w, height: h } = this;
    rig.frame(now, w / h, (w - this.inset) / h);
    rig.camera.setViewOffset(w, h, this.inset / 2, 0, w, h);
    rig.camera.updateMatrixWorld();
    const { camera } = rig;
    const focus = camera.position.clone();
    this.light("pass", this.lead?.position ?? focus, this.lead, this.dusk, this.lead ? nearest(camera, this.lead.position) : focus);
    footprint(...this.span);
    // From high up the same haze would hide the ground, so it thins as the camera climbs.
    if (this.lead) this.haze.density = 0.00098 * T.MathUtils.clamp(70 / Math.max(1, camera.position.y - this.lead.position.y), 0.32, 1);
    scene.updateMatrixWorld();
    const cut = Math.round(w * this.split);
    r.info.reset();
    r.setScissorTest(true);
    if (cut > 0) {
      r.setScissor(0, 0, cut, h);
      r.setClearColor(0xc1c9cb);
      r.clear();
      camera.layers.set(REAL);
      scene.fog = this.haze;
      r.shadowMap.needsUpdate = true;
      r.render(scene, camera);
    }
    if (cut < w) {
      r.setScissor(cut, 0, w - cut, h);
      r.setClearColor(INK);
      r.clear();
      camera.layers.set(XRAY);
      r.shadowMap.needsUpdate = false;
      r.render(scene, camera);
    }
    r.setScissorTest(false);
    this.frames++;
    this.after();
    return more;
  }
  /** A point in the scene as pixels on the stage, or null when it's out of view. */
  project(p: T.Vector3): [number, number] | null {
    const q = p.clone().project(this.rig.camera);
    if (q.z > 1 || q.z < -1 || Math.abs(q.x) > 1.05 || Math.abs(q.y) > 1.05) return null;
    return [((1 + q.x) * this.width) / 2, ((1 - q.y) * this.height) / 2];
  }
}
/** Shadows are sharp in a small area, so it follows what the camera is close to. */
function nearest(camera: T.Camera, fallback: T.Vector3) {
  const ahead = new T.Vector3(0, 0, -1).applyQuaternion(camera.quaternion);
  const drop = camera.position.y - fallback.y;
  const reach = ahead.y < -0.02 ? Math.min(90, drop / -ahead.y) : 40;
  return camera.position.clone().addScaledVector(ahead, Math.max(3, reach));
}
