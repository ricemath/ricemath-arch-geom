import { ArchGeomError } from "../../wasm/js/arch-geom.js";
import { call, engine } from "./engine.ts";

/**
 * The angle of a slope from its rise and run.
 * @customfunction PITCH_ANGLE
 * @param rise The rise, not negative, in the unit of the run.
 * @param run The horizontal run, greater than 0, in the unit of the rise.
 * @returns The angle in radians, in [0, pi/2).
 */
export function pitchAngle(rise: number, run: number): number {
  return call(() => engine().f64.pitchAngle(rise, run));
}

/**
 * The pitch (rise / run) of a slope at an angle.
 * @customfunction PITCH_FROM_ANGLE
 * @param angle The slope angle in radians, in [0, pi/2).
 * @returns The pitch, a ratio without unit.
 */
export function pitchFromAngle(angle: number): number {
  return call(() => engine().f64.pitchFromAngle(angle));
}

/**
 * The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run.
 * @customfunction SLOPE_FACTOR
 * @param pitch The pitch (rise / run), not negative, a ratio without unit.
 * @returns The slope factor, a ratio without unit.
 */
export function slopeFactor(pitch: number): number {
  return call(() => engine().f64.slopeFactor(pitch));
}

/**
 * The length of a common rafter over a horizontal run.
 * @customfunction RAFTER_LENGTH
 * @param run The horizontal run, greater than 0, in a length unit.
 * @param pitch The pitch (rise / run), not negative, a ratio without unit.
 * @returns The rafter length, in the unit of the run.
 */
export function rafterLength(run: number, pitch: number): number {
  return call(() => engine().f64.rafterLength(run, pitch));
}

/** Excel numeric cells use double precision. */
type N = number;
type Range = N[][];
type Six = [N, N, N, N, N, N];
type Nine = [...Six, N, N, N];
type Row = (N | boolean)[][];
type PolygonCells = (N | string)[][];
const row = (fn: () => Record<string, N | boolean>): Row => call(() => [Object.values(fn())]);
const ring = (points: N[]): N[] => [points.length / 2, ...points];
function packed(values: Range, count: N, name: string): N[] {
  const flat = values.flat();
  if (flat.length !== count)
    throw new ArchGeomError(1, "invalid_input", name, `needs ${String(count)} values`);
  return flat;
}
/** Circular arc from chord and rise.
 * @customfunction ARC_FROM_CHORD_RISE
 * @param chord Positive finite chord length.
 * @param rise Positive finite rise length.
 * @returns Row: radius, angle (rad), chord, rise, arc_length (lengths), area (squared units). */
export const arcFromChordRise = (chord: N, rise: N): Row =>
  row(() => engine().f64.arcFromChordRise(chord, rise));
/** Circular arc from radius and angle.
 * @customfunction ARC_FROM_RADIUS_ANGLE
 * @param radius Positive finite radius length.
 * @param angle Finite angle in (0, 2*pi) radians.
 * @returns Row: radius, angle (rad), chord, rise, arc_length (lengths), area (squared units). */
export const arcFromRadiusAngle = (radius: N, angle: N): Row =>
  row(() => engine().f64.arcFromRadiusAngle(radius, angle));
/** Area, perimeter and centroid of a simple polygon.
 * @customfunction POLYGON_PROPS
 * @param vertices Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units.
 * @returns Row: area, signed_area (squared units), perimeter, cx, cy (lengths). */
export const polygonProps = (vertices: Range): Row =>
  row(() => engine().f64.polygonProps(vertices.flat()));
/** Volume under a plane over a polygon.
 * @customfunction POLYGON_VOLUME_UNDER_PLANE
 * @param vertices Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units.
 * @param z0 Finite plane intercept length.
 * @param gx Finite x gradient ratio.
 * @param gy Finite y gradient ratio.
 * @returns Signed volume in cubic units. */
export const polygonVolumeUnderPlane = (vertices: Range, z0: N, gx: N, gy: N): N =>
  call(() => engine().f64.polygonVolumeUnderPlane(z0, gx, gy, vertices.flat()));
/** Slopes of a curved ramp and its centreline length.
 * @customfunction CURVED_RAMP_SLOPES
 * @param rise Positive finite rise length.
 * @param turn Positive finite turn in radians.
 * @param centre_radius Positive finite centre radius length.
 * @param width Positive finite width length, less than twice centre_radius.
 * @returns Row: inner, centre, outer (ratios), centre_length (length). */
export const curvedRampSlopes = (rise: N, turn: N, centre_radius: N, width: N): Row =>
  row(() => engine().f64.curvedRampSlopes(rise, turn, centre_radius, width));
