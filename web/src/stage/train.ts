/**
 * The train, placed from solver output. Bodies, trucks, gears and springs are the simulator's models
 * (tools/public_rail/iron.js), posed the way its viewer poses them. Every part also has an x-ray twin
 * that shares its geometry and matrices and is coloured by what the solver says about it.
 */
import * as T from "three";
import suspension from "../../../tools/public_rail/suspension.js";
import { axleSection, gearbox, stock, suspensionKit, trucks } from "../../../tools/public_rail/iron.js";
import type { CarModel } from "./line";
import { PULL, REAL, STEEL, WARM, XRAY, beam, core, forceColour, ghost, heatColour } from "./look";
import type { Body } from "./types";
import { alignment, type World } from "./world";

export type Cutaway = "motor" | "wheel" | "pair" | null;
type Role = "shell" | "truck" | "wheel" | "jaw" | "brake" | "kit";
interface Leaf extends T.Mesh {
  role: Role;
  slot: number;
  /** Which powered axle or freight wheelset a wheel is, in the solver's order. */
  axle?: number;
  sectionTruck?: any;
}
interface Batch {
  /** Full detail near the camera, and a simplified copy of the same part further off. */
  near: { real: T.InstancedMesh; xray: T.InstancedMesh | null };
  far: { real: T.InstancedMesh; xray: T.InstancedMesh | null };
  parts: Leaf[];
}

/** Everything the train needs to know for one instant. Functions, so a run at any time step can answer. */
export interface Pose {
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
  /** Whether the readings stand above the train as columns. The scenes about one wheel or gear leave them out. */
  columns = true;
  private batches: Batch[] = [];
  private beams: T.InstancedMesh;
  private roof: T.Line;
  private tint = new T.Color();
  readonly length: number;
  /** Height of a column at full scale. A long train is seen from further off, so its columns are taller. */
  private tall: number;

  constructor(
    private world: World,
    readonly what: Consist,
    shadows: boolean,
    private detail: number,
  ) {
    const { order, model, engine, centers, gears, springs } = what;
    const leaves: Leaf[] = [];
    order.forEach((b, slot) => {
      const loco = b.unit !== null;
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
      const body: any = stock(model, size, loco, b.unit ?? slot);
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
      for (const jaw of g.jaws) tag(jaw, "jaw");
      tag(g.brakeRig?.rod, "brake");
      tag(g.brakeRig?.lever, "brake");
      tag(body, "shell");
      for (const bogie of g.trucks) {
        for (const wheel of bogie.wheels) {
          tag(wheel, "wheel", wheel.axle ?? wheel.freightAxle);
          tag(wheel.shoe, "brake");
        }
        for (const kit of [bogie.section, bogie.leftSection, bogie.bearings, bogie.drive]) tag(kit, "kit");
        tag(bogie, "truck");
        bogie.traverse((o: any) => (o.sectionTruck = bogie));
      }
      g.traverse((o: any) => o.isMesh && leaves.push(o));
      this.bodies.push(g);
    });
    this.length = order.at(-1)!.offset + order.at(-1)!.length;
    this.tall = 24 * Math.max(1, Math.min(2.6, this.length / 420));

    const sets = new Map<string, Leaf[]>();
    for (const leaf of leaves) {
      const key = `${leaf.geometry.id}-${(leaf.material as T.Material).id}-${(leaf as any).sectionSide ?? 0}-${leaf.role}`;
      if (!sets.has(key)) sets.set(key, []);
      sets.get(key)!.push(leaf);
    }
    const mesh = (parts: Leaf[], geometry: T.BufferGeometry, close: boolean) => {
      const material = parts[0]!.material as any;
      const real = new T.InstancedMesh(geometry, material, parts.length);
      real.castShadow = shadows && close && parts[0]!.castShadow;
      real.receiveShadow = shadows;
      real.instanceMatrix.setUsage(T.DynamicDrawUsage);
      real.layers.set(REAL);
      real.frustumCulled = false;
      let xray: T.InstancedMesh | null = null;
      const role = parts[0]!.role;
      // Lamps, lettering and glass are paint; only solid parts are in the x-ray.
      if (!material.map && !material.transparent && material.type !== "MeshBasicMaterial") {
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
      return { real, xray };
    };
    for (const parts of sets.values()) {
      const { geometry, role } = parts[0]!;
      this.batches.push({ parts, near: mesh(parts, geometry, true), far: mesh(parts, coarse(geometry, role === "shell" ? 0.11 : 0.085), false) });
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

  pose(p: Pose, eye: T.Vector3) {
    for (const g of this.bodies) this.park(g, p);
    this.couple();
    for (const g of this.bodies) g.updateMatrixWorld(true);
    this.upload(p, eye);
    this.light(p);
  }

  private park(g: any, p: Pose) {
    const x = p.front(g.slot), l = g.length, half = g.trucks[1].center;
    const nose = this.rail(x - l / 2 + half), tail = this.rail(x - l / 2 - half);
    g.position.copy(nose).lerp(tail, 0.5);
    alignment(nose.sub(tail).normalize(), g.quaternion);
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
        }
        const turned = wheel.axle != null ? p.spin(g.unit * 6 + wheel.axle) : p.roll(4 * g.car + wheel.freightAxle);
        wheel.rotation.z = -(turned ?? s / wheel.radius);
      }
      // Open up the leading truck: the sideframe goes, and the gears or springs behind it appear.
      const lead = bogie.center > 0;
      const cut = lead && ((chosen === "wheel" && g.car === 0) || (chosen && chosen !== "wheel" && g.unit === 0)) ? chosen : null;
      const first = bogie.wheels.find((w: any) => w.axle === 0);
      bogie.section?.show(cut === "pair" ? first : null);
      bogie.leftSection?.show(cut === "pair" ? first : null);
      bogie.bearings?.show(cut === "pair" ? first : null);
      bogie.drive?.show(cut === "motor" ? first : null, p.drive);
      for (const w of bogie.wheels) for (const o of w.children) o.visible = cut === "motor" ? w !== first : cut === "pair" ? w === first : true;
      for (const o of bogie.children) if (o.isMesh) o.visible = !cut;
    }
  }

