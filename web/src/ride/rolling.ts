/** Train poses on the national map. Batch whole moving pieces rather than the
 * thousands of individual fittings needed in the cutaway simulator. Model
 * placement stays in double precision, in the local frame of this ride. */
import * as T from "three/webgpu";
import { lettering, liveryOf } from "../../../tools/public_rail/locomotive.js";
import { serial, surfaces } from "../../../tools/public_rail/forge.js";
import { alignment } from "../stage/align";
import { REAL } from "../stage/look";
import { OVER } from "./skylight";
import type { VehicleSpec } from "./consist";
import type { Model, Piece } from "./model-pack";
import type { Route } from "./route";
import { headlamps } from "./lamps";

const one = new T.Vector3(1, 1, 1), axle = new T.Vector3(0, 0, 1);

function geometry(p: Piece, number?: number) {
  const g = new T.BufferGeometry();
  g.setAttribute("position", new T.BufferAttribute(p.position, 3));
  g.setAttribute("normal", new T.BufferAttribute(p.normal, 3));
  g.setAttribute("color", new T.BufferAttribute(p.color, 3));
  if (p.uv) {
    const n = (number ?? 0) % 64;
    const uv = p.texture === "serial" ?
      p.uv.map((v, i) => (i & 1) ? (v + 15 - Math.floor(n / 4)) / 16 : (v + n % 4) / 4) : p.uv;
    g.setAttribute("uv", new T.BufferAttribute(uv, 2));
  }
  g.setIndex(new T.BufferAttribute(p.index, 1));
  return g;
}

interface Vehicle {
  position: T.Vector3;
  quaternion: T.Quaternion;
  matrix: T.Matrix4;
  frame: [T.Matrix4, T.Matrix4];
  wheels: T.Matrix4[];
  lights: T.Mesh[];
  slots: T.InstancedMesh[];
  gear: T.InstancedMesh[];
  centres: number;
  station: number;
  spec: VehicleSpec;
}

export class Rolling {
  readonly bodies: Vehicle[] = [];
  readonly group = new T.Group();
  private readonly batches: T.InstancedMesh[] = [];
  private readonly owned = new Set<T.Material | T.Texture | T.BufferGeometry | T.InstancedMesh>();
  private readonly road = new T.MeshStandardMaterial({ vertexColors: true, roughness: .47, metalness: .17 });
  private readonly gear = new T.MeshStandardMaterial({ vertexColors: true, roughness: .68, metalness: .32 });
  private readonly glass = new T.MeshStandardMaterial({ color: 0x3b606e, roughness: .1, transparent: true, opacity: .56, depthWrite: false, side: T.DoubleSide });
  private readonly parts = new Map<string, T.InstancedMesh>();
  private readonly hub = new T.Vector3();
  private readonly heading = new T.Vector3();
  private readonly q = new T.Quaternion();
  private readonly r = new T.Quaternion();

  constructor(readonly route: Pick<Route, "at" | "heading" | "roll">, readonly order: VehicleSpec[], readonly models: Map<string, Model>, centres: number) {
    this.owned.add(this.road).add(this.gear).add(this.glass);
    const count = order.length;
    for (const [key, model] of models) {
      for (const part of model.parts) {
        if (part.texture) continue;
        const mesh = new T.InstancedMesh(geometry(part),
          part.name === "glass" ? this.glass : key === "running" ? this.gear : this.road,
          part.name.includes("wheel") ? 6 * count : count);
        mesh.instanceMatrix.setUsage(T.DynamicDrawUsage);
        mesh.name = `${key} ${part.name}`;
        mesh.frustumCulled = false;
        mesh.layers.set(REAL);
        if (part.name !== "glass") {
          mesh.layers.enable(OVER);
          mesh.castShadow = mesh.receiveShadow = true;
        }
        this.batches.push(mesh);
        this.parts.set(`${key}/${part.name}`, mesh);
        this.owned.add(mesh).add(mesh.geometry);
        this.group.add(mesh);
      }
    }
    const labels = new Map<Piece, T.MeshStandardMaterial>();
    for (const spec of order) {
      const engine = spec.unit !== null, id = engine ? spec.road : spec.model.family;
      const lights: T.Mesh[] = [];
      if (spec === order[0] && engine) {
        for (const lamp of headlamps(spec.length)) {
          this.group.add(lamp);
          this.owned.add(lamp.geometry).add(lamp.material as T.Material);
          lights.push(lamp);
        }
      }
      for (const sheet of models.get(id)!.parts) {
        if (!sheet.texture) continue;
        let paint = labels.get(sheet);
        if (!paint || sheet.texture === "road") {
          let map: T.Texture | null;
          if (sheet.texture === "road") {
            const number = String(liveryOf(id).first + spec.unit!);
            const m = lettering({ number, road: id, badge: id, model: "ET44AC" });
            map = m.map;
            // lettering() registers its material for the stage. Here nothing
            // on the stage owns it; this trip owns the picture alone.
            surfaces.delete(m);
            m.dispose();
          } else if (sheet.texture === "serial") {
            map = serial.map;
          } else {
            map = new T.TextureLoader().load(sheet.texture);
            map.colorSpace = T.SRGBColorSpace;
          }
          if (!map) throw Error(`Missing ${id} lettering texture`);
          if (sheet.texture !== "serial") this.owned.add(map);
          paint = new T.MeshStandardMaterial({ vertexColors: true, map, alphaTest: .33, roughness: .54,
            polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 });
          labels.set(sheet, paint);
          this.owned.add(paint);
        }
        const mesh = new T.Mesh(geometry(sheet, spec.car ?? 0), paint);
        this.owned.add(mesh.geometry);
        mesh.layers.set(REAL);
        mesh.matrixAutoUpdate = false;
        mesh.receiveShadow = true;
        this.group.add(mesh);
        lights.push(mesh);
      }
      const prefix = engine ? "engine" : "car";
      const gear = ["back0", "front0", "wheel0", "back1", "front1", "wheel1"].map((name) => this.parts.get(`running/${prefix}-${name}`)!);
      const slots = ["body0", "body1", "body2", "glass"].map((name) => this.parts.get(`${id}/${name}`)!);
      this.bodies.push({
        position: new T.Vector3(), quaternion: new T.Quaternion(), matrix: new T.Matrix4(),
        frame: [new T.Matrix4(), new T.Matrix4()], wheels: Array.from({ length: engine ? 6 : 4 }, () => new T.Matrix4()),
        centres: engine ? centres : spec.model.size.centers ?? spec.length * .74,
        spec, slots, lights, gear, station: 0,
      });
    }
  }

