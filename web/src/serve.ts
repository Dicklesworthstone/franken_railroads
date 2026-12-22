/** Serves out/ locally the way the Worker does. PORT and OUT_DIR choose the port and the folder. */
import { existsSync, statSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const out = resolve(import.meta.dir, "..", process.env.OUT_DIR ?? "out");
const find = (path: string) => {
  const target = normalize(join(out, decodeURIComponent(path)));
  if (!target.startsWith(out)) return undefined;
  if (existsSync(target) && statSync(target).isFile()) return target;
  const index = join(target, "index.html");
  return existsSync(index) ? index : undefined;
};
const server = Bun.serve({
  port: Number(process.env.PORT ?? 8791),
  hostname: "127.0.0.1",
  fetch(request) {
    const found = find(new URL(request.url).pathname);
    if (found) return new Response(Bun.file(found), { headers: { "cache-control": "no-store" } });
    return new Response(Bun.file(join(out, "404.html")), { status: 404, headers: { "content-type": "text/html; charset=utf-8" } });
  },
});
console.log(`serving ${out} at ${server.url}`);
