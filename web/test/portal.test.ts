import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { trainTarget, trainViews } from "../src/portal";
import { fitCountry, mapArea, mapScale } from "../src/national/map";
import { ROADS, plan, replayClock, scenario, systemSpeed, tripTimer, validateWeekly, week, type Group, type Road, type Week } from "../src/national/ops";
import { dwellLabel, mapClock, reportHtml, weeklyChart } from "../src/national/report";
import { facts, network as readNetwork, tile, unpack, weeklyHeaders, type Route, type Service, type Terminal } from "../src/national/data";
import { run } from "../src/client/wasi";

const { checkView, files, views } = require("../../tools/public_rail/test_through_web.cjs");
const web = resolve(import.meta.dir, "..");
const network = "/simulator/", train = network + "train/";

function check(id: string, actual: unknown, expected: unknown) {
  console.log(id, { expected, actual });
  expect(actual, id).toEqual(expected);
}

test("portal_train_fragments preserves the viewer's exact controls without redirecting map history", () => {
  const local = "http://127.0.0.1:8081", search = "?scene=7&item=1&item=2&next=https%3A%2F%2Fexample.org";
  const supported = Object.keys(views).sort();
  check("BDX-0109 views", [...trainViews].sort(), supported);
  for (const hash of [...supported, "", "#ride", "#FREIGHT", "#map", "#freight/extra", "#//example.org"]) {
    for (const path of [network, "/simulator", network + "index.html", train]) {
      const url = new URL(path + search + hash, local);
      const expected = path !== train && supported.includes(hash) ? train + search + hash : null;
      const target = trainTarget(url);
      expect(target, "redirect " + url.href).toBe(expected);
      if (target) {
        const next = new URL(target, url);
        expect(next.origin).toBe(local);
        expect(trainTarget(next), "redirect loop").toBeNull();
        expect(trainTarget(url), "repeated request").toBe(target);
      }
    }
  }
  const state = { edition: "BDX-0109", canvases: 3, dialog: null };
  checkView("#brakes", { ...state, ...views["#brakes"] });
  expect(() => checkView("#brakes", { ...state, ...views["#brakes"], lens: "cab" })).toThrow("#brakes lens");
  expect(() => checkView("#freight", state)).toThrow("#freight dialog");
});

// The build needs the pinned simulator page, which Git ignores (src/build.ts), so a fresh checkout such
// as CI can only check a site built elsewhere (OUT_DIR).
const siteBuildable = !!process.env.OUT_DIR || existsSync(process.env.SIMULATOR ?? join(web, "data/simulator.html"));
test.skipIf(!siteBuildable)("portal_assets_distinct checks the delivered editions, data and both picture sizes", () => {
  const site = process.env.OUT_DIR ? resolve(web, process.env.OUT_DIR)
    : mkdtempSync(join(process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir(), "frr-portal."));
  if (!process.env.OUT_DIR) {
    const run = Bun.spawnSync(["bun", "run", "build"], { cwd: web, env: { ...process.env, OUT_DIR: site }, stderr: "inherit" });
    expect(run.exitCode, "build in " + site).toBe(0);
  }
  const snapshot = files(site);
  check("published national data", [Object.keys(snapshot.data).length - 1, snapshot.details], [5, 245]);
  check("share versions", new Set(Object.values(snapshot.images)).size, 4);
  const get = (key: string) => readFileSync(join(site, key));
  function altered(file: string, replace: (b: Buffer) => Buffer, reason: string) {
    const read = (key: string) => key === file ? replace(get(key)) : get(key);
    expect(() => files(site, read), file).toThrow(reason);
    console.log("detected", file, "first mismatch", reason);
  }
  altered(train + "index.html", () => get(network + "index.html"), "train head insertion");
  altered(network + "index.html", () => get(train + "index.html"), "network page");
  altered("/media/share-network.jpg", () => get("/media/share-train.jpg"), "preview bytes");
  altered("index.html", b => Buffer.from(b.toString().replaceAll(train + "#freight", train)), "home simulator links");
  altered(snapshot.line, b => b.subarray(1), "stage line SHA-256");
  altered(train + "index.html", b => { b[b.length - 2] = 0; return b; }, "train bytes after");
  altered(snapshot.data["service.json"], b => b.subarray(1), "network bytes");
}, 60000);

