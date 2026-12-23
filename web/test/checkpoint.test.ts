/**
 * BDX-0111: the checkpoint figure reports how far the saved run actually got, and its continuation is checked
 * against the uncut run. These run the real engine (the Wasm the site ships) through the figure's own controller.
 *
 * Each test's checker also runs against planted negatives, which must be caught. The plants live here, not in
 * the shipped code. Every case logs its id, the expected and observed result, and the first field that differs.
 *
 *   bun test test/checkpoint.test.ts
 *   FRR_NATIVE=<path to a native xtask from the same sources> bun test test/checkpoint.test.ts
 */
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ARGS, FILE, Mismatch, cutter, describe as words, readCut, readReference, type Engine, type Progress, type Reference, type View } from "../src/client/cut";
import { run, type Files } from "../src/client/wasi";

const WASM = new WebAssembly.Module(readFileSync(new URL("../engine/dist/frr.wasm", import.meta.url)));
const hash = (s: string | Uint8Array) => createHash("sha256").update(s).digest("hex");
const wasm: Engine = async (args, files) => run(WASM, args, files);
const log = (id: string, expected: unknown, observed: unknown, field: string | null = null) =>
  console.log(JSON.stringify({ case: id, expected, observed, first_differing_field: field }));

/** The reviewed pair (BDX-0111 design notes): what the uncut run printed when this bead was written. */
const REVIEWED = { total: 45, bytes: 14_597, sha: "3589e5e16efe9793f28950f488588d5ff17b76f4c6985ebe31c63b303b3b5b6c" };
const BUDGETS = [0, 1, 24, 44, 45, 46, 61];

const reference = (args: string[]): Reference => {
  const a = run(WASM, args);
  return readReference(a.code, a.out, hash(a.out));
};
const cutAt = (args: string[], n: number) => run(WASM, [...args, "--max-events", String(n), "--checkpoint", FILE]);

/** Waits until the figure's controller has drawn its answer for the newest selection. */
const settled = async (last: () => View | undefined, ok: (v: View) => boolean) => {
  for (let i = 0; i < 4000; i++) {
    const v = last();
    if (v && ok(v)) return v;
    await Bun.sleep(5);
  }
  throw Error(`never settled; last view ${JSON.stringify(last()?.phase)}`);
};

/* ---------------------------------------------------------------- actual_count_and_bound */

/** A way of saying how far a cut got, from its budget and its raw report. */
type Reader = (ref: Reference, n: number, out: { code: number; out: string; wrote?: Record<string, Uint8Array> }) => { done: number; remaining: number; status: string };
const shipped: Reader = (ref, n, a) => readCut(ref, n, a.code, a.out, a.wrote?.[FILE]);

/**
 * The checker: for each budget, the expected count is found independently of the reader, as the smallest budget
 * whose raw report says "completed" (a search over budgets, not the whole run's own `events` field).
 */
function countViolations(read: Reader, args: string[], budgets: number[]) {
  const ref = reference(args);
  let lo = 0, hi = 1;
  while (JSON.parse(cutAt(args, hi).out).status !== "completed") (lo = hi), (hi *= 2);
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (JSON.parse(cutAt(args, mid).out).status === "completed") hi = mid;
    else lo = mid;
  }
  const total = hi, bad: string[] = [];
  for (const n of budgets) {
    const want = { done: Math.min(n, total), remaining: total - Math.min(n, total), status: n >= total ? "completed" : "paused" };
    let got: ReturnType<Reader>;
    try {
      got = read(ref, n, cutAt(args, n));
    } catch (e) {
      bad.push(`${args.join(" ")} @${n}: threw ${(e as Error).message}`);
      continue;
    }
    const field = (["done", "remaining", "status"] as const).find((k) => got[k] !== want[k]) ?? null;
    log(`actual_count_and_bound ${args[2]} @${n}`, want, { done: got.done, remaining: got.remaining, status: got.status }, field);
    if (field) bad.push(`${args.join(" ")} @${n}: ${field} ${got[field]} not ${want[field]}`);
  }
  return { total, bad };
}

