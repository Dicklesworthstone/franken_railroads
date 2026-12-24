/** Exercise the actual two public simulator entries and the dated EP 724 map.
 * Run through e2e/web_simulator_routes.sh. The independent checks live in
 * e2e/lib/web_simulator_routes.py, outside this browser and the release build. */
"use strict";
const assert = require("node:assert/strict");
const { mkdirSync, readdirSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const { gunzipSync, gzipSync } = require("node:zlib");
const { assets, event, server, sha, startBrowser } = require("./ride-browser.cjs");
const { files, entrances, carSeven, through } = require("../../tools/public_rail/test_through_web.cjs");

const [step, build, dir] = process.argv.slice(2);
const cases = [], external = [], errors = [], failures = [];
const replayWarnings = new WeakMap();
const roads = ["CN","BNSF","UP","CSXT","NS","CPKC"];
const sizes = [[1080,720],[1350,900],[1440,900],[1536,864],[1920,1080],[768,1024],
  [390,844],[844,390],[320,640],[640,320],[320,568],[568,320]];
const mapUrl = "/simulator/";
let browser, origin, inventory;

function save(file, data) {
  writeFileSync(join(dir, file), data, { flag:"wx" });
}

function record(name, data) {
  assert(!cases.some(row => row.name === name), "duplicate case " + name);
  const row = { name, data };
  event(name, data);
  cases.push(row);
  console.log(name, sha(JSON.stringify(data)));
}

async function local(width = 1410, height = 1024, intercept = null) {
  const context = await browser.newContext({
    viewport: { width, height }, reducedMotion: "reduce", hasTouch: true, serviceWorkers: "block",
  });
  context.setDefaultTimeout(90000);
  const absent = new Set();
  await context.routeWebSocket(/.*/, socket => {
    external.push({ host:new URL(socket.url()).hostname, type:"websocket" });
    return socket.close();
  });
  await context.route(/^https?:/, async route => {
    const request = route.request(), url = new URL(request.url());
    if (url.origin !== origin) {
      external.push({ host:url.hostname, type:request.resourceType() });
      await route.abort("failed");
      return;
    }
    if (intercept && await intercept(route, url, absent)) return;
    await route.continue();
  });
  context.on("page", p => {
    const warnings = [];
    replayWarnings.set(p, warnings);
    p.on("pageerror", err => errors.push(err.message));
    p.on("console", msg => {
      if (msg.type() === "warning" && msg.text().startsWith("National replay failed")) warnings.push(msg.text());
      if (msg.type() !== "error") return;
      const url = msg.location().url;
      if (absent.has(url) && /Failed to load resource.*404/.test(msg.text())) return;
      errors.push([msg.text(),url]);
    });
  });
  context.on("response", r => {
    if (r.status() >= 400 && !(r.status() === 404 && absent.has(r.url())))
      errors.push([r.status(),r.url()]);
  });
  context.on("requestfailed", r => {
    const reason = r.failure()?.errorText;
    failures.push([new URL(r.url()).pathname, reason]);
    if (reason !== "net::ERR_ABORTED" && new URL(r.url()).origin === origin) errors.push(failures.at(-1));
  });
  return context;
}

async function entries() {
  const context = await local();
  try {
    if (step === "check_public_entries") {
      await entrances(context, origin, inventory.links, record);
      // At national scale only a few tiles are visible. Read the whole
      // advertised inventory over the same loopback server, including the
      // off-screen tiles. The independent generator checks each body hash.
      const tiles = readdirSync(join(build, inventory.tiles)).sort();
      const paths = [...Object.values(inventory.data), ...tiles.map(name => inventory.tiles+"/"+name)];
      const received = new Map();
      for (const path of paths) {
        const url = new URL(path,origin);
        assert.equal(url.origin,origin);
        assert.equal(url.pathname,path);
        assert(path.startsWith("/assets/") && !received.has(path),path);
        const response = await context.request.get(url.href,{maxRedirects:0});
        try {
          assert.equal(response.status(),200,path);
          received.set(path,sha(await response.body()));
        } finally { await response.dispose(); }
      }
      inventory.received = Object.fromEntries(received);
    } else {
      await carSeven(context, origin, record);
      await through(context, origin, record);
    }
  } finally { await context.close(); }
}

async function main() {
  inventory = files(build);
  ({browser, origin} = await startBrowser());
  const version = browser.version();
  try {
    switch (step) {
      case "check_public_entries":
      case "reach_car_seven": await entries(); break;
      case "operate_map": await operate(); break;
      case "read_dated_reports": await reports(); break;
      case "compare_charts": await charts(); break;
      case "keyboard_recovery": await recovery(); break;
      default: assert.fail("unknown step " + step);
    }
    assert.deepEqual(external, [], "nonlocal attempts");
    assert.deepEqual(errors, [], "unexpected browser errors");
  } finally {
    save("browser.json", JSON.stringify({ version, inventory, assets, external, errors, failures, cases }) + "\n");
    await browser.close();
  }
}

main().catch(e => { console.error(e); process.exitCode = 1; }).finally(() => server.close());

const frame = p => p.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
async function mapPage(context) {
  const page = await context.newPage();
  await page.goto(origin + mapUrl, {waitUntil:"domcontentloaded"});
  return page;
}

async function started(p) {
  await p.waitForFunction(() => document.querySelector("[data-board]:enabled,[data-engine=failed]"));
  assert.equal(await p.locator("[data-retry]").count(),0,await p.locator("[data-ran]").textContent());
  assert(await p.locator(".nt-map").evaluate(n => !!n.getContext("webgl2")), "missing WebGL2");
  await p.evaluate(() => document.fonts.ready);
}

async function show(p, panel) {
  const box = p.locator("[data-panel=" + panel + "]");
  if (!await box.isVisible()) {
    const tab = p.locator("[data-tab=" + panel + "]");
    await tab.press("Enter");
    assert(await box.evaluate(n => n === document.activeElement), panel + " keyboard focus");
  } else await box.focus();
  return box;
}

async function pick(p, who) {
  const active = await p.evaluate(() => document.querySelector("[data-road][aria-pressed=true]")?.dataset.road ?? null);
  if ((who || null) !== active) {
    await show(p,"layers");
    await p.locator("[data-road=" + (who || active) + "]").click();
  }
  return show(p,"roads");
}

async function capture(p, name) {
  const bytes = await p.screenshot({timeout:90000});
  save(name + ".png", bytes);
  return sha(bytes);
}

// Report both the button and painted-icon grids. A very small icon does not
// excuse a partially hidden button, or vice versa.
function regions() {
  const el = s => document.querySelector(s);
  const box = n => {
    const {x,y,width,height} = n.getBoundingClientRect();
    return {x,y,width,height};
  };
  const hit = (n,x,y) => n.contains(document.elementFromPoint(x,y));
  const sample = (n, target) => {
    const r = box(target), receivers = [];
    for (let i=0;i<5;++i) for (let j=0;j<5;++j) {
      const x = r.x+(j+.5)*r.width/5, y = r.y+(i+.5)*r.height/5;
      const receiver = document.elementFromPoint(x,y);
      receivers.push(n.contains(receiver) ? n.dataset.zoom :
        receiver?.closest("[data-panel]")?.dataset.panel || receiver?.tagName || "none");
    }
    return {...r,receivers};
  };
  const controls = Object.fromEntries([...document.querySelectorAll("[data-zoom]")].map(n =>
    [n.dataset.zoom, {button:sample(n,n), icon:sample(n,n.querySelector("svg"))}]));
  const mid = n => {
    const b = box(n);
    return b.width > 0 && b.height > 0 && hit(n,b.x+b.width/2,b.y+b.height/2);
  };
  const right = el(".nt-right"), map = el(".nt-map"), left = box(el(".nt-left"));
  const r = box(right), mobile = r.width > innerWidth / 2;
  const l = mobile ? 0 : left.x+left.width, end = mobile ? innerWidth : r.x;
  const top = el(mobile ? ".nt-zoom" : ".nt-head").getBoundingClientRect().bottom;
  const zoom = box(el(".nt-zoom"));
  const bottom = mobile ? r.y : zoom.x + zoom.width <= r.x ? zoom.y : box(el(".nt-excursion")).y;
  const x = (l+end)/2, y = (top+bottom)/2;
  return {controls, report:mid(right), week:mid(el("[data-week]")), scroll:right.scrollTop,
    clipped:right.scrollWidth > right.clientWidth, overflow:document.documentElement.scrollWidth > innerWidth,
    map:{x,y,width:end-l,height:bottom-top,hit:hit(map,x,y)},
    viewport:[innerWidth,innerHeight], carrier:el("[data-report]").dataset.reportRoad};
}

function camera() {
  const bar = document.querySelector("[data-scale-bar]");
  const miles = Number(document.querySelector("[data-scale]").textContent.replaceAll(",","").split(" ")[0]);
  const width = bar.getBoundingClientRect().width;
  const marks = {};
  for (const node of document.querySelectorAll("[data-terminal]")) {
    const {e,f} = node.transform.baseVal.getItem(0).matrix;
    marks[node.dataset.carrier+"/"+node.dataset.terminal] = [e,f];
  }
  return {width,miles,scale:width/miles,marks};
}

async function gesture(p, x, y) {
  const map = p.locator(".nt-map"), log = {};
  await p.mouse.move(x,y);
  await p.mouse.wheel(0,-220);
  await frame(p);
  log.wheel = await p.evaluate(camera);
  await p.locator("[data-zoom=fit]").press("Enter");
  await frame(p);
  log.keysFit = await p.evaluate(camera);
  await map.press("=");
  await frame(p);
  log.keyZoom = await p.evaluate(camera);
  await map.press("0");
  await frame(p);
  await map.press("ArrowRight");
  await frame(p);
  log.keyPan = await p.evaluate(camera);
  await map.press("0");
  await frame(p);
  await p.mouse.move(x,y);
  await p.mouse.down();
  await p.mouse.move(x+37,y+11,{steps:4});
  await p.mouse.up();
  await frame(p);
  log.drag = await p.evaluate(camera);
  await map.press("0");
  await frame(p);
  const cdp = await p.context().newCDPSession(p);
  try {
    const dispatch = (type, delta) => cdp.send("Input.dispatchTouchEvent", {
      type, touchPoints: delta ? [{id:1,x:x-delta,y},{id:2,x:x+delta,y}] : [] });
    await dispatch("touchStart",35);
    await dispatch("touchMove",64);
    await dispatch("touchEnd",0);
    await frame(p);
    log.pinch = await p.evaluate(camera);
  } finally { await cdp.detach(); }
  await p.locator("[data-zoom=fit]").tap();
  await frame(p);
  log.tapFit = await p.evaluate(camera);
  return log;
}

// Paired failures: a panel covering one button, a panel that ignores clicks,
// and a click that cannot move the camera. Each is reversed before continuing.
async function controlsUnderFault(p) {
  const report = p.locator(".nt-right");
  const restore = await report.getAttribute("style");
  const reset = () => report.evaluate((node, style) => {
    if (style === null) node.removeAttribute("style");
    else node.setAttribute("style",style);
  }, restore);
  const log = {};
  try {
    await report.evaluate(node => {
      const r = document.querySelector("[data-zoom=in]").getBoundingClientRect();
      Object.assign(node.style,{ position:"fixed", left:r.x-5+"px", top:r.y-5+"px", zIndex:"99", width:"130px" });
    });
    log.covered = await p.evaluate(regions);
    await reset();
    await report.evaluate(node => node.style.pointerEvents = "none");
    log.ignored = await p.evaluate(regions);
  } finally { await reset(); }
  await frame(p);
  const zoom = p.locator("[data-zoom=in]");
  await zoom.evaluate(n => n.addEventListener("click",e => e.stopImmediatePropagation(),{capture:true,once:true}));
  log.before = await p.evaluate(camera);
  await zoom.click();
  await frame(p);
  log.after = await p.evaluate(camera);
  return log;
}

async function scrollReport(p, box, name, key) {
  await box.evaluate(n => {
    window.reportScrolled = false;
    n.addEventListener("scrollend", () => { window.reportScrolled = true; },{once:true});
  });
  await box.press(key);
  await p.waitForFunction(() => window.reportScrolled);
  const pos = await box.evaluate(n => [n.scrollTop,n.scrollHeight-n.clientHeight,n===document.activeElement]);
  event("report-scroll",{name,key,pos});
  assert(pos[2] && pos[1]>0 && (key==="Home" ? pos[0]===0 : Math.abs(pos[1]-pos[0])<=1),
    name+" scroll "+key+" "+JSON.stringify(pos));
}

async function operate() {
  const c = await local();
  try {
    const p = await mapPage(c);
    await started(p);
    const map = p.locator(".nt-map");
    for (const [width,height] of sizes) {
      await p.setViewportSize({width,height});
      await frame(p);
      for (const who of [null,...roads]) {
        const name = width+"x"+height+"/"+(who || "all");
        const box = await pick(p,who);
        await map.press("0");
        await frame(p);
        const before = await p.evaluate(regions);
        const home = await p.evaluate(camera);
        event("hit-regions",{name,before});
        const cameraTests = {};
        for (const [id,key] of [["in","zoomIn"],["out","zoomOut"],["in","away"],["fit","fit"]]) {
          await p.locator("[data-zoom="+id+"]").click();
          await frame(p);
          cameraTests[key] = await p.evaluate(camera);
        }
        const extra = {};
        if (who) {
          for (const key of ["End","Home"]) {
            await scrollReport(p,box,name,key);
            if (key==="End") extra.scrolled = await p.evaluate(regions);
          }
        }
        if (who === "CN") {
          extra.inputs = await gesture(p,before.map.x,before.map.y);
          extra.picture = await capture(p,name.replace("/","-"));
          if (width === 1350) extra.faults = await controlsUnderFault(p);
          const about = await show(p,"about");
          await about.press("End");
          await frame(p);
          extra.about = await about.evaluate(n => ({ focus:document.activeElement === n,
            canRead:n.scrollHeight === n.clientHeight || n.scrollTop > 0, assumptions:n.querySelector("[data-assume]").innerText }));
          await about.press("Escape");
          extra.returned = await p.evaluate(() => document.activeElement.dataset.tab);
          const layers = await show(p,"layers");
          for (const mode of ["class","tracks","rights","owner"]) {
            const button = layers.locator("[data-mode="+mode+"]");
            await button.click();
            assert.equal(await button.getAttribute("aria-pressed"),"true");
          }
          await show(p,"roads");
        }
        record(name,{before,home,...cameraTests,...extra});
      }
    }
  } finally { await c.close(); }
}

const dates = ["2017-03-29","2025-05-07","2025-05-14","2026-11-25"];
const latest = dates.at(-1);
function readPanel() {
  const el = s => document.querySelector(s), many = s => [...document.querySelectorAll(s)];
  const text = s => el(s)?.textContent.trim() ?? null;
  const list = nodes => nodes.map(n => n.textContent.trim());
  const cells = selector => many(selector+" tr").map(tr => list([...tr.cells]));
  const attr = (selector,k) => el(selector)?.getAttribute(k);
  const fields = (selector,k) => Object.fromEntries(many(selector).map(e => [e.dataset[k],e.textContent.trim()]));
  const panel = el("[data-report]"), engine = el("[data-engine]"), slider = el("[data-week]");
  const marker = el("[data-marker]");
  return {
    reduced:matchMedia("(prefers-reduced-motion: reduce)").matches, paused:el("[data-play]").ariaPressed,
    state:engine.dataset.engine, busy:engine.getAttribute("aria-busy"), waiting:panel.getAttribute("aria-busy"),
    pending:text("[data-pending]"), pausedAt:el("[data-clock]").dataset.pausedAt,
    result:text("[data-result]"), label:text("[data-week-label]"), report:panel.dataset.reportWeek,
    road:panel.dataset.reportRoad, date:attr("time[datetime]","datetime"), heading:text("[data-report] h2"),
    generation:[el("[data-national]"),engine,panel].map(n=>[n.dataset.generation,n.dataset.runWeek]),
    slider:[slider.valueAsNumber,slider.ariaValueText], clock:text("[data-clock]"),
    summary:list(many("[data-ran] b")), trace:el("[data-ran]").title, timed:text("[data-timed]"),
    running:fields("[data-running]","running"), figures:fields("[data-figure]","figure"),
    notes:list(many("[data-report] .nt-note")), captions:list(many(".nt-figs span")),
    railroads:cells("[data-report-road=all] table"), raw:cells("[data-reported]"),
    held:cells("[data-observations=held]"), origins:cells("[data-observations=origins]"),
    kinds:many("[data-kind]").map(tr=>list([...tr.cells])),
    terms:many(".nt-bars li").map(n => [n.querySelector("span").textContent,n.querySelector("b").textContent,
      n.querySelector("small").firstChild.textContent.trim(),n.querySelector("[data-staying]").textContent]),
    marks:many("[data-terminal]").map(n => [n.dataset.carrier,n.dataset.terminal,n.textContent,n.querySelector("circle").getAttribute("r")]),
    chart:{ axis:list(many(".nt-spark text")), caption:text(".nt-trend figcaption"), legend:list(many(".nt-periods li")),
      title:text(".nt-spark title"), alternative:attr(".nt-spark","aria-label"), cursor:attr(".nt-cursor","x1"),
      marker:marker && [marker.dataset.marker,marker.getAttribute("cx"),marker.getAttribute("cy")],
      paths:many(".nt-spark path").map(n=>[n.dataset.series,n.getAttribute("d")]) },
    visible:panel.checkVisibility() && !el("[data-wait]").checkVisibility() && !el("[data-retry]"),
    overflow:panel.scrollWidth > panel.clientWidth || document.documentElement.scrollWidth > innerWidth,
  };
}

async function chooseDay(p,index) {
  const info = await p.locator("[data-week]:enabled").evaluate((slider,i) => {
    slider.valueAsNumber = i;
    slider.dispatchEvent(new Event("input",{bubbles:true}));
    const el = s => document.querySelector(s);
    return { i, title:el("[data-ran]").title, status:el("[data-ran]").innerText,
      generation:el("[data-national]").dataset.generation, date:el("[data-national]").dataset.runWeek,
      busy:el("[data-engine]").dataset.engine, label:slider.ariaValueText,
      cleared:!el("[data-report] table,[data-report] time,[data-terminal],[data-report-week],[data-marker]") &&
        !el("[data-ride-any]:enabled,[data-board]:enabled") &&
        [...document.querySelectorAll("[data-running]")].every(n=>n.textContent==="·") };
  },index);
  event("select-week",info);
  assert(info.cleared && !info.title && info.busy === "busy" && info.status.includes("Preparing"),"old generation visible");
  return info;
}
async function completed(p,date) {
  await p.waitForFunction(date => {
    const engine = document.querySelector("[data-engine]"), panel = document.querySelector("[data-report]");
    return engine.dataset.engine === "failed" || (engine.dataset.engine === "done" &&
      panel.dataset.reportWeek === date && engine.dataset.runWeek === date &&
      panel.dataset.generation === engine.dataset.generation && panel.querySelector("time")?.dateTime === date);
  },date,{timeout:1200000});
  // The visible retry prompt omits the engine error. Keep it with the
  // affected week if the run stops before its case can be recorded.
  assert.equal(await p.locator("[data-engine]").getAttribute("data-engine"),"done",
    [await p.locator("[data-ran]").textContent(), ...replayWarnings.get(p)].join("\n"));
  await frame(p);
}

// Observe the actual serialized worker boundary. Only one raw request and
// response per active road and kind leaves the browser. Hash all pairs.
function witnessTrips(target) {
  const send = Worker.prototype.postMessage;
  const requests = [], samples = new Map();
  const digest = async data => new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(JSON.stringify(data)))).toHex();
  window.readTrips = async () => ({ requests:await Promise.all(requests), samples:[...samples] });
  Worker.prototype.postMessage = function(job,...rest) {
    if (job?.args?.[0] === "replay-corridor" && document.querySelector("[data-national]").dataset.runWeek === target.date) {
      const input = digest([job.args,job.files]);
      const rec = Promise.withResolvers();
      requests.push(rec.promise);
      const receive = ({data}) => {
        if (data.id !== job.id) return;
        this.removeEventListener("message",receive);
        const a = data.run;
        if (data.error || !a || a.code !== 0 || a.err || Object.keys(a.wrote).length) {
          rec.resolve({error:data.error || a?.err || "worker failed"});
          return;
        }
        const r = JSON.parse(a.out);
        if (target.sample) {
          const raw = job.files["trip.json"];
          const key = r.reference.split(" ").slice(0,2).join("-");
          const count = r.loaded.arcs.length, old = samples.get(key);
          if (!old || count > old.count || (count === old.count && raw < old.raw))
            samples.set(key,{raw, count, out:a.out, err:a.err, code:a.code, ms:a.ms});
        }
        rec.resolve(Promise.all([input,digest([a.code,a.out,a.err,a.wrote]),r.loaded.events+r.empty.events]));
      };
      this.addEventListener("message", receive);
    }
    return send.call(this,job,...rest);
  };
}
async function storeTrips(p,date) {
  const {requests,samples} = await p.evaluate(() => window.readTrips());
  assert(requests.length && requests.every(pair => Array.isArray(pair) && pair.length === 3), "missing replay");
  const references = {};
  for (const [key, {raw,out,err,code,ms}] of samples) {
    assert.match(key,/^[A-Z]+-[a-z]+$/);
    mkdirSync(join(dir,key));
    save(key+"/trip.json",raw);
    save(key+"/wasm.stdout",out);
    save(key+"/wasm.stderr",err);
    references[key] = { input:sha(raw), output:sha(out), code, ms };
  }
  const bytes = JSON.stringify(requests.sort(([a],[b]) => a.localeCompare(b))) + "\n";
  save(date+".json",bytes);
  return { requests:requests.length, sha256:sha(bytes), samples:references };
}

