/** Illustrative vegetation on the actual ground triangles. The silhouettes
 * on distant slopes give way to individual stems, branch whorls and crowns
 * close to the train. Positions stay fixed as the terrain window moves. */
import * as T from "three/webgpu";
import { normalViewGeometry } from "three/tsl";
import { noise, planting, type Growth, type Pixel } from "./landscape";
import type { LineIndex } from "./terrain-mesh";
import { Shade } from "./canopy";

type Kind = Growth | "pineDistant" | "oakDistant";
const counts = { grass: 5200, scrub: 2200, stone: 1300, pine: 1800, oak: 1800, pineDistant: 12300, oakDistant: 12300 };
const TAU = 2 * Math.PI;
const V = (x: number, y: number, z: number) => new T.Vector3(x, y, z);
const up = V(0, 1, 0);
const wood = new T.Color(.18, .114, .072);
const colours = {
  pine: new T.Color(.102, .173, .118), oak: new T.Color(.206, .279, .122),
  grass: new T.Color(.5, .429, .22), scrub: new T.Color(.255, .317, .18),
};
const textureSize = 256;

/** A spray, leaf clusters, grass and distant crowns. Cutouts are painted
 * once per module with reproducible gaps. Colours come from the branches. */
function foliage() {
  const canvas = new OffscreenCanvas(4 * textureSize, 2 * textureSize);
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  let step = 1;
  const random = () => noise(step++, 9325, 321);
  const shade = (tone: number) => {
    const grey = Math.floor(tone * 255);
    ctx.fillStyle = ctx.strokeStyle = `rgb(${grey},${grey},${grey})`;
  };
  const line = (x: number, y: number, u: number, v: number, width: number) => {
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(u, v);
    ctx.stroke();
  };
  const spray = (x: number, y: number, tip: number, reach: number, width: number, n: number) => {
    shade(.38);
    line(x, y, tip, reach, width);
    for (let j = 0; j < n; j++) {
      const t = (j + random()) / n, a = x + (tip - x) * t, b = y + (reach - y) * t;
      const len = (1.2 - t) * (.3 + .7 * random()) * Math.min(97, .43 * Math.hypot(x - tip, y - reach));
      const k = (j & 1 ? 1 : -1) * len;
      const u = a + k * .6 + (tip - a) * .18, v = b - len * (.4 + random() * .33);
      shade(.39 + random() * .54);
      line(a, b, u, v, width);
      for (let twig = 0; twig < 8; twig++) {
        const f = random(), r = 1 + width * random() * 2;
        shade(.32 + .2 * f + random() * .48);
        line(a + (u - a) * f, b + (v - b) * f, a + (u - a) * f + k * .09, b + (v - b) * f - r * 2, width * .64);
      }
    }
  };
  const leaves = (x: number, y: number, radius: number, amount: number) => {
    for (let k = 0; k < amount; k++) {
      const a = random() * TAU, d = Math.sqrt(random()) * radius;
      const px = x + Math.sin(a) * d, py = y + Math.cos(a) * d;
      shade(.31 + .55 * random() - .15 * (py - y) / radius);
      ctx.beginPath();
      ctx.ellipse(px, py, radius * (.052 + .066 * random()), radius * .045, random() * TAU, 0, TAU);
      ctx.fill();
    }
  };
  for (let tile = 0; tile < 6; tile++) {
    ctx.save();
    ctx.translate((tile % 4) * 256, (tile >> 2) * 256);
    ctx.beginPath();
    ctx.rect(3, 3, 250, 250);
    ctx.clip();
    if (tile === 0) {
      spray(128, 253, 128, 12, 3, 94);
      for (const dir of [-1, 1]) spray(128, 232, 128 + 73 * dir, 82, 2, 42);
    } else if (tile === 1 || tile === 5) {
      const base = tile === 1 ? 3 : 10;
      shade(.28);
      line(129, 254, 126, 128, base);
      for (let j = 0; j < (tile === 1 ? 18 : 44); j++) {
        const a = random() * TAU, d = 93 * Math.sqrt(random());
        const x = 128 + Math.cos(a) * d, y = 107 + Math.sin(a) * d * .84;
        shade(.29);
        line(127, 210 - random() * 35, x, y, base * .35);
        leaves(x, y, 13 + random() * 28, 184);
      }
    } else if (tile === 2) {
      for (let i = 0; i < 9; i++) {
        const root = 44 + random() * 168, h = 126 + random() * 116;
        for (let j = 0; j < 19; j++) {
          const a = random() * 2 - 1, x = root + 11 * a, y = 252 - h * (1 - .53 * a ** 2) * (.61 + random() * .39);
          shade(.2 + .78 * random());
          ctx.beginPath();
          ctx.moveTo(x, 254);
          ctx.quadraticCurveTo(x + a * 9, y + 28, x + 44 * a, y);
          ctx.quadraticCurveTo(x + a * 9 + 5, y + 38, x + 4 + random() * 8, 254);
          ctx.fill();
        }
      }
    } else if (tile === 3) {
      shade(.94);
      ctx.fillRect(0, 0, 256, 256);
    } else {
      shade(.47);
      line(129, 254, 128, 9, 8);
      // Distinct whorls keep gaps between the branches in smaller mip levels.
      for (let j = 0; j < 13; j++) {
        const f = j / 13, y = 199 - f * 195;
        for (const side of [-1, 1]) {
          const span = (114 - 99 * f) * (.56 + random() * .44);
          const end = y + (1 - f) * 30 + random() * 9;
          // Outer boughs droop, leaving a strip of daylight below them.
          const x = 128 + side * span;
          shade(.29);
          line(128, y, x, end, 4);
          for (let twig = 0; twig < 16; twig++) {
            const q = twig / 16;
            shade(.38 + .58 * random());
            const px = 128 + q * (x - 128), py = y + q * (end - y);
            line(px, py, px + side * (3 + 13 * random()), py - 1 - 11 * random(), 2 + 4 * random());
          }
          spray(128, y, 128 + side * span * .42, end, 2.2, 15);
        }
      }
    }
    ctx.restore();
  }
  const image = ctx.getImageData(0, 0, canvas.width, canvas.height);
  // Bright and shaded tips on the same twig. Avoid a flat, opaque mass
  // when the mip sampler combines several leaves from a distant silhouette.
  for (let i = 0; i < image.data.length; i += 4) {
    if (!image.data[i + 3]) continue;
    const k = .46 + random() * 1.13;
    image.data[i] = image.data[i + 1] = image.data[i + 2] = image.data[i]! * k;
  }
  ctx.putImageData(image, 0, 0);
  const map = new T.CanvasTexture(canvas);
  map.flipY = false;
  map.anisotropy = 2;
  return map;
}