describe("actual_count_and_bound", () => {
  const SECOND = ["run-physical", "--card", "shortline/v1", "--seed", "42"];
  test("the reviewed pair: 24 done and 21 to go by default, the end reported as completed", () => {
    const ref = reference(ARGS);
    log("actual_count_and_bound reference", REVIEWED, { total: ref.total, bytes: ref.bytes, sha: ref.sha });
    expect({ total: ref.total, bytes: ref.bytes, sha: ref.sha }).toEqual(REVIEWED);
    const { total, bad } = countViolations(shipped, ARGS, BUDGETS);
    expect(total).toBe(REVIEWED.total);
    expect(bad).toEqual([]);
    const at24 = shipped(ref, 24, cutAt(ARGS, 24)) as Progress;
    expect(words(at24).long).toBe("Stopped after 24 of 45 events, 21 to go");
    expect(words(shipped(ref, 61, cutAt(ARGS, 61)) as Progress).long).toBe("Ran to the end: all 45 events done, nothing left to run");
  });
  test("the bound follows a second command with a different complete count", () => {
    const { total, bad } = countViolations(shipped, SECOND, [0, 1, 24, 44, 45, 46, 61, 134, 135, 136, 200]);
    expect(total).not.toBe(REVIEWED.total);
    expect(bad).toEqual([]);
  });
  test("impossible reports are refused, not shown", () => {
    const ref = reference(ARGS), a = cutAt(ARGS, 24), j = JSON.parse(a.out), file = a.wrote![FILE];
    const forged = (patch: object) => JSON.stringify({ ...j, ...patch });
    const cases: [string, () => unknown][] = [
      ["more events than the budget", () => readCut(ref, 20, a.code, a.out, file)],
      ["more events than the run has", () => readCut(ref, 99, 0, forged({ events: 50, pending: 0, status: "paused" }), file)],
      ["complete with events left", () => readCut(ref, 24, 0, forged({ status: "completed" }), file)],
      ["paused short of its budget", () => readCut(ref, 30, a.code, a.out, file)],
      ["another scenario", () => readCut(ref, 24, 0, forged({ seed: "43" }), file)],
      ["no file written", () => readCut(ref, 24, a.code, a.out, undefined)],
      ["a failed exit", () => readCut(ref, 24, 1, a.out, file)],
    ];
    for (const [name, f] of cases) {
      let refused = false;
      try {
        f();
      } catch (e) {
        refused = e instanceof Mismatch;
      }
      log(`actual_count_and_bound refuse ${name}`, "Mismatch", refused ? "Mismatch" : "accepted");
      expect(refused).toBe(true);
    }
  });
  // Planted negatives: each wrong way of counting must be caught by the same checker.
  const plants: [string, Reader][] = [
    ["hard-coded 61", (_r, n) => ({ done: Math.min(n, 61), remaining: 61 - Math.min(n, 61), status: n >= 61 ? "completed" : "paused" })],
    ["hard-coded 45", (_r, n) => ({ done: Math.min(n, 45), remaining: 45 - Math.min(n, 45), status: n >= 45 ? "completed" : "paused" })],
    ["count cells", (_r, n) => ({ done: n, remaining: Math.max(0, 61 - n), status: "paused" })],
    ["pending subtracted from budget", (r, n, a) => { const j = JSON.parse(a.out); return { done: j.events, remaining: Math.max(0, n - j.pending), status: j.status }; }],
    ["61 claimed completed", (r, n, a) => { const p = shipped(r, n, a); return n >= 61 ? { ...p, done: 61, remaining: 0 } : p; }],
  ];
  for (const [name, read] of plants)
    test(`planted: ${name} is caught`, () => {
      const caught = countViolations(read, ARGS, BUDGETS).bad.length + countViolations(read, SECOND, [24, 61, 135, 200]).bad.length;
      log(`actual_count_and_bound plant ${name}`, "violations > 0", caught);
      expect(caught).toBeGreaterThan(0);
    });
});

/* ---------------------------------------------------------------- cut_not_yet_ready */

/** The figure's rule for a selection the engine hasn't answered: queued, never another selection's file. */
function readinessViolations(views: { v: View; latest: number }[]) {
  const bad: string[] = [];
  for (const { v, latest } of views) if (v.phase === "resumed" && v.asked !== latest) bad.push(`drew the file for ${v.asked} while ${latest} was selected`);
  const last = views.at(-1)!.v;
  if (last.phase !== "resumed" || last.asked !== views.at(-1)!.latest) bad.push(`ended on ${last.phase} for ${last.asked}`);
  return bad;
}

