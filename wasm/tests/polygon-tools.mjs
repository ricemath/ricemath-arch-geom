// Given generated polygon references, when each precision runs, then O and X bounds hold.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ArchGeomError } from '../js/arch-geom.js';
const module = await load(readFileSync('target/wasm/arch-geom.wasm'));
export const referenceNames = new Set();
export function replay(f, narrow = false, invoke) {
  let checked = 0;
  for (const name of ['polygon_triangulate', 'polygon_clip_half_plane', 'polygon_clip_convex']) {
    const text = readFileSync(`tests/data/polygon_tools/${name}.tsv`, 'utf8');
    for (const line of text.split('\n').filter(l => l && !l.startsWith('#')).slice(1)) {
      const fields = line.split('\t');
      const rings = fields[3].split(';').map(r => r ? r.split(',').map(Number) : []);
      let got;
      if (invoke) { got = invoke(name, rings); }
      else if (name === 'polygon_triangulate') {
        const result = f.polygonTriangulate(rings[0]);
        let area = 0;
        for (const tri of result.triangles) {
          const points = tri.flatMap(i => rings[0].slice(i * 2, i * 2 + 2));
          area += f.polygonProps(points).area;
        }
        got = [result.count, area];
      } else {
        const result = name === 'polygon_clip_half_plane'
          ? f.polygonClipHalfPlane(rings[0], rings[1].slice(0, 2), rings[1].slice(2))
          : f.polygonClipConvex(rings[0], rings[1]);
        got = [result.count, ...result.vertices.flat()];
      }
      const value = got[Number(fields[4])], oracle = Number(fields[6]), coarse = Number(fields[9]);
      const bound = Number(fields[8]) * (narrow ? 2 ** -23 : 2 ** -52) * Number(fields[7]);
      assert(Math.abs(value - oracle) <= bound, `${name} ${fields[2]} O: ${value}`);
      assert(Math.abs(value - coarse) <= bound + Math.abs(oracle - coarse), `${name} X`);
      checked++;
      referenceNames.add(name);
    }
  }
  assert(checked > 0);
  return checked;
}
for (const [f, narrow] of [[module.f64, false], [module.f32, true]]) {
  console.log(`polygon tools ${narrow ? 'f32' : 'f64'}: ${replay(f, narrow)} reference rows`);
  assert.throws(() => f.polygonTriangulate([0, 0]), ArchGeomError);
  assert.throws(() => f.polygonClipHalfPlane([0,0,2,0,0,2], [0,0], [0,0]), ArchGeomError);
  assert.throws(() => f.polygonClipConvex([0,0,2,0,0,2], [0,0]), error => error instanceof ArchGeomError && error.status === 513 && error.input === 'clip');
  assert.deepEqual(f.polygonTriangulate([0,0,2,0,0,2]), { count: 1, triangles: [[0,1,2]] });
  assert.deepEqual(f.polygonClipHalfPlane([0,0,2,0,0,2], [3,0], [3,1]), { count: 3, vertices: [[0,0],[2,0],[0,2]] });
  assert.deepEqual(f.polygonClipConvex([0,0,2,0,0,2], [0,0,2,0,0,2]), { count: 3, vertices: [[0,0],[2,0],[0,2]] });
}
