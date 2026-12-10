// The npm package from `npm pack`: file list, load() with no argument, and load(bytes).
// Run with: node --test wasm/tests/package.mjs (it runs wasm/build-npm.sh first).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28 });

/** First successful f64 record of the recorded fixture results: [name id, args hex, expected hex]. */
function recordedRow() {
  const recorded = join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(recorded) ? readFileSync(recorded, 'utf8')
    : run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-arch-geom-wasm', '--example', 'fixture_results'], root);
  const row = text.split('\n').map(line => line.split('\t'))
    .find(f => f.length === 8 && f[0] === 'R' && f[1] === 'f64' && f[6] === '0' && f[4] !== '-');
  assert(row, 'no successful f64 record');
  return { id: Number(row[2]), args: row[4], expected: row[5] };
}
const view = new DataView(new ArrayBuffer(8));
const decode = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };

test('package.json is public and matches the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/arch-geom');
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1]);
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'arch-geom.d.ts', 'arch-geom.js', 'arch-geom.wasm']);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert(pkg.repository.url.includes(cargo.match(/^repository\s*=\s*"https:\/\/([^"]+)"/m)?.[1]));
  assert.equal(pkg.engines.node, '>=22');
});

test('package.json npm page fields match the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert(repository, 'root Cargo.toml has no repository field');
  const cargoVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'package.json field repository.url');
  assert(pkg.homepage?.startsWith(repository), 'package.json field homepage');
  assert(pkg.bugs?.url?.startsWith(repository), 'package.json field bugs.url');
  assert(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field keywords');
  assert.equal(pkg.version, cargoVersion, 'package.json field version');
});

test('packed tarball contains no old repository name', () => {
  const tmp = mkdtempSync(join(tmpdir(), 'arch-geom-npm-old-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
    const extract = join(tmp, 'x');
    mkdirSync(extract, { recursive: true });
    run('tar', ['-xzf', join(tmp, packed.filename), '-C', extract], tmp);
    const hits = run('grep', ['-rl', 'ricemath-arch-geom-rust', extract], tmp).trim();
    assert.equal(hits, '', 'packed tarball names ricemath-arch-geom-rust');
  } catch (err) {
    if (err.status === 1) return; // grep found no match
    throw err;
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test('packed tarball installs; load() and load(bytes) give the recorded value', () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  for (const file of ['arch-geom.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(existsSync(join(pkgDir, file)), `build-npm.sh made no ${file}`);
  }
  const ignored = run('git', ['check-ignore', 'wasm/js/arch-geom.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], root).trim().split('\n');
  assert.equal(ignored.length, 4, 'the copied files are git-ignored');

  const tmp = mkdtempSync(join(tmpdir(), 'arch-geom-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
    const listed = packed.files.map(f => f.path).sort();
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort(), 'tarball file list');
    const target = join(tmp, 'node_modules', '@ricemath', 'arch-geom');
    mkdirSync(target, { recursive: true });
    run('tar', ['-xzf', join(tmp, packed.filename), '-C', target, '--strip-components=1'], tmp);

    const row = recordedRow();
    writeFileSync(join(tmp, 'check.mjs'), `
      import { readFile } from 'node:fs/promises';
      import { load } from '@ricemath/arch-geom';
      const view = new DataView(new ArrayBuffer(8));
      const decode = h => { view.setBigUint64(0, BigInt('0x' + h), true); return view.getFloat64(0, true); };
      const args = ${JSON.stringify(row.args)}.split(',').map(decode);
      const a = await load();
      const bytes = await readFile(new URL('./node_modules/@ricemath/arch-geom/arch-geom.wasm', import.meta.url));
      const b = await load(bytes);
      const name = a.functionNames[${row.id}];
      console.log(JSON.stringify({ name, a: a.f64.call(name, args), b: b.f64.call(name, args) }));
    `);
    const out = JSON.parse(run(process.execPath, [join(tmp, 'check.mjs')], tmp));
    const expected = row.expected.split(',');
    assert.equal(out.a.length, expected.length, out.name);
    assert.deepEqual(out.a.map(bits), expected, `load() ${out.name}`);
    assert.deepEqual(out.b.map(bits), expected, `load(bytes) ${out.name}`);
    assert.equal(decode(expected[0]), out.a[0]);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