describe("cut_not_yet_ready", () => {
  test("a selection made before the uncut run loads is queued, and only its own file is drawn", async () => {
    let release!: () => void;
    const gate = new Promise<void>((r) => (release = r));
    const slow: Engine = async (args, files) => {
      if (args.length === ARGS.length) await gate;
      return wasm(args, files);
    };
    const views: { v: View; latest: number }[] = [];
    let latest = 24;
    const c = cutter(slow, async (s) => hash(s), (v) => views.push({ v, latest }));
    c.select(24);
    latest = 25; // the arrow key
    c.select(25);
    await Bun.sleep(30);
    log("cut_not_yet_ready before the reference", ["queued", "queued"], views.map((x) => x.v.phase));
    expect(views.map((x) => [x.v.phase, x.v.asked])).toEqual([["queued", 24], ["queued", 25]]);
    expect(c.file).toBeNull();
    release();
    const last = (await settled(() => views.at(-1)?.v, (v) => v.phase !== "queued")) as Extract<View, { phase: "resumed" }>;
    log("cut_not_yet_ready after", { phase: "resumed", asked: 25, done: 25 }, { phase: last.phase, asked: last.asked, done: last.progress?.done });
    expect(readinessViolations(views)).toEqual([]);
    expect(words(last.progress).long).toBe("Stopped after 25 of 45 events, 20 to go");
    expect(last.same).toBe(true);
  });
  test("planted: drawing the previous file, or calling a queued selection complete, is caught", () => {
    const ref = reference(ARGS), p24 = readCut(ref, 24, 0, cutAt(ARGS, 24).out, new Uint8Array(1));
    const resumed = (asked: number, progress: Progress): View => ({ phase: "resumed", asked, ref, progress, fileBytes: 1, rest: ref.sha, same: true, ms: 0 });
    const previous = readinessViolations([{ v: { phase: "queued", asked: 25, ref }, latest: 25 }, { v: resumed(24, p24), latest: 25 }]);
    const unresolved = readinessViolations([{ v: { phase: "queued", asked: 25, ref }, latest: 25 }]);
    log("cut_not_yet_ready plants", "violations > 0", [previous.length, unresolved.length]);
    expect(previous.length).toBeGreaterThan(0);
    expect(unresolved.length).toBeGreaterThan(0);
  });
});

/* ---------------------------------------------------------------- cross_runtime_resume */

interface Runtime {
  name: string;
  run(args: string[], files?: Files): { code: number; out: string; err: string; wrote: Record<string, Uint8Array> };
}
const browser: Runtime = { name: "wasm", run: (args, files) => { const a = run(WASM, args, files); return { ...a, wrote: a.wrote ?? {} }; } };
const NATIVE = process.env.FRR_NATIVE;
const native: Runtime | null = NATIVE
  ? {
      name: "native",
      run(args, files = {}) {
        const dir = mkdtempSync(join(tmpdir(), "frr-cut-"));
        for (const [k, v] of Object.entries(files)) writeFileSync(join(dir, k), v);
        const p = spawnSync(NATIVE, args, { cwd: dir, encoding: "buffer", maxBuffer: 1 << 26 });
        const wrote: Record<string, Uint8Array> = {};
        try {
          wrote[FILE] = new Uint8Array(readFileSync(join(dir, FILE)));
        } catch {}
        return { code: p.status ?? -1, out: p.stdout.toString("utf8"), err: p.stderr.toString("utf8"), wrote };
      },
    }
  : null;

/**
 * The checker: cut in one runtime, resume the bytes in another, as separate executions, and compare the complete
 * resumed output (stdout bytes, and the trace inside it) with the uncut run of the resuming runtime.
 */
function exchangeViolations(from: Runtime, to: Runtime, budgets: number[], resume = (rt: Runtime, file: Uint8Array) => rt.run([...ARGS, "--resume", FILE], { [FILE]: file })) {
  const whole = to.run(ARGS), wholeTrace = JSON.stringify(JSON.parse(whole.out).trace);
  const bad: string[] = [], states = new Set<string>();
  let exchanged = 0;
  for (const n of budgets) {
    const cut = from.run([...ARGS, "--max-events", String(n), "--checkpoint", FILE]);
    const file = cut.wrote[FILE];
    if (cut.code || !file) {
      bad.push(`${from.name} cut @${n} exited ${cut.code}`);
      continue;
    }
    states.add(hash(file));
    const rest = resume(to, file);
    const field = rest.code !== 0 ? "exit" : rest.out.length !== whole.out.length ? "bytes" : rest.out !== whole.out ? "stdout" : JSON.stringify(JSON.parse(rest.out).trace) !== wholeTrace ? "trace" : null;
    log(`cross_runtime_resume ${from.name}->${to.name} @${n}`, { exit: 0, sha: hash(whole.out) }, { exit: rest.code, sha: hash(rest.out) }, field);
    if (field) bad.push(`${from.name}->${to.name} @${n}: ${field}`);
    else exchanged++;
  }
  return { bad, exchanged, states: states.size };
}