test("portal_control_access fits a country between side panels and above phone sheets", () => {
  const bounds: [number, number, number, number] = [-2500000, -1500000, 2500000, 1500000];
  for (const [w,h,top,bottom,left,right] of [[1350,900,164,844,272,1014], [390,844,238,436,0,390],
    [320,640,238,412,0,320], [320,640,238,160,310,10]] as const) {
    const area = mapArea(w,h,top,bottom,left,right);
    const view = fitCountry(w,h,area,bounds);
    expect(view.scale).toBeGreaterThan(0);
    expect(area.height).toBeGreaterThan(150);
    expect(area.width).toBeGreaterThan(280);
    expect(w/2 - view.x*view.scale).toBeCloseTo(area.cx, 8);
    expect(h/2 + view.y*view.scale).toBeCloseTo(area.cy, 8);
    expect(view.scale*5000000).toBeLessThan(area.width);
    expect(view.scale*3000000).toBeLessThan(area.height);
    for (const scale of [view.scale, view.scale/2, view.scale*2, .00001, 2]) {
      const bar = mapScale(scale,78);
      expect(bar.width).toBeLessThanOrEqual(78);
      expect(bar.width).toBeGreaterThan(30);
      expect(bar.width/bar.miles).toBeCloseTo(scale*1609.344,8);
    }
    console.log("fit", { w, h, area, view });
  }
});

test("portal_map_week displays every exact minute and stays there until the next one", () => {
  // A slow frame at 4 h/s advances the opening time by the 100 ms cap.
  check("paused after a capped frame", mapClock(243_360_000), "Day 3, 19:36");
  // Starting on January 1 UTC gives an independent calendar for days 1 through 7.
  const weekMs = 604_800_000;
  for (let ms = 0; ms < weekMs; ms += 60_000) {
    const utc = new Date(ms);
    const expected = `Day ${utc.getUTCDate()}, ${utc.toISOString().slice(11, 16)}`;
    expect(mapClock(ms), `at ${ms} ms`).toBe(expected);
    expect(mapClock(ms + 59_999.5), `end of minute starting at ${ms} ms`).toBe(expected);
  }
  check("week rollover", [mapClock(-0.5), mapClock(weekMs)], ["Day 7, 23:59", "Day 1, 00:00"]);
});

const service: Service = JSON.parse(readFileSync(join(web, "data/national/service.json"), "utf8"));
const terminals: Record<Road, Record<string, Terminal>> = JSON.parse(readFileSync(join(web, "data/national/terminals.json"), "utf8"));

// Independent of the view model. Use the raw EP 724 series, including the
// named reporter break, and check partial and missing inputs separately.
function sourceWeek(road: Road, i: number, src: Service = service) {
  const reporters = road === "CPKC" && i <= 423 ? ["CP","KCS"] : [road === "CSXT" ? "CSX" : road];
  const read = (key: string, re: RegExp) => reporters.flatMap(r =>
    Object.entries(src.series[r]![key]!).flatMap(([name, values]) => {
      const v = values[i];
      return re.test(name) && v != null ? [v] : [];
    }));
  // Recover the decimal values recorded by the source. The previous
  // floating-point sum reproduced the same half-tie error as the page.
  const total = (a: number[]) => a.length === 0 ? null :
    a.reduce((p, q) => p + Number(q.toFixed(2).replace(".", "")), 0) / 100;
  const avg = (a: number[]) => a.length === 0 ? null : total(a)! / a.length;
  return { reporters, speed: avg(read("speed", /^System/)), dwell: avg(read("dwell", /^System/)),
    online: total(read("online", /^Total$/)), held: total(read("held", / \/ Total$/)),
    units: total(read("carloads", / \/ Originated$/)), coal: total(read("carloads", /^Coal \/ Originated$/)) };
}

