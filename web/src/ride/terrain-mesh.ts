/** A single height field with shared edges across all levels. The opening
 * mesh uses 8 m spacing near the train. Refine the nearest ground to 2 m so
 * the interpolated shoulders meet the ballast even on oblique alignments.
 * Out at the horizon a sample covers hundreds of metres. */
export function intervals(coarse: boolean) {
  const axis = [0];
  if (!coarse) for (let x = 2; x <= 112; x += 2) axis.push(x);
  for (const [to, step] of [[256, 4], [1024, 24], [4096, 96], [12_288, 256], [24_576, 384]] as const) {
    for (let x = axis.at(-1)! + step * (coarse ? 2 : 1); x <= to; x += step * (coarse ? 2 : 1)) axis.push(x);
  }
  return Float32Array.from([...axis.slice(1).reverse().map((a) => -a), ...axis]);
}

/** Resolve a vertical ray against the same diagonal as the rendered triangles. */
export function heightAt(axis: Float32Array, field: Float32Array, x: number, z: number) {
  const n = axis.length;
  const find = (a: number) => {
    let lo = 0, hi = n - 1;
    if (a < axis[lo]! || a > axis[hi]!) return -1;
    while (hi > lo + 1) {
      const mid = (lo + hi) >> 1;
      if (a >= axis[mid]!) lo = mid;
      else hi = mid;
    }
    return lo;
  };
  const ix = find(x), iz = find(z);
  if (ix < 0 || iz < 0) return NaN;
  const u = (x - axis[ix]!) / (axis[ix + 1]! - axis[ix]!);
  const v = (z - axis[iz]!) / (axis[iz + 1]! - axis[iz]!);
  const at = iz * n + ix;
  const a = field[at]!, b = field[at + 1]!, c = field[at + n]!, d = field[at + n + 1]!;
  return u + v <= 1 ? a + (b - a) * u + (c - a) * v : d + (c - d) * (1 - u) + (b - d) * (1 - v);
}

/** Fill holes in the draw mesh only. A missing pixel on a mountain must not
 * open a pit down to the route's origin. Interpolate in metres, since grid
 * spacing changes at a level boundary. Leave the source and fit masks alone. */
export function bridgeGaps(axis: Float32Array, field: Float32Array) {
  const n = axis.length;
  function span(begin: number, stride: number) {
    let prev = -1;
    for (let i = 0; i < n; i++) {
      const b = field[begin + i * stride]!;
      if (!Number.isFinite(b)) continue;
      if (prev + 1 < i) {
        const a = prev < 0 ? b : field[begin + prev * stride]!;
        for (let j = prev + 1; j < i; j++) {
          const t = prev < 0 ? 1 : (axis[j]! - axis[prev]!) / (axis[i]! - axis[prev]!);
          field[begin + j * stride] = a + t * (b - a);
        }
      }
      prev = i;
    }
    if (prev >= 0) {
      for (let i = prev + 1; i < n; i++) field[begin + i * stride] = field[begin + prev * stride]!;
    }
    return prev >= 0;
  }
  let rows = 0;
  for (let row = 0; row < n; row++) if (span(row * n, 1)) rows++;
  if (!rows) field.fill(0);
  else if (rows < n) for (let col = 0; col < n; col++) span(col, n);
}

/** Find the actual centreline near a patch by indexing each segment and
 * projecting onto the segment rather than snapping to a survey vertex. */
export class LineIndex {
  private grid = new Map<number, number[]>();
  constructor(private x: Float64Array, private z: Float64Array) {
    for (let i = 0; i < x.length - 1; i += 4) {
      const u = Math.floor(x[i]! / 64), v = Math.floor(z[i]! / 64);
      for (let a = u - 1; a <= u + 1; a++) for (let b = v - 1; b <= v + 1; b++) {
        const k = a * 65536 + b;
        let values = this.grid.get(k);
        if (!values) this.grid.set(k, values = []);
        values.push(i);
      }
    }
  }
  nearest(x: number, z: number) {
    const candidates = this.grid.get(Math.floor(x / 64) * 65536 + Math.floor(z / 64));
    if (!candidates) return null;
    let best = 58 ** 2, s = -1, d = 0;
    for (const i of candidates) {
      const j = Math.min(i + 4, this.x.length - 1);
      const px = x - this.x[i]!, pz = z - this.z[i]!;
      if (Math.abs(px) > 64 || Math.abs(pz) > 64) continue;
      const dx = this.x[j]! - this.x[i]!, dz = this.z[j]! - this.z[i]!;
      const t = Math.min(1, Math.max(0, (px * dx + pz * dz) / Math.max(.00001, dx * dx + dz * dz)));
      const dist = (px - dx * t) ** 2 + (pz - dz * t) ** 2;
      if (dist >= best) continue;
      best = dist;
      s = i + t * (j - i);
      d = Math.sqrt(dist) * (dx * pz - dz * px < 0 ? -1 : 1);
    }
    return s < 0 ? null : { s, d };
  }
}

/** Vertical drop at a track bed vertex. The two tie ends span the same
 * crossfall as that track's rails, even on a four-track curve. */
export function bankOffset(across: number, half: number, spacing: number, tie: number, roll: number) {
  const centre = Math.max(-half, Math.min(half, Math.round((across + half) / spacing) * spacing - half));
  return Math.max(-tie / 2, Math.min(tie / 2, across - centre)) * Math.sin(roll);
}

/** Grade the continuous terrain below the ballast. A vertex on the uphill
 * side of a cut can contribute to a triangle that crosses the nearest rail.
 * Leave room for that interpolation, especially on the first, coarser mesh.
 * Cutting holes out of the land in a top-down pass left wedges of sky visible
 * between the two surfaces when viewed at a shallow angle. */
export function approach(distance: number, natural: number, bed: number, shoulder: number, step: number) {
  const beyond = Math.abs(distance) - shoulder;
  if (beyond <= 0) return bed - .16;
  if (natural < bed) return Math.max(natural, bed - .16 - beyond / 2);
  const ditch = Math.max(1.2, Math.min(12, step * .85));
  if (beyond < ditch) return bed - .16 - .42 * Math.sin(Math.PI * beyond / ditch);
  return Math.min(natural, bed - .16 + (beyond - ditch) / 1.5);
}
