/**
 * BDX-0111 producer for e2e/web_checkpoint_progress.sh. Run with Bun from the step's working directory:
 *
 *   bun e2e/lib/web_checkpoint_progress.ts plan
 *   bun e2e/lib/web_checkpoint_progress.ts step <measure_prefix|exchange_checkpoint|drive_slider|keyboard_recovery>
 *
 * Writes <step>.json (or <step>.fault.json on an infrastructure failure, so the runner records a fault) with
 * `planned`, `checked`, `violations`, every case, the first mismatch and the identities of what ran.
 *
 * Environment: XTASK_BIN, a native xtask built from these sources (default <repo>/target/debug/xtask);
 * FRR_PLAYWRIGHT_CORE, the playwright-core module (default "playwright-core"); E2E_PLANT, one planted fault
 * from PLANTS, activated after production and before the independent comparison.
 */
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { run } from "../../web/src/client/wasi";

const REPO = resolve(import.meta.dir, "../..");
const WEB = join(REPO, "web");
const ARGS = ["run-physical", "--card", "shortline-mini/v1", "--seed", "42"];
const FILE = "run.frr";
const LEGACY = 61;
const STEPS = ["measure_prefix", "exchange_checkpoint", "drive_slider", "keyboard_recovery"] as const;
type Step = (typeof STEPS)[number];
/** One planted fault per step: each must turn that step's verdict to unmet, for its stated reason. */
const PLANTS: Record<string, Step> = {
  hard_coded_61: "measure_prefix", // the browser's remaining count taken as 61 minus the budget
  wrong_binding: "exchange_checkpoint", // resumed under another seed
  stale_text: "drive_slider", // the observed file line replaced with the previous selection's
  unresolved_spinner: "keyboard_recovery", // the strip left busy at the end of a flow
};
const PLANT = process.env.E2E_PLANT ?? "";
const planted = (step: Step) => PLANTS[PLANT] === step;

const sha = (b: string | Uint8Array) => createHash("sha256").update(b).digest("hex");
const WASM_PATH = join(WEB, "engine/dist/frr.wasm");
const WASM = new WebAssembly.Module(readFileSync(WASM_PATH));
const XTASK = process.env.XTASK_BIN ?? join(REPO, "target/debug/xtask");

interface Ran { code: number; out: string; err: string; file?: Uint8Array }
interface Runtime { name: "wasm" | "native"; run(args: string[], files?: Record<string, Uint8Array>): Ran }
const wasm: Runtime = {
  name: "wasm",
  run(args, files = {}) {
    const a = run(WASM, args, files);
    return { code: a.code, out: a.out, err: a.err, file: a.wrote?.[FILE] };
  },
};
const native: Runtime = {
  name: "native",
  run(args, files = {}) {
    // Each execution in a directory of its own, holding only the file it is handed.
    mkdirSync(join(process.cwd(), "native"), { recursive: true });
    const dir = mkdtempSync(join(process.cwd(), "native", "x-"));
    for (const [k, v] of Object.entries(files)) writeFileSync(join(dir, k), v);
    const p = spawnSync(XTASK, args, { cwd: dir, encoding: "buffer", maxBuffer: 1 << 26 });
    if (p.error) throw p.error;
    const at = join(dir, FILE);
    return { code: p.status ?? -1, out: p.stdout.toString("utf8"), err: p.stderr.toString("utf8"), file: existsSync(at) && !files[FILE] ? new Uint8Array(readFileSync(at)) : undefined };
  },
};

/** What ran: revision, uncommitted inputs, scenario, both engines and (for the browser steps) the served assets. */
function identity(extra: Record<string, unknown> = {}) {
  const git = (...a: string[]) => spawnSync("git", a, { cwd: REPO, encoding: "utf8" }).stdout.trim();
  const dirty = git("status", "--porcelain", "--", "web/src", "web/engine", "crates", "xtask", "fixtures");
  return {
    revision: git("rev-parse", "HEAD"),
    changed_inputs_sha256: sha(dirty),
    changed_inputs: dirty.split("\n").filter(Boolean).length,
    scenario: ARGS.join(" "),
    wasm: { path: "web/engine/dist/frr.wasm", sha256: sha(readFileSync(WASM_PATH)) },
    native: existsSync(XTASK) ? { path: XTASK, sha256: sha(readFileSync(XTASK)) } : null,
    host: `${process.platform}-${process.arch}`,
    ...extra,
  };
}

