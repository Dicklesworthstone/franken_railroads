/** Chapter 2: the meet with one thing broken. Every break is run on arrival, and again when picked. */
import { strip } from "./engine";
import { PLAN, attempt, cards, job, type Cards, type Levers, type Trial } from "./plan";

const BREAK: Record<string, { levers?: Partial<Levers>; edit?: (c: Cards) => void }> = {
  expired: { edit: (c) => (c.crew.roster.employees[1].certificates[0].valid.end = -3_600_000) },
  tall: {
    edit: (c) => {
      for (const p of c.equipment.loaded_car.loaded_outline_mm) if (p[1] > 4000) p[1] = 5300;
    },
  },
  slow: { levers: { notch: 1, grade: 20 } },
  steep: { levers: { grade: 30 } },
  dry: {
    edit: (c) => {
      for (const t of c.fuel.tanks) t.opening_ml = Math.min(t.opening_ml, 20_000);
    },
  },
  fast: { levers: { limit: 60 } },
  gangs: { edit: (c) => (c.work = { possessions: [job(1, 300_000), job(2, 300_000)] }) },
  twice: { edit: (c) => c.freight.west.cars.push(1) },
  rest: { edit: (c) => (c.crew.roster.employees[0].rest_windows = []) },
  heavy: { edit: (c) => (c.equipment.route.rating.car_rows[0].max_axle_kg = 20_000) },
  stranger: { edit: (c) => (c.crew.roster.employees[3].territories = []) },
  engine: {
    edit: (c) => {
      for (const u of c.power.units) if (u.terminal === "east") u.serviceable = false;
    },
  },
};

const escape = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");

export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const buttons = [...root.querySelectorAll<HTMLButtonElement>("[data-break]")];
  const gates = [...root.querySelectorAll<HTMLElement>("[data-gate]")];
  const message = $("[data-message]");
  const bar = strip(root);
  let picked = buttons[0]!.dataset.break!;
  const seen = new Map<string, Trial>();

  const run = async (id: string) => {
    const { levers, edit } = BREAK[id]!;
    const c = cards({ ...PLAN, ...levers });
    edit?.(c);
    const trial = await attempt(c, PLAN.seed);
    seen.set(id, trial);
    buttons.find((b) => b.dataset.break === id)!.dataset.lamp = trial.refusal ? "stop" : "go";
    return trial;
  };
  function show(id: string) {
    picked = id;
    for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.break === id));
    $("[data-change-text]").textContent = buttons.find((b) => b.dataset.break === id)!.dataset.change!;
    const t = seen.get(id);
    if (!t) return;
    const at = gates.findIndex((g) => g.dataset.gate === t.refusal?.gate);
    for (const [i, g] of gates.entries()) g.className = at < 0 || i < at ? "pass" : i === at ? "stop" : "never";
    if (!t.refusal) {
      $("[data-say]").textContent = "This one runs.";
      message.textContent = "";
      return;
    }
    const { say, short, key } = t.refusal;
    $("[data-say]").innerHTML = `<b>${escape(short)}.</b> ${escape(say)}`;
    const text = t.answer.err.trim(), k = text.indexOf(key);
    message.innerHTML = k < 0 ? escape(text) : `${escape(text.slice(0, k))}<mark>${escape(key)}</mark>${escape(text.slice(k + key.length))}`;
    // The reason can sit deep in a long message, so bring it into view inside its box.
    const mark = message.querySelector<HTMLElement>("mark");
    message.scrollTop = mark ? Math.max(0, mark.offsetTop - 62) : 0;
  }
  for (const b of buttons)
    b.addEventListener("click", async () => {
      const id = b.dataset.break!;
      show(id);
      bar.busy();
      try {
        const t = await run(id);
        if (picked === id) {
          show(id);
          bar.done([t.refusal ? "Refused" : "Accepted", `exit ${t.answer.code}`], t.answer.ms, t.args);
        }
      } catch (error) {
        bar.failed(error);
      }
    });

  bar.busy("Trying all twelve");
  Promise.all(buttons.map((b) => run(b.dataset.break!))).then(
    (all) => {
      show(picked);
      bar.done([`${all.filter((t) => t.refusal).length} of ${all.length} refused`], all.reduce((n, t) => n + t.answer.ms, 0), seen.get(picked)!.args);
    },
    (error) => bar.failed(error),
  );
}