describe("cross_runtime_resume", () => {
  const every = Array.from({ length: REVIEWED.total + 1 }, (_, i) => i).concat([61]);
  test("browser to browser, in separate executions, across every boundary", () => {
    const r = exchangeViolations(browser, browser, every);
    log("cross_runtime_resume wasm summary", { exchanged: every.length, states: REVIEWED.total + 1 }, r);
    expect(r.bad).toEqual([]);
    expect(r.exchanged).toBe(every.length);
    expect(r.states).toBe(REVIEWED.total + 1);
  });
  // Native and browser both ways need a native build of the same sources: FRR_NATIVE names it.
  test.skipIf(!native)("native to browser and browser to native, across every boundary", () => {
    for (const [a, b] of [[native!, browser], [browser, native!]] as const) {
      const r = exchangeViolations(a, b, every);
      log(`cross_runtime_resume ${a.name}->${b.name} summary`, { exchanged: every.length }, r);
      expect(r.bad).toEqual([]);
      expect(r.exchanged).toBe(every.length);
    }
  }, 120_000);
  const plants: [string, (rt: Runtime, f: Uint8Array) => ReturnType<Runtime["run"]>][] = [
    ["wrong scenario binding", (rt, f) => rt.run(["run-physical", "--card", "shortline-mini/v1", "--seed", "43", "--resume", FILE], { [FILE]: f })],
    ["only the printed digest compared", (rt, f) => { const a = rt.run([...ARGS, "--resume", FILE], { [FILE]: f }); const j = JSON.parse(a.out); j.trace = []; return { ...a, out: JSON.stringify(j, null, 2) }; }],
    ["failed exit ignored", (rt, f) => ({ ...rt.run([...ARGS, "--resume", FILE], { [FILE]: f }), code: 1 })],
  ];
  for (const [name, resume] of plants)
    test(`planted: ${name} is caught`, () => {
      const r = exchangeViolations(browser, browser, [0, 24, 45], resume);
      log(`cross_runtime_resume plant ${name}`, "violations > 0", r.bad.length);
      expect(r.bad.length).toBeGreaterThan(0);
    });
});

/* ---------------------------------------------------------------- file_edits_are_isolated */

async function editViolations(engine: Engine, around: { before?: () => void; after?: () => void } = {}) {
  const views: View[] = [];
  // The first byte's lowest bit: the file's version.
  const c = cutter(engine, async (s) => hash(s), (v) => views.push(v), () => 0);
  c.select(24);
  await settled(() => views.at(-1), (v) => v.phase !== "queued");
  const original = hash(c.file!), bad: string[] = [];
  around.before?.();
  try {
    await c.edit();
  } finally {
    around.after?.();
  }
  const edited = views.at(-1)!;
  log("file_edits_are_isolated edit", { phase: "edited", refused: true }, { phase: edited.phase, refused: (edited as any).refused, said: (edited as any).said });
  if (edited.phase !== "edited" || !edited.refused || !/checkpoint version/.test(edited.said)) bad.push(`the edit gave ${edited.phase} ${(edited as any).said}`);
  if (!c.file || hash(c.file) !== original) bad.push("the original file changed");
  await c.restore();
  const clean = views.at(-1)!;
  log("file_edits_are_isolated restore", { phase: "resumed", same: true }, { phase: clean.phase, same: (clean as any).same });
  if (clean.phase !== "resumed" || !clean.same) bad.push(`the clean retry gave ${clean.phase}${clean.phase === "resumed" ? ", a different report" : ""}`);
  return bad;
}

describe("file_edits_are_isolated", () => {
  test("a version edit on a copy is refused with no result, and the original then resumes cleanly", async () => {
    expect(await editViolations(wasm)).toEqual([]);
  });
  test("planted: editing the original buffer is caught", async () => {
    // During the edit only, a copy is the original itself.
    const slice = Uint8Array.prototype.slice;
    const bad = await editViolations(wasm, {
      before: () => void (Uint8Array.prototype.slice = function (this: Uint8Array, ...a: any[]) { return a.length ? slice.apply(this, a as any) : this; } as any),
      after: () => void (Uint8Array.prototype.slice = slice),
    });
    log("file_edits_are_isolated plant original edited", "violations > 0", bad);
    expect(bad.length).toBeGreaterThan(0);
  });
  test("planted: a refusal carried into the clean run is caught", async () => {
    let refused = false;
    const sticky: Engine = async (args, files) => {
      const a = await wasm(args, files);
      if (a.code) refused = true;
      else if (refused && args.includes("--resume")) return { ...a, code: 1, err: "run-physical: carried refusal" };
      return a;
    };
    const bad = await editViolations(sticky);
    log("file_edits_are_isolated plant sticky refusal", "violations > 0", bad);
    expect(bad.length).toBeGreaterThan(0);
  });
});

