/** The editor and comparison wall share a verified load, including the first retry. */
import { attempts, identify, replay, sharedRecording, validate, type Observation, type Recording } from "../proof-record";
import { command, strip } from "./engine";
import { whenSeen } from "./util";

declare const __RUNS__: string, __RUNS_SHA__: string;
declare const __WASM__: string, __WASM_SHA__: string, __WASM_SIZE__: number, __WORKER__: string;
export const recordings = sharedRecording(async () => {
  const response = await fetch(__RUNS__, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw Error(`Recording unavailable (HTTP ${response.status}).`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  if ((await identify(bytes)).sha256 !== __RUNS_SHA__) throw Error("The recording belongs to a different build.");
  const proof: Recording = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  await validate(proof, { sha256: __WASM_SHA__, bytes: __WASM_SIZE__ });
  return proof;
});
export const describe = (error: unknown) => error instanceof Error ? error.message : String(error);
const count = (n: number) => n.toLocaleString("en-US");

export default function mount(root: HTMLElement) {
  const $ = (s: string) => root.querySelector<HTMLElement>(s)!;
  // The visual grouping is by command, the recording is in source order.
  const visual = [...root.querySelectorAll<HTMLButtonElement>("[data-run]")];
  const tiles = [...visual].sort((a, b) => Number(a.dataset.run) - Number(b.dataset.run));
  const bar = strip(root);
  const out = { same: $("[data-same]"), bytes: $("[data-bytes]"), line: $("[data-command]"),
    native: $("[data-native]"), mine: $("[data-mine]"), took: $("[data-took]"),
    basis: $("[data-basis]"), detail: $("[data-detail]"), failed: $("[data-failed]"), left: $("[data-left]") };
  const inspect = $("[data-inspect]");
  const got = new Map<number, Observation>();
  const sequence = attempts();
  let all: Recording | undefined;
  let picked = 0;
  $("[data-ran]").setAttribute("role", "status");
  $("[data-assets]").textContent = [__RUNS__, __RUNS_SHA__, __WASM__, __WASM_SHA__, __WORKER__].join("\n");

  function show(i: number) {
    picked = i;
    for (const [j, t] of tiles.entries()) {
      t.setAttribute("aria-pressed", String(j === i));
      t.tabIndex = j === i ? 0 : -1;
    }
    const r = all?.runs[i], g = got.get(i);
    const pending = root.dataset.wall === "busy" ? "Waiting for this run" : "Not run";
    out.mine.textContent = g?.actual?.sha256 ?? pending;
    out.took.textContent = "";
    out.detail.textContent = "";
    if (!r || !all) {
      out.line.textContent = out.basis.textContent = out.native.textContent = "Recording unavailable";
      return;
    }
    const e = all.occurrences.find(e => e.id === r.source);
    const source = e ? `README.md line ${e.line} · ${e.id}` : "Supplemental example";
    out.basis.textContent = `${source} · ${r.kind === "transformed" ? "Output flags removed" : r.kind === "exact" ? "Full command" : r.id}`;
    out.line.textContent = `cargo xtask ${r.args.join(" ")}`;
    out.native.textContent = r.sha256;
    const a = g?.actual;
    const result = a ? `Browser exit ${a.exit} · ${count(a.bytes)} stdout bytes · ${g!.ms!.toFixed(1)} ms` : pending;
    const status = g?.blocked ? `Waiting for a verified checkpoint from ${g.blocked}`
      : g?.mismatch ? `Difference in ${g.mismatch}` : a ? "Matched" : "";
    out.took.textContent = [status, `Native exit ${r.exit} · ${count(r.bytes)} stdout bytes`, result].filter(Boolean).join(" · ");
    const channels = [
      ...(e ? [`Original · ${e.example}`] : []),
      ...(r.kind === "transformed" ? [`Files excluded · ${e!.outputs.join(", ")}`] : []),
      ...(r.previous ? [`Resumes the checked output of ${r.previous}`] : []),
      `Arguments · ${r.command.bytes} bytes · ${r.command.sha256}`,
      ...Object.entries(r.reads).map(([path, fp]) => `Input ${path} · ${fp.bytes} bytes · ${fp.sha256}`),
    ];
    for (const [path, fp] of [["stderr", r.stderr], ...Object.entries(r.written)] as const) {
      const seen = path === "stderr" ? a?.stderr : a?.written[path];
      channels.push(`Native ${path} · ${fp.bytes} bytes · ${fp.sha256}`,
        `Browser ${path} · ${seen ? `${seen.bytes} bytes · ${seen.sha256}` : a ? "Missing" : pending}`);
    }
    out.detail.textContent = channels.join("\n");
  }

  function state(i: number, label: string, value: string) {
    const tile = tiles[i]!;
    tile.dataset.state = value;
    tile.setAttribute("aria-label", `${tile.title} · ${label}`);
  }

  const retry = () => { void run(); };
  async function run() {
    recordings.forget(retry);
    const attempt = sequence.begin();
    root.dataset.attempt = String(attempt.id);
    root.dataset.wall = "busy";
    got.clear();
    inspect.hidden = true;
    let same = 0, bytes = 0, failed = 0;
    function totals() {
      out.same.textContent = String(same);
      out.failed.textContent = String(failed);
      out.left.textContent = String(tiles.length - same - failed);
      out.bytes.textContent = `${(bytes / 1e6).toFixed(2)} MB`;
    }
    totals();
    for (const i of tiles.keys()) state(i, "Waiting", "wait");
    show(picked);
    bar.busy(`Comparing ${tiles.length} runs`);
    const began = performance.now();
    try {
      const proof = await recordings.read();
      if (!attempt.active()) return;
      if (proof.runs.length !== tiles.length || proof.runs.some((r, i) =>
          Number(tiles[i]!.dataset.run) !== i || tiles[i]!.dataset.case !== r.id)) {
        throw Error("The page and recording list different examples.");
      }
      all = proof;
      show(picked);
      await replay(proof, (args, files) => command(args, files, false, {
        cancelled: () => !attempt.active(), replyMs: 15_000, verifyPair: true,
      }), attempt.active, (i, observation) => {
        got.set(i, observation);
        if (observation.blocked) state(i, "Checkpoint unavailable", "blocked");
        else if (observation.mismatch) {
          state(i, "Failed", "differs");
          failed++;
          inspect.hidden = false;
        } else {
          state(i, "Matched", "same");
          same++;
          const r = proof.runs[i]!;
          bytes += r.bytes + r.stderr.bytes + Object.values(r.written).reduce((n, f) => n + f.bytes, 0);
        }
        totals();
        if (i === picked) show(i);
      });
      if (!attempt.active()) return;
      root.dataset.wall = same === tiles.length ? "same" : "differs";
      const facts = [`${same} of ${tiles.length} matched`];
      if (failed) facts.push(`${failed} failed`, `${tiles.length - same - failed} unexecuted`);
      bar.done(facts, performance.now() - began);
    } catch (error) {
      if (!attempt.active()) return;
      root.dataset.wall = "failed";
      recordings.retryWith(retry);
      bar.failed(error, `${describe(error)} Choose “Run comparisons” to retry.`);
    } finally {
      if (attempt.active()) {
        attempt.end();
        for (const i of tiles.keys()) if (!got.has(i)) state(i, "Not run", "blocked");
        show(picked);
      }
    }
  }
  for (const [i, tile] of visual.entries()) {
    tile.addEventListener("click", () => show(Number(tile.dataset.run)));
    tile.addEventListener("keydown", event => {
      const next: Record<string, number> = {
        ArrowLeft: i - 1, ArrowRight: i + 1, ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: visual.length - 1,
      };
      if (!Object.hasOwn(next, event.key)) return;
      event.preventDefault();
      const target = visual[(next[event.key]! + visual.length) % visual.length]!;
      show(Number(target.dataset.run));
      target.focus();
    });
  }
  inspect.addEventListener("click", () => {
    const i = tiles.findIndex((_, i) => got.get(i)?.mismatch);
    if (i >= 0) {
      show(i);
      out.line.focus();
    }
  });
  $("[data-again]").addEventListener("click", () => {
    retry();
    recordings.retryPeers();
  });
  whenSeen(root, () => { if (!root.dataset.attempt) retry(); });
}
