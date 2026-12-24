/**
 * Checks the built pages before they ship: one h1 and a title each, nothing undefined in the
 * markup, unique ids, every local link, image and style present in out/, and share pictures that
 * exist at the size their tags give.
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { chapters } from "./chapters";
import { origin } from "./layout";
import { networkPath, trainPath, trainViews, viewerNavigation } from "./portal";

const out = resolve(import.meta.dir, "..", process.env.OUT_DIR ?? "out");
const problems: string[] = [];
const local = (url: string) => join(out, decodeURI(url.split(/[?#]/)[0]!));
const resolves = (url: string) => {
  const path = local(url);
  return existsSync(path) && (statSync(path).isFile() || existsSync(join(path, "index.html")));
};
/** Width and height from a JPEG's frame header. */
function jpegSize(path: string) {
  const b = readFileSync(path);
  for (let i = 2; i < b.length - 9 && b[i] === 0xff; i += 2 + b.readUInt16BE(i + 2))
    if ([0xc0, 0xc1, 0xc2].includes(b[i + 1]!)) return `${b.readUInt16BE(i + 7)}x${b.readUInt16BE(i + 5)}`;
  return "not a JPEG";
}
const map = networkPath.slice(1) + "index.html", viewer = trainPath.slice(1) + "index.html";
const pages = ["index.html", "404.html", ...chapters.map(([c]) => `${c.id}/index.html`), map, viewer];
const ids: Record<string, Set<string>> = {};
const markup: Record<string, string> = {};
for (const page of pages) {
  const file = join(out, page);
  if (!existsSync(file)) throw Error(`${page} is missing from the build`);
  const html = await Bun.file(file).text();
  const head = html.slice(0, 20_000);
  const entry = page === map ? networkPath : page === viewer ? trainPath : null;
  if (entry) {
    const target = origin + entry;
    if (!head.includes(`<link rel="canonical" href="${target}">`) ||
        !head.includes(`<meta property="og:url" content="${target}">`))
      problems.push(`${page}: expected canonical and share target ${target}`);
  }
  for (const [name, size] of [["og:image", "1200x630"], ["twitter:image", "1200x600"]] as const) {
    const url = new RegExp(`<meta (?:property|name)="${name}" content="https://franken-railroads\\.com([^"]+)"`).exec(head)?.[1];
    if (!url || !resolves(url)) problems.push(`${page}: ${name} is missing (${url})`);
    else if (jpegSize(local(url)) !== size) problems.push(`${page}: ${name} is ${jpegSize(local(url))}, not ${size}`);
    else if (!url.includes("?v=")) problems.push(`${page}: ${name} has no version in its address`);
    else if (entry) {
      const picture = `/media/share-${page === map ? "network" : "train"}${name === "og:image" ? "" : "-wide"}.jpg`;
      const source = readFileSync(join(import.meta.dir, "..", picture));
      const version = Bun.hash(source).toString(16).padStart(16, "0").slice(0, 10);
      if (url !== picture + "?v=" + version || !readFileSync(local(url)).equals(source))
        problems.push(`${page}: ${name} differs from ${picture}`);
    }
  }
  if (page === viewer) {
    const source = readFileSync(process.env.SIMULATOR ?? join(import.meta.dir, "../data/simulator.html"));
    const served = readFileSync(file), at = source.indexOf("</title>") + 8, end = at + served.length - source.length;
    if (at < 8 || end <= at || !served.subarray(0, at).equals(source.subarray(0, at)) ||
        !served.subarray(end).equals(source.subarray(at)) || !served.toString("utf8", at, end).endsWith(viewerNavigation))
      problems.push(`${page}: expected the pinned train with one head insertion`);
    continue;
  }
  if (page === map && (!html.includes("data-national") || !html.includes(`href="${trainPath}"`)))
    problems.push(`${page}: missing the map or the train entrance`);
  const body = (markup[page] = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, ""));
  if ((body.match(/<h1\b/g) ?? []).length !== 1) problems.push(`${page}: needs exactly one h1`);
  if (!/<title>[^<]+<\/title>/.test(html)) problems.push(`${page}: no title`);
  if (/undefined|\bNaN\b|\[object Object\]/.test(body)) problems.push(`${page}: a value is missing from the markup`);
  if (/\u2014/.test(body)) problems.push(`${page}: an em dash in the copy`);
  ids[page] = new Set();
  for (const [, id] of body.matchAll(/\sid="([^"]+)"/g)) {
    if (ids[page]!.has(id!)) problems.push(`${page}: duplicate id ${id}`);
    ids[page]!.add(id!);
  }
}
for (const [page, body] of Object.entries(markup))
  for (const [, url] of body.matchAll(/\s(?:href|src|srcset|data-film|data-src|data-share)="([^"]+)"/g)) {
    if (/^(?:[a-z]+:|\/\/)/i.test(url!)) continue;
    const [path, anchor] = url!.split("#");
    if (path && !resolves(path)) problems.push(`${page}: ${url} does not resolve`);
    if (path === trainPath && anchor && !trainViews.includes("#" + anchor))
      problems.push(`${page}: unknown train view ${url}`);
    if (path === networkPath && anchor && trainViews.includes("#" + anchor))
      problems.push(`${page}: use the train URL for ${url}`);
    const target = !path ? page : path === "/" ? "index.html" : "";
    if (anchor && target && !ids[target]!.has(anchor)) problems.push(`${page}: ${url} has no target`);
  }
if (problems.length) {
  console.error(problems.map((p) => `  ${p}`).join("\n"));
  process.exit(1);
}
console.log(`check: ${pages.length} pages, their ids, links and share pictures are all in order`);
