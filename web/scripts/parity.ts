/**
 * Runs every scenario the README documents through the native `xtask` binary and through the site's
 * WebAssembly engine, and compares exit status and output byte for byte.
 *
 *   bun scripts/parity.ts [engine.wasm] [xtask]
 */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { run } from "../src/client/wasi";

const repo = resolve(import.meta.dir, "../..");
const wasm = process.argv[2] ?? join(repo, "web/engine/dist/frr.wasm");
const native = process.argv[3] ?? join(repo, "target/debug/xtask");
const module = new WebAssembly.Module(readFileSync(wasm));

// The README's own command lines, with their continuation lines joined.
const readme = readFileSync(join(repo, "README.md"), "utf8").replace(/\\\n\s*/g, " ");
const commands = [...readme.matchAll(/cargo xtask ([a-z-]+ [^\n`]*)/g)]
  .map((m) => m[1]!.trim().split(/\s+/))
  .filter((a) => !/["$<>|]/.test(a.join(" ")) && !a[0]!.includes("batch"))
  .map((a) => a.filter((_, i) => !/^--(report|checkpoint|train-sheet)$/.test(a[i]!) && !/^--(report|checkpoint|train-sheet)$/.test(a[i - 1] ?? "")))
  .filter((a) => a.every((x) => !x.includes("/") || !x.endsWith(".json") || existsSync(join(repo, x))) && !a.includes("--resume"));
for (const seed of [1, 7, 1234567]) commands.push(["run-physical", "--card", "shortline/v1", "--seed", String(seed)], ["gen-topology", "--card", "shortline/v1", "--seed", String(seed)]);
for (const plan of ["empties-1", "empties-4", "empties-7"]) commands.push(["distribute-empties", "--scenario", `web/data/plans/${plan}.json`]);
commands.push(["compare-freight", "--baseline", "web/data/plans/cash-floor.json", "--add-server-at-yard", "2", "--until-ms", "100000000"]);

let bad = 0;
const seen = new Set<string>();
for (const args of commands) {
  const line = args.join(" ");
  if (seen.has(line)) continue;
  seen.add(line);
  const files = Object.fromEntries(args.filter((a) => a.endsWith(".json")).map((a) => [a, new Uint8Array(readFileSync(join(repo, a)))]));
  const n = Bun.spawnSync([native, ...args], { cwd: repo });
  const w = run(module, args, files);
  const same = n.exitCode === w.code && n.stdout.toString() === w.out;
  if (!same) bad++;
  console.log(`${same ? "same" : "DIFF"} ${w.ms.toFixed(1).padStart(7)} ms ${String(w.out.length).padStart(8)} B  ${line}${same ? "" : `  native ${n.exitCode}/${n.stdout.length} wasm ${w.code}/${w.out.length} ${w.err.slice(0, 160)}`}`);
}
console.log(`${seen.size - bad} of ${seen.size} commands give the same bytes`);
process.exit(bad ? 1 : 0);
