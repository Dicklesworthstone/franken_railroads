/**
 * The track under the train: as many main tracks as the federal file gives the link, on concrete ties in
 * granite ballast, on a graded formation that meets the real ground in cuts and fills. Built in chunks near
 * the camera and dropped behind it.
 *
 * Sizes are North American main line practice: 136 lb rail (AREMA 136RE, 185.7 mm tall, 152.4 mm base,
 * 74.6 mm head), concrete ties 2.59 m (8 ft 6 in) long at 610 mm (24 in) centres, 14 ft (4.27 m) between
 * track centres, ballast 300 mm under the tie with 1:2 side slopes, and 1:2 fills and 1:1.5 cuts. They are
 * typical figures, not this railroad's records for this mile.
 */
import * as T from "three/webgpu";
import { abs, clamp, float, fract, mix, positionWorld, smoothstep, texture, vec2, vec3, vertexColor } from "three/tsl";
import { oxidation } from "../../../tools/public_rail/forge.js";
import { RAIL_CENTRES, STEP, type Route } from "./route";
import { BED, skyOpen } from "./skylight";

export const RAIL_HEIGHT = 0.1857, TIE_LENGTH = 2.59, TIE_CENTRES = 0.61, TRACK_CENTRES = 4.27;
const TIE = { top: 0.24, bottom: 0.28, deep: 0.23 };
/** Below the railhead: the tie top (rail and pad), the ballast top, and the subgrade. */
const TIE_TOP = RAIL_HEIGHT + 0.025, SUBGRADE = TIE_TOP + TIE.deep + 0.3;
const CHUNK = 400;

/** How far the formation and its slopes reach each side of the line, at most. */
export const REACH = 45;

/** The cross-section of the graded line at a lateral offset `d` (metres from the centre of the group of tracks). */
export function formation(tracks: number) {
  const half = ((tracks - 1) * TRACK_CENTRES) / 2;
  const ballastTop = half + TIE_LENGTH / 2 + 0.3, ballastToe = ballastTop + (SUBGRADE - TIE_TOP) * 2, shoulder = ballastToe + 0.9;
  return { half, ballastTop, ballastToe, shoulder };
}
/**
 * Height of the made ground at offset `d` from the line, relative to the railhead `rail`, where the natural ground
 * there is `natural`. Fills slope down 1:2 and cuts rise 1:1.5 beyond a ditch, until they meet the ground.
 */
export function madeGround(d: number, rail: number, natural: number, f: ReturnType<typeof formation>) {
  const a = Math.abs(d);
  if (a <= f.ballastTop) return rail - TIE_TOP;
  if (a <= f.ballastToe) return rail - TIE_TOP - (a - f.ballastTop) / 2;
  const bed = rail - SUBGRADE;
  if (a <= f.shoulder) return bed;
  if (natural < bed) return Math.max(natural, bed - (a - f.shoulder) / 2);
  // A ditch 0.6 m deep and 1.2 m wide, then the cut's slope.
  const ditch = a - f.shoulder;
  if (ditch < 1.2) return bed - 0.6 * Math.sin((Math.PI * ditch) / 1.2);
  return Math.min(natural, bed + (ditch - 1.2) / 1.5);
}

/** A rail's cross-section (AREMA 136RE, simplified to 12 corners), [lateral, height] from the rail's foot. */
const RAIL: [number, number][] = [
  [-0.0762, 0],
  [0.0762, 0],
  [0.0762, 0.011],
  [0.0175, 0.035],
  [0.0087, 0.05],
  [0.0087, 0.142],
  [0.0373, 0.152],
  [0.0373, 0.18],
  [0.03, 0.1857],
  [-0.03, 0.1857],
  [-0.0373, 0.18],
  [-0.0373, 0.152],
  [-0.0087, 0.142],
  [-0.0087, 0.05],
  [-0.0175, 0.035],
  [-0.0762, 0.011],
];