/** Resultant of perpendicular running and cross slopes.
 * @customfunction RESULTANT_SLOPE
 * @param running Finite running slope ratio.
 * @param cross Finite cross slope ratio.
 * @returns Unitless slope ratio. */
export const resultantSlope = (running: N, cross: N): N =>
  call(() => engine().f64.resultantSlope(running, cross));
/** Equal ramp runs with landings between them.
 * @customfunction RAMP_LAYOUT
 * @param total_rise Positive finite total rise length.
 * @param max_slope Positive finite rise/run limit.
 * @param max_run_rise Positive finite rise limit length; count at most 2^24.
 * @param landing Finite nonnegative landing length.
 * @returns Row: runs (count), run_rise, run_length, slope_length, total_length (lengths), angle (rad). */
export const rampLayout = (total_rise: N, max_slope: N, max_run_rise: N, landing: N): Row =>
  row(() => engine().f64.rampLayout(total_rise, max_slope, max_run_rise, landing));
/** Compare a ramp with caller limits.
 * @customfunction RAMP_CHECK
 * @param rise Positive finite rise length.
 * @param run Positive finite horizontal run length.
 * @param max_slope Positive finite rise/run limit.
 * @param max_run_rise Positive finite rise limit length.
 * @returns Row: slope_ok, rise_ok (booleans). */
export const rampCheck = (rise: N, run: N, max_slope: N, max_run_rise: N): Row =>
  row(() => engine().f64.rampCheck(rise, run, max_slope, max_run_rise));
/** Hip or valley at a right corner.
 * @customfunction HIP_VALLEY
 * @param rise Positive finite rise length.
 * @param pitch_a Positive finite rise/run ratio.
 * @param pitch_b Positive finite rise/run ratio.
 * @returns Row: plan_length, length (lengths), pitch (ratio), plan_angle, dihedral (radians). */
export const hipValley = (rise: N, pitch_a: N, pitch_b: N): Row =>
  row(() => engine().f64.hipValley(rise, pitch_a, pitch_b));
/** Hip or valley at an interior corner.
 * @customfunction HIP_VALLEY_AT_CORNER
 * @param rise Positive finite rise length.
 * @param pitch_a Positive finite rise/run ratio.
 * @param pitch_b Positive finite rise/run ratio.
 * @param corner Finite interior angle in (0, pi) radians.
 * @returns Row: plan_length, length (lengths), pitch (ratio), plan_angle, dihedral (radians). */
export const hipValleyAtCorner = (rise: N, pitch_a: N, pitch_b: N, corner: N): Row =>
  row(() => engine().f64.hipValleyAtCorner(rise, pitch_a, pitch_b, corner));
/** Sloped surface area from plan area.
 * @customfunction ROOF_SURFACE_AREA
 * @param plan_area Positive finite plan area in squared units.
 * @param pitch Finite nonnegative rise/run ratio.
 * @returns Area in squared units. */
export const roofSurfaceArea = (plan_area: N, pitch: N): N =>
  call(() => engine().f64.roofSurfaceArea(plan_area, pitch));
/** Triangular area of a symmetric gable end.
 * @customfunction GABLE_END_AREA
 * @param span Positive finite span length.
 * @param pitch Finite nonnegative rise/run ratio.
 * @returns Area in squared units. */
export const gableEndArea = (span: N, pitch: N): N =>
  call(() => engine().f64.gableEndArea(span, pitch));
/** Sun angles relative to the wall outward normal.
 * @customfunction SHADOW_ANGLES
 * @param altitude Finite altitude in [-pi/2, pi/2] radians.
 * @param azimuth Finite azimuth in [-2*pi, 2*pi] radians.
 * @param wall_azimuth Finite outward normal azimuth in [-2*pi, 2*pi] radians.
 * @returns Row: horizontal, vertical (radians), facing (boolean). */
export const shadowAngles = (altitude: N, azimuth: N, wall_azimuth: N): Row =>
  row(() => engine().f64.shadowAngles(altitude, azimuth, wall_azimuth));
/** Window height fraction shaded by an infinite overhang.
 * @customfunction OVERHANG_SHADE
 * @param projection Positive finite projection length.
 * @param gap Finite nonnegative gap length.
 * @param height Positive finite height length.
 * @param vertical_angle Finite profile angle in [0, pi/2) radians.
 * @returns Unitless shaded fraction in [0, 1]. */
export const overhangShade = (projection: N, gap: N, height: N, vertical_angle: N): N =>
  call(() => engine().f64.overhangShade(projection, gap, height, vertical_angle));
/** Projection needed for a shaded height fraction.
 * @customfunction OVERHANG_PROJECTION
 * @param gap Finite nonnegative gap length.
 * @param height Positive finite height length.
 * @param vertical_angle Finite profile angle in (0, pi/2) radians.
 * @param fraction Finite unitless fraction in [0, 1].
 * @returns Projection length. */
