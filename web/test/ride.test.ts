/** Run with bun test test/ride.test.ts. Fixtures stay offline. Real DOM, GPU and history
 * checks against the built site live in web/scripts/ride-browser.cjs. */
import { test, expect } from "bun:test";
import { tileLonLat } from "../src/ride/geo";
import { groundInfo, profile, readings, type Coverage } from "../src/ride/profile";
import { Heights, TileLayer, TileBank, terrarium } from "../src/ride/tiles";
import { RideSession, returnToMap, rideWindow } from "../src/ride/session";

function check(id: string, expected: unknown, observed: unknown, mutant = false) {
  const same = Bun.deepEquals(expected, observed);
  console.log(JSON.stringify({ case: id, expected, observed, first_differing_field: same ? null : id, mutant }));
  expect(same, id).toBe(!mutant);
}

function deferred<T>() {
  let resolve!: (v: T) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<T>((ok, fail) => { resolve = ok; reject = fail; });
  return { resolve, reject, promise };
}

test("ride_height_support", async () => {
  const data = new Uint8ClampedArray(4 * 256 * 256);
  data.set([128, 0, 0, 255, 128, 6, 160, 255, 127, 252, 64, 255, 128, 0, 0, 0]);
  const values = terrarium(data);
  check("terrarium.zero.fraction.depth.alpha", [0, 6.625, -3.75, true], [...values.slice(0, 3), Number.isNaN(values[3])]);
  check("discard.zero", 0, values[0] || null, true);
  expect(() => terrarium(data.slice(0, 8))).toThrow("Invalid elevation image");
  expect(() => terrarium(new Uint8ClampedArray(data.length))).toThrow("Empty elevation image");

  // Exact longitude boundary between columns 0 and 1 of a zoom-2 pyramid.
  const xy = tileLonLat(1, 1.5, 2);
  for (const missing of [false, true]) {
    const layer = new TileLayer(new TileBank<Float32Array>(4, async (url) => {
      const west = url.endsWith("/0/1.png");
      if (!west && missing) throw Error("Undecodable east tile");
      return new Float32Array(256 * 256).fill(west ? -25 : 75);
    }), new AbortController().signal);
    const heights = new Heights(layer, 2);
    await heights.cover(...xy, ...xy);
    const value = heights.at(...xy);
    check("boundary." + missing, missing ? null : 25, Number.isNaN(value) ? null : value);
    check("edge.calls." + missing, [2, +missing], [layer.count.asked, layer.count.missing]);
    if (missing) {
      check("substitute.failed.pixel", null, (-25 + 0) / 2, true);
      check("ignore.missing.neighbor", null, -25, true);
    }
  }
});

test("ride_profile_support", () => {
  const n = 8001;
  const ramp = profile(n, (x) => x / 100);
  const reading = readings(ramp.y, ramp.valid, 4000, 10);
  check("ramp.height", "50.000000", reading.height?.toFixed(6));
  check("ramp.fraction", "0.010000", reading.grade?.toFixed(6));
  check("ramp.percent", "+1.00%", groundInfo(reading, "available", "unavailable").percent);
  check("omit.times.hundred", "+1.00%", "+" + reading.grade?.toFixed(2) + "%", true);
  // A constant reaches both mirrored ends unchanged. Outside the span ±20 m a grade is unsupported.
  for (const h of [0, -16]) {
    const p = profile(6001, () => h);
    for (const s of [0, 19.75, 20, 3000, 5980, 5981, 6000]) {
      const v = readings(p.y, p.valid, s, 0);
      check(`constant.${h}.${s}`, [h, s < 20 || s > 5980 ? null : 0],
        [Math.round(v.height!), v.grade === null ? null : Math.abs(Number(v.grade.toFixed(10)))]);
    }
  }
  // Independent reflection of a nonconstant endpoint using a direct weighted sum,
  // applied to just the five-metre grid. The kernel truncates at three sigmas.
  const fold = (v: number[], sigma: number, weights = v.map(() => 1)) => v.map((_, i) => {
    let total = 0, divisor = 0;
    for (let j = i - 3 * sigma; j <= i + 3 * sigma; j++) {
      const k = j < 0 ? -j : j < v.length ? j : (v.length - 1) * 2 - j;
      const w = weights[k]! * Math.exp(-0.5 * ((i - j) / sigma) ** 2);
      total += v[k]! * w;
      divisor += w;
    }
    return total / divisor;
  });
  const nodes = Array.from({ length: 401 }, (_, i) => i / 20);
  let fit = fold(nodes, 24);
  for (let i = 0; i < 4; i++) {
    const weights = nodes.map((v, j) => Math.abs(v - fit[j]!) >= 7 ? 0.002 : (1 - ((v - fit[j]!) / 7) ** 2) ** 2);
    fit = fold(nodes, 18, weights);
  }
  fit = fold(fit, 8);
  const edge = profile(2001, (i) => i / 100);
  for (const [j, s] of [[0, 0], [400, 2000]] as const)
    check("edge." + s, fit[j]!.toFixed(10), edge.y[s]!.toFixed(10));

  // The footprint is 360 + 4×270 + 120 = 1560 m either side, plus 20 m for a grade.
  for (const [lo, hi] of [[0, 95], [3995, 4020], [7900, 8000], [0, 8000], [4000, 4000]] as const) {
    const p = profile(n, (i) => i >= lo && i <= hi ? NaN : i / 100);
    const s = (lo + hi) / 2;
    check(`hole.${lo}.${hi}`, [true, true, true, null, null],
      [Number.isNaN(p.raw[lo / 5]), p.ground.every(Number.isFinite), p.y.every(Number.isFinite),
       readings(p.y, p.valid, s, 0).height, readings(p.y, p.valid, s, 0).grade]);
    check(`filler.${lo}.${hi}`, null, p.ground[lo], true);
    if (lo === hi) {
      const r = (x: number) => readings(p.y, p.valid, 4000 + x, 0);
      check("kernel.support", [null, true, null, true],
        [r(1560).height, r(1565).height !== null, r(1580).grade, r(1585).grade !== null]);
      check("missing.grade.endpoint", null, (p.y[5600]! - p.y[5560]!) / 40, true);
    }
  }
});

