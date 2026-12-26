/** BDX-0110. Bind the input set before the first step. All output and
 * deliberate faults are confined to the private runner directory. */
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { compare, fingerprint, native, repo, reviewed, scratch, stored, wasmFile } from "../../web/scripts/proof-recording";
import { run } from "../../web/src/client/wasi";
import type { Recording } from "../../web/src/proof-record";
import { browserChecks, type Check } from "./web_proof_browser";

const steps = ["map_occurrences", "compare_tile_truth", "recover_in_place", "keyboard_recovery"] as const;
type Step = typeof steps[number];
const plants: Record<string, Step> = {
  drop_batch: "map_occurrences", promote_projection: "map_occurrences", missing_input: "map_occurrences",
  wrong_reason: "compare_tile_truth", changed_checkpoint: "compare_tile_truth",
  cached_rejection: "recover_in_place", late_answer: "recover_in_place", stuck_busy: "keyboard_recovery",
};
const plant = process.env.E2E_PLANT ?? "";
const binary = process.env.XTASK_BIN!;
const read = (path: string) => readFileSync(join(repo, path));
const recording = readFileSync(stored);
const proof: Recording = JSON.parse(recording.toString("utf8"));
const wasm = read(wasmFile);

const cases = {
  map_occurrences: [
    ...proof.occurrences.map(e => "source/" + e.id), ...proof.runs.map(r => "pair/" + r.id),
    "source_edit", "changed_input", "typed_duty", "typed_yard",
  ],
  compare_tile_truth: ["wall", "full", "projection", "extra", "editor", "reason", "checkpoint", "rerun"],
  recover_in_place: ["load", "mixed", "compile", "worker", "command", "timeout", "duplicate", "wrong_pair", "late"],
  keyboard_recovery: ["desktop", "compact"],
};

function inventory() {
  const paths = [
    ...Object.keys(proof.producer.inputs), "web/scripts/parity.ts", "web/src/build.ts", "web/src/client/engine.ts",
    "web/src/client/home.ts", "web/src/client/util.ts", "web/src/client/console.ts", "web/src/client/plan.ts", "web/src/client/lab.ts",
    "web/src/client/worker.ts", "web/src/client/parity.ts", "web/src/client/play.ts",
    "web/src/play.ts", "web/src/clock.ts", "web/src/home.ts", "web/src/chapter/proof.ts", "web/src/facts.ts",
    "web/static/live.css", "e2e/web_proof_coverage.sh", "e2e/lib/web_proof_coverage.ts", "e2e/lib/web_proof_browser.ts",
  ];
  return {
    harness: fingerprint(readFileSync(process.env.FRR_HARNESS_BIN!)), native: fingerprint(readFileSync(binary)), wasm: fingerprint(wasm), recording: fingerprint(recording),
    sources: Object.fromEntries(paths.map(p => [p, fingerprint(read(p))])),
    scenarios: Object.fromEntries(Object.entries(proof.files).map(([p, b]) => [p, fingerprint(b)])),
    cases,
  };
}

// Compare fields, allowing the runner to serialize objects in sorted order.
function mismatch(want: any, got: any, field = ""): null | { field: string; expected: unknown; observed: unknown } {
  if (Object.is(want, got)) return null;
  if (want && got && typeof want === "object" && typeof got === "object" && Array.isArray(want) === Array.isArray(got)) {
    for (const key of new Set([...Object.keys(want), ...Object.keys(got)])) {
      const first = mismatch(want[key], got[key], field ? field + "." + key : key);
      if (first) return first;
    }
    return null;
  }
  return { field, expected: want ?? null, observed: got ?? null };
}