class Branches {
  private p: number[] = [];
  private n: number[] = [];
  private c: number[] = [];
  private uv: number[] = [];
  private ix: number[] = [];

  sheet(base: T.Vector3, tip: T.Vector3, width: T.Vector3, tile: number, col: T.Color, lit: number, top = 1) {
    const a = this.p.length / 3;
    for (let j = 0; j < 4; j++) {
      const pos = (j < 2 ? base : tip).clone().addScaledVector(width, (j < 2 ? 1 : top) * ((j & 1) - .5));
      // Light a clump by its outward normals, not the arbitrary side of a
      // leaf or a long, flat face. A single crown occupies many such faces.
      const norm = V(pos.x, tile === 3 ? .015 : j < 2 ? .26 : .64, pos.z).normalize();
      const k = (j < 2 ? .42 : 1.22) * lit;
      this.p.push(pos.x, pos.y, pos.z);
      this.c.push(col.r * k, col.g * k, col.b * k);
      this.n.push(norm.x, norm.y, norm.z);
      this.uv.push(((tile % 4) + .018 + (j & 1) * .964) / 4, ((tile >> 2) + (j < 2 ? .982 : .018)) / 2);
    }
    this.ix.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
  }

  stem(high: number, radius: number) {
    for (let j = 0; j < 3; j++) {
      const a = TAU * j / 3;
      this.sheet(V(0, -.09, 0), V(0, high, 0), V(Math.cos(a) * radius, 0, Math.sin(a) * radius), 3, wood, 1, .24);
    }
  }

  finish() {
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.Float32BufferAttribute(this.p, 3));
    g.setAttribute("normal", new T.Float32BufferAttribute(this.n, 3));
    g.setAttribute("color", new T.Float32BufferAttribute(this.c, 3));
    g.setAttribute("uv", new T.Float32BufferAttribute(this.uv, 2));
    g.setIndex(this.ix);
    g.computeBoundingSphere();
    return g;
  }
}

