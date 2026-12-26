/**
 * The project's Rust commands, compiled to WebAssembly and run in worker threads. The module loads once,
 * when the first figure asks for it, and every figure on the page shares the same threads.
 */
import type { Files, Run } from "./wasi";
import { fixed } from "./util";

declare const __WASM__: string;
declare const __WASM_SHA__: string;
declare const __PROOF_PAIR__: string;
declare const __WORKER__: string;

export type { Files, Run };
export interface Answer extends Run {
  json<T = any>(): T;
  text(file: string): string;
}
interface Job {
  id: number;
  args: string[];
  files: Files;
  cancelled?: () => boolean;
  replyMs?: number;
  verifyPair?: boolean;
  timer?: number;
  done: (a: Answer) => void;
  fail: (e: Error) => void;
}

const ready = new EventTarget();
/** A failed figure can rejoin the next successful load initiated by another
 * figure. Registering for recovery never starts a download. */
export class EngineLoadError extends Error {
  onRecovery(retry: () => void) {
    ready.addEventListener("ready", retry, { once: true });
    return () => ready.removeEventListener("ready", retry);
  }
}

let compiled: Promise<WebAssembly.Module> | null = null;
const module = () =>
  (compiled ??= (async () => {
    const response = await fetch(__WASM__, { signal: AbortSignal.timeout(60_000) });
    if (!response.ok) throw Error(`The engine didn't download (${response.status}).`);
    const bytes = await response.arrayBuffer();
    const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
    if (Array.from(digest, b => b.toString(16).padStart(2, "0")).join("") !== __WASM_SHA__) {
      throw Error("The download does not match this engine version.");
    }
    const engine = await WebAssembly.compile(bytes);
    ready.dispatchEvent(new Event("ready"));
    return engine;
  })().catch((e) => {
    compiled = null;
    throw new EngineLoadError(e instanceof Error ? e.message : String(e), { cause: e });
  }));

export const threads = Math.max(1, Math.min(6, (navigator.hardwareConcurrency || 4) - 1));
const idle: Worker[] = [];
const working = new Map<Worker, Job>();
const queue: Job[] = [];
let made = 0;
let serial = 0;
const decoder = new TextDecoder();

// A stopped thread may still have queued messages. Remove it once, even if
// it died while idle, and never let a late reply complete a different job.
function retire(worker: Worker, error: Error) {
  const job = working.get(worker);
  const i = idle.indexOf(worker);
  if (!job && i < 0) return;
  if (i >= 0) idle.splice(i, 1);
  if (job?.timer !== undefined) clearTimeout(job.timer);
  working.delete(worker);
  worker.terminate();
  made--;
  job?.fail(error);
  pump();
}

