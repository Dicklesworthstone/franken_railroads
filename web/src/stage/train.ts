/**
 * The train, placed from solver output. Bodies, trucks, gears and springs are the simulator's models
 * (tools/public_rail/iron.js), posed the way its viewer poses them. Every part also has an x-ray twin
 * that shares its geometry and matrices and is coloured by what the solver says about it.
 */
import * as T from "three";
import { MeshoptSimplifier } from "three/addons/libs/meshopt_simplifier.module.js";
import { SLACK, mate } from "../../../tools/public_rail/couplers.js";
import { lens } from "../../../tools/public_rail/flora.js";
import { unite } from "../../../tools/public_rail/lines.js";
import suspension from "../../../tools/public_rail/suspension.js";
import { axleSection, gearbox, stock, suspensionKit, trucks } from "../../../tools/public_rail/iron.js";
import type { CarModel } from "./line";
import { PULL, REAL, STEEL, WARM, XRAY, beam, core, forceColour, ghost, heatColour } from "./look";
import type { Body } from "./types";
import { alignment } from "./align";
import type { World } from "./world";

export type Cutaway = "motor" | "wheel" | "pair" | null;
type Role = "shell" | "truck" | "wheel" | "jaw" | "brake" | "kit";
interface Leaf extends T.Mesh {
  role: Role;
  slot: number;
  /** Which powered axle or freight wheelset a wheel is, in the solver's order. */
  axle?: number;
  /** Its place in its batch, which picks the number painted on it and where it's dirty. */
  own: number;
  sectionTruck?: any;
  /** What stands in the way of the gears, or the gears themselves, on the truck that can be opened up. */
  opens?: "cover" | "inside";
}
/** Copies of one part at one level of detail, and how many of them are in the picture. */
interface Copies {
  real: T.InstancedMesh;
  xray: T.InstancedMesh | null;
  count: number;
}
interface Batch {
  /** Full detail first, then one for each of `COARSER`. Parts too small to matter at a level have none. */
  levels: (Copies | null)[];
  parts: Leaf[];
}
/** How far a surface may be from its true place, in metres, at each level of detail after the full one. */
const COARSER = [0.004, 0.015, 0.06, 0.2];

/** Everything the train needs to know for one instant. Functions, so a run at any time step can answer. */
export interface Pose {
  /** Free play in each pair of couplers, in metres. */
  slack: number;
  /** Station of the front of a vehicle, in metres along the rail. */
  front(slot: number): number;
  /** Rotation of a powered axle, or of a freight wheelset. */
  spin(axle: number): number | null;
  roll(wheelset: number): number | null;
  /** Brake piston travel, metres, by car. */
  stroke(car: number): number;
  /** Locomotive body and wheel motion, when the trial solves the suspension. */
  ride?: any;
  drive?: { angle_rad: number; drive: { rotor_rad: number; pinion_rad: number } };
  force?(link: number): number;
  /** 0 to 1, by car. */
  heat?(car: number): number;
  slip?(axle: number): number;
}
export interface Consist {
  order: Body[];
  model: CarModel;
  engine: any;
  centers: number;
  pitch: number;
  /** Gears and springs are only built when the trial solves them. */
  gears?: number;
  springs?: boolean;
}
const V = (x = 0, y = 0, z = 0) => new T.Vector3(x, y, z);
const FULL_FORCE = 1_000_000;

export class Train {
  readonly group = new T.Group();
  readonly bodies: any[] = [];
  cutaway: Cutaway = null;
  /** Opened up in the x-ray only. In daylight the truck is whole. */
  whole = false;
  /** Whether the readings stand above the train as columns. The scenes about one wheel or gear leave them out. */
  columns = true;
  /** Whether the stage draws the gears' teeth in the x-ray itself, coloured by their stress. */
  stressed = false;
  /** Whether it draws the motor's rollers in the x-ray itself, coloured by their load. */
  borne = false;
  private batches: Batch[] = [];
  private now: Pose | null = null;
  /** The hoses and cables between units that work together. */
  private lines: { added: T.Object3D[]; follow(): void; dispose(): void }[] = [];
  private beams: T.InstancedMesh;
  private roof: T.Line;
  private tint = new T.Color();
  readonly length: number;
  /** Height of a column at full scale. A long train is seen from further off, so its columns are taller. */
  private tall: number;