function compareWeek(k: Week, i: number, src = service) {
  const want = sourceWeek(k.road, i, src);
  const equal = (key: string, actual: unknown, expected: unknown) => {
    if (JSON.stringify(actual) !== JSON.stringify(expected))
      throw Error(k.road + " " + src.weeks[i] + " " + key + " expected " + JSON.stringify(expected) + " observed " + JSON.stringify(actual));
  };
  equal("reporters", k.reporters, want.reporters);
  equal("speed", k.system.speed, want.speed);
  equal("dwell", k.system.dwell, want.dwell);
  equal("online", k.online, want.online);
  equal("held", k.held, want.held);
  expect(k.commodities.reduce((n,[,v]) => n+v,0), k.road + " " + i + " units").toBeCloseTo(want.units!, 8);
  equal("coal", k.carloads.Coal, want.coal);
}

test("portal_map_week keeps counts, rates, provenance and missing observations separate", () => {
  const census = [0, 0];
  for (const [i] of service.weeks.entries()) for (const road of ROADS) {
    const k = week(service, road, terminals[road], i);
    compareWeek(k, i);
    if (road === "CPKC") {
      expect(k.observations.every(o => o.online !== null)).toBe(true);
      if (k.observations.length === 2) census[0]!++;
      else if (k.observations.length === 1) census[1]!++;
    }
  }
  check("CP + KCS / CPKC online observations", census, [424,81]);
  const cp = (i: number, s = service) => week(s, "CPKC", terminals.CPKC, i);
  const pair = cp(423), combined = cp(424);
  check("May 7 cars on line", pair.observations.map(o => o.online), [24961, 30263]);
  check("May 7 reported counts", [pair.online, pair.held], [55224, 23]);
  check("May 14 CPKC", [combined.online, combined.held, combined.system.speed], [59455, 22, 20.02]);
  check("Bensenville map and report rounding", [combined.dwell.Bensenville, dwellLabel(combined.dwell.Bensenville!)],
    [22.95, "23.0 h"]);
  check("observed and missing dwell", [dwellLabel(0),dwellLabel(null)],["0.0 h","n/a"]);
  check("name matching", [pair.dwellFrom["St. Paul"], pair.dwellFrom["Shreveport Yard"], pair.dwell["New Orleans"]], ["CP", "KCS", null]);
  check("actual coal zero", cp(504).carloads.Coal, 0);
  const s = structuredClone(service);
  s.series.CPKC!.carloads!["Coal / Originated"]![504] = null;
  s.series.CPKC!.speed!.System![424] = null;
  s.series.CPKC!.online!.Total![424] = null;
  check("CPKC despite missing system", [cp(424,s).reporters, cp(424,s).system.speed, cp(424,s).online], [["CPKC"], null, null]);
  const missing = cp(504,s);
  expect(missing.carloads.Coal).toBeNull();
  expect(() => compareWeek({ ...missing, carloads: { ...missing.carloads, Coal: 0 } }, 504,s)).toThrow("coal expected null");
  const ns = week(service, "NS", terminals.NS, 161);
  check("automotive zero keeps its own provenance", [ns.carloads.Automotive, ns.speed.Automotive, ns.speedFrom.Automotive], [470, 0, "Automotive"]);
  const cn = week(service, "CN", terminals.CN, 504);
  check("CN missing automotive speed", [cn.online, cn.speed.Automotive, cn.speedFrom.Automotive], [38619.29,23.79,"System"]);
  expect(() => compareWeek({ ...pair, online: 27612 },423)).toThrow("online expected 55224");
  expect(() => compareWeek({ ...pair, held: 11.5 },423)).toThrow("held");
  expect(() => compareWeek({ ...pair, reporters: ["CP"] },423)).toThrow("reporters expected");
  expect(() => compareWeek({ ...pair, system: { ...pair.system, speed: 21.71 } },423)).toThrow("speed expected");
  const html = reportHtml(service, 423, { CPKC: pair } as Record<Road, Week>, "CPKC", "CPKC");
  for (const raw of ["24,961", "30,263", "55,224", "21.71", "25.91", "23.8", "23.0", "15</td><td>8", "A car can appear in both"])
    expect(html).toContain(raw);
}, 30000);

