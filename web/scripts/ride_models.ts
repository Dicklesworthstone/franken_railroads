/**
 * Offline. Run with Bun, FRR_CHROMIUM and FRR_PLAYWRIGHT_CORE, and a fresh
 * output directory. Geometries come from the same source as the stage kits.
 */
import { existsSync, readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { three } from "../src/three";

const root = resolve(import.meta.dir, "..");
const hash = (data: string) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);

export const modelCode = (() => {
  const files = new Set<string>(), queue = ["src/stage/train.ts", "src/stage/kits.ts"].map((f) => join(root, f));
  while (queue.length) {
    const file = queue.pop()!;
    if (files.has(file) || !existsSync(file)) continue;
    files.add(file);
    for (const [, spec] of readFileSync(file, "utf8").matchAll(/(?:from|import)\s*\(?\s*["'](\.{1,2}\/[^"']+)["']/g)) {
      const next = resolve(dirname(file), spec!);
      if (/\.(?:js|ts)$/.test(next) && !next.endsWith(".json")) queue.push(next);
      else if (existsSync(`${next}.ts`)) queue.push(`${next}.ts`);
    }
  }
  const threeFile = join(process.env.THREE ?? resolve(root, "../../franken_threed/upstream/three.js"), "build/three.module.js");
  const parts = [...files].sort().map((f) => `${f.slice(resolve(root, "..").length)}\n${readFileSync(f, "utf8")}`);
  return hash(parts.join("\n") + (existsSync(threeFile) ? readFileSync(threeFile, "utf8") : ""));
})();

export function rideStamp() {
  const input = new Bun.CryptoHasher("sha256").update(modelCode);
  for (const f of ["data/stage/line.json", "data/national/fleet.json", "scripts/ride_cast.ts", "scripts/ride_models.ts"])
    input.update(readFileSync(join(root, f)));
  const base = process.env.THREE ?? resolve(root, "../../franken_threed/upstream/three.js");
  input.update(readFileSync(join(base, "examples/jsm/libs/meshopt_simplifier.module.js")));
  return input.digest("hex");
}

if (import.meta.main) {
  const out = process.argv[2];
  if (!out) throw Error("Pass a new destination for the pack.");
  const version = rideStamp();
  const data = (name: string) => JSON.parse(readFileSync(join(root, "data", name + ".json"), "utf8"));
  const line = data("stage/line"), fleet = data("national/fleet");
  const roads = [...new Set<string>(data("national/routes").routes.map((r: any) => r.road))].sort();
  const result = await Bun.build({ entrypoints: [join(import.meta.dir, "ride_cast.ts")], plugins: [three], format: "iife", target: "browser" });
  if (!result.success) throw new AggregateError(result.logs, "Unable to bundle rolling stock");
  const { chromium } = await import(join(process.env.FRR_PLAYWRIGHT_CORE!, "index.mjs"));
  const browser = await chromium.launch({ executablePath: process.env.FRR_CHROMIUM });
  try {
    const page = await browser.newPage({ offline: true });
    page.on("pageerror", (e: Error) => console.error(e));
    await page.addScriptTag({ content: await result.outputs[0]!.text() });
    mkdirSync(out);
    const files: Record<string, { file: string; sha256: string }> = {};
    const cast = async (name: string, road: string, car?: any) => {
      const { data, parts } = await page.evaluate((args: any[]) => (window as any).castRide(...args), [line.engine, road, car]);
      const bytes = gzipSync(Buffer.from(data, "base64"), { level: 9 });
      const file = name.replaceAll(" ", "-") + ".bin.gz";
      files[name] = { file, sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex") };
      writeFileSync(join(out, file), bytes, { flag: "wx" });
      console.log(name, bytes.length, JSON.stringify(parts));
    };
    await cast("running", "");
    for (const road of roads) await cast(road, road);
    for (const car of [...line.cars, ...fleet]) await cast(car.family, "", car);
    if (rideStamp() !== version) throw Error("Train sources changed during the cast");
    writeFileSync(join(out, "models.json"), JSON.stringify({ version, files }, null, 2) + "\n", { flag: "wx" });
  } finally {
    await browser.close();
  }
}
