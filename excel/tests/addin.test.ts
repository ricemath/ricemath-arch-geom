import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
const root = resolve(import.meta.dirname, "../..");
const read = (path: string): string => readFileSync(path, "utf8");
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "archgeom-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
  });
}
await test("Given JSDoc, when checked, then metadata has all 32 ids and registration matches", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(read(join(root, "excel/generated/functions.json"))) as {
    functions: { id: string; parameters: { dimensionality: string }[]; result: { type: string } }[];
  };
  assert.equal(metadata.functions.length, 32);
  const register = read(join(root, "excel/src/register.ts"));
  const ids = [...register.matchAll(/^  ([A-Z_]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
  assert.ok(
    metadata.functions.some((f) => f.parameters.some((p) => p.dimensionality === "matrix")),
  );
});
await test("Given changed or missing JSDoc, when checked, then failure names the function", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/src/functions.ts");
  const original = read(path);
  for (const replacement of ["@param rise Changed description.", "@param rise"]) {
    writeFileSync(path, original.replace(/@param rise[^\n]+/, replacement));
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /PITCH_ANGLE/);
  }
  writeFileSync(path, original.replace("The angle of a slope from its rise and run.", ""));
  assert.match(String(run(dir, "functions-json", "--check").stderr), /PITCH_ANGLE/);
});
await test("Given an invalid manifest, when checked, then namespace, resources and XML fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  const dir = sandbox();
  const path = join(dir, "excel/manifest.xml");
  const original = read(path);
  for (const xml of [
    original.replace('DefaultValue="ARCHGEOM"', 'DefaultValue="WRONG"'),
    original.replace("functions.html", "missing.html"),
    original.replace("</OfficeApp>", "</Other>"),
    original.replace("0.1.1.0", "0.2.0.0"),
  ]) {
    writeFileSync(path, xml);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given tsc, when built, then every runtime artifact is present", (): void => {
  const out = mkdtempSync(join(tmpdir(), "archgeom-dist-"));
  const result = run(root, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  if (process.env.RICEMATH_ARCH_GEOM_WASM)
    assert.ok(readFileSync(join(out, "excel/src/ricemath_arch_geom_wasm.wasm")).length > 0);
  for (const path of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/arch-geom.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(read(join(out, path)).length > 0);
  }
});
await test(
  "Given Office and wasm, when ready, then all functions associate and use Excel errors",
  {
    skip: !process.env.RICEMATH_ARCH_GEOM_WASM,
  },
  async (): Promise<void> => {
    let ready: (() => Promise<void>) | undefined;
    const ids: string[] = [];
    class ExcelError extends Error {}
    Object.assign(globalThis, {
      Office: {
        onReady: (fn: () => Promise<void>): void => {
          ready = fn;
        },
      },
      CustomFunctions: {
        associate: (id: string): void => {
          ids.push(id);
        },
        Error: ExcelError,
        ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
      },
    });
    const original = globalThis.fetch;
    globalThis.fetch = (): Promise<Response> =>
      Promise.resolve(
        new Response(new Uint8Array(readFileSync(process.env.RICEMATH_ARCH_GEOM_WASM ?? ""))),
      );
    try {
      const { registrations } = await import("../src/register.ts");
      assert.ok(ready);
      await ready();
      assert.deepEqual(ids.sort(), Object.keys(registrations).sort());
      assert.throws(() => registrations.PITCH_ANGLE(1, 0), ExcelError);
    } finally {
      globalThis.fetch = original;
    }
  },
);