test("portal_map_week rounds half tenths only after combining the published readings", () => {
  function panel(road: Road, date: string) {
    const i = service.weeks.indexOf(date);
    const view = week(service, road, terminals[road], i);
    const html = reportHtml(service, i, { [road]: view } as Record<Road, Week>, road, road);
    return { view, html };
  }
  const cp = panel("CPKC", "2022-06-15");
  check("CP and KCS speed mean", cp.view.system.speed, 25.55);
  expect(cp.html).toContain('data-figure="speed">25.6</b>');
  expect(cp.html).toContain("Jun 15, 2022 · CP + KCS mean · 25.6 mph");
  const dwell = panel("CPKC", "2017-05-24");
  check("CP and KCS dwell mean", dwell.view.system.dwell, 18.55);
  expect(dwell.html).toContain('data-figure="dwell">18.6</b>');
  const cn = panel("CN", "2018-04-11");
  check("CN trains held sum", cn.view.held, 3.85);
  expect(cn.html).toContain('data-figure="held">3.9</b>');
  const up = panel("UP", "2023-05-03");
  check("UP intermodal units", up.view.carloads.Intermodal, 57673);
  expect(up.html).toContain("<td>57,673</td><td>37.5</td>");
});

function verifyTrend(html: string, i: number) {
  const read = [...html.matchAll(/<path data-series="([^"]+)" d="([^"]+)"/g)];
  const values = service.weeks.map((_, j) => sourceWeek("CPKC", j).speed!);
  const lo = Math.floor(Math.min(...values)), hi = Math.ceil(Math.max(...values));
  const point = (j: number) => [(26 + 267 * j / 504).toFixed(2), (82 - 74 * (values[j]! - lo) / (hi - lo)).toFixed(2)];
  const segments = read.map(m => [m[1], [...m[2]!.matchAll(/[ML]([\d.]+) ([\d.]+)/g)].map(p => [p[1],p[2]])] as const);
  if (segments.length !== 2 || segments[0]![0] !== "CP + KCS" || segments[1]![0] !== "CPKC" ||
      segments[0]![1].length !== 424 || segments[1]![1].length !== 81) throw Error("reporting break");
  for (const [j, p] of segments.flatMap(s => s[1]).entries())
    if (String(p) !== String(point(j))) throw Error("speed point " + j + " expected " + point(j) + " observed " + p);
  const marker = /data-marker="([^"]+)" cx="([^"]+)" cy="([^"]+)"/.exec(html);
  if (marker?.[1] !== service.weeks[i] || String(marker?.slice(2)) !== String(point(i))) throw Error("selected marker");
  const [y,m,d] = service.weeks[i]!.split("-");
  const month = new Date(Date.UTC(+y!, +m!-1, +d!)).toLocaleString("en-US",{month:"short",timeZone:"UTC"});
  const caption = html.match(/<figcaption>(.*?)<\/figcaption>/)?.[1];
  if (!caption?.startsWith(month+" "+Number(d)+", "+y+" · ") ||
      !caption.endsWith(values[i]!.toLocaleString("en-US",{minimumFractionDigits:1,maximumFractionDigits:1})+" mph")) throw Error("caption");
}

