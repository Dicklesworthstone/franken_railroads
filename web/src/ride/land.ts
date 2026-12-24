/** Continuous, graded ground under the moving train. Only the selected
 * corridor's verified local grids and its optional detail tiles are read. */
import * as T from "three/webgpu";
import { abs, float, max, mix, normalWorld, positionWorld, smoothstep, texture, uv, vec3, vertexColor } from "three/tsl";
import { oxidation } from "../../../tools/public_rail/forge.js";
import type { Route } from "./route";
import { skyOpen } from "./skylight";
import type { RideTiles } from "./tiles";
import { Aerial } from "./aerial";
import { aggregate, shoulder } from "./paint";
import { TRACK_CENTRES } from "./track";
import { Woodland } from "./woodland";
import { tileXY } from "./geo";
import { bridgeGaps, heightAt, intervals, LineIndex } from "./terrain-mesh";

function ground(atlas: Aerial["texture"], wood: Woodland) {
  const m = new T.MeshStandardNodeMaterial();
  const p = positionWorld.xz;
  const broad = texture(oxidation, p.mul(.00045)).rgb, mid = texture(oxidation, p.mul(.026)).rgb;
  const fine = texture(aggregate, p.mul(.123)).rgb, grains = texture(oxidation, p.mul(.22)).rgb;
  const photo = texture(atlas, uv());
  // Keep missing photograph pixels transparent. Fade the outermost border as
  // well, otherwise the sampler stretches its last row out to the horizon.
  const delta = abs(uv().sub(.5));
  const blend = float(1).sub(smoothstep(.43, .495, max(delta.x, delta.y))).mul(photo.a);
  // The photos set the large shapes and actual ground colour. Vary the
  // material between pixels as well, especially at glancing angles.
  const patch = texture(oxidation, p.yx.mul(.0037)).rgb;
  const grain = float(.53).add(mid.r.mul(.55)).add(fine.r.mul(.16)).add(grains.g.mul(.33));
  const variation = mix(vec3(.68, .76, .66), vec3(1.27, 1.21, 1.14),
    smoothstep(.29, .73, patch.r.mul(.65).add(mid.g.mul(.35))));
  const tint = mix(vec3(.41, .53, .49), vec3(1.23, 1.12, .93), smoothstep(.22, .77, broad.r));
  const base = vertexColor().rgb.mul(tint);
  const colour = mix(base, photo.rgb.mul(1.18).add(vec3(.022, .024, .016)), blend);
  const rock = vec3(.26, .235, .21).mul(float(.26).add(mid.r.mul(.65)).add(fine.b.mul(.38)).add(patch.b.mul(.42)));
  const cliff = float(1).sub(smoothstep(.57, .91, normalWorld.y.add(mid.r.sub(.5).mul(.23))));
  const natural = mix(colour.mul(grain), rock, cliff.mul(.72)).mul(variation);
  const edge = smoothstep(.09, .86, vertexColor().a.add(grains.r.sub(.5).mul(.54)));
  m.colorNode = mix(natural, shoulder, edge).mul(wood.shade.gain).mul(wood.grove.gain);
  m.roughnessNode = float(.97);
  m.aoNode = skyOpen;
  return m;
}

/** Limited palette for a missing orthoimage. No synthetic displacement:
 * all slopes and silhouettes are from the elevation field. */
function groundColour(lon: number, lat: number, h: number) {
  const dry = Math.min(1, Math.max(0, (-lon - 99) / 6)) * Math.min(1, Math.max(0, (46 - lat) / 6));
  const rock = Math.min(1, Math.max(0, (h - 1900) / 900));
  const pine = Math.min(1, Math.max(0, (h - 1100) / 700)) * (1 - rock);
  return new T.Color(.105 + dry * .16 + rock * .08, .135 + dry * .052 + rock * .03, .064 + dry * .032 + rock * .07)
    .lerp(new T.Color(.065, .092, .07), pine);
}