interface Out { planned: number; checked: number; violations: number; cases: unknown[]; first_mismatch: unknown; identity: unknown; [k: string]: unknown }
function finish(step: Step, o: Omit<Out, "violations" | "first_mismatch"> & { bad: { case: string; field: string; expected: unknown; observed: unknown }[] }) {
  const { bad, ...rest } = o;
  const out: Out = { ...rest, violations: bad.length, first_mismatch: bad[0] ?? null, plant: PLANT || null };
  writeFileSync(`${step}.json`, JSON.stringify(out, null, 2) + "\n");
  if (bad.length) console.error(step, JSON.stringify(bad[0]));
  return bad.length ? 2 : 0;
}

/* ---------------------------------------------------------------- engine steps */

function reference(rt: Runtime) {
  const a = rt.run(ARGS);
  if (a.code) throw Error(`${rt.name} whole run exited ${a.code}: ${a.err.slice(0, 200)}`);
  const j = JSON.parse(a.out);
  if (j.status !== "completed" || j.pending !== 0) throw Error(`${rt.name} whole run did not complete`);
  return { total: j.events as number, out: a.out, sha: sha(a.out) };
}
const budgetsFor = (total: number) => [...Array.from({ length: total + 1 }, (_, i) => i), total + 1, LEGACY].filter((v, i, a) => a.indexOf(v) === i);

function measure_prefix() {
  if (!existsSync(XTASK)) throw Error(`no native xtask at ${XTASK}`);
  const refs = { wasm: reference(wasm), native: reference(native) };
  const bad: { case: string; field: string; expected: unknown; observed: unknown }[] = [];
  if (refs.wasm.sha !== refs.native.sha) bad.push({ case: "reference", field: "stdout", expected: refs.native.sha, observed: refs.wasm.sha });
  const total = refs.native.total, budgets = budgetsFor(total), cases: unknown[] = [];
  let checked = 0;
  for (const n of budgets) {
    const seen: Record<string, any> = {};
    for (const rt of [native, wasm]) {
      const a = rt.run([...ARGS, "--max-events", String(n), "--checkpoint", FILE]);
      const j = a.code ? {} : JSON.parse(a.out);
      seen[rt.name] = { exit: a.code, events: j.events, pending: j.pending, status: j.status, bytes: a.file?.length ?? 0, checkpoint_sha256: a.file ? sha(a.file) : null, remaining: total - (j.events ?? 0) };
      checked++;
    }
    if (planted("measure_prefix")) seen.wasm.remaining = Math.max(0, LEGACY - n);
    const want = { exit: 0, events: Math.min(n, total), status: n >= total ? "completed" : "paused", remaining: total - Math.min(n, total) };
    for (const name of ["native", "wasm"]) for (const [k, v] of Object.entries(want)) if (seen[name][k] !== v) bad.push({ case: `${name} @${n}`, field: k, expected: v, observed: seen[name][k] });
    for (const k of ["events", "pending", "status", "bytes", "checkpoint_sha256"]) if (seen.native[k] !== seen.wasm[k]) bad.push({ case: `native vs wasm @${n}`, field: k, expected: seen.native[k], observed: seen.wasm[k] });
    cases.push({ budget: n, ...seen });
  }
  return finish("measure_prefix", { planned: budgets.length * 2, checked, cases, total, reference_bytes: refs.native.out.length, reference_sha256: refs.native.sha, identity: identity(), bad });
}

