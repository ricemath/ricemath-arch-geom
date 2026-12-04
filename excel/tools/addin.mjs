import * as fs from "node:fs";
import { dirname, resolve } from "node:path";
import { spawnSync } from "node:child_process";
const { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } = fs;
const root = resolve(import.meta.dirname, "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const metadataPath = "excel/generated/functions.json";
const assets = [
  "excel/src/functions.html",
  metadataPath,
  "excel/manifest.xml",
  "excel/package.json",
  "wasm/js/arch-geom.js",
  "wasm/js/package.json",
];
function shape(type) {
  if (["number", "N"].includes(type)) return { type: "number", dimensionality: "scalar" };
  if (type === "Range") return { type: "number", dimensionality: "matrix" };
  if (type === "Row") return { type: "any", dimensionality: "matrix" };
  return fail(`unsupported type ${type}`);
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*(export (?:function|const)\s+(\w+)\s*(?:=\s*)?\(([^)]*)\)\s*:\s*(\w+))?/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      if (!match[2]) fail(`${id}: unsupported signature`);
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[4]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [name, type] = p.split(":").map((v) => v.trim());
          const text = new RegExp(`@param\\s+${name}\\b([^@]*)`).exec(doc)?.[1].trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[5]) });
    }
  }
  if (!functions.length) fail("no custom functions");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  if (check) {
    const actual = existsSync(resolve(root, metadataPath)) ? read(metadataPath) : "";
    if (actual !== text) {
      const expected = text.split("\n"),
        old = actual.split("\n");
      const difference = expected.findIndex((v, i) => v !== old[i]);
      const line = difference < 0 ? expected.length : difference;
      const before = expected.slice(0, line + 1).join("\n");
      const id = [...before.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1];
      fail(`${id ?? "metadata"}: ${metadataPath} differs at line ${line + 1}`);
    }
  } else {
    mkdirSync(resolve(root, dirname(metadataPath)), { recursive: true });
    writeFileSync(resolve(root, metadataPath), text);
  }
}
// A deliberately small XML reader: no DTDs, external entities or processing instructions.
function xmlTags(xml) {
  const clean = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>/, "");
  if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(clean)) fail("invalid XML entity");
  const stack = [],
    tags = [];
  let roots = 0,
    end = 0;
  for (const m of clean.matchAll(/<([^<>]+)>/g)) {
    const text = clean.slice(end, m.index);
    if (text.includes("<") || (!stack.length && text.trim())) fail("malformed XML text");
    end = m.index + m[0].length;
    const tag = /^([/]?)([\w:.-]+)([\s\S]*?)([/]?)$/.exec(m[1]);
    if (!tag) fail("malformed XML tag");
    const [, close, name, tail, self] = tag;
    const attrs = {},
      attr = /\s+([\w:.-]+)\s*=\s*(?:"([^"<]*)"|'([^'<]*)')/g;
    if (tail.replace(attr, "").trim()) fail("malformed XML attributes");
    for (const a of tail.matchAll(attr)) {
      if (Object.hasOwn(attrs, a[1])) fail("duplicate XML attribute");
      attrs[a[1]] = a[2] ?? a[3];
    }
    if (close) {
      if (tail.trim() || self || stack.pop() !== name) fail("mismatched XML tag");
    } else {
      if (!stack.length) roots++;
      tags.push({ name, attrs });
      if (!self) stack.push(name);
    }
  }
  if (stack.length || roots !== 1 || clean.slice(end).trim()) fail("incomplete XML");
  return tags;
}
function checkManifest() {
  const xml = read("excel/manifest.xml"),
    tags = xmlTags(xml);
  if (!/<Id>[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml)) fail("invalid GUID Id");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`))
    fail("manifest Version differs from package.json");
  const urls = new Map();
  for (const { name, attrs } of tags) {
    if (name === "bt:Url" || (name === "SourceLocation" && attrs.DefaultValue)) {
      const url = new URL(attrs.DefaultValue);
      const path = decodeURIComponent(url.pathname).slice(1);
      if (
        url.origin !== "https://localhost:3000" ||
        ![...assets, "excel/src/register.js"].includes(path)
      )
        fail(`unbuilt resource ${url}`);
      if (path !== "excel/src/register.js" && !existsSync(resolve(root, path)))
        fail(`missing resource ${path}`);
      if (name === "bt:Url") urls.set(attrs.id, path);
    }
  }
  if (
    !tags.some(
      (t) =>
        t.name === "bt:String" &&
        t.attrs.id === "Functions.Namespace" &&
        t.attrs.DefaultValue === "ARCHGEOM",
    )
  )
    fail("namespace must be ARCHGEOM");
  for (const { attrs } of tags)
    if (attrs.resid && !urls.has(attrs.resid) && attrs.resid !== "Functions.Namespace")
      fail(`missing resource ${attrs.resid}`);
  return urls;
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const args = ["-p", resolve(root, "excel/tsconfig.json")];
  args.push("--noEmit", "false", "--rootDir", root, "--outDir", out);
  const result = spawnSync("tsc", args, { stdio: "inherit" });
  if (result.error || result.status !== 0) fail("tsc failed");
  for (const path of assets) {
    const target = resolve(out, path);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(resolve(root, path), target);
  }
  const wasm = resolve(root, "target/wasm/arch-geom.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(out, "excel/src/ricemath_arch_geom_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built (target/wasm/arch-geom.wasm)");
  for (const path of checkManifest().values())
    if (!existsSync(resolve(out, path))) fail(`build missing ${path}`);
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("too many arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(resolve(arg));
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
