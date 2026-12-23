/**
 * Photographs the pinned simulator's gears for its share card, with the solver's readings at that moment.
 *
 *   node scripts/simulator_still.mjs
 *
 * Writes data/stills/geared.jpg and data/stills/readings.json, from data/simulator.html.
 * PLAYWRIGHT is the playwright-core module to use, and CHROME the browser.
 */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

/** Just after the shaft's torque turns over, in the trial's own time. */
const MOMENT = 4.15075;
const { chromium } = await import(process.env.PLAYWRIGHT ?? "/dp/franken_mining/web/node_modules/playwright-core/index.mjs");
const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const browser = await chromium.launch({ executablePath: process.env.CHROME, channel: process.env.CHROME ? undefined : "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2 });
const ready = () => page.locator('#stage canvas[data-ready="true"]').waitFor({ timeout: 60_000 });
await page.goto(pathToFileURL(join(web, "data/simulator.html")).href + "#geared");
await ready();
await page.evaluate(() => document.getElementById("driveResolve").click());
await page.waitForFunction(() => !document.getElementById("microStep").hidden);

/** What the panel says at a step of the slider: the trial's time in seconds and the shaft's torque in newton metres. */
const read = (step) => page.evaluate((x) => {
  const slider = document.getElementById("microStep");
  if (x != null) {
    slider.value = String(x);
    slider.dispatchEvent(new Event("input", { bubbles: true }));
  }
  const words = document.getElementById("driveNow").innerText;
  return { words, last: +slider.max, step: +slider.value };
}, step);
const time = (words) => {
  const found = words.match(/([\d.]+) s\b/);
  if (!found) throw Error(`No time in "${words}"`);
  return +found[1];
};
let low = 0, high = (await read(null)).last;
while (low < high) {
  const middle = (low + high) >> 1;
  if (time((await read(middle)).words) < MOMENT - 1e-7) low = middle + 1;
  else high = middle;
}
const { words } = await read(low);
if (Math.abs(time(words) - MOMENT) > 1e-6) throw Error(`The slider stops at ${time(words)} s, not ${MOMENT} s: "${words}"`);
const torque = words.replace(/−/g, "-").match(/(-?[\d.,]+) (k?)N·m/);
if (!torque) throw Error(`No torque in "${words}"`);

// The scene alone, as large as the card needs it.
await page.addStyleTag({ content: "#stage{position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;max-height:none!important;z-index:99999;border-radius:0!important}#stage>:not(canvas){display:none!important}" });
await page.evaluate(() => dispatchEvent(new Event("resize")));
await page.waitForTimeout(1500);
await ready();
await page.locator("#stage").screenshot({ path: join(web, "data/stills/geared.jpg"), type: "jpeg", quality: 90, scale: "css" });
const geared = { frame: low, time: time(words), torque: +(+torque[1].replace(/,/g, "") * (torque[2] ? 1000 : 1)).toFixed(1) };
writeFileSync(join(web, "data/stills/readings.json"), JSON.stringify({ geared }));
console.log(words, geared);
await browser.close();