function exchange_checkpoint() {
  if (!existsSync(XTASK)) throw Error(`no native xtask at ${XTASK}`);
  const whole = { wasm: reference(wasm), native: reference(native) };
  const total = whole.native.total, budgets = budgetsFor(total);
  const bad: { case: string; field: string; expected: unknown; observed: unknown }[] = [], cases: unknown[] = [], states = new Set<string>();
  let checked = 0, exchanged = 0, refusals = 0;
  const resumeArgs = planted("exchange_checkpoint") ? ["run-physical", "--card", "shortline-mini/v1", "--seed", "43", "--resume", FILE] : [...ARGS, "--resume", FILE];
  for (const n of budgets)
    for (const [from, to] of [[native, wasm], [wasm, native]] as const) {
      const cut = from.run([...ARGS, "--max-events", String(n), "--checkpoint", FILE]);
      checked++;
      if (cut.code || !cut.file) {
        bad.push({ case: `${from.name} cut @${n}`, field: "exit", expected: 0, observed: cut.code });
        continue;
      }
      states.add(sha(cut.file));
      const rest = to.run(resumeArgs, { [FILE]: cut.file });
      const ref = whole[to.name];
      const field = rest.code ? "exit" : rest.out.length !== ref.out.length ? "bytes" : rest.out !== ref.out ? "stdout" : JSON.stringify(JSON.parse(rest.out).trace) !== JSON.stringify(JSON.parse(ref.out).trace) ? "trace" : null;
      cases.push({ budget: n, direction: `${from.name}->${to.name}`, exit: rest.code, stdout_sha256: sha(rest.out), checkpoint_sha256: sha(cut.file), verdict: field ? "mismatch" : "same" });
      if (field) bad.push({ case: `${from.name}->${to.name} @${n}`, field, expected: ref.sha, observed: sha(rest.out) });
      else exchanged++;
    }
  // The version-change control: the first byte's lowest bit, at the start, the middle and the end, each way.
  for (const n of [0, Math.floor(total / 2), total])
    for (const [from, to] of [[native, wasm], [wasm, native]] as const) {
      const cut = from.run([...ARGS, "--max-events", String(n), "--checkpoint", FILE]);
      const edited = cut.file!.slice();
      edited[0]! ^= 1;
      const rest = to.run([...ARGS, "--resume", FILE], { [FILE]: edited });
      checked++;
      const refused = rest.code !== 0 && /checkpoint version/.test(rest.err);
      if (refused) refusals++;
      cases.push({ control: "version_edit", budget: n, direction: `${from.name}->${to.name}`, exit: rest.code, said: rest.err.trim().slice(0, 160), disposition: refused ? "refused_version" : "accepted" });
      if (!refused) bad.push({ case: `version edit ${from.name}->${to.name} @${n}`, field: "disposition", expected: "refused_version", observed: rest.code ? rest.err.trim().slice(0, 120) : "accepted" });
    }
  return finish("exchange_checkpoint", { planned: budgets.length * 2 + 6, checked, cases, exchanged, distinct_states: states.size, refusals, mismatches: bad.length, identity: identity(), bad });
}

/* ---------------------------------------------------------------- browser steps */

/** A fresh static build of the site in this run, served on loopback. */
async function site() {
  // Built inside this run's directory, so each run has its own; the keyboard step reuses this run's build.
  const out = join(process.cwd(), "site");
  if (!existsSync(join(out, "index.html"))) {
    const b = spawnSync("bun", ["src/build.ts"], { cwd: WEB, env: { ...process.env, OUT_DIR: out }, encoding: "utf8", maxBuffer: 1 << 26 });
    if (b.status) throw Error(`the site didn't build: ${b.stderr.slice(-400)}`);
  }
  const port = 20000 + (process.pid % 20000);
  const server = spawn("bun", ["src/serve.ts"], { cwd: WEB, env: { ...process.env, OUT_DIR: out, PORT: String(port) }, stdio: "ignore" });
  const url = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(url)).ok) break;
    } catch {}
    await Bun.sleep(100);
  }
  const assets = readdirSync(join(out, "assets")).filter((f) => /^frr\..*\.wasm$|^home-.*\.js$/.test(f));
  return { url, assets, stop: () => server.kill() };
}

