// Exercise the Excel fixture reader with generated fixtures in an isolated repository tree.
import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";

const root = new URL("../", import.meta.url);
const keys = (text) =>
  [...text.matchAll(/^(?!#|function\t)([^\t\n]+)\t[^\t]*\t([^\t]*)/gm)].map(
    (match) => `${match[1]}\t${match[2]}`,
  );

await test("all supported fixtures replay unchanged", async () => {
  const reader = await import("../excel/tests/lib/fixtures.ts");
  const names = (await readdir(new URL("tests/data/", root))).filter(
    (name) =>
      name.endsWith(".tsv") &&
      !name.endsWith("_f32.tsv") &&
      !name.startsWith("uncertain_reference") &&
      name !== "whole_task.tsv",
  );
  const nested = (await readdir(new URL("tests/data/rust/", root))).filter(
    (name) => name.endsWith(".tsv") && !name.endsWith("_f32.tsv"),
  );
  const files = [
    "tests/fixtures/cases.tsv",
    ...names.map((name) => `tests/data/${name}`),
    ...nested.map((name) => `tests/data/rust/${name}`),
  ];
  const texts = await Promise.all(files.map((name) => readFile(new URL(name, root), "utf8")));
  assert.deepEqual((await reader.fixtures()).sort(), texts.flatMap(keys).sort());
});

await test("duplicating a fixture under another name fails replay coverage", async () => {
  await mkdir(new URL("target/", root), { recursive: true });
  const folder = await mkdtemp(new URL("target/stair-isolation-", root).pathname);
  await mkdir(`${folder}/excel/tests/lib`, { recursive: true });
  await mkdir(`${folder}/tests/data`, { recursive: true });
  await cp(new URL("tests/fixtures/", root), `${folder}/tests/fixtures`, { recursive: true });
  await cp(new URL("tests/data/", root), `${folder}/tests/data`, { recursive: true });
  await cp(new URL("excel/tests/lib/fixtures.ts", root), `${folder}/excel/tests/lib/fixtures.mts`);
  const reader = await import(pathToFileURL(`${folder}/excel/tests/lib/fixtures.mts`));
  const seen = await reader.fixtures();
  const redirect = `import { registerHooks } from "node:module";
    registerHooks({ resolve(specifier, context, next) {
      return next(specifier === "./lib/fixtures.ts"
        ? ${JSON.stringify(pathToFileURL(`${folder}/excel/tests/lib/fixtures.mts`).href)}
        : specifier, context);
    }});`;
  const replayEnv = { ...process.env };
  delete replayEnv.NODE_TEST_CONTEXT;
  const replay = () =>
    spawnSync(
      process.execPath,
      [
        "--experimental-strip-types",
        "--import",
        `data:text/javascript,${encodeURIComponent(redirect)}`,
        "--test",
        new URL("excel/tests/replay.test.ts", root).pathname,
      ],
      { encoding: "utf8", env: replayEnv, timeout: 10000, maxBuffer: 4 * 1024 * 1024 },
    );
  // The gate supplies the compiled wasm and native reference results for the real replay.
  if (process.env.RICEMATH_ARCH_GEOM_RESULTS) {
    const baseline = replay();
    assert.equal(baseline.status, 0, baseline.stdout + baseline.stderr);
  }
  await cp(new URL("tests/data/stair_winder.tsv", root), `${folder}/tests/data/unnamed.tsv`);
  const discovered = await reader.fixtures();
  assert.ok(discovered.some((key) => key.startsWith("winder_tread\t")));
  // Strict equality also rejects duplicate fixture rows that have no additional result.
  assert.throws(() => assert.deepEqual(seen.sort(), discovered.sort()), assert.AssertionError);
  if (process.env.RICEMATH_ARCH_GEOM_RESULTS) {
    const unbound = replay();
    assert.equal(unbound.status, 1, unbound.stdout + unbound.stderr);
    assert.match(unbound.stdout, /winder_tread/);
    assert.match(unbound.stdout, /deepStrictEqual/);
  }
});