const steelRail = (() => {
  const m: any = new T.MeshStandardNodeMaterial();
  // The running surface is bright where wheels polish it; the web and foot rust.
  const p = positionWorld;
  const n = texture(oxidation, vec2(p.x.add(p.z), p.y).mul(0.31)).rgb;
  const head = smoothstep(0.17, 0.182, vertexColor().r);
  m.colorNode = mix(mix(vec3(0.28, 0.17, 0.11), vec3(0.2, 0.13, 0.09), n.r), vec3(0.56, 0.55, 0.53), head);
  m.metalnessNode = mix(float(0.35), float(0.95), head);
  m.roughnessNode = mix(float(0.75).add(n.g.mul(0.2)), float(0.24), head);
  m.aoNode = skyOpen;
  return m;
})();
const concrete = (() => {
  const m: any = new T.MeshStandardNodeMaterial();
  const p = positionWorld;
  const n = texture(oxidation, p.xz.mul(0.9)).rgb, fine = texture(oxidation, p.xz.mul(5.1)).rgb;
  // Weathered concrete: about 0.4 of the light back, against 0.55 or so when new.
  m.colorNode = vec3(0.42, 0.41, 0.39).mul(float(0.78).add(n.r.mul(0.25)).add(fine.g.mul(0.12))).mul(mix(1, 0.72, smoothstep(0.55, 0.9, n.b)));
  m.roughnessNode = float(0.9);
  m.aoNode = skyOpen;
  return m;
})();
/** Granite ballast near the track, dirt and grass beyond, all from vertex colours set where the ground meets it. */
const bed = (() => {
  const m: any = new T.MeshStandardNodeMaterial();
  const p = positionWorld;
  const stones = texture(oxidation, p.xz.mul(3.7)).rgb, big = texture(oxidation, p.xz.mul(0.71)).rgb, fine = texture(oxidation, p.xz.mul(13)).rgb;
  // Vertex colour: rgb the ground colour; alpha how much of it is ballast.
  const c = vertexColor();
  // Crushed granite weathers to a mid grey: about a quarter of the light back, darker between the stones.
  const rock = vec3(0.24, 0.23, 0.215).mul(float(0.55).add(stones.r.mul(0.6)).add(fine.g.mul(0.25))).mul(mix(vec3(1), vec3(0.75, 0.62, 0.5), smoothstep(0.6, 0.9, big.b).mul(0.6)));
  const soil = c.rgb.mul(float(0.85).add(stones.g.mul(0.3)));
  m.colorNode = mix(soil, rock, c.a);  m.roughnessNode = float(0.93);
  m.aoNode = skyOpen;
  m.vertexColors = false;
  // Drawn just in front of the ground under it, which far off is within the depth buffer's precision.
  m.polygonOffset = true;
  m.polygonOffsetFactor = -2;
  m.polygonOffsetUnits = -4;
  return m;
})();

interface Chunk {
  group: T.Group;
  from: number;
}

export class Track {
  readonly group = new T.Group();
  private chunks = new Map<number, Chunk>();
  private tieGeometry: T.BufferGeometry;
  /** Main tracks at each station (from the federal link under it), and the colour of the ground beside it. */
  constructor(
    private route: Route,
    private tracksAt: (s: number) => number,
    private groundColour: (x: number, z: number) => [number, number, number] | null,
  ) {
    // A tie: trapezoid in section, wider at the bottom, with the rail seats flat on top.
    const g = new T.BoxGeometry(TIE.top, TIE.deep, TIE_LENGTH);
    const p = g.attributes.position as T.BufferAttribute;
    for (let i = 0; i < p.count; i++) if (p.getY(i) < 0) p.setX(i, Math.sign(p.getX(i)) * (TIE.bottom / 2));
    // Local x along the track; the top sits under the rail seats.
    g.translate(0, -TIE_TOP - TIE.deep / 2, 0);
    g.computeVertexNormals();
    this.tieGeometry = g;
  }