// Hold a completed request across each handover. Waiting for two workers
// at once would deadlock browsers with only one available engine thread.
function delayReplay() {
  const Raw = Worker;
  const held = [];
  window.delays = { held:0, released:0, weeks:[] };
  window.Worker = class extends Raw {
    constructor(...args) {
      super(...args);
      this.addEventListener("message",e => {
        const d = e.data;
        const { held:count, released } = window.delays;
        if (count >= 2 || count !== released || !d.run?.out) return;
        const report = JSON.parse(d.run.out), week = ["Nov 25, 2026","Mar 29, 2017"][count];
        if (!report.loaded || !report.reference.endsWith("week of "+week)) return;
        e.stopImmediatePropagation();
        window.delays.held++;
        window.delays.weeks.push(week);
        held.push(() => {
          const data = window.delays.released++ ? d : {id:d.id,error:"superseded worker result"};
          this.dispatchEvent(new MessageEvent("message",{data}));
        });
      });
    }
  };
  window.releaseTrips = () => held.splice(0).forEach(f => f());
}
async function switches() {
  const c = await local();
  try {
    await c.addInitScript(delayReplay);
    const p = await mapPage(c);
    await pickAfterReady(p,"CPKC");
    await p.waitForFunction(() => window.delays.held === 1);
    const start = await p.evaluate(readPanel);
    const change = await chooseDay(p,0);
    await p.waitForFunction(() => document.querySelector("[data-report-week='2017-03-29']") && document.querySelector("[data-marker='2017-03-29']"));
    await p.evaluate(() => window.releaseTrips());
    await p.waitForFunction(() => document.querySelector("[data-engine=failed]") || window.delays.held === 2);
    assert.equal(await p.evaluate(() => window.delays.held),2);
    const middle = await p.evaluate(readPanel);
    const request = await chooseDay(p,504);
    await p.waitForFunction(() => document.querySelector("[data-report-week='2026-11-25']") && document.querySelector("[data-marker='2026-11-25']"));
    await p.evaluate(() => window.releaseTrips());
    await completed(p,latest);
    const end = await p.evaluate(readPanel);
    record("rapid-switch",{start,change,middle,request,end,delays:await p.evaluate(() => window.delays)});
  } finally { await c.close(); }
}

