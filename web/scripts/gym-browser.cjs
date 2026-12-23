/** Drive the built gym offline. Observe the messages that the page actually sends to the shipped worker. */
"use strict";
const { createHash } = require("node:crypto");
const { createReadStream, statSync, writeFileSync, appendFileSync, readFileSync } = require("node:fs");
const { createServer } = require("node:http");
const { join, resolve, sep, extname } = require("node:path");
const { gzipSync } = require("node:zlib");
const { chromium } = require(process.env.FRR_PLAYWRIGHT_CORE || "playwright-core");
const [action, build, evidence] = process.argv.slice(2);
const site = resolve(build);
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
const save = (name, data) => writeFileSync(join(evidence, name), JSON.stringify(data) + "\n", { flag: "wx" });
const event = (data) => appendFileSync(join(evidence, "events.jsonl"), JSON.stringify({ utc: new Date().toISOString(), ...data }) + "\n");
const clock = 300_000;
const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json",
  ".wasm": "application/wasm", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".webp": "image/webp", ".mp4": "video/mp4",
};
const assets = new Map();
const server = createServer((req, res) => {
  const path = new URL(req.url, "http://127.0.0.1").pathname;
  const file = resolve(site, "." + decodeURIComponent(path === "/" ? "/index.html" : path));
  if (!file.startsWith(site + sep) || !statSync(file, { throwIfNoEntry: false })?.isFile()) {
    res.writeHead(404).end();
    return;
  }
  if (!assets.has(path)) assets.set(path, sha(readFileSync(file)));
  res.writeHead(200, { "Content-Type": types[extname(file)] || "application/octet-stream" });
  createReadStream(file).on("error", (err) => res.destroy(err)).pipe(res);
});

// No engine replacement or synthetic worker reply. During the interruption case hold one
// submission at the boundary, then forward that same message after the seed changes.
function observe() {
  const pending = new Map();
  const send = Worker.prototype.postMessage;
  const known = new WeakSet();
  const probe = window.gymProbe = { rows: [], held: null, hold: false, events: [], errors: [] };
  const mark = (stage, data) => probe.events.push({ t: performance.now(), stage, ...data });
  Worker.prototype.postMessage = function (job, ...rest) {
    if (!job.args || job.args[0] !== "run-physical" || !job.args.includes("--crew-pay") ||
        job.args[job.args.indexOf("--max-events") + 1] !== "4096") return send.call(this, job, ...rest);
    if (!known.has(this)) {
      known.add(this);
      this.addEventListener("message", ({ data }) => {
        const row = pending.get(data.id);
        if (!row) return;
        pending.delete(data.id);
        if (!data.run || data.error) probe.errors.push({ id: data.id, error: data.error });
        row.run = data.run;
        row.finished = performance.now();
        row.visibleSeed = document.querySelector("#fig-gym [data-seeded]").textContent;
        if (row.delayed) mark("late", { id: data.id, seed: row.visibleSeed });
      });
    }
    const row = { id: job.id, started: performance.now(), args: job.args, files: job.files };
    pending.set(job.id, row);
    probe.rows.push(row);
    if (probe.hold) {
      probe.hold = false;
      row.delayed = true;
      mark("hold", { id: row.id });
      probe.held = () => {
        probe.held = null;
        mark("release", { id: row.id });
        send.call(this, job, ...rest);
      };
      return;
    }
    return send.call(this, job, ...rest);
  };
}