  constructor(
    private world: Pick<World, "at" | "heading" | "base"> & { roll?(s: number): number },
    readonly what: Consist,
    shadows: boolean,
    private detail: number,
  ) {
    const { order, engine, centers, gears, springs } = what;
    const leaves: Leaf[] = [];
    order.forEach((b, slot) => {
      const loco = b.unit !== null;
      // A mixed train names each car's own model; the stage's trains are all one.
      const model = b.model ?? what.model;
      const size = loco ? { l: engine.pulling_m, w: engine.width_m, h: engine.height_m } : { l: model.size.length, w: model.size.width, h: model.size.height };
      const g: any = new T.Group();
      trucks(g, engine, loco, loco ? centers : model.size.centers ?? size.l * 0.74);
      if (b.unit === 0)
        for (const bogie of g.trucks) {
          if (springs) {
            bogie.section = suspensionKit();
            bogie.leftSection = suspensionKit(-1);
            bogie.bearings = axleSection(gears);
            bogie.add(bogie.section, bogie.leftSection, bogie.bearings);
          }
          if (gears !== undefined) {
            bogie.drive = gearbox(gears, engine);
            bogie.add(bogie.drive);
          }
        }
      const body: any = b.road ? stock(model, size, loco, b.unit ?? slot, false, b.road) : stock(model, size, loco, b.unit ?? slot);
      g.shell = body;
      g.jaws = body.jaws;
      g.brakeRig = body.brakeRig;
      g.add(body);
      Object.assign(g, { slot, unit: b.unit, car: b.car, offset: b.offset, length: b.length });
      const tag = (root: T.Object3D | undefined, role: Role, axle?: number) =>
        root?.traverse((o: any) => {
          if (!o.isMesh || o.role) return;
          o.role = role;
          o.slot = slot;
          o.axle = axle;
        });
      const ahead = this.bodies[slot - 1];
      if (loco && ahead?.unit != null) {
        const line = unite(ahead, g);
        this.lines.push(line);
        for (const root of line.added) root.traverse((o: any) => o.isMesh && (Object.assign(o, { role: "brake", slot: slot - 1 }), leaves.push(o)));
      }
      tag(body.lines, "brake");
      for (const jaw of g.jaws) tag(jaw, "jaw");
      for (const part of g.brakeRig?.parts ?? []) tag(part, "brake");
      tag(body, "shell");
      for (const bogie of g.trucks) {
        for (const part of bogie.rigging?.parts ?? []) tag(part, "brake");
        for (const wheel of bogie.wheels) {
          tag(wheel, "wheel", wheel.axle ?? wheel.freightAxle);
          tag(wheel.shoe, "brake");
        }
        for (const kit of [bogie.section, bogie.leftSection, bogie.bearings, bogie.drive]) tag(kit, "kit");
        tag(bogie, "truck");
        bogie.traverse((o: any) => (o.sectionTruck = bogie));
        if (bogie.drive && bogie.center > 0) {
          const first = bogie.wheels.find((w: any) => w.axle === 0);
          bogie.drive.traverse((o: any) => (o.opens = "inside"));
          for (const o of [...first.children, ...bogie.frame.filter((o: any) => o.side >= 1 || o.drives === first)]) o.traverse((m: any) => (m.opens = "cover"));
        }
      }
      g.traverse((o: any) => o.isMesh && leaves.push(o));
      this.bodies.push(g);
    });
    this.length = order.at(-1)!.offset + order.at(-1)!.length;
    this.tall = 24 * Math.max(1, Math.min(2.6, this.length / 420));

    const sets = new Map<string, Leaf[]>();
    for (const leaf of leaves) {
      const key = `${leaf.geometry.id}-${(leaf.material as T.Material).id}-${(leaf as any).sectionSide ?? 0}-${leaf.role}-${leaf.opens ?? ""}`;
      if (!sets.has(key)) sets.set(key, []);
      leaf.own = sets.get(key)!.push(leaf) - 1;
    }
    const mesh = (parts: Leaf[], geometry: T.BufferGeometry): Copies => {
      const material = parts[0]!.material as any;
      const real = new T.InstancedMesh(geometry, material, parts.length);
      real.castShadow = shadows && parts[0]!.castShadow;
      real.receiveShadow = shadows;
      real.instanceMatrix.setUsage(T.DynamicDrawUsage);
      real.layers.set(REAL);
      real.frustumCulled = false;
      // Only the parts at this level of detail are drawn, so each says which one it is.
      if (material.userData.own) real.instanceColor = new T.InstancedBufferAttribute(new Float32Array(parts.length * 3), 3).setUsage(T.DynamicDrawUsage);
      let xray: T.InstancedMesh | null = null;
      const role = parts[0]!.role;
      // Lamps, lettering and glass are paint; only solid parts are in the x-ray.
      if ((!material.map || material.userData.solid) && !material.transparent && material.type !== "MeshBasicMaterial") {
        const look = role === "shell" ? ghost.shell : role === "truck" ? ghost.truck : role === "kit" ? material : core;
        xray = new T.InstancedMesh(geometry, look, parts.length);
        xray.instanceMatrix = real.instanceMatrix;
        if (role !== "kit" && role !== "truck") {
          for (let i = 0; i < parts.length; i++) xray.setColorAt(i, STEEL);
          xray.instanceColor!.setUsage(T.DynamicDrawUsage);
        }
        xray.layers.set(XRAY);
        xray.frustumCulled = false;
        this.group.add(xray);
      }
      this.group.add(real);
      return { real, xray, count: 0 };
    };
    for (const parts of sets.values()) {
      const { geometry } = parts[0]!;
      const levels: Batch["levels"] = [mesh(parts, geometry)];
      let last = Infinity;
      for (const error of COARSER) {
        const g = thin(geometry, error), n = g.index!.count;
        // A level that saves little isn't worth its own drawing.
        if (!n) levels.push(null);
        else if (n > last * 0.7) levels.push(levels.at(-1)!);
        else {
          levels.push(mesh(parts, g));
          last = n;
        }
      }
      this.batches.push({ parts, levels });
    }
    const plane = new T.PlaneGeometry();
    plane.translate(0, 0.5, 0);
    this.beams = new T.InstancedMesh(plane, beam, order.length);
    for (let i = 0; i < order.length; i++) this.beams.setColorAt(i, STEEL);
    this.beams.layers.set(XRAY);
    this.beams.frustumCulled = false;
    this.beams.renderOrder = 4;
    const roof = new T.BufferGeometry();
    roof.setAttribute("position", new T.BufferAttribute(new Float32Array(order.length * 6), 3));
    roof.setAttribute("color", new T.BufferAttribute(new Float32Array(order.length * 6), 3));
    this.roof = new T.Line(roof, new T.LineBasicMaterial({ vertexColors: true, transparent: true, blending: T.AdditiveBlending, depthWrite: false }));
    this.roof.layers.set(XRAY);
    this.roof.frustumCulled = false;
    this.group.add(this.beams, this.roof);
  }