function plantGeometry(kind: Kind) {
  if (kind === "stone") {
    const g = new T.DodecahedronGeometry(.76);
    const p = g.attributes.position!;
    const colours = new Float32Array(p.count * 3);
    for (let j = 0; j < p.count; j++) {
      const k = .8 + .43 * noise(Math.floor(j / 3), 30, 29);
      colours.set([.32 * k, .285 * k, .25 * k], j * 3);
      p.setXYZ(j, p.getX(j) + .3 * p.getY(j), p.getY(j) + .07, p.getZ(j) * .73);
    }
    g.setAttribute("color", new T.BufferAttribute(colours, 3));
    g.computeVertexNormals();
    return g;
  }
  const b = new Branches();
  if (kind === "pine") {
    b.stem(1.02, .051);
    for (let j = 0; j < 73; j++) {
      const k = j / 73, a = j * 2.4, x = Math.sin(a), z = Math.cos(a);
      const length = (.67 - .6 * k) * (.4 + noise(j, 7, 11) * .6);
      const y = .16 + .81 * k + .04 * noise(j, 5, 23), rise = .15 * k - .11 + .083 * noise(j, 4, 29);
      const base = V(0, y, 0), end = V(x * length, y + rise, z * length);
      const width = length * (.57 + .39 * noise(j, 4, 12));
      const lit = .8 + .32 * k + .29 * noise(j, 45, 5);
      b.sheet(base, end, V(z * width, 0, -x * width), 0, colours.pine, lit);
      b.sheet(base, end, V(z * .14, .12, -x * .14), 0, colours.pine, lit);
    }
  } else if (kind === "oak" || kind === "scrub") {
    if (kind === "oak") b.stem(.74, .06);
    const bush = kind === "scrub";
    const n = bush ? 8 : 31;
    for (let j = 0; j < n; j++) {
      const a = j * 2.4, x = Math.sin(a), z = Math.cos(a), ring = Math.sqrt((j + 1) / n);
      const h = 1.05 - .51 * ring ** 2 + noise(j, 462, 71) * .27;
      const tip = V(x * .58 * ring, h, z * .58 * ring);
      const base = V(x * .245 * ring, bush ? -.15 : .14 + .32 * noise(j, 7, 9), z * .245 * ring);
      if (!bush) b.sheet(V(0, .22, 0), tip.clone().lerp(base, .4), V(z * .048, 0, -x * .048), 3, wood, 1, .14);
      const light = .93 + noise(j, 6, 4) * .47;
      b.sheet(base, tip, V(z * .59, .27, -x * .59), 1, colours[kind], light);
      b.sheet(base, tip, V(x * .47, -.26, z * .47), 1, colours[kind], light);
    }
  } else if (kind === "grass") {
    // Offset the roots within a tussock. A few wide cards through a single
    // centre form conspicuous stars when viewed from above or on a slope.
    for (let j = 0; j < 7; j++) {
      const a = j * 2.4, x = Math.sin(a), z = Math.cos(a), ring = Math.sqrt(j / 7);
      const width = .29 + .24 * noise(j, 68, 18), height = 1.05 - .43 * ring + .3 * noise(j, 9, 8);
      b.sheet(V(x * .28 * ring, -.19, z * .28 * ring), V(x * .47 * ring + .07, height, z * .47 * ring),
        V(z * width, 0, -x * width), 2, colours.grass, 1.12, 1.39);
    }
  } else {
    const pine = kind === "pineDistant";
    b.sheet(V(0, -.05, 0), V(.04, 1.04, 0), V(pine ? 1.23 : 1, 0, 0),
      pine ? 4 : 5, pine ? colours.pine : colours.oak, 1.28);
  }
  return b.finish();
}

let leaves: ReturnType<typeof foliage> | undefined;
export class Woodland {
  readonly group = new T.Group();
  readonly shade = new Shade();
  readonly grove = new Shade(.345);
  private foliage = new T.MeshLambertNodeMaterial({
    vertexColors: true, side: T.DoubleSide, map: leaves ??= foliage(), alphaTest: .32,
  });
  private rocks = new T.MeshLambertNodeMaterial({ vertexColors: true });
  private batches = new Map<Kind, T.InstancedMesh>();
  private centre = [Infinity, Infinity];
  private colour = new T.Color();
  private mat = new T.Matrix4();
  private turn = new T.Quaternion();
  private position = new T.Vector3();
  private scale = new T.Vector3();
  private small = matchMedia("(max-width: 720px), (pointer: coarse)").matches;

  constructor() {
    this.foliage.normalNode = normalViewGeometry;
  }

