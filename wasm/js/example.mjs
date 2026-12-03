import { readFile } from "node:fs/promises";
import { load, ArchGeomError } from "./arch-geom.js";

const m = await load(await readFile(process.argv[2]));
console.log("rafterLength:", m.f64.rafterLength(12, 0.5));
const stair = m.f64.stairLayout(3, 0.25, 0.5);
console.log("stairLayout:", stair.risers, stair.treads, stair.total_run);
const polygon = m.f64.polygonProps([0, 0, 4, 0, 4, 3, 0, 3]);
console.log("polygonProps:", polygon.area, polygon.perimeter, polygon.cx, polygon.cy);
const arc = m.f32.arcFromChordRise(4, 1);
console.log("arcFromChordRise (f32):", arc.radius, arc.arc_length);
console.log("prismoidalVolume:", m.f64.prismoidalVolume(2, 3, 4, 5));
try {
  m.f64.pitchAngle(1, 0);
} catch (error) {
  if (!(error instanceof ArchGeomError)) throw error;
  console.log("error:", error.status, error.code, error.input, error.reason);
}