test("portal_weekly_chart plots both periods on the same dated axis with no bridge", () => {
  for (const i of [0,272,423,424,504]) verifyTrend(weeklyChart(service, "CPKC", i),i);
  const may = weeklyChart(service,"CPKC",424);
  expect(() => verifyTrend(may.replace('"CP + KCS"', '"CP"'),424)).toThrow("reporting break");
  expect(() => verifyTrend(may.replace(/L[\d.]+ [\d.]+/, "L3 3"),424)).toThrow("speed point 1 ");
  expect(() => verifyTrend(may.replace('data-marker="2025-05-14"', 'data-marker="2025-05-07"'),424)).toThrow("selected marker");
  expect(() => verifyTrend(may.replace("<figcaption>May 14", "<figcaption>May 7"),424)).toThrow("caption");
  const s = structuredClone(service);
  s.series.CP!.speed!.System![421] = null;
  s.series.CP!.speed!.System![422] = null;
  s.series.KCS!.speed!.System![422] = null;
  s.series.CPKC!.speed!.System![425] = null;
  s.series.CPKC!.speed!.System![426] = 0;
  const gap = weeklyChart(s,"CPKC",422);
  check("gap and denominator changes", [...gap.matchAll(/<path data-series="([^"]+)"/g)].map(m=>m[1]),
    ["CP + KCS","KCS","CP + KCS","CPKC","CPKC"]);
  expect(gap).not.toContain("data-marker");
  expect(gap).toContain("No reading");
  expect(gap).toContain("Apr 23, 2025 uses KCS only");
  expect(weeklyChart(service,"CPKC",423)).toContain("May 7, 2025 · CP + KCS mean · 23.8 mph");
  expect(weeklyChart(s,"CPKC",421)).toContain("Apr 23, 2025 · KCS ·");
  expect(systemSpeed(s,"CPKC",421).measured).toEqual(["KCS"]);
  expect(weeklyChart(s,"CPKC",425)).not.toContain("data-marker");
  const zero = weeklyChart(s,"CPKC",426);
  expect(zero).toMatch(/data-marker="2025-05-28" cx="[\d.]+" cy="82\.00"/);
  expect(zero).toContain("0.0 mph");
});

async function inputs() {
  const src = (name: string) => Bun.pathToFileURL(join(web, "data/national", name)).href;
  const [f, n, module] = await Promise.all([
    facts(src("facts.bin.gz")), readNetwork(src("lines.bin.gz")),
    WebAssembly.compile(await Bun.file(join(web, "engine/dist/frr.wasm")).arrayBuffer()),
  ]);
  const routes: Route[] = (await Bun.file(join(web, "data/national/routes.json")).json()).routes;
  const solve = (input: string) => run(module, ["replay-corridor","--scenario","trip.json"], { "trip.json": input });
  const groups = (i: number) => {
    const weeks = {} as Record<Road, Week>;
    for (const road of ROADS) weeks[road] = week(service, road, terminals[road], i);
    return plan(n, f, routes, weeks);
  };
  return { f, n, routes, solve, groups };
}

test("portal_map_week rejects a damaged file before redistributing or timing its trains", async () => {
  const { f, n, routes } = await inputs();
  const original = weeklyHeaders(service);
  const validate = (pairs = routes, svc = service) => validateWeekly(n,f,pairs,terminals,svc,original);
  validate();
  const first = routes[0]!;
  check("colocated terminals", routes.filter(r => r.legs.length === 0).map(r => r.miles), [0,0]);
  expect(() => validate([{} as Route])).toThrow("Unknown or duplicate route");
  expect(() => validate(routes.filter(r => r.road !== "BNSF"))).toThrow("Missing terminal routes");
  expect(() => validate(routes.slice(1))).toThrow("Missing terminal routes");
  expect(() => validate([...routes,first])).toThrow("Unknown or duplicate route");
  const wrong = (change: Partial<Route>) => () => validate([{ ...first, ...change }, ...routes.slice(1)]);
  expect(wrong({ miles:first.miles + .1 })).toThrow("route distance");
  expect(wrong({ legs:[0] })).toThrow("route link");
  expect(wrong({ legs:[-first.legs[0]!, ...first.legs.slice(1)] })).toThrow("Discontinuous");
  const other = routes[1]!;
  check("BNSF test destinations", [first.from, first.to, other.to], ["Barstow, CA", "Denver, CO", "Fort Worth, TX"]);
  expect(wrong({ legs: other.legs, miles: other.miles })).toThrow("Inconsistent route endpoint");
  expect(wrong({ legs: [], miles: 0 })).toThrow("Inconsistent route endpoint");
  const empty = routes.map(r => r.road === "BNSF" ? { ...r, legs: [], miles: 0 } : r);
  expect(() => validate(empty)).toThrow("Inconsistent route endpoint");
  const changed = structuredClone(service);
  const cn = changed.series.CN!.speed!["System (U.S.)"]!;
  cn.pop();
  expect(() => validate(routes,changed)).toThrow("weekly readings for CN");
  cn.push(null);
  validate(routes, changed);
  cn[cn.length-1] = 0;
  validate(routes, changed);
  cn[cn.length-1] = -5;
  expect(() => validate(routes,changed)).toThrow("weekly readings for CN");
  cn[cn.length-1] = 18.456;
  expect(() => validate(routes,changed)).toThrow("weekly readings for CN");
  cn[cn.length-1] = 0;
  changed.weeks[504] = "2026-11-31";
  expect(() => validate(routes,changed)).toThrow("reporting date");
  changed.weeks[504] = "2026-11-24";
  expect(() => validate(routes,changed)).toThrow("reporting date");
  changed.weeks[504] = "2026-11-25";
  changed.reporters.CN = "UP";
  expect(() => validate(routes,changed)).toThrow("weekly reporter for CN");
  changed.reporters.CN = "CN";
  const bnsf = changed.series.BNSF!;
  for (const [field,column] of [["held", "Manifest / Total"], ["speed","Intermodal"]] as const) {
    const before = bnsf[field]![column]!;
    delete bnsf[field]![column];
    expect(() => validate(routes,changed)).toThrow("weekly series for BNSF");
    bnsf[field]![column] = before;
    validate(routes,changed);
  }
  const cp = changed.series.CP!.carloads!;
  const { ["Coal / Originated"]: coal, ...partial } = cp;
  expect(coal).toHaveLength(505);
  changed.series.CP!.carloads = partial;
  expect(() => validate(routes,changed)).toThrow("weekly series for CP");
  changed.series.CP!.carloads = cp;
  changed.series.BNSF!.carloads = {};
  expect(() => validate(routes,changed)).toThrow("weekly series for BNSF");
  console.log("checked the real network, terminal pairs and dated series with absent, shifted and invalid inputs");
}, 60000);