async function pickAfterReady(p,road) {
  await p.locator("[data-week]:enabled").waitFor();
  await pick(p,road);
}

// Prove real keyboard reachability. Locator.press can focus controls which
// have fallen out of the tab order, so walk from the current focus.
async function tabTo(p, selector, reverse = false) {
  const path = [], key = reverse ? "Shift+Tab" : "Tab";
  for (let n=0; n<64; n++) {
    const {hit, current} = await p.evaluate(selector => {
      const el = document.activeElement;
      return { hit:el.matches(selector), current:[el.tagName,el.getAttribute("aria-label"),{...el.dataset}] };
    },selector);
    path.push(current);
    if (hit) {
      event("keyboard-path",{key,selector,path});
      return;
    }
    await p.keyboard.press(key);
  }
  event("keyboard-miss",{key,selector,path});
  assert.fail("No keyboard route to "+selector);
}

async function compactProgress(p) {
  const observed = [];
  for (const [width,height] of [[320,640],[768,1024],[390,844]]) {
    await p.setViewportSize({width,height});
    for (const tab of ["layers","about","roads"]) {
      await tabTo(p,"[data-tab="+tab+"]");
      await p.keyboard.press("Enter");
      await frame(p);
      observed.push(await p.evaluate(() => {
        const badge = document.querySelector("[data-pending]"), r = badge.getBoundingClientRect();
        const root = document.querySelector("[data-national]");
        const visible = badge.checkVisibility() && r.width > 0 && r.height > 0 &&
          badge.contains(document.elementFromPoint(r.x + r.width/2, r.y + r.height/2)) &&
          badge.scrollWidth <= badge.clientWidth && document.documentElement.scrollWidth <= innerWidth;
        return [innerWidth,innerHeight,root.dataset.sheet,root.dataset.runWeek,
          document.querySelector("[data-engine]").dataset.engine,badge.textContent,visible];
      }));
    }
  }
  return observed;
}