// Exercise the build boundary itself. A blank line changes source locations
// without changing any command, output or engine bytes. Never edit the checkout.
function changedSource(check: Check) {
  const staging = join(dirname(repo), ".release-staging");
  mkdirSync(staging, { recursive: true });
  const copy = join(mkdtempSync(join(staging, "frr-web-source-")), "franken_railroads");
  mkdirSync(join(copy, "web"), { recursive: true });
  for (const path of ["web/src", "web/scripts"]) cpSync(join(repo, path), join(copy, path), { recursive: true });
  for (const path of ["e2e", "fixtures", "tools", "registries", "web/engine", "web/data", "web/static", "web/media"]) {
    symlinkSync(join(repo, path), join(copy, path), "dir");
  }
  const changed = "\n" + read("README.md").toString("utf8");
  writeFileSync(join(copy, "README.md"), changed, { flag: "wx" });
  const out = join(process.cwd(), "source-edit-site");
  const test = spawnSync(process.execPath, ["src/build.ts"], {
    cwd: join(copy, "web"), encoding: "utf8", env: { ...process.env, OUT_DIR: out,
      THREE: process.env.THREE ?? join(dirname(repo), "franken_threed/upstream/three.js") },
  });
  if (test.error || test.signal || test.status === null) throw Error("Could not run source change probe");
  writeFileSync("source-edit.stdout", test.stdout, { flag: "wx" });
  writeFileSync("source-edit.stderr", test.stderr, { flag: "wx" });
  check("source_edit", { failed: true, inventory: true, served: false },
    { failed: test.status !== 0, inventory: /^error: README occurrences changed\. Review and record the examples again\.$/m.test(test.stderr),
      served: existsSync(join(out, "index.html")) },
    { original: proof.readme, changed: fingerprint(changed), stderr: fingerprint(test.stderr), stdout: fingerprint(test.stdout) });
}

// Compare the produced recording with the README examples independently of
// plan(). In particular a native-only batch cannot disappear without a trace.
async function map(check: Check) {
  const roster = reviewed();
  const results = await compare(proof, wasm, binary, scratch());
  const sample = structuredClone(proof);
  if (plant === "drop_batch") {
    const index = sample.occurrences.findIndex(e => e.argv[0] === "run-physical-batch");
    if (index < 0) throw Error("Missing batch control");
    sample.occurrences.splice(index, 1);
  }
  if (plant === "promote_projection") sample.runs.find(r => r.kind === "transformed")!.kind = "exact";
  if (plant === "missing_input") {
    const item = sample.runs.find(r => r.inputs.length)!;
    delete item.reads[item.inputs[0]!];
  }
  for (const [index, e] of roster.occurrences.entries()) {
    const matches = sample.occurrences.filter(o => o.id === e.id);
    const full = sample.runs.filter(r => r.kind === "exact" && r.source === e.id);
    const nativeOnly = e.binary !== "xtask" || e.argv[0] === "run-physical-batch" ||
      e.argv.includes("--traffic-window") || e.inputs.some(p => p.endsWith("/seed-42.checkpoint")) ||
      (e.argv[0] === "gen-topology" && e.argv.includes("--report"));
    check("source/" + e.id,
      { occurrences: 1, position: index, example: e, full: nativeOnly ? [] : [e.argv] },
      { occurrences: matches.length, position: sample.occurrences.indexOf(matches[0]!), example: matches[0], full: full.map(r => r.args) });
  }
  for (const row of sample.runs) {
    const source = roster.occurrences.find(e => e.id === row.source);
    const projected = row.id.startsWith("stdout-");
    const kind = projected ? "transformed" : source ? "exact" : "supplemental";
    const args = [...(source?.argv ?? row.args)];
    if (projected) {
      for (const key of ["--checkpoint", "--report", "--train-sheet"]) {
        const at = args.indexOf(key);
        if (at >= 0) args.splice(at, 2);
      }
    }
    const inputs = Object.fromEntries((source?.inputs ?? args.filter(s => s.endsWith(".json"))).map(path => {
      const from = source?.previous && path === args[args.indexOf("--resume") + 1] ? source.previous : null;
      return [path, from ? proof.runs.find(r => r.id === from)!.written[path] : fingerprint(roster.files[path]!)];
    }));
    const selected = results[row.id]!;
    // Flag order matters for argv. Files are named channels, and the engine
    // may write a train sheet before it writes the report named first.
    check("pair/" + row.id,
      { kind, args, inputs, files: projected ? [] : [...(source?.outputs ?? [])].sort(), exit: source?.expected ?? 0, bytes: row.bytes },
      { kind: row.kind, args: row.args, inputs: row.reads, files: [...selected.files].sort(), exit: selected.exit, bytes: selected.bytes },
      { stdout: row.sha256, stderr: row.stderr.sha256, files: row.written });
  }

  changedSource(check);
  const engine = new WebAssembly.Module(wasm);
  const base = scratch();
  for (const id of ["duty", "yard"]) {
    const row = proof.runs.find(r => r.id === id)!;
    const path = row.inputs[0]!, raw = roster.files[path]!;
    const result = native(binary, base, row, { [path]: raw });
    const diagnostic = JSON.parse(result.out);
    const details = id === "yard" ? diagnostic.conflicts.find((c: any) => c.track === 8)
      : diagnostic.employees.find((e: any) => e.employee_serial === 2).report.violations;
    const expected = id === "yard" ? [3, "overloaded", "2", 1] : [1, "violation", true, true];
    const actual = id === "yard" ? [result.code, diagnostic.status, details.required_slots, details.available_slots]
      : [result.code, diagnostic.status, ...["tour_duty", "rolling_duty"].map(k => details.some((v: any) => v.clause === k))];
    check("typed_" + id, expected, actual);
    if (id === "yard") {
      const edit = raw.replace('"slots": 1}', '"slots": 2}');
      const n = native(binary, base, row, { [path]: edit });
      const w = run(engine, row.args, { [path]: edit });
      check("changed_input", { changed: true, exit: 0, report: true, wasmExit: 0, equal: true },
        { changed: raw !== edit, exit: n.code, report: n.out.length > 0 && n.out !== result.out, wasmExit: w.code,
          equal: n.out === w.out && n.err === w.err },
        { before: fingerprint(raw), after: fingerprint(edit), native: fingerprint(n.out), wasm: fingerprint(w.out) });
    }
  }
}

