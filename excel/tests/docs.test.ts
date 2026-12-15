import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";

const wasmPath = process.env.RICEMATH_ARCH_GEOM_WASM;
const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

async function document(): Promise<string[]> {
  return (await readFile(new URL("docs/excel.md", root), "utf8")).split("\n");
}

/** The lines of the first fenced block with the given language after `from`. */
function block(lines: string[], language: string, from: number): string[] {
  const start = lines.findIndex(
    (line, index): boolean => index >= from && line === "```" + language,
  );
  assert.notEqual(start, -1, `no ${language} block after line ${String(from + 1)}`);
  const length = lines.slice(start + 1).indexOf("```");
  assert.notEqual(length, -1, `the ${language} block is not closed`);
  return lines.slice(start + 1, start + 1 + length);
}

await test("the example output equals the text block of docs/excel.md", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_ARCH_GEOM_WASM is not set");
  const lines = await document();
  const at = lines.indexOf(marker);
  assert.notEqual(at, -1, "the marker line is missing");
  const expected = block(lines, "text", at);
  const example = new URL("excel/examples/example.ts", root).pathname;
  const run = promisify(execFile);
  const { stdout } = await run(process.execPath, ["--experimental-strip-types", example, wasmPath]);
  const actual = stdout.replace(/\n$/, "").split("\n");
  assert.equal(actual.length, expected.length, "the number of output lines differs");
  actual.forEach((line, index): void => {
    assert.equal(line, expected[index], `output line ${String(index + 1)} differs`);
  });
});

await test("the ts block of docs/excel.md equals the example source", async (): Promise<void> => {
  const lines = await document();
  const source = (await readFile(new URL("excel/examples/example.ts", root), "utf8"))
    .replace(/\n$/, "")
    .split("\n");
  const shown = block(lines, "ts", lines.indexOf(marker));
  assert.equal(shown.length, source.length, "the number of source lines differs");
  shown.forEach((line, index): void => {
    assert.equal(line, source[index], `source line ${String(index + 1)} differs`);
  });
});

await test("the document names every id of functions.json and has no TODO", async (): Promise<void> => {
  const text = (await document()).join("\n");
  const manifest = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(manifest.functions.length > 0);
  for (const { id } of manifest.functions) {
    assert.ok(text.includes(`ARCHGEOM.${id}`), `the document does not name ${id}`);
  }
  assert.ok(!text.includes("TODO"));
  for (const heading of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(
      text.includes(`\n## ${heading}\n`) || text.includes(`\n### ${heading}\n`),
      `missing section ${heading}`,
    );
  }
});
