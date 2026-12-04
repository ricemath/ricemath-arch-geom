import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/arch-geom.js";
import { call, engine, setEngine } from "../src/engine.ts";
import {
  arcFromChordRise,
  coneFrustumVolume,
  pitchAngle,
  rafterLength,
  slopeFactor,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (modulePath === undefined || modulePath === "") {
  throw new Error("usage: node example.ts <arch-geom.wasm>");
}
setEngine(await load(await readFile(modulePath)));

/** What a cell shows: a number with 12 significant digits, or the error and its message. */
function show(value: () => number | number[][]): string {
  try {
    const result = value();
    const first = typeof result === "number" ? result : (result[0]?.[0] ?? Number.NaN);
    return Number(first.toPrecision(12)).toString();
  } catch (error: unknown) {
    return error instanceof Error ? error.message : String(error);
  }
}

const cells: [string, () => number | number[][]][] = [
  ["=ARCHGEOM.PITCH_ANGLE(6, 12)", () => pitchAngle(6, 12)],
  ["=ARCHGEOM.SLOPE_FACTOR(0.75)", () => slopeFactor(0.75)],
  ["=ARCHGEOM.RAFTER_LENGTH(12, 0.5)", () => rafterLength(12, 0.5)],
  ["=ARCHGEOM.ARC_FROM_CHORD_RISE(10, 2)", () => arcFromChordRise(10, 2) as number[][]],
  ["=ARCHGEOM.CONE_FRUSTUM_VOLUME(2, 1, 3)", () => coneFrustumVolume(2, 1, 3)],
  ["=ARCHGEOM.PITCH_ANGLE(1, 0)", () => pitchAngle(1, 0)],
  [
    "=ARCHGEOM.NO_SUCH_FUNCTION()",
    () => call(() => engine().f64.call("no_such_function", [])[0] ?? Number.NaN),
  ],
];

for (const [formula, value] of cells) {
  console.log(`${formula.padEnd(40)}${show(value)}`);
}