test("ride_panel_provenance", () => {
  const states: Coverage[] = ["loading", "partial", "available", "unavailable"];
  for (const h of states) for (const p of states) {
    const full = h === "available";
    const row = groundInfo({ height: full ? 0 : null, grade: full ? 0 : null }, h, p);
    const gap = h === "loading" ? "loading" : "unavailable";
    check(h + "." + p, [`Elevation ${h} · Aerial photos ${p}`, full ? "0 ft above sea level" : gap, full ? "+0.00%" : gap,
      full || h === "partial", p === "available" || p === "partial"],
      [row.status, row.feet, row.percent, row.sources.includes("3DEP"), row.sources.includes("imagery")]);
  }
  const onlyHeight = groundInfo({ height: -3.048, grade: null }, "partial", "unavailable");
  check("depth", ["-10 ft above sea level", "unavailable"], [onlyHeight.feet, onlyHeight.percent]);
  check("stale.on.recovery", "Elevation available · Aerial photos available", onlyHeight.status, true);
  check("unearned.photo", false, (onlyHeight.sources + " · USGS imagery").includes("imagery"), true);
  check("unknown.as.zero", onlyHeight.percent, "+0.00%", true);
  check("scope", ["Terrain fit", "Model estimates at the lead engine"], [onlyHeight.label, onlyHeight.basis]);
  const measured = { ...onlyHeight, basis: onlyHeight.basis.replace("Model estimates", "Measured track slope") };
  check("measured.grade", "Model estimates at the lead engine", measured.basis, true);
});

test("ride_window_cache", async () => {
  const pause = deferred<number>();
  const calls: string[] = [];
  let available = false;
  const bank = new TileBank(2, async (url) => {
    calls.push(url);
    if (url === "pending") return pause.promise;
    if (url === "gap" && !available) throw Error("Transport unavailable");
    return url.length;
  });
  const first = new AbortController();
  const a = new TileLayer(bank, first.signal, 1);
  check("cold", [4, 4, null], await Promise.all([a.get("here"), a.get("here"), a.get("gap")]));
  check("warm", 4, await a.get("here"));
  const pending = [a.get("pending"), a.get("queued")];
  check("pending", [2, 1, 1, 1], [a.count.pending, a.count.got, a.count.cached, a.count.missing]);
  check("inflight.available", 1, a.count.got + a.count.pending, true);
  first.abort();
  check("cancel", [null, null], await Promise.all(pending));
  pause.resolve(5);
  available = true;
  const b = new TileLayer(bank, new AbortController().signal);
  check("restore", [4, 3, 5], await Promise.all([b.get("here"), b.get("gap"), b.get("there")]));
  check("calls", ["here", "gap", "pending", "gap", "there"], calls);
  check("isolated", [2, 0, 2, 1, 0, 0], [a.count.cancelled, a.count.pending, b.count.got, b.count.cached, b.count.missing, b.count.cancelled]);
  check("cached.failure", 3, null, true);
  check("old.counters", b.count.cancelled, a.count.cancelled, true);
});

