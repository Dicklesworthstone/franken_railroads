/** Offline browser controls for the national ride. Local PNGs exercise the actual fetch,
 * Terrarium decoder, fit and renderer. Nothing here changes the train, clock or kernel. */
"use strict";
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { createServer } = require("node:http");
const { once } = require("node:events");
const { resolve, extname, join, sep } = require("node:path");
const { readFileSync, createReadStream, statSync, writeFileSync, appendFileSync } = require("node:fs");
const { crc32, deflateSync } = require("node:zlib");
const { chromium } = require(process.env.FRR_PLAYWRIGHT_CORE || "playwright-core");
const [step, build, dir] = process.argv.slice(2);
const root = resolve(build), types = { ".html": "text/html", ".json": "application/json", ".js": "text/javascript",
  ".css": "text/css", ".wasm": "application/wasm", ".woff2": "font/woff2", ".svg": "image/svg+xml" };
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
const event = (name, data) => appendFileSync(join(dir, "events.jsonl"), JSON.stringify({ name, utc: new Date().toISOString(), data }) + "\n");
const assets = {}, external = {}, errors = [], cases = [], fixtures = new Map();
const server = createServer((req, res) => {
  const path = new URL(req.url, "http://127.0.0.1").pathname;
  const file = resolve(root, "." + decodeURIComponent(path) + (path.endsWith("/") ? "index.html" : ""));
  if (!file.startsWith(root + sep) || !statSync(file, { throwIfNoEntry: false })?.isFile()) return res.writeHead(404).end();
  assets[path] ??= sha(readFileSync(file));
  res.writeHead(200, { "Content-Type": types[extname(file)] || "application/octet-stream", "Cache-Control": "no-store" });
  createReadStream(file).on("error", (err) => res.destroy(err)).pipe(res);
});
let origin;
const line = /\/assets\/line\.[a-f\d]+\.json$/;
const timeout = 360000;
function record(name, data) {
  console.log(name, data.renderer, data.route || "", data.status || "");
  cases.push({ name, ...data });
  event(name, data);
}

function chunk(name, data) {
  const b = Buffer.alloc(12 + data.length);
  b.writeUInt32BE(data.length);
  b.write(name, 4);
  data.copy(b, 8);
  b.writeUInt32BE(crc32(b.subarray(4, -4)), b.length - 4);
  return b;
}
/** 256² true RGB. The eastward ramp is 1/16 metre per pixel at every supplied zoom. */
function png(key, offset) {
  if (fixtures.has(key)) return fixtures.get(key);
  const header = Buffer.alloc(13), raw = Buffer.alloc(256 * 769);
  header.writeUInt32BE(256); header.writeUInt32BE(256, 4); header.set([8, 2], 8);
  for (let y = 0; y < 256; y++) for (let x = 0; x < 256; x++) {
    const rgb = key === "aerial" ? (((x >> 5) ^ (y >> 5)) & 1 ? 0x708336 : 0x4e762d)
      : key === "ramp" + offset ? 0x800000 + (256 + offset * 16) * 256 + x * 16 : 0x800000;
    raw.writeUIntBE(rgb, y * 769 + 1 + x * 3, 3);
  }
  const bytes = Buffer.concat([Buffer.from("89504e470d0a1a0a", "hex"), chunk("IHDR", header),
    chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
  fixtures.set(key, bytes);
  writeFileSync(join(dir, key + ".png"), bytes, { flag: "wx" });
  return bytes;
}

async function locomotivePaint(bytes) {
  // For the two pinned BNSF chase cameras the rectangles are on the
  // lead hood and second engine. Exclude sky, track, vegetation and the HUD.
  const image = await createImageBitmap(new Blob([Uint8Array.fromBase64(bytes)], { type: "image/png" }));
  const { width, height } = image;
  const ctx = new OffscreenCanvas(width, height).getContext("2d");
  ctx.drawImage(image, 0, 0);
  image.close();
  const areas = width === 1440 ? [[610, 419, 154, 44], [958, 391, 84, 27]]
    : [[133, 404, 91, 26], [321, 389, 38, 19]];
  const panels = areas.map(([x, y, w, h]) => {
    const { data } = ctx.getImageData(x, y, w, h);
    let orange = 0, red = 0, black = 0;
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i], g = data[i + 1], b = data[i + 2];
      if (r >= 80 && r - b >= 55 && g > 0.22 * r && g < 0.73 * r && g > b + 9) orange++;
      if (r >= 80 && r - b >= 55 && g < r * 0.15) red++;
      if (r + g + b < 42) black++;
    }
    return { x, y, pixels: w * h, orange, red, black };
  });
  return { width, height, panels };
}

