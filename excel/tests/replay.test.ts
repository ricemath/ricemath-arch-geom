import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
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
    case "polygon_clip_half_plane":
      return [pairs(a.slice(4)), [a.slice(0, 4)]];
    case "polygon_clip_convex": {
      const n = a[0] ?? 0;
      return [pairs(a.slice(1, 1 + n * 2)), pairs(a.slice(2 + n * 2))];
    }
    case "polygon_offset":
      return [pairs(a.slice(2)), a[0], a[1]];
    case "polygon_triangulate":
      return [pairs(a)];
    case "stair_check":
      return [...a.slice(0, 2), [a.slice(2)]];
    case "stair_design":
      return [...a.slice(0, 3), a.slice(3, 9), ...a.slice(9)];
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
await test("absent bit fields and signed zero decode exactly", (): void => {
  assert.deepEqual(numbers("-"), []);
  assert.deepEqual(numbers(bits(-0)), [-0]);
  assert.throws(() => numbers("invalid"));
});
await test("every f64 member and fixture replays through Excel", async (): Promise<void> => {
  const rows = await results();
  const path = process.env.RICEMATH_ARCH_GEOM_WASM;
  assert.ok(path, "RICEMATH_ARCH_GEOM_WASM is not set");
  const module = await load(await readFile(path));
  setEngine(module);
  setErrorFactory((code, message) => new Error(`${code} ${message}`));
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  // Excel cells carry numbers; named single-precision and bigint forms belong to the JS API.
  for (const name of Object.keys(module.f64).filter(
    (name) => name !== "call" && !/(?:F32|Ratio)$/.test(name),
  )) {
    assert.equal(
      typeof Reflect.get(bindings, name),
      "function",
      `missing custom function: ${name}`,
    );
    const id = name.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase();
    assert.ok(source.includes(`@customfunction ${id}\n`), id);
  }
  const grid = [
    [1, 1],
    [1, 1],
  ];
  for (const n of [NaN, Infinity, -1, 1, 2.5, 4294967296])
    assert.throws(() => bindings.gridVolume(grid, n, 1, 1, 0), /#NUM! .*columns/);
  const seen: string[] = [];
  for (const row of rows) {
    const [, , id, label, args, expected, status, field] = row;
    assert.ok(args && expected && status && field && label);
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    const fn = Reflect.get(bindings, member(name)) as (...args: unknown[]) => unknown;
    const invoke = (): unknown => fn(...argumentsFor(name, numbers(args)));
    const context = `${name} ${label}`;
    if (Number(status) === 0) {
      const value = invoke();
      const flat = (Array.isArray(value) ? value.flat() : [value]) as (number | boolean)[];
      assert.deepEqual(flat.map(bits), expected === "-" ? [] : expected.split(","), context);
    } else {
      const pattern = (Number(status) & 255) === 1 ? `invalid input ${field}:` : "no value:";
      assert.throws(invoke, new RegExp(`^Error: #NUM! ${pattern}`), context);
    }
    seen.push(`${name}\t${label}`);
  }
  const toolsFolder = new URL("../../tests/data/polygon_tools/", import.meta.url);
  const toolRows: string[] = [];
  for (const file of (await readdir(toolsFolder)).filter((f) => f.endsWith(".tsv"))) {
    const text = await readFile(new URL(file, toolsFolder), "utf8");
    for (const m of text.matchAll(/^(?!#|function\t)([^\t\n]+)\t[^\t]*\t([^\t]*)/gm))
      toolRows.push(`${String(m[1])}\t${String(m[2])}`);
  }
  assert.deepEqual(seen.sort(), [...(await fixtures()), ...toolRows].sort());
  for (const name of module.functionNames)
    assert.ok(
      seen.some((key) => key.startsWith(`${name}\t`)),
      `no replay: ${name}`,
    );
  console.log("Excel replay:", seen.length, "f64 fixture rows with equal bits; 0 unbound rows");
});
