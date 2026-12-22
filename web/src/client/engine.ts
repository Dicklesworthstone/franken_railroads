/**
 * The project's Rust commands, compiled to WebAssembly and run in worker threads. The module loads once,
 * when the first figure asks for it, and every figure on the page shares the same threads.
 */
import type { Files, Run } from "./wasi";
import { fixed } from "./util";

declare const __WASM__: string;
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
  done: (a: Answer) => void;
  fail: (e: Error) => void;
}

let compiled: Promise<WebAssembly.Module> | null = null;
const module = () =>
  (compiled ??= (async () => {
    const response = await fetch(__WASM__);
    if (!response.ok) throw Error(`The engine didn't download (${response.status}).`);
    // Streaming needs the right content type; without it the bytes still compile.
    return /wasm/.test(response.headers.get("content-type") ?? "") ? WebAssembly.compileStreaming(response) : WebAssembly.compile(await response.arrayBuffer());
  })().catch((e) => {
    compiled = null;
    throw e;
  }));

export const threads = Math.max(1, Math.min(6, (navigator.hardwareConcurrency || 4) - 1));
const idle: Worker[] = [];
const working = new Map<Worker, Job>();
const queue: Job[] = [];
let made = 0;
let serial = 0;
const decoder = new TextDecoder();

function pump() {
  while (queue.length && (idle.length || made < threads)) {
    if (!idle.length) {
      made++;
      void hire();
      return;
    }
    const worker = idle.pop()!, job = queue.shift()!;
    working.set(worker, job);
    worker.postMessage({ id: job.id, args: job.args, files: job.files });
  }
}
async function hire() {
  try {
    const m = await module();
    const worker = new Worker(__WORKER__, { type: "module" });
    worker.onmessage = ({ data }) => {
      const job = working.get(worker)!;
      working.delete(worker);
      idle.push(worker);
      if (data.error) job.fail(Error(data.error));
      else {
        const r = data.run as Run;
        job.done({ ...r, json: () => JSON.parse(r.out), text: (f) => decoder.decode(r.wrote[f]) });
      }
      pump();
    };
    worker.onerror = (e) => {
      e.preventDefault();
      working.get(worker)?.fail(Error(e.message || "An engine thread stopped."));
      working.delete(worker);
      made--;
      pump();
    };
    worker.postMessage({ module: m });
    idle.push(worker);
    pump();
  } catch (error) {
    made--;
    for (const job of queue.splice(0)) job.fail(error as Error);
  }
}

/** Runs one command: the arguments after `cargo xtask`, and the files it may read. `first` jumps the queue. */
export const command = (args: string[], files: Files = {}, first = true) =>
  new Promise<Answer>((done, fail) => {
    const job = { id: ++serial, args, files, done, fail };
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
      say.innerHTML = [...facts, `${took(ms)}`].map((f) => `<b>${f}</b>`).join("");
      if (line && args) line.textContent = `cargo xtask ${args.join(" ")}`;
    },
    failed(error: unknown) {
      console.error(error);
      node.dataset.engine = "failed";
      say.textContent = "The engine didn’t load. Reload the page to try again.";
    },
  };
}
let compiledYet = false;
export const took = (ms: number) => (ms < 10 ? `${Math.max(0.1, ms).toFixed(1)} ms` : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`);
export const count = (n: number, what: string) => `${fixed(n)} ${what}${n === 1 ? "" : "s"}`;
