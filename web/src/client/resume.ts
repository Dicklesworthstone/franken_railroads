/** Chapter 6: stop a run after any event, carry on from the file it wrote, and compare the two reports. */
import { command, newest, strip } from "./engine";
import { setRange, sha, whenSeen } from "./util";

const ARGS = ["run-physical", "--card", "shortline-mini/v1", "--seed", "42"];

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const bar = strip(root);
  const input = $<HTMLInputElement>('[data-range="cut"] input');
  const cells = [...root.querySelectorAll<HTMLElement>(".cut-line i")];
  const tamper = $<HTMLButtonElement>("[data-tamper]");
  const out = { whole: $("[data-whole]"), file: $("[data-file]"), rest: $("[data-rest]"), say: $("[data-say]") };
  let whole = "";
  let file: Uint8Array | null = null;

  const run = newest(async (at: number) => {
    bar.busy();
    try {
      let ms = 0;
      if (!whole) {
        const a = await command(ARGS);
        whole = await sha(a.out);
        out.whole.textContent = whole;
      }
      const cut = await command([...ARGS, "--max-events", String(at), "--checkpoint", "run.frr"]);
      file = cut.wrote["run.frr"] ?? null;
      if (!file) throw Error(cut.err);
      const rest = await command([...ARGS, "--resume", "run.frr"], { "run.frr": file });
      ms += cut.ms + rest.ms;
      const hash = await sha(rest.out);
      out.file.textContent = `${(file.length / 1024).toFixed(1)} KB, ${at} ${at === 1 ? "event" : "events"} done, ${Math.max(0, cells.length - at)} to go`;
      out.rest.textContent = hash;
      const same = hash === whole && !rest.code;
      root.dataset.cut = same ? "same" : "differs";
      out.say.textContent = same ? "The two reports are identical, byte for byte." : "The reports differ.";
      bar.done(["Stopped, saved, resumed", same ? "identical" : "different"], ms, [...ARGS, "--resume", "run.frr"]);
    } catch (error) {
      bar.failed(error);
    }
  });
  const move = () => {
    const at = +input.value;
    setRange(input, at);
    const words = `After event ${at}`;
    input.setAttribute("aria-valuetext", words);
    input.closest("label")!.querySelector("output")!.textContent = words;
    cells.forEach((c, i) => c.classList.toggle("done", i < at));
  };
  input.addEventListener("input", () => {
    move();
    void run(+input.value);
  });
  tamper.addEventListener("click", async () => {
    if (!file) return;
    // One bit, somewhere in the file.
    const at = Math.floor(Math.random() * file.length), bad = file.slice();
    bad[at]! ^= 1 << Math.floor(Math.random() * 8);
    bar.busy();
    try {
      const a = await command([...ARGS, "--resume", "run.frr"], { "run.frr": bad });
      root.dataset.cut = a.code ? "refused" : "differs";
      out.rest.textContent = a.code ? a.err.trim().replace(/^run-physical: /, "") : await sha(a.out);
      out.say.textContent = a.code ? `One bit changed at byte ${at.toLocaleString("en-US")}, and the engine won’t load the file.` : `The file loaded with a bit changed at byte ${at.toLocaleString("en-US")}.`;
      bar.done([a.code ? "Refused" : "Loaded", `exit ${a.code}`], a.ms, [...ARGS, "--resume", "run.frr"]);
    } catch (error) {
      bar.failed(error);
    }
  });
  move();
  whenSeen(root, () => void run(+input.value));
}