  /** Builds the chunks within `near` metres of station `s`, drops those beyond `far`. */
  update(s: number, near = 2400, far = 3600) {
    const want = new Set<number>();
    for (let k = Math.floor(Math.max(0, s - near) / CHUNK); k <= Math.floor(Math.min(this.route.length - 1, s + near) / CHUNK); k++) want.add(k);
    let built = 0;
    // Nearest first, and only a few a frame so the picture doesn't stall.
    for (const k of [...want].sort((a, b) => Math.abs(a * CHUNK - s) - Math.abs(b * CHUNK - s))) {
      if (this.chunks.has(k)) continue;
      if (built++ >= 2) break;
      const c = this.build(k * CHUNK, Math.min(this.route.length, (k + 1) * CHUNK));
      this.chunks.set(k, c);
      this.group.add(c.group);
    }
    for (const [k, c] of this.chunks) {
      if (Math.abs(k * CHUNK + CHUNK / 2 - s) <= far) continue;
      this.drop(k, c);
    }
  }


  private drop(k: number, c: Chunk) {
    this.group.remove(c.group);
    c.group.traverse((o) => {
      if (o instanceof T.InstancedMesh) o.dispose();
      if (o instanceof T.Mesh && o.geometry !== this.tieGeometry) o.geometry.dispose();
    });
    this.chunks.delete(k);
  }

  refit() {
    for (const [k, chunk] of this.chunks) this.drop(k, chunk);
  }

  dispose() {
    this.refit();
    this.tieGeometry.dispose();
  }

