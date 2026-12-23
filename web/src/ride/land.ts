/**
 * The real ground around the train, out to the horizon: square patches in a quadtree, finest by the camera
 * (8 m between heights, 2 m photo pixels) and coarser further off (128 m, 38 m pixels). Each patch takes its
 * heights from the elevation tiles and its colour from the aerial photos, and is cut down or left where the
 * line's formation is, so the graded line (track.ts) lies on it.
 */
import * as T from "three/webgpu";
import { float, mix, positionWorld, smoothstep, texture, uv, vec3, normalWorld, max, nodeObject, NodeUpdateType } from "three/tsl";
import { oxidation } from "../../../tools/public_rail/forge.js";
import type { Route } from "./route";
import { giveWay, skyOpen } from "./skylight";
import { Heights, photoPatch, type RideTiles } from "./tiles";
import type { Coverage } from "./profile";

const ROOT = 8192, SMALLEST = 512, GRID = 64, RADIUS = 24_000, SPLIT = 1.45;
/** Patches built at once: each mostly waits on its tiles, which have their own queues. */
const BUILDS = 6;
const HEIGHT_ZOOM: Record<number, number> = { 512: 14, 1024: 14, 2048: 13, 4096: 12, 8192: 11 };
const PHOTO_ZOOM: Record<number, number> = { 512: 16, 1024: 15, 2048: 14, 4096: 13, 8192: 12 };
const PHOTO_SIZE: Record<number, number> = { 512: 512, 1024: 512, 2048: 384, 4096: 384, 8192: 384 };

interface Cell {
  key: string;
  x: number;
  z: number;
  size: number;
  mesh: T.Mesh | null;
  state: "new" | "building" | "ready" | "failed";
  seen: number;
}

/** Ground colour where no photo is: a dry grassland brown, so a missing tile isn't a hole. */
const BARE = new T.Color(0.32, 0.29, 0.22);

/** Filtering for every photo, and for the stand-in: the shared node's sampler may be made from either. */
function filtered(t: T.Texture) {
  t.colorSpace = T.SRGBColorSpace;
  t.anisotropy = 8;
  t.wrapS = t.wrapT = T.ClampToEdgeWrapping;
  t.magFilter = T.LinearFilter;
  t.minFilter = T.LinearMipmapLinearFilter;
  t.needsUpdate = true;
  return t;
}

/** A white pixel, the photo node's value until it is drawn for a patch. */
const BLANK = filtered(new T.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1));

/**
 * One material for every patch with a photo and one for those without. Each patch's photo is handed to the
 * shared texture node as that patch is drawn. A material of its own per patch would be a node graph of its own,
 * which three keys by its nodes' ids and so compiles again: some 12 ms a patch, as hitches while the ground loads.
 */
let shared: { photo: any; bare: any } | null = null;
/**
 * The shared photo node, given the photo of each patch as it is drawn. (A texture node's own `onObjectUpdate` does
 * not hold: its setup sets its update type back to none.)
 */
class PatchPhoto extends (T as any).Node {
  constructor(private readonly photo: any) {
    super("vec4");
    this.updateType = NodeUpdateType.OBJECT;
  }
  update(frame: any) {
    this.photo.value = frame.object?.userData.photo ?? BLANK;
  }
  setup() {
    return this.photo;
  }
}
function groundMaterial(map: T.Texture | null) {
  shared ??= {
    photo: ground(nodeObject(new PatchPhoto(texture(BLANK, uv())) as any)),
    bare: ground(null),
  };
  return map ? shared.photo : shared.bare;
}

function ground(photoNode: any) {
  const m: any = new T.MeshStandardNodeMaterial();
  const p = positionWorld;
  // The photo, with finer grain than its pixels so the ground under the camera isn't a smear.
  const broad = texture(oxidation, p.xz.mul(0.021)).rgb, mid = texture(oxidation, p.xz.mul(0.37)).rgb, fine = texture(oxidation, p.xz.mul(2.9)).rgb;
  // An absent neighbor has transparent texels. Do not paint a missing aerial tile black.
  const bare = vec3(BARE.r, BARE.g, BARE.b);
  const photo = photoNode ? mix(bare, photoNode.rgb, photoNode.a) : bare;
  const grain = float(0.8).add(mid.r.mul(0.28)).add(fine.g.mul(0.16)).mul(float(0.94).add(broad.r.mul(0.12)));
  // Steep ground shows rock and bare soil whatever the photo says.
  const steep = smoothstep(0.86, 0.62, normalWorld.y);
  const rock = vec3(0.38, 0.35, 0.31).mul(float(0.7).add(mid.b.mul(0.5)));
  m.colorNode = mix(photo.mul(grain), rock, steep.mul(0.7)).add(giveWay);
  m.roughnessNode = float(0.96);
  m.aoNode = skyOpen;
  return m;
}

