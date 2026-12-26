import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";

export function bits(value: number | boolean): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, Number(value));
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export async function fixtures(): Promise<string[]> {
  const root = new URL("../../../tests/", import.meta.url);
  const files = [
    "fixtures/cases.tsv",
    ...(await readdir(new URL("data/rust/", root)))
      .filter((name) => name.endsWith(".tsv") && !name.endsWith("_f32.tsv"))
      .map((name) => `data/rust/${name}`),
    ...(await readdir(new URL("data/", root)))
      .filter(
        (name) =>
          name.endsWith(".tsv") &&
          !name.endsWith("_f32.tsv") &&
          !name.startsWith("uncertain_reference") &&
          // Rust only for now: the wasm module has no whole_task functions yet.
          name !== "whole_task.tsv",
      )
      .map((name) => `data/${name}`),
  ];
  const texts = await Promise.all(files.map((name) => readFile(new URL(name, root), "utf8")));
  return texts.flatMap((text) =>
    [...text.matchAll(/^(?!#|function\t)([^\t\n]+)\t[^\t]*\t([^\t]*)/gm)].map(
      (match) => `${String(match[1])}\t${String(match[2])}`,
    ),
  );
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_ARCH_GEOM_RESULTS;
  assert.ok(path, "RICEMATH_ARCH_GEOM_RESULTS is not set");
  const lines = (await readFile(path, "utf8")).trim().split("\n");
  const rows = lines.filter((line) => line.startsWith("R\t")).map((line) => line.split("\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  for (const row of rows) assert.equal(row.length, 8);
  return rows.filter((row) => row[1] === "f64");
}