  /** The glass reflects the sky from outside. Looking out, the reflection
   * comes from the dim interior instead. Quality changes swap materials. */
  windshield(inside: boolean) {
    const glass = this.bodies[0]!.slots[3]!.material;
    if (!Array.isArray(glass)) glass.opacity = inside ? .11 : .56;
  }

  pose(p: { front: (i: number) => number }) {
    const { route } = this;
    for (let i = 0; i < this.bodies.length; i++) {
      const b = this.bodies[i]!, mid = p.front(i) - b.spec.length / 2, half = b.centres / 2;
      b.station = mid;
      const a = route.at(mid - half, this.hub), c = route.at(mid + half, this.heading);
      b.position.lerpVectors(a, c, .5);
      alignment(c.sub(a).normalize(), b.quaternion);
      b.quaternion.multiply(this.r.setFromAxisAngle(axleX, route.roll(mid)));
      b.matrix.compose(b.position, b.quaternion, one);
    }
  }

  show(camera: T.PerspectiveCamera, pixel: number, entered: number) {
    for (const m of this.batches) m.count = 0;
    const { route } = this;
    for (const [i, b] of this.bodies.entries()) {
      if (i >= entered) {
        for (const decal of b.lights) decal.visible = false;
        continue;
      }
      const d = camera.position.distanceTo(b.position);
      const projected = pixel * d;
      const shell = b.slots[projected < .09 ? 0 : projected < .6 ? 1 : 2]!;
      shell.setMatrixAt(shell.count++, b.matrix);
      const pane = b.slots[3];
      if (pane && projected < 1) pane.setMatrixAt(pane.count++, b.matrix);
      for (const decal of b.lights) {
        decal.visible = projected < .22;
        if (!decal.visible) continue;
        decal.matrix.copy(b.matrix);
        decal.matrixWorldNeedsUpdate = true;
      }
      const gear = this.models.get("running")!.gear[b.spec.unit !== null ? 0 : 1]!;
      const level = projected < .06 ? 0 : 3;
      const wheel = b.gear[level + 2]!;
      for (let k = 0; k < 2; k++) {
        const s = b.station + (k - .5) * b.centres;
        route.at(s, this.hub);
        alignment(route.heading(s, this.heading), this.q);
        this.q.multiply(this.r.setFromAxisAngle(axleX, route.roll(s)));
        const frame = b.frame[k]!.compose(this.hub, this.q, one);
        const truck = b.gear[level + k]!;
        truck.setMatrixAt(truck.count++, frame);
        this.r.setFromAxisAngle(axle, -s / gear.radius);
        for (let i = 0; i < gear.x.length; i++) {
          const m = b.wheels[k * gear.x.length + i]!;
          m.compose(this.hub.set(gear.x[i]!, gear.radius, 0), this.r, one).premultiply(frame);
          wheel.setMatrixAt(wheel.count++, m);
        }
      }
    }
    for (const mesh of this.batches) {
      mesh.visible = mesh.count > 0;
      if (mesh.visible) mesh.instanceMatrix.needsUpdate = true;
    }
  }

  dispose() {
    this.group.removeFromParent();
    for (const item of this.owned) item.dispose();
  }
}
const axleX = new T.Vector3(1, 0, 0);