async function visit(browser, origin, width, interrupt, reduced) {
  const context = await browser.newContext({
    viewport: { width, height: width === 390 ? 844 : 980 },
    reducedMotion: reduced ? "reduce" : "no-preference", serviceWorkers: "block",
  });
  const page = await context.newPage();
  page.setDefaultTimeout(clock);
  const errors = [], workers = new Set(), blocked = new Set();
  let damaged = 0;
  await context.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.origin !== origin) {
      blocked.add(url.origin);
      return route.abort("blockedbyclient");
    }
    if (interrupt && /^\/assets\/frr\..+\.wasm$/.test(url.pathname)) {
      damaged++;
      const response = await route.fetch();
      const bytes = await response.body();
      event({ width, stage: "interrupted download", file: url.pathname, original: sha(bytes), received: 7 });
      return route.fulfill({ contentType: "application/wasm", body: bytes.subarray(0, 7) });
    }
    return route.continue();
  });
  await page.addInitScript(observe);
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (msg) => { if (msg.type() === "error") errors.push(msg.text()); });
  page.on("response", (res) => { if (res.status() >= 400) errors.push([res.url(), res.status()]); });
  page.on("worker", (w) => workers.add(new URL(w.url()).pathname));
  const root = page.locator("#fig-gym");
  const again = root.locator("[data-again]"), limit = root.locator('[data-range="pace"] input');
  const key = async (node, value) => {
    await node.press(value);
    event({ width, stage: "key", value, control: await node.evaluate((el) => el.name || el.outerHTML.split(">")[0]) });
  };
  const read = async (name) => {
    const state = await root.evaluate((el) => {
      const q = (s) => el.querySelector(s);
      const txt = (s) => q(s).innerText.trim();
      const row = (id) => ["b", "span", "em"].map((tag) => txt(`[data-agent="${id}"] ${tag}`));
      const line = (name) => q(`[data-range="${name}"] input`).getAttribute("aria-valuetext");
      return {
        state: el.dataset.gym, engine: q("[data-engine]").dataset.engine, count: txt("[data-count]"),
        census: txt("[data-summary]"), seeds: [txt("[data-seeded]"), txt("[data-search-seed]")],
        greedy: row("greedy"), scout: row("scout"), visitor: row("you"), levers: [line("mine"), line("pace")],
        comparison: txt("[data-say]"), selection: txt("[data-best]"), action: txt("[data-action]"),
        live: ["say", "best"].map((n) => q(`[data-${n}]`).getAttribute("aria-live")),
        overflow: document.documentElement.scrollWidth - innerWidth,
        spinning: el.querySelectorAll(".runners .busy").length, calls: window.gymProbe.rows.length,
        bounds: [...el.querySelectorAll(".runners li, .gym-side button, .gym-replay summary")].map((node) => {
          const r = node.getBoundingClientRect();
          return [r.left, r.right, r.height, node.scrollWidth - node.clientWidth];
        }),
      };
    });
    const result = { name, width, ...state };
    event(result);
    return result;
  };
  const ready = async (seed) => {
    await page.waitForFunction((n) => {
      const root = document.querySelector("#fig-gym");
      return root?.dataset.gym === "done" && root.querySelector("[data-seeded]").textContent === String(n)
        && !root.querySelector(".runners .busy") && root.querySelector("[data-agent=scout] em").textContent.includes("plans read");
    }, seed, { timeout: clock });
  };
  async function replay(seed, chance) {
    const panel = root.locator(".gym-replay");
    if (!(await panel.evaluate((el) => el.open))) await key(panel.locator("summary"), "Enter");
    const a = panel.locator('[name="railroad"]'), b = panel.locator('[name="search"]');
    await a.fill(String(seed));
    await b.fill(String(chance));
    await key(b, "Enter");
    event({ width, stage: "submitted", seed, chance });
  }
  async function record(file) {
    const rows = await page.evaluate(() => window.gymProbe.rows.length);
    // Each gzip member is one small batch, keeping memory bounded across grids.
    for (let start = 0; start < rows; start += 24) {
      const lines = await page.evaluate((i) => window.gymProbe.rows.slice(i, i + 24).map((r) => JSON.stringify(r)).join("\n") + "\n", start);
      appendFileSync(join(evidence, file), gzipSync(lines, { level: 2 }), { flag: start === 0 ? "wx" : "a" });
    }
    await page.evaluate(() => { window.gymProbe.rows = []; });
    return rows;
  }
  const states = [];
  const capture = async (name) => { states.push(await read(name)); };
  const snap = (name) => root.screenshot({ path: join(evidence, `${width}-${name}.png`), animations: "disabled" });
  try {
    await page.goto(origin + "/#gym", { waitUntil: "domcontentloaded" });
    await root.scrollIntoViewIfNeeded();
    if (interrupt) {
      await page.waitForSelector('#fig-gym[data-gym="failed"]');
      await capture("failure");
      interrupt = false;
      await key(again, "Enter");
    }
    await ready(42);
    await capture("default");
    if (action === "price_grid") {
      for (const seed of [42, 1, 7, 57, 1007, 95301]) {
        if (seed !== 42) {
          await replay(seed, 7);
          await ready(seed);
          await capture("grid-" + seed);
        }
        const count = await record(`worker-${seed}.ndjson.gz`);
        event({ width, seed, count, stage: "recorded" });
      }
    } else {
      await key(limit, "End");
      await capture("refused");
      await snap("refused");
      for (let n = 0; n < 6; n++) await key(limit, "ArrowLeft");
      await capture("restored");
      if (action === "present_policy") {
        await page.evaluate(() => { window.gymProbe.hold = true; });
        await replay(57, 7);
        await page.waitForFunction(() => !!window.gymProbe.held);
        await capture("busy");
        await key(limit, "End");
        await replay(7, 7);
        await page.waitForFunction(() => document.querySelector("#fig-gym [data-seeded]").textContent === "7");
        await page.evaluate(() => window.gymProbe.held());
        await ready(7);
        await page.waitForFunction(() => window.gymProbe.events.some((e) => e.stage === "late"));
        await capture("changed");
        await replay(7, 234);
        await ready(7);
        await capture("reused");
      }
      await snap("final");
      await record(`worker-${width}.ndjson.gz`);
    }
    const log = await page.evaluate(() => ({ events: window.gymProbe.events, errors: window.gymProbe.errors }));
    return { width, reduced, damaged, states, workers: [...workers], blocked: [...blocked], errors: [...errors, ...log.errors], events: log.events };
  } catch (e) {
    event({ stage: "failed", reason: String(e), errors, blocked: [...blocked] });
    if (await root.count()) await read("last");
    throw e;
  } finally {
    await context.close();
  }
}

async function main() {
  if (!["price_grid", "present_policy", "keyboard_recovery"].includes(action)) throw Error("Unknown step");
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch({
    executablePath: process.env.FRR_CHROMIUM, headless: true,
    args: ["--disable-background-networking", "--disable-component-update", "--disable-sync", "--no-first-run"],
  });
  try {
    const visits = [];
    for (const width of action === "keyboard_recovery" ? [1366, 390] : [1366]) {
      visits.push(await visit(browser, origin, width, action === "keyboard_recovery", action !== "present_policy"));
    }
    save("browser.json", { visits, assets: Object.fromEntries(assets), version: browser.version() });
  } finally {
    await browser.close();
  }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(() => server.close());
