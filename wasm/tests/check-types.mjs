// Declaration parity with the runtime module, using only Node's standard library.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as api from '../js/arch-geom.js';

const source = readFileSync(new URL('../js/arch-geom.js', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/arch-geom.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(pkg.private, undefined, 'the npm package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
assert(!/\bexport\s*(?:\{|default\b)/.test(source), 'unsupported export form');
const names = text => [...text.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm)]
  .map(match => match[1]).sort();
assert.deepEqual(names(source), Object.keys(api).sort(), 'JavaScript exports');
assert.deepEqual(names(types), Object.keys(api).sort(), 'declaration value exports');
const body = types.match(/export interface Functions \{([\s\S]*?)^\}/m);
assert(body, 'Functions declaration');
const members = [...new Set([...body[1].matchAll(/^  (\w+)\(/gm)].map(match => match[1]))].sort();
const m = await api.load(readFileSync(process.argv[2] ?? 'target/wasm/arch-geom.wasm'));
assert.deepEqual(members, Object.keys(m.f64).sort(), 'Functions members');
assert.deepEqual(members, Object.keys(m.f32).sort(), 'f32 Functions members');
console.log(`types check: ${names(types).length} value exports and ${members.length} Functions members`);