export class Land {
  readonly group = new T.Group();
  private mesh?: T.Mesh;
  private field = new Float32Array();
  private wood = new Woodland();
  private axis = intervals(true);
  private x = Infinity;
  private z = Infinity;
  private refine = false;
  private material: T.MeshStandardNodeMaterial;
  private photo: Aerial;
  private lines: LineIndex;
  private frame = 0;
  private builtRevision = -1;
  private dirty = true;
  private min = Infinity;
  private max = -Infinity;
  private gaps = 0;

  constructor(
    private route: Route,
    private tiles: RideTiles,
    private carve: (natural: number, s: number, d: number, step: number) => number,
    private reflect: (c: T.Color) => void,
    private tracks: (s: number) => number,
  ) {
    this.photo = new Aerial(route, tiles);
    this.material = ground(this.photo.texture, this.wood);
    this.lines = new LineIndex(route.x, route.z);
    this.group.add(this.wood.group);
  }

  update(eye: T.Vector3) {
    const [lon, lat] = this.route.lonLat(eye.x, eye.z);
    const before = this.photo.version;
    const shift = this.photo.update(lon, lat, this.frame > 0);
    if (before !== this.photo.version) this.reflect(this.photo.colour() ??
      groundColour(lon, lat, this.route.origin.height));
    this.frame++;
    if (this.frame === 6) {
      this.refine = true;
      this.axis = intervals(false);
      this.dirty = true;
    }
    const rebuild = shift || this.dirty || Math.max(Math.abs(eye.x - this.x), Math.abs(eye.z - this.z)) >= 160;
    if (rebuild) {
      this.x = Math.round(eye.x / 128) * 128;
      this.z = Math.round(eye.z / 128) * 128;
      this.dirty = false;
      this.build();
    }
    this.wood.update(eye, (x, z) => this.heightAt(x, z), rebuild || before !== this.photo.version,
      this.lines, (x, z) => this.route.lonLat(x, z), (lon, lat) => this.photo.sample(lon, lat),
      this.route.origin.height, this.tracks);
  }

  refit() { this.dirty = true; }

  dispose() {
    this.group.removeFromParent();
    this.mesh?.geometry.dispose();
    this.material.dispose();
    this.photo.texture.dispose();
    this.wood.dispose();
  }

