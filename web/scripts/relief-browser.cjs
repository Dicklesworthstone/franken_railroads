/** Run on a loopback build. See web/README.md. No public request is allowed
 * through. "before" also runs against the earlier build without local relief. */
"use strict";
const assert = require("node:assert/strict");
const { join, basename } = require("node:path");
const { readFileSync, readdirSync, writeFileSync, mkdirSync } = require("node:fs");
const { startBrowser, server, assets, sha, event, png } = require("./ride-browser.cjs");
const [run, root, dir] = process.argv.slice(2);
const before = run === "before";
const inputs = {};
const shots = {}, results = [], blocked = {}, errors = [], diagnostics = [];
const input = file => readFileSync(join(root, "assets", file));
const output = (file, data) => writeFileSync(join(dir, file), data, { flag: "wx" });
const files = readdirSync(join(root, "assets"));
const source = files.find(f => /^relief-[a-f\d]+$/.test(f));
const manifest = source && JSON.parse(input(join(source, "sources.json")));
// trains() starts with Math.ceil of a negative fraction for this passage. The
// browser preserves the signed zero even though its saved JSON serialises as 0.
const iowa = { route: "Denver, CO to Galesburg, IL", road: "BNSF", week: "2026-11-25", trip: -0,
  trace: "3cdf81544b9bc16c2603c4288271acd58eb67829aae41c37af0c78c2c61f3828", pace: 10.0584,
  start: 131894662.71916461, originClock: 241920000, cars: 90, kind: "Manifest" };
const exact = (actual, expected) => {
  for (const [key, value] of Object.entries(expected)) assert.deepEqual(actual[key], value, key);
};
const movement = (a, b) => Math.hypot(...a.map((x, i) => x - b[i]));
const metres = (a, b) => 111195 * Math.hypot((a[0] - b[0]) * Math.cos(b[1] * Math.PI / 180), a[1] - b[1]);

/** The preceding build also toggled the loading card, but sometimes before
 * the driver completed its first pipeline. Fence the *actual* submitted work.
 * Record the first paint separately from the later detail and user controls. */
function clock(gl) {
  if (gl) Object.defineProperty(navigator, "gpu", { value: undefined });
  const times = window.rideTimes = { visits: [] };
  const el = s => document.querySelector(s);
  const next = () => new Promise(resolve => requestAnimationFrame(resolve));
  const finished = async renderer => {
    const { device, gl } = renderer.backend;
    if (device) return device.queue.onSubmittedWorkDone();
    const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    try {
      for (;;) {
        const result = gl.clientWaitSync(fence, 0, 0);
        if (result === gl.WAIT_FAILED) throw Error("GPU fence failed");
        if (result !== gl.TIMEOUT_EXPIRED) break;
        await next();
      }
    } finally { gl.deleteSync(fence); }
  };
  document.addEventListener("click", e => {
    if (e.target.closest("[data-board],[data-ride-any]") && !el(".rd-canvas"))
      times.visits.push({ click: performance.now() });
  }, true);
  // The map opens a modal on pointerup, which may swallow the subsequent click.
  document.addEventListener("pointerup", e => {
    if (e.target.matches(".nt-map") && !el(".rd-canvas")) times.visits.push({ click: performance.now() });
  }, true);
  new MutationObserver(() => {
    if (!times.map && el("[data-wait]")?.hidden) times.map = performance.now();
    if (!times.trains && Array.from(document.querySelectorAll("[data-running]")).some(
      n => parseInt(n.textContent.replaceAll(",", ""), 10) > 0)) times.trains = performance.now();
    if (!times.scenic && el("[data-board]:enabled")) times.scenic = performance.now();
    if (!times.week && el('[data-engine="done"]')) times.week = performance.now();
    const trial = times.visits.at(-1);
    if (!trial || trial.ready || !el("[data-r=wait]")?.hidden || !el(".rd-bar:not([inert])") || !window.__ride) return;
    const ride = window.__ride;
    trial.ready = performance.now() - trial.click;
    trial.first = ride.state();
    const measure = async () => {
      await finished(ride.renderer);
      await next();
      if (ride !== window.__ride) return;
      trial.usable = performance.now() - trial.click;
      while (window.__ride === ride) {
        const { land, frames } = ride.state();
        if (frames === undefined || (land.spacing === 2 && land.triangles > 0 && !land.building)) {
          if (frames !== undefined) {
            await finished(ride.renderer);
            trial.detail = performance.now() - trial.click;
          }
          return;
        }
        await next();
      }
    };
    measure().catch(e => { if (window.__ride === ride) throw e; });
  }).observe(document, { subtree: true, childList: true, attributes: true,
    attributeFilter: ["hidden", "inert", "disabled", "data-engine"] });
}

/** Sample the centre of the composited screenshot. Exclude the HUD and borders
 * so that a loading card on a blank canvas cannot pass as a train. */
async function capture(page, name, train = true) {
  const png = await page.screenshot();
  output(name + ".png", png);
  const sample = await page.evaluate(async bytes => {
    const shot = await createImageBitmap(new Blob([Uint8Array.fromBase64(bytes)], { type: "image/png" }));
    const w = shot.width, h = shot.height;
    const c = new OffscreenCanvas(w, h).getContext("2d");
    c.drawImage(shot, 0, 0);
    shot.close();
    const area = c.getImageData(w * .15, h * .34, w * .7, h * .31);
    const p = area.data, colours = new Set();
    let sum = 0, squares = 0, orange = 0, edges = 0;
    for (let i = 0; i < p.length; i += 4) {
      const r = p[i], g = p[i+1], b = p[i+2], v = (r + 2*g + b) / 4;
      colours.add((r >> 4) * 256 + (g >> 4) * 16 + (b >> 4));
      sum += v;
      squares += v*v;
      if (r > 128 && r - b > 75 && r - g > 14) orange++;
      if (i >= 4 && Math.abs(r - p[i-4]) > 28) edges++;
    }
    const n = p.length / 4;
    return { width: w, height: h, colours: colours.size, deviation: Math.sqrt(squares/n - (sum/n)**2), orange, edges };
  }, png.toString("base64"));
  shots[name] = { ...sample, sha256: sha(png) };
  if (train) {
    assert(sample.deviation > 9 && sample.colours > 25 && sample.edges > 120, name + " blank or obscured");
    if (name.startsWith("iowa-")) assert(sample.orange > 250, name + " BNSF locomotive missing");
  }
  return sample;
}

