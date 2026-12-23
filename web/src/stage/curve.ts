/**
 * The line as track is laid. The survey gives points on it, 10 to 100 m apart with straight chords between
 * them, and real track has no corners: its curvature changes gradually. This finds the curve with the least
 * change of curvature that still passes close by the surveyed points.
 */
type Row = [station: number, east: number, south: number, height: number];

const STEP = 2.5;
/** What a change of curvature costs against missing a surveyed point, in metres to the sixth. */
const STIFF = 2e7;

/** Solves a symmetric system with three diagonals to each side of the middle one. `a[k]` is the k-th of them. */
function solve(a: Float64Array[], rights: Float64Array[]) {
  const n = a[0]!.length, [d, ...l] = a as [Float64Array, Float64Array, Float64Array, Float64Array];
  for (let i = 0; i < n; i++) {
    for (let k = 1; k <= 3 && k <= i; k++) d[i]! -= l[k - 1]![i - k]! ** 2 * d[i - k]!;
    for (let j = 1; j <= 3 && i + j < n; j++) {
      let v = l[j - 1]![i]!;
      for (let k = 1; k + j <= 3 && k <= i; k++) v -= l[k - 1]![i - k]! * l[k + j - 1]![i - k]! * d[i - k]!;
      l[j - 1]![i] = v / d[i]!;
    }
  }
  for (const r of rights) {
    for (let i = 0; i < n; i++) for (let k = 1; k <= 3 && k <= i; k++) r[i]! -= l[k - 1]![i - k]! * r[i - k]!;
    for (let i = n - 1; i >= 0; i--) {
      r[i]! /= d[i]!;
      for (let k = 1; k <= 3 && i + k < n; k++) r[i]! -= l[k - 1]![i]! * r[i + k]!;
    }
  }
}

/** The surveyed points themselves, with a weight for each, from a path that also has points along the chords. */
function surveyed(path: Row[]) {
  const rows = path.filter((p, i) => !i || i === path.length - 1 || p[0] - path[i - 1]![0] > 0.25);
  const way = (i: number) => Math.atan2(rows[i + 1]![2] - rows[i]![2], rows[i + 1]![1] - rows[i]![1]);
  const corners = [0];
  for (let i = 1; i < rows.length - 1; i++) {
    const turn = Math.abs(((way(i) - way(i - 1) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI);
    // Where the survey doubles back on itself, it's two arcs that were joined badly.
    if (turn > 0.004 && turn < 1) corners.push(i);
  }
  corners.push(rows.length - 1);
  const points: { row: Row; weight: number }[] = [];
  corners.forEach((c, k) => {
    points.push({ row: rows[c]!, weight: 1 });
    const next = corners[k + 1];
    if (next === undefined) return;
    // A long chord is straight track, except near its ends.
    for (let i = c + 1; i < next; i++) {
      const room = Math.min(rows[i]![0] - rows[c]![0], rows[next]![0] - rows[i]![0]);
      if (room > 45) points.push({ row: rows[i]!, weight: 0.3 });
    }
  });
  return points;
}

export function curve(path: Row[], stiff = STIFF): Row[] {
  const end = path.at(-1)![0], n = Math.round(end / STEP), h = end / n;
  const a = [0, 1, 2, 3].map(() => new Float64Array(n + 1)), right = [0, 1].map(() => new Float64Array(n + 1));
  for (const { row, weight } of surveyed(path)) {
    const i = Math.min(n - 1, Math.floor(row[0] / h)), f = row[0] / h - i;
    a[0]![i]! += weight * (1 - f) ** 2;
    a[0]![i + 1]! += weight * f * f;
    a[1]![i]! += weight * f * (1 - f);
    for (const k of [0, 1]) {
      right[k]![i]! += weight * (1 - f) * row[k + 1]!;
      right[k]![i + 1]! += weight * f * row[k + 1]!;
    }
  }
  const third = [-1, 3, -3, 1], cost = stiff / h ** 5;
  for (let i = 0; i + 3 <= n; i++) for (let p = 0; p < 4; p++) for (let q = p; q < 4; q++) a[q - p]![i + p]! += cost * third[p]! * third[q]!;
  solve(a, right);
  const [x, z] = right as [Float64Array, Float64Array];
  // Its length along the curve isn't quite the survey's along the chords. A car has to be as long on it as
  // it is off it, so the difference is spread out over the kilometre to each side.
  const long = new Float64Array(n + 1), sum = new Float64Array(n + 2);
  for (let i = 1; i <= n; i++) long[i] = long[i - 1]! + Math.hypot(x[i]! - x[i - 1]!, z[i]! - z[i - 1]!);
  const flat = new Float64Array(n + 1);
  // Stations count along the rail, which is a little longer than its plan.
  for (let i = 0, k = 1, run = 0; i <= n; i++) {
    while (k < path.length - 1 && path[k]![0] < i * h) k++;
    const p = path[k - 1]!, q = path[k]!, grade = (q[3] - p[3]) / Math.max(1e-9, q[0] - p[0]);
    if (i) run += h * Math.sqrt(Math.max(0, 1 - Math.min(0.5, Math.abs(grade)) ** 2));
    flat[i] = run;
  }
  for (let i = 0; i <= n; i++) sum[i + 1] = sum[i]! + long[i]! - flat[i]!;
  const out: Row[] = [], reach = Math.round(1000 / h);
  for (let i = 0, k = 1, j = 1; i <= n; i++) {
    const s = i === n ? end : i * h, r = Math.min(reach, i, n - i);
    const at = Math.min(long[n]!, Math.max(0, flat[i]! + (sum[i + r + 1]! - sum[i - r]!) / (2 * r + 1)));
    while (k < n && long[k]! < at) k++;
    while (j < path.length - 1 && path[j]![0] < s) j++;
    const f = (at - long[k - 1]!) / (long[k]! - long[k - 1]!), p = path[j - 1]!, q = path[j]!, g = (s - p[0]) / (q[0] - p[0]);
    out.push([s, x[k - 1]! + (x[k]! - x[k - 1]!) * f, z[k - 1]! + (z[k]! - z[k - 1]!) * f, p[3] + (q[3] - p[3]) * g]);
  }
  return out;
}