export const overhangProjection = (gap: N, height: N, vertical_angle: N, fraction: N): N =>
  call(() => engine().f64.overhangProjection(gap, height, vertical_angle, fraction));
/** Window width fraction shaded by an infinite fin.
 * @customfunction FIN_SHADE
 * @param projection Positive finite projection length.
 * @param gap Finite nonnegative gap length.
 * @param width Positive finite width length.
 * @param horizontal_angle Finite angle in (-pi/2, pi/2) radians.
 * @returns Unitless shaded fraction in [0, 1]. */
export const finShade = (projection: N, gap: N, width: N, horizontal_angle: N): N =>
  call(() => engine().f64.finShade(projection, gap, width, horizontal_angle));
/** Straight flight with equal risers.
 * @customfunction STAIR_LAYOUT
 * @param total_rise Positive finite total rise length.
 * @param max_riser Positive finite riser limit length; count at most 2^24.
 * @param tread Positive finite tread length.
 * @returns Row: risers (count), riser (length), treads (count), total_run (length), angle (rad), nosing_line, step_sum (lengths). */
export const stairLayout = (total_rise: N, max_riser: N, tread: N): Row =>
  row(() => engine().f64.stairLayout(total_rise, max_riser, tread));
/** Spiral flight with equal risers and walkline treads.
 * @customfunction SPIRAL_STAIR_LAYOUT
 * @param total_rise Positive finite total rise length.
 * @param max_riser Positive finite riser limit length; count at most 2^24.
 * @param turn Positive finite turn in radians.
 * @param walkline_radius Positive finite walkline radius length.
 * @returns Row: risers (count), riser (length), treads (count), tread_angle (rad), walkline_tread (length), walkline_angle (rad), rise_per_turn (length). */
export const spiralStairLayout = (total_rise: N, max_riser: N, turn: N, walkline_radius: N): Row =>
  row(() => engine().f64.spiralStairLayout(total_rise, max_riser, turn, walkline_radius));
/** Volume from end and middle cross sections.
 * @customfunction PRISMOIDAL_VOLUME
 * @param a1 Finite nonnegative end area in squared units.
 * @param am Finite nonnegative middle area in squared units.
 * @param a2 Finite nonnegative end area in squared units.
 * @param length Positive finite length.
 * @returns Volume in cubic units. */
export const prismoidalVolume = (a1: N, am: N, a2: N, length: N): N =>
  call(() => engine().f64.prismoidalVolume(a1, am, a2, length));
/** Volume from average end area.
 * @customfunction AVERAGE_END_AREA_VOLUME
 * @param a1 Finite nonnegative end area in squared units.
 * @param a2 Finite nonnegative end area in squared units.
 * @param length Positive finite length.
 * @returns Volume in cubic units. */
export const averageEndAreaVolume = (a1: N, a2: N, length: N): N =>
  call(() => engine().f64.averageEndAreaVolume(a1, a2, length));
/** Volume between similar parallel end sections.
 * @customfunction FRUSTUM_VOLUME
 * @param a1 Finite nonnegative end area in squared units.
 * @param a2 Finite nonnegative end area in squared units.
 * @param height Positive finite height length.
 * @returns Volume in cubic units. */
export const frustumVolume = (a1: N, a2: N, height: N): N =>
  call(() => engine().f64.frustumVolume(a1, a2, height));
/** Volume between circular end sections.
 * @customfunction CONE_FRUSTUM_VOLUME
 * @param r1 Finite nonnegative radius length.
 * @param r2 Finite nonnegative radius length.
 * @param height Positive finite height length.
 * @returns Volume in cubic units. */
export const coneFrustumVolume = (r1: N, r2: N, height: N): N =>
  call(() => engine().f64.coneFrustumVolume(r1, r2, height));
/** Volume of a spherical cap.
 * @customfunction SPHERICAL_CAP_VOLUME
 * @param radius Positive finite radius length.
 * @param height Finite cap height in [0, 2*radius], in length units.
 * @returns Volume in cubic units. */
export const sphericalCapVolume = (radius: N, height: N): N =>
  call(() => engine().f64.sphericalCapVolume(radius, height));
/** Compare stair dimensions with caller limits.
 * @customfunction STAIR_CHECK
 * @param riser Positive finite riser length.
 * @param tread Positive finite tread length.
 * @param limits Six finite nonnegative lengths: riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max; min <= max.
 * @returns Row: riser_ok, tread_ok, step_sum_ok (booleans). */
export const stairCheck = (riser: N, tread: N, limits: Range): Row =>
  row(() => engine().f64.stairCheck(riser, tread, ...(packed(limits, 6, "limits") as Six)));
