import { escape } from "./layout";

/** `live` runs in the page. `replay` shows recorded output of the project. */
export type Kind = "live" | "replay" | "data";
const KIND: Record<Kind, string> = {
  live: "Running in this tab",
  replay: "Recorded run",
  data: "Public data",
};

export const ICONS = {
  down: '<path d="M12 5v14M6 13l6 6 6-6"/>',
  right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  left: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
  out: '<path d="M8 6h10v10M18 6 6 18"/>',
  pause: '<path d="M9 5v14M15 5v14"/>',
  play: '<path d="M8 5.5v13l10.5-6.5z"/>',
  menu: '<path d="M4 8h16M4 16h16"/>',
  cube: '<path d="M12 3 4 7.5v9L12 21l8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
  share: '<path d="M12 15V4M8 7.5 12 3.5l4 4M5 12v7.5h14V12"/>',
  hand: '<path d="M9 11.5V5a1.6 1.6 0 0 1 3.2 0v5.5M12.2 10V8.6a1.6 1.6 0 0 1 3.2 0V11m0-.6a1.6 1.6 0 0 1 3.2 0V15a6 6 0 0 1-6 6h-.8a6 6 0 0 1-4.7-2.3L4.3 15a1.6 1.6 0 0 1 2.4-2.1L9 15"/>',
  clock: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7v5.2l3.4 2"/>',
  wave: '<path d="M2.5 12h3l2.4-6.5 4 13 3.4-10 1.9 3.5h4.3"/>',
  map: '<path d="M4 7.5 9 5l6 2.5L20 5v11.5L15 19l-6-2.5L4 19zM9 5v11.5M15 7.5V19"/>',
  check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
  dice: '<rect x="4" y="4" width="16" height="16" rx="3.5"/><path d="M8.6 8.6h.01M15.4 8.6h.01M12 12h.01M8.6 15.4h.01M15.4 15.4h.01" stroke-width="2.6"/>',
  aim: '<circle cx="12" cy="12" r="7.5"/><path d="M12 2.5v5M12 16.5v5M2.5 12h5M16.5 12h5"/>',
  reset: '<path d="M4.5 12a7.5 7.5 0 1 0 2.4-5.5M4.5 4v4h4"/>',
  term: '<path d="m5 7 5 5-5 5M12.5 17.5H19"/>',
  cross: '<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>',
  shield: '<path d="M12 3.5 5 6v5.5c0 4.3 2.9 7.4 7 9 4.1-1.6 7-4.7 7-9V6z"/>',
  crew: '<circle cx="9" cy="8" r="3.2"/><path d="M3.5 19.5c.4-3.6 2.6-5.6 5.5-5.6s5.1 2 5.5 5.6M15.5 5.2a3.1 3.1 0 0 1 0 5.7M17 14.3c2 .7 3.3 2.5 3.6 5.2"/>',
  engine: '<path d="M3 16V9h9V5.5h5.5L21 11v5zM12 9v7M3 19.5h18"/><circle cx="7" cy="16.5" r="1.8"/><circle cx="16.5" cy="16.5" r="1.8"/>',
  car: '<path d="M3 7h18v8.5H3zM7.5 7v8.5M12 7v8.5M16.5 7v8.5"/><circle cx="7" cy="18" r="1.7"/><circle cx="17" cy="18" r="1.7"/>',
  swap: '<path d="M4 8.5h14M14.5 5 18 8.5 14.5 12M20 15.5H6M9.5 12 6 15.5 9.5 19"/>',
  back: '<path d="M8.5 5 4 9.5 8.5 14M4 9.5h10a5.5 5.5 0 0 1 0 11H9"/>',
  yard: '<path d="M3 12h4c3 0 3.5-6 7-6h7M7 12h14M7 12c3 0 3.5 6 7 6h7"/>',
  fuel: '<path d="M12 3.5c3.6 4.3 5.7 7.3 5.7 10.2a5.7 5.7 0 0 1-11.4 0C6.3 10.8 8.4 7.8 12 3.5z"/>',
  cash: '<path d="M3 6.5h18v11H3z"/><circle cx="12" cy="12" r="2.7"/><path d="M6 9.5v5M18 9.5v5"/>',
  file: '<path d="M6 3.5h8l4 4v13H6zM14 3.5v4h4M9 12h6M9 15.5h6"/>',
  plus: '<path d="M12 5.5v13M5.5 12h13"/>',
  minus: '<path d="M5.5 12h13"/>',
  grow: '<path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5"/>',
  moon: '<path d="M19.5 14.2A8 8 0 0 1 9.8 4.5a8 8 0 1 0 9.7 9.7z"/>',
  seal: '<rect x="5" y="10.5" width="14" height="9.5" rx="2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/>',
} as const;
export const icon = (name: keyof typeof ICONS) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;

