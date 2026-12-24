/**
 * Makes the share pictures: media/share-<name>.jpg (1200x630, Open Graph) and share-<name>-wide.jpg
 * (1200x600, X) for the home page, the simulator and every chapter.
 *
 *   bun run build && bun run serve &      the site has to be up: SITE, default http://127.0.0.1:8791
 *   bun scripts/share.ts [name ...]
 *
 * A chapter's card is its headline beside a photograph of one of its live figures, taken from the
 * built page after the engine has run it, so a card can't show a number the page doesn't. The home and
 * train cards use two stills of the 3D simulator from data/stills, with the reading saved for that
 * frame. The 3D chapter's card uses data/stills/twin-share.png, from scripts/stage_stills.mjs.
 *
 * PLAYWRIGHT and CHROME choose the driver and the browser; SHARE_OUT the folder to write.
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chapters } from "../src/chapters";
import { escape } from "../src/layout";
import { title } from "../src/parts";
import still from "../data/stills/readings.json";

const root = resolve(import.meta.dir, "..");
const site = process.env.SITE ?? "http://127.0.0.1:8791";
const into = process.env.SHARE_OUT ?? join(root, "media");
const { chromium } = await import(process.env.PLAYWRIGHT ?? "/dp/franken_mining/web/node_modules/playwright-core/index.mjs");
const executablePath = process.env.CHROME ?? `${process.env.HOME}/Library/Caches/ms-playwright/chromium-1255/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing`;
const only = new Set(process.argv.slice(2));

/**
 * What stands beside each chapter's headline: a photograph of the box around `of`, or the pixels of a
 * canvas, which come without their panel. `set` works the figure first and `css` dresses it for the shot.
 */
interface Figure {
  of: string[];
  width: number;
  pad?: number;
  canvas?: boolean;
  set?: () => void;
  css?: string;
}
const FIGURES: Record<string, Figure> = {
  haul: { of: ["#race [data-net]", "#race [data-run]"], width: 760, canvas: true, css: ".race-map{height:660px!important}", set: () => document.querySelectorAll<HTMLElement>("[data-trip]")[1]!.click() },
  meet: { of: ["#fig-meet .gauges", "#fig-meet .track", "#fig-meet svg.sheet"], width: 900, pad: 16, css: ".lab-main{display:flex!important;flex-direction:column}.lab .fig-tools,.lab .transport,.lab .moments{display:none!important}" },
  freight: { of: ["#fig-clock svg.day"], width: 830, pad: 16 },
  agents: { of: ["#fig-gym canvas"], width: 900, canvas: true },
  proof: { of: ["#fig-parity .wall-top", "#fig-parity .wall"], width: 820, pad: 20, css: ".wall-top .btn{display:none!important}" },
  data: { of: ["#fig-network .net-map"], width: 1280, pad: 0, css: "#fig-network{background:#000!important;border-color:transparent!important;box-shadow:none!important}" },
};

interface Card {
  name: string;
  path: string;
  number: string;
  kicker: string;
  colour: string;
  headline: string;
  line: string;
  facts: string[];
}
const cards: Card[] = [
  {
    name: "home",
    path: "",
    number: "",
    kicker: "Open source · Rust",
    colour: "#ff7a3d",
    headline: "Every train, crew and dollar *on one clock.*",
    line: "A freight railroad simulator in Rust. Open the page and run the real one in your browser.",
    facts: ["1 ms ticks", "77 of 77 runs identical", "Open source"],
  },
  {
    name: "network",
    path: "simulator/",
    number: "",
    kicker: "National freight map",
    colour: "#7ee8c7",
    headline: "A week on *the rails.*",
    line: "Pick a railroad and a week. See how published speeds and carloads shape simulated trips across the US.",
    facts: ["6 railroads", "Weekly reports", "3D rides"],
  },
  {
    name: "train",
    path: "simulator/train/",
    number: "",
    kicker: "3D train simulator",
    colour: "#ff8a4c",
    headline: "Look inside *a moving train.*",
    line: "Couplers, brakes, gears and springs, solved in your browser every quarter millisecond.",
    facts: ["112 km of real corridor", "Works offline"],
  },
  ...chapters.map(([c]) => ({
    name: c.id,
    path: `${c.id}/`,
    number: c.number,
    kicker: c.label,
    colour: c.colour,
    headline: c.card.headline ?? c.title,
    line: c.card.line,
    facts: c.card.facts,
  })),
].filter((c) => !only.size || only.has(c.name));

