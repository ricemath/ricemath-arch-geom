import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/arch-geom.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_ARCH_GEOM_WASM;
const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
type Fn = (...args: number[]) => (number | boolean | string | Error)[][];
const lookup = (name: string): Fn => {
  const found = (functions as unknown as Record<string, Fn | undefined>)[name];
  assert.ok(found !== undefined, `${name} is not exported`);
  return found;
};
const camel = (snake: string): string =>
  snake.replace(/_([a-z0-9])/g, (_m, c: string) => c.toUpperCase());
const bits = (x: number): bigint => new DataView(new Float64Array([x]).buffer).getBigUint64(0);

assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_ARCH_GEOM_WASM is not set");
setEngine(await load(await readFile(wasmPath)));
setErrorFactory((code, message) => new Error(`${code} ${message}`));

await test("the _U functions agree with the reference table", async (): Promise<void> => {
  const lines = (await readFile(table, "utf8")).split("\n").filter((l) => l !== "");
  assert.ok(lines.length > 0);
  for (const line of lines) {
    const [name = "", xs = "", us = "", value = "", sd = ""] = line.split("\t");
    const x = xs.split(",").map(Number);
    const u = us.split(",").map(Number);
    const [[got, gotSd, note]] = lookup(`${camel(name)}U`)(...x, ...u) as [
      [number, number, string],
    ];
    const [[plain]] = [[lookup(camel(name))(...x)]] as unknown as [[number]];
    assert.equal(bits(got), bits(plain), `${name} value bits`);
    assert.ok(Math.abs(got - Number(value)) <= 1e-9 * Math.abs(Number(value)), `${name} value`);
    assert.ok(Math.abs(gotSd - Number(sd)) <= 1e-9 * Math.abs(Number(sd)), `${name} std_dev`);
    assert.equal(note, "", `${name} note`);
  }
});

await test("an empty standard deviation counts as 0 and gives std_dev 0", (): void => {
  const [[value, sd]] = functions.pitchAngleU(1, 2, "" as unknown as number, 0) as [
    [number, number],
  ];
  assert.equal(bits(value), bits(functions.pitchAngle(1, 2) as number));
  assert.equal(sd, 0);
});

await test("a multi-output function gives one row for each output", (): void => {
  const rows = functions.hipValleyU(3, 0.5, 0.75, 0.01, 0, 0);
  assert.equal(rows.length, 5);
  for (const r of rows) assert.equal(r.length, 3);
});

await test("a bad standard deviation is a #NUM! error that names std_dev", (): void => {
  assert.throws(() => functions.pitchAngleU(1, 2, -1, 0), /^Error: #NUM! .*(std_?dev|stdDev)/i);
});

await test("a nominal value outside the range is an error as in the plain call", (): void => {
  assert.throws(() => functions.pitchAngleU(1, 0, 0, 0), /^Error: #NUM! .*run/);
});

await test("near the limit the full result comes with a near_limit note", (): void => {
  const [[, , note]] = functions.pitchAngleU(1, 0.01, 0, 0.01) as [[number, number, string]];
  assert.match(note, /^near_limit/);
});
