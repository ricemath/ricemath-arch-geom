import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/arch-geom.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { pitchAngle, pitchFromAngle, rafterLength, slopeFactor } from "../src/functions.ts";

const wasmPath = process.env["RICEMATH_ARCH_GEOM_WASM"];

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("the functions of the pitch row equal the wrapper bit for bit", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_ARCH_GEOM_WASM is not set");
  const module = await load(await readFile(wasmPath));
  setEngine(module);
  const f = module.f64;
  const bits = (x: number): bigint => new DataView(new Float64Array([x]).buffer).getBigUint64(0);
  const pairs: [number, number][] = [
    [pitchAngle(6, 12), f.pitchAngle(6, 12)],
    [pitchAngle(0, 3), f.pitchAngle(0, 3)],
    [pitchFromAngle(0.5), f.pitchFromAngle(0.5)],
    [slopeFactor(0.75), f.slopeFactor(0.75)],
    [rafterLength(12, 0.5), f.rafterLength(12, 0.5)],
  ];
  for (const [actual, expected] of pairs) {
    assert.equal(bits(actual), bits(expected));
  }
});

await test("an invalid input throws #NUM! naming the input", (): void => {
  setErrorFactory((code, message) => new Error(`${code} ${message}`));
  assert.throws(() => pitchAngle(1, 0), /^Error: #NUM! .*run/);
  assert.throws(() => slopeFactor(-1), /^Error: #NUM! .*pitch/);
});

await test("other exceptions pass through call unchanged", (): void => {
  const failure = new TypeError("other");
  assert.throws(
    () =>
      call((): number => {
        throw failure;
      }),
    failure,
  );
});
