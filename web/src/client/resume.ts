/** Chapter 6: stop a run after any event, carry on from the file it wrote, and compare the two reports. */
import { ARGS, FILE, cutter, describe, type View } from "./cut";
import { command, strip } from "./engine";
import { setRange, sha, whenSeen } from "./util";

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const bar = strip(root);
  const input = $<HTMLInputElement>('[data-range="cut"] input');
  const shown = input.closest("label")!.querySelector("output")!;
  const line = $<HTMLElement>(".cut-line");
  const chip = [...root.querySelectorAll<HTMLElement>(".tags .chip")].find((c) => / events$/.test(c.textContent ?? ""));
  const edit = $<HTMLButtonElement>("[data-tamper]");
  const out = { whole: $("[data-whole]"), file: $("[data-file]"), rest: $("[data-rest]"), say: $("[data-say]") };
  const label = edit.innerHTML;
  const resumeArgs = [...ARGS, "--resume", FILE];

  /** The marks along the run: one per event of the uncut run, as the engine counted them. */
  const marks = (total: number, done: number) => {
    if (line.childElementCount !== total) line.innerHTML = "<i></i>".repeat(total);
    [...line.children].forEach((c, i) => c.classList.toggle("done", i < done));
  };
  const tell = (short: string, long: string) => {
    shown.textContent = short;
    input.setAttribute("aria-valuetext", long);
  };

  const paint = (v: View) => {
    if (v.ref) {
      out.whole.textContent = v.ref.sha;
      // The slider's end is the uncut run's own count, whatever the page was built with.
      if (+input.max !== v.ref.total) {
        input.max = String(v.ref.total);
        if (+input.value > v.ref.total) input.value = String(v.ref.total);
        setRange(input, +input.value);
      }
      if (chip) chip.textContent = `${v.ref.total} events`;
    }
    root.dataset.cut = v.phase === "resumed" ? (v.same ? "same" : "differs") : v.phase === "edited" ? (v.refused ? "refused" : "differs") : v.phase;
    edit.disabled = v.phase === "queued" || v.phase === "failed";
    if (v.phase === "queued") {
      bar.busy(v.ref ? "Stopping and saving" : "Running the whole run first");
      tell(`After event ${v.asked}`, `Stop after event ${v.asked}: saving the file`);
      out.file.textContent = v.ref ? `Stopping after event ${v.asked}…` : "Waiting for the uncut run…";
      out.rest.textContent = "…";
      out.say.textContent = `Stopping after event ${v.asked}…`;
      edit.innerHTML = label;
      edit.dataset.mode = "edit";
      return;
    }
    if (v.phase === "failed") {
      bar.failed(Error(v.error));
      tell(`After event ${v.asked}`, `Stop after event ${v.asked}: it didn't work`);
      out.file.textContent = "No file";
      out.rest.textContent = "…";
      out.say.textContent = `${v.error}. Move the slider to try again.`;
      return;
    }
    const p = v.progress, words = describe(p);
    marks(p.total, p.done);
    tell(words.short, words.long);
    out.file.textContent = `${(v.fileBytes / 1024).toFixed(1)} KB: ${p.status === "completed" ? `all ${p.total} events done` : `${p.done} of ${p.total} events done, ${p.remaining} to go`} · ${p.queued} queued in the file`;
    if (v.phase === "resumed") {
      out.rest.textContent = v.rest;
      out.say.textContent = !v.same
        ? "The reports differ."
        : p.status === "completed"
          ? "It had already finished. Resumed, the finished file gives the same report, byte for byte."
          : "The two reports are identical, byte for byte.";
      edit.innerHTML = label;
      edit.dataset.mode = "edit";
      bar.done(["Stopped, saved, resumed", v.same ? "identical" : "different"], v.ms, resumeArgs);
    } else {
      out.rest.textContent = v.said;
      const where = v.byte.toLocaleString("en-US");
      out.say.textContent = v.refused ? `One bit changed at byte ${where}, and the engine won’t load the file. The saved original is untouched.` : `The file loaded with a bit changed at byte ${where}.`;
      // The original is kept, so the next press resumes it cleanly.
      edit.textContent = "Resume the untouched file";
      edit.dataset.mode = "restore";
      bar.done([v.refused ? "Refused" : "Loaded", `exit ${v.code}`], v.ms, resumeArgs);
    }
  };

  const cut = cutter(command, sha, paint);
  const ask = () => {
    setRange(input, +input.value);
    cut.select(+input.value);
  };
  input.addEventListener("input", ask);
  edit.addEventListener("click", () => void (edit.dataset.mode === "restore" ? cut.restore() : cut.edit()));
  edit.disabled = true;
  whenSeen(root, ask);
}
