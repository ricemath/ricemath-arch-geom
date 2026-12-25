// Uncertain inputs in the JavaScript calls: reference rows, plain bits, independence, errors, warnings,
// seams and the usage pages. Run with: node --test wasm/tests/uncertain.mjs (after the gate built
// target/wasm/arch-geom.wasm). Scenarios are named in the tests as in the task text.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load } from '../js/arch-geom.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const bytes = readFileSync(process.argv.find(a => a.endsWith('.wasm')) ?? `${root}target/wasm/arch-geom.wasm`);
const mod = await load(bytes);
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const bits = x => new DataView(new Float64Array([x]).buffer).getBigUint64(0);
const numbers = text => text.split(',').map(Number);
const rows = readFileSync(`${root}tests/data/uncertain_reference.tsv`, 'utf8').split('\n').filter(l => l && !l.startsWith('#'))
  .map(l => l.split('\t'));
const records = (values, devs) => values.map((value, i) => ({ value, stdDev: devs[i] }));
/** Calls and keeps the console.warn texts. */
function withWarnings(run) {
  const seen = [];
  const original = console.warn;
  console.warn = text => seen.push(text);
  try { return [run(), seen]; } finally { console.warn = original; }
}

// Scenario: JavaScript reference results.
test('reference rows: value bits, stdDev and gradient, mixed and zero deviation', () => {
  assert(rows.length >= 8);
  for (const [name, v, s, value, stdDev, gradient] of rows) {
    const values = numbers(v);
    const devs = numbers(s);
    const fn = mod.f64[camel(name)];
    const plain = fn(...values);
    const full = fn(...records(values, devs));
    assert.equal(bits(full.value), bits(plain), name);
    assert(Math.abs(full.stdDev - Number(stdDev)) <= 1e-12 * Math.max(1, Number(stdDev)), `${name} stdDev`);
    numbers(gradient).forEach((g, i) => assert(Math.abs(full.gradient[i] - g) <= 1e-12 * Math.max(1, Math.abs(g)), `${name} gradient ${i}`));
    // Mixed: the first input measured, the others plain numbers.
    const mixed = fn(...values.map((x, i) => (i === 0 ? { value: x, stdDev: devs[0] } : x)));
    assert.equal(bits(mixed.value), bits(plain));
    assert.equal(mixed.warnings.length === 0 || mixed.warnings[0].kind === 'near_limit', true);
    // All exact: zero output deviation.
    const exact = fn(...records(values, values.map(() => 0)));
    assert.equal(exact.stdDev, 0, name);
    assert.equal(bits(exact.value), bits(plain));
  }
});

// Scenario: JavaScript uncertainty propagation.
test('variance is the sum of squared gradient times deviation for independent inputs', () => {
  const [a, b] = [{ value: 3.5, stdDev: 0.1 }, { value: 0.75, stdDev: 0.05 }];
  const r = mod.f64.pitchAngle(a, b);
  const variance = r.gradient[0] ** 2 * a.stdDev ** 2 + r.gradient[1] ** 2 * b.stdDev ** 2;
  assert(Math.abs(r.stdDev ** 2 - variance) <= 1e-12 * variance);
  const volume = mod.f64.prismoidalVolume({ value: 2, stdDev: 0.1 }, { value: 3, stdDev: 0.1 }, { value: 4, stdDev: 0.1 }, 5);
  assert.equal(volume.gradient.length, 4);
  assert.equal(volume.gradient[3] === 0, false);
});

// Scenario: JavaScript truncated prism volume with uncertainty.
test('truncatedPrismVolume has an uncertainty form with 9 partials', () => {
  const m = (value) => ({ value, stdDev: 0.01 });
  const r = mod.f64.truncatedPrismVolume(m(0), m(0), m(2), m(0), m(0), m(2), m(1), m(2), m(3));
  assert.equal(r.value, mod.f64.truncatedPrismVolume(0, 0, 2, 0, 0, 2, 1, 2, 3));
  assert.equal(r.gradient.length, 9);
  assert(r.stdDev > 0);
  assert.throws(() => mod.f64.truncatedPrismVolume(m(0), m(0), m(1), m(1), m(2), m(2), m(1), m(2), m(3)), { code: 'invalid_input' });
});

// Scenario: Plain JavaScript compatibility.
test('plain calls keep their results, errors and result types', () => {
  assert.equal(typeof mod.f64.pitchAngle(1, 2), 'number');
  assert.equal(mod.f64.pitchAngle(1, 2), mod.f64.call('pitch_angle', [1, 2])[0]);
  assert.deepEqual(Object.keys(mod.f64.hipValley(2, 0.5, 0.6)), ['plan_length', 'length', 'pitch', 'plan_angle', 'dihedral']);
  assert.throws(() => mod.f64.pitchAngle('a', 2), { code: 'bad_call', message: 'bad_call: expected a number' });
  assert.throws(() => mod.f64.pitchAngle(1), { message: 'bad_call: wrong argument count: pitch_angle' });
  assert.throws(() => mod.f64.pitchAngle(1, null), { message: 'bad_call: expected a number' });
  assert.throws(() => mod.f64.pitchAngle(-1, 2), { code: 'invalid_input' });
  assert.throws(() => mod.f64.polygonProps([0, 0, 1, 0, 0, 1].map(String)), { message: /numbers|array/ });
  // A record for a function with no uncertainty form keeps the plain error.
  assert.throws(() => mod.f64.stairCheck({ value: 1, stdDev: 0 }, 1, 1, 1, 1, 1, 1, 1), { message: 'bad_call: expected a number' });
});