async function browser(viewport: "desktop" | "phone") {
  const { chromium } = createRequire(import.meta.url)(process.env.FRR_PLAYWRIGHT_CORE ?? "playwright-core");
  const b = await chromium.launch({ channel: "chrome", headless: true });
  const ctx = await b.newContext(viewport === "phone" ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, reducedMotion: "reduce" } : { viewport: { width: 1440, height: 900 } });
  return { b, ctx };
}

/**
 * Opens the page with external requests blocked. With `outage`, the engine can't be downloaded until
 * `outage.down` is cleared: every live figure on the page shares one engine, so a single failed download could be
 * taken by another figure and retried before this one asks.
 */
async function open(ctx: any, url: string, outage: { down: boolean } | null = null) {
  const page = await ctx.newPage(), errors: string[] = [];
  page.on("pageerror", (e: Error) => errors.push(String(e).slice(0, 200)));
  // Not counted: the figure's own report of the failure and, with a simulated outage, the browser's note of each
  // refused download. Exceptions and any other error count.
  const foreseen = (t: string) => /The engine/.test(t) || (outage !== null && /^Failed to load resource: .* 503 /.test(t));
  page.on("console", (m: any) => m.type() === "error" && !foreseen(m.text()) && errors.push(m.text().slice(0, 200)));
  await page.route("**/*", (r: any) => {
    const u = new URL(r.request().url());
    if (u.hostname !== "127.0.0.1") return r.abort();
    if (outage?.down && /\/assets\/frr\..*\.wasm$/.test(u.pathname)) return r.fulfill({ status: 503, body: "unavailable" });
    return r.continue();
  });
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator('[data-range="cut"]').scrollIntoViewIfNeeded();
  // Every change to the file line, with the slider's value at that moment.
  await page.evaluate(() => {
    const input = document.querySelector<HTMLInputElement>('[data-range="cut"] input')!, file = input.closest("figure")!.querySelector("[data-file]")!;
    (window as any).__lines = [];
    new MutationObserver(() => (window as any).__lines.push([input.value, file.textContent])).observe(file, { childList: true, characterData: true, subtree: true });
  });
  return { page, errors };
}

const read = (page: any) =>
  page.evaluate(() => {
    const input = document.querySelector<HTMLInputElement>('[data-range="cut"] input')!, f = input.closest("figure")!;
    const q = (s: string) => f.querySelector(s)?.textContent?.trim() ?? null;
    return { value: +input.value, max: +input.max, valuetext: input.getAttribute("aria-valuetext"), output: q("output"), file: q("[data-file]"), say: q("[data-say]"), state: (f.querySelector("[data-cut]") as HTMLElement | null)?.dataset.cut ?? (f as HTMLElement).dataset.cut ?? null, done: f.querySelectorAll(".cut-line i.done").length, marks: f.querySelectorAll(".cut-line i").length, engine: (f.querySelector("[data-engine]") as HTMLElement).dataset.engine, edit: q("[data-tamper]") };
  });
/** Waits until the figure has answered: a result or a failure, never a pending selection. */
const answered = (page: any) =>
  page.waitForFunction(() => {
    const f = document.querySelector('[data-range="cut"]')!.closest("figure")!;
    const s = (f.querySelector("[data-cut]") as HTMLElement | null)?.dataset.cut ?? (f as HTMLElement).dataset.cut;
    return s && s !== "queued";
  }, null, { timeout: 90000, polling: 50 });