export class Land {
  readonly group = new T.Group();
  private cells = new Map<string, Cell>();
  /** Fine patches near the eye not drawn yet, as of the last update. */
  pendingNear = Infinity;
  pendingWhy: string[] = [];
  private heights = new Map<number, Heights>();
  private building = 0;
  private frame = 0;
  /** Route stations every 4 m in 64 m buckets, to find the line near a point of ground. */
  private near = new Map<string, number[]>();

  constructor(
    private route: Route,
    private tiles: RideTiles,
    /** The made ground at a point near the line, or null where it is far from it. */
    private carve: (x: number, z: number, natural: number, s: number, d: number) => number | null,
  ) {
    for (let s = 0; s <= route.length; s += 4) {
      const p = route.at(s), key = `${Math.floor(p.x / 64)},${Math.floor(p.z / 64)}`;
      let b = this.near.get(key);
      if (!b) this.near.set(key, (b = []));
      b.push(s);
    }
  }

  private heightsAt(zoom: number) {
    let h = this.heights.get(zoom);
    if (!h) this.heights.set(zoom, (h = zoom === this.route.heights.z ? this.route.heights : new Heights(this.tiles.heights, zoom)));
    return h;
  }

  /** The station of the line nearest a point, and the signed distance across it (+ to the right), within 64 m. */
  private nearest(x: number, z: number) {
    const bx = Math.floor(x / 64), bz = Math.floor(z / 64);
    let best = Infinity, bestS = -1;
    for (let i = -1; i <= 1; i++)
      for (let j = -1; j <= 1; j++) {
        const b = this.near.get(`${bx + i},${bz + j}`);
        if (!b) continue;
        for (const s of b) {
          const xs = this.route.x[Math.round(s)]!, zs = this.route.z[Math.round(s)]!;
          const d = (x - xs) ** 2 + (z - zs) ** 2;
          if (d < best) {
            best = d;
            bestS = s;
          }
        }
      }
    if (bestS < 0) return null;
    // Refine to the metre, then measure across.
    let s = bestS;
    for (const step of [2, 1, 0.5]) {
      const a = this.route.at(s - step), b = this.route.at(s + step), c = this.route.at(s);
      const da = (x - a.x) ** 2 + (z - a.z) ** 2, db = (x - b.x) ** 2 + (z - b.z) ** 2, dc = (x - c.x) ** 2 + (z - c.z) ** 2;
      if (da < dc && da <= db) s -= step;
      else if (db < dc) s += step;
    }
    const p = this.route.at(s), h = this.route.heading(s);
    const across = (x - p.x) * -h.z + (z - p.z) * h.x;
    return { s, d: across };
  }

