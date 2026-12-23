/**
 * Casts the 3D stage's train parts ahead of time (src/stage/kits.ts) and writes data/stage/kits.bin.gz.
 *
 *   bun run build && bun run serve &
 *   node scripts/kit_bake.mjs http://127.0.0.1:8791/
 *   bun run build
 *
 * It opens the built page with kits.ts recording, then visits every scene, every choice and every camera shot, so
 * each part a visitor can bring on is cast once by the page's own code. The file names the model code it came from;
 * the build leaves it out when that code changes. PLAYWRIGHT and CHROME say where playwright-core and Chrome are.
 *
 * Then it makes what only the simulator's 3D view shows, the way that view does: each railroad's engines, written
 * to data/stage/kits-<road>.bin.gz for a train of that road alone to fetch, and the extra cars, to kits-fleet.bin.gz.
 * The road shells are the largest parts there are, and the home page never shows them. ONLY=roads makes just these.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const url = process.argv[2] ?? "http://127.0.0.1:8791/";
const { chromium } = await import(process.env.PLAYWRIGHT ?? "/dp/franken_mining/web/node_modules/playwright-core/index.mjs");
const browser = await chromium.launch({ executablePath: process.env.CHROME, channel: process.env.CHROME ? undefined : "chrome", args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const problems = [];
page.on("pageerror", (e) => problems.push(String(e)));
page.on("console", (m) => m.type() === "error" && problems.push(m.text()));
await page.addInitScript(() => (window.__frrBake = true));
await page.goto(url, { waitUntil: "load", timeout: 120_000 });
const stage = page.locator("[data-scene]").first();
await page.waitForFunction(() => document.querySelector("[data-solved]") && window.__frrKits, null, { timeout: 300_000 });
/** Waits until the stage has finished the run it was asked for. */
const settled = async () => {
  await page.waitForTimeout(150);
  await page.waitForFunction(() => !document.querySelector("[data-frame][data-busy]"), null, { timeout: 300_000 });
};
const onlyRoads = process.env.ONLY === "roads";
const here = dirname(fileURLToPath(import.meta.url));
const tabs = onlyRoads ? [] : await page.locator("[role='tab'][data-scene]").all();
let steps = 0;
for (const tab of tabs) {
  await tab.click();
  await settled();
  const scene = await tab.getAttribute("data-scene");
  for (const button of await page.locator(`[data-for="${scene}"] [data-knob] button`).all()) {
    if (!(await button.isVisible()) || (await button.isDisabled())) continue;
    await button.click();
    await settled();
    steps++;
  }
  for (const shot of await page.locator("[data-shot]").all()) {
    if (!(await shot.isVisible())) continue;
    await shot.click();
    await page.waitForTimeout(400);
    steps++;
  }
}
await stage.scrollIntoViewIfNeeded();
/*
 * What the twin's trains add to the scenes, each in a file of its own: a railroad's engines (a consist has two to
 * five, numbered from 0, each lettered with its number), and the extra cars of data/national/fleet.json. Made after
 * the scenes, so each file holds only what it adds. No part of one is kept whole: the shells are quick to cast for
 * their size, and the lettering makes its own materials; the files are their thinned levels.
 */
const roads = [...new Set(JSON.parse(readFileSync(join(here, "../data/national/routes.json"), "utf8")).routes.map((r) => r.road))].sort();
const fleet = JSON.parse(readFileSync(join(here, "../data/national/fleet.json"), "utf8"));
const extras = [...roads.map((road) => [road, [0, 1, 2, 3, 4].map((unit) => ({ unit, road }))]), ["fleet", fleet.map((model) => ({ unit: null, model }))]];
for (const [name, bodies] of extras) {
  const made = await page.evaluate((bodies) => {
    const { parts, bytes } = window.__frrKits.alone(bodies);
    let s = "";
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return { parts, base64: btoa(s) };
  }, bodies);
  const raw = Buffer.from(made.base64, "base64"), packed = gzipSync(raw, { level: 9 }), file = join(here, `../data/stage/kits-${name}.bin.gz`);
  writeFileSync(file, packed);
  console.log(`${name}: ${made.parts.length} parts, ${made.parts.reduce((s, p) => s + p.ms, 0).toFixed(0)} ms of casting; ${(raw.length / 1e6).toFixed(2)} MB, ${(packed.length / 1e6).toFixed(2)} MB gzipped, written to ${file}`);
}
if (onlyRoads) {
  await browser.close();
  if (problems.length) console.log(`The page reported:\n  ${problems.join("\n  ")}`);
  process.exit(problems.length ? 1 : 0);
}
// A whole part is kept where casting it costs at least this many milliseconds per megabyte it adds to the file.
const rate = +(process.env.MS_PER_MB ?? 250);
const parts = await page.evaluate(() => window.__frrKits.parts());
const keep = parts.filter((p) => !p.why && p.ms >= 15 && p.ms / (p.bytes / 1e6) >= rate).map((p) => p.key);
const { kept, base64 } = await page.evaluate((keys) => {
  const k = window.__frrKits, bytes = k.pack(k.source, keys);
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return { kept: bytes.length, base64: btoa(s) };
}, keep);
await browser.close();
const raw = Buffer.from(base64, "base64"), packed = gzipSync(raw, { level: 9 });
const file = join(dirname(fileURLToPath(import.meta.url)), "../data/stage/kits.bin.gz");
writeFileSync(file, packed);
const saved = parts.filter((p) => keep.includes(p.key)).reduce((s, p) => s + p.ms, 0), all = parts.reduce((s, p) => s + p.ms, 0);
console.log(`${steps} choices and shots visited. ${keep.length} of ${parts.length} parts kept whole: ${saved.toFixed(0)} of ${all.toFixed(0)} ms of casting (a part cast inside another counts in both).`);
console.log(`${(kept / 1e6).toFixed(2)} MB, ${(packed.length / 1e6).toFixed(2)} MB gzipped, written to ${file}`);
for (const p of parts.sort((a, b) => b.ms - a.ms)) console.log(`${keep.includes(p.key) ? "kept" : "cast"} ${p.ms.toFixed(0).padStart(6)} ms ${(p.bytes / 1e6).toFixed(2).padStart(6)} MB  ${p.key}${p.why ? ` (${p.why})` : ""}`);
if (problems.length) console.log(`The page reported:\n  ${problems.join("\n  ")}`);