  /** Railhead under a station, relative to the scene's moving origin. */
  private rail(s: number) {
    return this.world.at(s).sub(this.world.base);
  }

  /** Puts every part where it is at one instant. `show` then draws it. */
  pose(p: Pose) {
    for (const g of this.bodies) this.park(g, p);
    this.couple(p);
    for (const line of this.lines) line.follow();
    for (const g of this.bodies) g.updateMatrixWorld(true);
    this.now = p;
    this.light(p);
  }

  private park(g: any, p: Pose) {
    const x = p.front(g.slot), l = g.length, half = g.trucks[1].center;
    const nose = this.rail(x - l / 2 + half), tail = this.rail(x - l / 2 - half);
    g.position.copy(nose).lerp(tail, 0.5);
    alignment(nose.sub(tail).normalize(), g.quaternion);
    // On a banked curve the body leans with the track, about the line between the rails.
    const roll = this.world.roll?.(x - l / 2) ?? 0;
    if (roll) g.rotateX(roll);
    const ride = g.unit === 0 ? p.ride : undefined;
    if (ride) {
      g.shell.position.y = ride.deck_m;
      g.shell.rotation.z = ride.pitch_rad;
      g.shell.rotation.x = -(ride.roll?.deck_rad ?? 0);
    }
    const stroke = g.car === null ? 0 : p.stroke(g.car);
    g.brakeRig?.setStroke(stroke);
    const back = g.quaternion.clone().invert();
    const chosen = g.unit === 0 || g.car === 0 ? this.cutaway : null;
    for (const bogie of g.trucks) {
      const s = x - l / 2 + bogie.center;
      bogie.position.copy(this.rail(s)).sub(g.position).applyQuaternion(back);
      bogie.quaternion.copy(back).multiply(alignment(this.world.heading(s)));
      if (roll) bogie.rotateX(this.world.roll!(s));
      if (ride) {
        const t = bogie.center > 0 ? 0 : 1;
        bogie.position.y += ride.truck_m[t];
        bogie.rotateZ(ride.truck_rad[t]);
        if (ride.roll) bogie.rotateX(-ride.roll.truck_rad[t]);
      }
      for (const wheel of bogie.wheels) {
        wheel.setStroke?.(stroke);
        if (ride) {
          wheel.position.y = wheel.radius - suspension.travel(ride, wheel.axle, this.what.pitch);
          if (ride.roll) wheel.rotation.x = ride.roll.truck_rad[Math.floor(wheel.axle / 3)] - ride.roll.wheel_rad[wheel.axle];
          wheel.boxes?.forEach((box: any, k: number) => box.settle(suspension.travel(ride, wheel.axle, this.what.pitch, k ? 1 : -1)));
        }
        const turned = wheel.axle != null ? p.spin(g.unit * 6 + wheel.axle) : p.roll(4 * g.car + wheel.freightAxle);
        wheel.rotation.z = -(turned ?? s / wheel.radius);
      }
      // Open up the leading truck: the near sideframe goes, and the gears or springs behind it appear.
      const lead = bogie.center > 0;
      const cut = lead && ((chosen === "wheel" && g.car === 0) || (chosen && chosen !== "wheel" && g.unit === 0)) ? chosen : null;
      const first = bogie.wheels.find((w: any) => w.axle === 0);
      bogie.section?.show(cut === "pair" ? first : null);
      bogie.leftSection?.show(cut === "pair" ? first : null);
      bogie.bearings?.show(cut === "pair" ? first : null);
      bogie.drive?.show(cut === "motor" ? first : null, p.drive);
      const open = cut === "motor" && !this.whole;
      for (const w of bogie.wheels) for (const o of w.children) o.visible = open ? w !== first : cut === "pair" ? w === first : true;
      for (const o of bogie.frame) o.visible = !cut || (cut === "motor" && !open) || (cut !== "pair" && o.side < 1 && !(open && o.drives === first));
    }
  }