// On a rotated phone the middle of the canvas can be behind the panel.
// Use the live map's hit test to compare a direct tap with the keyboard
// entrance. Cancel both at the loading card before starting the 3D scene.
async function rotatedBoarding(p) {
  await p.keyboard.press("Escape");
  await p.setViewportSize({width:568,height:320});
  await p.locator(".nt-map").press("0");
  await frame(p);
  const region = await p.evaluate(() => {
    const el = s => document.querySelector(s);
    const box = s => el(s).getBoundingClientRect();
    const x = box(".nt-tabs").left/2, y = (box(".nt-head").bottom+box(".nt-zoom").top)/2;
    const ran = el("[data-ran]");
    return {x,y, free:document.elementFromPoint(x,y) === el(".nt-map"),
      readable:ran.scrollWidth <= ran.clientWidth && ran.clientWidth > 0 &&
        box("[data-ran]").top > box(".nt-excursion").bottom};
  });
  assert(region.free,"map centre unavailable");
  const exit = async trigger => {
    const title = await p.locator("[data-ride][open]").getAttribute("aria-label");
    await p.keyboard.press("Escape");
    await p.waitForFunction(() => !document.querySelector("dialog[open]") && location.hash !== "#ride");
    assert(await p.evaluate(s => document.activeElement.matches(s),trigger), "return focus to " + trigger);
    return title;
  };
  await p.touchscreen.tap(region.x,region.y);
  const tapped = await exit(".nt-map");
  await tabTo(p,"[data-tab=about]");
  await p.keyboard.press("Enter");
  await tabTo(p,"[data-ride-any]");
  await p.keyboard.press("Enter");
  const keyboard = await exit("[data-ride-any]");
  await p.keyboard.press("Escape");
  await p.setViewportSize({width:390,height:844});
  await tabTo(p,"[data-tab=roads]");
  await p.keyboard.press("Enter");
  await frame(p);
  return {region,tapped,keyboard};
}

