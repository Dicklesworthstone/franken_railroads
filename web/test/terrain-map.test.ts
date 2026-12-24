import { test, expect } from "bun:test";
import { textureFrame } from "../src/national/map";
import { albers } from "../src/ride/geo";
import { readModel } from "../src/ride/model-pack";
import { inflate, type Overview, type Stop } from "../src/ride/relief";

const data = import.meta.dir + "/../data/";
const hash = (b: ArrayBuffer) => new Bun.CryptoHasher("sha256").update(b).digest("hex");

test("terrain_projection aligns the shaded map with the network at multiple zooms and aspect ratios", async () => {
  const path = data + "national/relief/";
  const m: { overview: Overview; stops: Stop[]; routes_sha256: string } = await Bun.file(path + "sources.json").json();
  const image = await Bun.file(path + "hills.png").arrayBuffer();
  expect(hash(image)).toBe(m.overview.sha256);
  expect(hash(await Bun.file(data + "national/routes.json").arrayBuffer())).toBe(m.routes_sha256);
  const header = new DataView(image);
  const width = header.getUint32(16), height = header.getUint32(20);
  expect([width * 1600, height * 1600]).toEqual([m.overview.width, m.overview.height]);
  for (const [w, h, scale] of [[1440, 900, .00017], [390, 844, .000066], [800, 600, .002]] as const) {
    for (const stop of m.stops) {
      const [east, north] = albers(stop.lon, stop.lat);
      const [u, v, du, dv] = textureFrame({ x: east, y: north, scale }, w, h, m.overview);
      expect(u).toBeGreaterThan(0);
      expect(v).toBeGreaterThan(0);
      expect(u).toBeLessThan(1);
      expect(v).toBeLessThan(1);
      for (const [x, y] of [[.5, .5], [w - .5, h - .5], [w / 2, h / 2]] as const) {
        const col = (u + (2 * x / w - 1) * du) * width, row = (v + (1 - 2 * y / h) * dv) * height;
        expect(m.overview.west + 1600 * col).toBeCloseTo(east + (x - w/2) / scale, 5);
        expect(m.overview.north - 1600 * row).toBeCloseTo(north + (h/2 - y) / scale, 5);
      }
    }
  }
  console.log("terrain_projection verified map and route hashes, 54 centre and edge projections, top-left UV orientation");
});

test("ride_first_picture rejects a substituted engine, a missing wheel or a missing windshield", async () => {
  const path = data + "ride/";
  const { files }: { files: Record<string, { file: string; sha256: string }> } = await Bun.file(path + "models.json").json();
  const roads = ["BNSF", "CN", "CPKC", "CSXT", "NS", "UP"];
  for (const road of roads) expect(files[road]).toBeDefined();
  expect(Object.keys(files)).toHaveLength(14);
  for (const [key, file] of Object.entries(files)) {
    const packed = await Bun.file(path + file.file).arrayBuffer();
    expect(hash(packed), key).toBe(file.sha256);
    const bytes = await inflate(packed);
    const model = readModel(bytes, key);
    expect(() => readModel(bytes, key === "UP" ? "BNSF" : "UP")).toThrow("Wrong rolling stock");
    if (key === "running") {
      expect(model.gear.map(g => g.x.length)).toEqual([3, 2]);
      const broken = bytes.slice();
      const index = Buffer.from(broken).indexOf("engine-wheel0");
      expect(index).toBeGreaterThan(8);
      new Uint8Array(broken)[index] = 65;
      expect(() => readModel(broken, key)).toThrow("engine-wheel0");
    } else {
      const counts = ["body0", "body1", "body2"].map(k => model.parts.find(p => p.name === k)!.index.length);
      expect(counts[0]).toBeGreaterThanOrEqual(counts[1]!);
      expect(counts[1]).toBeGreaterThanOrEqual(counts[2]!);
      expect(counts[2]).toBeGreaterThan(0);
    }
    if (roads.includes(key)) {
      expect(model.parts.some(p => p.texture === "road")).toBe(true);
      expect(model.parts.some(p => p.name === "glass")).toBe(true);
      const missing = bytes.slice();
      const pane = Buffer.from(missing).indexOf('"glass"');
      expect(pane).toBeGreaterThan(8);
      new Uint8Array(missing)[pane + 1] = "c".charCodeAt(0);
      expect(() => readModel(missing, key)).toThrow("glass");
    }
  }
  console.log("ride_first_picture verified six railroad engines, seven car families, running gear and wrong-identity controls");
});
