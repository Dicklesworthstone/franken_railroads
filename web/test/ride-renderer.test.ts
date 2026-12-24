/** Controlled shader submissions. The loopback tests separately check actual
 * GPU submission and pixels. */
import { expect, test } from "bun:test";
import { compileLayouts } from "../src/ride/session";

test("ride_first_picture waits for the other shader layouts if one fails", async () => {
  const first = { frustumCulled: true }, slow = { frustumCulled: true };
  const layouts = new Map([["first", first], ["slow", slow]]);
  const trouble = Error("shader rejected");
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const calls: boolean[] = [];
  const result = compileLayouts(layouts, new AbortController().signal, async mesh => {
    calls.push(mesh.frustumCulled);
    if (mesh === first) throw trouble;
    await held;
  }).then(() => null, e => e);
  try {
    const pending = Symbol("pending");
    const check = await Promise.race([result, Bun.sleep(0).then(() => pending)]);
    expect(calls).toEqual([false, false]);
    expect(first.frustumCulled).toBe(true);
    expect(slow.frustumCulled).toBe(false);
    expect(check).toBe(pending);
  } finally {
    release();
  }
  expect(await result).toBe(trouble);
  expect(slow.frustumCulled).toBe(true);
  console.log("ride_first_picture one rejected compile, one held, both culling flags restored before fallback");
});

test("ride_first_picture limits shader concurrency and stops before submitting a cancelled layout", async () => {
  const layouts = new Map(Array.from({ length: 19 }, (_, i) => [String(i), { i, frustumCulled: i % 2 === 1 }] as const));
  const controller = new AbortController();
  const seen: number[] = [];
  let release!: () => void;
  const hold = new Promise<void>(resolve => { release = resolve; });
  const result = compileLayouts(layouts, controller.signal, async mesh => {
    seen.push(mesh.i);
    await hold;
  });
  const reason = Error("ride left");
  controller.abort(reason);
  release();
  await expect(result).rejects.toBe(reason);
  expect(seen).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  for (const mesh of layouts.values()) expect(mesh.frustumCulled).toBe(mesh.i % 2 === 1);
  console.log("ride_first_picture cancelled 8 in flight, submitted none of the 11 waiting layouts");
});
