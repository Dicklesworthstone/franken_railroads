/**
 * Photographs the 3D stage for the scene tabs, the picture shown before it starts, and the share cards.
 *   node scripts/stage_stills.mjs <address of a running build> [scene …]
 * Writes media/scene-<id>.webp, media/scene-ride-wide.webp and data/stills/twin-<id>.png. The scene
 * "share" is the locomotive on the share card of the 3D chapter. Fails if a scene throws an error in the page.
 * PLAYWRIGHT is the playwright-core module to use, and CHROME the browser.
 */
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import(process.env.PLAYWRIGHT ?? "/dp/franken_mining/web/node_modules/playwright-core/index.mjs");
const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const [, , url, ...only] = process.argv;
if (!url) throw Error("Give the address of a running build.");
mkdirSync(join(web, "data/stills"), { recursive: true });

/** The moment, camera and divider for each picture. */
const SHOTS = {
  ride: { at: null, shot: "loop", split: 0.52 },
  power: { at: 6.35, shot: "train", split: 0 },
  brakes: { at: 7.5, shot: "train", split: 0 },
  slide: { at: 8, shot: "wheel", split: 0.52 },
  gears: { at: 4.145, shot: "gears", split: 0.6 },
  lift: { at: null, shot: "pair", split: 0.5 },
  /** For the share cards: the lead locomotive at dusk, half of it in x-ray. */
  share: { scene: "ride", at: null, shot: "rail", split: 0.45, dusk: true },
};
const browser = await chromium.launch({ executablePath: process.env.CHROME, channel: process.env.CHROME ? undefined : "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, reducedMotion: "reduce" })).newPage();
const faults = [];
page.on("pageerror", (e) => faults.push(e.message));
await page.goto(url);
await page.evaluate(() => document.getElementById("fig-stage").scrollIntoView());
await page.waitForFunction(() => window.__stage && document.querySelector(".twin.live"), null, { timeout: 60_000 });
// The picture alone, at the size of a wide card.
await page.addStyleTag({ content: ".twin-side,.view-top,.view-low,.wipe,.pins,.wait{display:none!important}.view{height:900px!important}.twin-stage{width:1600px}" });
for (const [id, s] of Object.entries(SHOTS)) {
  if (only.length && !only.includes(id)) continue;
  const scene = s.scene ?? id;
  await page.evaluate((scene) => document.getElementById(`scene-${scene}`).click(), scene);
  await page.waitForFunction((scene) => document.getElementById("fig-stage").dataset.solved === scene, scene, { timeout: 60_000 });
  // The stress in the teeth takes a few seconds more.
  if (scene === "gears") await page.waitForFunction(() => window.__stage.stage.teeth, null, { timeout: 60_000 });
  await page.waitForTimeout(400);
  await page.evaluate(async ({ scene, s }) => {
    const { stage, place, shoot } = window.__stage;
    stage.view.whole();
    stage.play(false);
    stage.view.dusk = !!s.dusk;
    if (scene === "ride") stage.seek(stage.when(stage.line.source.cross[1] + 6));
    else if (scene === "lift") stage.seek(stage.run.ride.events.filter((e) => e.side === "right").sort((a, b) => b.gap - a.gap)[0].at);
    else stage.seek(s.at);
    shoot(s.shot, 0);
    place(s.split, true);
    await stage.settle();
  }, { scene, s });
  await page.waitForTimeout(500);
  const png = join(web, `data/stills/twin-${id}.png`);
  await page.locator("[data-view]").screenshot({ path: png });
  if (id === "share") {
    console.log(id);
    continue;
  }
  execFileSync("cwebp", ["-quiet", "-q", "80", "-resize", "480", "270", png, "-o", join(web, `media/scene-${id}.webp`)]);
  if (id === "ride") execFileSync("cwebp", ["-quiet", "-q", "80", png, "-o", join(web, "media/scene-ride-wide.webp")]);
  console.log(id);
}
await browser.close();
if (faults.length) throw Error(`The page threw ${faults.length} errors: ${[...new Set(faults)].join("; ")}`);