  /** Builds, shows and drops patches for an eye at `eye`. A few builds at a time. */
  update(eye: T.Vector3) {
    this.frame++;
    // Wanted patches and their rank: big ones first (so nothing is a hole), then the nearest for their size. The
    // four quarters of a patch share its rank, so they are built together and can take its place together.
    const show = new Set<Cell>(), wanted = new Map<Cell, number>();
    const rank = (x: number, z: number, size: number) => Math.hypot(eye.x - (x + size / 2), eye.z - (z + size / 2)) / size;
    const visit = (x: number, z: number, size: number): boolean => {
      const c = this.cell(x, z, size);
      const dx = Math.max(Math.abs(eye.x - (x + size / 2)) - size / 2, 0), dz = Math.max(Math.abs(eye.z - (z + size / 2)) - size / 2, 0);
      const far = Math.hypot(dx, dz, Math.max(0, Math.abs(eye.y) - 200));
      if (size > SMALLEST && far < SPLIT * size) {
        const half = size / 2;
        const kids = [this.cell(x, z, half), this.cell(x + half, z, half), this.cell(x, z + half, half), this.cell(x + half, z + half, half)];
        const r = rank(x, z, size) + 0.5;
        for (const k of kids) wanted.set(k, r);
        // Until all four finer patches are ready, this one stands in for them.
        if (kids.every((k) => k.state === "ready" || k.state === "failed")) {
          let all = true;
          for (const [i, k] of kids.entries()) all = visit(k.x, k.z, k.size) && all, void i;
          if (all) return true;
        }
      }
      if (!wanted.has(c)) wanted.set(c, rank(x, z, size));
      if (c.state === "ready") {
        show.add(c);
        return true;
      }
      return c.state === "failed";
    };
    const r0x = Math.floor((eye.x - RADIUS) / ROOT), r1x = Math.floor((eye.x + RADIUS) / ROOT);
    const r0z = Math.floor((eye.z - RADIUS) / ROOT), r1z = Math.floor((eye.z + RADIUS) / ROOT);
    for (let i = r0x; i <= r1x; i++) for (let j = r0z; j <= r1z; j++) visit(i * ROOT, j * ROOT, ROOT);
    for (const c of wanted.keys()) c.seen = this.frame;
    // Fine patches within a kilometre of the eye still to come.
    let pending = 0;
    this.pendingWhy = [];
    for (const c of wanted.keys())
      if (c.size <= 1024 && c.state !== "ready" && c.state !== "failed" && rank(c.x, c.z, c.size) * c.size < 1000) {
        pending++;
        this.pendingWhy.push(c.size + ":" + c.state + ":" + Math.round(rank(c.x, c.z, c.size) * c.size));
      }
    // Finer ones are only asked for once their parents are in, so also wait for the finest under the eye itself.
    let under = Infinity;
    for (const c of show) if (eye.x >= c.x && eye.x < c.x + c.size && eye.z >= c.z && eye.z < c.z + c.size) under = Math.min(under, c.size);
    this.pendingNear = pending + (under <= SMALLEST ? 0 : 1);
    if (under > SMALLEST) this.pendingWhy.push("under:" + under);
    const next = [...wanted].filter(([c]) => c.state === "new").sort((a, b) => a[1] - b[1]);
    for (const [c, r] of next) {
      if (this.building >= BUILDS) break;
      this.want(c, r);
    }
    for (const c of this.cells.values()) {
      if (!c.mesh) continue;
      const on = show.has(c);
      c.mesh.visible = on;
      if (on) c.seen = this.frame;
    }
    // Drop patches unseen for a while, finest first, once there are many.
    if (this.cells.size > 260) {
      const old = [...this.cells.values()].filter((c) => c.state === "ready" && this.frame - c.seen > 600).sort((a, b) => a.seen - b.seen);
      for (const c of old.slice(0, this.cells.size - 220)) this.drop(c);
    }
  }

  private cell(x: number, z: number, size: number) {
    const key = `${size}:${x}:${z}`;
    let c = this.cells.get(key);
    if (!c) this.cells.set(key, (c = { key, x, z, size, mesh: null, state: "new", seen: 0 }));
    return c;
  }

  private want(c: Cell, rank: number) {
    c.state = "building";
    this.building++;
    this.build(c, rank)
      .then((mesh) => {
        if (this.cells.get(c.key) !== c || this.tiles.signal.aborted) {
          this.disposeMesh(mesh);
          return;
        }
        c.mesh = mesh;
        mesh.visible = false;
        this.group.add(mesh);
        c.state = "ready";
      })
      .catch((e) => {
        if (this.tiles.signal.aborted || this.cells.get(c.key) !== c) return;
        console.warn("ground patch", c.key, e);
        c.state = "failed";
      })
      .finally(() => this.building--);
  }

  private drop(c: Cell) {
    if (c.mesh) this.disposeMesh(c.mesh);
    this.cells.delete(c.key);
  }

  private disposeMesh(mesh: T.Mesh) {
    this.group.remove(mesh);
    mesh.geometry.dispose();
    // The material belongs to every patch. Each cropped texture has just one owner.
    const photo = mesh.userData.photo;
    photo?.dispose();
    photo?.image?.close();
  }

  refit() {
    for (const c of this.cells.values()) this.drop(c);
  }

  /** Coverage at the present train, from meshes actually drawn. A cached light probe
   * or a photo from the other end of the line does not supply this patch. */
  imagery(x: number, z: number): Coverage {
    const [lon, lat] = this.route.lonLat(x, z);
    for (const c of this.cells.values()) {
      if (!c.mesh?.visible || x < c.x || z < c.z || x >= c.x + c.size || z >= c.z + c.size) continue;
      const info = c.mesh.userData;
      if (!info.photoDone) return "loading";
      if (!info.covers?.(lon, lat)) return "unavailable";
      return info.complete ? "available" : "partial";
    }
    return this.tiles.photos.count.pending || this.building ? "loading" : "unavailable";
  }