test("portal_assets_distinct never fills truncated packed arrays with zeros", async () => {
  const root = join(web, "data/national");
  const net = await readNetwork(Bun.pathToFileURL(join(root,"lines.bin.gz")).href);
  const seen = new Set<number>();
  for (const [x,y] of net.tiles) {
    const path = join(root, "tiles", x + "_" + y + ".bin.gz");
    const { links, starts, points } = await tile(Bun.pathToFileURL(path).href);
    expect(starts.length).toBe(links.length + 1);
    expect(points.length).toBe(2 * starts.at(-1)!);
    for (const id of links) {
      if (id >= net.links || seen.has(id)) throw Error(path + " invalid or duplicate link " + id);
      seen.add(id);
    }
  }
  check("all network links have one full shape", seen.size, net.links);
  const raw = Bun.gunzipSync(readFileSync(join(root,"tiles/5_5.bin.gz")));
  const zipped = (b: Uint8Array<ArrayBuffer>) =>
    "data:application/gzip;base64," + Buffer.from(Bun.gzipSync(b)).toString("base64");
  await expect(unpack(zipped(raw.subarray(0,-1)))).rejects.toThrow("Incomplete network array points");
  const n = new DataView(raw.buffer, raw.byteOffset).getUint32(8, true);
  const header = JSON.parse(new TextDecoder().decode(raw.subarray(12, 12+n)));
  const damage = (column: string, index: number, value: number) => {
    const copy = Uint8Array.from(raw), edited = structuredClone(header);
    edited.arrays[column][index] = value;
    const bytes = new TextEncoder().encode(JSON.stringify(edited).padEnd(n));
    expect(bytes.length).toBe(n);
    copy.set(bytes,12);
    return zipped(copy);
  };
  await expect(unpack(damage("links",0,4))).rejects.toThrow("Invalid network array links");
  await expect(unpack(damage("points",3,1))).rejects.toThrow("Invalid network array points");
  await expect(unpack(damage("points",1,10000))).rejects.toThrow("Invalid network payload length");
  raw[7] = 1;
  await expect(unpack(zipped(raw))).rejects.toThrow("Invalid network file signature");
  console.log("caught damaged signature, offset, count, stride and a truncated coordinate plane in valid gzip streams");
}, 60000);