  /**
   * Joins each pair of couplers. Pulling, the knuckles bear on each other's faces. Pushing, they have closed
   * up by the slack and the noses bear in the heads.
   */
  private couple(p: Pose) {
    for (let j = 1; j < this.bodies.length; j++) {
      const a = this.bodies[j - 1], b = this.bodies[j];
      // How far apart the vehicles are, beyond the middle of the slack. The rest is the draft gears' stroke.
      const apart = p.front(a.slot) - a.length - p.front(b.slot);
      mate(a, b, Math.min(p.slack, SLACK, Math.max(0, p.slack / 2 - apart)) / 2);
    }
  }

  /**
   * Hands the graphics card what the camera sees: vehicles in the picture, each only as detailed as its pixels
   * can show. `pixel` is how much a pixel covers a metre away. Vehicles nearby stay, as their shadows may be in it.
   */
  show(camera: T.PerspectiveCamera, pixel: number) {
    const p = this.now;
    if (!p) return;
    const eye = camera.position, view = new T.Frustum().setFromProjectionMatrix(new T.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)), ball = new T.Sphere();
    const away = this.bodies.map((g) => Math.max(0, eye.distanceTo(g.position) - g.length / 2)), nearest = Math.min(...away);
    const level = this.bodies.map((g, i) => {
      const far = away[i]!;
      // The lead engine and the nearest vehicle are what a picture is of, so they stay whole on a slow machine.
      // `pixel` already has `lens.ease` in it.
      const kept = !i || far === nearest ? lens.ease : 1;
      // Every triangle, as long as the pixels are fine enough to show what the next level leaves out.
      if (far < kept * Math.min(this.detail / lens.ease, (2 * COARSER[0]!) / pixel)) return 0;
      ball.center.copy(g.position).y += 2.5;
      // Its shadow may be in the picture when it isn't.
      ball.radius = g.length / 2 + 12;
      if (!view.intersectsSphere(ball)) return -1;
      let k = 1;
      while (k < COARSER.length && COARSER[k]! < pixel * far) k++;
      return k;
    });
    // With both rails in view, only the open truck is drawn, so nothing stands in front of it.
    const alone = this.cutaway === "pair" ? this.bodies[0].trucks.find((t: any) => t.center > 0) : null;
    const c = this.tint;
    for (const { levels, parts } of this.batches) {
      for (const copies of levels) if (copies) copies.count = 0;
      for (const part of parts) {
        const copies = levels[level[part.slot]!];
        if (!copies || !part.visible || (alone && part.sectionTruck !== alone)) continue;
        const { real, xray } = copies, n = copies.count++;
        real.setMatrixAt(n, part.matrixWorld);
        real.instanceColor?.setX(n, part.own);
        if (xray?.instanceColor) {
          const g = this.bodies[part.slot];
          if (part.role === "jaw") {
            const link = part.slot - (g.jaws[1] === part.parent || g.jaws[1] === part ? 1 : 0);
            if (p.force && link >= 0 && link < this.bodies.length - 1) forceColour(p.force(link), FULL_FORCE, c);
            else c.copy(STEEL).multiplyScalar(0.5);
          } else if (part.role === "wheel") {
            const slip = g.unit !== null && p.slip ? Math.min(1, Math.abs(p.slip(g.unit * 6 + part.axle!)) / 0.7) : 0;
            c.copy(STEEL).multiplyScalar(0.75 * (1 - slip)).add(HOT.copy(WARM).multiplyScalar(1.4 * slip));
          } else if (part.role === "brake") heatColour(p.heat && g.car !== null ? p.heat(g.car) : 0, c);
          else {
            const h = p.heat && g.car !== null ? p.heat(g.car) : 0;
            c.setRGB(1, 1, 1).lerp(HOT.setRGB(3.6, 1.05, 0.38), h);
            if (g.unit !== null) c.setRGB(1.7, 1.25, 1.05);
          }
          xray.setColorAt(n, c);
        }
      }
      const only = this.whole && this.cutaway === "motor" ? parts[0]!.opens : undefined;
      for (const copies of new Set(levels)) {
        if (!copies) continue;
        const { real, xray, count: n } = copies;
        real.count = n;
        real.visible = n > 0 && only !== "inside";
        if (n) real.instanceMatrix.needsUpdate = true;
        if (n && real.instanceColor) real.instanceColor.needsUpdate = true;
        if (!xray) continue;
        xray.count = n;
        xray.visible = n > 0 && only !== "cover" && !(this.stressed && (parts[0] as any).toothed) && !(this.borne && (parts[0] as any).rolling);
        if (n && xray.instanceColor) xray.instanceColor.needsUpdate = true;
      }
    }
  }

  /** Force above each coupler, or brake pressure above each car. */
  private light(p: Pose) {
    const m = new T.Matrix4(), q = new T.Quaternion(), size = V(), c = this.tint;
    const ends = this.roof.geometry.attributes.position as T.BufferAttribute, shade = this.roof.geometry.attributes.color as T.BufferAttribute;
    let n = 0;
    this.bodies.forEach((g: any, k: number) => {
      const next = this.bodies[k + 1];
      let at: T.Vector3 | null = null, tall = 0, wide = g.length * 0.86;
      if (p.force && next) {
        const f = p.force(k);
        at = V(-g.length / 2, ROOF, 0).applyQuaternion(g.quaternion).add(g.position);
        q.copy(g.quaternion).slerp(next.quaternion, 0.5);
        tall = (Math.abs(f) / FULL_FORCE) * this.tall;
        wide = Math.min(g.length, next.length) * 0.84;
        forceColour(f, FULL_FORCE, c);
      } else if (p.heat && g.car !== null) {
        const h = p.heat(g.car);
        at = V(0, ROOF, 0).applyQuaternion(g.quaternion).add(g.position);
        q.copy(g.quaternion);
        tall = h * this.tall * 0.7;
        heatColour(h, c);
      }
      if (at) {
        this.beams.setMatrixAt(n, m.compose(at, q, size.set(wide, Math.max(0.05, tall), 1)));
        this.beams.setColorAt(n++, c);
      }
      for (const [i, sign] of [[2 * k, 1], [2 * k + 1, -1]] as const) {
        const e = V((sign * g.length) / 2, ROOF, 0).applyQuaternion(g.quaternion).add(g.position);
        ends.setXYZ(i, e.x, e.y, e.z);
        const f = p.force ? 0.34 : 0.22;
        shade.setXYZ(i, PULL.r * f, PULL.g * f, PULL.b * f);
      }
    });
    this.beams.count = n;
    this.beams.visible = n > 0 && this.columns;
    this.roof.visible = this.beams.visible;
    this.beams.instanceMatrix.needsUpdate = true;
    this.beams.instanceColor!.needsUpdate = true;
    ends.needsUpdate = shade.needsUpdate = true;
  }
  /** The top of the column above a coupler, for a label. */
  top(link: number, force: number) {
    const g = this.bodies[link];
    return V(-g.length / 2, ROOF + (Math.abs(force) / FULL_FORCE) * this.tall + 0.6, 0).applyQuaternion(g.quaternion).add(g.position);
  }

  dispose() {
    this.group.removeFromParent();
    for (const line of this.lines) line.dispose();
    for (const { levels } of this.batches)
      for (const copies of new Set(levels)) {
        copies?.real.dispose();
        copies?.xray?.dispose();
      }
    this.beams.geometry.dispose();
    this.beams.dispose();
    this.roof.geometry.dispose();
    (this.roof.material as T.Material).dispose();
  }
}
const low = new Map<number, WeakMap<T.BufferGeometry, T.BufferGeometry>>(COARSER.map((error) => [error, new WeakMap()]));
/** Where thin() may find a part's thinned corners already worked out, and leave ones it worked out (kits.ts). */
export const thinStore: { get: ((g: T.BufferGeometry, error: number) => Uint32Array | undefined) | null; put: ((g: T.BufferGeometry, error: number, index: Uint32Array) => void) | null } = { get: null, put: null };
/** Resolves once parts can be thinned for seeing from far away. */
export const thinner: Promise<void> = MeshoptSimplifier.ready;
/**
 * A part for seeing from far away: as few of its own corners as keep every surface within `error` metres of
 * where it was. Made once per part and shared by every train.
 */