// Scenario: JavaScript input errors.
test('Uncertain objects, bad deviations and out-of-range nominals are rejected', () => {
  assert.throws(() => mod.f64.pitchAngle({ value: 1, stdDev: 0, correlation: [[1]] }, 2), /Uncertain objects.*correlations would be lost/);
  class Uncertain { constructor() { this.value = 1; this.stdDev = 0; } }
  assert.throws(() => mod.f64.pitchAngle(new Uncertain(), 2), /correlations would be lost/);
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => mod.f64.pitchAngle({ value: 1, stdDev: bad }, 2), e => e.code === 'bad_std_dev' && e.input === 'rise' && /stdDev of rise/.test(e.reason));
  }
  assert.throws(() => mod.f64.pitchAngle({ value: 1, stdDev: 0.1 }, { value: 2, stdDev: -0.1 }), e => e.input === 'run');
  assert.throws(() => mod.f64.pitchAngle({ value: -1, stdDev: 0.1 }, 2), e => e.code === 'invalid_input' && e.input === 'rise');
  assert.throws(() => mod.f64.pitchAngle({ value: 1 }, 2), /stdDev must be a number/);
  assert.throws(() => mod.f64.pitchAngle({ stdDev: 1 }, 2), /value must be a number/);
  assert.throws(() => mod.f64.pitchAngle({ value: 1, stdDev: 0 }, 'x'), /number or a/);
});

// Scenario: JavaScript limit warnings.
test('an interval that leaves the range gives a near_limit warning and a console.warn', () => {
  const [r, seen] = withWarnings(() => mod.f64.pitchFromAngle({ value: 1.5, stdDev: 0.05 }));
  assert.deepEqual(r.warnings, [{ kind: 'near_limit', input: 'angle', output: 'pitch' }]);
  assert.equal(seen.length, 1);
  assert.match(seen[0], /near_limit.*angle/);
  const [quiet, none] = withWarnings(() => mod.f64.pitchFromAngle({ value: 0.5, stdDev: 0.01 }));
  assert.equal(quiet.warnings.length, 0);
  assert.equal(none.length, 0);
});

// Scenario: JavaScript corners and jumps.
test('a seam within two deviations gives a warning, a jump gives null and a reason', () => {
  // A riser count seam: every output depends on the count, so no output remains: an error.
  assert.throws(() => mod.f64.stairLayout({ value: 3, stdDev: 0.002 }, 0.1875, 0.25),
    e => e.code === 'unavailable' && /riser count changes/.test(e.reason));
  // A wrap seam: the horizontal angle jumps, the vertical angle is continuous.
  const [r, seen] = withWarnings(() => mod.f64.shadowAngles(0.5, { value: Math.PI, stdDev: 0.01 }, 0));
  assert.deepEqual(Object.keys(r.unavailable), ['horizontal']);
  assert.equal(r.value.horizontal, null);
  assert.equal(r.stdDev.horizontal, null);
  assert.equal(r.gradient.horizontal, null);
  assert(Number.isFinite(r.value.vertical) && Number.isFinite(r.stdDev.vertical));
  assert.equal(seen.length, r.warnings.length);
  // Away from the seam nothing is reported and every output is finite.
  const away = mod.f64.stairLayout({ value: 3.05, stdDev: 0.0001 }, 0.1875, 0.25);
  assert.deepEqual(away.unavailable, {});
  assert.equal(away.warnings.length, 0);
  assert(Object.values(away.value).every(Number.isFinite));
  // A continuous corner (clamp) stays finite.
  const corner = mod.f64.overhangShade({ value: 1, stdDev: 0.01 }, 0.2, 2, 0.4);
  assert(corner.value === null || Number.isFinite(corner.value));
});

// Scenario: f32 results use the same call.
test('f32 accepts records and keeps the plain value bits', () => {
  const full = mod.f32.pitchAngle({ value: 1, stdDev: 0.01 }, 2);
  assert.equal(bits(full.value), bits(mod.f32.pitchAngle(1, 2)));
});

// Scenario: JavaScript usage pages.
test('README and docs/wasm.md show the plain call first and a separate uncertainty section', () => {
  for (const file of ['wasm/js/README.md', 'docs/wasm.md']) {
    const text = readFileSync(`${root}${file}`, 'utf8');
    const at = text.indexOf('## Uncertain inputs');
    assert(at > 0, `${file}: uncertainty section`);
    assert(!/uncertain|stdDev/i.test(text.slice(0, at)), `${file}: no uncertainty before the section`);
    const section = text.slice(at);
    assert(/Plain calls do not change/.test(section), file);
    assert(/independent/.test(section), file);
    assert(/gradient/.test(section) && /correlated/.test(section), file);
    assert(/pitchAngle\(1, 2\)/.test(section) && /stdDev/.test(section), file);
  }
});