const channels = (hex: string) => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));
const alpha = (hex: string, a: number) => `rgb(${channels(hex).join(" ")} / ${a})`;
const tint = (hex: string, by = 0.5) => `rgb(${channels(hex).map((c) => Math.round(c + (255 - c) * by)).join(" ")})`;
const inline = (file: string, type: string) => `data:${type};base64,${readFileSync(join(root, file)).toString("base64")}`;
const css = readFileSync(join(import.meta.dir, "share.css"), "utf8")
  .replace("INTER", inline("static/fonts/inter-latin.woff2", "font/woff2"))
  .replace("MONO", inline("static/fonts/mono-latin.woff2", "font/woff2"));
const mark = `<svg class="mark" viewBox="0 0 40 32"><path class="tie" d="M9 9h22M7.4 16h25.2M5.6 23h28.8"/><path class="rail" d="M14.5 3 9 29M25.5 3 31 29"/><circle class="lamp" cx="20" cy="16" r="3.6"/></svg>`;

/** A label tied to a point of the photograph. */
const pin = (x: number, y: number, side: string, value: string, what: string) =>
  `<div class="pin ${side}" style="left:${x}px;top:${y}px"><i></i><p><b>${value}</b>${what}</p></div>`;

function picture(c: Card, shots: string[]) {
  if (c.name === "home")
    return `<div class="scene home"><img src="${inline("data/stills/dusk.jpg", "image/jpeg")}" alt=""></div>
${pin(813, 152, "back", "$303.97", "to pay four crew members")}${pin(828, 390, "back", "339.3 L", "of diesel")}${pin(1121, 494, "back", "23:56.713", "waiting at the siding")}`;
  if (c.name === "network") return `<div class="scene network"><img src="${shots[0]}" alt=""></div>`;
  if (c.name === "train")
    return `<div class="scene sim"><img src="${inline("data/stills/geared.jpg", "image/jpeg")}" alt=""></div>
<div class="dials"><p><span>Solver clock</span><b>${still.geared.time.toFixed(3)}<small> s</small></b></p><p><span>Shaft torque</span><b>${(still.geared.torque / 1000).toFixed(2).replace("-", "−")}<small> kN·m</small></b></p></div>`;
  if (c.name === "twin") return `<div class="scene twin"><img src="${inline("data/stills/twin-share.png", "image/png")}" alt=""></div><div class="cut"><i></i></div>`;
  if (FIGURES[c.name]!.canvas) return `<div class="field ${c.name}">${shots.map((s) => `<img src="${s}" alt="">`).join("")}</div>`;
  return `<div class="stage ${c.name}"><div class="shot"><img src="${shots[0]}" alt=""></div></div>`;
}

const page = (c: Card, shots: string[]) => `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Share picture</title><style>${css}</style></head>
<body class="card-${c.name}" style="--c:${c.colour};--c-soft:${alpha(c.colour, 0.34)};--c-line:${alpha(c.colour, 0.5)};--c-faint:${alpha(c.colour, 0.16)};--c-tint:${tint(c.colour)}">
<div class="glow"></div><div class="ties"></div>${c.number ? `<div class="numeral">${c.number}</div>` : ""}
${picture(c, shots)}<div class="scrim"></div>
<div class="copy"><div class="brand">${mark}FrankenRailroads</div>
<div class="mid"><p class="kicker">${c.number ? `<b>${c.number}</b>` : "<i></i>"}${escape(c.kicker)}</p><h1>${title(c.headline)}</h1><p class="say">${escape(c.line)}</p></div>
<ul>${c.facts.map((f) => `<li>${escape(f)}</li>`).join("")}</ul></div>
<p class="url">franken-railroads.com/${c.path}</p><div class="rail"></div></body></html>`;

/** Shrinks the headline until it takes three lines at most and the copy fits its column. */
const fit = async () => {
  await document.fonts.ready;
  await Promise.all([...document.images].map((i) => i.decode()));
  const h = document.querySelector("h1")!, copy = document.querySelector<HTMLElement>(".copy")!;
  let size = 88;
  const tight = () => {
    h.style.fontSize = `${size}px`;
    return Math.round(h.offsetHeight / (size * 0.96)) > 3 || h.scrollWidth > h.clientWidth + 1 || copy.scrollHeight > copy.clientHeight + 1;
  };
  while (size > 44 && tight()) size -= 2;
  return size;
};

