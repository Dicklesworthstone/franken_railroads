/**
 * Films the train behind the home page's headline: the solved run over Tehachapi, from a running build of the
 * site. Each frame is the average of several moments while the shutter is open, so what moves is blurred by as
 * much as it moved. The end dissolves into the start; the camera rides with the engine, so only the land changes.
 *
 *   node scripts/hero_film.mjs <address of a running build> <new file for the uncompressed film, .mkv>
 *   node scripts/hero_film.mjs --cut <that file>
 *
 * The first takes a few minutes. The second writes media/dusk.mp4 and its first frame as media/dusk.webp,
 * media/dusk-960.webp and data/stills/dusk.jpg.
 * PLAYWRIGHT is the playwright-core module to use, and CHROME the browser.
 */
import { execFileSync, spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const FILM = { wide: 1920, high: 1080, rate: 30, seconds: 10, dissolve: 1, moments: 10, shutter: 0.5 };
/** Metres along the line where it starts, and the camera: metres back from the coupler and up, then along, across and up from there, and the zoom. */
const FROM = 61_365, CAMERA = [17.5, 0.6, 30.5, 10, 2.4, 1.36];
const frames = (FILM.seconds + FILM.dissolve) * FILM.rate;

const [, , url, file] = process.argv;
if (!url || !file) throw Error("Give the address of a running build and a file for the film.");
if (url === "--cut") cut(file);
else await film();

async function film() {
  if (existsSync(file)) throw Error(`${file} is already there.`);
  const { chromium } = await import(process.env.PLAYWRIGHT ?? "/dp/franken_mining/web/node_modules/playwright-core/index.mjs");
  const browser = await chromium.launch({ executablePath: process.env.CHROME, channel: process.env.CHROME ? undefined : "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
  const { wide, high } = FILM;
  const page = await (await browser.newContext({ viewport: { width: wide, height: high + 100 }, reducedMotion: "reduce" })).newPage();
  page.on("pageerror", (e) => console.error("page error", e.message));
  await page.goto(url);
  await page.evaluate(() => document.getElementById("fig-stage").scrollIntoView());
  await page.waitForFunction(() => window.__stage && document.querySelector(".twin.live"), null, { timeout: 60_000 });
  await page.addStyleTag({ content: `.twin-side,.view-top,.view-low,.wipe,.pins,.wait{display:none!important}.view{height:${high}px!important}.twin-stage{width:${wide}px!important;max-width:none!important}` });
  await page.waitForTimeout(500);
  const size = await page.evaluate(async ({ from, camera }) => {
    const { stage, place, shoot } = window.__stage, { view } = stage;
    stage.play(false);
    view.dusk = true;
    view.whole();
    view.quality.pixels = 1e8;
    dispatchEvent(new Event("resize"));
    stage.seek(stage.when(from));
    shoot("rail", 0);
    view.rig.go(() => stage.beside(...camera), 0);
    place(1, true);
    view.resize();
    await stage.settle();
    await new Promise((next) => setTimeout(next, 1500));
    await stage.settle();
    // From here on the film keeps the time.
    cancelAnimationFrame(view.request);
    view.wake = () => {};
    stage.playing = true;
    const gl = view.renderer.getContext(), w = gl.drawingBufferWidth, h = gl.drawingBufferHeight;
    const one = new Uint8Array(w * h * 4), sum = new Float32Array(w * h * 3), out = new Uint8Array(w * h * 3);
    const linear = Float32Array.from({ length: 256 }, (_, i) => (i / 255 <= 0.04045 ? i / 255 / 12.92 : ((i / 255 + 0.055) / 1.055) ** 2.4));
    const shown = Uint8Array.from({ length: 65_536 }, (_, i) => Math.round(255 * (i / 65_535 <= 0.0031308 ? (i / 65_535) * 12.92 : 1.055 * (i / 65_535) ** (1 / 2.4) - 0.055)));
    window.__frame = async (n, { rate, moments, shutter }) => {
      if (n % rate === 0) await stage.settle();
      sum.fill(0);
      const step = shutter / rate / moments, rest = (1 - shutter) / rate;
      for (let k = 0; k < moments; k++) {
        view.step(performance.now(), (step + (k ? 0 : rest)) / stage.rate(stage.time));
        gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, one);
        for (let i = 0, j = 0; j < sum.length; i += 4, j += 3) {
          sum[j] += linear[one[i]];
          sum[j + 1] += linear[one[i + 1]];
          sum[j + 2] += linear[one[i + 2]];
        }
      }
      // The picture comes bottom row first.
      for (let y = 0; y < h; y++)
        for (let x = 0, a = y * w * 3, b = (h - 1 - y) * w * 3; x < w * 3; x++) out[b + x] = shown[Math.round((sum[a + x] / moments) * 65_535)];
      let text = "";
      for (let i = 0; i < out.length; i += 32_766) text += btoa(String.fromCharCode(...out.subarray(i, i + 32_766)));
      return text;
    };
    return [w, h];
  }, { from: FROM, camera: CAMERA });
  if (size[0] !== wide || size[1] !== high) throw Error(`The picture is ${size.join(" by ")}, not ${wide} by ${high}.`);
  const coder = spawn("ffmpeg", ["-v", "error", "-n", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", `${wide}x${high}`, "-r", String(FILM.rate), "-i", "-", "-c:v", "ffv1", file], { stdio: ["pipe", "inherit", "inherit"] });
  const began = Date.now();
  for (let n = 0; n < frames; n++) {
    const text = await page.evaluate(([n, how]) => window.__frame(n, how), [n, FILM]);
    if (!coder.stdin.write(Buffer.from(text, "base64"))) await new Promise((next) => coder.stdin.once("drain", next));
    if (n % 30 === 29) console.log(`${n + 1} of ${frames} frames, ${((Date.now() - began) / 1000).toFixed(0)} s`);
  }
  coder.stdin.end();
  const code = await new Promise((done) => coder.on("close", done));
  await browser.close();
  if (code) throw Error(`ffmpeg stopped with ${code}`);
  console.log(file);
}

function cut(from) {
  const { seconds: long, dissolve: d } = FILM, run = (tool, ...args) => execFileSync(tool, args, { stdio: ["ignore", "inherit", "inherit"] });
  // It starts after the part that the end dissolves into, so the last frame leads to the first.
  const loop = `[0]split=3[a][b][c];[a]trim=${d}:${long},setpts=PTS-STARTPTS[body];[b]trim=${long}:${long + d},setpts=PTS-STARTPTS[end];[c]trim=0:${d},setpts=PTS-STARTPTS[start];[end][start]blend=all_expr='A*(1-(N+0.5)/${d * FILM.rate})+B*((N+0.5)/${d * FILM.rate})'[turn];[body][turn]concat=n=2,scale=1600:900:flags=lanczos,format=yuv420p[out]`;
  run("ffmpeg", "-v", "error", "-y", "-i", from, "-filter_complex", loop, "-map", "[out]", "-an", "-c:v", "libx264", "-preset", "veryslow", "-crf", "31", "-profile:v", "high", "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-movflags", "+faststart", join(web, "media/dusk.mp4"));
  const still = join(web, "data/stills/dusk.jpg");
  run("ffmpeg", "-v", "error", "-y", "-ss", String(d), "-i", from, "-frames:v", "1", "-q:v", "2", still);
  run("cwebp", "-quiet", "-q", "82", "-resize", "1600", "900", still, "-o", join(web, "media/dusk.webp"));
  run("cwebp", "-quiet", "-q", "80", "-resize", "960", "540", still, "-o", join(web, "media/dusk-960.webp"));
}
