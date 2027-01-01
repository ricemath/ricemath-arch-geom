// Given the shared table, every available form has a call or a documented ABI reason.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, ArchGeomError } from '../js/arch-geom.js';

const root = new URL('../../', import.meta.url);
const table = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trim().split('\n');
const columns = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const source = readFileSync(new URL('../js/arch-geom.js', import.meta.url), 'utf8');
const parameters = Object.fromEntries([...source.matchAll(/\["(\w+)", "(\w+)", "([^"]+)"\]/g)]
  .map(([, , name, params]) => [name, params.split(' ')]));
const records = readFileSync('target/wasm/fixture_results.tsv', 'utf8').split('\n').map(l => l.split('\t'));
const bitsView = new DataView(new ArrayBuffer(8));
const decode = hex => { bitsView.setBigUint64(0, BigInt('0x' + hex), true); return bitsView.getFloat64(0, true); };
const exceptions = page.match(/<!-- BEGIN GENERATED NUMBER FORM EXCEPTIONS -->([\s\S]*?)<!-- END GENERATED NUMBER FORM EXCEPTIONS -->/);
assert(exceptions, 'missing ABI exception section');
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/arch-geom.wasm'));
const outcome = fn => {
  try { return { value: fn() }; }
  catch (error) {
    if (!(error instanceof ArchGeomError)) throw error;
    return { error: error.status & 255 };
  }
};
const member = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

function example(row) {
  const raw = row.example.replace(/_f64|(?<=\d)_(?=\d)/g, '');
  if (!raw) {
    const id = m.functionNames.indexOf(row.function);
    const record = records.find(r => r[0] === 'R' && r[1] === 'f64' && Number(r[2]) === id && r[6] === '0');
    assert(record, `${row.function}: no example or successful fixture`);
    const values = record[4].split(',').map(decode);
    const params = parameters[row.function];
    if (params.some(p => p.startsWith('#'))) {
      const n = values[0] * 2;
      return [values.slice(1, n + 1), values.slice(n + 2)];
    }
    const tail = params.findIndex(p => p.startsWith('..'));
    return tail < 0 ? values : [...values.slice(0, tail), values.slice(tail)];
  }
  if (row.function === 'grid_volume') {
    const [, value, count, rest] = raw.match(/^&\[([\d.]+); (\d+)\], (.*)$/);
    return [...rest.split(',').map(Number), Array(Number(count)).fill(Number(value))];
  }
  if (row.function === 'polygon_volume_under_plane') {
    const [ring, ...rest] = raw.split(']],');
    return [...rest.join(',').split(',').map(Number), [...ring.matchAll(/-?\d+(?:\.\d+)?/g)].map(m => Number(m[0]))];
  }
  if (row.function === 'window_grid_shade') {
    const scalar = [...raw.matchAll(/(?:^|[:,])\s*(-?\d+(?:\.\d+)?)/g)].map(m => Number(m[1]));
    const [projection, gap, left, right, fin, columns, rows, width, height, sx, sy, vertical, horizontal] = scalar;
    return [projection, gap, left, right, fin, width, height, sx, sy, columns, rows, vertical, horizontal];
  }
  const cleaned = raw.replace(/, &mut .*$/, '').replace('RoofKind::Gable', '0');
  return [...cleaned.matchAll(/(?:^|[:,])\s*(-?\d+(?:\.\d+)?)/g)].map(m => Number(m[1]));
}

test('table coverage and examples of every form', () => {
  for (const row of rows) {
    if (row.f32 === '-' && row.ratio === '-') continue;
    const name = member(row.function);
    if (!m.functionNames.includes(row.function)) {
      assert(page.includes(row.function), `${name}: no binding or page reason`);
      continue;
    }
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[column] === '-') {
        assert.equal(m.f64[name + suffix], undefined);
        continue;
      }
      if (!m.f64[name + suffix]) {
        assert.equal(suffix, 'Ratio', `${name + suffix}: a carried f32 form is missing`);
        assert(exceptions[1].includes(`\`${name + suffix}\``), `${name + suffix}: no ABI reason`);
        continue;
      }
      const args = example(row);
      const plain = m.f64[name](...args);
      if (suffix === 'F32') {
        assert.deepEqual(m.f64[name + suffix](...args), m.f32[name](...args.map(value => typeof value === "number" ? Math.fround(value) : value.map(Math.fround))));
      } else {
        const ratios = args.map((x, i) => Number.isInteger(x) && i % 2 === 0
          ? BigInt(x) : { num: BigInt(x * 1048576), den: 1048576n });
        const got = m.f64[name + suffix](...ratios);
        const whole = args.map(Math.trunc);
        const integer = outcome(() => m.f64[name + suffix](...whole.map(BigInt)));
        if ('value' in integer && typeof integer.value === 'object' && 'num' in integer.value)
          integer.value = Number(integer.value.num) / Number(integer.value.den);
        assert.deepEqual(integer, outcome(() => m.f64[name](...whole)), `${name}: integer inputs`);
        assert.deepEqual(typeof got === 'object' && 'num' in got ? Number(got.num) / Number(got.den) : got, plain);
        assert.throws(() => m.f64[name + suffix]({ num: 1n, den: 0n }, ...ratios.slice(1)), ArchGeomError);
        assert.throws(() => m.f64[name + suffix](1n << 63n, ...ratios.slice(1)), ArchGeomError);
        if (row.ratio === 'rounded') {
          assert.throws(() => m.f64[name + suffix](9007199254740993n, ...ratios.slice(1)), ArchGeomError);
        }
      }
    }
  }
});

test('integer precision, exact ratios, overflow and malformed arguments', () => {
  assert.throws(() => m.f64.rafterLengthRatio(9007199254740993n, 0n), ArchGeomError);
  assert.deepEqual(m.f64.averageEndAreaVolumeRatio(9007199254740993n, 9007199254740993n, 1n),
    { num: 9007199254740993n, den: 1n });
  assert.deepEqual(m.f64.gableEndAreaRatio(8n, { num: 1n, den: 2n }), { num: 8n, den: 1n });
  assert.throws(() => m.f64.rafterLengthF32(1e40, 0), ArchGeomError);
  for (const bad of [1, null, {}, { num: 1n, den: 0n }, { num: 1, den: 2 }, -(1n << 63n) - 1n])
    assert.throws(() => m.f64.pitchAngleRatio(bad, 1n), ArchGeomError);
  assert.throws(() => m.f64.pitchAngleRatio(1n), ArchGeomError);
  assert.equal(m.f64.pitchAngleRatio(1n, 1n), m.f64.pitchAngle(1, 1));
});

test('exact signs, 128-bit results, rounded fractions and both namespaces', () => {
  const max = (1n << 63n) - 1n;
  assert.deepEqual(m.f64.averageEndAreaVolumeRatio(max, max, 2n), { num: max * 2n, den: 1n });
  assert.deepEqual(m.f64.winderClearHeightRatio(1n, 2n, 1n, 1n), { num: -1n, den: 1n });
  assert.equal(m.f64.pitchAngleRatio({ num: -1n, den: -2n }, 1n),
    m.f64.pitchAngle(0.5, 1));
  for (const [name, args] of [['pitchAngleRatio', [1n, 2n]], ['gableEndAreaRatio', [8n, 1n]]])
    assert.deepEqual(m.f32[name](...args), m.f64[name](...args));
});