test("portal_replay_counts counts each eligible group once and checks both legs on the real engine", async () => {
  const { f, n, routes, solve, groups } = await inputs();
  const eligible = routes.filter(r => r.miles >= 50);
  check("ordered terminal pairs", [routes.length, eligible.length], [622,616]);
  const pair = (r: Route) => [r.road, r.from, r.to].join("/");
  expect(new Set(eligible.map(pair)).size).toBe(eligible.length);
  const latest = groups(504), oldest = groups(0);
  for (const [i, rows, trips, events] of [[504,latest,2990,8572212],[0,oldest,3080,8850300]] as const) {
    const population = ROADS.flatMap(road => {
      const active = new Set<string>();
      for (const who of sourceWeek(road, i).reporters)
        for (const [label, series] of Object.entries(service.series[who]!.carloads!)) {
          const [commodity, direction] = label.split(" / ");
          if (direction !== "Originated" || (series[i] ?? 0) <= 0) continue;
          active.add(commodity === "Coal" || commodity === "Grain" ? commodity :
            commodity === "Trailers" || commodity === "Containers" ? "Intermodal" :
            commodity === "Motor Vehicles and Equipment" ? "Automotive" : "Manifest");
        }
      return eligible.filter(r => r.road === road).flatMap(r => [...active].map(k => pair(r) + "/" + k));
    });
    expect(population.length).toBe(trips);
    expect(rows.map(g => pair(g.route) + "/" + g.kind).sort()).toEqual(population.sort());
    check(service.weeks[i]!, [rows.length, rows.reduce((a,g) => a + 6*g.route.legs.length,0)], [trips,events]);
    expect(rows.every(g => g.transit === null && g.events === 0 && !g.trace)).toBe(true);
  }
  const samples = new Map<string, Group>();
  for (const g of latest) {
    const name = g.road + "/" + g.kind;
    if (g.route.legs.length < (samples.get(name)?.links.length ?? Infinity)) samples.set(name,g);
  }
  check("active road by kind combinations", samples.size, 29);
  for (const [name, g] of samples) {
    const s = scenario(g,f,n,name + ", 2026-11-25");
    const answer = solve(JSON.stringify(s));
    const clock = replayClock(s, answer);
    const result = JSON.parse(answer.out), legs = g.route.legs;
    const distance = legs.reduce((d, l) => d + Math.round(f.miles[Math.abs(l)-1]! * 1609.344), 0);
    const first = legs[0]!, last = legs.at(-1)!;
    const from = f.nodeid[(first < 0 ? n.b : n.a)[Math.abs(first)-1]!];
    const to = f.nodeid[(last < 0 ? n.a : n.b)[Math.abs(last)-1]!];
    const arcs = legs.map(l => f.arc[Math.abs(l)-1]);
    const time = Math.ceil((distance + 20000*g.cars)*3600000000/(g.milliMph*1609344));
    check(name, [clock.transit, clock.events, result.loaded.terminal, result.empty.terminal,
      result.empty.start_ms, result.empty.rear_clear_ms, result.cycle_ms, result.reality],
      [time,6*arcs.length,to,from,time+g.dwellMs,2*time+g.dwellMs,2*time+g.dwellMs+g.originMs,"no-claim"]);
    expect(result.loaded.arcs).toEqual(arcs);
    expect(result.empty.arcs).toEqual(arcs.reverse());
    for (const leg of [result.loaded, result.empty]) {
      expect(leg.trace).toMatch(/^[\da-f]{64}$/);
      expect(leg.cars_arrived).toBe(g.cars);
      expect(leg.distance_mm).toBe(distance);
    }
    if (name !== "BNSF/Grain") continue;
    const mutations: [string,unknown][] = [
      ["reference","earlier week"],["input",""],["schema","cycle"],["reality","observed"],["scope","timetable"],
      ["cycle_ms",result.cycle_ms+1],["loaded.arcs",result.empty.arcs],["empty.arcs",result.loaded.arcs],
      ["empty.trace","0".repeat(64)],["loaded.trace",null],["empty.events",0],["empty.terminal",to],
      ["loaded.terminal",from],["loaded.rear_clear_ms",0],["empty.rear_clear_ms",time],
      ["empty.start_ms",time],["loaded.cars_arrived",g.cars-1],["empty.distance_mm",distance+1],
      ["empty.car_mm",0],["loaded.gross_kg_mm",result.empty.gross_kg_mm],
    ];
    for (const [field,value] of mutations) {
      const bad = structuredClone(result), [leg,key] = field.split(".");
      if (key) bad[leg!][key] = value;
      else bad[leg!] = value;
      expect(() => replayClock(s,{...answer,out:JSON.stringify(bad)}),field).toThrow("replay-corridor " + field);
      console.log("rejected", name, field);
    }
    expect(() => replayClock(s,{...answer,code:1})).toThrow("exited 1");
    expect(() => replayClock(s,{...answer,err:"incomplete"})).toThrow("incomplete");
  }
  expect(samples.has("BNSF/Grain")).toBe(true);
}, 240000);