async function visit(browser, width, gpu, run) {
  const context = await browser.newContext({ viewport: { width, height: width === 390 ? 844 : 900 },
    reducedMotion: "reduce", serviceWorkers: "block" });
  const page = await context.newPage();
  const mode = { height: "", photo: false, neighbor: null, lineError: false, fallback: true };
  const renderer = gpu ? "WebGPU" : "WebGL2";
  page.setDefaultTimeout(timeout);
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("response", (r) => {
    if (r.status() >= 400 && !(line.test(r.url()) && r.status() === 503)) errors.push(`${r.status()} ${r.url()}`);
  });
  if (!gpu) await page.addInitScript(() => Object.defineProperty(navigator, "gpu", { value: undefined }));
  // Hold a real line response after its bytes reach the browser, before the awaiting view
  // can consume them. An aborted fetch is exercised separately. Late settlement is explicit.
  await page.addInitScript(() => {
    const read = Response.prototype.json;
    window.witness = { holds: [], events: [], closed: [] };
    Response.prototype.json = async function (...args) {
      const data = await read.apply(this, args);
      if (!window.witness.hold || !/\/assets\/line\.[a-f\d]+\.json$/.test(this.url)) return data;
      const mode = window.witness.hold;
      window.witness.hold = "";
      const item = { mode, url: this.url, state: "waiting" };
      const wait = new Promise(resolve => { item.release = resolve; });
      window.witness.holds.push(item);
      await wait;
      item.state = "settled";
      if (mode === "failure") throw Error("Delayed model parse failed");
      return data;
    };
    const send = window.fetch;
    window.fetch = function (input, options) {
      if (/\/assets\/line\.[a-f\d]+\.json$/.test(String(input))) {
        const events = window.witness.events;
        events.push("line");
        options?.signal?.addEventListener("abort", () => events.push("abort"), { once: true });
      }
      return send.call(this, input, options);
    };
  });
  await context.route(/^https?:/, async (r) => {
    const u = new URL(r.request().url());
    if (u.origin === origin) {
      if (line.test(u.href) && mode.lineError) return r.fulfill({ status: 503, body: "Model unavailable" });
      // This suite exercises the actual Terrarium path, including absence,
      // genuine zero and a known ramp. Withhold *both* built layers first.
      if (/\/relief-[\da-z]+\/(?:dem-|aerial-)/.test(u.pathname)) {
        external["local.relief.blocked"] = (external["local.relief.blocked"] || 0) + 1;
        return r.abort("failed");
      }
      // The first successful launch on each page must still exercise the
      // full stage builder. Subsequent launches use the same cast as visitors.
      if (mode.fallback && /\/ride-running\.bin\./.test(u.pathname)) {
        mode.fallback = false;
        external["local.cast.blocked"] = (external["local.cast.blocked"] || 0) + 1;
        return r.abort("failed");
      }
      return r.continue();
    }
    const tile = u.pathname.match(/^\/elevation-tiles-prod\/terrarium\/(\d+)\/(\d+)\/(\d+)\.png$/);
    const photo = u.hostname === "basemap.nationalmap.gov" && u.pathname.includes("/USGSImageryOnly/");
    let key = null, offset = 0;
    if (tile && u.hostname === "s3.amazonaws.com") {
      const [z, x, y] = tile.slice(1).map(Number);
      if (mode.height === "hole" && z === 14) {
        mode.neighbor ??= [x, y];
        if (x === mode.neighbor[0] && y === mode.neighbor[1]) key = "zero";
      } else if (mode.height === "ramp") {
        mode.base ??= x / (2 ** z);
        offset = x - Math.floor(mode.base * (2 ** z));
        key = "ramp" + offset;
      } else if (mode.height === "zero") key = "zero";
    } else if (photo) {
      if (mode.photo) key = "aerial";
    } else errors.push("Unexpected request " + u.hostname);
    const name = u.hostname + (key ? ".fixture" : ".blocked");
    external[name] = (external[name] || 0) + 1;
    if (!key) return r.abort("failed");
    return r.fulfill({ contentType: "image/png", body: png(key, offset), headers: { "Access-Control-Allow-Origin": "*" } });
  });
  try {
    await page.goto(origin + "/simulator/?rdhour=14", { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => ["done", "failed"].includes(document.querySelector("[data-engine]")?.dataset.engine), null, { timeout: 1200000 });
    const summary = await page.locator("[data-ran]").textContent();
    event("week", { width, renderer, summary });
    assert.match(summary, /2,990 trips8,572,212 kernel events/);
    const trigger = page.locator("[data-ride-any]"), play = page.locator("[data-play]");
    const read = () => page.evaluate(() => {
      const el = (s) => document.querySelector(s);
      const state = window.__ride.state();
      return { ...state, renderer: window.__ride.renderer.backend.isWebGPUBackend ? "WebGPU" : "WebGL2",
        status: el("[data-r=coverage]").innerText, role: el("[data-r=coverage]").role,
        route: el("[data-r=route]").innerText, road: el(".rd-road").innerText,
        title: el("[data-r=title]").innerText, feet: el("[data-height]").textContent,
        percent: el("[data-grade]").textContent, note: el(".rd-note").textContent, tiles: window.__ride.tiles,
        canvases: document.querySelectorAll(".rd-canvas").length, modal: el("[data-ride]").matches(":modal"),
        hash: location.hash, paused: el("[data-play]").ariaPressed === "false",
        caption: el("[data-r=pause]").textContent,
        facts: el("[data-r=facts]").textContent,
        barFits: el(".rd-bar").clientWidth >= el(".rd-bar").scrollWidth,
        coverageVisible: el("[data-r=coverage]").checkVisibility(), focusInside: el("[data-ride]").contains(document.activeElement),
        scroll: document.documentElement.scrollWidth, width: innerWidth, events: window.witness.events.slice() };
    });
    const keyboard = async (el) => {
      await el.focus();
      await page.keyboard.press("Enter");
    };
    const panel = async (keys = false) => {
      const action = keys ? keyboard : (el) => el.click();
      if (!await trigger.isVisible()) await action(page.locator("[data-tab=about]"));
      await action(trigger);
    };
    const map = async () => {
      for (let r = 0; r < 22; r++) for (const [dx, dy] of [[0, r], [r, 0], [0, -r], [-r, 0]]) {
        const x = width / 2 + dx * 8, y = 450 + dy * 8;
        await page.mouse.move(x, y);
        const tip = page.locator(".nt-tip:not([hidden]) .nt-tip-train");
        if (!await tip.count()) continue;
        const target = await tip.textContent();
        await page.mouse.click(x, y);
        return target;
      }
      throw Error("No selectable train near map centre");
    };
    const ready = async (tag) => {
      await page.waitForFunction(() => document.querySelector(".rd-failed") || window.__ride?.state().frames >= 2);
      if (await page.locator(".rd-failed").count()) throw Error(await page.locator(".rd-failed").textContent());
      let result = await read();
      event("ready", { tag, result });
      assert.equal(result.models, firstOpening ? "stage" : "cast");
      firstOpening = false;
      assert.equal(result.renderer, renderer);
      if (!result.playing) {
        assert.equal(result.caption, "Replay");
        assert.ok((result.twin - result.start) * result.pace >= result.destination);
        const arrival = result;
        await page.locator("[data-r=pause]").click();
        // Replay rewinds the clock in the click handler. The locomotive
        // remains at the terminus until the next draw. Starting the motion
        // check there would require the train to travel past its last point.
        await page.waitForFunction(({ frames, twin, sHead }) => {
          const now = window.__ride?.state();
          return now?.playing && now.frames > frames && now.twin < twin && now.sHead < sHead;
        }, { frames: arrival.frames, twin: arrival.twin, sHead: arrival.sHead });
        result = await read();
        assert.equal(result.trace, arrival.trace);
        assert.ok(result.twin < arrival.twin && result.sHead < arrival.sHead, "Replay must show the approach before testing motion");
        event("approach", { tag, result });
      }
      await page.waitForFunction(({ s, t }) => {
        const now = window.__ride?.state();
        return now?.sHead > s && now.twin > t;
      }, { s: result.sHead, t: result.twin });
      return read();
    };
    let firstOpening = true;
    const leave = async (method, target = "panel") => {
      const before = await page.evaluate(() => {
        window.witness.closed = window.__ride ? [window.__ride] : [];
        return { clock: document.querySelector("[data-clock]").textContent, length: history.length };
      });
      if (method === "back") await page.goBack({ waitUntil: "commit" });
      else if (method === "escape") await page.keyboard.press("Escape");
      else await page.locator("[data-r=close]").click();
      await page.waitForFunction(() => location.hash !== "#ride" && document.querySelector("[data-ride]").hidden);
      const after = await page.evaluate(() => ({
        clock: document.querySelector("[data-clock]").textContent, play: document.querySelector("[data-play]").ariaPressed,
        length: history.length, target: document.activeElement.matches(".nt-map") ? "map" : document.activeElement.matches("[data-ride-any]") ? "panel" : "other",
        stale: !!window.__ride || !!document.querySelector(".rd-canvas,:modal") || document.documentElement.classList.contains("nt-riding"),
        events: window.witness.events.slice(), remaining: window.witness.closed.splice(0).map((r) => [r.state().phase, r.tiles.heights.pending, r.tiles.photos.pending]),
      }));
      event("leave", { method, before, after });
      assert.equal(after.target, target);
      assert.equal(after.stale, false);
      assert.equal(after.length, before.length);
      if (after.play === "false") assert.equal(after.clock, before.clock);
      for (const item of after.remaining) assert.deepEqual(item, ["closed", 0, 0]);
      return after;
    };
    const shot = async (name) => {
      const png = await page.screenshot({ path: join(dir, name + ".png") });
      if (!["panel", "both-missing", "recovered", renderer + "-" + width].includes(name)) return;
      const state = await read();
      assert.equal(state.road, "BNSF");
      assert.equal(state.mode, "chase");
      assert.equal(state.models, name === "recovered" ? "cast" : "stage");
      const paint = await page.evaluate(locomotivePaint, png.toString("base64"));
      event("locomotive_paint", { name, renderer, trace: state.trace, models: state.models, ...paint });
      assert.deepEqual([paint.width, paint.height], width === 1440 ? [1440, 900] : [390, 844]);
      for (const [i, body] of paint.panels.entries()) {
        assert(body.orange > body.pixels * .2 && body.red < body.pixels * .2 && body.black < body.pixels * .8,
          `${name} BNSF engine ${i + 1} lost its paint: ${JSON.stringify(body)}`);
      }
    };
    await run({ page, panel, map, play, read, leave, ready, mode, shot, keyboard, renderer, summary });
  } finally {
    await context.close();
  }
}

async function entries({ panel, map, ready, leave, shot }) {
  await panel();
  record("panel", await ready("panel"));
  await shot("panel");
  await leave("button");
  const target = await map();
  record("map", { ...await ready("map"), target });
  await leave("escape", "map");
}

async function layers({ page, panel, ready, read, leave, mode, shot }) {
  async function sample(label, road, height, photo) {
    if (road) await page.locator(`[data-road=${road}]`).click();
    Object.assign(mode, { height, photo });
    await panel();
    await ready(label);
    await page.locator("[data-r=sum]").click();
    await page.waitForSelector("[data-height]:visible");
    await page.locator("[data-r=pause]").click();
    await page.waitForFunction(([elevation, photo]) => {
      const text = document.querySelector("[data-r=coverage]").textContent;
      const ride = window.__ride, data = ride.state();
      return !data.playing && !data.land.building && !ride.tiles.photos.pending
        && !ride.tiles.heights.pending && !text.includes("loading") && (elevation !== "ramp" || data.panelAt.grade !== null)
        && (!photo || /photos (partial|available)/.test(text))
        && data.land.spacing === 2 && data.land.triangles > 0 && !data.land.why;
    }, [height, photo]);
    const sample = await read();
    if (road) assert.equal(sample.road, road);
    assert.ok(!sample.status.includes("loading"), sample.status);
    record(label, { ...sample, base: mode.base, neighbor: mode.neighbor });
    if (label === "both-missing" || label === "recovered" || label === "slope") await shot(label);
    if (label === "slope") {
      writeFileSync(join(dir, "longitudes.json"), JSON.stringify(await page.evaluate(() => window.__ride.longitudes())), { flag: "wx" });
      await page.locator(".rd [data-pace='60']").click();
      await page.locator("[data-r=pause]").click();
      await page.waitForFunction((from) => {
        const r = window.__ride.state();
        return r.panelAt.s >= from + 2850 && r.panelAt.grade !== null;
      }, sample.sHead);
      record("moved", { ...await read(), base: mode.base });
    }
    await leave("button");
  }
  // First failure and recovery are the same train, same instant and same page.
  await sample("both-missing", null, "", false);
  await sample("recovered", null, "zero", true);
  await sample("cached", null, "zero", true);
  await sample("imagery-only", "NS", "", true);
  await sample("slope", "CN", "ramp", false);
  await sample("missing-neighbor", "UP", "hole", false);
}

async function interrupt({ page, panel, play, ready, read, leave }) {
  await play.click();
  await panel();
  await ready("control");
  for (const camera of ["above", "lineside", "cab", "chase"]) {
    const start = (await read()).frames;
    await page.locator(`[data-cam=${camera}]`).click();
    await page.waitForFunction(([camera, frame]) => window.__ride.state().mode === camera && window.__ride.state().frames > frame + 1, [camera, start]);
    record(camera, await read());
  }
  await page.locator("[data-r=along]").press("End");
  await page.waitForFunction(() => window.__ride.state().focus > 1);
  await page.locator("[data-r=pause]").click();
  const still = await read();
  assert.equal(still.playing, false);
  await page.waitForFunction((start) => window.__ride.state().frames > start + 2, still.frames);
  const held = await read();
  assert.equal(held.twin, still.twin);
  assert.equal(held.sHead, still.sHead);
  record("pause", held);
  await page.locator("[data-r=seek]").press("Home");
  await page.waitForFunction((p) => window.__ride.state().sHead < p, held.sHead);
  record("seek", await read());
  await page.locator("[data-r=pause]").click();
  await page.waitForFunction(() => window.__ride.state().playing);
  assert.equal((await leave("button")).play, "true");
  await play.click();
  const delay = async (what, method) => {
    const i = await page.evaluate((what) => {
      window.witness.hold = what;
      return window.witness.holds.length;
    }, what);
    await panel();
    await page.waitForFunction((index) => window.witness.holds[index]?.state === "waiting", i);
    const closed = await leave(method);
    assert.equal(closed.events.at(-1), "abort");
    return async () => {
      await page.evaluate((i) => window.witness.holds[i].release(), i);
      await page.waitForFunction((index) => window.witness.holds[index]?.state === "settled", i);
      event("settled", { i, what, method });
    };
  };
  for (const method of ["button", "escape", "back"]) {
    const release = await delay("success", method);
    await release();
    await panel();
    record("retry-" + method, await ready(method));
    await leave("escape");
  }
  const first = await delay("failure", "back"), second = await delay("success", "button");
  await page.locator("[data-road=CN]").click();
  await panel();
  const before = await ready("newer");
  await second();
  await first();
  await page.waitForFunction((frames) => window.__ride?.state().frames > frames + 1, before.frames);
  record("late", { ...await read(), before: [before.trip, before.trace, before.frames] });
  await leave("back");

  // An actual in-flight request, separate from the two post-network continuations above.
  let unblock, observed;
  const gate = new Promise((resolve) => { unblock = resolve; });
  const seen = new Promise((resolve) => { observed = resolve; });
  const blocked = page.waitForEvent("requestfailed", (r) => line.test(r.url()));
  await page.route(line, async (r) => {
    observed();
    await gate;
    await r.continue();
  }, { times: 1 });
  await panel();
  await seen;
  await leave("escape");
  unblock();
  const reason = (await blocked).failure().errorText;
  await panel();
  record("aborted", { ...await ready("aborted"), reason });
  await leave("button");
}

async function recover({ page, panel, play, mode, ready, leave, keyboard, shot, renderer }) {
  const name = renderer + "-" + page.viewportSize().width;
  mode.lineError = true;
  await panel(true);
  await page.waitForSelector(".rd-failed");
  const message = await page.locator(".rd-failed").innerText();
  assert.match(message, /503/);
  await leave("escape");
  mode.lineError = false;
  await panel(true);
  const fresh = await ready(name);
  await shot(name);
  await keyboard(page.locator('[data-cam="above"]'));
  await page.waitForFunction((initial) => window.__ride.state().frames > initial && window.__ride.state().mode === "above", fresh.frames);
  await leave("back");
  await keyboard(play);
  await panel(true);
  const again = await ready("restart-" + name);
  const returned = await leave("escape");
  record(name, { ...fresh, message, again: [again.renderer, again.frames, again.phase], returned: returned.play });
}

// Share the same loopback transport, response hashes and Chromium flags with
// the packaged-terrain suite. Both drivers use <case> <site> <fresh output>.
async function startBrowser() {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  origin = "http://127.0.0.1:" + server.address().port;
  const browser = await chromium.launch({ executablePath: process.env.FRR_CHROMIUM,
    args: ["--disable-background-networking", "--disable-component-update", "--disable-sync", "--no-first-run"] });
  return { browser, origin };
}
async function main() {
  const { browser } = await startBrowser();
  const version = browser.version();
  try {
    if (step === "exercise_renderers") {
      for (const gpu of [true, false]) for (const width of [1440, 390]) await visit(browser, width, gpu, recover);
    } else {
      const run = { load_national_ride: entries, test_ground_coverage: layers, interrupt_and_reopen: interrupt }[step];
      assert(run);
      await visit(browser, 1440, true, run);
    }
    assert.deepEqual(errors, []);
  } finally {
    const images = Object.fromEntries(Array.from(fixtures, ([name, bytes]) => [name + ".png", sha(bytes)]));
    writeFileSync(join(dir, "browser.json"), JSON.stringify({ version, assets, images, external, errors, cases }) + "\n", { flag: "wx" });
    await browser.close();
  }
}
module.exports = { startBrowser, server, assets, sha, event, png };
if (require.main === module)
  main().catch((err) => { console.error(err); process.exitCode = 1; }).finally(() => server.close());