  /** Meets each pair of couplers halfway between the vehicles and turns their shanks to suit. */
  private couple() {
    const face = (g: any, sign: number) => V((sign * g.length) / 2, 0.894, 0).applyQuaternion(g.quaternion).add(g.position);
    for (let j = 1; j < this.bodies.length; j++) {
      const a = this.bodies[j - 1], b = this.bodies[j];
      const point = face(a, -1).lerp(face(b, 1), 0.5);
      for (const [g, sign, k] of [[a, -1, 0], [b, 1, 1]] as const) {
        const jaw = g.jaws[k];
        jaw.position.copy(point).sub(g.position).applyQuaternion(g.quaternion.clone().invert());
        const shaft = jaw.position.clone().sub(V(sign * (g.length / 2 - 0.46), 0.894, 0)).normalize();
        jaw.quaternion.setFromUnitVectors(V(sign, 0, 0), shaft);
        if (sign < 0) jaw.rotateY(Math.PI);
      }
    }
  }

  private upload(p: Pose, eye: T.Vector3) {
    const close = this.bodies.map((g) => Math.max(0, eye.distanceTo(g.position) - g.length / 2) < this.detail);
    // With both rails in view, only the open truck is drawn, so nothing stands in front of it.
    const alone = this.cutaway === "pair" ? this.bodies[0].trucks.find((t: any) => t.center > 0) : null;
    const c = this.tint;
    for (const { near, far, parts } of this.batches) {
      let some = 0, rest = 0;
      for (const part of parts) {
        if (!part.visible || (alone && part.sectionTruck !== alone)) continue;
        const detailed = close[part.slot]!, { real, xray } = detailed ? near : far, n = detailed ? some++ : rest++;
        real.setMatrixAt(n, part.matrixWorld);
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
      for (const [{ real, xray }, n] of [[near, some], [far, rest]] as const) {
        real.count = n;
        real.visible = n > 0;
        if (n) real.instanceMatrix.needsUpdate = true;
        if (!xray) continue;
        xray.count = n;
        xray.visible = n > 0;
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
    for (const { near, far } of this.batches)
      for (const { real, xray } of [near, far]) {
        real.dispose();
        xray?.dispose();
      }
    this.beams.geometry.dispose();
    this.beams.dispose();
    this.roof.geometry.dispose();
    (this.roof.material as T.Material).dispose();
  }
}
const low = new WeakMap<T.BufferGeometry, T.BufferGeometry>();
/**
 * A stand-in for seeing a part from far away: points within the same small cube become one, and
 * triangles that collapse are dropped. Made once per part and shared by every train.
 */
function coarse(g: T.BufferGeometry, cell: number) {
  const made = low.get(g);
  if (made) return made;
  const { position: p, normal: m, color: c, uv } = g.attributes as Record<string, T.BufferAttribute>;
  const index = g.index!.array, cells = new Map<string, number>();
  const sums: number[][] = [], to = new Uint32Array(p!.count);
  for (let i = 0; i < p!.count; i++) {
    const key = `${Math.round(p!.getX(i) / cell)},${Math.round(p!.getY(i) / cell)},${Math.round(p!.getZ(i) / cell)}`;
    let k = cells.get(key);
    if (k === undefined) {
      cells.set(key, (k = sums.length));
      sums.push([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, uv ? uv.getX(i) : 0, uv ? uv.getY(i) : 0]);
    }
    to[i] = k;
    const s = sums[k]!;
    s[0]!++;
    [p!.getX(i), p!.getY(i), p!.getZ(i), m!.getX(i), m!.getY(i), m!.getZ(i), c ? c.getX(i) : 1, c ? c.getY(i) : 1, c ? c.getZ(i) : 1].forEach((v, j) => (s[j + 1]! += v));
  }
  const kept: number[] = [], seen = new Set<string>();
  for (let i = 0; i < index.length; i += 3) {
    const a = to[index[i]!]!, b = to[index[i + 1]!]!, d = to[index[i + 2]!]!;
    if (a === b || b === d || a === d) continue;
    const key = a < b && a < d ? `${a},${b},${d}` : b < d ? `${b},${d},${a}` : `${d},${a},${b}`;
    if (seen.has(key)) continue;
    seen.add(key);
    kept.push(a, b, d);
  }
  const out = new T.BufferGeometry();
  const column = (from: number, size: number) => new T.Float32BufferAttribute(sums.flatMap((s) => Array.from({ length: size }, (_, j) => s[from + j]! / (from < 10 ? s[0]! : 1))), size);
  out.setAttribute("position", column(1, 3));
  out.setAttribute("normal", column(4, 3));
  out.setAttribute("color", column(7, 3));
  out.setAttribute("uv", column(10, 2));
  out.setIndex(kept);
  low.set(g, out);
  return out;
}
const HOT = new T.Color();
const ROOF = 6;
