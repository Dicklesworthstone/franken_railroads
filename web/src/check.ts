/**
 * Checks the built pages before they ship: one h1 and a title each, nothing undefined in the
 * markup, unique ids, every local link, image and style present in out/, and share pictures that
 * exist at the size their tags give.
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { chapters } from "./chapters";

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
const pages = ["index.html", "404.html", ...chapters.map(([c]) => `${c.id}/index.html`)];
const ids: Record<string, Set<string>> = {};
const markup: Record<string, string> = {};
for (const page of [...pages, "simulator/index.html"]) {
  const html = await Bun.file(join(out, page)).text();
  const head = html.slice(0, 20_000);
  for (const [name, size] of [["og:image", "1200x630"], ["twitter:image", "1200x600"]] as const) {
    const url = new RegExp(`<meta (?:property|name)="${name}" content="https://franken-railroads\\.com([^"]+)"`).exec(head)?.[1];
    if (!url || !resolves(url)) problems.push(`${page}: ${name} is missing (${url})`);
    else if (jpegSize(local(url)) !== size) problems.push(`${page}: ${name} is ${jpegSize(local(url))}, not ${size}`);
    else if (!url.includes("?v=")) problems.push(`${page}: ${name} has no version in its address`);
  }
  if (page.startsWith("simulator")) continue;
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
    const target = !path ? page : path === "/" ? "index.html" : "";
    if (anchor && target && !ids[target]!.has(anchor)) problems.push(`${page}: ${url} has no target`);
  }
if (problems.length) {
  console.error(problems.map((p) => `  ${p}`).join("\n"));
  process.exit(1);
}
console.log(`check: ${pages.length + 1} pages, their ids, links and share pictures are all in order`);
