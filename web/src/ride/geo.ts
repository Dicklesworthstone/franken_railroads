/** Where on Earth a point of the twin's map is, and where the sun is from there. */

// The twin's map: Albers equal-area for the lower 48 on the GRS80 authalic sphere (scripts/national_data.py).
const R = 6371007.2;
const rad = Math.PI / 180;
const P1 = 29.5 * rad, P2 = 45.5 * rad, LAT0 = 23 * rad, LON0 = -96 * rad;
const N = (Math.sin(P1) + Math.sin(P2)) / 2;
const C = Math.cos(P1) ** 2 + 2 * N * Math.sin(P1);
const RHO0 = (R * Math.sqrt(C - 2 * N * Math.sin(LAT0))) / N;

/** Map metres to degrees of longitude and latitude. */
export function lonLat(x: number, y: number): [number, number] {
  const rho = Math.hypot(x, RHO0 - y);
  const t = Math.atan2(x, RHO0 - y);
  const lat = Math.asin(Math.max(-1, Math.min(1, (C - ((rho * N) / R) ** 2) / (2 * N))));
  return [(LON0 + t / N) / rad, lat / rad];
}
export function albers(lon: number, lat: number): [number, number] {
  const t = N * (lon * rad - LON0);
  const rho = (R * Math.sqrt(Math.max(0, C - 2 * N * Math.sin(lat * rad)))) / N;
  return [rho * Math.sin(t), RHO0 - rho * Math.cos(t)];
}

/**
 * How many metres on the ground one map metre is, near a point. Equal-area maps stretch one way as much as they
 * squeeze the other; along a track the error is under a percent in the lower 48, and it is taken out here.
 */
export function groundScale(x: number, y: number) {
  const [lon, lat] = lonLat(x, y);
  const [lon2, lat2] = lonLat(x + 1000, y);
  const [lon3, lat3] = lonLat(x, y + 1000);
  const m = (a: number, b: number, c: number, d: number) => {
    const dy = (d - b) * rad * R, dx = (c - a) * rad * R * Math.cos(((b + d) / 2) * rad);
    return Math.hypot(dx, dy);
  };
  return Math.sqrt(m(lon, lat, lon2, lat2) * m(lon, lat, lon3, lat3)) / 1000;
}

/** Web Mercator tiles, the grid both public tile services use. */
export function tileXY(lon: number, lat: number, z: number): [number, number] {
  const n = 2 ** z;
  const r = lat * rad;
  return [((lon + 180) / 360) * n, ((1 - Math.log(Math.tan(r) + 1 / Math.cos(r)) / Math.PI) / 2) * n];
}
export function tileLonLat(tx: number, ty: number, z: number): [number, number] {
  const n = 2 ** z;
  return [(tx / n) * 360 - 180, Math.atan(Math.sinh(Math.PI * (1 - (2 * ty) / n))) / rad];
}

/**
 * The sun's direction at a place and moment: NOAA's solar position equations (after Meeus), good to a small
 * fraction of a degree for these centuries. Returns azimuth from north, clockwise, and elevation, in degrees,
 * with the elevation corrected for refraction near the horizon.
 */
export function sun(lon: number, lat: number, utcMs: number) {
  const jd = utcMs / 86_400_000 + 2440587.5;
  const t = (jd - 2451545) / 36525;
  const l0 = (280.46646 + t * (36000.76983 + t * 0.0003032)) % 360;
  const m = 357.52911 + t * (35999.05029 - 0.0001537 * t);
  const e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
  const c = Math.sin(m * rad) * (1.914602 - t * (0.004817 + 0.000014 * t)) + Math.sin(2 * m * rad) * (0.019993 - 0.000101 * t) + Math.sin(3 * m * rad) * 0.000289;
  const trueLong = l0 + c;
  const omega = 125.04 - 1934.136 * t;
  const lambda = trueLong - 0.00569 - 0.00478 * Math.sin(omega * rad);
  const eps0 = 23 + (26 + (21.448 - t * (46.815 + t * (0.00059 - t * 0.001813))) / 60) / 60;
  const eps = eps0 + 0.00256 * Math.cos(omega * rad);
  const decl = Math.asin(Math.sin(eps * rad) * Math.sin(lambda * rad));
  const y = Math.tan((eps * rad) / 2) ** 2;
  const eqTime =
    4 *
    (y * Math.sin(2 * l0 * rad) - 2 * e * Math.sin(m * rad) + 4 * e * y * Math.sin(m * rad) * Math.cos(2 * l0 * rad) - 0.5 * y * y * Math.sin(4 * l0 * rad) - 1.25 * e * e * Math.sin(2 * m * rad)) /
    rad;
  const minutes = (((utcMs % 86_400_000) + 86_400_000) % 86_400_000) / 60_000;
  const solar = (((minutes + eqTime + 4 * lon) % 1440) + 1440) % 1440;
  const hourAngle = (solar / 4 < 0 ? solar / 4 + 180 : solar / 4 - 180) * rad;
  const phi = lat * rad;
  const cosZen = Math.sin(phi) * Math.sin(decl) + Math.cos(phi) * Math.cos(decl) * Math.cos(hourAngle);
  const zen = Math.acos(Math.max(-1, Math.min(1, cosZen)));
  let az = Math.acos(Math.max(-1, Math.min(1, (Math.sin(phi) * Math.cos(zen) - Math.sin(decl)) / (Math.cos(phi) * Math.sin(zen))))) / rad;
  az = hourAngle > 0 ? (az + 180) % 360 : (540 - az) % 360;
  let el = 90 - zen / rad;
  // Refraction (NOAA's approximation), in degrees.
  const te = Math.tan(el * rad);
  const refr = el > 85 ? 0 : el > 5 ? 58.1 / te - 0.07 / te ** 3 + 0.000086 / te ** 5 : el > -0.575 ? 1735 + el * (-518.2 + el * (103.4 + el * (-12.79 + el * 0.711))) : -20.774 / te;
  el += refr / 3600;
  return { azimuth: az, elevation: el };
}

/** The moon's direction, roughly (a degree or so): enough to light a night scene from the right side. */
export function moon(lon: number, lat: number, utcMs: number) {
  const d = utcMs / 86_400_000 + 2440587.5 - 2451545;
  const L = (218.316 + 13.176396 * d) * rad, M = (134.963 + 13.064993 * d) * rad, F = (93.272 + 13.22935 * d) * rad;
  const lambda = L + 6.289 * rad * Math.sin(M), beta = 5.128 * rad * Math.sin(F);
  const eps = 23.4397 * rad;
  const ra = Math.atan2(Math.sin(lambda) * Math.cos(eps) - Math.tan(beta) * Math.sin(eps), Math.cos(lambda));
  const dec = Math.asin(Math.sin(beta) * Math.cos(eps) + Math.cos(beta) * Math.sin(eps) * Math.sin(lambda));
  const sidereal = (280.16 + 360.9856235 * d) * rad + lon * rad;
  const H = sidereal - ra, phi = lat * rad;
  const el = Math.asin(Math.sin(phi) * Math.sin(dec) + Math.cos(phi) * Math.cos(dec) * Math.cos(H));
  const az = Math.atan2(Math.sin(H), Math.cos(H) * Math.sin(phi) - Math.tan(dec) * Math.cos(phi)) + Math.PI;
  // Phase: the angle between sun and moon seen from Earth, from their ecliptic longitudes.
  const sunL = (280.46646 + 0.98564736 * d) * rad;
  const lit = (1 - Math.cos(lambda - sunL)) / 2;
  return { azimuth: az / rad, elevation: el / rad, lit };
}
