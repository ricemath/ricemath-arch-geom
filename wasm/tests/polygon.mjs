// The four polygon tools of the WebAssembly module against the reference tables of tests/data,
// read in place, at the tolerance of each table (abs(y-o) <= k * eps * max(1, abs(o))).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ArchGeomError, STATUS } from '../js/arch-geom.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/arch-geom.wasm'));
const numbers = text => text.split(',').filter(v => v !== '').map(Number);
const table = name => readFileSync(new URL(`../../tests/data/polygon_tools/${name}.tsv`, import.meta.url), 'utf8')
  .split('\n').filter(line => line && !line.startsWith('#') && !line.startsWith('function\t'))
  .map(line => line.split('\t'));
const call = {
  polygon_clip_half_plane: (f, ring, other) => f.polygonClipHalfPlane(...numbers(other), ring),
  polygon_clip_convex: (f, ring, other) => f.polygonClipConvex(ring, numbers(other)),
  polygon_offset: (f, ring, other) => f.polygonOffset(...numbers(other), ring),
  polygon_triangulate: (f, ring) => f.polygonTriangulate(ring),
};
// The table of the triangulation has the triangle count, then the sum of the triangle areas.
function triangulated(flat, indices) {
  let area = 0;
  for (let t = 0; t < indices.length; t += 3) {
    const [a, b, c] = indices.slice(t, t + 3).map(i => [flat[2 * i], flat[2 * i + 1]]);
    area += Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2;
  }
  return [indices.length / 3, area];
}
let rows = 0;
for (const name of Object.keys(call)) {
  const cases = new Map();
  for (const [, , label, args, index, error, o, scale, k] of table(name)) {
    assert.equal(error, '-', `${name} ${label}: the table has no error rows`);
    const key = `${label}|${args}`;
    if (!cases.has(key)) cases.set(key, { args, label, rows: [] });
    cases.get(key).rows.push([Number(index), Number(o), Number(k), Number(scale)]);
  }
  for (const { args, label, rows: expected } of cases.values()) {
    const [ring, other = ''] = args.split(';');
    const result = call[name](m.f64, numbers(ring), other);
    const values = name === 'polygon_triangulate' ? triangulated(numbers(ring), result) : [result.length / 2, ...result];
    for (const [index, o, k, scale] of expected) {
      const y = values[index];
      assert(Math.abs(y - o) <= k * Number.EPSILON * scale,
        `${name} ${label} [${index}]: ${y} against ${o}`);
      rows += 1;
    }
  }
}
// One invalid input for each function gives the invalid input error of the module, in both precisions.
const square = [0, 0, 4, 0, 4, 4, 0, 4];
const invalid = [
  [f => f.polygonClipHalfPlane(1, 1, 1, 1, square), 'line_end'],
  [f => f.polygonClipConvex(square, [0, 0, 4, 0, 2, 0.0]), 'clip'],
  [f => f.polygonOffset(1, 0.5, square), 'miter_limit'],
  [f => f.polygonTriangulate([0, 0, 1, 0]), 'vertices'],
];
for (const f of [m.f64, m.f32]) {
  for (const [run, input] of invalid) {
    assert.throws(run.bind(null, f), e => e instanceof ArchGeomError
      && (e.status & 255) === STATUS.INVALID_INPUT && e.input === input, input);
  }
}
console.log(`wasm polygon tools: ${rows} reference rows within tolerance, ${invalid.length} invalid inputs`);