function pump() {
  while (queue.length && (idle.length || made < threads)) {
    // A week can change while its first jobs wait for the Wasm download.
    // Reject them before dispatch, without consuming a worker or its next reply.
    if (queue[0]!.cancelled?.()) {
      queue.shift()!.fail(new DOMException("Superseded engine request", "AbortError"));
      continue;
    }
    if (!idle.length) {
      made++;
      void hire();
      return;
    }
    const worker = idle.pop()!, job = queue.shift()!;
    working.set(worker, job);
    try {
      // Time just this dispatch. A queued job or a whole weekly census can
      // legitimately take much longer. The worker may be reused meanwhile.
      if (job.replyMs !== undefined) job.timer = window.setTimeout(() => {
        if (working.get(worker) === job) retire(worker, Error("Engine reply timed out."));
      }, job.replyMs);
      worker.postMessage({ id: job.id, args: job.args, files: job.files });
    } catch (error) {
      retire(worker, error as Error);
      return;
    }
  }
}
async function hire() {
  try {
    const m = await module();
    const worker = new Worker(__WORKER__, { type: "module" });
    worker.onmessage = ({ data }) => {
      const job = working.get(worker);
      if (!job || data?.id !== job.id) {
        retire(worker, Error("Engine reply did not match the pending request."));
        return;
      }
      if (job.verifyPair && data.pair !== __PROOF_PAIR__) {
        retire(worker, Error("The worker belongs to a different recording."));
        return;
      }
      const r: Run | undefined = data.run;
      if (typeof data.error !== "string" && (!r || !Number.isInteger(r.code) ||
          typeof r.out !== "string" || typeof r.err !== "string" ||
          !Number.isFinite(r.ms) || r.ms < 0 || !r.wrote || typeof r.wrote !== "object" ||
          Array.isArray(r.wrote) || Object.values(r.wrote).some(v => !(v instanceof Uint8Array)))) {
        retire(worker, Error("Engine returned an incomplete result."));
        return;
      }
      if (job.timer !== undefined) clearTimeout(job.timer);
      working.delete(worker);
      idle.push(worker);
      if (!r || typeof data.error === "string") job.fail(Error(data.error));
      else job.done({ ...r, json: () => JSON.parse(r.out), text: (f) => decoder.decode(r.wrote[f]) });
      pump();
    };
    // Chromium can dispatch this event without exposing onmessageerror.
    worker.addEventListener("messageerror", () => retire(worker, Error("Could not read the engine reply.")));
    worker.onerror = (e) => {
      e.preventDefault();
      retire(worker, Error(e.message || "An engine thread stopped."));
    };
    try {
      worker.postMessage({ module: m });
    } catch (error) {
      worker.terminate();
      throw error;
    }
    idle.push(worker);
    pump();
  } catch (error) {
    made--;
    for (const job of queue.splice(0)) job.fail(error as Error);
  }
}

/** Runs one command: the arguments after `cargo xtask`, and the files it may read. `first` jumps the queue. */
export const command = (args: string[], files: Files = {}, first = true,
  { cancelled, replyMs, verifyPair }: Pick<Job, "cancelled" | "replyMs" | "verifyPair"> = {}) =>
  new Promise<Answer>((done, fail) => {
    const job = { id: ++serial, args, files, done, fail, cancelled, replyMs, verifyPair };
    if (first) queue.unshift(job);
    else queue.push(job);
    pump();
  });
/** Forgets queued work that nobody is waiting for any more. */
export const drop = (jobs: Set<string>) => {
  for (let i = queue.length; i--; ) if (jobs.has(queue[i]!.args.join(" "))) queue.splice(i, 1);
};

/** For sliders: while one request runs, newer ones replace each other, and only the last is asked next. */
export function newest<T>(ask: (value: T) => Promise<void>) {
  let busy = false;
  let next: { value: T } | null = null;
  return async (value: T) => {
    next = { value };
    if (busy) return;
    busy = true;
    try {
      while (next) {
        const { value } = next as { value: T };
        next = null;
        await ask(value);
      }
    } finally {
      busy = false;
    }
  };
}

/** The strip under a live figure: what ran, how much it did and how long it took. */
export function strip(root: Element) {
  const node = root.querySelector<HTMLElement>("[data-engine]")!;
  const say = node.querySelector<HTMLElement>("[data-ran]")!;
  const line = node.querySelector<HTMLElement>("[data-line]");
  return {
    busy(words = "Running") {
      node.dataset.engine = "busy";
      say.textContent = compiledYet ? words : "Loading the engine";
    },
    done(facts: string[], ms: number, args?: string[]) {
      compiledYet = true;
      node.dataset.engine = "done";
      say.replaceChildren(...[...facts, took(ms)].map((fact, i) => {
        const item = document.createElement("b");
        item.textContent = (i ? " " : "") + fact;
        return item;
      }));
      if (line && args) line.textContent = `cargo xtask ${args.join(" ")}`;
    },
    failed(error: unknown, recovery?: string) {
      if (!recovery) console.error(error);
      node.dataset.engine = "failed";
      say.textContent = recovery ?? "The engine didn’t load. Reload the page to try again.";
    },
  };
}
let compiledYet = false;
export const took = (ms: number) => (ms < 10 ? `${Math.max(0.1, ms).toFixed(1)} ms` : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`);
export const count = (n: number, what: string) => `${fixed(n)} ${what}${n === 1 ? "" : "s"}`;
