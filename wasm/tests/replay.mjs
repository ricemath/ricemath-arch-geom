// Replay the native R records, retaining every f64 bit (including NaN payloads).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ArchGeomError } from '../js/arch-geom.js';
import { referenceNames } from './polygon-tools.mjs';

const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/arch-geom.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
function decode(hex) {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
function bits(value) {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}
const unpack = text => text === '-' ? [] : text.split(',').map(decode);
const lines = readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
const end = lines.pop()?.match(/^END (\d+)$/);
assert(end, 'missing END count');
let differences = 0;
const seen = new Set();
for (const line of lines) {
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R record columns');
  const [tag, type, id, label, args, expected, status, field] = fields;
  assert.equal(tag, 'R');
  assert(['f64', 'f32'].includes(type), 'precision');
  assert.match(id, /^(0|[1-9]\d*)$/);
  const name = m.functionNames[Number(id)];
  assert(name, `unknown function ${id}`);
  seen.add(`${type}:${id}`);
  let actual = '-', code = 0, input = '-';
  try {
    actual = m[type].call(name, unpack(args)).map(bits).join(',') || '-';
  } catch (error) {
    if (!(error instanceof ArchGeomError)) throw error;
    code = error.status;
    input = error.input || '-';
  }
  if (actual !== expected || String(code) !== status || input !== field) {
    if (differences++ < 20) console.error(`${type} ${name} ${label}: expected ${status}/${field}/${expected}; got ${code}/${input}/${actual}`);
  }
}
assert.equal(lines.length, Number(end[1]), 'END count differs');
for (const type of ['f64', 'f32']) for (const id of m.functionNames.keys()) {
  assert(seen.has(`${type}:${id}`) || referenceNames.has(m.functionNames[id]), `no fixture line for ${type} function ${id}`);
}
assert.equal(differences, 0, 'fixture differences');
for (const f of [m.f64, m.f32]) {
  assert.deepEqual([f.rafterLength(4, 0.5)].map(bits), f.call('rafter_length', [4, 0.5]).map(bits));
  assert.deepEqual(Object.values(f.stairLayout(3, 0.2, 0.3)).map(bits),
    f.call('stair_layout', [3, 0.2, 0.3]).map(bits));
  assert.deepEqual(Object.values(f.rampCheck(1, 10, 0.2, 2)).map(Number).map(bits),
    f.call('ramp_check', [1, 10, 0.2, 2]).map(bits));
}
console.log(`wasm replay: ${lines.length} fixture rows with equal bits`);