/** What the page must show for budget n, from the engine run here, not from the page. */
function expected(total: number, n: number) {
  const a = wasm.run([...ARGS, "--max-events", String(n), "--checkpoint", FILE]), j = JSON.parse(a.out);
  const done = j.events, remaining = total - done, kb = `${(a.file!.length / 1024).toFixed(1)} KB`;
  return done >= total
    ? { value: n, done, file: `${kb}: all ${total} events done · ${j.pending} queued in the file`, valuetext: `Ran to the end: all ${total} events done, nothing left to run`, output: `All ${total} events`, state: "same" }
    : { value: n, done, file: `${kb}: ${done} of ${total} events done, ${remaining} to go · ${j.pending} queued in the file`, valuetext: `Stopped after ${done} of ${total} events, ${remaining} to go`, output: `After event ${done}`, state: "same" };
}
type Bad = { case: string; field: string; expected: unknown; observed: unknown };
const compare = (name: string, want: Record<string, unknown>, got: Record<string, unknown>, bad: Bad[]) => {
  for (const [k, v] of Object.entries(want)) if (got[k] !== v) return void bad.push({ case: name, field: k, expected: v, observed: got[k] });
};
/** Every line the figure drew must be either pending, or for the slider value at the time it was drawn. */
const staleLines = async (page: any, total: number, name: string, bad: Bad[]) => {
  const lines: [string, string][] = await page.evaluate(() => (window as any).__lines);
  for (const [value, line] of lines) {
    const m = /: (\d+) of \d+ events done|: all (\d+) events done/.exec(line ?? "");
    if (!m) continue;
    const shown = +(m[1] ?? m[2]!), want = Math.min(+value, total);
    if (shown !== want) return void bad.push({ case: `${name} stale`, field: "file", expected: `for ${value}`, observed: line });
  }
};
const setTo = (page: any, n: number) =>
  page.evaluate((n: number) => {
    const input = document.querySelector<HTMLInputElement>('[data-range="cut"] input')!;
    input.value = String(n);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }, n);

async function drive_slider() {
  const total = reference(wasm).total, s = await site(), { b, ctx } = await browser("desktop"), bad: Bad[] = [], cases: unknown[] = [];
  let checked = 0, planned = 0;
  try {
    const { page, errors } = await open(ctx, s.url);
    await answered(page);
    const boundaries = [24, 0, 1, total - 1, total];
    planned = boundaries.length + 3;
    // The default first, then each boundary.
    for (const n of boundaries) {
      if (n !== 24 || checked) await setTo(page, n);
      await answered(page);
      const got = await read(page), want = { ...expected(total, n), max: total, marks: total };
      if (planted("drive_slider") && n === 0) got.file = expected(total, 24).file;
      compare(`boundary ${n}`, want, got, bad);
      cases.push({ case: `boundary ${n}`, want, got });
      checked++;
    }
    // A burst: 24, the last cut and zero, faster than the engine answers.
    for (const n of [24, total, 0]) await setTo(page, n);
    await answered(page);
    await page.waitForTimeout(500);
    const burst = await read(page);
    compare("burst", { ...expected(total, 0), max: total }, burst, bad);
    await staleLines(page, total, "burst", bad);
    cases.push({ case: "burst", got: burst });
    checked++;
    // One edit, then the unmodified file again.
    await page.locator("[data-tamper]").click();
    await page.waitForFunction(() => document.querySelector('[data-range="cut"]')!.closest("figure")!.querySelector("[data-say]")!.textContent!.includes("bit changed"), null, { timeout: 60000 });
    const edited = await read(page);
    compare("edit", { state: "refused", edit: "Resume the untouched file" }, edited, bad);
    await page.locator("[data-tamper]").click();
    await page.waitForFunction(() => /identical/.test(document.querySelector('[data-range="cut"]')!.closest("figure")!.querySelector("[data-say]")!.textContent!), null, { timeout: 60000 });
    const restored = await read(page);
    compare("restore", { ...expected(total, 0), edit: "Flip one bit in the file" }, restored, bad);
    cases.push({ case: "edit then restore", edited, restored });
    checked++;
    if (errors.length) bad.push({ case: "console", field: "errors", expected: [], observed: errors });
    // The engine unavailable on the first try: a stated failure, then a working retry.
    const outage = { down: true }, second = await open(ctx, s.url, outage);
    await answered(second.page);
    const down = await read(second.page);
    compare("unavailable", { state: "failed" }, down, bad);
    outage.down = false;
    await setTo(second.page, 5);
    await answered(second.page);
    const back = await read(second.page);
    compare("unavailable retry", expected(total, 5), back, bad);
    cases.push({ case: "unavailable then retry", down, back });
    checked++;
    if (second.errors.length) bad.push({ case: "console after outage", field: "errors", expected: [], observed: second.errors });
  } finally {
    await b.close();
    s.stop();
  }
  return finish("drive_slider", { planned, checked, cases, identity: identity({ served: s.assets }), bad });
}

