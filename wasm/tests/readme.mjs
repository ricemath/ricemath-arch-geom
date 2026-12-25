// The npm page wasm/js/README.md: its Node example runs on the built package, its sections
// are in order, its links are absolute and no line names the old repository.
// Run with: node --test wasm/tests/readme.mjs (after the gate copied target/wasm/arch-geom.wasm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const text = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const OLD_NAME = 'ricemath-arch-geom-rust';
const SECTIONS = ['# @ricemath/arch-geom, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Uncertain inputs', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help',
  '## Technical notes'];

/** Lines (1-based) that name the old repository. */
const oldNameLines = source => source.split('\n')
  .map((line, i) => (line.includes(OLD_NAME) ? `${i + 1}: ${line}` : null)).filter(Boolean);

/** Headings of level 1 and 2 outside code blocks. */
function headings(source) {
  let fenced = false;
  const found = [];
  for (const line of source.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line);
  }
  return found;
}

/** First js code block under a "### ..." heading of the Quick start. */
function nodeExample(source, heading = '### Get a result in Node') {
  const start = source.indexOf(heading);
  assert(start >= 0, `no ${heading} section`);
  const m = /```js\n([\s\S]*?)```/.exec(source.slice(start));
  assert(m, `no js code block in ${heading}`);
  return m[1];
}

for (const heading of ['### Get a result in Node', '### Show an error in Node']) {
test(`the Node example "${heading}" runs on the built package and prints the commented output`, () => {
  const code = nodeExample(text, heading);
  const expected = code.split('\n').filter(l => /^\s*\/\/ Output: /.test(l))
    .map(l => l.replace(/^\s*\/\/ Output: /, ''));
  assert(expected.length >= 1, 'the example has too few Output comments');
  const wasm = [join(root, 'target', 'wasm', 'arch-geom.wasm'), join(pkgDir, 'arch-geom.wasm')]
    .find(existsSync);
  assert(wasm, 'no built arch-geom.wasm');
  const tmp = mkdtempSync(join(tmpdir(), 'arch-geom-readme-'));
  try {
    const target = join(tmp, 'node_modules', '@ricemath', 'arch-geom');
    mkdirSync(target, { recursive: true });
    for (const f of ['package.json', 'arch-geom.js']) copyFileSync(join(pkgDir, f), join(target, f));
    copyFileSync(wasm, join(target, 'arch-geom.wasm'));
    writeFileSync(join(tmp, 'example.mjs'), code);
    const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { cwd: tmp, encoding: 'utf8' });
    assert.deepEqual(out.trim().split('\n'), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
}

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(text), SECTIONS);
});

test('every link is absolute and starts with https://', () => {
  const urls = [...text.matchAll(/\]\(([^)\s]+)\)/g)].map(m => m[1]);
  assert(urls.length > 0, 'no link found');
  for (const url of urls) assert(url.startsWith('https://') || url.startsWith('#'), `link is not absolute: ${url}`);
  assert(text.includes('https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/wasm.md'));
});

test('no line names the old repository, and the check names the line', () => {
  assert.deepEqual(oldNameLines(text), []);
  const bad = oldNameLines(`ok\nsee ${OLD_NAME} here\n`);
  assert.deepEqual(bad, [`2: see ${OLD_NAME} here`]);
});

const LISTED = ['winderTread', 'flightClearHeight', 'winderClearHeight', 'headroomOpeningStart', 'stairLandings',
  'rafterCuts', 'hipRoofFraming', 'overhangFinsShade', 'windowGridShade', 'polygonTriangulate',
  'polygonClipHalfPlane', 'polygonClipConvex', 'polygonOffset'];

test('each stair, framing, shade and polygon section has an example that prints its text', () => {
  // Given the section of each function, when its js block runs on the built package, then it prints the text block.
  const wasm = [join(root, 'target', 'wasm', 'arch-geom.wasm'), join(pkgDir, 'arch-geom.wasm'),
    join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_arch_geom_wasm.wasm')].find(existsSync);
  assert(wasm, 'no built arch-geom.wasm');
  const tmp = mkdtempSync(join(tmpdir(), 'arch-geom-sections-'));
  try {
    const target = join(tmp, 'node_modules', '@ricemath', 'arch-geom');
    mkdirSync(target, { recursive: true });
    for (const f of ['package.json', 'arch-geom.js']) copyFileSync(join(pkgDir, f), join(target, f));
    copyFileSync(wasm, join(target, 'arch-geom.wasm'));
    for (const name of LISTED) {
      const start = text.indexOf(`### \`${name}\`\n`);
      assert(start >= 0, `no section for ${name}`);
      const section = text.slice(start + 1).split(/\n### |\n## /)[0];
      const m = /```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/.exec(section);
      assert(m, `no example with output in ${name}`);
      writeFileSync(join(tmp, 'example.mjs'), `import { load } from "@ricemath/arch-geom";\nconst m = await load();\n${m[1]}`);
      const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { cwd: tmp, encoding: 'utf8' });
      assert.equal(out.trim(), m[2].trim(), name);
    }
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