async function keyboardDefault(width) {
  const gate = Promise.withResolvers(), stage = Promise.withResolvers();
  const c = await local(width, width === 390 ? 844 : 900, async (_route,url) => {
    if (width === 390 && url.pathname === inventory.data["frr.wasm"]) await gate.promise;
    if (width === 390 && url.pathname === inventory.line) await stage.promise;
    return false;
  });
  try {
    const p = await mapPage(c);
    const progress = [];
    if (width === 390) {
      await p.locator("[data-week]:enabled").waitFor();
      await tabTo(p,"[data-week]");
      progress.push(...await compactProgress(p));
      gate.resolve();
    }
    await completed(p,latest);
    const rotated = width === 390 ? await rotatedBoarding(p) : null;
    stage.resolve();
    if (width !== 390) await tabTo(p,"[data-week]");
    const summary = await p.evaluate(readPanel);
    await tabTo(p,"[data-row=CPKC] button");
    await p.keyboard.press("Enter");
    await frame(p);
    const focus = await p.evaluate(() => document.activeElement.dataset.panel);
    const after = await p.evaluate(readPanel);
    record("default-"+width,{summary,after,focus,progress,rotated,keyboard:await p.evaluate(regions)});
  } finally { gate.resolve(); stage.resolve(); await c.close(); }
}