  private build() {
    const r = this.route, axis = this.axis, n = axis.length;
    const positions = new Float32Array(3 * n * n), colours = new Float32Array(4 * n * n);
    const uv = new Float32Array(2 * n * n);
    const indices = new Uint32Array((n - 1) ** 2 * 6);
    const base = r.origin.height, tint = groundColour(r.origin.lon, r.origin.lat, base);
    const h = this.field = new Float32Array(n * n);
    this.min = Infinity;
    this.max = -Infinity;
    this.gaps = 0;
    let next = 0;
    for (let j = 0; j < n; j++) {
      const z = this.z + axis[j]!;
      for (let i = 0; i < n; i++) {
        const x = this.x + axis[i]!, k = j * n + i;
        const [lon, lat] = r.lonLat(x, z), [u, v] = tileXY(lon, lat, 0);
        const local = r.relief.fine.sample(u, v);
        let y = Number.isFinite(local) ? local : r.heights.at(lon, lat);
        if (!Number.isFinite(y)) y = r.relief.background(u, v);
        if (Number.isFinite(y)) {
          this.min = Math.min(this.min, y);
          this.max = Math.max(this.max, y);
          y -= base;
        } else this.gaps++;
        h[k] = y;
        positions[3 * k] = axis[i]!;
        positions[3 * k + 2] = axis[j]!;
        const hue = .88 + .09 * Math.sin(.004 * x + .011 * z) + .07 * Math.sin(.016 * x - .003 * z);
        colours[k * 4] = tint.r * hue;
        colours[k * 4 + 1] = tint.g * hue;
        colours[k * 4 + 2] = tint.b * hue;
        const coords = this.photo.uv(u, v);
        uv[2 * k] = coords[0];
        uv[2 * k + 1] = coords[1];
        if (j + 1 < n && i + 1 < n) {
          indices[next++] = k;
          indices[next++] = k + n;
          indices[next++] = k + 1;
          indices[next++] = k + 1;
          indices[next++] = k + n;
          indices[next++] = k + n + 1;
        }
      }
    }
    if (this.gaps) bridgeGaps(axis, h);
    const step = axis.map((v, i) => Math.abs(v - axis[i + (v > 0 ? -1 : 1)]!));
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
      const k = j * n + i;
      const rail = this.lines.nearest(this.x + axis[i]!, this.z + axis[j]!);
      if (rail) {
        h[k] = this.carve(h[k]!, rail.s, rail.d, Math.max(step[i]!, step[j]!));
        // Distance outwards from the two outer track centres.
        const width = (Math.min(4, this.tracks(rail.s)) - 1) * TRACK_CENTRES;
        const d = Math.max(rail.d, -width - rail.d);
        colours[k * 4 + 3] = Math.min(1, Math.max(0, (8 - d) / 4));
      }
      positions[3 * k + 1] = h[k]!;
    }
    const geometry = new T.BufferGeometry();
    geometry.setAttribute("position", new T.BufferAttribute(positions, 3));
    geometry.setAttribute("color", new T.BufferAttribute(colours, 4));
    geometry.setAttribute("uv", new T.BufferAttribute(uv, 2));
    geometry.setIndex(new T.BufferAttribute(indices, 1));
    geometry.computeVertexNormals();
    // The terrain meets the horizontal shoulder between grid vertices. Fade
    // the normal with the same weight as the surface at that joint.
    const normal = geometry.getAttribute("normal");
    for (let k = 0; k < h.length; k++) {
      const a = colours[k * 4 + 3]!;
      if (a) normal.setXYZ(k, normal.getX(k) * (1 - a), normal.getY(k) * (1 - a) + a, normal.getZ(k) * (1 - a));
    }
    if (!this.mesh) {
      this.mesh = new T.Mesh(geometry, this.material);
      this.mesh.name = "Terrain and graded formation";
      this.mesh.receiveShadow = true;
      this.group.add(this.mesh);
    } else {
      this.mesh.geometry.dispose();
      this.mesh.geometry = geometry;
    }
    this.mesh.position.set(this.x, 0, this.z);
    this.builtRevision = r.relief.revision;
  }

  heightAt(x: number, z: number) {
    return this.mesh ? heightAt(this.axis, this.field, x - this.x, z - this.z) : NaN;
  }
  tint(x: number, z: number): [number, number, number] | null {
    const col = this.photo.sample(...this.route.lonLat(x, z));
    return col && [(col[0] / 255) ** 2, (col[1] / 255) ** 2, (col[2] / 255) ** 2];
  }
  imagery(x: number, z: number) {
    return this.photo.coverage(...this.route.lonLat(x, z));
  }
  summary() {
    const { elevation, imagery } = this.route.relief;
    // Inspect the visible geometry so a stale or hidden mesh cannot count
    // as a refined surface just because the elevation requests finished.
    const geometry = this.group.visible && this.mesh?.visible ? this.mesh.geometry : undefined;
    const positions = geometry?.getAttribute("position");
    const vertices = positions?.count ?? 0;
    const middle = (vertices - 1) / 2;
    const spacing = positions && vertices > 1 ? positions.getX(middle + 1) - positions.getX(middle) : null;
    const triangles = (geometry?.getIndex()?.count ?? 0) / 3;
    const ready = vertices === this.field.length && spacing === 2 && triangles > 0 && this.refine && !this.dirty &&
      this.builtRevision === this.route.relief.revision && this.photo.applied;
    return {
      spacing, triangles, vertices,
      why: ready ? "" : "fitting ground",
      building: !ready || elevation.count.pending + imagery.count.pending > 0,
      gaps: this.gaps, bounds: [this.min, this.max], vegetation: this.wood.summary(),
      elevation: elevation.count, imagery: imagery.count,
    };
  }
}
