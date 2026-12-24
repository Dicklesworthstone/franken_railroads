/**
 * Browser half of ride_models.ts. Cast the *existing* road engines, car shells,
 * trucks and wheelsets once, in their own moving frames. No scene, track pose,
 * railroad activity or time is saved. Distances in the pack are millimetres.
 */
import * as T from "three";
import { MeshoptSimplifier } from "three/addons/libs/meshopt_simplifier.module.js";
import { stock, trucks } from "../../tools/public_rail/iron.js";
import { glass, glow, serial } from "../../tools/public_rail/forge.js";
import type { CarModel } from "../src/ride/consist";

type Piece = { name: string; vertices: number; indices: number; offset: number; texture?: string };
const pack = async (engine: any, road: string, car?: CarModel) => {
  await MeshoptSimplifier.ready;
  const parts: Piece[] = [], chunks: Uint8Array[] = [];
  let length = 0;
  const push = (a: ArrayBufferView) => {
    chunks.push(new Uint8Array(a.buffer, a.byteOffset, a.byteLength));
    length += a.byteLength;
  };
  const flatten = (root: T.Object3D, name: string) => {
    root.updateWorldMatrix(true, true);
    const inv = root.matrixWorld.clone().invert();
    const p: number[] = [], a: number[] = [], ix: number[] = [];
    const pt = new T.Vector3(), nor = new T.Vector3(), col = new T.Color();
    root.traverseVisible((mesh: any) => {
      if (!mesh.isMesh || mesh.material === glow) return;
      const m = mesh.material, g = mesh.geometry;
      if (!m.color || !g.attributes.normal) throw Error(`Unknown material on ${name}`);
      const mat = new T.Matrix4().multiplyMatrices(inv, mesh.matrixWorld);
      const normalMatrix = new T.Matrix3().getNormalMatrix(mat);
      const { position, normal, color, uv } = g.attributes;
      // Keep the actual lettering UVs. Road numbers are still drawn per unit,
      // and the car's individual serial is chosen at run time.
      const panel = m.map?.isCanvasTexture;
      const pane = m === glass, separate = panel || pane;
      const first = separate ? 0 : p.length / 3;
      const coords = separate ? [] as number[] : p;
      const attrs = separate ? [] as number[] : a;
      const corners = separate ? [] as number[] : ix;
      for (let i = 0; i < position.count; i++) {
        pt.fromBufferAttribute(position, i).applyMatrix4(mat);
        nor.fromBufferAttribute(normal, i).applyNormalMatrix(normalMatrix);
        col.copy(m.color);
        if (color && m.vertexColors) {
          col.r *= color.getX(i);
          col.g *= color.getY(i);
          col.b *= color.getZ(i);
        }
        if (m.map?.isDataTexture) {
          // The open hopper's heap of stone uses a repeating stone texture.
          const { width, height, data } = m.map.image;
          const f = (x: number) => x - Math.floor(x);
          const start = 4 * (Math.floor(f(uv.getY(i)) * height) * width + Math.floor(f(uv.getX(i)) * width));
          col.multiplyScalar((data[start] / 255) ** 2);
        }
        coords.push(pt.x, pt.y, pt.z);
        attrs.push(nor.x, nor.y, nor.z, col.r, col.g, col.b);
        if (panel) attrs.push(uv.getX(i), uv.getY(i));
      }
      const count = g.index?.count ?? position.count;
      const corner = (i: number) => first + (g.index ? g.index.getX(i) : i);
      const reverse = mat.determinant() < 0;
      for (let i = 0; i < count; i += 3) {
        corners.push(corner(i), corner(i + (reverse ? 2 : 1)), corner(i + (reverse ? 1 : 2)));
      }
      if (pane) write("glass", coords, attrs, corners);
      if (panel) {
        const texture = m.map === serial.map ? "serial" : road ? "road" : m.map.image.toDataURL("image/webp", 0.88);
        write("marks", coords, attrs, corners, texture);
      }
    });
    const positions = new Float32Array(p), look = new Float32Array(a), index = new Uint32Array(ix);
    if (!ix.length) throw Error(`Empty part ${name}`);
    // Absolute errors in metres. Keep every thin handrail near the eye. From
    // farther away drop pieces smaller than a pixel, with paint in the metric.
    const levels = name === "body" ? [0.005, 0.04, 0.2] : [0.008, 0.06];
    for (const [level, error] of levels.entries()) {
      const [kept] = MeshoptSimplifier.simplifyWithAttributes(index, positions, 3, look, 6,
        [0.004, 0.004, 0.004, 0.018, 0.018, 0.018], null, 0, error, ["ErrorAbsolute", "Prune", "Permissive"]);
      write(`${name}${level}`, p, a, kept.length ? kept : index);
    }
  };

  function write(name: string, p: number[], a: number[], kept: ArrayLike<number>, texture?: string) {
    const used = new Map<number, number>(), indices = new Uint32Array(kept.length);
    for (let i = 0; i < kept.length; i++) {
      const k = kept[i]!;
      if (!used.has(k)) used.set(k, used.size);
      indices[i] = used.get(k)!;
    }
    const n = used.size;
    const pos = new Int16Array(n * 3), normal = new Int8Array(n * 3), color = new Uint8Array(n * 3);
    const uv = texture ? new Uint16Array(n * 2) : null;
    const stride = uv ? 8 : 6;
    for (const [from, to] of used) {
      const j = from * stride;
      for (let k = 0; k < 3; k++) {
        const mm = Math.round(p[from * 3 + k]! * 1000);
        if (!Number.isFinite(mm) || Math.abs(mm) > 32767 || !Number.isFinite(a[j + k])) throw Error(`Bad coordinate in ${name}`);
        pos[to * 3 + k] = mm;
        normal[to * 3 + k] = Math.round(127 * a[j + k]!);
        color[to * 3 + k] = Math.round(255 * Math.sqrt(Math.min(1, Math.max(0, a[j + k + 3]!))));
      }
      if (uv) for (let k = 0; k < 2; k++) uv[to * 2 + k] = Math.round(65535 * a[j + 6 + k]!);
    }
    parts.push({ name, vertices: n, indices: kept.length, offset: length, texture });
    push(pos);
    push(normal);
    push(color);
    if (uv) push(uv);
    push(n < 65536 ? new Uint16Array(indices) : indices);
    if (length % 4) push(new Uint8Array(4 - length % 4));
  }

  const running = !road && !car, gear: { x: number[]; radius: number }[] = [];
  if (running) {
    for (const loco of [true, false]) {
      const g: any = new T.Group(), prefix = loco ? "engine" : "car";
      // Centers affect placement, never the geometry in the truck frame.
      trucks(g, engine, loco, 12);
      const wheels = g.trucks[0].wheels;
      gear.push({ x: wheels.map((w: any) => w.position.x), radius: wheels[0].radius });
      flatten(wheels[0], prefix + "-wheel");
      for (const truck of g.trucks) {
        for (const wheel of truck.wheels) wheel.visible = false;
        flatten(truck, prefix + (truck.center > 0 ? "-front" : "-back"));
      }
    }
  } else {
    const size = car ? { l: car.size.length, w: car.size.width, h: car.size.height } :
      { l: engine.pulling_m, w: engine.width_m, h: engine.height_m };
    flatten(stock(car, size, !car, 0, false, road || undefined), "body");
  }
  const header = new TextEncoder().encode(JSON.stringify({ road, family: car?.family, gear, parts }));
  const start = (header.length + 11) & ~3;
  const bytes = new Uint8Array(start + length);
  bytes.set([70, 82, 82, 49]); // FRR1
  new DataView(bytes.buffer).setUint32(4, header.length, true);
  bytes.set(header, 8);
  let offset = start;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.length;
  }
  let raw = "";
  for (let i = 0; i < bytes.length; i += 32768) raw += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return { data: btoa(raw), parts: parts.map((p) => [p.name, p.indices / 3]) };
};
Object.assign(window, { castRide: pack });