// Deliver one local failure. Recover on the same page, observe a fresh
// generation and keep the selected road. No injected fault reaches the site.
async function unavailable(kind, width, testControls, fault = null) {
  let refused = 0;
  const warning = [];
  const held = Promise.withResolvers();
  const c = await local(width, width < 500 ? 844 : 900, async (route,url,absent) => {
    if (refused || url.pathname !== inventory.data[kind]) return false;
    refused++;
    if (fault === "stalled-report") {
      // Leave this response pending until after the successful retry.
      await held.promise;
      await route.abort("aborted");
      return true;
    }
    if (fault) {
      const response = await route.fetch({ maxRedirects:0 });
      assert.equal(response.status(),200);
      const original = await response.body();
      let body;
      if (fault === "short-facts") {
        const all = gunzipSync(original);
        body = gzipSync(all.subarray(0,-10));
      } else {
        const data = JSON.parse(original);
        if (fault === "lost-route") assert.equal(data.routes.shift().road,"BNSF");
        else {
          assert.equal(fault,"short-speed");
          const speeds = data.series.CN.speed["System (U.S.)"];
          assert.equal(speeds.length,data.weeks.length);
          assert(Number.isFinite(speeds.pop()));
        }
        body = Buffer.from(JSON.stringify(data));
      }
      assert.notEqual(sha(original),sha(body));
      save(fault + ".input",body);
      await route.fulfill({ response,body });
      return true;
    }
    absent.add(url.href);
    await route.fulfill({status:404,body:"Unavailable in this control"});
    return true;
  });
  if (fault) c.on("console", m => {
    if (m.type() === "warning" && m.text().includes("National reports unavailable")) warning.push(m.text());
  });
  try {
    const p = await mapPage(c);
    await p.locator("[data-retry]").waitFor();
    const control = p.locator("[data-retry]");
    if (width === 390) {
      await tabTo(p,"[data-tab=layers]");
      await p.keyboard.press("Enter");
    }
    await tabTo(p,"[data-road=CPKC]");
    await p.keyboard.press("Enter");
    const before = await p.evaluate(readPanel);
    const failure = await control.evaluate(el => {
      const r = el.getBoundingClientRect();
      return { text:el.innerText, hit:document.elementFromPoint(r.x+r.width/2,r.y+r.height/2) === el,
        status:document.querySelector("[data-ran]").textContent, origin:performance.timeOrigin,
        train:!!document.querySelector("[data-board]:enabled,[data-ride-any]:enabled"),
        zoom:!!document.querySelector("[data-zoom=in]:enabled") };
    });
    await tabTo(p,"[data-retry]",true);
    assert(await control.evaluate(n => n === document.activeElement));
    await p.keyboard.press("Enter");
    await started(p);
    await completed(p,latest);
    const after = await p.evaluate(readPanel);
    const samePage = failure.origin === await p.evaluate(() => performance.timeOrigin);
    const extra = {};
    if (testControls) {
      const map = p.locator(".nt-map");
      extra.start = await p.evaluate(camera);
      await map.press("=");
      await frame(p);
      extra.zoom = await p.evaluate(camera);
      await p.locator("[data-zoom=fit]").press("Enter");
      await frame(p);
      extra.fit = await p.evaluate(camera);
      const panel = await show(p,"roads");
      for (const key of ["End","Home"]) await scrollReport(p,panel,"keyboard-"+width,key);
      const disclosure = panel.locator("details").first();
      await disclosure.locator("summary").press("Enter");
      assert(await disclosure.evaluate(n => n.open));
      await disclosure.locator("summary").press("Enter");
      assert(!await disclosure.evaluate(n => n.open));
      if (await panel.evaluate(n => n.scrollTop > 0)) await scrollReport(p,panel,"restored-"+width,"Home");
      await frame(p);
      const heading = panel.locator("h2");
      assert(await heading.evaluate(el => {
        const box = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(box.left+box.width/2,box.top+box.height/2));
      }), "restored report heading covered");
      extra.keyboard = await p.evaluate(regions);
      extra.image = await capture(p,"restored-"+width);
    }
    record(fault ?? (testControls ? "keyboard-"+width : "missing-"+kind), {before,after,samePage,failure,refused,warning,...extra});
  } finally { held.resolve(); await c.close(); }
}

