/** Chapter 6: every documented run, repeated here and compared with the native program's output by hash. */
import { command, strip, type Files } from "./engine";
import { sha, whenSeen } from "./util";

declare const __RUNS__: string;
export interface Recorded {
  runs: { args: string[]; exit: number; bytes: number; sha256: string }[];
  files: Record<string, string>;
}
let asked: Promise<Recorded> | null = null;
export const recorded = () => (asked ??= fetch(__RUNS__).then((r) => (r.ok ? r.json() : Promise.reject(Error(`${r.status}`)))));
export const inputs = (all: Recorded, args: string[]): Files => Object.fromEntries(args.filter((a) => a in all.files).map((a) => [a, all.files[a]!]));

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const tiles = [...root.querySelectorAll<HTMLButtonElement>("[data-run]")];
  const bar = strip(root);
  const out = { same: $("[data-same]"), bytes: $("[data-bytes]"), line: $("[data-command]"), native: $("[data-native]"), mine: $("[data-mine]"), took: $("[data-took]") };
  const got = new Map<number, { hash: string; ms: number; code: number }>();
  let all: Recorded | null = null;
  let picked = 0;

  function show(i: number) {
    picked = i;
    for (const t of tiles) t.setAttribute("aria-pressed", String(+t.dataset.run! === i));
    const r = all?.runs[i], g = got.get(i);
    if (!r) return;
    out.line.textContent = `cargo xtask ${r.args.join(" ")}`;
    out.native.textContent = r.sha256;
    out.mine.textContent = g?.hash ?? "waiting for its turn";
    out.took.textContent = g ? `${r.bytes.toLocaleString("en-US")} bytes, exit ${g.code}, ${g.ms.toFixed(0)} ms here` : `${r.bytes.toLocaleString("en-US")} bytes`;
  }
  async function run() {
    root.dataset.wall = "busy";
    got.clear();
    for (const t of tiles) t.dataset.state = "wait";
    bar.busy("Repeating 77 runs");
    let same = 0, bytes = 0;
    const began = performance.now();
    try {
      all = await recorded();
      show(picked);
      await Promise.all(
        all.runs.map(async (r, i) => {
          const a = await command(r.args, inputs(all!, r.args), false);
          const hash = await sha(a.out);
          got.set(i, { hash, ms: a.ms, code: a.code });
          const ok = hash === r.sha256 && a.code === r.exit;
          tiles[i]!.dataset.state = ok ? "same" : "differs";
          if (ok) {
            same++;
            bytes += r.bytes;
          }
          out.same.textContent = String(same);
          out.bytes.textContent = `${(bytes / 1e6).toFixed(2)} MB`;
          if (i === picked) show(i);
        }),
      );
      root.dataset.wall = same === all.runs.length ? "same" : "differs";
      bar.done([`${same} of ${all.runs.length} identical`], performance.now() - began);
    } catch (error) {
      bar.failed(error);
    }
  }
  for (const t of tiles) t.addEventListener("click", () => show(+t.dataset.run!));
  $("[data-again]").addEventListener("click", () => {
    if (root.dataset.wall !== "busy") void run();
  });
  whenSeen(root, () => void run());
}
