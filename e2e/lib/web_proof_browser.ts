/** BDX-0110 browser observations. These controls live outside the site bundle.
 * Only inject faults into the loopback test page, after receiving real bytes. */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fingerprint, repo } from "../../web/scripts/proof-recording";
import type { Recording } from "../../web/src/proof-record";

export type Check = (name: string, expected: unknown, observed: unknown, details?: unknown) => void;
type Target = { name: string; args: string[] };

function site(fresh: boolean) {
  const root = join(process.cwd(), fresh ? "keyboard-site" : "site");
  if (!existsSync(join(root, "index.html"))) {
    const built = spawnSync(process.execPath, ["src/build.ts"], {
      cwd: join(repo, "web"), env: { ...process.env, OUT_DIR: root }, encoding: "utf8", maxBuffer: 1 << 24,
    });
    if (built.error || built.status !== 0) throw Error(`Build failed · ${built.error ?? built.stderr}`);
  }
  const assets = readdirSync(join(root, "assets")).filter(f => /^(frr\.|runs\.|home-|worker-)/.test(f));
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      const file = resolve(root, path === "/" ? "index.html" : "." + path);
      if (!file.startsWith(root + "/") || !existsSync(file)) return new Response("Missing", { status: 404 });
      return new Response(Bun.file(file));
    },
  });
  return { server, origin: server.url.origin, assets: Object.fromEntries(assets.map(f => [f, fingerprint(readFileSync(join(root, "assets", f)))])) };
}

// Listen first, before the real engine onmessage callback. Every injected
// response has the original dispatch ID and comes from a real worker run.
function instrument({ target, cache, compile, size }: { target: Target | null; cache: boolean; compile: boolean; size: number }) {
  const state = (window as any).controls = { target, events: [] as string[], release: null as null | (() => void) };
  if (cache) {
    let stale: Promise<Response> | undefined;
    window.fetch = new Proxy(window.fetch, {
      apply(fetch, receiver, args) {
        if (!/\/assets\/runs\./.test(String(args[0]))) return Reflect.apply(fetch, receiver, args);
        stale ??= Reflect.apply(fetch, receiver, args);
        return stale!.then(r => r.clone());
      },
    });
  }
  if (compile) {
    let armed = true;
    WebAssembly.compile = new Proxy(WebAssembly.compile, {
      apply(original, receiver, args) {
        if (armed && args[0].byteLength === size) {
          armed = false;
          // Let both real figures join the same load before interrupting it.
          return new Promise((_, reject) => {
            state.release = () => {
              state.events.push("compile");
              reject(new WebAssembly.CompileError("Interrupted Wasm compilation."));
            };
          });
        }
        return Reflect.apply(original, receiver, args);
      },
    });
  }
  // Install the listener before the page assigns worker.onmessage. Browsers
  // can drain microtasks between listeners on a Worker at the event target.
  window.Worker = new Proxy(window.Worker, {
    construct(Worker, args) {
      const worker: Worker = Reflect.construct(Worker, args);
      let pending: { fault: Target; message: any } | null = null;
      worker.postMessage = new Proxy(worker.postMessage, {
        apply(send, receiver, args) {
          const fault = state.target, message = args[0];
          if (fault && JSON.stringify(message.args) === JSON.stringify(fault.args)) {
            pending = { fault, message };
            state.target = null;
          }
          return Reflect.apply(send, receiver, args);
        },
      });
      worker.addEventListener("message", event => {
        if (!pending) return;
        const { fault, message } = pending;
        pending = null;
        if (event.data.id !== message.id || !event.data.run) throw Error("Fault missed the intended worker reply");
        const data = event.data, emit = () => worker.dispatchEvent(new MessageEvent("message", { data }));
        state.events.push(fault.name);
        switch (fault.name) {
          case "reason": data.run.out = '{"status":"unrelated"}'; break;
          case "checkpoint": data.run.wrote["freight.snapshot"][0] ^= 1; break;
          case "wrong_pair": data.pair = "older worker"; break;
          case "command": data.error = "Command interrupted."; break;
          case "worker":
            event.stopImmediatePropagation();
            worker.dispatchEvent(new ErrorEvent("error", { message: "Worker interrupted.", cancelable: true }));
            break;
          case "timeout": event.stopImmediatePropagation(); break;
          case "duplicate":
            event.stopImmediatePropagation();
            emit();
            emit();
            break;
          case "late":
            event.stopImmediatePropagation();
            state.release = () => { emit(); state.events.push("released"); };
            break;
        }
      });
      return worker;
    },
  });
}

