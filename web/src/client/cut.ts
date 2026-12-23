/**
 * Chapter 6's checkpoint figure, without the page: stop the whole run after a budget of events, save it, resume
 * it, and say how far the saved file actually got. Every number comes from the engine's own reports, checked
 * against the uncut run; nothing is taken from the slider or the template.
 *
 * - The whole run's executed count is the total. A cut's executed count is what it did. What is left is the total
 *   minus that. The cut's queue depth (`pending`) is reported as a measure of its own: for this replay it happens
 *   to equal what is left, which needn't hold for every world.
 * - A budget is an upper bound: past the end, a cut reports the completed run.
 * - Each selection has its own identity. A result is drawn only while its selection is still the newest, so a
 *   late answer never paints over a newer one, and the file shown is always the one made for the selection shown.
 */
import type { Files } from "./wasi";

export const ARGS = ["run-physical", "--card", "shortline-mini/v1", "--seed", "42"];
export const FILE = "run.frr";

export interface Ran {
  out: string;
  err: string;
  code: number;
  ms: number;
  wrote?: Record<string, Uint8Array>;
}
export type Engine = (args: string[], files?: Files) => Promise<Ran>;

/** The uncut run: how many events it executes, and what its report hashes to. */
export interface Reference {
  total: number;
  sha: string;
  bytes: number;
  identity: string;
}
/** How far one cut got. */
export interface Progress {
  status: "paused" | "completed";
  asked: number;
  done: number;
  total: number;
  remaining: number;
  queued: number;
  checkpoint: string;
}

/** A report that can't be what the engine says it is: the figure shows none of it. */
export class Mismatch extends Error {}

const report = (code: number, out: string, what: string) => {
  if (code) throw new Mismatch(`${what} exited with ${code}`);
  try {
    return JSON.parse(out);
  } catch {
    throw new Mismatch(`${what} didn't print a report`);
  }
};
/** Which run a report is of: a cut must be of the same scenario as the whole run it is compared with. */
const identity = (j: any) => [j.schema, j.card, j.seed, j.input_digest, j.topology_digest].map(String).join("|");
const count = (v: unknown) => Number.isInteger(v) && (v as number) >= 0;

export function readReference(code: number, out: string, sha: string): Reference {
  const j = report(code, out, "The whole run");
  if (j.status !== "completed" || j.pending !== 0 || !count(j.events)) throw new Mismatch("The whole run didn't complete");
  return { total: j.events, sha, bytes: out.length, identity: identity(j) };
}

export function readCut(ref: Reference, asked: number, code: number, out: string, file: Uint8Array | undefined): Progress {
  const j = report(code, out, "The stopped run");
  if (identity(j) !== ref.identity) throw new Mismatch("The stopped run is of a different scenario");
  const done = j.events, queued = j.pending;
  if (!count(done) || !count(queued)) throw new Mismatch("The stopped run didn't say how far it got");
  if (done > asked) throw new Mismatch(`The stopped run claims ${done} events on a budget of ${asked}`);
  if (done > ref.total) throw new Mismatch(`The stopped run claims ${done} events of ${ref.total}`);
  if (j.status === "completed") {
    if (done !== ref.total || queued !== 0) throw new Mismatch(`The stopped run claims to be complete after ${done} of ${ref.total} events`);
  } else if (j.status === "paused") {
    // Paused means the budget ran out first, so it did exactly that many.
    if (done !== asked || done >= ref.total) throw new Mismatch(`The stopped run claims to have paused after ${done} events on a budget of ${asked}`);
  } else throw new Mismatch(`The stopped run reports an unknown status, ${JSON.stringify(j.status)}`);
  if (!file?.length) throw new Mismatch("The stopped run didn't write its file");
  return { status: j.status, asked, done, total: ref.total, remaining: ref.total - done, queued, checkpoint: String(j.checkpoint_digest) };
}

export type View =
  /** A selection waiting for its file: for the uncut run first, if that hasn't loaded. */
  | { phase: "queued"; asked: number; ref: Reference | null }
  /** The file for this selection, resumed, and the resumed report compared with the uncut one. */
  | { phase: "resumed"; asked: number; ref: Reference; progress: Progress; fileBytes: number; rest: string; same: boolean; ms: number }
  /** A copy of the file with one bit flipped, handed to the engine. The original is kept. */
  | { phase: "edited"; asked: number; ref: Reference; progress: Progress; fileBytes: number; byte: number; code: number; refused: boolean; said: string; ms: number }
  | { phase: "failed"; asked: number; ref: Reference | null; error: string };