function thin(g: T.BufferGeometry, error: number) {
  // The hoses change shape as the train moves, and there are few of them.
  if (g.userData.flexes) return g;
  const made = low.get(error)!;
  let out = made.get(g);
  if (out) return out;
  const n = g.attributes.position!.count;
  let index = thinStore.get?.(g, error);
  if (!index) {
    const { position: p, normal: m, color: c } = g.attributes as Record<string, T.BufferAttribute>;
    const at = new Float32Array(n * 3), look = new Float32Array(n * 6).fill(1);
    for (let i = 0; i < n; i++)
      for (let k = 0; k < 3; k++) {
        at[i * 3 + k] = p!.getComponent(i, k);
        look[i * 6 + k] = m!.getComponent(i, k);
        if (c) look[i * 6 + 3 + k] = c.getComponent(i, k);
      }
    [index] = MeshoptSimplifier.simplifyWithAttributes(new Uint32Array(g.index!.array), at, 3, look, 6, Array(6).fill(0.02), null, 0, error, ["ErrorAbsolute", "Prune", "Permissive"]);
    thinStore.put?.(g, error, index);
  }
  out = new T.BufferGeometry();
  Object.assign(out.attributes, g.attributes);
  out.setIndex(new T.BufferAttribute(n > 65535 ? index : new Uint16Array(index), 1));
  made.set(g, out);
  return out;
}
const HOT = new T.Color();
const ROOF = 6;