const browser = await chromium.launch({ executablePath, args: ["--use-angle=metal", "--enable-gpu"] });
const problems: string[] = [];
async function make(c: Card) {
  let shots: string[] = [];
  const figure = FIGURES[c.name];
  if (c.name === "network") {
    if (!["127.0.0.1", "localhost", "[::1]"].includes(new URL(site).hostname)) throw Error("Use the local map build.");
    const context = await browser.newContext({ viewport: { width: 1350, height: 900 }, deviceScaleFactor: 1.5,
      reducedMotion: "reduce", serviceWorkers: "block" });
    try {
      await context.route(/^https?:/, (r: { request(): { url(): string }; continue(): Promise<void>; abort(): Promise<void> }) =>
        new URL(r.request().url()).origin === new URL(site).origin ? r.continue() : r.abort());
      const p = await context.newPage();
      p.on("pageerror", (e: Error) => problems.push(`${c.name}: ${e.message}`));
      await p.goto(new URL(c.path, site).href);
      await p.locator("[data-board]:enabled").waitFor({ state: "attached" });
      // Photograph the actual WebGL map at the opening clock, without its controls.
      await p.addStyleTag({ content: "header.top,.nt>:not(.nt-stage),.nt-stage>:not(.nt-map){display:none!important}" });
      await p.evaluate(() => document.querySelector<HTMLButtonElement>("[data-zoom=fit]")!.click());
      await p.evaluate(() => new Promise<void>(done => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
      shots = [`data:image/png;base64,${(await p.locator(".nt-map").screenshot()).toString("base64")}`];
    } finally {
      await context.close();
    }
  }
  if (figure) {
    const context = await browser.newContext({ viewport: { width: figure.width, height: 1000 }, deviceScaleFactor: 2, reducedMotion: "reduce" });
    const p = await context.newPage();
    p.on("pageerror", (e: Error) => problems.push(`${c.name}: ${e.message}`));
    await p.goto(site, { waitUntil: "load" });
    await p.addStyleTag({ content: `header.top{visibility:hidden!important}.gauges.four{position:static!important}${figure.css ?? ""}` });
    const first = p.locator(figure.of[0]!).first();
    await first.scrollIntoViewIfNeeded();
    await p.waitForTimeout(1200);
    if (figure.set) {
      await p.evaluate(figure.set);
      await p.waitForTimeout(300);
    }
    // Figures that run the engine say when the run is back.
    await p.waitForFunction((s: string) => {
      const strip = document.querySelector(s)!.closest("figure")!.querySelector<HTMLElement>("[data-engine]");
      return !strip || strip.dataset.engine === "done";
    }, figure.of[0]!, { timeout: 25_000 });
    await p.waitForTimeout(700);
    if (figure.canvas) {
      shots = await p.evaluate((of: string[]) => of.map((s) => document.querySelector<HTMLCanvasElement>(s)!.toDataURL("image/png")), figure.of);
      await context.close();
    }
    const box = figure.canvas ? null : await p.evaluate(({ of, pad }: { of: string[]; pad: number }) => {
      const all = of.map((s) => document.querySelector(s)!.getBoundingClientRect());
      const left = Math.min(...all.map((r) => r.left)) - pad, top = Math.min(...all.map((r) => r.top)) - pad;
      const right = Math.max(...all.map((r) => r.right)) + pad, bottom = Math.max(...all.map((r) => r.bottom)) + pad;
      return { x: left + scrollX, y: top + scrollY, width: right - left, height: bottom - top };
    }, { of: figure.of, pad: figure.pad ?? 0 });
    if (box) {
      shots = [`data:image/png;base64,${(await p.screenshot({ clip: box, fullPage: true })).toString("base64")}`];
      await context.close();
    }
  }
  for (const [suffix, height] of [["", 630], ["-wide", 600]] as const) {
    const context = await browser.newContext({ viewport: { width: 1200, height }, deviceScaleFactor: 1 });
    const p = await context.newPage();
    await p.setContent(page(c, shots), { waitUntil: "load" });
    const size = await p.evaluate(fit);
    await p.waitForTimeout(150);
    const file = join(into, `share-${c.name}${suffix}.jpg`);
    await p.screenshot({ path: file, type: "jpeg", quality: 88 });
    console.log(`${file}  headline ${size}px  ${(Bun.file(file).size / 1024).toFixed(0)} KB`);
    await context.close();
  }
}
// Three at a time keeps the machine usable for whoever else is on it.
const queue = [...cards];
await Promise.all(Array.from({ length: 3 }, async () => {
  for (let c = queue.shift(); c; c = queue.shift()) await make(c).catch((e: Error) => void problems.push(`${c!.name}: ${e.message}`));
}));
await browser.close();
if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
