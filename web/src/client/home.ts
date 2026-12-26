/** The home page: figures that load as they come near, entrances, the chapter marker, sharing and the hero film. */
import { mountSearch } from "./search";
import { mountTabs } from "./tabs";

const figures: Record<string, () => Promise<{ default: (el: HTMLElement) => void }>> = {
  console: () => import("./console"),
  stage: () => import("./stage"),
  clock: () => import("./clock"),
  twin: () => import("./twin"),
  haul: () => import("./haul"),
  meet: () => import("./meet"),
  gate: () => import("./gate"),
  cash: () => import("./cash"),
  empties: () => import("./empties"),
  gym: () => import("./gym"),
  parity: () => import("./parity"),
  resume: () => import("./resume"),
  order: () => import("./order"),
  network: () => import("./network"),
  speeds: () => import("./speeds"),
  play: () => import("./play"),
};

for (const root of document.querySelectorAll<HTMLElement>("[data-tabs]")) mountTabs(root);
mountSearch();

async function mount(el: HTMLElement) {
  const name = el.dataset.fig!;
  try {
    (await figures[name]!()).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${name} did not start`, error);
    const note = document.createElement("p");
    note.className = "failed";
    note.textContent = "This figure didn’t load. Reloading the page usually brings it back.";
    (el.querySelector(".fig-body") ?? el).append(note);
  }
}
// Focus can arrive before the first intersection notification, especially
// after following a chapter link. Claim the mount before awaiting its import.
const started = new WeakSet<HTMLElement>();
function start(el: HTMLElement) {
  if (started.has(el)) return;
  started.add(el);
  near.unobserve(el);
  void mount(el);
}
const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (e.isIntersecting) start(e.target as HTMLElement);
    }
  },
  { rootMargin: "900px 0px" },
);
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) {
  const onFocus = () => {
    if (el.classList.contains("reveal")) el.classList.add("seen");
    start(el);
  };
  if (el.contains(document.activeElement)) onFocus();
  else {
    el.addEventListener("focusin", onFocus, { once: true });
    near.observe(el);
  }
}

const shown = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      shown.unobserve(e.target);
      e.target.classList.add("seen");
    }
  },
  { rootMargin: "0px 0px -6% 0px", threshold: 0.02 },
);
for (const el of document.querySelectorAll(".reveal")) shown.observe(el);

/* Marks the chapter being read in the header. */
const links = [...document.querySelectorAll<HTMLElement>("[data-spy]")];
const chapters = [...document.querySelectorAll<HTMLElement>("[data-chapter]")];
let current = "";
let queued = 0;
const spy = () => {
  queued = 0;
  const line = innerHeight * 0.42;
  const hit = chapters.find((c) => {
    const box = c.getBoundingClientRect();
    return box.top <= line && box.bottom > line;
  });
  const id = hit?.dataset.chapter ?? "";
  if (id === current) return;
  current = id;
  for (const a of links) {
    if (a.dataset.spy === id) a.setAttribute("aria-current", "true");
    else a.removeAttribute("aria-current");
  }
};
addEventListener("scroll", () => (queued ||= requestAnimationFrame(spy)), { passive: true });
spy();

/* Sharing: the system sheet on touch devices, the address on the clipboard elsewhere. */
for (const button of document.querySelectorAll<HTMLButtonElement>("[data-share]")) {
  const label = button.querySelector("span")!;
  button.addEventListener("click", async () => {
    const url = new URL(button.dataset.share!, location.origin).href;
    if (navigator.share && matchMedia("(pointer: coarse)").matches) {
      await navigator.share({ url, title: button.dataset.title }).catch(() => {});
      return;
    }
    const done = await navigator.clipboard.writeText(url).then(() => true, () => false);
    label.textContent = done ? "Link copied" : url.replace("https://", "");
    setTimeout(() => (label.textContent = "Share"), done ? 1800 : 6000);
  });
}

/* The film behind the headline. The still is already there; motion is added only where it is welcome. */
const film = document.querySelector<HTMLVideoElement>("[data-film]");
const pause = document.querySelector<HTMLButtonElement>("[data-film-toggle]");
const saving = (navigator as any).connection?.saveData === true;
if (film && pause && !saving && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
  let wanted = true;
  let seen = true;
  const sync = () => {
    if (wanted && seen && !document.hidden) film.play().catch(() => {});
    else film.pause();
    pause.dataset.on = String(wanted);
    pause.setAttribute("aria-label", wanted ? "Pause the background film" : "Play the background film");
  };
  film.addEventListener("playing", () => film.classList.add("on"), { once: true });
  film.src = film.dataset.film!;
  pause.hidden = false;
  pause.addEventListener("click", () => {
    wanted = !wanted;
    sync();
  });
  new IntersectionObserver((changes) => {
    seen = changes.at(-1)!.isIntersecting;
    sync();
  }).observe(film);
  document.addEventListener("visibilitychange", sync);
}