async function keyboard_recovery() {
  const total = reference(wasm).total, s = await site(), bad: Bad[] = [], cases: unknown[] = [];
  let checked = 0;
  const flows = ["desktop", "phone"] as const;
  try {
    for (const viewport of flows) {
      const { b, ctx } = await browser(viewport);
      try {
        // The engine's first download fails: the figure says so, and keys alone bring it back.
        const outage = { down: true }, { page, errors } = await open(ctx, s.url, outage);
        await answered(page);
        compare(`${viewport} outage`, { state: "failed" }, await read(page), bad);
        outage.down = false;
        const slider = page.locator('[data-range="cut"] input');
        await slider.focus();
        await page.keyboard.press("ArrowRight");
        await answered(page);
        compare(`${viewport} recovered`, expected(total, 25), await read(page), bad);
        await page.keyboard.press("End");
        await answered(page);
        compare(`${viewport} End`, expected(total, total), await read(page), bad);
        await page.keyboard.press("Home");
        await answered(page);
        compare(`${viewport} Home`, expected(total, 0), await read(page), bad);
        // Tab to the edit button; Enter edits, Enter again resumes the untouched file.
        await page.keyboard.press("Tab");
        const focused = await page.evaluate(() => document.activeElement?.hasAttribute("data-tamper") ?? false);
        if (!focused) bad.push({ case: `${viewport} tab`, field: "focus", expected: "data-tamper", observed: await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 80)) });
        await page.keyboard.press("Enter");
        await page.waitForFunction(() => document.querySelector('[data-range="cut"]')!.closest("figure")!.querySelector("[data-say]")!.textContent!.includes("bit changed"), null, { timeout: 60000 });
        await page.keyboard.press("Enter");
        await page.waitForFunction(() => /identical/.test(document.querySelector('[data-range="cut"]')!.closest("figure")!.querySelector("[data-say]")!.textContent!), null, { timeout: 60000 });
        const end = await read(page);
        if (planted("keyboard_recovery")) end.engine = "busy";
        compare(`${viewport} final`, { ...expected(total, 0), engine: "done" }, end, bad);
        await staleLines(page, total, viewport, bad);
        if (errors.length) bad.push({ case: `${viewport} console`, field: "errors", expected: [], observed: errors });
        cases.push({ viewport, end });
        checked++;
      } finally {
        await b.close();
      }
    }
  } finally {
    s.stop();
  }
  return finish("keyboard_recovery", { planned: flows.length, checked, cases, identity: identity({ served: s.assets }), bad });
}

/* ---------------------------------------------------------------- entry */

const [action, name] = process.argv.slice(2);
if (action === "plan") {
  const predicate = "child_exit == 0 && violations == 0 && checked == planned && planned > 0";
  console.log(JSON.stringify({ bead: "BDX-0111", steps: STEPS.map((step) => ({ step, kind: "artifact_step", required: true, object: `${step}.json`, predicate })) }));
} else if (action === "step" && (STEPS as readonly string[]).includes(name!)) {
  const step = name as Step;
  try {
    const f = { measure_prefix, exchange_checkpoint, drive_slider, keyboard_recovery }[step];
    process.exit(await f());
  } catch (e) {
    // Leave the planned object missing so the runner records a fault, not a verdict.
    writeFileSync(`${step}.fault.json`, JSON.stringify({ fault: true, error: String((e as Error)?.stack ?? e).slice(0, 2000), identity: identity() }, null, 2) + "\n");
    console.error(step, String(e));
    process.exit(3);
  }
} else {
  console.error("usage: web_checkpoint_progress.ts plan | step <name>");
  process.exit(4);
}