const wall = "#fig-parity", play = "#fig-play";
async function status(page: any) {
  return page.locator(wall).evaluate((root: HTMLElement) => {
    const text = (s: string) => root.querySelector(s)!.textContent!;
    return {
      wall: root.dataset.wall, generation: Number(root.dataset.attempt),
      matched: Number(text("[data-same]")), failed: Number(text("[data-failed]")), left: Number(text("[data-left]")),
      bytes: text("[data-bytes]"), message: text("[data-ran]"),
      engine: root.querySelector<HTMLElement>("[data-engine]")!.dataset.engine,
      states: Object.fromEntries([...root.querySelectorAll<HTMLElement>("[data-run]")].map(t => [t.dataset.case!, t.dataset.state])),
      gaps: [...root.querySelectorAll<HTMLElement>("[data-omitted]")].map(li => li.dataset.omitted),
      selected: root.querySelector<HTMLElement>('[data-run][aria-pressed="true"]')!.dataset.case,
      details: text("[data-took]"), command: text("[data-command]"), assets: text("[data-assets]"),
    };
  });
}

async function settled(page: any, previous = 0) {
  await page.waitForFunction(({ wall, previous }: any) => {
    const d = document.querySelector(wall)?.dataset;
    return Number(d?.attempt) > previous && ["same", "failed", "differs"].includes(d?.wall);
  }, { wall, previous }, { timeout: 50_000 });
  return status(page);
}

async function editor(page: any) {
  await page.locator("#fig-play[data-play=done], #fig-play[data-play=refused], #fig-play[data-play=failed]").waitFor();
  return page.locator(play).evaluate((root: HTMLElement) => {
    const text = (s: string) => root.querySelector(s)!.textContent!;
    return { state: root.dataset.play, file: text("[data-file]"), command: text("[data-line]"),
      generation: Number(root.dataset.attempt), verdict: text("[data-verdict]"), message: text("[data-ran]"),
      output: text("[data-out]").length, size: root.querySelector("textarea")!.value.length };
  });
}

async function retry(page: any) {
  const previous = Number(await page.locator(wall).getAttribute("data-attempt"));
  await page.locator(wall + " [data-again]").press("Enter");
  return settled(page, previous);
}

async function select(page: any, id: string) {
  await page.locator(`#fig-parity [data-case="${id}"]`).click();
  return page.locator(wall).evaluate((root: HTMLElement) => {
    const text = (s: string) => root.querySelector(s)!.textContent!;
    return { command: text("[data-command]"), basis: text("[data-basis]"), native: text("[data-native]"),
      mine: text("[data-mine]"), detail: text("[data-detail]"), verdict: text("[data-took]") };
  });
}

