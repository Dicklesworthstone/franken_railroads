import { icon } from "./parts";

export const origin = "https://franken-railroads.com";
export const repo = "https://github.com/Dicklesworthstone/franken_railroads";
export const readme = (anchor = "readme") => `${repo}#${anchor}`;
export const planUrl = `${repo}/blob/main/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`;
export const escape = (s: string) =>
  s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");

/** A crossing: two rails on ties, with a signal lamp that site.js sets from the reader's place on the page. */
export const mark = `<svg class="mark" viewBox="0 0 40 32" aria-hidden="true"><path class="tie" d="M9 9h22M7.4 16h25.2M5.6 23h28.8"/><path class="rail" d="M14.5 3 9 29M25.5 3 31 29"/><circle class="lamp" cx="20" cy="16" r="3.6"/></svg>`;

export interface Share {
  src: string;
  wide: string;
  alt: string;
}
export interface Shell {
  title: string;
  path: string;
  body: string;
  description?: string;
  nav: string;
  /** Rows for the search box: text, group, address. */
  search?: [text: string, group: string, href: string][];
  head?: string;
  solid?: boolean;
  share: Share;
  version: (file: string) => string;
}

export const tagline =
  "A freight railroad simulator in Rust that runs in your browser. Trains, crews, yards, fuel and cash share one clock, so you can change a decision and see everything it touches.";

/** The tags a link preview reads. The build also adds them to the simulator's page. */
export const shareTags = (o: { title: string; description: string; path: string; share: Share }) =>
  `<meta property="og:type" content="website"><meta property="og:site_name" content="FrankenRailroads"><meta property="og:title" content="${escape(o.title)}"><meta property="og:description" content="${escape(o.description)}"><meta property="og:url" content="${origin + o.path}"><meta property="og:image" content="${origin + o.share.src}"><meta property="og:image:type" content="image/jpeg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="${escape(o.share.alt)}"><meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="${escape(o.title)}"><meta name="twitter:description" content="${escape(o.description)}"><meta name="twitter:image" content="${origin + o.share.wide}"><meta name="twitter:image:alt" content="${escape(o.share.alt)}">`;

export function shell(o: Shell) {
  const description = o.description ?? tagline;
  const full = o.path === "/" ? o.title : `${o.title} · FrankenRailroads`;
  const missing = o.path === "/404/";
  const find = o.search
    ? `<dialog class="find" id="find" aria-label="Search the site"><form method="dialog"><label>${icon("search")}<input type="search" placeholder="Search demos, experiments and docs" aria-label="Search" autocomplete="off" spellcheck="false" aria-controls="found"></label><button type="submit" class="btn sm">Close</button></form><ul id="found"></ul><p class="find-none" hidden>Nothing matches that. Try a word like “brake”, “cash” or “map”.</p></dialog><script type="application/json" id="find-rows">${JSON.stringify(o.search).replaceAll("<", "\\u003c")}</script>`
    : "";
  const searchButton = o.search ? `<button type="button" class="btn sm search" data-find aria-label="Search">${icon("search")}<span>Search</span><kbd>/</kbd></button>` : "";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#07090c"><title>${escape(full)}</title><meta name="description" content="${escape(description)}">${missing ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${origin + o.path}">`}${shareTags({ title: full, description, path: missing ? "/" : o.path, share: o.share })}<link rel="icon" href="/icon.svg" type="image/svg+xml"><link rel="apple-touch-icon" href="/apple-touch-icon.png"><link rel="preload" href="/fonts/inter-latin.woff2" as="font" type="font/woff2" crossorigin><link rel="stylesheet" href="${o.version("/site.css")}"><script>document.documentElement.classList.add("js")</script>${o.head ?? ""}<script type="module" src="${o.version("/site.js")}"></script></head>
<body class="${o.solid ? "solid" : ""}"><a class="skip" href="#main">Skip to content</a><header class="top"><div class="bar"><a href="/" class="brand">${mark}FrankenRailroads</a><nav class="chapters" aria-label="Chapters">${o.nav}</nav><div class="tools">${searchButton}<a class="btn sm sim" href="/simulator/">${icon("cube")}Simulator</a><a class="btn go sm" href="${repo}">GitHub${icon("out")}</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${o.nav}<a href="/simulator/"><span class="joint" aria-hidden="true"></span>National twin</a><a href="/simulator/train/"><span class="joint" aria-hidden="true"></span>3D train simulator</a><a class="btn go" href="${repo}">GitHub${icon("out")}</a></nav></details></div></div><span class="progress" aria-hidden="true"><i></i></span></header>
<main id="main" tabindex="-1">${o.body}</main>${find}<footer class="end"><div class="wrap"><a href="/" class="brand">${mark}FrankenRailroads</a><span>Open source. MIT with an OpenAI/Anthropic rider.</span><a href="${readme()}">README</a><a href="${planUrl}">The plan</a><a href="${repo}">GitHub</a></div></footer></body></html>`;
}