/** A heading with phrases picked out: `The rear *holds the section*.` */
export const title = (s: string) => escape(s).replace(/\*(.+?)\*/g, '<em class="g">$1</em>');

/** Inline copy: `code`, **bold** and [links](url). */
export const copy = (s: string) =>
  escape(s)
    .replace(/`(.+?)`/g, "<code>$1</code>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/\[(.+?)\]\((.+?)\)/g, '<a class="txt" href="$2">$1</a>');

/* ---------- Chapters ---------- */
export interface Chapter {
  id: string;
  number: string;
  label: string;
  short: string;
  colour: string;
  title: string;
  thesis: string;
  /** Jumps to the chapter's figures. */
  jumps: [text: string, id: string][];
  /** The share card: a line of copy, up to three facts, and the picture beside them. */
  card: { headline?: string; line: string; facts: string[] };
}
export type Tile = [value: string, label: string, to: string];

export const tiles = (list: Tile[]) =>
  `<ul class="tiles reveal">${list.map(([value, label, to]) => `<li><a href="${to}"><b>${value}</b><span>${label}</span>${icon("down")}</a></li>`).join("")}</ul>`;

export const chapterOpen = (c: Chapter, panel: { name: string; source: string; body: string; foot?: string }, facts: Tile[]) => `
<div class="chapter" data-chapter="${c.id}" style="--chapter:${c.colour}">
<section class="opener" id="${c.id}" aria-labelledby="${c.id}-title"><div class="wrap">
<div class="opener-grid"><div class="opener-copy reveal">
<div class="opener-top"><p class="kick"><span class="joint on" aria-hidden="true"></span><span class="num">${c.number}</span>${escape(c.label)}</p><button type="button" class="share" data-share="/${c.id}/" data-title="${escape(c.title.replaceAll("*", ""))}">${icon("share")}<span>Share</span></button></div>
<h2 class="d2" id="${c.id}-title">${title(c.title)}</h2><p class="lede">${copy(c.thesis)}</p>
<ul class="jumps">${c.jumps.map(([text, id]) => `<li><a href="#${id}">${escape(text)}</a></li>`).join("")}</ul></div>
<div class="opener-side reveal" data-num="${c.number}"><div class="panel"><div class="panel-head"><h3>${escape(panel.name)}</h3><span>${escape(panel.source)}</span></div><div class="panel-body">${panel.body}</div>${panel.foot ? `<p class="panel-foot">${panel.foot}</p>` : ""}</div></div></div>
${tiles(facts)}</div></section>`;
export const chapterClose = "</div>";

export function section(o: { id: string; label?: string; title: string; lede?: string; more?: [text: string, href: string]; body: string; className?: string }) {
  return `<section class="sec ${o.className ?? ""}" id="${o.id}" aria-labelledby="${o.id}-title"><div class="wrap"><div class="sec-head reveal"><div>${o.label ? `<p class="kick"><span class="joint on" aria-hidden="true"></span>${escape(o.label)}</p>` : ""}<h3 class="d3" id="${o.id}-title">${title(o.title)}</h3>${o.lede ? `<p class="kicker">${copy(o.lede)}</p>` : ""}</div>${o.more ? `<a class="more" href="${o.more[1]}">${escape(o.more[0])}${icon("right")}</a>` : ""}</div><div class="sec-body">${o.body}</div></div></section>`;
}

/* ---------- Figures ---------- */
/** A figure leads with its finding. How it was made, and what it leaves out, sit behind one button. */
export function figure(o: { name: string; finding: string; hint?: string; kind: Kind; chips?: string[]; body: string; how?: string; live?: boolean; className?: string }) {
  const chips = (o.chips ?? []).map((c) => `<li class="chip">${escape(c)}</li>`).join("");
  return `<figure class="fig reveal ${o.className ?? ""}" id="fig-${o.name}"${o.live ? ` data-fig="${o.name}"` : ""}>
<div class="fig-head"><div><h4 class="finding">${title(o.finding)}</h4>${o.hint ? `<p class="hint">${icon("hand")}${escape(o.hint)}</p>` : ""}</div><ul class="tags">${chips}<li class="tagged ${o.kind}">${KIND[o.kind]}</li></ul></div>
<div class="fig-body">${o.body}</div>${o.how ? `<figcaption class="fig-foot"><details class="how"><summary>How it works${icon("down")}</summary><p>${copy(o.how)}</p></details></figcaption>` : ""}</figure>`;
}

export const seg = (name: string, label: string, options: [value: string, text: string][], on: string) =>
  `<div class="seg" role="group" aria-label="${escape(label)}" data-seg="${name}">${options
    .map(([v, text]) => `<button type="button" data-v="${v}" aria-pressed="${v === on}">${escape(text)}</button>`)
    .join("")}</div>`;

export const range = (name: string, label: string, min: number, max: number, step: number, value: number, shown: string) =>
  `<label class="range" data-range="${name}"><span><b>${escape(label)}</b><output>${escape(shown)}</output></span><input type="range" aria-label="${escape(label)}" min="${min}" max="${max}" step="${step}" value="${value}" style="--p:${((value - min) / (max - min)) * 100}%"></label>`;

export const read = (name: string, label: string, value: string, note = "") =>
  `<div class="read" data-read="${name}"><small>${escape(label)}</small><b>${escape(value)}</b><span>${escape(note)}</span></div>`;

/** One number the engine just worked out, and how far it is from the plan as written. */
export const gauge = (name: string, label: string, value: string) =>
  `<div class="gauge" data-gauge="${name}" data-way="same"><small>${escape(label)}</small><b data-value>${escape(value)}</b><span data-change>As planned</span></div>`;

/** The strip under a live figure: what ran, how much it did, how long it took, and the same command for a terminal. */
export const engine = (ready: string, line = "") =>
  `<div class="engine" data-engine="idle"><i class="lamp" aria-hidden="true"></i><p data-ran>${escape(ready)}</p>${line ? `<details><summary>${icon("term")}<span>Command</span></summary><div class="engine-line"><code data-line tabindex="0">${escape(line)}</code></div></details>` : ""}</div>`;

export const playButton = `<button type="button" class="round" data-play data-on="false" aria-label="Play">${icon("play")}${icon("pause")}</button>`;

/** Horizontal bars. `parts` stack inside one bar; every width is a share of `max`. */
export const bars = (rows: { name: string; shown: string; parts: [value: number, colour: string, label?: string][]; note?: string }[], max: number) =>
  `<ul class="bars">${rows
    .map(
      (r) =>
        `<li><span class="bar-name">${escape(r.name)}${r.note ? `<small>${escape(r.note)}</small>` : ""}</span><span class="bar-line" aria-hidden="true">${r.parts
          .filter(([v]) => v > 0)
          .map(([v, c, label]) => `<i style="--w:${((v / max) * 100).toFixed(2)}%;--k:${c}"${label ? ` title="${escape(label)}"` : ""}></i>`)
          .join("")}</span><b>${escape(r.shown)}</b></li>`,
    )
    .join("")}</ul>`;
export const legend = (items: [text: string, colour: string][]) => `<ul class="legend">${items.map(([t, c]) => `<li style="--k:${c}">${escape(t)}</li>`).join("")}</ul>`;

/* ---------- Tabs ---------- */
export interface Tab {
  id: string;
  /** Markup for the button. */
  button: string;
  body: string;
}
/** Every panel is in the page; client/tabs.ts shows one at a time. */
export const tabs = (name: string, label: string, list: Tab[], className = "") =>
  '<div class="tabs ' + className + '" data-tabs="' + name + '"><div class="tab-list" role="tablist" aria-label="' + escape(label) + '">' +
  list.map((t, i) => '<button type="button" role="tab" id="tab-' + name + "-" + t.id + '" aria-controls="panel-' + name + "-" + t.id + '" aria-selected="' + (i === 0) + '" data-tab="' + t.id + '"' + (i ? ' tabindex="-1"' : "") + ">" + t.button + "</button>").join("") +
  '</div><div class="tab-panels">' +
  list.map((t) => '<div role="tabpanel" id="panel-' + name + "-" + t.id + '" aria-labelledby="tab-' + name + "-" + t.id + '" data-panel="' + t.id + '">' + t.body + "</div>").join("") +
  "</div></div>";

/** Numbers a figure's script needs, taken from the recorded files at build time. */
export const embed = (value: unknown) => '<script type="application/json">' + JSON.stringify(value).replaceAll("<", "\\u003c") + "</script>";