async function reports() {
  for (const [i,date] of dates.entries()) {
    // Reproduce the first week being replaced while jobs are queued behind
    // the engine download. No abandoned request should be dispatched.
    const loading = Promise.withResolvers();
    const c = await local(1350,900,async (route,url) => {
      if (date === latest || url.pathname !== inventory.data["frr.wasm"]) return false;
      await loading.promise;
      await route.continue();
      return true;
    });
    try {
      await c.addInitScript(witnessTrips,{date,sample:date===latest});
      const download = date === latest ? null : c.waitForEvent("request",
        r => new URL(r.url()).pathname === inventory.data["frr.wasm"]);
      const p = await mapPage(c);
      if (date !== latest) {
        await download;
        await chooseDay(p,[0,423,424][i]);
        loading.resolve();
      }
      await completed(p,date);
      const summary = await p.evaluate(readPanel);
      const trip = await storeTrips(p,date);
      const details = new Map();
      for (const who of roads) {
        const panel = await pick(p,who);
        await frame(p);
        const view = await p.evaluate(readPanel);
        const geo = await p.evaluate(camera);
        for (const key of ["origins","held"]) {
          const table = panel.locator("[data-observations="+key+"]");
          const toggle = table.locator("..").locator("summary");
          await toggle.press("Enter");
          assert(await table.isVisible(),who + " missing categories");
          await toggle.press("Enter");
        }
        details.set(who, {view,geo});
      }
      record(date,{summary,trip,details:Object.fromEntries(details)});
    } finally { loading.resolve(); await c.close(); }
  }
  await switches();
  await unavailable("routes.json",1350,false);
  await unavailable("routes.json",1350,false,"lost-route");
  await unavailable("service.json",1350,false,"short-speed");
  await unavailable("facts.bin.gz",1350,false,"short-facts");
}

async function charts() {
  for (const gaps of [false,true]) {
    let changed = false;
    const c = await local(1350,900,async (route,url) => {
      if (!gaps || url.pathname !== inventory.data["service.json"]) return false;
      const response = await route.fetch({maxRedirects:0});
      assert(response.ok());
      const raw = await response.json();
      const cp = raw.series.CP.speed.System, kcs = raw.series.KCS.speed.System;
      const combined = raw.series.CPKC.speed.System;
      for (const speeds of [cp,kcs,combined]) assert(Array.isArray(speeds) && speeds.length === 505);
      const prior = [...cp.splice(421,2,null,null), ...kcs.splice(422,1,null), ...combined.splice(425,2,null,0)];
      assert(prior.length === 5 && prior.every(n => Number.isFinite(n) && n > 0), "missing source speeds for control");
      await route.fulfill({response,json:raw});
      changed = true;
      return true;
    });
    try {
      const p = await mapPage(c);
      await pickAfterReady(p,"CPKC");
      const checkpoints = gaps ? [["one",421],["gap-left",422],["gap-right",425],["zero",426]]
        : [["pair",423],["single",424],["return",423],["rounding",272]];
      for (const [name,i] of checkpoints) {
        const change = await chooseDay(p,i);
        await completed(p,change.date);
        const plot = p.locator(".nt-trend");
        await plot.scrollIntoViewIfNeeded();
        const layout = await plot.evaluate(n => {
          const r = n.getBoundingClientRect(), panel = n.closest("aside").getBoundingClientRect();
          const svg = n.querySelector("svg").getBoundingClientRect();
          return { width:svg.width,height:svg.height,
            visible:svg.y >= panel.y && svg.bottom <= panel.bottom &&
              n.contains(document.elementFromPoint(svg.x+svg.width/2,svg.y+svg.height/2)),
            fits:r.x>=panel.x && r.right<=panel.right };
        });
        record(name,{changed,change,layout,view:await p.evaluate(readPanel),
          geo:await p.evaluate(camera), picture:await capture(p,"chart-"+name)});
      }
    } finally { await c.close(); }
  }
}