  private async build(c: Cell, rank: number) {
    const r = this.route, n = GRID, step = c.size / n;
    // Longitude and latitude at the corners; across one patch they are bilinear to well under a metre.
    const corners = [r.lonLat(c.x, c.z), r.lonLat(c.x + c.size, c.z), r.lonLat(c.x, c.z + c.size), r.lonLat(c.x + c.size, c.z + c.size)];
    const ll = (u: number, v: number): [number, number] => {
      const a = corners[0]!, b = corners[1]!, d = corners[2]!, e = corners[3]!;
      return [(a[0] * (1 - u) + b[0] * u) * (1 - v) + (d[0] * (1 - u) + e[0] * u) * v, (a[1] * (1 - u) + b[1] * u) * (1 - v) + (d[1] * (1 - u) + e[1] * u) * v];
    };
    const lons = corners.map((p) => p[0]), lats = corners.map((p) => p[1]);
    const pad = (2 * step) / 111_000;
    const w = Math.min(...lons) - pad * 1.4, e = Math.max(...lons) + pad * 1.4, s = Math.min(...lats) - pad, nn = Math.max(...lats) + pad;
    const heights = this.heightsAt(HEIGHT_ZOOM[c.size]!);
    await heights.cover(w, s, e, nn, rank);
    this.tiles.signal.throwIfAborted();
    if (this.cells.get(c.key) !== c) throw Error("Superseded terrain patch");

    // Heights on the grid, with one more row and column all round for the normals.
    const side = n + 3, h = new Float32Array(side * side);
    const base = r.origin.height;
    for (let j = 0; j < side; j++)
      for (let i = 0; i < side; i++) {
        const u = (i - 1) / n, v = (j - 1) / n, [lon, lat] = ll(u, v);
        let y = heights.at(lon, lat);
        if (!Number.isFinite(y)) y = base;
        y -= base;
        const x = c.x + u * c.size, z = c.z + v * c.size;
        // Near the line, the ground is cut and filled to its formation.
        if (c.size <= 2048) {
          const at = this.nearest(x, z);
          if (at) {
            const made = this.carve(x, z, y, at.s, at.d);
            if (made !== null) y = made;
          }
        }
        h[j * side + i] = y;
      }
    const verts = (n + 1) * (n + 1), edge = 4 * n;
    const pos = new Float32Array((verts + edge) * 3), nor = new Float32Array((verts + edge) * 3), uvs = new Float32Array((verts + edge) * 2);
    const cx = c.x + c.size / 2, cz = c.z + c.size / 2;
    for (let j = 0; j <= n; j++)
      for (let i = 0; i <= n; i++) {
        const k = j * (n + 1) + i, y = h[(j + 1) * side + i + 1]!;
        pos.set([c.x + i * step - cx, y, c.z + j * step - cz], k * 3);
        const dx = (h[(j + 1) * side + i + 2]! - h[(j + 1) * side + i]!) / (2 * step), dz = (h[(j + 2) * side + i + 1]! - h[j * side + i + 1]!) / (2 * step);
        const len = Math.hypot(dx, 1, dz);
        nor.set([-dx / len, 1 / len, -dz / len], k * 3);
        uvs.set([i / n, j / n], k * 2);
      }
    // A skirt hangs from every edge, so a coarser neighbour's slightly different edge leaves no gap.
    const drop = 3 + c.size * 0.012;
    const ring: number[] = [];
    for (let i = 0; i < n; i++) ring.push(i);
    for (let j = 0; j < n; j++) ring.push(j * (n + 1) + n);
    for (let i = n; i > 0; i--) ring.push(n * (n + 1) + i);
    for (let j = n; j > 0; j--) ring.push(j * (n + 1));
    ring.forEach((k, q) => {
      const o = verts + q;
      pos.set([pos[k * 3]!, pos[k * 3 + 1]! - drop, pos[k * 3 + 2]!], o * 3);
      nor.set([nor[k * 3]!, nor[k * 3 + 1]!, nor[k * 3 + 2]!], o * 3);
      uvs.set([uvs[k * 2]!, uvs[k * 2 + 1]!], o * 2);
    });
    const index: number[] = [];
    for (let j = 0; j < n; j++)
      for (let i = 0; i < n; i++) {
        const a = j * (n + 1) + i, b = a + 1, d = a + n + 1, f = d + 1;
        index.push(a, d, b, b, d, f);
      }
    for (let q = 0; q < ring.length; q++) {
      const a = ring[q]!, b = ring[(q + 1) % ring.length]!, a2 = verts + q, b2 = verts + ((q + 1) % ring.length);
      index.push(a, b, a2, b, b2, a2, a, a2, b, b, a2, b2);
    }
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.BufferAttribute(pos, 3));
    g.setAttribute("normal", new T.BufferAttribute(nor, 3));
    g.setAttribute("uv", new T.BufferAttribute(uvs, 2));
    g.setIndex(verts + edge > 65535 ? new T.Uint32BufferAttribute(index, 1) : new T.Uint16BufferAttribute(index, 1));
    g.computeBoundingSphere();

