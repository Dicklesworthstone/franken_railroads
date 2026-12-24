/** Offline checks against the actual packaged map plus controlled gaps. */
import { test, expect } from "bun:test";
import { albers, lonLat, tileXY } from "../src/ride/geo";
import { Grid, decodeRelief, inflate, type Stop } from "../src/ride/relief";
import { approach, bankOffset, bridgeGaps, heightAt, intervals, LineIndex } from "../src/ride/terrain-mesh";
import { profile, readings, groundInfo } from "../src/ride/profile";
import { planting } from "../src/ride/landscape";

const directory = import.meta.dir + "/../data/national/relief/";
const manifest: { stops: Stop[]; sources: Record<string, {
  status: number; file: string; tile_sha256: string; suspect?: number; missing?: number;
}> } = await Bun.file(directory + "sources.json").json();
const size = 512;
const fraction = (tile: number, pixel: number) => (tile + (pixel + .5) / size) / 256;
const digest = (bytes: ArrayBuffer) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const dem = async (x: number, y: number, z = 8) =>
  inflate(await Bun.file(directory + `dem-${z}-${x}-${y}.bin.gz`).arrayBuffer());

test("terrain_support labels only layers supported at the current position", () => {
  const missing = { height: null, grade: null };
  const pixel = groundInfo(missing, "partial", "available", false, true);
  expect(pixel.status).toBe("Elevation partial · Aerial photos available");
  expect(pixel.feet).toBe("unavailable");
  expect(pixel.percent).toBe("unavailable");
  const broad = groundInfo(missing, "loading", "unavailable", true, false);
  expect(broad.status).toBe("Regional relief · Aerial photos unavailable");
  expect(broad.feet).toBe("loading");
  const local = groundInfo({ height: 0, grade: null }, "partial", "unavailable", false, true);
  expect(local.status).toBe("Fine elevation · Aerial photos unavailable");
  expect(local.feet).toBe("0 ft above sea level");
  expect(local.percent).toBe("unavailable");
  console.log("terrain_support checked an isolated fine pixel, a regional fallback and a supported sea-level fit");
});

test("terrain_projection follows the route north, interpolates four neighbours and honours pixel centres", () => {
  // The map origin and the direction north are known independently of the inverse transform.
  const origin = lonLat(0, 0);
  expect(origin[0]).toBeCloseTo(-96, 10);
  expect(origin[1]).toBeCloseTo(23, 10);
  for (const { lon, lat } of manifest.stops) {
    const [x, y] = albers(lon, lat);
    const [u, v] = tileXY(...lonLat(x, y), 8);
    expect(u).toBeCloseTo((lon + 180) / 360 * 256, 9);
    expect(v).toBeCloseTo(128 * (1 - Math.asinh(Math.tan(lat * Math.PI / 180)) / Math.PI), 9);
    expect(tileXY(...lonLat(x, y + 4096), 8)[1]).toBeLessThan(v);
  }
  const grid = new Grid(8);
  const fill = (x: number, y: number, h: number) => grid.set(x, y, new Float32Array(size * size).fill(h));
  fill(41, 96, -16);
  fill(42, 96, 0);
  fill(41, 97, 20);
  const u = 42 / 256, v = 97 / 256;
  expect(grid.sample(u, v)).toBeNaN(); // A whole missing neighbour, even with three usable samples.
  expect(grid.sample(fraction(41, 511), fraction(96, 511))).toBe(-16);
  expect(grid.sample(fraction(42, 0), fraction(96, 511))).toBe(0);
  fill(42, 97, 40);
  expect(grid.sample(u, v)).toBe(11);
  expect(grid.sample(u, fraction(96, 511))).toBe(-8);
  expect(grid.sample(u, fraction(97, 0))).toBe(30);
  expect(grid.sample(fraction(41, 511), v)).toBe(2);
  console.log("terrain_projection checked six places, three- and four-way support, negative height, zero and orientation");
});

test("terrain_support agrees with independent GeoTIFF samples and rejects wrong addresses and corrupt data", async () => {
  // Samples read directly from the saved point TIFFs, before the web predictor.
  const raw = await dem(42, 97);
  const grid = decodeRelief(raw, 8, 42, 97);
  expect([grid[283 * size + 237], grid[283 * size + 238], grid[284 * size + 237], grid[284 * size + 238]])
    .toEqual([1983, 2018, 2020, 2100]);
  expect(grid[318 * size + 341]).toBeNaN(); // The isolated -4079 m Sierra spike.
  const fine = decodeRelief(await dem(1358, 3121, 13), 13, 1358, 3121);
  expect(Math.abs(fine[387 * size + 445]! - 2021.807861328125)).toBeLessThanOrEqual(1 / 32);
  const regional = new Grid(8);
  regional.set(42, 97, grid);
  expect(regional.sample(fraction(42, 341), fraction(97, 318))).toBeNaN();
  expect(regional.sample(fraction(42, 340.5), fraction(97, 318))).toBeNaN();
  expect(() => decodeRelief(raw, 8, 43, 97)).toThrow("Wrong elevation grid");
  expect(() => decodeRelief(raw, 8, 42, 98)).toThrow("Wrong elevation grid");
  expect(() => decodeRelief(raw.slice(0, -1), 8, 42, 97)).toThrow("Wrong elevation grid");
  for (const offset of [3, 8, 9]) {
    const corrupt = raw.slice();
    new Uint8Array(corrupt)[offset] = 255;
    expect(() => decodeRelief(corrupt, 8, 42, 97)).toThrow("Wrong elevation grid");
  }
  console.log("terrain_support checked pre-pack samples, masked spike, changed x/y, size, signature, zoom and units");
});

