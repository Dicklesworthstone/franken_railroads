/** Track fitting is in metres. The draw buffers must always be finite, even with no data.
 * The independent support bit follows every raw sample that could affect the fit, including
 * samples affecting Tukey weights. Never infer support from the value in a draw buffer. */
export function gauss(from: Float64Array, sigma: number, weights?: Float64Array, support?: Uint8Array) {
  const n = from.length, r = Math.ceil(sigma * 3);
  const kernel = Float64Array.from({ length: 2 * r + 1 }, (_, i) => Math.exp(-((i - r) ** 2) / (2 * sigma * sigma)));
  const out = new Float64Array(n), previous = support?.slice();
  for (let i = 0; i < n; i++) {
    let sum = 0, wt = 0;
    for (let j = -r; j <= r; j++) {
      let q = Math.abs(i + j);
      if (q >= n) q = 2 * n - 2 - q;
      q = Math.max(0, Math.min(n - 1, q));
      const w = kernel[j + r]! * (weights ? weights[q]! : 1);
      if (support && !previous![q]) support[i] = 0;
      sum += from[q]! * w;
      wt += w;
    }
    out[i] = wt > 0 ? sum / wt : from[i]!;
  }
  return out;
}

const INTERVAL = 5;
/** Sample every five metres, mirror the ends, fit through cuts and fills, interpolate to metres. */
export function profile(n: number, sample: (station: number) => number, background?: (station: number) => number) {
  const m = Math.ceil((n - 1) / INTERVAL) + 1;
  const raw = Float64Array.from({ length: m }, (_, i) => sample(Math.min(n - 1, i * INTERVAL)));
  const supported = Uint8Array.from(raw, (h) => Number.isFinite(h) ? 1 : 0);
  // Carrying a height only affects the illustration. Keep gaps in the measured series.
  const filled = raw.slice();
  let last = raw.find(Number.isFinite) ?? 0;
  for (let i = 0; i < m; i++) {
    if (supported[i]) last = raw[i]!;
    else {
      const h = background?.(Math.min(n - 1, i * INTERVAL));
      if (h !== undefined && Number.isFinite(h)) last = h;
      filled[i] = last;
    }
  }
  let fit = gauss(filled, 120 / INTERVAL, undefined, supported);
  const weights = new Float64Array(m);
  for (let pass = 0; pass < 4; pass++) {
    for (let i = 0; i < m; i++) {
      const u = (filled[i]! - fit[i]!) / 7;
      weights[i] = Math.abs(u) < 1 ? (1 - u * u) ** 2 : 0.002;
    }
    fit = gauss(filled, 90 / INTERVAL, weights, supported);
  }
  fit = gauss(fit, 40 / INTERVAL, undefined, supported);

  const ground = new Float64Array(n), y = new Float64Array(n), valid = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const f = i / INTERVAL, k = Math.floor(f), next = Math.min(k + 1, m - 1), u = f - k;
    ground[i] = filled[k]! * (1 - u) + filled[next]! * u;
    y[i] = fit[k]! * (1 - u) + fit[next]! * u;
    valid[i] = supported[k] && (!u || supported[next]) ? 1 : 0;
  }
  return { raw, y, ground, valid };
}

export function readings(y: Float64Array, valid: Uint8Array, s: number, origin: number) {
  const at = (station: number) => {
    const a = Math.floor(station), b = Math.ceil(station);
    if (!valid[a] || !valid[b]) return null;
    return y[a]! + (y[b]! - y[a]!) * (station - a);
  };
  const middle = at(s), start = at(s - 20), end = at(s + 20);
  return {
    height: middle === null ? null : middle + origin,
    grade: middle === null || start === null || end === null ? null : (end - start) / 40,
  };
}

export type Coverage = "loading" | "available" | "partial" | "unavailable";

export function groundInfo({ height, grade }: ReturnType<typeof readings>, elevation: Coverage, imagery: Coverage,
  regional = false, fine = false) {
  const absent = (layer: Coverage) => layer === "loading" ? "loading" : "unavailable";
  const feet = height === null ? absent(elevation) : `${Math.round(height / 0.3048).toLocaleString("en-US")} ft above sea level`;
  const percent = grade === null ? absent(elevation) : `${grade < -0.00005 ? "−" : "+"}${(Math.abs(grade) * 100).toFixed(2)}%`;
  const supports = (value: Coverage) => value === "available" || value === "partial";
  // The centre pixel alone never verifies a fitted height. Claim the
  // fallback landscape only when an actual background grid supports it.
  const label = height !== null && (fine || regional) ? "Fine elevation" :
    height === null && regional ? "Regional relief" : `Elevation ${elevation}`;
  const status = `${label} · Aerial photos ${imagery}`;
  const sources = ["Federal rail network"];
  if (supports(elevation)) sources.push("Mapzen terrain via AWS (USGS 3DEP)");
  if (supports(imagery)) sources.push("USGS National Map imagery");
  return { feet, percent, status, label: "Terrain fit", basis: "Model estimates at the lead engine", sources: sources.join(" · ") };
}
