
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/arch-geom.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
setEngine(await load(await readFile(process.argv[2])));
const cases = JSON.parse(process.argv[3]);
const out = {};
const member = (n) => n.replace(/_([a-z])/g, (_, l) => l.toUpperCase());
for (const [name, args] of Object.entries(cases)) {
  const r = f[member(name)](...args);
  out[name] = typeof r === "number" ? [r] : r[0];
}
console.log(JSON.stringify(out));