async function brokenReply(fault) {
  const riding = fault.startsWith("ride-");
  const focus = {"worker-error":"[data-play]", "wrong-id":"[data-week]"}[fault];
  const stage = Promise.withResolvers();
  const [width,height] = fault === "ride-escape" ? [1350,900] : [390,844];
  const c = await local(width,height,async (_route,url) => {
    // Keep the ride opening while a later map trip fails behind it.
    if (riding && url.pathname === inventory.line) await stage.promise;
    if (focus && url.pathname === inventory.data["frr.wasm"]) await stage.promise;
    return false;
  });
  try {
    await c.addInitScript(mode => {
      const WorkerBase = Worker;
      window.injected = 0;
      window.retired = 0;
      let silent;
      window.Worker = class extends WorkerBase {
        terminate() {
          if (this === silent) window.retired++;
          return super.terminate();
        }
        constructor(...args) {
          super(...args);
          this.addEventListener("message", event => {
            const d = event.data;
            if (window.injected || !d?.run?.out) return;
            const output = JSON.parse(d.run.out);
            if (!output.loaded) return;
            if (mode.startsWith("ride-")) {
              if (!document.querySelector("dialog[open]")) return;
              const clock = document.querySelector("[data-clock]");
              window.interrupted = { hash:location.hash, pausedAt:clock.dataset.pausedAt, clock:clock.textContent,
                play:document.querySelector("[data-play]").ariaPressed, state:document.querySelector("[data-engine]").dataset.engine };
            }
            window.injected++;
            if (mode === "wrong-id") d.id = -1;
            else if (mode === "lost-reply") {
              silent = this;
              event.stopImmediatePropagation();
            } else if (mode === "broken-clock" || mode.startsWith("ride-")) {
              output.loaded.rear_clear_ms = 0;
              d.run.out = JSON.stringify(output);
            } else {
              event.stopImmediatePropagation();
              this.dispatchEvent(new MessageEvent("messageerror"));
            }
          });
        }
      };
    },fault);
    const p = await mapPage(c);
    const warning = replayWarnings.get(p);
    const trip = {};
    if (focus) {
      await p.locator("[data-week]:enabled").waitFor();
      await tabTo(p,focus);
      stage.resolve();
    }
    if (riding) {
      await started(p);
      if (fault === "ride-escape") {
        // Opt in to motion on this reduced-motion page. The retry must
        // recover the actual boarding instant, including fractions of a minute.
        await tabTo(p,"[data-play]");
        await p.keyboard.press("Enter");
        await p.waitForFunction(() => document.querySelector("[data-clock]").textContent !== "Day 3, 19:12");
      }
      await tabTo(p,"[data-board]");
      trip.playing = await p.locator("[data-play]").getAttribute("aria-pressed");
      await p.keyboard.press("Enter");
    }
    // The modal hides the map controls until it closes.
    await p.locator("[data-retry]").waitFor({state:riding ? "attached" : "visible"});
    if (riding) {
      trip.interrupted = await p.evaluate(() => window.interrupted);
      assert(await p.locator("dialog[open]").isVisible(), "ride closed before user left");
      if (fault === "ride-back") await p.goBack();
      else await p.keyboard.press("Escape");
      await p.waitForFunction(() => !document.querySelector("dialog[open]") && location.hash !== "#ride");
      await p.locator("[data-retry]").waitFor();
      await frame(p);
      trip.returned = await p.evaluate(() => [location.hash,document.activeElement.matches("[data-retry]"),
        document.querySelector("[data-play]").disabled]);
      assert(trip.returned[1], "Retry trips must have focus after " + fault);
    } else if (focus) {
      // Preserve a usable control. Move to Retry only when the current
      // control has been disabled by the failure.
      trip.focus = await p.evaluate(() => [document.activeElement.matches("[data-retry]"),
        document.activeElement.matches("[data-week]")]);
      assert.deepEqual(trip.focus,[fault === "worker-error",fault === "wrong-id"],"focus after " + fault);
    } else await show(p,"roads");
    const before = await p.evaluate(readPanel);
    const blocked = !(await p.locator("[data-ride-any]:enabled,[data-board]:enabled").count());
    const errors = await p.evaluate(() => window.injected);
    // Locator.press would silently refocus a lost control.
    if (!riding && fault !== "worker-error") await tabTo(p,"[data-retry]",true);
    await p.keyboard.press("Enter");
    await started(p);
    trip.retry = await p.evaluate(() => [document.activeElement.matches("[data-week]"),
      document.querySelector("[data-play]").disabled]);
    if (riding || focus) await show(p,"roads");
    // Enabling boarding proves only the first usable trip. A retry must
    // finish the generation, even if a silent worker left a warm cache.
    await completed(p,latest);
    record(fault,{before,blocked,errors,warning,trip,retired:await p.evaluate(() => window.retired),
      after:await p.evaluate(readPanel)});
  } finally { stage.resolve(); await c.close(); }
}

async function recovery() {
  for (const width of [1350,390]) {
    await keyboardDefault(width);
    await unavailable("service.json",width,true);
  }
  for (const fault of ["wrong-id","broken-clock","worker-error","lost-reply"]) await brokenReply(fault);
  await unavailable("service.json",1350,false,"stalled-report");
  for (const fault of ["ride-escape","ride-back"]) await brokenReply(fault);
}