/** Observe the actual page-to-WASI exchanges in a separate, untimed run.
 * Exclude only allocation order (job IDs, worker identity) and host run time. */
function observeTrips() {
  const send = Worker.prototype.postMessage, encoder = new TextEncoder();
  const records = window.tripRecords = [];
  const digest = async value => {
    const hash = await crypto.subtle.digest("SHA-256", encoder.encode(JSON.stringify(value)));
    return new Uint8Array(hash).toHex();
  };
  Worker.prototype.postMessage = function(job, ...rest) {
    if (job?.args?.[0] === "replay-corridor") {
      const { id, args, files } = job;
      const input = digest([args, files]);
      const result = Promise.withResolvers();
      records.push(result.promise);
      const receive = ({ data }) => {
        if (data.id !== id) return;
        this.removeEventListener("message", receive);
        const r = data.run;
        if (data.error || r?.code !== 0) {
          result.resolve({ failure: data.error || r?.err || "no successful worker result" });
          return;
        }
        result.resolve(Promise.all([input, digest([r.code, r.out, r.err, r.wrote])]));
      };
      this.addEventListener("message", receive);
    }
    return send.call(this, job, ...rest);
  };
}

async function service(page, version) {
  await page.waitForFunction(() => ["done", "failed"].includes(document.querySelector(".nt-engine").dataset.engine),
    null, { timeout: 1200000 });
  const summary = await page.locator("[data-ran]").textContent();
  assert.match(summary, /2,990 trips8,572,212 kernel events/);
  const records = await page.evaluate(() => Promise.all(window.tripRecords));
  assert.equal(records.length, 2990);
  for (const pair of records) assert(Array.isArray(pair) && pair.length === 2 &&
    pair.every(d => /^[a-f0-9]{64}$/.test(d)), JSON.stringify(pair));
  records.sort((a, b) => a[0].localeCompare(b[0]) || a[1].localeCompare(b[1]));
  const digest = sha(JSON.stringify(records));
  output("service.json", JSON.stringify({ version, inputs, records, digest }));
  if (source || process.argv[5]) {
    assert(source, "The candidate build has no relief manifest");
    assert(process.argv[5], "Supply service.json from the prior build");
    const baseline = JSON.parse(readFileSync(process.argv[5]));
    exact({ version, inputs }, { version: baseline.version, inputs: baseline.inputs });
    assert.equal(baseline.records.length, records.length);
    for (const [i, pair] of records.entries()) assert.deepEqual(pair, baseline.records[i], "changed trip at " + i);
    assert.equal(digest, baseline.digest);
  }
  event("service", { count: records.length, digest, summary });
  console.log("replay-corridor input/output pairs", records.length, digest);
}