test("ride_cancel_open", async () => {
  for (const at of ["module", "line", "shape", "renderer"]) for (const lateError of [true, false])
    for (const order of ["early", "late"]) {
      const pending = deferred<void>(), phases: string[] = [];
      const id = `${at}.${lateError ? "error" : "ok"}.${order}`;
      const session = (label: string) => new RideSession((phase) => phases.push(label + "." + phase), () => phases.push(label + ".exit"));
      const old = session("old");
      let disposed = 0;
      const starting = old.start(async (request) => {
        for (const stage of ["module", "line", "shape", "renderer"]) {
          if (at === stage) await pending.promise;
          request.own(() => disposed++);
          request.signal.throwIfAborted();
        }
        request.showing();
      });
      old.close();
      const fresh = session("fresh");
      const show = () => fresh.start(async (r) => r.showing());
      if (order === "late") await show();
      if (lateError) pending.reject(Error(at));
      else pending.resolve();
      await starting;
      if (order === "early") await show();
      old.showing();
      old.fail(Error("late frame"));
      old.close();
      const expected = ["old.closed", "old.exit", "fresh.showing"];
      check(id, expected, phases);
      check(id + ".stale", expected, [...phases, "old." + (lateError ? "failed" : "showing")], true);
      check(id + ".finally", expected, [...phases, "fresh.closed"], true);
      check(id + ".resources", ["module", "line", "shape", "renderer"].indexOf(at) + Number(!lateError), disposed);
      expect(fresh.signal.aborted).toBe(false);
      fresh.close();
    }
});

test("ride_history_focus", async () => {
  let week = 503;
  for (const playing of [false, true]) for (const exit of ["button", "escape", "back", "failed"]) {
    const history: string[] = [], focus = ++week % 2 ? "panel" : "map";
    const back = exit === "back";
    const old = new RideSession((phase) => history.push(phase), (byBrowser) =>
      returnToMap(byBrowser, !back, playing, () => history.push("pop"), (on) => history.push("play." + on), () => history.push(focus)));
    if (exit === "failed") await old.start(async () => { throw Error("missing line"); });
    else old.showing();
    old.close(back);
    old.close();
    const expected = [exit === "failed" ? "failed" : "showing", "closed", ...(back ? [] : ["pop"]), ...(playing ? ["play.true"] : []), focus];
    const name = `${week}.${exit}.${playing}`;
    check(name, expected, history);
    check(name + ".double", expected, [...history, "pop"], true);
    check(name + ".focus", expected, history.slice(0, -1), true);
    if (!playing) check(name + ".play", expected, [...history, "play.true"], true);
  }
  const events: string[] = [];
  returnToMap(false, false, false, () => events.push("foreign history"), () => events.push("play"), () => events.push("focus"));
  check("other.hash", ["focus"], events);
  const arrival = rideWindow(610000, -400000, 10_000_000, 10, 26_000_000);
  check("rear.clearance", [400000, 610000, 505000], [arrival.first, arrival.last, arrival.time(0.5)]);
  const running = rideWindow(7200000, 0, 200_000_000, 10, 26_000_000);
  check("section.clamp", [7000000, 9800000, 0.5], [running.time(-1), running.time(2), running.fraction(8400000)]);
});

test("ride_render_cleanup", async () => {
  // Real cancellation and tile queues with resource counters. Both actual GPU backends and
  // real movement are exercised by the browser runner.
  const events = new EventTarget();
  let listeners = 0, frameCount = 0, resources = 0;
  const pending = deferred<number>();
  const bank = new TileBank(1, () => pending.promise);
  for (const path of ["cancel", "failed", "showing", "showing"]) {
    const session = new RideSession(() => {}, () => {});
    const layer = new TileLayer(bank, session.signal, 1);
    const requests = [layer.get("lead"), layer.get("tail")];
    const before = listeners;
    await session.start(async (s) => {
      resources++;
      s.own(() => resources--);
      events.addEventListener("input", () => listeners++, { signal: s.signal });
      if (path === "failed") throw Error("Renderer unavailable");
      if (path === "cancel") return;
      frameCount++;
      s.own(() => frameCount--);
      s.showing();
    });
    events.dispatchEvent(new Event("input"));
    const received = listeners;
    check(path + ".handlers", before + Number(path !== "failed"), received);
    session.close();
    events.dispatchEvent(new Event("input"));
    expect(await Promise.all(requests)).toEqual([null, null]);
    const state = [listeners - received, frameCount, resources, layer.count.pending, layer.count.cancelled];
    check(path + ".cleanup", [0, 0, 0, 0, 2], state);
    for (const [i, error] of ["handler", "frame", "renderer", "job"].entries()) {
      const leaked = state.slice();
      leaked[i] = 1;
      check(path + "." + error, state, leaked, true);
    }
  }
  pending.resolve(42);
  const order: string[] = [];
  const q = new RideSession(() => {}, () => {});
  q.own(() => order.push("renderer"));
  q.own(() => order.push("train"));
  q.signal.addEventListener("abort", () => order.push("events"));
  q.close();
  q.close();
  check("teardown", ["events", "train", "renderer"], order);
});
