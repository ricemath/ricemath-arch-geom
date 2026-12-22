// Exercise the Excel fixture reader with generated fixtures in an isolated repository tree.
import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const root = new URL("../", import.meta.url);
const stairFiles = ["stair_winder.tsv", "stair_headroom.tsv"];
const keys = (text) => [...text.matchAll(/^(?!#|function\t)([^\t\n]+)\t[^\t]*\t([^\t]*)/gm)]
  .map((match) => `${match[1]}\t${match[2]}`);

await test("present fixtures replay unchanged and only named stair fixtures are skipped", async () => {
  const reader = await import("../excel/tests/lib/fixtures.ts");
  const names = (await readdir(new URL("tests/data/", root)))
    .filter((name) => name.endsWith(".tsv") && !name.endsWith("_f32.tsv")
      && !stairFiles.includes(name));
  const files = ["tests/fixtures/cases.tsv", ...names.map((name) => `tests/data/${name}`)];
  const texts = await Promise.all(files.map((name) => readFile(new URL(name, root), "utf8")));
  assert.deepEqual((await reader.fixtures()).sort(), texts.flatMap(keys).sort());
});

await test("an unnamed fixture without a binding fails replay coverage", async () => {
  await mkdir(new URL("target/", root), { recursive: true });
  const folder = await mkdtemp(new URL("target/stair-isolation-", root).pathname);
  await mkdir(`${folder}/excel/tests/lib`, { recursive: true });
  await mkdir(`${folder}/tests/data`, { recursive: true });
  await cp(new URL("tests/fixtures/", root), `${folder}/tests/fixtures`, { recursive: true });
  await cp(new URL("excel/tests/lib/fixtures.ts", root), `${folder}/excel/tests/lib/fixtures.mts`);
  const reader = await import(pathToFileURL(`${folder}/excel/tests/lib/fixtures.mts`));
  const seen = await reader.fixtures();
  for (const name of stairFiles) {
    await cp(new URL(`tests/data/${name}`, root), `${folder}/tests/data/${name}`);
  }
  assert.deepEqual(await reader.fixtures(), seen);
  await cp(new URL("tests/data/stair_winder.tsv", root), `${folder}/tests/data/unnamed.tsv`);
  const discovered = await reader.fixtures();
  assert.ok(discovered.some((key) => key.startsWith("winder_tread\t")));
  // The Excel replay uses this equality to reject fixture rows with no binding/result.
  assert.throws(() => assert.deepEqual(seen.sort(), discovered.sort()), assert.AssertionError);
});
