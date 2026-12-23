/** The camera: named shots that follow the train, eased moves between them, and dragging around the subject. */
import * as T from "three";

export interface Shot {
  /** What the camera looks at, relative to the scene's origin. */
  target: T.Vector3;
  /** From the target to the camera, before any dragging. */
  offset: T.Vector3;
  fov: number;
  /** How far the lens is opened for a subject in shade, as a multiple of the usual exposure. */
  light?: number;
}
export type ShotOf = () => Shot;

const UP = new T.Vector3(0, 1, 0);
/** How far down and up the camera may tilt, in radians above level. */
const LOW = -0.12, HIGH = 1.45;
const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);
interface Polar {
  yaw: number;
  tilt: number;
  far: number;
}
const polar = (v: T.Vector3): Polar => {
  const far = v.length();
  return { yaw: Math.atan2(v.z, v.x), tilt: Math.asin(T.MathUtils.clamp(v.y / far, -1, 1)), far };
};
const nearest = (from: number, to: number) => to + Math.round((from - to) / (2 * Math.PI)) * 2 * Math.PI;

export class Rig {
  readonly camera = new T.PerspectiveCamera(39, 1.6, 0.3, 9000);
  /** Keeps the camera at `eye`, looking at `seen`, that many metres off the ground. Returns how much of the daylight gets to that, and whether walls are close. */
  keep: (eye: T.Vector3, seen: T.Vector3, room: number) => [day: number, close: boolean] = () => [1, false];
  private shot: ShotOf | null = null;
  private from: { target: T.Vector3; at: Polar; fov: number; light: number } | null = null;
  private last: { target: T.Vector3; at: Polar; fov: number; light: number } | null = null;
  /** The exposure now, as a multiple of the usual one. */
  light = 1;
  private began = 0;
  private length = 0;
  private drag = { yaw: 0, tilt: 0, zoom: 1 };
  private aim = { yaw: 0, tilt: 0, zoom: 1 };
  moving = false;

  /** Goes to a shot, over `seconds` if the camera is already somewhere. */
  go(shot: ShotOf, seconds = 1.6) {
    const { last, drag } = this;
    // It leaves from where the visitor has turned it to.
    this.from = last && seconds > 0 ? { target: last.target.clone(), at: { yaw: last.at.yaw + drag.yaw, tilt: T.MathUtils.clamp(last.at.tilt + drag.tilt, LOW, HIGH), far: last.at.far * drag.zoom }, fov: last.fov, light: last.light } : null;
    this.shot = shot;
    this.began = performance.now();
    this.length = seconds * 1000;
    this.drag = { yaw: 0, tilt: 0, zoom: 1 };
    this.aim = { yaw: 0, tilt: 0, zoom: 1 };
    this.moving = true;
  }
  /** Whether it's on its way between two shots. */
  get flying() {
    return !!this.from;
  }
  /** The scene's origin moved by `d`; keep the camera and any move in progress in step with it. */
  shift(d: T.Vector3) {
    this.camera.position.sub(d);
    this.from?.target.sub(d);
    this.last?.target.sub(d);
  }
  turn(yaw: number, tilt: number) {
    this.aim.yaw += yaw;
    this.aim.tilt += tilt;
    this.moving = true;
  }
  zoom(by: number) {
    this.aim.zoom = T.MathUtils.clamp(this.aim.zoom * by, 0.35, 4);
    this.moving = true;
  }
  /** `open` is the shape of the part of the window that isn't covered. */
  frame(now: number, aspect: number, open = aspect) {
    if (!this.shot) return;
    const { camera, drag, aim } = this;
    const settle = 0.22;
    const goal = this.shot();
    const to = polar(goal.offset);
    // Dragging past straight down or below the ground mustn't have to be undone before the view moves again.
    aim.tilt = T.MathUtils.clamp(aim.tilt, LOW - to.tilt, HIGH - to.tilt);
    drag.yaw += (aim.yaw - drag.yaw) * settle;
    drag.tilt += (aim.tilt - drag.tilt) * settle;
    drag.zoom += (aim.zoom - drag.zoom) * settle;
    const still = Math.abs(aim.yaw - drag.yaw) + Math.abs(aim.tilt - drag.tilt) + Math.abs(aim.zoom - drag.zoom) < 0.0006;
    // A narrow window steps back so the subject still fits across it.
    to.far *= Math.max(1, 1.3 / open);
    let target = goal.target, at = to, fov = goal.fov, light = goal.light ?? 1;
    const f = this.from ? Math.min(1, (now - this.began) / this.length) : 1;
    if (this.from && f < 1) {
      const k = ease(f), a = this.from.at;
      // On a long zoom the aim closes in as fast as the camera does, which keeps the subject in the picture all the way.
      const far = Math.exp(Math.log(a.far) + (Math.log(to.far) - Math.log(a.far)) * k), zooms = Math.min(1, Math.abs(Math.log(to.far / a.far)) / 1.5);
      const reach = zooms > 0 ? (far - a.far) / (to.far - a.far) : k;
      target = this.from.target.clone().lerp(goal.target, k + (reach - k) * zooms);
      const yaw = nearest(a.yaw, to.yaw);
      // Swing out a little on a long move, so the camera passes over the train and not through it.
      const gap = this.from.target.distanceTo(goal.target), lift = Math.sin(Math.PI * k) * Math.min(1, gap / 200);
      at = { yaw: a.yaw + (yaw - a.yaw) * k, tilt: a.tilt + (to.tilt - a.tilt) * k + lift * 0.25, far: far * (1 + lift * 0.9) };
      fov = this.from.fov + (goal.fov - this.from.fov) * k;
      light = this.from.light * (light / this.from.light) ** k;
    } else this.from = null;
    this.last = { target: target.clone(), at: { ...at }, fov, light };
    const tilt = T.MathUtils.clamp(at.tilt + drag.tilt, LOW, HIGH), far = at.far * drag.zoom, flat = Math.cos(tilt) * far;
    camera.position.set(target.x + Math.cos(at.yaw + drag.yaw) * flat, target.y + Math.sin(tilt) * far, target.z + Math.sin(at.yaw + drag.yaw) * flat);
    const [day, close] = this.keep(camera.position, target, Math.min(1.1, far * 0.2));
    // It opens up in the dark, though not all the way.
    this.light = light * Math.min(45, day ** -0.65);
    camera.up.copy(UP);
    camera.lookAt(target);
    camera.fov = fov;
    camera.aspect = aspect;
    camera.near = T.MathUtils.clamp(far * 0.03, 0.06, close ? 0.15 : 1.5);
    camera.far = 90000;
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    this.moving = !still || f < 1;
  }
}
