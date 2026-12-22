/** Chapter 6: one ink layer per owner, tinted and stacked. Pointing at a line finds its railroad. */
import { embedded, fixed } from "./util";

interface Road {
  id: string;
  full: string;
  links: number;
  miles: number;
  engines?: number;
  cars?: number;
}
export default function mount(root: HTMLElement) {
  const $ = <T extends Element>(s: string) => root.querySelector<T>(s)!;
  const roads = embedded<Road[]>(root);
  const map = $<HTMLElement>(".net-map");
  const layers = [...root.querySelectorAll<HTMLElement>(".net-layer")];
  const buttons = [...root.querySelectorAll<HTMLButtonElement>(".net-pick button")];
  const out = { name: $("[data-name]"), miles: $("[data-miles]"), links: $("[data-links]"), engines: $("[data-engines]"), cars: $("[data-cars]") };
  const sum = (key: "miles" | "links" | "engines" | "cars") => roads.reduce((n, r) => n + (r[key] ?? 0), 0);
  const all: Road = { id: "", full: "All owners", links: sum("links"), miles: sum("miles"), engines: sum("engines"), cars: sum("cars") };
  let chosen = "";
  function show(id: string) {
    const r = roads.find((v) => v.id === id) ?? all;
    for (const l of layers) l.classList.toggle("dim", !!id && l.dataset.road !== id);
    for (const l of layers) l.classList.toggle("lit", l.dataset.road === id);
    out.name.textContent = r.full;
    out.miles.textContent = fixed(r.miles);
    out.links.textContent = fixed(r.links);
    out.engines.textContent = r.engines ? fixed(r.engines) : "Not in these reports";
    out.cars.textContent = r.cars ? fixed(r.cars) : "Not in these reports";
  }
  for (const b of buttons)
    b.addEventListener("click", () => {
      chosen = chosen === b.dataset.road ? "" : b.dataset.road!;
      for (const o of buttons) o.setAttribute("aria-pressed", String(o.dataset.road === chosen));
      show(chosen);
    });

  /* Pointing: the small layers are read once into memory, then searched around the pointer. */
  let ink: { id: string; alpha: Uint8ClampedArray }[] | null = null;
  let asked = false;
  let w = 0, h = 0;
  async function load() {
    if (asked) return;
    asked = true;
    const got = await Promise.all(
      layers.map(async (l) => {
        const image = new Image();
        image.src = /url\(["']?([^"')]+)/.exec(l.style.getPropertyValue("--ms"))![1]!;
        await image.decode();
        w = image.naturalWidth;
        h = image.naturalHeight;
        const canvas = document.createElement("canvas");
        canvas.width = w;
        canvas.height = h;
        const g = canvas.getContext("2d", { willReadFrequently: true })!;
        g.drawImage(image, 0, 0);
        const { data } = g.getImageData(0, 0, w, h);
        const alpha = new Uint8ClampedArray(w * h);
        for (let i = 0; i < alpha.length; i++) alpha[i] = data[i * 4 + 3]!;
        return { id: l.dataset.road!, alpha };
      }),
    ).catch(() => null);
    ink = got;
  }
  const find = (e: PointerEvent) => {
    if (!ink) return "";
    const box = map.getBoundingClientRect();
    const px = Math.round(((e.clientX - box.left) / box.width) * w), py = Math.round(((e.clientY - box.top) / box.height) * h);
    let best = "", near = 26;
    for (const { id, alpha } of ink)
      for (let dy = -5; dy <= 5; dy++)
        for (let dx = -5; dx <= 5; dx++) {
          const x = px + dx, y = py + dy, d = dx * dx + dy * dy;
          if (x < 0 || y < 0 || x >= w || y >= h || d >= near || alpha[y * w + x]! < 90) continue;
          near = d;
          best = id;
        }
    return best;
  };
  map.addEventListener("pointerenter", load, { once: true });
  map.addEventListener("pointermove", (e) => {
    if (e.pointerType === "touch") return;
    show(find(e) || chosen);
  });
  map.addEventListener("pointerleave", () => show(chosen));
  map.addEventListener("click", async (e) => {
    await load();
    const id = find(e as PointerEvent);
    chosen = id === chosen ? "" : id;
    for (const o of buttons) o.setAttribute("aria-pressed", String(o.dataset.road === chosen));
    show(chosen);
  });
}