export interface Cutter {
  select(asked: number): number;
  /** Flips one bit of a copy of the current file and resumes it. */
  edit(): Promise<void>;
  /** Resumes the untouched file again, after an edit. */
  restore(): Promise<void>;
  readonly ref: Reference | null;
  /** The file made for the newest selection, once it exists. */
  readonly file: Uint8Array | null;
  readonly generation: number;
}

export function cutter(engine: Engine, sha: (s: string | Uint8Array) => Promise<string>, paint: (v: View, generation: number) => void, random: () => number = Math.random): Cutter {
  let ref: Reference | null = null;
  let current = 0;
  let saved: { gen: number; asked: number; bytes: Uint8Array; progress: Progress } | null = null;
  let want: { gen: number; asked: number } | null = null;
  let busy = false;
  const fresh = (gen: number) => gen === current;
  const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

  const resume = async (gen: number, asked: number, bytes: Uint8Array, progress: Progress, ms0: number) => {
    const rest = await engine([...ARGS, "--resume", FILE], { [FILE]: bytes });
    const hash = await sha(rest.out);
    if (!fresh(gen) || !ref) return;
    paint({ phase: "resumed", asked, ref, progress, fileBytes: bytes.length, rest: hash, same: !rest.code && hash === ref.sha, ms: ms0 + rest.ms }, gen);
  };

  const work = async (gen: number, asked: number) => {
    try {
      if (!ref) {
        const whole = await engine(ARGS);
        ref = readReference(whole.code, whole.out, await sha(whole.out));
      }
      if (!fresh(gen)) return;
      const cut = await engine([...ARGS, "--max-events", String(asked), "--checkpoint", FILE]);
      if (!fresh(gen)) return;
      const bytes = cut.wrote?.[FILE];
      const progress = readCut(ref, asked, cut.code, cut.out, bytes);
      saved = { gen, asked, bytes: bytes!, progress };
      await resume(gen, asked, bytes!, progress, cut.ms);
    } catch (e) {
      if (fresh(gen)) paint({ phase: "failed", asked, ref, error: message(e) }, gen);
    }
  };

  const pump = async () => {
    if (busy) return;
    busy = true;
    try {
      while (want) {
        const { gen, asked } = want;
        want = null;
        // A selection overtaken while it waited is never run.
        if (fresh(gen)) await work(gen, asked);
      }
    } finally {
      busy = false;
    }
  };

  return {
    select(asked: number) {
      const gen = ++current;
      saved = null;
      want = { gen, asked };
      paint({ phase: "queued", asked, ref }, gen);
      void pump();
      return gen;
    },
    async edit() {
      const s = saved;
      if (!s || !fresh(s.gen) || !ref) return;
      const gen = s.gen, bad = s.bytes.slice(), byte = Math.floor(random() * bad.length);
      bad[byte]! ^= 1 << Math.floor(random() * 8);
      try {
        const a = await engine([...ARGS, "--resume", FILE], { [FILE]: bad });
        const said = a.code ? a.err.trim().replace(/^run-physical: /, "") : await sha(a.out);
        if (fresh(gen)) paint({ phase: "edited", asked: s.asked, ref, progress: s.progress, fileBytes: bad.length, byte, code: a.code, refused: a.code !== 0, said, ms: a.ms }, gen);
      } catch (e) {
        if (fresh(gen)) paint({ phase: "failed", asked: s.asked, ref, error: message(e) }, gen);
      }
    },
    async restore() {
      const s = saved;
      if (!s || !fresh(s.gen)) return;
      try {
        await resume(s.gen, s.asked, s.bytes, s.progress, 0);
      } catch (e) {
        if (fresh(s.gen)) paint({ phase: "failed", asked: s.asked, ref, error: message(e) }, s.gen);
      }
    },
    get ref() {
      return ref;
    },
    get file() {
      return saved && fresh(saved.gen) ? saved.bytes : null;
    },
    get generation() {
      return current;
    },
  };
}

/** Words for a cut, for the page and for assistive technology alike. */
export function describe(p: Progress) {
  return p.status === "completed"
    ? { short: `All ${p.total} events`, long: `Ran to the end: all ${p.total} events done, nothing left to run` }
    : { short: `After event ${p.done}`, long: `Stopped after ${p.done} of ${p.total} events, ${p.remaining} to go` };
}
