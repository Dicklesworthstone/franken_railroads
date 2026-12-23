/**
 * Cuts the data for the home page's 3D stage out of the pinned simulator page (data/simulator.html):
 * the route, the locomotive, a few cars, and the USGS ground along the line.
 *
 *   bun scripts/stage_data.ts
 *
 * data/stage/line.json   the route's profile and curve, the engine and five rated cars
 * data/stage/ground.bin  380 one-kilometre tiles of ground heights, each gzipped on its own, and far.bin
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const html = readFileSync(join(root, "data/simulator.html"), "utf8");
const read = (id: string) => JSON.parse(html.split(`id="${id}">`)[1]!.split("</script>")[0]!);
const { engine, models } = read("payload");
const { route, terrain } = read("relief");

const CARS = ["28600-gallon-crude-oil-tank-car", "5400-grain-covered-hopper", "2900-open-top-hopper", "60-plate-f-boxcar", "52-mill-gondola"];
const cars = CARS.map((id) => {
  const m = models.find((x: any) => x.id === id);
  if (!m) throw Error(`No ${id} among the rated cars`);
  return { id, model: m.model, family: m.family, size: m.size, dimensions: m.dimensions, source: { url: m.source.url } };
});
const { source: _, ratings: __, ...loco } = engine;

/** Whole centimetres, each as its change from the point before. The last station keeps its exact value. */
const path = route.path as number[][];
const deltas = (k: number) => {
  let last = 0;
  return path.map((p) => {
    const v = Math.round(p[k]! * 100), d = v - last;
    last = v;
    return d;
  });
};
const line = {
  edition: html.match(/BDX-\d{4}/)![0],
  end: path.at(-1)![0],
  path: [0, 1, 2, 3].map(deltas),
  knots: route.knots,
  arcs: route.arcs.map(({ id, source_nodes, reverse, tracks, miles, end_m }: any) => ({ id, source_nodes, reverse, tracks, miles, end_m })),
  cross: route.cross,
  grade_limit: route.grade_limit,
  engine: loco,
  cars,
};

/* Each tile also carries one row of its neighbours on every side, so slopes match across the joints. */
const EMPTY = -32768;
const n = terrain.size / terrain.step;
const decoded = new Map<string, Int16Array>();
for (const [key, text] of Object.entries(terrain.tiles as Record<string, string>)) {
  const bytes = Uint8Array.from(Buffer.from(text, "base64"));
  if (bytes.length !== 2 * (n + 1) ** 2) throw Error(`Tile ${key} is incomplete`);
  decoded.set(key, new Int16Array(bytes.buffer));
}
function height(i: number, j: number, x: number, y: number) {
  if (x < 0) (i--, (x += n));
  if (x > n) (i++, (x -= n));
  if (y < 0) (j--, (y += n));
  if (y > n) (j++, (y -= n));
  return decoded.get(`${i},${j}`)?.[y * (n + 1) + x] ?? EMPTY;
}
const wide = n + 3;
const packed: { key: string; data: Uint8Array }[] = [];
for (const key of decoded.keys()) {
  const [i, j] = key.split(",").map(Number) as [number, number];
  const at = (x: number, y: number) => height(i, j, x - 1, y - 1);
  const out = new Uint8Array(2 * wide * wide);
  for (let y = 0, k = 0; y < wide; y++)
    for (let x = 0; x < wide; x++, k++) {
      const guess = x && y ? at(x - 1, y) + at(x, y - 1) - at(x - 1, y - 1) : x ? at(x - 1, y) : y ? at(x, y - 1) : 0;
      const e = ((at(x, y) - guess) << 16) >> 16;
      const z = ((e << 1) ^ (e >> 15)) & 0xffff;
      out[k] = z & 255;
      out[k + wide * wide] = z >> 8;
    }
  packed.push({ key, data: Bun.gzipSync(out, { level: 9 }) });
}
// The mountains around it all, which far_ground.py cuts from the same survey, go along as one more tile.
packed.push({ key: "far", data: readFileSync(join(root, "data/stage/far.bin")) });
const index = JSON.stringify(packed.map(({ key, data }) => [key, data.length]));
const head = new TextEncoder().encode(index);
const total = packed.reduce((s, p) => s + p.data.length, 0);
const file = new Uint8Array(4 + head.length + total);
new DataView(file.buffer).setUint32(0, head.length, true);
file.set(head, 4);
let at = 4 + head.length;
for (const { data } of packed) {
  file.set(data, at);
  at += data.length;
}
mkdirSync(join(root, "data/stage"), { recursive: true });
writeFileSync(join(root, "data/stage/line.json"), JSON.stringify(line));
writeFileSync(join(root, "data/stage/ground.bin"), file);
const text = JSON.stringify(line);
console.log(`${line.edition}: ${path.length} points and ${cars.length} cars in ${(text.length / 1024).toFixed(0)} KB (${(Bun.gzipSync(new TextEncoder().encode(text)).length / 1024).toFixed(0)} KB gzipped)`);
console.log(`${packed.length} tiles in ${(file.length / 1024).toFixed(0)} KB, ${(total / packed.length / 1024).toFixed(1)} KB each`);