test("terrain_support verifies every packaged digest and decoded support mask", async () => {
  let grids = 0, photos = 0, regional = 0, withheld = 0;
  for (const [key, item] of Object.entries(manifest.sources)) {
    expect(item.status, key).toBe(200);
    const bytes = await Bun.file(directory + item.file).arrayBuffer();
    expect(digest(bytes), item.file).toBe(item.tile_sha256);
    if (key.startsWith("aerial-")) {
      photos++;
      continue;
    }
    const [, zoom, x, y] = /^dem-(\d+)-(\d+)-(\d+)\.tif$/.exec(key)!;
    const grid = decodeRelief(await inflate(bytes), Number(zoom), Number(x), Number(y));
    let holes = 0;
    for (let i = 0; i < grid.length; i++) if (!Number.isFinite(grid[i])) holes++;
    expect(holes, key).toBe(item.missing! + item.suspect!);
    withheld += holes;
    if (zoom === "8") regional++;
    grids++;
  }
  expect([regional, grids - regional, photos]).toEqual([398, 108, 108]);
  console.log("terrain_support verified", { regional, grids, photos, withheld });
}, 60_000);

test("terrain_scene draws relief without promoting regional or illustrated ground to a measured profile", async () => {
  const grid = new Grid(8);
  grid.set(42, 97, decodeRelief(await dem(42, 97), 8, 42, 97));
  const hill = (s: number) => grid.sample(fraction(42, 233 + s / 200), fraction(97, 283));
  const drawn = profile(4001, () => NaN, hill);
  expect(Math.max(...drawn.y) - Math.min(...drawn.y)).toBeGreaterThan(100);
  const reading = readings(drawn.y, drawn.valid, 850, 0);
  expect(reading).toEqual({ height: null, grade: null });
  expect(groundInfo(reading, "unavailable", "unavailable").feet).toBe("unavailable");
  const axis = Float32Array.of(0, 2, 8);
  const field = Float32Array.of(120, NaN, 160, NaN, NaN, NaN, 200, 270, 320);
  bridgeGaps(axis, field);
  expect(Array.from(field)).toEqual([120, 130, 160, 140, 165, 200, 200, 270, 320]);
  // The mesh has two planes per cell. A bilinear query floats above or below them.
  expect(heightAt(axis, field, .5, .5)).toBe(127.5);
  expect(heightAt(axis, field, 1.5, 1.5)).toBe(150);
  expect(heightAt(axis, field, 8, 8)).toBe(320);
  expect(heightAt(axis, field, 9, 0)).toBeNaN();
  const allMissing = new Float32Array(9).fill(NaN);
  bridgeGaps(axis, allMissing);
  expect(allMissing.every((v) => v === 0)).toBe(true);
  for (const coarse of [true, false]) {
    const points = intervals(coarse);
    const centre = points.indexOf(0);
    expect(points[centre + 1]).toBe(coarse ? 8 : 2);
    expect(points[centre - 1]).toBe(coarse ? -8 : -2);
    expect(points.at(-1)).toBeGreaterThanOrEqual(24_000);
    expect(points.every((p, i) => p === -points[points.length - 1 - i]! && (!i || p > points[i - 1]!))).toBe(true);
  }
  console.log("terrain_scene preserved Sierra relief, both triangle planes and a continuous drawing mesh across gaps");
});

test("terrain_scene places rail, cant, graded cut and illustrative plants on the correct side", () => {
  const line = new LineIndex(Float64Array.from({ length: 170 }, (_, j) => j - 85), new Float64Array(170));
  expect(line.nearest(-21.25, 4)).toEqual({ s: 63.75, d: 4 });
  expect(line.nearest(64.5, -8)).toEqual({ s: 149.5, d: -8 });
  expect(line.nearest(10, 100)).toBeNull();
  const half = 4.27 * 1.5, roll = .08;
  for (let index = 0; index < 4; index++) {
    const centre = index * 4.27 - half;
    for (const d of [-1.295, 0, 1.295])
      expect(bankOffset(centre + d, half, 4.27, 2.59, roll)).toBeCloseTo(d * Math.sin(roll), 9);
  }
  for (const step of [2, 4, 8]) {
    for (const side of [-1, 1]) {
      expect(approach(side * 3, 140, 100, 3.5, step)).toBeLessThan(100);
      expect(approach(side * (3.5 + step / 2), 140, 100, 3.5, step)).toBeLessThan(100);
      expect(approach(side * 24, 140, 100, 3.5, step)).toBeGreaterThan(100);
      expect(approach(side * 24, 50, 100, 3.5, step)).toBeCloseTo(89.59);
      expect(approach(side * 24, 99, 100, 3.5, step)).toBe(99);
    }
  }
  let pines = 0;
  for (let i = 0; i < 120; i++) {
    expect(planting(i, 20, true, -120, 39, 1900, 5, null)).toBeNull();
    expect(planting(i, 20, false, -120, 39, 1900, 32, null)).toBeNull();
    expect(planting(i, 20, true, -120, 39, 1900, 88, [40, 42, 100])).toBeNull();
    if (planting(i, 20, false, -120, 39, 1900, 88, [30, 80, 40])?.kind === "pine") pines++;
  }
  expect(pines).toBeGreaterThan(0);
  console.log("terrain_scene checked off-vertex projections, four track centres, cuts, fills, clearance and pine cover");
});
