import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/arch-geom.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as bindings from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

function member(name: string): string {
  return name.replace(/_([a-z])/g, (_, letter: string): string => letter.toUpperCase());
}
function pairs(values: number[]): number[][] {
  return Array.from({ length: values.length / 2 }, (_, i) => values.slice(i * 2, i * 2 + 2));
}
function argumentsFor(name: string, a: number[]): unknown[] {
  switch (name) {
    case "polygon_props":
      return [pairs(a)];
    case "polygon_volume_under_plane":
      return [pairs(a.slice(3)), ...a.slice(0, 3)];
    case "polygon_with_holes_props": {
      const rings: number[][] = [];
      for (let i = 0; i < a.length;) {
        const n = a[i++];
        assert.ok(n !== undefined);
        rings.push(a.slice(i, i + n * 2));
        i += n * 2;
      }
      return [pairs(rings.shift() ?? []), rings];
    }
    case "stair_check":
      return [...a.slice(0, 2), [a.slice(2)]];
    case "finite_overhang_shade":
      return [[a.slice(0, 4)], ...a.slice(4)];
    case "grid_volume":
      return [[a.slice(4)], ...a.slice(0, 4)];
    case "truncated_prism_volume":
      return [pairs(a.slice(0, 6)), [a.slice(6)]];
    default:
      return a;
  }
}
function requireBinding(name: string, exports: object): void {
  assert.equal(typeof Reflect.get(exports, name), "function", `missing custom function: ${name}`);
}
await test("missing wrapper binding names its member", (): void => {
  assert.throws(() => {
    requireBinding("arcFromChordRise", {});
  }, /arcFromChordRise/);
  assert.deepEqual(numbers("-"), []);
});
await test("every f64 wrapper member and fixture replays through Excel", async (): Promise<void> => {
  const rows = await results();
  const path = process.env.RICEMATH_ARCH_GEOM_WASM;
  assert.ok(path, "RICEMATH_ARCH_GEOM_WASM is not set");
  const module = await load(await readFile(path));
  setEngine(module);
  setErrorFactory((code, message) => new Error(`${code} ${message}`));
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const name of Object.keys(module.f64).filter((name) => name !== "call")) {
    requireBinding(name, bindings);
    assert.match(
      source,
      new RegExp(`@customfunction ${name.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase()}\\b`),
    );
  }
  const seen: string[] = [];
  const covered = new Set<string>();
  for (const row of rows) {
    const [, , id, label, args, expected, status, field] = row;
    assert.ok(args && expected && status && field && label);
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    const fn = Reflect.get(bindings, member(name)) as (...args: unknown[]) => unknown;
    requireBinding(member(name), bindings);
    const invoke = (): unknown => fn(...argumentsFor(name, numbers(args)));
    const context = `${name} ${label}`;
    if (Number(status) === 0) {
      const value = invoke();
      const flat = (Array.isArray(value) ? value.flat() : [value]) as (number | boolean)[];
      assert.deepEqual(
        flat.map((v) => bits(Number(v))),
        expected.split(","),
        context,
      );
    } else {
      assert.throws(
        invoke,
        (error: unknown): boolean => {
          assert.ok(error instanceof Error, context);
          assert.match(error.message, /^#NUM! /, context);
          if ((Number(status) & 255) === 1) assert.ok(error.message.includes(field), context);
          return true;
        },
        context,
      );
    }
    seen.push(`${name}\t${label}`);
    covered.add(member(name));
  }
  assert.deepEqual(seen.sort(), (await fixtures()).sort());
  for (const name of Object.keys(module.f64).filter((name) => name !== "call"))
    assert.ok(covered.has(name), `no replay: ${name}`);
  console.log(
    `Excel replay: ${String(seen.length)} f64 fixture rows with equal bits; 0 unbound rows`,
  );
});