  private build(from: number, to: number) {
    const group = new T.Group();
    const r = this.route;
    // Station frames: position, the direction across (to the right), and the bank.
    const at = new T.Vector3(), head = new T.Vector3(), right = new T.Vector3();
    const frame = (s: number) => {
      r.at(s, at);
      r.heading(s, head);
      right.set(-head.z, 0, head.x).normalize();
      return { x: at.x, y: at.y, z: at.z, hx: head.x, hz: head.z, rx: right.x, rz: right.z, roll: r.roll(s), n };
    };
    const origin = r.at(from);
    group.position.copy(origin);
    // One count of main tracks for the chunk: the federal file's, at its middle.
    const n = Math.max(1, Math.min(4, this.tracksAt((from + to) / 2))), centre = (-(n - 1) * TRACK_CENTRES) / 2;

    /*
     * The ballast and its shoulders: a ribbon across the line every 4 m. The side slopes beyond are the ground
     * itself (the land is cut and filled to the same formation), so the ribbon's edge drops into the ground, and
     * the slopes take the photo's colour.
     */
    {
      const every = 4, across = [-2, -1, -0.86, -0.72, -0.56, -0.4, -0.24, -0.1, 0, 0.1, 0.24, 0.4, 0.56, 0.72, 0.86, 1, 2];
      const rows = Math.ceil((to - from) / every) + 1, cols = across.length;
      const pos = new Float32Array(rows * cols * 3), col = new Float32Array(rows * cols * 4);
      const dirt = [0.36, 0.31, 0.25];
      for (let i = 0; i < rows; i++) {
        const s = Math.min(to, from + i * every), f = frame(s), form = formation(n), out = form.shoulder + 0.25;
        // The train's own track is on the route's line; any others lie to its left, so the formation's middle is
        // left of the line.
        for (let j = 0; j < cols; j++) {
          const side = Math.sign(across[j]!) || 1, u = Math.abs(across[j]!), d = Math.min(1, u) * out;
          const x = f.x + f.rx * (centre + d * side), z = f.z + f.rz * (centre + d * side);
          const nat = r.groundAt(x, z);
          // The ballast banks with the track; the outermost row is the edge tucked 1.2 m down into the ground.
          const y = madeGround(d, f.y, Number.isFinite(nat) ? nat : f.y - SUBGRADE, form) - side * Math.min(d, form.ballastTop) * Math.sin(f.roll) - (u > 1 ? 1.2 : 0);
          const k = (i * cols + j) * 3;
          pos[k] = x - origin.x;
          pos[k + 1] = y - origin.y;
          pos[k + 2] = z - origin.z;
          const ground = this.groundColour(x, z) ?? dirt;
          const ballast = d <= form.ballastToe ? 1 : 0.3;
          col.set([ground[0]! * 0.4 + dirt[0]! * 0.6, ground[1]! * 0.4 + dirt[1]! * 0.6, ground[2]! * 0.4 + dirt[2]! * 0.6, ballast], (i * cols + j) * 4);
        }
      }
      const index: number[] = [];
      for (let i = 0; i + 1 < rows; i++)
        for (let j = 0; j + 1 < cols; j++) {
          const a = i * cols + j, b = a + 1, c = a + cols, d = c + 1;
          index.push(a, b, c, b, d, c);
        }
      const g = new T.BufferGeometry();
      g.setAttribute("position", new T.BufferAttribute(pos, 3));
      g.setAttribute("color", new T.BufferAttribute(col, 4));
      g.setIndex(index);
      g.computeVertexNormals();
      const m = new T.Mesh(g, bed);
      m.receiveShadow = true;
      m.layers.enable(BED);
      group.add(m);
    }

    /* Ties and rails, for each main track. */
    const count = Math.ceil((to - from) / TIE_CENTRES);
    const ties = new T.InstancedMesh(this.tieGeometry, concrete, count * n);
    ties.receiveShadow = ties.castShadow = true;
    const m = new T.Matrix4(), q = new T.Quaternion(), bank = new T.Quaternion(), one = new T.Vector3(1, 1, 1), p = new T.Vector3(), X = new T.Vector3(1, 0, 0), Y = new T.Vector3(0, 1, 0);
    let made = 0;
    for (let i = 0; i < count; i++) {
      const s = from + i * TIE_CENTRES, f = frame(s);
      // Local x turned onto the track's heading, then banked about it.
      q.setFromAxisAngle(Y, Math.atan2(-f.hz, f.hx)).multiply(bank.setFromAxisAngle(X, f.roll));
      for (let t = 0; t < n; t++) {
        const off = -t * TRACK_CENTRES;
        p.set(f.x + f.rx * off - origin.x, f.y - origin.y, f.z + f.rz * off - origin.z);
        ties.setMatrixAt(made++, m.compose(p, q, one));
      }
    }
    ties.count = made;
    group.add(ties);

    // Rails: the section swept along each running rail, banked with the track.
    const rows = Math.ceil((to - from) / 2) + 1;
    for (let t = 0; t < n; t++)
      for (const side of [-1, 1]) {
        const pos = new Float32Array(rows * RAIL.length * 3), col = new Float32Array(rows * RAIL.length * 3);
        for (let i = 0; i < rows; i++) {
          const s = Math.min(to, from + i * 2), f = frame(s);
          const off = -t * TRACK_CENTRES;
          const c = Math.cos(f.roll), sn = Math.sin(f.roll);
          for (let j = 0; j < RAIL.length; j++) {
            const [u, v] = RAIL[j]!;
            // Rail centre across the track, then banked: the right rail drops when roll is positive. The section is
            // symmetric, so both rails use it as it is.
            const lateral = (side * RAIL_CENTRES) / 2 + u;
            const lat = lateral * c, up = v - RAIL_HEIGHT - lateral * sn;
            const k = (i * RAIL.length + j) * 3;
            pos[k] = f.x + f.rx * (off + lat) - origin.x;
            pos[k + 1] = f.y + up - origin.y;
            pos[k + 2] = f.z + f.rz * (off + lat) - origin.z;
            col[k] = v;
          }
        }
        const index: number[] = [];
        for (let i = 0; i + 1 < rows; i++)
          for (let j = 0; j < RAIL.length; j++) {
            const a = i * RAIL.length + j, b = i * RAIL.length + ((j + 1) % RAIL.length), c2 = a + RAIL.length, d = b + RAIL.length;
            index.push(a, c2, b, b, c2, d);
          }
        const g = new T.BufferGeometry();
        g.setAttribute("position", new T.BufferAttribute(pos, 3));
        g.setAttribute("color", new T.BufferAttribute(col, 3));
        g.setIndex(index);
        g.computeVertexNormals();
        const rail = new T.Mesh(g, steelRail);
        rail.castShadow = rail.receiveShadow = true;
        group.add(rail);
      }
    return { group, from };
  }
}