async function open(browser, origin, width, gl, fault) {
  const context = await browser.newContext({ reducedMotion: "reduce", serviceWorkers: "block",
    viewport: { width, height: width === 390 ? 844 : 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(240000);
  page.on("pageerror", err => errors.push(err.stack || err.message));
  page.on("console", m => {
    const text = m.text();
    if (text.includes("3D view:") || ["warning", "error"].includes(m.type())) {
      diagnostics.push([m.type(), text.slice(0, 700)]);
      if ((m.type() === "error" && !text.includes("net::ERR_FAILED")) ||
          /GPUValidationError|shader error|Invalid (Render|Shader)|pipeline creation failed|GL_INVALID|context lost/i.test(text))
        errors.push(text.slice(0, 700));
    }
  });
  await page.addInitScript(clock, gl);
  if (run === "service") await page.addInitScript(observeTrips);
  let first = 0;
  await context.route(/^https?:/, async route => {
    const url = new URL(route.request().url());
    if (url.origin === origin) {
      if (fault && await fault(route, url)) return;
      return route.continue();
    }
    if (!["s3.amazonaws.com", "basemap.nationalmap.gov"].includes(url.hostname))
      errors.push("unexpected external request " + url.hostname);
    blocked[url.hostname] = (blocked[url.hostname] || 0) + 1;
    first ||= Date.now();
    const delay = 5000 - (Date.now() - first);
    if (delay > 0) await new Promise(resolve => setTimeout(resolve, delay));
    await route.abort("failed").catch(() => {});
  });
  const lighting = before || run === "matched" ? "?rdhour=14" : "";
  await page.goto(origin + "/simulator/" + lighting, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => window.rideTimes.map);
  return page;
}
async function read(page) {
  return page.evaluate(() => {
    const el = s => document.querySelector(s);
    const ride = window.__ride;
    if (!ride || el(".rd-failed")) throw Error(el(".rd-failed")?.innerText || "ride missing");
    const bar = el(".rd-bar");
    return { ...ride.state(), route: el("[data-r=route]").innerText, road: el(".rd-road").innerText,
      title: el("[data-r=title]").innerText, caption: el("[data-r=coverage]")?.innerText, tiles: ride.tiles,
      renderer: ride.renderer.backend.isWebGPUBackend ? "WebGPU" : "WebGL2",
      unobstructed: !bar.inert && !el("[data-r=wait]").checkVisibility() && el(".rd-canvas").checkVisibility(),
      fit: bar.offsetWidth >= bar.scrollWidth && bar.getBoundingClientRect().bottom <= innerHeight + 1,
      timing: window.rideTimes.visits.at(-1) };
  });
}
function checkGridDimensions(land, spacing) {
  const side = Math.sqrt(land.vertices);
  assert(Number.isInteger(side) && side > 1, "missing or incomplete terrain grid");
  assert.equal(land.triangles, 2 * (side - 1) ** 2);
  assert.equal(land.spacing, spacing);
}
async function picture(page, name, button, week = iowa.week) {
  await button.click();
  await page.waitForFunction(() => window.rideTimes.visits.at(-1)?.usable || document.querySelector(".rd-failed"));
  const visible = await read(page);
  event("picture", { name, timing: visible.timing });
  assert(visible.unobstructed && visible.mode === "chase", name + " no usable chase camera");
  await capture(page, name + "-first");
  const first = visible.timing.first;
  if (!before) {
    assert(visible.fit && first.frames === 1 && first.phase === "showing" && first.playing && !first.aborted);
    assert.equal(first.twin, first.originClock);
    assert.equal(first.models, run === "entry-stage" ? "stage" : "cast");
    assert(first.trace && first.week === week);
    // A download can finish after frame one was submitted. Count the actual
    // samples in that draw, not requests completed by the time we inspect it.
    checkGridDimensions(first.land, 8);
    const { vertices, gaps, bounds } = first.land;
    if (name === "missing" || name === "cancel") {
      assert.equal(gaps, vertices, name + " unexpectedly has terrain");
      assert.equal(first.reading.height, null);
    } else {
      assert(vertices > gaps && bounds.every(Number.isFinite) && bounds[1] > bounds[0],
        name + " first mesh lacks relief " + JSON.stringify({ vertices, gaps, bounds }));
    }
  }
  return visible;
}
async function moving(page, name, visible) {
  await page.waitForFunction(({ head, old }) => {
    const st = window.__ride.state();
    return Math.hypot(...head.map((x, i) => x - st.head[i])) > .5 &&
      (old || (st.frames >= 10 && window.rideTimes.visits.at(-1)?.detail));
  }, { head: visible.head, old: before });
  const settled = await read(page);
  if (!before) {
    checkGridDimensions(settled.land, 2);
    assert(settled.land.vertices > visible.timing.first.land.vertices);
    assert(settled.sHead > visible.sHead && settled.twin > visible.twin && settled.timing.detail >= settled.timing.usable);
    assert.equal(settled.trace, visible.trace);
    assert(movement(visible.eye, settled.eye) > .1, "stationary camera");
  }
  await capture(page, name + "-detail");
  const record = { name, visible, settled };
  event("ride", record);
  results.push(record);
  console.log(name, "click → usable / detail ms", Math.round(settled.timing.usable),
    settled.timing.detail ? Math.round(settled.timing.detail) : "n/a", settled.route, settled.caption || "");
  return settled;
}
async function leave(page) {
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => location.hash !== "#ride" && document.querySelector("[data-ride]").hidden);
}
async function matched(page) {
  await page.waitForFunction(() => window.rideTimes.trains);
  await capture(page, "map-early", false);
  await page.waitForFunction(() => ["done", "failed"].includes(document.querySelector("[data-engine]").dataset.engine),
    null, { timeout: 1200000 });
  const summary = await page.locator("[data-ran]").textContent();
  assert.match(summary, /2,990 trips8,572,212 kernel events/);
  const times = await page.evaluate(() => window.rideTimes);
  assert(times.map > 0 && times.trains > times.map && times.week >= times.trains);
  event("map", { times, summary });
  console.log("map → trains → complete week ms", times, summary);
  await capture(page, "map-full", false);
  const trigger = page.locator("[data-ride-any]");
  if (!await trigger.isVisible()) await page.locator("[data-tab=about]").click();
  for (const name of ["iowa-cold", "iowa-warm"]) {
    const visible = await picture(page, name, trigger);
    exact(visible, { route: iowa.route, road: iowa.road, renderer: "WebGPU" });
    assert.match(visible.title, /manifest/i);
    if (!before) exact(visible, iowa);
    const settled = await moving(page, name, visible);
    if (!before) {
      exact(settled, iowa);
      const p = settled.timing.first.position;
      assert(metres(p, [-93.24020981636481, 40.972660149718806]) < 8, "wrong Iowa passage");
      assert.equal(settled.day, run === "default");
      assert(settled.lightTime !== settled.localTime);
      assert.match(settled.caption, /Fine elevation/);
      assert(settled.reading.height > 250 && settled.reading.height < 350);
      await terrain(page, "iowa", settled);
      if (name === "iowa-warm") {
        assert(settled.land.elevation.cached > 0 && settled.land.imagery.cached > 0);
      }
      if (run === "default") {
        await page.locator("[data-r=pause]").click();
        const paused = await read(page);
        await page.locator("[data-r=sun]").click();
        await page.waitForFunction(() => !window.__ride.state().day && window.__ride.state().sunElevation < 0);
        const dark = await read(page);
        assert.equal(dark.lightTime, dark.localTime);
        exact(dark, { twin: paused.twin, trace: paused.trace, sHead: paused.sHead });
        await capture(page, name + "-night", false);
        await page.locator("[data-r=sun]").click();
        await page.waitForFunction(() => window.__ride.state().sunElevation > 0);
        exact(await read(page), { day: true, twin: paused.twin, trace: paused.trace, sHead: paused.sHead });
      }
    }
    await leave(page);
  }
}
/** Independent check of the coordinates actually rendered. Invert the map
 * projection on the CPU and reconstruct four pixels under each vertex from
 * the original modular predictor, with row and column prefix sums. */
function gridAt(lon, lat, z) {
  const n = 2 ** z;
  return [(lon / 360 + .5) * n, (1 - Math.asinh(Math.tan(lat * Math.PI / 180)) / Math.PI) * n / 2];
}
function location({ lon, lat }, x, z, scale) {
  const rad = Math.PI / 180, n = (Math.sin(29.5 * rad) + Math.sin(45.5 * rad)) / 2;
  const c = Math.cos(29.5 * rad) ** 2 + 2 * n * Math.sin(29.5 * rad);
  const rho = 6371007.2 / n * Math.sqrt(c - 2 * n * Math.sin(lat * rad)), a = (lon + 96) * n * rad;
  const east = rho * Math.sin(a) + x / scale, south = rho * Math.cos(a) + z / scale;
  return [Math.atan2(east, south) / n / rad - 96, Math.asin((c - (n * Math.hypot(east, south) / 6371007.2) ** 2) / (2 * n)) / rad];
}
function fieldAt(zoom) {
  const grids = new Map();
  function point(i, j) {
    const x = i >> 9, y = j >> 9;
    const file = "dem-" + zoom + "-" + x + "-" + y + ".bin.gz";
    if (!assets["/assets/" + source + "/" + file]) return NaN;
    if (!grids.has(file)) {
      const data = require("node:zlib").gunzipSync(input(join(source, file)));
      const codes = new Int16Array(512 * 512);
      assert.deepEqual([data[8], data.readUInt16LE(10), data.readUInt16LE(12)], [zoom, x, y]);
      for (let k = 0; k < codes.length; k++) {
        const b = data[k+16] + 256 * data[k+16+codes.length];
        codes[k] = b % 2 ? -(b+1)/2 : b/2;
        if (k % 512) codes[k] += codes[k-1];
      }
      for (let k = 512; k < codes.length; k++) codes[k] += codes[k-512];
      grids.set(file, { codes, units: data[9], base: data.readInt16LE(14) });
    }
    const { codes, units, base } = grids.get(file);
    const h = codes[(j & 511) * 512 + (i & 511)];
    return h <= -32767 ? NaN : base + h / units;
  }
  return (lon, lat) => {
    const [tx, ty] = gridAt(lon, lat, zoom);
    const x = tx * 512 - .5, y = ty * 512 - .5, i = Math.floor(x), j = Math.floor(y);
    const fx = x - i, fy = y - j;
    const row = k => (1 - fx) * point(i, k) + fx * point(i+1, k);
    return (1 - fy) * row(j) + fy * row(j+1);
  };
}
async function terrain(page, id, state, zoom = 13) {
  const stop = manifest.stops.find(s => s.id === id);
  const delta = metres(state.timing.first.position, [stop.lon, stop.lat]);
  assert(delta < 25, "wrong location " + id + " displaced by " + delta + " m");
  assert.equal(state.road, stop.road);
  return checkMesh(page, id, zoom, delta);
}
async function checkMesh(page, id, zoom, delta) {
  const mesh = await page.evaluate(() => {
    const { scene, origin, scale } = window.__ride;
    const field = scene.getObjectByName("Terrain and graded formation");
    if (!field?.visible) throw Error("No terrain mesh");
    const p = field.geometry.attributes.position;
    const samples = [];
    const n = Math.sqrt(p.count);
    for (let k = 0; k < p.count; k += 1) {
      const x = p.getX(k) + field.position.x, z = p.getZ(k) + field.position.z;
      if (Math.hypot(x,z) < 320 || Math.hypot(x,z) > 1600 || (k % n) % 6 || Math.floor(k / n) % 6) continue;
      samples.push([x, origin.height + p.getY(k), z]);
    }
    return { origin, scale, samples };
  });
  const lookup = fieldAt(zoom);
  const heights = mesh.samples.map(([x, h, z]) => [h, lookup(...location(mesh.origin, x, z, mesh.scale))]);
  // The rail grading may intentionally alter vertices in a strip up to 45 m
  // wide. Check matches in the ungraded majority to within float32 precision.
  const known = heights.filter(([, h]) => Number.isFinite(h));
  const correct = known.filter(([actual, h]) => Math.abs(actual - h) < .001).map(row => row[0]);
  const range = Math.max(...correct) - Math.min(...correct);
  const measured = { id, zoom, delta, count: heights.length, known: known.length, correct: correct.length, range };
  event("mesh", measured);
  assert(known.length > 30 && correct.length > known.length * .75, "displaced or incorrect ground " + JSON.stringify(measured));
  assert(range > (zoom === 8 ? 0 : id === "iowa" ? 4 : 30), "flat ground " + id);
  return measured;
}
function checkInputs() {
  const expected = new Map(Object.values(manifest.sources).map(s => [s.file, s.tile_sha256]));
  expected.set(manifest.overview.file, manifest.overview.sha256);
  const loaded = Object.entries(assets).filter(([url]) => url.includes("/" + source + "/"));
  assert(loaded.some(([url]) => url.endsWith("/hills.png")), "no map relief");
  for (const [url, hash] of loaded) assert.equal(hash, expected.get(basename(url)), url);
  const routes = Object.keys(inputs).find(k => k.startsWith("routes."));
  assert.equal(manifest.routes_sha256, inputs[routes]);
  for (const [url, hash] of Object.entries(assets))
    if (/\/assets\/national-[a-f0-9]+\//.test(url)) assert.equal(hash, manifest.shapes_sha256[basename(url)], url);
  const count = part => loaded.filter(([url]) => url.includes("/" + part)).length;
  event("inputs", { overview: manifest.overview.sha256, regional: count("dem-8-"), fine: count("dem-13-"), photos: count("aerial-") });
  assert(count("dem-8-"));
  if (["early", "entry", "entry-stage"].includes(run)) assert.equal(count("dem-13-") + count("aerial-"), 0, "expected ordinary regional coverage");
  else assert(count("dem-13-") && count("aerial-"));
}

/** A moving map train outside the six scenic locations. Select from the
 * trains already timed while the rest of the week is still running. */
async function early(page) {
  await page.locator("[data-road=CN]").click();
  const trigger = page.locator("[data-ride-any]");
  if (!await trigger.isVisible()) await page.locator("[data-tab=about]").click();
  await page.waitForSelector("[data-ride-any]:enabled");
  const at = await page.evaluate(() => window.rideTimes);
  assert(at.map > 0 && at.trains >= at.map && !at.week);
  event("early-map", at);
  const visible = await picture(page, "regional", trigger);
  const first = visible.timing.first;
  assert.equal(first.road, "CN");
  assert.equal(first.stop, undefined);
  assert.equal(first.originClock, iowa.originClock);
  assert(first.start < first.originClock && (first.originClock - first.start) * first.pace < first.destination);
  assert.equal(await page.locator(".nt-engine").getAttribute("data-engine"), "busy");
  const settled = await moving(page, "regional", visible);
  assert(settled.land.elevation.got > 0);
  assert.match(settled.caption, /Regional relief/);
  exact(settled.reading, { height: null, grade: null });
  const origin = await page.evaluate(() => [window.__ride.origin.lon, window.__ride.origin.lat]);
  const delta = metres(first.position, origin);
  assert(delta < 25, "train moved off its boarding point");
  await checkMesh(page, "regional", 8, delta);
  await page.waitForFunction(() => !window.__ride.tiles.heights.pending && !window.__ride.tiles.photos.pending &&
    document.querySelector("[data-r=coverage]").textContent.includes("Aerial photos unavailable"));
  const unsupported = await read(page);
  exact(unsupported.reading, { height: null, grade: null });
  assert.match(unsupported.caption, /Regional relief/);
  assert(blocked["s3.amazonaws.com"] && blocked["basemap.nationalmap.gov"]);
  await capture(page, "regional-offline");
  await leave(page);
}
async function choose(page, id) {
  await page.locator("[data-stop]").selectOption(id);
  await page.waitForSelector("[data-board]:enabled");
  await page.waitForFunction(() => {
    const group = document.querySelector(".nt-excursion");
    const r = group.getBoundingClientRect();
    return r.left >= 0 && r.right <= innerWidth && r.top >= 0 && r.bottom <= innerHeight;
  }, null, { timeout: 5000 });
  return page.locator("[data-board]");
}

/** Measure the track that was actually submitted under the engine in view.
 * A whole intermodal train is longer than the detailed track window. */
async function trackAtEngine(page, name) {
  const sample = await page.evaluate(() => {
    const { scene, state } = window.__ride;
    const { eye, head, road } = state();
    const v = scene.position.clone(), m = scene.matrix.clone(), engines = [], ties = [];
    scene.traverseVisible(mesh => {
      if (!mesh.isInstancedMesh) return;
      const dst = mesh.name === road + " body0" ? engines :
        mesh.geometry.type === "BoxGeometry" && mesh.geometry.parameters.depth === 2.59 ? ties : null;
      if (!dst) return;
      for (let i = 0; i < mesh.count; i++) {
        mesh.getMatrixAt(i, m);
        dst.push(v.setFromMatrixPosition(m.premultiply(mesh.matrixWorld)).clone());
      }
    });
    const camera = v.fromArray(eye);
    const nearest = engines.sort((a, b) => a.distanceTo(camera) - b.distanceTo(camera))[0];
    if (!nearest || !ties.length) throw Error("No visible locomotive or track");
    return { engines: engines.length, ties: ties.length, fromHead: nearest.distanceTo(v.fromArray(head)),
      fromEye: nearest.distanceTo(v.fromArray(eye)), fromTie: Math.min(...ties.map(p => p.distanceTo(nearest))) };
  });
  event(name, sample);
  assert(sample.fromEye < 80, name + " camera lost the engine " + JSON.stringify(sample));
  // At 610 mm spacing the closest tie is at most 305 mm away on a straight.
  // Allow for the chord through the two bogies on a curve.
  assert(sample.fromTie < 1, name + " no track under the engine " + JSON.stringify(sample));
  return sample;
}

async function weeks(browser, origin) {
  const reports = Promise.withResolvers();
  const page = await open(browser, origin, 1440, false, async (route, url) => {
    if (!/\/service\.[a-f0-9]+\.json$/.test(url.pathname)) return false;
    await reports.promise;
    await route.continue();
    return true;
  });
  try {
    const controls = await page.evaluate(() => Array.from(document.querySelectorAll(
      ".nt-clock button, [data-week], [data-ride-any], [data-board]"), node => node.disabled));
    event("before-reports", controls);
    assert.equal(controls.length, 7);
    assert(controls.every(Boolean), "enabled controls while the reports were still in transit");
  } finally {
    reports.resolve();
  }
  const nav = await page.evaluate(() => performance.timeOrigin);
  await choose(page, "iowa");
  assert.equal(await page.locator(".nt-clock button:enabled, [data-week]:enabled").count(), 5);
  const slider = page.locator("[data-week]");
  const switchWeek = async key => {
    await slider.evaluate(node => {
      node.addEventListener("input", () => {
        window.atSwitch = {
          scenic: document.querySelector("[data-board]").disabled,
          map: document.querySelector("[data-ride-any]").disabled,
          oldReport: !!document.querySelector("[data-report] table"),
          oldTrains: Array.from(document.querySelectorAll("[data-running]")).some(n => parseInt(n.textContent, 10) > 0),
          priorTrace: document.querySelector("[data-ran]").title,
          engine: document.querySelector("[data-engine]").dataset.engine,
        };
      }, { once: true });
    });
    await slider.press(key);
    assert.deepEqual(await page.evaluate(() => window.atSwitch), {
      scenic: true, map: true, oldReport: false, oldTrains: false, priorTrace: "", engine: "busy",
    });
  };
  await switchWeek("ArrowLeft");
  const train = { road: "BNSF", stop: "iowa", week: "2026-11-18", route: "Galesburg, IL to Lincoln, NE",
    kind: "Intermodal", cars: 220, trip: 4, start: 458574265.40681636, originClock: 478219923.3083573 };
  const visible = await picture(page, "week-intermodal", await choose(page, "iowa"), train.week);
  const s = await moving(page, "week-intermodal", visible);
  exact(s, train);
  await terrain(page, "iowa", s);
  await page.locator("[data-r=pause]").click();
  const paused = await read(page);
  assert(!paused.playing);
  assert.match(await page.locator(".rd-facts").textContent(), /220 double-stack well cars/);
  assert((await trackAtEngine(page, "head")).fromHead < 1);
  await page.locator("[data-r=along]").press("End");
  await page.waitForFunction(f => {
    const s = window.__ride.state();
    return s.focus === 224 && s.frames > f + 15;
  }, (await read(page)).frames);
  const rear = await read(page);
  exact(rear, { trace: paused.trace, twin: paused.twin, mode: "chase" });
  await capture(page, "week-pusher");
  assert((await trackAtEngine(page, "rear")).fromHead > 4000);
  await page.locator("[data-cam=cab]").click();
  await page.waitForFunction(f => {
    const s = window.__ride.state();
    return s.mode === "cab" && s.frames > f + 15;
  }, (await read(page)).frames);
  assert((await trackAtEngine(page, "cab")).fromHead < 1);
  await leave(page);
  await switchWeek("Home");
  await switchWeek("End");
  const restored = await picture(page, "week-coal", await choose(page, "iowa"));
  const coal = await moving(page, "week-coal", restored);
  exact(coal, { stop: "iowa", road: iowa.road, route: iowa.route, week: iowa.week, kind: "Coal",
    cars: 115, trip: 1, start: 284690500.1162805, originClock: 393747241.51181465 });
  assert.notEqual(coal.trace, s.trace);
  await terrain(page, "iowa", coal);
  await leave(page);
  assert.equal(await page.evaluate(() => performance.timeOrigin), nav);
}

async function shapes(browser, origin) {
  const failed = new Map(), held = Promise.withResolvers();
  let stage = "zoom", delayed = 0;
  const page = await open(browser, origin, 1440, false, async (route, url) => {
    if (!/^\/assets\/national-[a-f0-9]+\/[-\d]+_[-\d]+\.bin\.gz$/.test(url.pathname)) return false;
    if (stage === "zoom") {
      const count = (failed.get(url.pathname) || 0) + 1;
      failed.set(url.pathname, count);
      // Only block the first request so an old hot retry loop stops.
      if (count > 1) return false;
      await route.abort("failed");
    } else if (stage === "ride") {
      delayed++;
      await held.promise;
      await route.continue().catch(() => {});
    } else return false;
    return true;
  });
  try {
    const map = page.locator(".nt-map");
    await choose(page, "iowa");
    for (let k = 0; k < 11; k++) await map.press("=");
    await page.waitForFunction(() => performance.getEntriesByType("resource").some(
      entry => entry.name.includes("/assets/national-")));
    await page.waitForLoadState("networkidle");
    event("zoom", Object.fromEntries(failed));
    assert(failed.size > 0 && [...failed.values()].every(count => count === 1),
      "map re-requested a failed tile " + JSON.stringify([...failed]));
    await map.press("0");
    stage = "ride";
    const trigger = await choose(page, "iowa");
    await trigger.click();
    await page.waitForFunction(() => window.rideTimes.visits.at(-1)?.usable, null, { timeout: 15000 });
    assert(delayed > 0);
    const s = await read(page);
    assert(s.unobstructed && s.timing.first.trace);
    assert.match(await page.locator(".rd-note").textContent(), /simplified track/i);
    await moving(page, "coarse", s);
    await leave(page);
    stage = "fresh";
    held.resolve();
    const replay = await picture(page, "full", await choose(page, "iowa"));
    const full = await moving(page, "full", replay);
    exact(full, { stop: s.stop, week: s.week, trace: s.trace, trip: s.trip, originClock: s.originClock });
    assert.doesNotMatch(await page.locator(".rd-note").textContent(), /simplified track/i);
    await terrain(page, "iowa", full);
    await leave(page);
    event("shapes", { delayed, requests: failed.size });
  } finally {
    held.resolve();
    await page.context().close();
  }
}

/** At the opening clock this UP train has travelled about 4.6 km from
 * North Platte. The assumed 220-car consist is over 5.2 km long. */
async function entry(page) {
  if (run === "entry-stage") await page.route(/\/ride-running\.bin\./, route => route.abort("failed"));
  await page.locator("[data-road=UP]").click();
  const yard = page.locator(".nt-marks g").filter({ hasText: "North Platte East" }).locator("circle");
  const centre = await yard.boundingBox();
  assert(centre, "UP origin not found");
  const x = centre.x + centre.width / 2, y = centre.y + centre.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.wheel(0, -1900);
  await page.waitForFunction(() => document.querySelector(".nt-scale").textContent.includes("mi") &&
    parseFloat(document.querySelector("[data-scale]").textContent) < 50);
  await page.waitForFunction(() => document.querySelector('[data-engine="done"]'), null, { timeout: 1200000 });
  assert.match(await page.locator("[data-ran]").textContent(), /2,990 trips8,572,212 kernel events/);
  await page.mouse.move(x + 6, y + 1);
  assert.match(await page.locator(".nt-tip-train").textContent(), /intermodal train.*North Platte East, NE to Santa Teresa/);
  await capture(page, "entry-map", false);
  const visible = await picture(page, "entry", { click: () => page.mouse.click(x + 6, y + 1) });
  const s = await moving(page, "entry", visible);
  exact(s, { road: "UP", kind: "Intermodal", trip: 1, start: 241593673.77633741, originClock: iowa.originClock });
  await page.locator("[data-r=pause]").click();
  const inspect = async name => {
    const sample = await page.evaluate(() => {
      const { state, scene } = window.__ride;
      const bodies = [], p = scene.position.clone(), m = scene.matrix.clone();
      if (state().models === "stage") {
        // The full builder culls separately by part, so count exposed
        // vehicle slots on the selector and bound visible car geometry.
        const head = p.clone().fromArray(state().head);
        let parts = 0, far = 0;
        scene.traverseVisible(mesh => {
          if (!mesh.isInstancedMesh || mesh.instanceMatrix.count !== 220) return;
          for (let i = 0; i < mesh.count; i++) {
            mesh.getMatrixAt(i, m);
            far = Math.max(far, p.setFromMatrixPosition(m.premultiply(mesh.matrixWorld)).distanceTo(head));
            parts++;
          }
        });
        return { parts, far, s: state().sHead, focus: state().focus,
          count: Number(document.querySelector("[data-r=along]").max) + 1 };
      }
      scene.traverseVisible(mesh => {
        if (!mesh.isInstancedMesh || !/^(UP|well car) body[012]$/.test(mesh.name)) return;
        for (let i = 0; i < mesh.count; i++) {
          mesh.getMatrixAt(i, m);
          bodies.push(p.setFromMatrixPosition(m.premultiply(mesh.matrixWorld)).clone());
        }
      });
      let gap = Infinity;
      for (let i = 0; i < bodies.length; i++) for (let j = i + 1; j < bodies.length; j++)
        gap = Math.min(gap, bodies[i].distanceTo(bodies[j]));
      return { gap, count: bodies.length, s: state().sHead, focus: state().focus };
    });
    event(name, sample);
    if (run === "entry-stage") {
      assert(sample.parts > 0 && sample.far > 0, "missing stage car geometry");
      assert(sample.far <= sample.s + 25, "stage parts extend beyond the mapped section " + JSON.stringify(sample));
    } else assert(sample.gap > 20, "piled up vehicles at the route origin " + JSON.stringify(sample));
    assert(sample.focus < sample.count && sample.count > 1);
    return sample;
  };
  const at = await inspect("departure");
  assert(at.count < 225);
  await page.locator("[data-r=along]").press("End");
  await page.locator("[data-r=seek]").press("Home");
  await page.waitForFunction(s => window.__ride.state().sHead < s - 1000, at.s);
  const earlier = await inspect("earlier");
  assert(earlier.count < at.count && earlier.focus === earlier.count - 1);
  await capture(page, "entry-rear");
  const selector = page.locator("[data-r=along]");
  await selector.press("ArrowLeft");
  assert.equal((await read(page)).focus, earlier.focus - 1, "one keyboard step must follow the adjacent car");
  await page.locator("[data-r=seek]").press("End");
  await page.waitForFunction(s => window.__ride.state().sHead > s + 20000, at.s);
  const all = await inspect("all");
  assert.equal(all.count, 225);
  assert.equal(all.focus, earlier.focus - 1, "more cars entering changed the selected vehicle");
  await selector.press("End");
  assert.equal((await read(page)).focus, 224);
  assert.match(await selector.getAttribute("aria-valuetext"), /Engine 5, vehicle 225 of 225/);
  await leave(page);
}

/** A public height request is still waiting while the user jumps east of
 * the bundled Iowa detail. Use the recovery suite's checkerboard solely to
 * exercise the photo cache. It is never evidence of real imagery. */
async function travel(browser, origin) {
  const hold = Promise.withResolvers(), seen = new Set();
  const page = await open(browser, origin, 1440, false, async (route, url) => {
    if (!url.pathname.endsWith("/dem-13-1974-3072.bin.gz")) return false;
    await route.abort("failed");
    return true;
  });
  const checker = png("aerial");
  await page.route("https://s3.amazonaws.com/**", async route => {
    await hold.promise;
    await route.abort("failed").catch(() => {});
  });
  await page.route("https://basemap.nationalmap.gov/**", async route => {
    const url = route.request().url();
    if (seen.has(url)) errors.push("repeated photo request " + url);
    seen.add(url);
    await route.fulfill({ contentType: "image/png", body: checker, headers: { "Access-Control-Allow-Origin": "*" } });
  });
  try {
    const visible = await picture(page, "travel", await choose(page, "iowa"));
    const start = await moving(page, "travel", visible);
    assert(start.tiles.heights.pending && start.land.elevation.missing === 1);
    exact(start, { kind: "Coal", stop: "iowa" });
    const seek = page.locator("[data-r=seek]");
    await seek.press("End");
    await page.waitForFunction(s => {
      const r = window.__ride.state();
      return r.frames >= s.frames + 6 && r.sHead > s.sHead + 24000 && !r.playing && !r.land.building;
    }, { frames: start.frames, sHead: start.sHead });
    const end = await read(page);
    const grids = Object.keys(assets).map(url => basename(url))
      .filter(file => /^dem-8-62-9[56]\.bin\.gz$/.test(file)).sort();
    event("seek-with-pending-height", { position: end.position, requests: end.tiles.heights, grids });
    assert(end.tiles.heights.pending, "external detail settled before the control");
    hold.resolve();

    // Move through more than 24 individual tiles, then back to the first
    // patch. Every stop is beyond the local photo boundaries.
    const stops = [];
    for (const n of [10000, 8400, 6800, 5200, 4000, 10000]) {
      const previous = await read(page);
      await seek.evaluate((el, n) => {
        el.valueAsNumber = n;
        el.dispatchEvent(new Event("input", { bubbles: true }));
      }, n);
      await page.waitForFunction(f => {
        const r = window.__ride.state();
        return r.frames > f + 5 && r.panelAt.s === r.sHead && !r.land.building && !window.__ride.tiles.photos.pending &&
          !document.querySelector("[data-r=coverage]").textContent.includes("photos loading");
      }, previous.frames);
      const at = await read(page);
      assert.equal(at.trace, start.trace);
      stops.push({ n, position: at.position, caption: at.caption, requests: seen.size, cached: at.tiles.photos.cached });
    }
    event("photo-fixture", { sha256: sha(checker), stops });
    assert.deepEqual(grids, ["dem-8-62-95.bin.gz", "dem-8-62-96.bin.gz"]);
    assert.equal(end.land.elevation.got, start.land.elevation.got + 2, "local grids waited on an off-site height");
    assert(seen.size > 24);
    assert.equal(stops.at(-1).requests, stops.at(-2).requests);
    assert(stops.at(-1).cached > stops.at(-2).cached);
    for (const stop of stops) assert.match(stop.caption, /Aerial photos available/, JSON.stringify(stop));
    await leave(page);
  } finally {
    hold.resolve();
  }
}

// The mode button changes before the frame. A picture of the previous
// camera (or the flight between them) is not evidence of the selected view.
function framing(name, state, expected) {
  const centre = state.head.slice();
  centre[1] += 2.4;
  const distance = movement(state.eye, centre);
  event("framing", { name, frames: state.frames, expected, distance });
  // Both positions are rounded to 0.1 m on all three axes.
  assert(Math.abs(distance - expected) <= Math.sqrt(3) * .1,
    name + " expected " + expected + " m, saw " + distance + " m");
}
async function scenic(page, phone) {
  const prefix = phone ? "phone-" : "";
  const roster = phone ? ["glacier"] : manifest.stops.map(p => p.id);
  await page.waitForSelector("[data-board]:enabled");
  const times = await page.evaluate(() => window.rideTimes);
  assert(times.scenic && !times.week, "scenic trip delayed to the end of the week");
  event(prefix + "boardable", times);
  await capture(page, prefix + "scenic-map", false);
  for (const id of roster) {
    const name = prefix + id;
    const visible = await picture(page, name, await choose(page, id));
    const s = await moving(page, name, visible);
    exact(s, { stop: id, renderer: phone ? "WebGL2" : "WebGPU", quality: "fast" });
    assert(s.land.elevation.missing === 0 && s.land.imagery.missing === 0);
    assert(s.land.elevation.got + s.land.elevation.cached <= 22);
    assert(s.land.imagery.got + s.land.imagery.cached <= 18);
    assert(s.reading.height !== null && s.reading.grade !== null && s.sunElevation > 0);
    assert(s.land.bounds[1] > s.land.bounds[0]);
    assert(Object.values(s.land.vegetation).some(n => n > 0));
    assert.match(s.caption, /Fine elevation · Aerial photos available/);
    await terrain(page, id, s);
    if (id === "glacier") {
      await page.locator("[data-r=pause]").click();
      const pause = await read(page);
      assert(!pause.playing);
      for (const quality of ["high", "ultra", "fast"]) {
        const f = (await read(page)).frames, begin = Date.now();
        await page.locator("[data-q=" + quality + "]").click();
        await page.waitForFunction(([q, f]) => {
          const s = window.__ride.state();
          return s.quality === q && s.frames >= f + 12;
        }, [quality, f]);
        exact(await read(page), { trace: s.trace, twin: pause.twin, mode: "chase", quality });
        await capture(page, name + "-" + quality);
        assert.deepEqual(errors, []);
        event("quality", { name, quality, elapsedMs: Date.now() - begin });
      }
      await page.locator("[data-r=sum]").click();
      assert.match(await page.locator(".rd-facts").innerText(), /assumed equipment/i);
      await capture(page, name + "-facts", false);
      await page.locator("[data-r=sum]").click();
      const radius = phone ? 25 * 844 / 390 : 34;
      for (const mode of ["cab", "lineside", "above", "chase"]) {
        const previous = await read(page);
        const control = page.locator("[data-cam=" + mode + "]");
        await control.evaluate(button => {
          button.addEventListener("click", () => {
            const at = window.__ride.state().frames;
            window.cameraDraw = null;
            function drawn() {
              const s = window.__ride.state();
              if (s.frames > at) window.cameraDraw = s;
              else requestAnimationFrame(drawn);
            }
            requestAnimationFrame(drawn);
          }, { once: true });
        });
        await control.click();
        await page.waitForFunction(() => !!window.cameraDraw);
        const first = await page.evaluate(() => window.cameraDraw);
        exact(first, { mode, trace: s.trace, twin: pause.twin });
        if (mode === "above" || mode === "chase")
          framing(name + "-" + mode, first, mode === "above" ? 420 : radius);
        await page.waitForFunction(([mode, eye]) => {
          const s = window.__ride.state();
          return s.mode === mode && s.eye.some((v, i) => Math.abs(v - eye[i]) > .5);
        }, [mode, previous.eye]);
        exact(await read(page), { mode, trace: s.trace, twin: pause.twin });
        await capture(page, name + "-" + mode, false);
      }
      if (phone) {
        const check = async (label, distance) => {
          const before = await read(page);
          await page.waitForFunction(f => window.__ride.state().frames >= f + 3, before.frames);
          const current = await read(page);
          exact(current, { mode: "chase", trace: s.trace, twin: pause.twin });
          framing(label, current, distance);
        };
        await page.setViewportSize({ width: 1350, height: 900 });
        await check("landscape", 34);
        await page.locator(".rd-canvas").press("+");
        await check("closer", 34 / 1.25);
        await page.setViewportSize({ width: 390, height: 844 });
        await check("keep-manual", 34 / 1.25);
        await page.locator("[data-cam=chase]").click();
        await check("reset-portrait", radius);
      }
    }
    await leave(page);
  }
}
async function faults(browser, origin) {
  const centre = "dem-13-1974-3072.bin.gz", swapped = "dem-13-1975-3072.bin.gz";
  let action = "missing";
  const hits = { missing: 0, wrong: 0, delay: 0, cancel: 0 };
  const delay = Promise.withResolvers(), abandoned = Promise.withResolvers();
  const page = await open(browser, origin, 1440, false, async (route, url) => {
    if (!url.pathname.startsWith("/assets/" + source + "/dem-")) return false;
    const file = basename(url.pathname);
    if (action === "missing") {
      hits.missing++;
      await route.abort("failed");
    } else if (action === "wrong" && file === centre) {
      hits.wrong++;
      const other = input(join(source, swapped));
      assert.notEqual(sha(other), sha(input(join(source, centre))));
      await route.fulfill({ body: other, contentType: "application/octet-stream" });
    } else if (action === "delay" && file === centre) {
      hits.delay++;
      await delay.promise;
      await route.continue();
    } else if (action === "cancel") {
      hits.cancel++;
      await abandoned.promise;
      await route.continue().catch(() => {});
    } else return false;
    return true;
  });
  try {
    const navigation = await page.evaluate(() => performance.timeOrigin);
    for (const fault of ["missing", "wrong"]) {
      action = fault;
      const visible = await picture(page, fault, await choose(page, "iowa"));
      await page.waitForFunction(() => {
        const ride = window.__ride;
        return !ride.state().land.building && !ride.tiles.heights.pending &&
          !document.querySelector("[data-r=coverage]").textContent.includes("loading");
      });
      const raw = await moving(page, fault, visible);
      assert(hits[fault] && raw.land.elevation.missing > 0);
      exact(raw.reading, { height: null, grade: null });
      if (fault === "missing") {
        assert.equal(raw.land.gaps, raw.land.vertices);
        assert.match(raw.caption, /Elevation unavailable/);
      } else {
        assert.match(raw.caption, /Regional relief/);
        assert.equal(raw.land.elevation.missing, 1);
        await terrain(page, "iowa", raw, 12);
      }
      await leave(page);
    }
    action = "delay";
    const delayed = await picture(page, action, await choose(page, "iowa"));
    assert.equal(hits.delay, 1);
    assert(delayed.land.elevation.pending > 0 && delayed.reading.height === null);
    assert.match(delayed.caption, /Regional relief/);
    delay.resolve();
    await page.waitForFunction(() => window.__ride.state().reading.grade !== null);
    const back = await moving(page, action, delayed);
    assert.match(back.caption, /Fine elevation/);
    await terrain(page, "iowa", back);
    await leave(page);

    action = "cancel";
    const withheld = await picture(page, action, await choose(page, "donner"));
    assert(hits.cancel > 0);
    assert(withheld.land.elevation.pending > 0, "boarding waited for withheld terrain requests to time out");
    await leave(page);
    action = "recovered";
    const fresh = await picture(page, action, await choose(page, "tehachapi"));
    abandoned.resolve();
    const replay = await moving(page, action, fresh);
    exact(replay, { stop: "tehachapi", trace: fresh.trace, aborted: false });
    await terrain(page, "tehachapi", replay);
    await leave(page);
    assert.equal(await page.evaluate(() => performance.timeOrigin), navigation, "page reloaded");
    event("faults", hits);
    console.log("withheld, swapped, released late, cancelled requests", hits);
  } finally {
    delay.resolve();
    abandoned.resolve();
    await page.context().close();
  }
}
async function main() {
  assert(["before", "matched", "default", "early", "scenic", "phone", "faults", "service", "weeks", "shapes", "entry", "entry-stage", "travel"].includes(run));
  mkdirSync(dir);
  for (const file of files.filter(f => /^(frr\.|routes\.|service\.|lines\.bin\.|facts\.bin\.|terminals\.)/.test(f)))
    inputs[file] = sha(input(file));
  const { browser, origin } = await startBrowser();
  const version = browser.version();
  try {
    if (run === "service") await service(await open(browser, origin, 1440, false), version);
    else if (run === "faults") await faults(browser, origin);
    else if (run === "early") await early(await open(browser, origin, 1440, false));
    else if (run === "weeks") await weeks(browser, origin);
    else if (run === "shapes") await shapes(browser, origin);
    else if (run === "entry" || run === "entry-stage") await entry(await open(browser, origin, 1440, false));
    else if (run === "travel") await travel(browser, origin);
    else if (run === "scenic" || run === "phone") {
      const phone = run === "phone";
      await scenic(await open(browser, origin, phone ? 390 : 1440, phone), phone);
    } else await matched(await open(browser, origin, 1440, false));
    if (!before && run !== "service") checkInputs();
    assert.deepEqual(errors, []);
  } finally {
    output("browser.json", JSON.stringify({ run, version, inputs, assets, results, shots, blocked, diagnostics, errors }, null, 2));
    await browser.close();
  }
}
main().catch(err => { console.error(err); process.exitCode = 1; }).finally(() => server.close());
