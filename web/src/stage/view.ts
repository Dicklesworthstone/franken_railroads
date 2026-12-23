/**
 * The picture: one canvas drawn in two passes, daylight on the left of the divider and the x-ray on
 * the right, from the same train, camera and instant. Nothing is drawn while the stage is off screen
 * or when nothing on it has changed.
 */
import * as T from "three";
import { daylight, footprint } from "../../../tools/public_rail/country.js";
import { lens } from "../../../tools/public_rail/flora.js";
import { haze } from "./haze";
import { INK, REAL, XRAY } from "./look";
import { Rig } from "./rig";

export interface Quality {
  pixels: number;
  shadow: number;
}

/** Draws less, and returns how to undo that, or null if there's nothing left to cut. */
type Cut = () => (() => void) | null;
/** Seconds a picture may take without looking slow. */
const COMFORT = 0.022;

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
  /** Called when the camera is where it will be for this picture, with how much a pixel covers a metre away. */
  aimed: (camera: T.PerspectiveCamera, pixel: number) => void = () => {};
  lead: T.Object3D | null = null;
  span: [tail: number, head: number] = [0, 0];
  lamp = new T.PointLight(0xfff1d8, 0, 5);
  /** The browser may take the graphics context away, as phones do in the background, and give it back later. */
  onLost = () => {};
  onBack = () => {};
  private lost = false;
  frames = 0;
  private light: any;
  private haze = haze();
  private width = 0;
  private height = 0;
  private ratio = 1;
  private seen = false;
  private request = 0;
  private last = 0;
  /** Seconds between drawings and the share of them that came late, both smoothed, and how long it has been like this. */
  private mean = 1 / 60;
  private late = 0;
  private since = 0;
  private bearable = COMFORT;
  /** Ways to draw less. Each gives the way back, or null if there's no more to gain from it. */
  private cuts: Cut[] = [() => this.fewerPixels(), () => this.lessDetail(), () => this.both()];
  private turn = 0;
  /** The cut that was just made, until it's clear whether it helped, and how many in a row have not. */
  private tried: { mean: number; cut: Cut; undo: () => void } | null = null;
  /** The cut just given back, and how long a picture took with it. */
  private given: { mean: number; cut: Cut } | null = null;
  private useless = 0;
  /** The way back from each cut that helped, oldest first, and how many seconds without trouble it takes to try one. */
  private kept: { cut: Cut; undo: () => void }[] = [];
  private patience = 5;
  private dirty = true;

  constructor(
    private host: HTMLElement,
    private quality: Quality,
  ) {
    this.renderer = new T.WebGLRenderer({ canvas: this.canvas, antialias: true, alpha: false, stencil: true, powerPreference: "high-performance" });
    const r = this.renderer;
    r.outputColorSpace = T.SRGBColorSpace;
    r.toneMapping = T.ACESFilmicToneMapping;
    r.toneMappingExposure = USUAL;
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
   * If the device can't keep up, draw fewer pixels, coarser shapes or both, whichever turns out to help. A phone
   * saving its battery refreshes 30 times a second whatever is drawn. It gains from neither, so it gets both back.
   */
  private pace(gap: number) {
    if (!gap) return;
    // One long wait is a hitch. Several in a row are a machine that needs help.
    const share = Math.min(0.2, gap * 3);
    this.mean += (Math.min(gap, 0.25) - this.mean) * share;
    this.late += (Number(gap > this.bearable) - this.late) * share;
    this.since += gap;
    const { mean, tried, given } = this;
    if (this.since < 1) return;
    this.given = null;
    if (given && mean > COMFORT && mean > given.mean * 1.08) {
      // It was doing some good after all.
      const undo = given.cut();
      if (undo) this.kept.push({ cut: given.cut, undo });
      this.since = this.late = 0;
      return;
    }
    // It isn't missed, so the next one needn't wait longer.
    if (given && this.late < 0.6) this.patience /= 3;
    // What was slow while the page loaded isn't what this machine can do. Once pictures come clearly faster than
    // they did when nothing helped, everything is worth trying again.
    if (mean < Math.max(COMFORT * 0.9, this.bearable * 0.62)) this.bearable = COMFORT;
    if (!tried && this.late < 0.6) {
      // The trouble may have been the page loading. If it comes back, the next try waits longer.
      if (this.late > 0.3 || this.since < this.patience || !this.kept.length) return;
      const { cut, undo } = this.kept.shift()!;
      undo();
      this.given = { mean, cut };
      this.patience *= 3;
      this.since = 0;
      return;
    }
    this.tried = null;
    if (tried && mean > tried.mean * 0.92) {
      tried.undo();
      this.turn++;
      this.useless++;
    } else if (tried) {
      this.kept.push(tried);
      this.useless = 0;
    }
    if (this.late > 0.6)
      while (this.useless < this.cuts.length && !this.tried) {
        const cut = this.cuts[this.turn % this.cuts.length]!, undo = cut();
        if (undo) this.tried = { mean, cut, undo };
        else {
          this.turn++;
          this.useless++;
        }
      }
    if (!this.tried && this.useless) {
      this.bearable = Math.max(this.bearable, mean * 1.3);
      this.useless = 0;
    }
    this.since = this.late = 0;
  }
  /** Everything in full from here on, however long a picture takes. For photographs. */
  whole() {
    this.tried?.undo();
    this.tried = this.given = null;
    while (this.kept.length) this.kept.pop()!.undo();
    this.pace = () => {};
  }
  private fewerPixels() {
    const { quality } = this, was = quality.pixels;
    if (was <= 500_000) return null;
    const set = (pixels: number) => {
      quality.pixels = pixels;
      this.resize();
    };
    set(Math.min(was, this.width * this.height * this.ratio ** 2) * 0.72);
    // Cuts are undone in any order, so each undoes only its own share.
    const share = was / quality.pixels;
    return () => set(Math.round(quality.pixels * share));
  }
  private lessDetail() {
    if (lens.ease > 3) return null;
    lens.ease *= 1.6;
    return () => {
      lens.ease = Math.max(1, lens.ease / 1.6);
    };
  }
  /** For a machine short of both, where either alone helps too little to notice. */
  private both() {
    const pixels = this.fewerPixels(), detail = this.lessDetail();
    if (!pixels && !detail) return null;
    return () => {
      detail?.();
      pixels?.();
    };
  }
  private step(now: number, seconds: number) {
    if (!this.width || this.lost) return false;
    const more = this.tick(seconds, now);
    const { renderer: r, scene, rig, width: w, height: h } = this;
    rig.frame(now, w / h, (w - this.inset) / h);
    rig.camera.setViewOffset(w, h, this.inset / 2, 0, w, h);
    rig.camera.updateMatrixWorld();
    const { camera } = rig;
    lens.value = (Math.tan((camera.fov * Math.PI) / 360) / Math.tan((39 * Math.PI) / 360)) * lens.ease;
    this.aimed(camera, ((2 * Math.tan((camera.fov * Math.PI) / 360)) / (h * this.ratio)) * lens.ease);
    const focus = camera.position.clone();
    this.light("pass", this.lead?.position ?? focus, this.lead, this.dusk, this.lead ? nearest(camera, this.lead.position) : focus);
    footprint(...this.span);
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
      r.toneMappingExposure = USUAL * rig.light;
      r.render(scene, camera);
      r.toneMappingExposure = USUAL;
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
/** The exposure for sunlit ground. */
const USUAL = 1.08;
/** Shadows are sharp in a small area, so it follows what the camera is close to. */
function nearest(camera: T.Camera, fallback: T.Vector3) {
  const ahead = new T.Vector3(0, 0, -1).applyQuaternion(camera.quaternion);
  const drop = camera.position.y - fallback.y;
  const reach = ahead.y < -0.02 ? Math.min(90, drop / -ahead.y) : 40;
  return camera.position.clone().addScaledVector(ahead, Math.max(3, reach));
}