    const mesh = new T.Mesh(g, groundMaterial(null));
    // The photo service must not delay relief or the next level of detail.
    void photoPatch(this.tiles.photos, w, s, e, nn, PHOTO_ZOOM[c.size]!, rank).then((photo) => {
      if (this.tiles.signal.aborted || this.cells.get(c.key) !== c) return;
      mesh.userData.photoDone = true;
      if (!photo.canvas) return;
      mesh.userData.covers = photo.covers;
      mesh.userData.complete = photo.loaded === photo.total;
      // Only the part of the photo the patch covers, at most PHOTO_SIZE square.
      const us = [0, 1].flatMap((u) => [0, 1].map((v) => photo.uv(...ll(u, v))));
      const u0 = Math.max(0, Math.min(...us.map((p) => p[0])) - 0.01), u1 = Math.min(1, Math.max(...us.map((p) => p[0])) + 0.01);
      const v0 = Math.max(0, Math.min(...us.map((p) => p[1])) - 0.01), v1 = Math.min(1, Math.max(...us.map((p) => p[1])) + 0.01);
      const W = photo.canvas.width, H = photo.canvas.height, most = PHOTO_SIZE[c.size]!;
      const sw = (u1 - u0) * W, sh = (v1 - v0) * H, k = Math.min(1, most / Math.max(sw, sh));
      const crop = new OffscreenCanvas(Math.max(8, Math.round(sw * k)), Math.max(8, Math.round(sh * k)));
      crop.getContext("2d")!.drawImage(photo.canvas, u0 * W, v0 * H, sw, sh, 0, 0, crop.width, crop.height);
      for (let i = 0; i < uvs.length; i += 2) {
        const [pu, pv] = photo.uv(...ll(uvs[i]!, uvs[i + 1]!));
        uvs[i] = (pu - u0) / (u1 - u0);
        uvs[i + 1] = (pv - v0) / (v1 - v0);
      }
      g.attributes.uv!.needsUpdate = true;
      const bitmap = crop.transferToImageBitmap();
      const map = filtered(new T.Texture(bitmap as any));
      map.flipY = false;
      map.generateMipmaps = true;
      mesh.userData.photo = map;
      mesh.material = groundMaterial(map);
    }).catch((error) => {
      if (this.tiles.signal.aborted || this.cells.get(c.key) !== c) return;
      mesh.userData.photoDone = true;
      console.warn("Aerial imagery unavailable", error);
    });
    mesh.userData.h = h;
    mesh.position.set(cx, 0, cz);
    mesh.receiveShadow = true;
    mesh.castShadow = c.size <= 1024;
    return mesh;
  }

  /** Height of the ground as drawn (after cuts and fills), or NaN. For the camera, to stay above it. */
  /** How many patches are in each state and how many are drawn, by size. For checking the page. */
  summary() {
    const out: Record<string, unknown> = { why: this.pendingWhy.join(" ") };
    for (const c of this.cells.values()) {
      out[c.state] = ((out[c.state] as number) ?? 0) + 1;
      if (c.mesh?.visible) out[`shown${c.size}`] = ((out[`shown${c.size}`] as number) ?? 0) + 1;
    }
    return out;
  }
  /** Height of the land as drawn now under (x, z): the finest patch shown there, between its grid points. */
  heightAt(x: number, z: number) {
    let best: Cell | null = null;
    for (const c of this.cells.values())
      if (c.mesh?.visible && x >= c.x && x < c.x + c.size && z >= c.z && z < c.z + c.size && (!best || c.size < best.size)) best = c;
    if (!best) return NaN;
    const h = best.mesh!.userData.h as Float32Array, n = GRID, side = n + 3, step = best.size / n;
    const u = (x - best.x) / step, v = (z - best.z) / step, i = Math.min(n - 1, Math.floor(u)), j = Math.min(n - 1, Math.floor(v)), fu = u - i, fv = v - j;
    const at = (a: number, b: number) => h[(b + 1) * side + a + 1]!;
    return (at(i, j) * (1 - fu) + at(i + 1, j) * fu) * (1 - fv) + (at(i, j + 1) * (1 - fu) + at(i + 1, j + 1) * fu) * fv;
  }
}
