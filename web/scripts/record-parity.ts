/**
 * Records what the native `cargo xtask` binary prints for every scenario the README documents, as
 * SHA-256 digests, together with the scenario files. The proof chapter reruns all of them in the
 * visitor's browser and compares.
 *
 *   bun scripts/record-parity.ts [xtask]
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { run } from "../src/client/wasi";

const repo = resolve(import.meta.dir, "../..");
const native = process.argv[2] ?? join(repo, "target/debug/xtask");
const module = new WebAssembly.Module(readFileSync(join(repo, "web/engine/dist/frr.wasm")));
const outputs = /^--(report|checkpoint|train-sheet)$/;

const readme = readFileSync(join(repo, "README.md"), "utf8").replace(/\\\n\s*/g, " ");
const commands = [...readme.matchAll(/cargo xtask ([a-z-]+ [^\n`]*)/g)]
  .map((m) => m[1]!.trim().split(/\s+/))
  .filter((a) => !/["$<>|]/.test(a.join(" ")) && !a[0]!.includes("batch"))
  .map((a) => a.filter((_, i) => !outputs.test(a[i]!) && !outputs.test(a[i - 1] ?? "")))
  .filter((a) => a.every((x) => !x.includes("/") || !x.endsWith(".json") || existsSync(join(repo, x))) && !a.includes("--resume"));
for (const seed of [1, 7, 1234567]) commands.push(["run-physical", "--card", "shortline/v1", "--seed", String(seed)], ["gen-topology", "--card", "shortline/v1", "--seed", String(seed)]);
for (const plan of ["empties-1", "empties-4", "empties-7"]) commands.push(["distribute-empties", "--scenario", `web/data/plans/${plan}.json`]);
commands.push(["compare-freight", "--baseline", "web/data/plans/cash-floor.json", "--add-server-at-yard", "2", "--until-ms", "100000000"]);

const files: Record<string, string> = {};
const seen = new Map<string, { args: string[]; exit: number; bytes: number; sha256: string }>();
for (const args of commands) {
  const line = args.join(" ");
  if (seen.has(line)) continue;
  for (const a of args) if (a.endsWith(".json")) files[a] ??= readFileSync(join(repo, a), "utf8");
  const n = Bun.spawnSync([native, ...args], { cwd: repo });
  const w = run(module, args, files);
  if (n.exitCode !== w.code || n.stdout.toString() !== w.out) throw Error(`The two builds disagree on: ${line}`);
  seen.set(line, { args, exit: n.exitCode, bytes: n.stdout.length, sha256: new Bun.CryptoHasher("sha256").update(n.stdout).digest("hex") });
}
const runs = [...seen.values()].sort((a, b) => a.args[0]!.localeCompare(b.args[0]!) || a.bytes - b.bytes);
writeFileSync(join(repo, "web/data/recorded/parity.json"), JSON.stringify({ runs, files }));
const by = runs.reduce<Record<string, number>>((n, r) => ((n[r.args[0]!] = (n[r.args[0]!] ?? 0) + 1), n), {});
console.log(`${runs.length} runs, ${Object.keys(files).length} files, ${runs.reduce((n, r) => n + r.bytes, 0)} bytes of output`, by);