/* ---------------------------------------------------------------- latest_intent_progress */

/** Every drawn answer is for the selection current when it is drawn, and the last one is for the last selection. */
function intentViolations(draws: { v: View; latest: number }[], final: number) {
  const bad: string[] = [];
  for (const { v, latest } of draws) if (v.phase !== "queued" && v.asked !== latest) bad.push(`drew ${v.phase} for ${v.asked} while ${latest} was selected`);
  const last = draws.at(-1)?.v;
  if (!last || last.asked !== final) bad.push(`ended on ${last?.asked}`);
  return bad;
}

/** The real engine, slowed: each call waits a different, fixed time, so answers come back out of order. */
const delayed = (failOnce: (args: string[]) => boolean): Engine => {
  let calls = 0, failed = false;
  return async (args, files) => {
    await Bun.sleep([40, 5, 25, 60, 10, 35, 15][calls++ % 7]!);
    if (!failed && failOnce(args)) {
      failed = true;
      throw Error("The engine's worker didn't answer");
    }
    return wasm(args, files);
  };
};

describe("latest_intent_progress", () => {
  test("24, the last cut and zero in a burst, a failed read, then a retry at zero", async () => {
    const draws: { v: View; latest: number }[] = [];
    let latest = 0;
    const engine = delayed((args) => args.includes("--max-events") && args[args.indexOf("--max-events") + 1] === "0");
    const c = cutter(engine, async (s) => hash(s), (v) => draws.push({ v, latest }));
    for (const n of [24, REVIEWED.total, 0]) {
      latest = n;
      c.select(n);
      await Bun.sleep(3);
    }
    const failed = await settled(() => draws.at(-1)?.v, (v) => v.phase === "failed" || v.phase === "resumed");
    log("latest_intent_progress burst", { phase: "failed", asked: 0 }, { phase: failed.phase, asked: failed.asked });
    expect([failed.phase, failed.asked]).toEqual(["failed", 0]);
    c.select(0); // retry at zero
    const done = (await settled(() => draws.at(-1)?.v, (v) => v.phase === "resumed")) as Extract<View, { phase: "resumed" }>;
    log("latest_intent_progress retry", { asked: 0, done: 0, remaining: 45, same: true }, { asked: done.asked, done: done.progress.done, remaining: done.progress.remaining, same: done.same });
    expect([done.asked, done.progress.done, done.progress.remaining, done.same]).toEqual([0, 0, REVIEWED.total, true]);
    expect(intentViolations(draws, 0)).toEqual([]);
  });
  test("planted: a figure that draws late answers, or takes the latest request for the last completed, is caught", async () => {
    // The page's old way: a coalescing queue with no check that an answer is still wanted when it arrives.
    const draws: { v: View; latest: number }[] = [];
    let latest = 0;
    const engine = delayed(() => false), ref = reference(ARGS);
    let busy = false, next: number | null = null;
    const naive = async (n: number) => {
      next = n;
      if (busy) return;
      busy = true;
      while (next !== null) {
        const at = next;
        next = null;
        const cut = await engine([...ARGS, "--max-events", String(at), "--checkpoint", FILE]);
        const progress = readCut(ref, at, cut.code, cut.out, cut.wrote?.[FILE]);
        await Bun.sleep(30); // the resume, while the reader moves on
        draws.push({ v: { phase: "resumed", asked: at, ref, progress, fileBytes: 1, rest: ref.sha, same: true, ms: 0 }, latest });
      }
      busy = false;
    };
    for (const n of [24, REVIEWED.total, 0]) {
      latest = n;
      void naive(n);
      await Bun.sleep(3);
    }
    await Bun.sleep(400);
    const late = intentViolations(draws, 0);
    // Taking the latest request as the last completed: the label says 0 while the drawn file is another.
    const mislabelled = intentViolations([{ v: { ...draws[0]!.v, asked: 0 }, latest: 0 }, { v: draws[0]!.v, latest: 0 }], 0);
    log("latest_intent_progress plants", "violations > 0", [late.length, mislabelled.length]);
    expect(late.length).toBeGreaterThan(0);
    expect(mislabelled.length).toBeGreaterThan(0);
  });
});
