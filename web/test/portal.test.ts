import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { trainTarget, trainViews } from "../src/portal";
import { fitCountry, mapArea, mapScale } from "../src/national/map";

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

test("portal_assets_distinct checks the delivered editions, data and both picture sizes", () => {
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
