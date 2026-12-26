/** BDX-0110. Use the checked-in Wasm even on hosts without a native build.
 * The offline E2E also runs every native command again at the pinned SHA. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { checkInputs, fingerprint, repo, reviewed, stored, wasmFile } from "../scripts/proof-recording";
import { attempts, difference, disposition, identify, inputSet, measure, plan, replay, sharedRecording,
  totals, validate, type Comparison, type Observation, type Recording } from "../src/proof-record";
import { run } from "../src/client/wasi";
import { sha } from "../src/client/util";

const proof: Recording = JSON.parse(readFileSync(stored, "utf8"));
const bytes = readFileSync(join(repo, wasmFile));
const engine = new WebAssembly.Module(bytes);
const stamp = fingerprint(bytes);
const row = (id: string) => proof.runs.find(x => x.id === id)!;
const execute = (r: Comparison) => run(engine, r.args, inputSet(proof, r));
function checked(name: string, field: string, expected: unknown, observed: unknown) {
  console.info(JSON.stringify({ case: name, field, expected, observed,
    first_difference: JSON.stringify(expected) === JSON.stringify(observed) ? null : field }));
  expect(observed, `${name}.${field}`).toEqual(expected);
}
async function refuse(name: string, field: string, problem: RegExp, action: () => Promise<unknown>) {
  let reason = "";
  try { await action(); } catch (error) { reason = String(error); }
  console.info(JSON.stringify({ case: name, expected: problem.source, observed: reason, first_difference: field }));
  expect(reason, `${name}.${field}`).toMatch(problem);
}

test("comparison_digest_respects_byte_range", async () => {
  const buffer = Uint8Array.of(42, 0, 0xff, 65, 88);
  const slice = buffer.subarray(1, 4);
  checked("comparison_digest", "binary", fingerprint(Uint8Array.of(0, 0xff, 65)).sha256, await sha(slice));
  checked("comparison_digest", "utf8", fingerprint(new TextEncoder().encode("café")).sha256, await sha("café"));
  expect(await sha(slice)).not.toEqual(await sha(buffer));
});

test("coverage_occurrences", async () => {
  const live = reviewed();
  expect(proof.occurrences).toEqual(live.occurrences);
  const through = live.occurrences.filter(e => e.id.startsWith("through-"));
  expect(through.map(e => e.id)).toEqual(["through-central", "through-no-work"]);
  expect(through[0]!.line).toBe(through[1]!.line);
  expect(through[0]!.argv).not.toEqual(through[1]!.argv);
  // Read the actual parser's output for a repeat and a shell continuation.
  // The real full inventory must reject an unreviewed helper at the end.
  const source = String.raw`import json, sys
from pathlib import Path
sys.path.insert(0, "e2e/lib")
from readme_commands import commands, inventory
from freight_checks import Mismatch
sample = "~~~sh\ncargo xtask same\ncargo xtask \\\n same\n~~~"
try:
    inventory(Path("README.md").read_text() + "\n~~~sh\nrun_unknown_meet run-physical --seed 1\n~~~")
except Mismatch as e:
    print(json.dumps([list(commands(sample)), e.record["field"]]))`;
  const probe = spawnSync("python3", ["-B", "-c", source], { cwd: repo, encoding: "utf8" });
  expect(probe.status, probe.stderr).toBe(0);
  const [lines, reason] = JSON.parse(probe.stdout);
  checked("coverage_occurrences", "source lines", [[2, "cargo xtask same"], [3, "cargo xtask same"]], lines);
  expect(reason).toBe("invocation_identity.unreviewed");
  const first = live.occurrences[0]!;
  const repeat = { ...first, id: "repeat", line: first.line + 1 };
  checked("coverage_occurrences", "repeat", [first.id, "repeat"],
    plan([first, repeat]).filter(r => r.kind === "exact").map(r => r.id));
  expect(() => plan([first, first])).toThrow(/duplicate example/);
  const dropped = structuredClone(proof);
  dropped.occurrences.splice(dropped.occurrences.findIndex(e => e.argv[0] === "run-physical-batch"), 1);
  await refuse("coverage_occurrences", "lost batch", /README occurrences changed/, () => checkInputs(dropped, bytes));

  if (proof.readme.sha256 === "1d033c6b270d5823d49dbc030311221e5d96fe2dca88090bbacb0da282415197") {
    checked("coverage_occurrences", "reviewed inventory", { all: 104, commands: 102, other: 2, exact: 87,
      transformedOnly: 1, nativeOnly: 14, transformed: 6, supplemental: 10, paired: 103, outputFiles: 29 }, totals(proof));
    // Independent digest of the original e39c907 argv, exits, stdout lengths,
    // hashes and literal input bytes. New commands cannot mask a lost one.
    const additions = new Set([
      "corridor", "executed-cut", "executed-resume", "connection-cut", "connection-resume",
      "physical-cut", "physical-resume", "collections", "reserve", "completed",
      "paused", "resumed", "haulage-single", "fuel-single", "through-central",
      "through-no-work", "base-sheet", "work-sheet", "sheet-cut", "sheet-resume",
      "crew-normal", "crew-held-meet", "crew-cut", "crew-resume", "before-work",
      "after-work",
    ]);
    const baseline = proof.runs.filter(r => !additions.has(r.id));
    const files = [...new Set(baseline.flatMap(r => r.inputs))].sort();
    checked("coverage_occurrences", "legacy", [77, 3_996_736, 60], [baseline.length,
      baseline.reduce((n, r) => n + r.bytes, 0), files.length]);
    const sorted = baseline.sort((a, b) => a.args.join("\0") < b.args.join("\0") ? -1 : 1);
    const snapshot = [sorted.map(r => [r.args, r.exit, r.bytes, r.sha256]), files.map(p => [p, proof.files[p]])];
    checked("coverage_occurrences", "legacy bytes", "8fc70ed73450b8083e096184d7008e9626e4bb166f50c9800d75762e9d494e5f",
      fingerprint(JSON.stringify(snapshot)).sha256);
  }
});

test("output_channels", async () => {
  const shortened = proof.runs.filter(r => r.kind === "transformed");
  expect(shortened.map(r => r.source).sort()).toEqual(["completed", "connection-cut", "executed-cut", "paused", "physical-cut", "topology"]);
  for (const projected of shortened) {
    const original = proof.occurrences.find(e => e.id === projected.source)!;
    expect(original.outputs.length).toBeGreaterThan(0);
    expect(projected.outputs).toHaveLength(0);
    expect(projected.args).not.toEqual(original.argv);
    const answer = execute(projected);
    expect(difference(projected, await measure(answer, identify))).toBeNull();
    const full = row(original.id);
    if (!full) {
      expect(original.id).toBe("topology");
      continue;
    }
    const result = execute(full);
    expect(difference(full, await measure(result, identify))).toBeNull();
    for (const path of full.outputs) {
      const changed = structuredClone(result);
      changed.wrote[path]![0] = changed.wrote[path]![0]! ^ 1;
      expect(changed.out).toBe(result.out);
      checked("output_channels", full.id, path, difference(full, await measure(changed, identify)));
    }
  }
  const wrong = structuredClone(proof);
  wrong.runs.find(r => r.kind === "transformed")!.kind = "exact";
  await refuse("output_channels", "stripped flags", /mislabelled recording for stdout-/, () => validate(wrong, stamp));
  const missing = structuredClone(proof);
  const test = missing.runs.find(r => r.inputs.length)!;
  delete test.reads[test.inputs[0]!];
  await refuse("output_channels", "missing input digest", /mislabelled recording/, () => validate(missing, stamp));
  const chain = structuredClone(proof);
  const resumed = chain.runs.find(r => r.previous)!;
  resumed.reads[resumed.args[resumed.args.indexOf("--resume") + 1]!]!.sha256 = "0".repeat(64);
  await refuse("output_channels", "different predecessor", /different input/, () => validate(chain, stamp));
});

test("refusal_is_specific", async () => {
  for (const [id, code] of [["duty", 1], ["yard", 3]] as const) {
    const r = row(id), result = execute(r);
    expect(result.code).toBe(code);
    expect(disposition(r, result)).toBeNull();
    expect(difference(r, await measure(result, identify))).toBeNull();
    const other = execute(row(id === "duty" ? "yard" : "duty"));
    checked("refusal_is_specific", id, "unexpected refusal reason", disposition(r, { ...other, code }));
    checked("refusal_is_specific", id, "missing typed diagnostic", disposition(r, { code, out: "", err: "missing file" }));
    expect(disposition(r, { ...result, code: 134 })).toMatch(/^exit:/);
    expect(difference(r, await measure({ ...result, err: "unrelated" }, identify))).toBe("stderr");
  }
});

test("recording_version_pair", async () => {
  await checkInputs(proof, bytes);
  const results: Observation[] = [];
  await replay(proof, async (args, files) => run(engine, args, files), () => true, (i, o) => { results[i] = o; });
  const failures = results.flatMap((o, i) => o.mismatch || o.blocked || !o.actual ? [[proof.runs[i]!.id, o]] : []);
  checked("recording_version_pair", "Wasm against recorded native", [], failures);
  expect(results.length).toBe(proof.runs.length);
  const different = Uint8Array.from(bytes);
  different[different.length - 1] = different.at(-1)! ^ 1;
  await refuse("recording_version_pair", "engine", /Unexpected engine version/, () => checkInputs(proof, different));
  const source = structuredClone(proof);
  source.occurrences[0]!.line++;
  await refuse("recording_version_pair", "source only", /README occurrences changed/, () => checkInputs(source, bytes));
  const wrong = structuredClone(proof);
  wrong.files[Object.keys(wrong.files)[0]!] += " ";
  await refuse("recording_version_pair", "scenario", /different input/, () => validate(wrong, stamp));
  const mixed = structuredClone(proof);
  mixed.runs.pop();
  await refuse("recording_version_pair", "older roster", /Incomplete comparison roster/, () => validate(mixed, stamp));
  const claims = ["src/home.ts", "src/chapter/proof.ts", "src/chapter/kernel.ts", "src/clock.ts", "scripts/share.ts"];
  for (const path of claims) expect(readFileSync(join(repo, "web", path), "utf8")).not.toMatch(/77 of 77|2,406 tests|178 bugs|178<\/b><h4>planted/);
}, 60_000);

test("rerun_releases_failed_load", async () => {
  let attempts = 0, resumed = 0;
  const recordings = sharedRecording(async () => {
    if (++attempts === 1) throw Error("HTTP 503");
    return proof;
  });
  const wall = recordings.read(), editor = recordings.read();
  expect(wall).toBe(editor);
  await refuse("rerun_releases_failed_load", "outage", /HTTP 503/, () => wall);
  recordings.retryWith(() => { resumed++; });
  const retry = recordings.read();
  expect(retry).not.toBe(wall);
  expect(await retry).toBe(proof);
  expect(await recordings.read()).toBe(proof);
  checked("rerun_releases_failed_load", "loads and peer retries", [2, 1], [attempts, resumed]);
});

test("parity_late_answer", async () => {
  const sequence = attempts();
  const original = sequence.begin();
  const pending = Promise.withResolvers<void>();
  const shown: string[] = [];
  const first = row("yard"), second = row("duty");
  const old = replay({ ...proof, runs: [first] }, async () => {
    await pending.promise;
    return execute(first);
  }, original.active, () => shown.push(first.id));
  const current = sequence.begin();
  await replay({ ...proof, runs: [second] }, async () => execute(second),
    current.active, (_, o) => { if (o.actual && !o.mismatch) shown.push(second.id); });
  pending.resolve();
  await old;
  checked("parity_late_answer", "only latest", [second.id], shown);
  current.end();
  expect(current.active()).toBe(false);
  const last = sequence.begin();
  const failures: Observation[] = [];
  await refuse("parity_late_answer", "timeout", /timed out/, () =>
    replay({ ...proof, runs: [second] }, async () => { throw Error("Engine reply timed out."); },
      last.active, (_, o) => failures.push(o)));
  expect(failures).toHaveLength(1);
  expect(failures[0]?.mismatch).toContain("timed out");
  expect(failures[0]?.actual).toBeUndefined();
});
