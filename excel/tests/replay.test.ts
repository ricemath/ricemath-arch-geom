import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { type LoadedModule, load } from "../../wasm/js/arch-geom.js";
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
// New references use exact rational and numpy bounds rather than C bit records.
async function polygonToolReferences(module: LoadedModule): Promise<Set<string>> {
  const seen = new Set<string>();
  for (const name of ["polygon_triangulate", "polygon_clip_half_plane", "polygon_clip_convex"]) {
    const text = await readFile(`tests/data/polygon_tools/${name}.tsv`, "utf8");
    for (const line of text
      .split("\n")
      .filter((l) => l && !l.startsWith("#"))
      .slice(1)) {
      const fields = line.split("\t");
      const rings = (fields[3] ?? "").split(";").map((r) => (r ? r.split(",").map(Number) : []));
      const v = rings[0] ?? [];
      const c = rings[1] ?? [];
      let values: number[];
      if (name === "polygon_triangulate") {
        const triangles = bindings.polygonTriangulate(pairs(v));
        let area = 0;
        for (const tri of triangles) {
          const p = tri.flatMap((i) => v.slice(i * 2, i * 2 + 2));
          area += module.f64.polygonProps(p).area;
        }
        values = [triangles.length, area];
      } else {
        const result =
          name === "polygon_clip_half_plane"
            ? bindings.polygonClipHalfPlane(pairs(v), [c.slice(0, 2)], [c.slice(2)])
            : bindings.polygonClipConvex(pairs(v), pairs(c));
        values = result[0]?.[0] === false ? [0] : [result.length, ...result.flat().map(Number)];
      }
      const got = values[Number(fields[4])];
      assert.ok(got !== undefined);
      const oracle = Number(fields[6]),
        coarse = Number(fields[9]);
      const bound = Number(fields[8]) * 2 ** -52 * Number(fields[7]);
      assert.ok(Math.abs(got - oracle) <= bound, line);
      assert.ok(Math.abs(got - coarse) <= bound + Math.abs(oracle - coarse), line);
      seen.add(name);
    }
  }
  const v = [
    [0, 0],
    [2, 0],
    [0, 2],
  ];
  assert.deepEqual(bindings.polygonTriangulate(v), [[0, 1, 2]]);
  assert.deepEqual(bindings.polygonClipHalfPlane(v, [[3, 0]], [[3, 1]]), v);
  assert.deepEqual(bindings.polygonClipConvex(v, v), v);
  assert.deepEqual(bindings.polygonClipHalfPlane(v, [[0, 0]], [[0, 1]]), [[false]]);
  assert.throws(() => bindings.polygonTriangulate([[0, 0]]), /#NUM!/);
  assert.throws(() => bindings.polygonClipHalfPlane(v, [[0, 0]], [[0, 0]]), /#NUM!/);
  assert.throws(() => bindings.polygonClipConvex(v, [[0, 0]]), /#NUM!/);
  return seen;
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
  for (const name of Object.keys(module.f64).filter((name) => name !== "call")) {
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
      assert.deepEqual(flat.map(bits), expected.split(","), context);
    } else {
      const pattern = (Number(status) & 255) === 1 ? `invalid input ${field}:` : "no value:";
      assert.throws(invoke, new RegExp(`^Error: #NUM! ${pattern}`), context);
    }
    seen.push(`${name}\t${label}`);
  }
  assert.deepEqual(seen.sort(), (await fixtures()).sort());
  const polygonSeen = await polygonToolReferences(module);
  for (const name of module.functionNames)
    assert.ok(
      seen.some((key) => key.startsWith(`${name}\t`)) || polygonSeen.has(name),
      `no replay: ${name}`,
    );
  console.log("Excel replay:", seen.length, "f64 fixture rows with equal bits; 0 unbound rows");
});