async function step(name: Step) {
  const manifest = JSON.parse(readFileSync(join(process.env.E2E_RUN_DIR!, "plan.json"), "utf8"));
  const inputs = inventory();
  const drift = mismatch(inputs, manifest.breakdown);
  if (manifest.bead !== "BDX-0110" || drift) throw Error(`Unbound inputs for ${name} · ${drift?.field}`);
  const records = new Map<string, unknown>();
  const failures: unknown[] = [];
  const expected = new Set<string>(cases[name]);
  const check: Check = (id, want, got, log) => {
    if (!expected.delete(id)) throw Error(`Duplicate or unplanned case ${id}`);
    const difference = mismatch(want, got);
    if (difference) failures.push({ case: id, ...difference });
    records.set(id, { case: id, expected: want, observed: got, first_difference: difference, log });
  };
  const start = performance.now();
  if (name === "map_occurrences") await map(check);
  else await browserChecks(name, proof, plants[plant] === name ? plant : "", check);
  if (expected.size) throw Error(`Missing ${[...expected].join(", ")}`);
  const result = {
    step: name, run_id: manifest.run_id, planned: cases[name].length, checked: records.size, violations: failures.length,
    first_mismatch: failures[0] ?? null, elapsed_ms: Math.round(performance.now() - start),
    inputs: fingerprint(JSON.stringify(manifest.breakdown)), replay: "plan.json", cases: [...records.values()],
  };
  writeFileSync(name + ".json", JSON.stringify(result, null, 2) + "\n", { flag: "wx" });
  if (failures.length) console.error(name, JSON.stringify(failures[0]).slice(0, 700));
}

const [action, name] = process.argv.slice(2);
if (plant && !Object.hasOwn(plants, plant)) throw Error(`Unknown proof plant ${plant}`);
if (action === "plan") {
  const predicate = "child_exit == 0 && violations == 0 && checked == planned && planned > 0";
  const breakdown = inventory();
  console.log(JSON.stringify({ bead: "BDX-0110", breakdown,
    steps: steps.map(step => ({ step, kind: "artifact_step", required: true, object: step + ".json", predicate })) }));
} else if (action === "step" && steps.includes(name as Step)) {
  await step(name as Step);
} else throw Error("Expected plan or step <name>");