/** Polygon properties with disjoint holes; containment is not checked.
 * @customfunction POLYGON_WITH_HOLES_PROPS
 * @param outer Finite coordinate pairs in length units, one vertex per row; at least three, nonzero area.
 * @param holes One hole per row of flat x,y pairs; each has at least three finite vertices and nonzero area; net area positive.
 * @returns Row: area, signed_area (squared units), perimeter, cx, cy (lengths). */
export const polygonWithHolesProps = (outer: Range, holes: Range): Row =>
  row(() => engine().f64.polygonWithHolesProps([...ring(outer.flat()), ...holes.flatMap(ring)]));
/** Window area fraction shaded by a finite horizontal overhang.
 * @customfunction FINITE_OVERHANG_SHADE
 * @param overhang Four finite lengths: projection > 0, gap >= 0, left >= 0, right >= 0; row by row.
 * @param width Positive finite window width length.
 * @param height Positive finite window height length.
 * @param vertical_angle Finite profile angle in [0, pi/2) radians.
 * @param horizontal_angle Finite angle in (-pi/2, pi/2) radians.
 * @returns Unitless shaded fraction in [0, 1]. */
export const finiteOverhangShade = (
  overhang: Range,
  width: N,
  height: N,
  vertical_angle: N,
  horizontal_angle: N,
): N =>
  call(() =>
    engine().f64.finiteOverhangShade(
      ...(packed(overhang, 4, "overhang") as [N, N, N, N]),
      width,
      height,
      vertical_angle,
      horizontal_angle,
    ),
  );
/** Signed volume between a bilinear grid and a level datum.
 * @customfunction GRID_VOLUME
 * @param heights Finite heights in length units, row by row; at least two rows and columns.
 * @param columns Finite whole column count in [2, 4294967295]; divides the height count.
 * @param dx Positive finite spacing along rows, in length units.
 * @param dy Positive finite spacing between rows, in length units.
 * @param datum Finite datum height in length units.
 * @returns Signed volume in cubic units. */
export const gridVolume = (heights: Range, columns: N, dx: N, dy: N, datum: N): N =>
  call(() => {
    if (!Number.isInteger(columns) || columns < 2 || columns > 4294967295)
      throw new ArchGeomError(1, "invalid_input", "columns", "must be a whole u32");
    return engine().f64.gridVolume(columns, dx, dy, datum, heights.flat());
  });
/** Signed volume under a triangle with vertex heights.
 * @customfunction TRUNCATED_PRISM_VOLUME
 * @param vertices Three finite x,y coordinate pairs in length units; nonzero triangle area.
 * @param heights Three finite vertex heights in length units, row by row.
 * @returns Signed volume in cubic units. */
export const truncatedPrismVolume = (vertices: Range, heights: Range): N =>
  call(() =>
    engine().f64.truncatedPrismVolume(
      ...([...packed(vertices, 6, "vertices"), ...packed(heights, 3, "heights")] as Nine),
    ),
  );

/** Split a strict simple polygon into triangles.
 * @customfunction POLYGON_TRIANGULATE
 * @param vertices Finite coordinate pairs in one length unit, one vertex per row.
 * @returns Matrix of zero-based original vertex indices, three per triangle. */
export const polygonTriangulate = (vertices: Range): Range =>
  call(() => engine().f64.polygonTriangulate(vertices.flat()).triangles.map((t) => [...t]));
/** Keep the part to the left of a directed line, including its boundary.
 * @customfunction POLYGON_CLIP_HALF_PLANE
 * @param vertices Finite simple polygon coordinate pairs in one length unit.
 * @param line_start Two finite line-start coordinates in the same length unit.
 * @param line_end Two finite distinct line-end coordinates in the same length unit.
 * @returns Matrix of retained coordinate pairs; a single empty string cell for an empty cut. */
export const polygonClipHalfPlane = (vertices: Range, line_start: Range, line_end: Range): PolygonCells =>
  call(() => {
    const r = engine().f64.polygonClipHalfPlane(vertices.flat(), line_start.flat(), line_end.flat());
    return r.count ? r.vertices.map((p) => [...p]) : [[""]];
  });
/** Keep the part inside a strictly convex polygon.
 * @customfunction POLYGON_CLIP_CONVEX
 * @param vertices Finite simple polygon coordinate pairs in one length unit.
 * @param clip Finite strictly convex coordinate pairs in the same length unit, either orientation.
 * @returns Matrix of retained coordinate pairs; a single empty string cell for an empty cut. */
export const polygonClipConvex = (vertices: Range, clip: Range): PolygonCells =>
  call(() => {
    const r = engine().f64.polygonClipConvex(vertices.flat(), clip.flat());
    return r.count ? r.vertices.map((p) => [...p]) : [[""]];
  });