export async function browserChecks(step: string, proof: Recording, plant: string, check: Check) {
  const keyboard = step === "keyboard_recovery";
  const { server, origin, assets } = site(keyboard);
  const { chromium } = createRequire(import.meta.url)(process.env.FRR_PLAYWRIGHT_CORE ?? "playwright-core");
  const binary = process.env.FRR_CHROMIUM;
  const browser = await chromium.launch({ headless: true, ...(binary ? { executablePath: binary } : { channel: "chrome" }) });
  const at = (id: string) => proof.runs.find(r => r.id === id)!;
  const target = (name: string, id: string) => ({ name, args: at(id).args });
  const count = proof.runs.length;
  const total = proof.runs.reduce((n, r) => n + r.bytes + r.stderr.bytes +
    Object.values(r.written).reduce((s, f) => s + f.bytes, 0), 0);
  const paired = { wall: "same", matched: count, failed: 0, left: 0, engine: "done", bytes: `${(total / 1e6).toFixed(2)} MB` };
  function totals(s: any) {
    const { wall, matched, failed, left, engine, bytes } = s;
    return { wall, matched, failed, left, engine, bytes };
  }
  async function open(mode: string) {
    const compact = mode === "compact";
    const page = await browser.newPage({ serviceWorkers: "block", reducedMotion: "reduce",
      viewport: compact ? { width: 390, height: 844 } : { width: 1440, height: 950 } });
    const errors: string[] = [], events: string[] = [], captures: Record<string, string> = {};
    const outage = keyboard || mode === "load";
    const gated = mode === "load";
    let fetches = 0, downloads = 0, release!: () => void;
    const barrier = new Promise<void>(resolve => { release = resolve; });
    page.on("pageerror", (error: Error) => errors.push(String(error)));
    page.on("console", (m: any) => {
      if (m.type() !== "error") return;
      if (outage && /^Failed to load resource: .*503 /.test(m.text()) && /\/assets\/runs\./.test(m.location().url)) return;
      errors.push(m.text().slice(0, 260));
    });
    await page.route("**/*", async (route: any) => {
      const url = route.request().url();
      if (!url.startsWith(origin + "/")) return route.abort();
      if (/\/assets\/frr\.[^.]+\.wasm$/.test(url)) downloads++;
      if (/\/assets\/runs\./.test(url)) {
        events.push(`manifest ${++fetches}`);
        if (fetches === 1 && outage) {
          if (gated) await barrier;
          return route.fulfill({ status: 503, body: "Temporarily unavailable" });
        }
        if (fetches === 1 && mode === "mixed") {
          return route.fulfill({ json: { ...proof, runs: proof.runs.slice(0, -1) } });
        }
      }
      return route.continue();
    });
    const initial = mode === "truth" && plant === "wrong_reason" ? target("reason", "duty")
      : mode === "truth" && plant === "changed_checkpoint" ? target("checkpoint", "executed-cut") : null;
    await page.addInitScript(instrument, { target: initial, cache: mode === "load" && plant === "cached_rejection",
      compile: mode === "compile", size: proof.engine.wasm.bytes });
    if (compact) {
      // Hold only the wall's observers until the first keyboard-initiated
      // load finishes. Then let the browser deliver real intersections.
      await page.addInitScript(() => {
        const observe = IntersectionObserver.prototype.observe;
        const held: (() => void)[] = [];
        IntersectionObserver.prototype.observe = function (node) {
          if (node.id === "fig-parity") held.push(() => observe.call(this, node));
          else observe.call(this, node);
        };
        (window as any).resumeWallObservers = () => {
          IntersectionObserver.prototype.observe = observe;
          for (const resume of held) resume();
          return held.length;
        };
      });
    }
    await page.goto(origin + "/#parity", { waitUntil: "domcontentloaded" });
    const again = page.locator(wall + " [data-again]");
    await again.focus();
    const arm = (name: string, id: string) => page.evaluate((target: Target) => {
      (window as any).controls.target = target;
    }, target(name, id));
    const snap = async (key: string, figure = wall) => {
      const path = step + "-" + mode + "-" + key + ".png";
      // These figures can be taller than the viewport. Capture in document
      // coordinates without scrolling away from the keyboard user's selection.
      const target = page.locator(figure);
      await target.waitFor({ state: "visible" });
      const bounds = () => target.evaluate((element: HTMLElement) => {
        const rect = element.getBoundingClientRect();
        const x = Math.floor(rect.left + scrollX), y = Math.floor(rect.top + scrollY);
        return { x, y, width: Math.ceil(rect.right + scrollX) - x, height: Math.ceil(rect.bottom + scrollY) - y };
      });
      const clip = await bounds();
      const bytes = await page.screenshot({ path, fullPage: true, clip, animations: "disabled" });
      const after = await bounds();
      // A clipped PNG or a shift during capture is a runner fault.
      const width = bytes.readUInt32BE(16), height = bytes.readUInt32BE(20);
      if (clip.x !== after.x || clip.y !== after.y || clip.width !== after.width || clip.height !== after.height ||
          width !== clip.width || height !== clip.height) {
        throw Error(`Unstable figure ${path} · ${JSON.stringify({ clip, after, width, height })}`);
      }
      captures[path] = fingerprint(bytes).sha256;
    };
    const controls = () => page.evaluate(() => (window as any).controls.events);
    return { page, again, errors, events, captures, fetches: () => fetches, downloads: () => downloads, release, arm, controls, snap };
  }

  async function truth() {
    const p = await open("truth");
    const { page } = p;
    const s = await settled(page);
    await p.snap("initial");
    const exact = new Set(proof.runs.filter(r => r.kind === "exact").map(r => r.source));
    const gaps = proof.occurrences.filter(e => !exact.has(e.id)).map(e => e.id);
    const problems = Object.keys(s.states).filter(id => s.states[id] !== "same");
    const first = problems.length ? await select(page, problems[0]!) : null;
    const row = proof.runs[0]!;
    check("wall", { differences: [], ...paired, selected: row.id, command: "cargo xtask " + row.args.join(" "),
        cases: proof.runs.map(r => r.id).sort(), gaps, complete: true, errors: [] },
      { differences: problems, ...totals(s), selected: s.selected, command: s.command,
        cases: Object.keys(s.states).sort(), gaps: s.gaps, complete: s.assets.includes(proof.engine.wasm.sha256) &&
          s.assets.includes("/assets/runs.") && s.assets.includes("/assets/worker-"), errors: [...p.errors] },
      { assets, generation: s.generation, first, captures: p.captures, activated: await p.controls() });
    if (first) await retry(page);
    for (const [name, id] of [["full", "executed-cut"], ["projection", "stdout-topology"], ["extra", "extra-empties-4"]] as const) {
      const r = at(id), source = proof.occurrences.find(e => e.id === r.source);
      const d = await select(page, id);
      const output = Object.entries(r.written);
      check(name, { command: "cargo xtask " + r.args.join(" "), native: r.sha256, mine: r.sha256,
          source: true, files: true, exit: true, scope: true },
        { command: d.command, native: d.native, mine: d.mine,
          source: source ? d.basis.includes(`line ${source.line} · ${source.id}`) && d.detail.includes(source.example) :
            d.basis.includes("Supplemental"),
          files: output.every(([file, fp]) => d.detail.includes("Browser " + file) && d.detail.split(fp.sha256).length >= 3) &&
            Object.values(r.reads).every(fp => d.detail.includes(fp.sha256)) && d.detail.includes("Browser stderr"),
          exit: d.verdict.includes("Native exit " + r.exit) && d.verdict.includes("Browser exit " + r.exit),
          scope: name !== "projection" || d.detail.includes("Files excluded") && d.detail.includes("--report") },
        { id, verdict: d.verdict });
    }
    await page.locator(play).scrollIntoViewIfNeeded();
    const changed = await editor(page);
    await page.locator(play + " [data-reset]").click();
    const clean = await editor(page);
    await p.snap("editor", play);
    check("editor", { file: "retimed-freight.json", native: true, moved: true, clean: true, fetches: 1 },
      { file: clean.file, native: clean.message.includes("Native match"), moved: changed.verdict.includes("moved"),
        clean: clean.state === "done" && clean.output > 0 && clean.size > 0, fetches: p.fetches() }, { changed, clean });

    for (const [name, id, problem, blocked] of [
      ["reason", "duty", "unexpected refusal reason", 0], ["checkpoint", "executed-cut", "freight.snapshot", 1],
    ] as const) {
      await p.arm(name, id);
      const error = await retry(page);
      await page.locator(wall + " [data-inspect]").press("Enter");
      const inspected = (await status(page)).selected;
      const d = await select(page, id);
      check(name, { inspected: id, wall: "differs", failed: 1, matched: count - 1 - blocked, left: blocked,
          state: "differs", dependent: blocked ? "blocked" : "same", field: true, activated: true },
        { inspected, wall: error.wall, failed: error.failed, matched: error.matched, left: error.left, state: error.states[id],
          dependent: error.states["executed-resume"], field: d.verdict.includes(problem),
          activated: (await p.controls()).includes(name) },
        { reply: d.verdict, generation: error.generation, hashes: [d.native, d.mine] });
    }
    const again = await retry(page);
    check("rerun", { ...paired, errors: [] }, { ...totals(again), errors: p.errors },
      { events: p.events, generation: again.generation });
    await page.close();
  }

  async function recover() {
    const p = await open("load");
    const { page } = p;
    await page.locator(wall + "[data-wall=busy]").waitFor();
    await page.locator(play).scrollIntoViewIfNeeded();
    await page.locator(play + '[data-ready] [data-preset="yard"]').click();
    const pending = p.fetches();
    p.release();
    const down = await settled(page);
    const blocked = await editor(page);
    await p.snap("failed", play);
    const restored = await retry(page);
    const picked = await editor(page);
    await p.snap("restored", play);
    check("load", { pending: 1, fetches: 2, message: true, wall: "failed", play: "failed", cleared: 0,
        retry: 1, file: "yard-track-allocation.json", usable: true, results: paired, errors: [] },
      { pending, fetches: p.fetches(), message: down.message.includes("503") && blocked.message.includes("503"),
        wall: down.wall, play: blocked.state, cleared: down.matched, retry: restored.generation - down.generation,
        file: picked.file, usable: picked.state === "done" && picked.size > 0 && picked.output > 0,
        results: totals(restored), errors: p.errors },
      { events: p.events, blocked, picked, captures: p.captures });
    await page.close();

    const faults: Record<string, string> = {
      mixed: "different build", compile: "Interrupted Wasm", worker: "Worker interrupted", command: "Command interrupted",
      timeout: "reply timed out", duplicate: "did not match", wrong_pair: "different recording",
    };
    for (const [name, reason] of Object.entries(faults)) {
      const c = await open(name);
      const fresh = name === "mixed" || name === "compile";
      const sharing = name === "compile";
      const panel = c.page.locator("#fig-console");
      const trainStatus = () => panel.evaluate((root: HTMLElement) => {
        const engine = root.querySelector<HTMLElement>("[data-engine]");
        const gauge = root.querySelector<HTMLElement>("[data-gauge]");
        const status = engine?.querySelector("[data-ran]")?.textContent;
        const note = root.querySelector<HTMLElement>("[data-refused]");
        if (!engine || !gauge || !status || !note) throw Error("Incomplete train controls");
        return { engine: engine.dataset.engine, gauge: gauge.dataset.way, status,
          retry: !note.hidden && Boolean(note.textContent?.includes("Move a lever")) };
      });
      if (sharing) {
        await c.page.waitForFunction(() => (window as any).controls.release &&
          /^[a-f0-9]{64}$/.test(document.querySelector("#fig-parity [data-native]")?.textContent ?? ""));
        await panel.scrollIntoViewIfNeeded();
        await panel.locator("[data-engine=busy]").waitFor();
        await c.page.evaluate(() => (window as any).controls.release());
      }
      let before = await settled(c.page);
      const down = sharing ? await trainStatus() : null;
      const initialDownloads = c.downloads();
      if (!fresh) {
        await c.arm(name, "orders");
        before = await retry(c.page);
      }
      const after = await retry(c.page);
      const restored = sharing ? await trainStatus() : null;
      const activated = await c.controls();
      check(name, { state: "failed", field: true, activated: true, clear: true, fetches: name === "mixed" ? 2 : 1,
          retry: 1, restored: paired, errors: [],
          ...(sharing && { downloads: [1, 2], panelFailed: true, panelRecovered: true }) },
        { state: before.wall, field: before.message.includes(reason), activated: name === "mixed" || activated.includes(name),
          clear: before.matched < count && before.engine === "failed", fetches: c.fetches(),
          retry: after.generation - before.generation, restored: totals(after), errors: c.errors,
          ...(sharing && { downloads: [initialDownloads, c.downloads()],
            panelFailed: down.engine === "failed" && down.gauge === "off" && down.retry && down.status.includes(reason),
            panelRecovered: restored.engine === "done" && restored.gauge === "same" && !restored.retry &&
              /\d+ events? trace [a-f0-9]{8}/.test(restored.status) }) },
        { before: totals(before), message: before.message, generation: after.generation, activated,
          ...(sharing && { down, restored }) });
      await c.page.close();
    }

    const c = await open("late");
    await settled(c.page);
    await c.page.locator(play).scrollIntoViewIfNeeded();
    await editor(c.page);
    await c.arm("late", "empties");
    await c.page.locator(play + ' [data-preset="empties"]').click();
    await c.page.waitForFunction(() => Boolean((window as any).controls.release));
    await c.page.locator(play + ' [data-preset="capacity"]').click();
    await c.page.evaluate(() => (window as any).controls.release());
    const active = await editor(c.page);
    // Plant the old command after the real late reply and before independent observation.
    if (plant === "late_answer") {
      await c.page.locator(play + " [data-line]").evaluate((e: HTMLElement, command: string) => {
        e.textContent = command;
      }, "cargo xtask " + at("empties").args.join(" "));
    }
    const actual = await editor(c.page);
    check("late", { events: ["late", "released"], file: "yard-capacity.json", state: "done", output: true,
        command: "cargo xtask " + at("yard").args.join(" "), errors: [] },
      { events: await c.controls(), file: actual.file, state: actual.state, output: actual.output > 0,
        command: actual.command, errors: c.errors }, active);
    await c.page.close();
  }

  async function byKeyboard(mode: string) {
    const p = await open(mode);
    const { page, again } = p;
    const failed = await settled(page);
    const held = mode === "compact" ? await page.evaluate(() => (window as any).resumeWallObservers()) : 0;
    await p.snap("failure");
    await again.focus();
    const recovered = await retry(page);
    await p.snap("recovered");
    await page.keyboard.press("Tab");
    const from = await page.evaluate(() => (document.activeElement as HTMLElement).dataset.case);
    await page.keyboard.press("ArrowRight");
    const to = await page.evaluate(() => (document.activeElement as HTMLElement).dataset.case);
    await page.keyboard.press("Enter");
    const selected = (await status(page)).selected;
    const usable = await page.locator(wall).evaluate((root: HTMLElement) => {
      const rect = root.getBoundingClientRect(), b = root.querySelector<HTMLElement>("[data-again]")!;
      return rect.left >= -1 && rect.right <= innerWidth + 1 && root.scrollWidth <= root.clientWidth + 1 &&
        b.getBoundingClientRect().width > 0 && !b.matches(":disabled") && matchMedia("(prefers-reduced-motion: reduce)").matches &&
        root.querySelector("[data-ran]")?.getAttribute("role") === "status";
    });
    const last = await retry(page);
    if (mode === "compact" && plant === "stuck_busy") {
      await page.locator(wall).evaluate((root: HTMLElement) => { root.dataset.wall = "busy"; });
    }
    const observed = await status(page);
    check(mode, { failed: "failed", outage: true, fetches: 2, recovered: paired, rerun: paired, generations: [1, 2, 3],
        focusBeforeIntersection: mode === "compact", navigable: true, usable: true, errors: [] },
      { failed: failed.wall, outage: failed.message.includes("503"), fetches: p.fetches(), recovered: totals(recovered),
        rerun: totals(observed), generations: [failed.generation, recovered.generation, last.generation],
        focusBeforeIntersection: held > 0, navigable: Boolean(from && to && from !== to && to === selected && observed.selected === selected),
        usable, errors: p.errors },
      { assets, from, to, selected, held, events: [...p.events, "Enter", "Tab", "ArrowRight", "Enter", "Enter"],
        result: observed.message, captures: p.captures });
    await page.close();
  }

  try {
    if (step === "compare_tile_truth") await truth();
    else if (step === "recover_in_place") await recover();
    else {
      await byKeyboard("desktop");
      await byKeyboard("compact");
    }
  } finally {
    await browser.close();
    server.stop(true);
  }
}