  private mesh(kind: Kind) {
    let m = this.batches.get(kind);
    if (!m) {
      m = new T.InstancedMesh(plantGeometry(kind), kind === "stone" ? this.rocks : this.foliage, counts[kind]);
      m.name = `Illustrative ${kind}`;
      m.castShadow = !kind.endsWith("Distant") && kind !== "grass";
      m.receiveShadow = !kind.endsWith("Distant");
      m.frustumCulled = false;
      m.count = 0;
      this.batches.set(kind, m);
      this.group.add(m);
    }
    return m;
  }

  /** Advance by a patch at a time. Use the same grid and jitter when any
   * given tree switches between a distant silhouette and branches. */
  update(eye: T.Vector3, height: (x: number, z: number) => number, changed: boolean, lines: LineIndex,
    toLL: (x: number, z: number) => [number, number], photo: (lon: number, lat: number) => Pixel | null,
    origin: number, tracks: (s: number) => number) {
    const [a, b] = this.centre;
    if (!changed && Math.hypot(eye.x - a!, eye.z - b!) < 34) return;
    this.centre = [eye.x, eye.z];
    this.shade.begin(eye.x, eye.z);
    this.grove.begin(eye.x, eye.z);
    for (const m of this.batches.values()) m.count = 0;
    for (const fine of [true, false]) {
      const spacing = fine ? (this.small ? 2.3 : 1.75) : 8.8;
      const radius = fine ? (this.small ? 57 : 79) : (this.small ? 412 : 690);
      const ix = Math.floor(eye.x / spacing), iz = Math.floor(eye.z / spacing);
      const n = Math.ceil(radius / spacing);
      for (let i = ix - n; i <= ix + n; i++) for (let j = iz - n; j <= iz + n; j++) {
        const x = (i + .06 + .88 * noise(i, j, 2)) * spacing;
        const z = (j + .06 + .88 * noise(i, j, 3)) * spacing;
        const distance = Math.hypot(x - eye.x, z - eye.z);
        if (distance > radius) continue;
        const rail = lines.nearest(x, z);
        const clearance = rail ? Math.max(0, rail.d, -rail.d - (tracks(rail.s) - 1) * 4.27) : Infinity;
        if (clearance < (fine ? 5.5 : 30)) continue;
        const y = height(x, z);
        const [lon, lat] = toLL(x, z);
        const pixel = photo(lon, lat);
        const p = planting(i, j, fine, lon, lat, y + origin, clearance, pixel);
        if (!p) continue;
        const distant = distance > (this.small ? 105 : 162);
        const kind = !distant ? p.kind : p.kind === "pine" ? "pineDistant" : p.kind === "oak" ? "oakDistant" : p.kind;
        const mesh = this.mesh(kind);
        if (mesh.count >= counts[kind]) continue;
        const fade = Math.min(1, (radius - distance) * 5 / radius);
        if (fine) this.shade.circle(x, z, p.width * .72,
          (kind === "grass" ? .54 : kind === "stone" ? .93 : .72) * fade);
        else this.grove.circle(x, z, p.width * 1.16, .78 * fade);
        // Distant crowns have the same head-on area at every azimuth.
        const angle = Math.atan2(eye.x - x, eye.z - z);
        this.turn.setFromAxisAngle(up, distant ? angle : p.turn);
        const warmth = .79 + .39 * noise(i, j, 22);
        this.colour.setRGB(p.tone * warmth, p.tone, p.tone * (2 - warmth));
        if (kind === "grass" && pixel && pixel[1] > pixel[0]) {
          this.colour.r *= .58;
          this.colour.g *= .86;
        }
        this.position.set(x, y, z);
        this.scale.set(p.width, p.scale * fade, p.width);
        mesh.setMatrixAt(mesh.count, this.mat.compose(this.position, this.turn, this.scale));
        mesh.setColorAt(mesh.count++, this.colour);
      }
    }
    for (const mesh of this.batches.values()) {
      mesh.visible = mesh.count > 0;
      mesh.instanceMatrix.needsUpdate = true;
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    }
  }

  summary() {
    return Object.fromEntries(Array.from(this.batches, ([kind, m]) => [kind, m.count]));
  }

  dispose() {
    for (const mesh of this.batches.values()) {
      mesh.geometry.dispose();
      mesh.dispose();
    }
    this.foliage.dispose();
    this.shade.dispose();
    this.grove.dispose();
    this.rocks.dispose();
    this.group.removeFromParent();
  }
}
