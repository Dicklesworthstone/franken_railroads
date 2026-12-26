/** The playground: edit a documented scenario, run it, and list the results that moved. */
import type { Preset } from "../play";
import { command, strip } from "./engine";
import { attempts, difference, disposition, identify, inputSet, measure, tokens, type Recording } from "../proof-record";
import { describe, recordings } from "./parity";
import { embedded } from "./util";

type Leaf = [path: string, value: string];
/** Every number and word in a report, by path. Hashes and hashed ids are left out: they move whenever anything does. */
export function leaves(value: unknown, path = "", into: Leaf[] = []): Leaf[] {
  if (Array.isArray(value)) value.forEach((v, i) => leaves(v, `${path}[${i}]`, into));
  else if (value && typeof value === "object") for (const [k, v] of Object.entries(value)) leaves(v, path ? `${path}.${k}` : k, into);
  else if (!/^[0-9a-f]{32,64}$/.test(String(value)) && !(typeof value === "number" && Math.abs(value) > Number.MAX_SAFE_INTEGER)) into.push([path, String(value)]);
  return into;
}
const escape = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const group = (n: number, places = 0) => n.toLocaleString("en-US", { minimumFractionDigits: places, maximumFractionDigits: places });

/** A value in the unit its name gives: milliseconds as a clock, cents as dollars, milliliters as liters. */
function read(path: string, value: string): string {
  if (!/^-?(0|[1-9]\d*)$/.test(value)) return value;
  const n = Number(value), sign = n < 0 ? "−" : "", size = Math.abs(n);
  if (/(_ms|\.t|_at|\.from|\.to)$/.test(path) && size >= 1000) {
    const h = Math.floor(size / 3_600_000), rest = `${String(Math.floor(size / 60_000) % 60).padStart(h ? 2 : 1, "0")}:${String(Math.floor(size / 1000) % 60).padStart(2, "0")}.${String(size % 1000).padStart(3, "0")}`;
    return `${sign}${h ? `${h}:` : ""}${rest}`;
  }
  if (/cents$/.test(path)) return `${sign}$${group(size / 100, 2)}`;
  if (/_ml$/.test(path)) return `${sign}${group(size / 1000, 3)} L`;
  return size >= 1000 ? `${sign}${group(size)}` : value;
}
/** The words that differ between two versions of a file, widened to whole numbers and names. */
function edited(was: string, is: string): [name: string, was: string, is: string] | null {
  if (was === is) return null;
  let a = 0;
  while (was[a] === is[a]) a++;
  let z = 0;
  while (z < Math.min(was.length, is.length) - a && was[was.length - 1 - z] === is[is.length - 1 - z]) z++;
  while (a && !/[{}[\],\n]/.test(was[a - 1]!)) a--;
  while (z && !/[{}[\],\n]/.test(was[was.length - z]!)) z--;
  const cut = (s: string) => s.slice(a, s.length - z).trim().replace(/\s+/g, " ");
  const short = (s: string) => (s.length > 90 ? `${s.slice(0, 88)}…` : s);
  const [from, to] = [cut(was), cut(is)], field = /^"(\w+)"\s*:\s*(.+)$/, [f, g] = [field.exec(from), field.exec(to)];
  return f && g && f[1] === g[1] ? [f[1]!, f[2]!, g[2]!] : ["", short(from), short(to)];
}

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const presets = embedded<Preset[]>(root);
  const area = $<HTMLTextAreaElement>("textarea");
  const tries = $<HTMLElement>("[data-tries]"), moved = $<HTMLElement>("[data-moved]"), verdict = $<HTMLElement>("[data-verdict]"), full = $<HTMLElement>("[data-out]");
  const bar = strip(root);
  const before = new Map<string, Leaf[]>();
  const sequence = attempts();
  const lamp = $<HTMLElement>("[data-engine]");
  const say = $<HTMLElement>("[data-ran]");
  say.setAttribute("role", "status");
  let all: Recording | undefined;
  let now = presets[0]!;
  const original = () => all!.files[now.file]!;

  function clear(state: string, message: string) {
    root.dataset.play = state;
    verdict.textContent = message;
    moved.replaceChildren();
    full.textContent = "";
    lamp.dataset.engine = "idle";
    say.textContent = message;
  }

  const retry = () => { void run(); };
  // Capture every choice at dispatch time. An older baseline can never fill
  // a newer preset's cache or overwrite edits typed while it was running.
  async function run(asWritten = false) {
    recordings.forget(retry);
    const attempt = sequence.begin();
    root.dataset.attempt = String(attempt.id);
    const p = now, text = area.value;
    $("[data-line]").textContent = `cargo xtask ${p.args}`;
    clear("busy", all ? "Checking scenario" : "Loading scenarios");
    try {
      if (!all) {
        area.disabled = true;
        const proof = await recordings.read();
        if (!attempt.active()) return;
        all = proof;
        area.disabled = false;
        open(p, asWritten);
        return;
      }
      try {
        JSON.parse(text);
      } catch (error) {
        clear("bad", "That isn’t valid JSON yet");
        moved.textContent = describe(error);
        return;
      }
      bar.busy();
      const args = p.args.split(" ");
      const row = all.runs.find(r => r.kind === "exact" && tokens(r.args) === tokens(args) && r.inputs.includes(p.file));
      if (!row) throw Error("No recorded baseline for this file.");
      const inputs = inputSet(all, row);
      const options = { cancelled: () => !attempt.active(), replyMs: 15_000, verifyPair: true };
      const same = text === all.files[p.file];
      let was = before.get(p.id);
      let baseline;
      if (!was || same) {
        baseline = await command(args, inputs, true, options);
        if (!attempt.active()) return;
        const reason = disposition(row, baseline) ?? difference(row, await measure(baseline, identify));
        if (!attempt.active()) return;
        if (reason) throw Error(`Native baseline differs in ${reason}.`);
        was = leaves(JSON.parse(baseline.out));
        before.set(p.id, was);
      }
      const a = same ? baseline! : await command(args, { ...inputs, [p.file]: text }, true, options);
      if (!attempt.active()) return;
      let report: unknown = null;
      try {
        report = JSON.parse(a.out);
      } catch {
        if (a.code === 0 || !a.err.trim()) throw Error("The engine returned an incomplete report.");
      }
      if (a.code < 0 || a.code > 125) throw Error(`The command stopped with exit ${a.code}.`);
      full.textContent = report ? JSON.stringify(report, null, 2) : a.err.trim();
      root.dataset.play = a.code ? "refused" : "done";
      if (!report) {
        verdict.textContent = "The engine refused it";
        moved.innerHTML = `<p class="refusal-text">${escape(a.err.trim())}</p>`;
      } else {
        const is = leaves(report), old = new Map(was), fresh = new Map(is);
        const changes = [
          ...is.filter(([k, v]) => old.get(k) !== v).map(([k, v]) => [k, old.get(k) ?? "", v]),
          ...was.filter(([k]) => !fresh.has(k)).map(([k, v]) => [k, v, ""]),
        ] as [string, string, string][];
        verdict.textContent = same || !changes.length ? `${is.length.toLocaleString("en-US")} results` : `${changes.length.toLocaleString("en-US")} of ${Math.max(is.length, was.length).toLocaleString("en-US")} results moved`;
        // Results that moved together are one row: eight cars on a late train say it once.
        const rows = new Map<string, { path: string; was: string; is: string; more: number }>();
        for (const [path, x, y] of changes.length ? changes : is.map(([k, v]) => [k, "", v] as [string, string, string])) {
          const [from, to] = [x && read(path, x), y && read(path, y)];
          const same = changes.length ? `${from}>${to}` : path;
          const row = rows.get(same);
          if (row) row.more++;
          else rows.set(same, { path, was: from, is: to, more: 0 });
        }
        const list = [...rows.values()], edit = edited(all.files[p.file]!, text);
        moved.innerHTML = `${edit ? `<p class="edit"><small>You changed${edit[0] ? ` <code>${escape(edit[0])}</code>` : ""}</small><s>${escape(edit[1])}</s><b>${escape(edit[2])}</b></p>` : ""}<ul>${list.slice(0, 60).map((r) => `<li><code>${escape(r.path)}${r.more ? `<i>and ${r.more} more</i>` : ""}</code><span>${r.was ? `<s>${escape(r.was)}</s>` : ""}${r.is ? `<b>${escape(r.is)}</b>` : "<em>gone</em>"}</span></li>`).join("")}</ul>${list.length > 60 ? `<p class="quiet">The first 60 are listed. The full output has the rest.</p>` : ""}`;
        moved.scrollTop = 0;
      }
      const label = same ? `Native match · exit ${a.code}` : a.code ? `Edited · exit ${a.code}` : "Edited · accepted";
      const bytes = new TextEncoder().encode(a.out).length;
      bar.done([label, `${group(bytes)} stdout bytes`], a.ms, args);
    } catch (error) {
      if (!attempt.active()) return;
      clear("failed", "Run unavailable");
      recordings.retryWith(retry);
      bar.failed(error, `${describe(error)} Press Run to retry.`);
    } finally {
      attempt.end();
    }
  }
  /** How far down a character sits once long lines have wrapped, measured on a hidden copy. */
  function depth(at: number) {
    const copy = document.createElement("div"), style = getComputedStyle(area);
    copy.style.cssText = `position:absolute;visibility:hidden;white-space:pre-wrap;overflow-wrap:anywhere;box-sizing:border-box;width:${area.clientWidth}px;padding:${style.padding};font:${style.font}`;
    copy.textContent = area.value.slice(0, at);
    root.append(copy);
    const down = copy.offsetHeight;
    copy.remove();
    return down;
  }
  /** Opens a scenario with its first change already made, so there is something to see. */
  function open(p: Preset, asWritten = false) {
    now = p;
    for (const b of root.querySelectorAll<HTMLElement>("[data-preset]")) b.setAttribute("aria-pressed", String(b.dataset.preset === p.id));
    $("[data-file]").textContent = p.file.split("/").at(-1)!;
    if (!all) return void run(asWritten);
    area.value = original();
    area.scrollTop = area.scrollLeft = 0;
    tries.replaceChildren(
      ...p.tries.map(([label, find, to]) => {
        const b = document.createElement("button");
        b.type = "button";
        b.textContent = label;
        b.setAttribute("aria-pressed", "false");
        b.addEventListener("click", () => {
          const on = b.getAttribute("aria-pressed") !== "true";
          for (const x of tries.children) x.setAttribute("aria-pressed", String(x === b && on));
          area.value = on ? original().replace(find, () => to) : original();
          // Selects the words that changed and brings their line into view.
          const at = original().indexOf(find);
          if (on) area.setSelectionRange(at, at + to.length);
          area.scrollTop = Math.max(0, depth(at) - area.clientHeight * 0.4);
          void run();
        });
        return b;
      }),
    );
    const first = tries.firstElementChild as HTMLButtonElement | null;
    if (first && !asWritten) first.click();
    else void run();
  }
  for (const b of root.querySelectorAll<HTMLElement>("[data-preset]")) {
    b.addEventListener("click", () => open(presets.find(p => p.id === b.dataset.preset)!));
  }
  function submit() {
    retry();
    recordings.retryPeers();
  }
  $("[data-run]").addEventListener("click", submit);
  $("[data-reset]").addEventListener("click", () => open(now, true));
  area.addEventListener("input", () => {
    sequence.cancel();
    recordings.forget(retry);
    clear("editing", "Edited · press Run to compare");
    for (const x of tries.children) x.setAttribute("aria-pressed", "false");
  });
  area.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      submit();
    }
  });
  open(now);
}