test("portal_date_generation ignores superseded answers and keys the cache by the entire replay", async () => {
  const { f, n, groups, solve } = await inputs();
  function grain(i: number) {
    return groups(i).find(g => g.road === "BNSF" && g.kind === "Grain" &&
      g.route.from === "Galesburg, IL" && g.route.to === "Tulsa, OK")!;
  }
  const earlier = grain(402), later = grain(403);
  const first = "week of Dec 11, 2024", next = "week of Dec 18, 2024";
  const a = scenario(earlier, f, n, ""), b = scenario(later, f, n, "");
  // A real collision under the old key. The entire input except for its reference is the same.
  expect(a).toEqual(b);
  check("same route and clock", [a.cars,a.milli_mph,a.destination_ms,a.origin_ms,a.expected_cycle_ms],
    [110,25200,80280000,83520000,317718292]);
  const inputsSeen: string[] = [], digests: string[] = [];
  let fail = false;
  const time = tripTimer(async input => {
    const raw = solve(input);
    inputsSeen.push(JSON.parse(input).reference);
    digests.push(JSON.parse(raw.out).input);
    if (fail) throw Error("interrupted");
    return raw;
  });
  let finished = 0;
  const count = () => { finished++; };
  const again = (g: Group, label: string, facts = f) => time([g],facts,n,label,count,()=>false);
  await again(earlier,first);
  await again(later,next);
  await again({ ...earlier, transit: null },first);
  expect(inputsSeen[0]).toEndWith(first);
  expect(inputsSeen[1]).toEndWith(next);
  expect(new Set(digests).size).toBe(2);
  check("two dates then a cache hit", [finished, inputsSeen.length], [3,2]);
  // Change just one FRA arc number, retaining names, length and all clock inputs.
  const other = { ...f, arc: f.arc.slice() };
  other.arc[earlier.links[0]!] = 9000001;
  await again({ ...earlier, transit: null },first,other);
  check("changed geometry", [finished, inputsSeen.length, new Set(digests).size], [4,3,3]);
  const retry = { ...later, cars: 109, transit: null };
  fail = true;
  await expect(again(retry,next)).rejects.toThrow("interrupted");
  check("unfinished is not timed", [retry.transit,finished], [null,4]);
  fail = false;
  await again(retry,next);
  check("retry of different consist", [finished, inputsSeen.length], [5,5]);
  expect(retry.transit).not.toBeNull();

  for (const outcome of ["success","error"]) {
    let generation = 1;
    const old = { ...earlier, transit: null, events: 0, trace: "" };
    const current = { ...later, transit: null, events: 0, trace: "" };
    const started = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
    const events: string[] = [];
    const timer = tripTimer(async input => {
      if (JSON.parse(input).reference.endsWith(first)) {
        started.resolve();
        await release.promise;
        if (outcome === "error") throw Error("old worker stopped");
      }
      return solve(input);
    });
    const pending = timer([old],f,n,first,()=>events.push(first),()=>generation !== 1);
    await started.promise;
    generation++;
    await timer([current],f,n,next,()=>events.push(next),()=>generation !== 2);
    release.resolve();
    await pending;
    check("late " + outcome, [old.transit, old.events, old.trace, current.transit, events],
      [null,0,"",76959146,[next]]);
    expect(current.trace).toBe(later.trace);
  }
}, 180000);
