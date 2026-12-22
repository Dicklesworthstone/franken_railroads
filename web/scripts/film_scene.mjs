// node scene.mjs <hash> <outdir> <slider> <from> <to> <step> [button to press first] : film one simulator scene by its own clock
import { chromium } from "/dp/franken_mining/web/node_modules/playwright-core/index.mjs";
import { mkdirSync, writeFileSync } from "node:fs";
const [, , hash, out, slider, a, z, step, press] = process.argv;
mkdirSync(out, { recursive: true });
const exe = `${process.env.HOME}/Library/Caches/ms-playwright/chromium-1255/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing`;
const b = await chromium.launch({ executablePath: exe, args: ["--use-angle=metal", "--enable-gpu"] });
const p = await b.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
p.on("pageerror", (e) => console.error("pageerror", e.message));
await p.goto(`file:///Users/jemanuel/projects/franken_railroads/web/data/simulator.html#${hash}`);
await p.locator('#stage canvas[data-ready="true"]').waitFor({ timeout: 45000 });
await p.waitForTimeout(800);
if (press) await p.evaluate((id) => document.getElementById(id).click(), press);
await p.waitForTimeout(600);
await p.addStyleTag({ content: "#stage{position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;max-height:none!important;z-index:99999;border-radius:0!important;border:0!important}#stage>:not(canvas):not(:has(canvas)){visibility:hidden!important}" });
await p.evaluate(() => new Promise((r) => { dispatchEvent(new Event("resize")); setTimeout(r, 500); }));
const range = await p.evaluate((id) => { const s = document.getElementById(id); return [s.min, s.max, s.value, s.offsetParent !== null]; }, slider);
console.log(hash, slider, JSON.stringify(range));
const rows = [];
let n = 0;
for (let v = +a; v <= +z; v += +step, n++) {
  rows.push(await p.evaluate(([id, x]) => {
    const s = document.getElementById(id);
    s.value = String(x);
    s.dispatchEvent(new Event("input", { bubbles: true }));
    s.dispatchEvent(new Event("change", { bubbles: true }));
    return new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => {
      const t = (q) => document.querySelector(q)?.innerText?.replace(/\s+/g, " ").trim() ?? "";
      r({ time: t("#traceTime"), title: document.getElementById("title")?.textContent, left: document.getElementById("leftLoad")?.textContent, right: document.getElementById("rightLoad")?.textContent, panels: ["#ridePanel", "#drivePanel", "#wheelPanel", "#airPanel", "#tracePanel"].map((q) => t(q).slice(0, 700)) });
    })));
  }, [slider, v]));
  await p.locator("#stage").screenshot({ path: `${out}/f${String(n).padStart(3, "0")}.jpg`, type: "jpeg", quality: 92 });
}
writeFileSync(`${out}/rows.json`, JSON.stringify(rows));
console.log(hash, "frames", n);
await b.close();
