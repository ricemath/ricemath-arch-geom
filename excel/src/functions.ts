import { ArchGeomError } from "../../wasm/js/arch-geom.js";
import type { Uncertain, UncertainFields } from "../../wasm/js/arch-geom.js";
import { call, engine, () => unavailable } from "./engine.ts";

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
type Row = (N | boolean | string | Error)[][];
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
/** Clips a polygon to the left of a directed line.
 * @customfunction POLYGON_CLIP_HALF_PLANE
 * @param vertices Finite coordinate pairs in length units, one vertex per row; at least three.
 * @param line One row of four lengths: line start x, y and line end x, y.
 * @returns Row: the clipped vertices as flat x, y pairs. */
export const polygonClipHalfPlane = (vertices: Range, line: Range): Row => {
  const [a, b, c, d] = packed(line, 4, "line") as [N, N, N, N];
  return call(() => [[...engine().f64.polygonClipHalfPlane(a, b, c, d, vertices.flat())]]);
};
/** Clips a polygon to a convex clip polygon.
 * @customfunction POLYGON_CLIP_CONVEX
 * @param vertices Finite coordinate pairs in length units, one vertex per row; at least three.
 * @param clip Convex clip polygon, finite coordinate pairs, one vertex per row; at least three.
 * @returns Row: the clipped vertices as flat x, y pairs. */
export const polygonClipConvex = (vertices: Range, clip: Range): Row =>
  call(() => [[...engine().f64.polygonClipConvex(vertices.flat(), clip.flat())]]);
/** Offsets a polygon by a distance; a positive distance grows it.
 * @customfunction POLYGON_OFFSET
 * @param vertices Finite coordinate pairs in length units, one vertex per row; at least three.
 * @param distance The offset length, finite, in the unit of the vertices.
 * @param miterLimit The miter limit, a ratio without unit, at least 1.
 * @returns Row: the offset vertices as flat x, y pairs. */
export const polygonOffset = (vertices: Range, distance: N, miterLimit: N): Row =>
  call(() => [[...engine().f64.polygonOffset(distance, miterLimit, vertices.flat())]]);
/** Triangulates a simple polygon.
 * @customfunction POLYGON_TRIANGULATE
 * @param vertices Finite coordinate pairs in length units, one vertex per row; at least three.
 * @returns Row: vertex indices, three per triangle, counted from 0. */
export const polygonTriangulate = (vertices: Range): Row =>
  call(() => [[...engine().f64.polygonTriangulate(vertices.flat())]]);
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

/** winder tread.
 * @customfunction WINDER_TREAD
 * @param angle Finite angle in radians.
 * @param inner_distance Finite length in the caller unit.
 * @param stair_width Finite length in the caller unit.
 * @param walkline_distance Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const winderTread = (
  angle: N,
  inner_distance: N,
  stair_width: N,
  walkline_distance: N,
): Row =>
  row(() => engine().f64.winderTread(angle, inner_distance, stair_width, walkline_distance));

/** flight clear height.
 * @customfunction FLIGHT_CLEAR_HEIGHT
 * @param total_rise Finite length in the caller unit.
 * @param total_run Finite length in the caller unit.
 * @param opening_start Finite length in the caller unit.
 * @param opening_height Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const flightClearHeight = (
  total_rise: N,
  total_run: N,
  opening_start: N,
  opening_height: N,
): Row =>
  row(() => engine().f64.flightClearHeight(total_rise, total_run, opening_start, opening_height));

/** winder clear height.
 * @customfunction WINDER_CLEAR_HEIGHT
 * @param turn Finite angle in radians.
 * @param winder_rise Finite length in the caller unit.
 * @param opening_angle Finite angle in radians.
 * @param opening_height Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const winderClearHeight = (
  turn: N,
  winder_rise: N,
  opening_angle: N,
  opening_height: N,
): N =>
  call(() => engine().f64.winderClearHeight(turn, winder_rise, opening_angle, opening_height));

/** headroom opening start.
 * @customfunction HEADROOM_OPENING_START
 * @param total_rise Finite length in the caller unit.
 * @param total_run Finite length in the caller unit.
 * @param opening_height Finite length in the caller unit.
 * @param min_clear Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const headroomOpeningStart = (
  total_rise: N,
  total_run: N,
  opening_height: N,
  min_clear: N,
): N =>
  call(() => engine().f64.headroomOpeningStart(total_rise, total_run, opening_height, min_clear));

/** stair landings.
 * @customfunction STAIR_LANDINGS
 * @param total_rise Finite length in the caller unit.
 * @param max_riser Finite length in the caller unit.
 * @param max_flight_rise Finite length in the caller unit.
 * @param tread_depth Finite length in the caller unit.
 * @param landing_depth Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const stairLandings = (
  total_rise: N,
  max_riser: N,
  max_flight_rise: N,
  tread_depth: N,
  landing_depth: N,
): Row =>
  row(() =>
    engine().f64.stairLandings(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth),
  );

/** rafter cuts.
 * @customfunction RAFTER_CUTS
 * @param pitch_a Finite rise/run ratio.
 * @param pitch_b Finite rise/run ratio.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const rafterCuts = (pitch_a: N, pitch_b: N): Row =>
  row(() => engine().f64.rafterCuts(pitch_a, pitch_b));

/** hip roof framing.
 * @customfunction HIP_ROOF_FRAMING
 * @param length Finite length in the caller unit.
 * @param width Finite length in the caller unit.
 * @param pitch Finite rise/run ratio.
 * @param spacing Finite length in the caller unit.
 * @returns Result values in field order; lengths in caller units and angles in radians. */
export const hipRoofFraming = (length: N, width: N, pitch: N, spacing: N): Row =>
  call(() =>
    engine()
      .f64.hipRoofFraming(length, width, pitch, spacing)
      .map((group) => Object.values(group)),
  );

/** overhang fins shade.
 * @customfunction OVERHANG_FINS_SHADE
 * @param projection Finite length in the caller unit.
 * @param gap Finite length in the caller unit.
 * @param left Finite length in the caller unit.
 * @param right Finite length in the caller unit.
 * @param fin_projection Finite length in the caller unit.
 * @param width Finite length in the caller unit.
 * @param height Finite length in the caller unit.
 * @param vertical_angle Finite angle in radians.
 * @param horizontal_angle Finite angle in radians.
 * @returns Shaded fraction, without unit. */
export const overhangFinsShade = (
  projection: N,
  gap: N,
  left: N,
  right: N,
  fin_projection: N,
  width: N,
  height: N,
  vertical_angle: N,
  horizontal_angle: N,
): N =>
  call(() =>
    engine().f64.overhangFinsShade(
      projection,
      gap,
      left,
      right,
      fin_projection,
      width,
      height,
      vertical_angle,
      horizontal_angle,
    ),
  );

/** window grid shade.
 * @customfunction WINDOW_GRID_SHADE
 * @param projection Finite length in the caller unit.
 * @param gap Finite length in the caller unit.
 * @param left Finite length in the caller unit.
 * @param right Finite length in the caller unit.
 * @param fin_projection Finite length in the caller unit.
 * @param window_width Finite length in the caller unit.
 * @param window_height Finite length in the caller unit.
 * @param spacing_x Finite length in the caller unit.
 * @param spacing_y Finite length in the caller unit.
 * @param columns Finite count.
 * @param rows Finite count.
 * @param vertical_angle Finite angle in radians.
 * @param horizontal_angle Finite angle in radians.
 * @returns Shaded areas and total, in squared units. */
export const windowGridShade = (
  projection: N,
  gap: N,
  left: N,
  right: N,
  fin_projection: N,
  window_width: N,
  window_height: N,
  spacing_x: N,
  spacing_y: N,
  columns: N,
  rows: N,
  vertical_angle: N,
  horizontal_angle: N,
): Row =>
  call(() => {
    const result = engine().f64.windowGridShade(
      projection,
      gap,
      left,
      right,
      fin_projection,
      window_width,
      window_height,
      spacing_x,
      spacing_y,
      columns,
      rows,
      vertical_angle,
      horizontal_angle,
    );
    return [[...result.cells, result.total]];
  });

/** A measured number; an empty or missing standard deviation counts as 0. */
const m = (value: N, sd: N): { value: N; stdDev: N } => ({
  value,
  stdDev: (sd as N | string | undefined) === undefined || (sd as N | string) === "" ? 0 : sd,
});
/** Four measured numbers from two ranges of four cells. */
function four(values: Range, sds: Range, name: string): [Meas, Meas, Meas, Meas] {
  const v = packed(values, 4, name);
  const s = packed(sds, 4, `${name}_sd`);
  return [m(v[0] ?? 0, s[0] ?? 0), m(v[1] ?? 0, s[1] ?? 0), m(v[2] ?? 0, s[2] ?? 0), m(v[3] ?? 0, s[3] ?? 0)];
}
type Meas = { value: N; stdDev: N };
/** Rows value, std_dev, note for each output; an unavailable output has #N/A and the reason. */
function uRows(fn: () => Uncertain | UncertainFields<string>): Row {
  return call(() => {
    const result = fn();
    const single = typeof result.value !== "object" || result.value === null;
    const names = single ? [""] : Object.keys(result.value as Record<string, N | null>);
    return names.map((name) => {
      const pick = <T>(x: unknown): T => (single ? x : (x as Record<string, unknown>)[name]) as T;
      const value = pick<N | null>(result.value);
      const stdDev = pick<N | null>(result.stdDev);
      if (value === null || stdDev === null) {
        const reason = single ? Object.values(result.unavailable)[0] : result.unavailable[name];
        const text = reason ?? "no usable uncertainty for this output";
        return [unavailable(text), unavailable(text), text];
      }
      const hits = result.warnings.filter((w) => single || w.output === name);
      const note = hits
        .map((w) => `near_limit${w.input === "" ? "" : `: ${w.input}`}`)
        .join("; ");
      return [value, stdDev, note];
    });
  });
}

/** winder tread, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction WINDER_TREAD_U
 * @param angle The value of angle, as in WINDER_TREAD.
 * @param inner_distance The value of inner_distance, as in WINDER_TREAD.
 * @param stair_width The value of stair_width, as in WINDER_TREAD.
 * @param walkline_distance The value of walkline_distance, as in WINDER_TREAD.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @param inner_distance_sd Standard deviation of inner_distance, in the unit of inner_distance; an empty cell counts as 0.
 * @param stair_width_sd Standard deviation of stair_width, in the unit of stair_width; an empty cell counts as 0.
 * @param walkline_distance_sd Standard deviation of walkline_distance, in the unit of walkline_distance; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const winderTreadU = (angle: N, inner_distance: N, stair_width: N, walkline_distance: N, angle_sd: N, inner_distance_sd: N, stair_width_sd: N, walkline_distance_sd: N): Row =>
  uRows(() => engine().f64.winderTread(m(angle, angle_sd), m(inner_distance, inner_distance_sd), m(stair_width, stair_width_sd), m(walkline_distance, walkline_distance_sd)));

/** flight clear height, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FLIGHT_CLEAR_HEIGHT_U
 * @param total_rise The value of total_rise, as in FLIGHT_CLEAR_HEIGHT.
 * @param total_run The value of total_run, as in FLIGHT_CLEAR_HEIGHT.
 * @param opening_start The value of opening_start, as in FLIGHT_CLEAR_HEIGHT.
 * @param opening_height The value of opening_height, as in FLIGHT_CLEAR_HEIGHT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param total_run_sd Standard deviation of total_run, in the unit of total_run; an empty cell counts as 0.
 * @param opening_start_sd Standard deviation of opening_start, in the unit of opening_start; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const flightClearHeightU = (total_rise: N, total_run: N, opening_start: N, opening_height: N, total_rise_sd: N, total_run_sd: N, opening_start_sd: N, opening_height_sd: N): Row =>
  uRows(() => engine().f64.flightClearHeight(m(total_rise, total_rise_sd), m(total_run, total_run_sd), m(opening_start, opening_start_sd), m(opening_height, opening_height_sd)));

/** winder clear height, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction WINDER_CLEAR_HEIGHT_U
 * @param turn The value of turn, as in WINDER_CLEAR_HEIGHT.
 * @param winder_rise The value of winder_rise, as in WINDER_CLEAR_HEIGHT.
 * @param opening_angle The value of opening_angle, as in WINDER_CLEAR_HEIGHT.
 * @param opening_height The value of opening_height, as in WINDER_CLEAR_HEIGHT.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param winder_rise_sd Standard deviation of winder_rise, in the unit of winder_rise; an empty cell counts as 0.
 * @param opening_angle_sd Standard deviation of opening_angle, in the unit of opening_angle; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const winderClearHeightU = (turn: N, winder_rise: N, opening_angle: N, opening_height: N, turn_sd: N, winder_rise_sd: N, opening_angle_sd: N, opening_height_sd: N): Row =>
  uRows(() => engine().f64.winderClearHeight(m(turn, turn_sd), m(winder_rise, winder_rise_sd), m(opening_angle, opening_angle_sd), m(opening_height, opening_height_sd)));

/** headroom opening start, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HEADROOM_OPENING_START_U
 * @param total_rise The value of total_rise, as in HEADROOM_OPENING_START.
 * @param total_run The value of total_run, as in HEADROOM_OPENING_START.
 * @param opening_height The value of opening_height, as in HEADROOM_OPENING_START.
 * @param min_clear The value of min_clear, as in HEADROOM_OPENING_START.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param total_run_sd Standard deviation of total_run, in the unit of total_run; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @param min_clear_sd Standard deviation of min_clear, in the unit of min_clear; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const headroomOpeningStartU = (total_rise: N, total_run: N, opening_height: N, min_clear: N, total_rise_sd: N, total_run_sd: N, opening_height_sd: N, min_clear_sd: N): Row =>
  uRows(() => engine().f64.headroomOpeningStart(m(total_rise, total_rise_sd), m(total_run, total_run_sd), m(opening_height, opening_height_sd), m(min_clear, min_clear_sd)));

/** stair landings, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction STAIR_LANDINGS_U
 * @param total_rise The value of total_rise, as in STAIR_LANDINGS.
 * @param max_riser The value of max_riser, as in STAIR_LANDINGS.
 * @param max_flight_rise The value of max_flight_rise, as in STAIR_LANDINGS.
 * @param tread_depth The value of tread_depth, as in STAIR_LANDINGS.
 * @param landing_depth The value of landing_depth, as in STAIR_LANDINGS.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param max_flight_rise_sd Standard deviation of max_flight_rise, in the unit of max_flight_rise; an empty cell counts as 0.
 * @param tread_depth_sd Standard deviation of tread_depth, in the unit of tread_depth; an empty cell counts as 0.
 * @param landing_depth_sd Standard deviation of landing_depth, in the unit of landing_depth; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const stairLandingsU = (total_rise: N, max_riser: N, max_flight_rise: N, tread_depth: N, landing_depth: N, total_rise_sd: N, max_riser_sd: N, max_flight_rise_sd: N, tread_depth_sd: N, landing_depth_sd: N): Row =>
  uRows(() => engine().f64.stairLandings(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(max_flight_rise, max_flight_rise_sd), m(tread_depth, tread_depth_sd), m(landing_depth, landing_depth_sd)));

/** rafter cuts, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAFTER_CUTS_U
 * @param pitch_a The value of pitch_a, as in RAFTER_CUTS.
 * @param pitch_b The value of pitch_b, as in RAFTER_CUTS.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rafterCutsU = (pitch_a: N, pitch_b: N, pitch_a_sd: N, pitch_b_sd: N): Row =>
  uRows(() => engine().f64.rafterCuts(m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd)));

/** overhang fins shade, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_FINS_SHADE_U
 * @param projection The value of projection, as in OVERHANG_FINS_SHADE.
 * @param gap The value of gap, as in OVERHANG_FINS_SHADE.
 * @param left The value of left, as in OVERHANG_FINS_SHADE.
 * @param right The value of right, as in OVERHANG_FINS_SHADE.
 * @param fin_projection The value of fin_projection, as in OVERHANG_FINS_SHADE.
 * @param width The value of width, as in OVERHANG_FINS_SHADE.
 * @param height The value of height, as in OVERHANG_FINS_SHADE.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_FINS_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in OVERHANG_FINS_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param left_sd Standard deviation of left, in the unit of left; an empty cell counts as 0.
 * @param right_sd Standard deviation of right, in the unit of right; an empty cell counts as 0.
 * @param fin_projection_sd Standard deviation of fin_projection, in the unit of fin_projection; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangFinsShadeU = (projection: N, gap: N, left: N, right: N, fin_projection: N, width: N, height: N, vertical_angle: N, horizontal_angle: N, projection_sd: N, gap_sd: N, left_sd: N, right_sd: N, fin_projection_sd: N, width_sd: N, height_sd: N, vertical_angle_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.overhangFinsShade(m(projection, projection_sd), m(gap, gap_sd), m(left, left_sd), m(right, right_sd), m(fin_projection, fin_projection_sd), m(width, width_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(horizontal_angle, horizontal_angle_sd)));

/** The angle of a slope from its rise and run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PITCH_ANGLE_U
 * @param rise The value of rise, as in PITCH_ANGLE.
 * @param run The value of run, as in PITCH_ANGLE.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param run_sd Standard deviation of run, in the unit of run; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const pitchAngleU = (rise: N, run: N, rise_sd: N, run_sd: N): Row =>
  uRows(() => engine().f64.pitchAngle(m(rise, rise_sd), m(run, run_sd)));

/** The pitch (rise / run) of a slope at an angle, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PITCH_FROM_ANGLE_U
 * @param angle The value of angle, as in PITCH_FROM_ANGLE.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const pitchFromAngleU = (angle: N, angle_sd: N): Row =>
  uRows(() => engine().f64.pitchFromAngle(m(angle, angle_sd)));

/** The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SLOPE_FACTOR_U
 * @param pitch The value of pitch, as in SLOPE_FACTOR.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const slopeFactorU = (pitch: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.slopeFactor(m(pitch, pitch_sd)));

/** The length of a common rafter over a horizontal run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAFTER_LENGTH_U
 * @param run The value of run, as in RAFTER_LENGTH.
 * @param pitch The value of pitch, as in RAFTER_LENGTH.
 * @param run_sd Standard deviation of run, in the unit of run; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rafterLengthU = (run: N, pitch: N, run_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.rafterLength(m(run, run_sd), m(pitch, pitch_sd)));

/** Hip or valley at a right corner, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HIP_VALLEY_U
 * @param rise The value of rise, as in HIP_VALLEY.
 * @param pitch_a The value of pitch_a, as in HIP_VALLEY.
 * @param pitch_b The value of pitch_b, as in HIP_VALLEY.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const hipValleyU = (rise: N, pitch_a: N, pitch_b: N, rise_sd: N, pitch_a_sd: N, pitch_b_sd: N): Row =>
  uRows(() => engine().f64.hipValley(m(rise, rise_sd), m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd)));

/** Sloped surface area from plan area, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ROOF_SURFACE_AREA_U
 * @param plan_area The value of plan_area, as in ROOF_SURFACE_AREA.
 * @param pitch The value of pitch, as in ROOF_SURFACE_AREA.
 * @param plan_area_sd Standard deviation of plan_area, in the unit of plan_area; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const roofSurfaceAreaU = (plan_area: N, pitch: N, plan_area_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.roofSurfaceArea(m(plan_area, plan_area_sd), m(pitch, pitch_sd)));

/** Triangular area of a symmetric gable end, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction GABLE_END_AREA_U
 * @param span The value of span, as in GABLE_END_AREA.
 * @param pitch The value of pitch, as in GABLE_END_AREA.
 * @param span_sd Standard deviation of span, in the unit of span; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const gableEndAreaU = (span: N, pitch: N, span_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.gableEndArea(m(span, span_sd), m(pitch, pitch_sd)));

/** Volume from end and middle cross sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PRISMOIDAL_VOLUME_U
 * @param a1 The value of a1, as in PRISMOIDAL_VOLUME.
 * @param am The value of am, as in PRISMOIDAL_VOLUME.
 * @param a2 The value of a2, as in PRISMOIDAL_VOLUME.
 * @param length The value of length, as in PRISMOIDAL_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param am_sd Standard deviation of am, in the unit of am; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param length_sd Standard deviation of length, in the unit of length; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const prismoidalVolumeU = (a1: N, am: N, a2: N, length: N, a1_sd: N, am_sd: N, a2_sd: N, length_sd: N): Row =>
  uRows(() => engine().f64.prismoidalVolume(m(a1, a1_sd), m(am, am_sd), m(a2, a2_sd), m(length, length_sd)));

/** Volume from average end area, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction AVERAGE_END_AREA_VOLUME_U
 * @param a1 The value of a1, as in AVERAGE_END_AREA_VOLUME.
 * @param a2 The value of a2, as in AVERAGE_END_AREA_VOLUME.
 * @param length The value of length, as in AVERAGE_END_AREA_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param length_sd Standard deviation of length, in the unit of length; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const averageEndAreaVolumeU = (a1: N, a2: N, length: N, a1_sd: N, a2_sd: N, length_sd: N): Row =>
  uRows(() => engine().f64.averageEndAreaVolume(m(a1, a1_sd), m(a2, a2_sd), m(length, length_sd)));

/** Volume between similar parallel end sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FRUSTUM_VOLUME_U
 * @param a1 The value of a1, as in FRUSTUM_VOLUME.
 * @param a2 The value of a2, as in FRUSTUM_VOLUME.
 * @param height The value of height, as in FRUSTUM_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const frustumVolumeU = (a1: N, a2: N, height: N, a1_sd: N, a2_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.frustumVolume(m(a1, a1_sd), m(a2, a2_sd), m(height, height_sd)));

/** Volume between circular end sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction CONE_FRUSTUM_VOLUME_U
 * @param r1 The value of r1, as in CONE_FRUSTUM_VOLUME.
 * @param r2 The value of r2, as in CONE_FRUSTUM_VOLUME.
 * @param height The value of height, as in CONE_FRUSTUM_VOLUME.
 * @param r1_sd Standard deviation of r1, in the unit of r1; an empty cell counts as 0.
 * @param r2_sd Standard deviation of r2, in the unit of r2; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const coneFrustumVolumeU = (r1: N, r2: N, height: N, r1_sd: N, r2_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.coneFrustumVolume(m(r1, r1_sd), m(r2, r2_sd), m(height, height_sd)));

/** Volume of a spherical cap, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SPHERICAL_CAP_VOLUME_U
 * @param radius The value of radius, as in SPHERICAL_CAP_VOLUME.
 * @param height The value of height, as in SPHERICAL_CAP_VOLUME.
 * @param radius_sd Standard deviation of radius, in the unit of radius; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const sphericalCapVolumeU = (radius: N, height: N, radius_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.sphericalCapVolume(m(radius, radius_sd), m(height, height_sd)));

/** Excel numeric cells use double precision. */ type N = number; type Range = N[][]; type Six = [N, N, N, N, N, N]; type Nine = [...Six, N, N, N]; type Row = (N | boolean | string | Error)[][]; const row = (fn: () => Record<string, N | boolean>): Row => call(() => [Object.values(fn())]); const ring = (points: N[]): N[] => [points.length / 2, ...points]; function packed(values: Range, count: N, name: string): N[] { const flat = values.flat(); if (flat.length !== count) throw new ArchGeomError(1, "invalid_input", name, `needs ${String(count)} values`); return flat; } /** Circular arc from chord and rise, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ARC_FROM_CHORD_RISE_U
 * @param chord The value of chord, as in ARC_FROM_CHORD_RISE.
 * @param rise The value of rise, as in ARC_FROM_CHORD_RISE.
 * @param chord_sd Standard deviation of chord, in the unit of chord; an empty cell counts as 0.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const arcFromChordRiseU = (chord: N, rise: N, chord_sd: N, rise_sd: N): Row =>
  uRows(() => engine().f64.arcFromChordRise(m(chord, chord_sd), m(rise, rise_sd)));

/** Circular arc from radius and angle, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ARC_FROM_RADIUS_ANGLE_U
 * @param radius The value of radius, as in ARC_FROM_RADIUS_ANGLE.
 * @param angle The value of angle, as in ARC_FROM_RADIUS_ANGLE.
 * @param radius_sd Standard deviation of radius, in the unit of radius; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const arcFromRadiusAngleU = (radius: N, angle: N, radius_sd: N, angle_sd: N): Row =>
  uRows(() => engine().f64.arcFromRadiusAngle(m(radius, radius_sd), m(angle, angle_sd)));

/** Straight flight with equal risers, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction STAIR_LAYOUT_U
 * @param total_rise The value of total_rise, as in STAIR_LAYOUT.
 * @param max_riser The value of max_riser, as in STAIR_LAYOUT.
 * @param tread The value of tread, as in STAIR_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param tread_sd Standard deviation of tread, in the unit of tread; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const stairLayoutU = (total_rise: N, max_riser: N, tread: N, total_rise_sd: N, max_riser_sd: N, tread_sd: N): Row =>
  uRows(() => engine().f64.stairLayout(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(tread, tread_sd)));

/** Equal ramp runs with landings between them, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAMP_LAYOUT_U
 * @param total_rise The value of total_rise, as in RAMP_LAYOUT.
 * @param max_slope The value of max_slope, as in RAMP_LAYOUT.
 * @param max_run_rise The value of max_run_rise, as in RAMP_LAYOUT.
 * @param landing The value of landing, as in RAMP_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_slope_sd Standard deviation of max_slope, in the unit of max_slope; an empty cell counts as 0.
 * @param max_run_rise_sd Standard deviation of max_run_rise, in the unit of max_run_rise; an empty cell counts as 0.
 * @param landing_sd Standard deviation of landing, in the unit of landing; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rampLayoutU = (total_rise: N, max_slope: N, max_run_rise: N, landing: N, total_rise_sd: N, max_slope_sd: N, max_run_rise_sd: N, landing_sd: N): Row =>
  uRows(() => engine().f64.rampLayout(m(total_rise, total_rise_sd), m(max_slope, max_slope_sd), m(max_run_rise, max_run_rise_sd), m(landing, landing_sd)));

/** Sun angles relative to the wall outward normal, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SHADOW_ANGLES_U
 * @param altitude The value of altitude, as in SHADOW_ANGLES.
 * @param azimuth The value of azimuth, as in SHADOW_ANGLES.
 * @param wall_azimuth The value of wall_azimuth, as in SHADOW_ANGLES.
 * @param altitude_sd Standard deviation of altitude, in the unit of altitude; an empty cell counts as 0.
 * @param azimuth_sd Standard deviation of azimuth, in the unit of azimuth; an empty cell counts as 0.
 * @param wall_azimuth_sd Standard deviation of wall_azimuth, in the unit of wall_azimuth; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const shadowAnglesU = (altitude: N, azimuth: N, wall_azimuth: N, altitude_sd: N, azimuth_sd: N, wall_azimuth_sd: N): Row =>
  uRows(() => engine().f64.shadowAngles(m(altitude, altitude_sd), m(azimuth, azimuth_sd), m(wall_azimuth, wall_azimuth_sd)));

/** Window height fraction shaded by an infinite overhang, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_SHADE_U
 * @param projection The value of projection, as in OVERHANG_SHADE.
 * @param gap The value of gap, as in OVERHANG_SHADE.
 * @param height The value of height, as in OVERHANG_SHADE.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangShadeU = (projection: N, gap: N, height: N, vertical_angle: N, projection_sd: N, gap_sd: N, height_sd: N, vertical_angle_sd: N): Row =>
  uRows(() => engine().f64.overhangShade(m(projection, projection_sd), m(gap, gap_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd)));

/** Projection needed for a shaded height fraction, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_PROJECTION_U
 * @param gap The value of gap, as in OVERHANG_PROJECTION.
 * @param height The value of height, as in OVERHANG_PROJECTION.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_PROJECTION.
 * @param fraction The value of fraction, as in OVERHANG_PROJECTION.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param fraction_sd Standard deviation of fraction, in the unit of fraction; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangProjectionU = (gap: N, height: N, vertical_angle: N, fraction: N, gap_sd: N, height_sd: N, vertical_angle_sd: N, fraction_sd: N): Row =>
  uRows(() => engine().f64.overhangProjection(m(gap, gap_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(fraction, fraction_sd)));

/** Window width fraction shaded by an infinite fin, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FIN_SHADE_U
 * @param projection The value of projection, as in FIN_SHADE.
 * @param gap The value of gap, as in FIN_SHADE.
 * @param width The value of width, as in FIN_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in FIN_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const finShadeU = (projection: N, gap: N, width: N, horizontal_angle: N, projection_sd: N, gap_sd: N, width_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.finShade(m(projection, projection_sd), m(gap, gap_sd), m(width, width_sd), m(horizontal_angle, horizontal_angle_sd)));

/** Slopes of a curved ramp and its centreline length, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction CURVED_RAMP_SLOPES_U
 * @param rise The value of rise, as in CURVED_RAMP_SLOPES.
 * @param turn The value of turn, as in CURVED_RAMP_SLOPES.
 * @param centre_radius The value of centre_radius, as in CURVED_RAMP_SLOPES.
 * @param width The value of width, as in CURVED_RAMP_SLOPES.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param centre_radius_sd Standard deviation of centre_radius, in the unit of centre_radius; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const curvedRampSlopesU = (rise: N, turn: N, centre_radius: N, width: N, rise_sd: N, turn_sd: N, centre_radius_sd: N, width_sd: N): Row =>
  uRows(() => engine().f64.curvedRampSlopes(m(rise, rise_sd), m(turn, turn_sd), m(centre_radius, centre_radius_sd), m(width, width_sd)));

/** Resultant of perpendicular running and cross slopes, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RESULTANT_SLOPE_U
 * @param running The value of running, as in RESULTANT_SLOPE.
 * @param cross The value of cross, as in RESULTANT_SLOPE.
 * @param running_sd Standard deviation of running, in the unit of running; an empty cell counts as 0.
 * @param cross_sd Standard deviation of cross, in the unit of cross; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const resultantSlopeU = (running: N, cross: N, running_sd: N, cross_sd: N): Row =>
  uRows(() => engine().f64.resultantSlope(m(running, running_sd), m(cross, cross_sd)));

/** Hip or valley at an interior corner, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HIP_VALLEY_AT_CORNER_U
 * @param rise The value of rise, as in HIP_VALLEY_AT_CORNER.
 * @param pitch_a The value of pitch_a, as in HIP_VALLEY_AT_CORNER.
 * @param pitch_b The value of pitch_b, as in HIP_VALLEY_AT_CORNER.
 * @param corner The value of corner, as in HIP_VALLEY_AT_CORNER.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @param corner_sd Standard deviation of corner, in the unit of corner; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const hipValleyAtCornerU = (rise: N, pitch_a: N, pitch_b: N, corner: N, rise_sd: N, pitch_a_sd: N, pitch_b_sd: N, corner_sd: N): Row =>
  uRows(() => engine().f64.hipValleyAtCorner(m(rise, rise_sd), m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd), m(corner, corner_sd)));

/** Window area fraction shaded by a finite horizontal overhang, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FINITE_OVERHANG_SHADE_U
 * @param overhang Four finite lengths as in FINITE_OVERHANG_SHADE.
 * @param width The value of width, as in FINITE_OVERHANG_SHADE.
 * @param height The value of height, as in FINITE_OVERHANG_SHADE.
 * @param vertical_angle The value of vertical_angle, as in FINITE_OVERHANG_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in FINITE_OVERHANG_SHADE.
 * @param overhang_sd Four standard deviations of the overhang values, same order; empty counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const finiteOverhangShadeU = (overhang: Range, width: N, height: N, vertical_angle: N, horizontal_angle: N, overhang_sd: Range, width_sd: N, height_sd: N, vertical_angle_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.finiteOverhangShade(...four(overhang, overhang_sd, "overhang"), m(width, width_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(horizontal_angle, horizontal_angle_sd)));

/** Spiral flight with equal risers and walkline treads, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SPIRAL_STAIR_LAYOUT_U
 * @param total_rise The value of total_rise, as in SPIRAL_STAIR_LAYOUT.
 * @param max_riser The value of max_riser, as in SPIRAL_STAIR_LAYOUT.
 * @param turn The value of turn, as in SPIRAL_STAIR_LAYOUT.
 * @param walkline_radius The value of walkline_radius, as in SPIRAL_STAIR_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param walkline_radius_sd Standard deviation of walkline_radius, in the unit of walkline_radius; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const spiralStairLayoutU = (total_rise: N, max_riser: N, turn: N, walkline_radius: N, total_rise_sd: N, max_riser_sd: N, turn_sd: N, walkline_radius_sd: N): Row =>
  uRows(() => engine().f64.spiralStairLayout(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(turn, turn_sd), m(walkline_radius, walkline_radius_sd)));

/** A measured number; an empty or missing standard deviation counts as 0. */
const m = (value: N, sd: N): { value: N; stdDev: N } => ({
  value,
  stdDev: (sd as N | string | undefined) === undefined || (sd as N | string) === "" ? 0 : sd,
});
/** Four measured numbers from two ranges of four cells. */
function four(values: Range, sds: Range, name: string): [Meas, Meas, Meas, Meas] {
  const v = packed(values, 4, name);
  const s = packed(sds, 4, `${name}_sd`);
  return [m(v[0] ?? 0, s[0] ?? 0), m(v[1] ?? 0, s[1] ?? 0), m(v[2] ?? 0, s[2] ?? 0), m(v[3] ?? 0, s[3] ?? 0)];
}
type Meas = { value: N; stdDev: N };
/** Rows value, std_dev, note for each output; an unavailable output has #N/A and the reason. */
function uRows(fn: () => Uncertain | UncertainFields<string>): Row {
  return call(() => {
    const result = fn();
    const single = typeof result.value !== "object" || result.value === null;
    const names = single ? [""] : Object.keys(result.value as Record<string, N | null>);
    return names.map((name) => {
      const pick = <T>(x: unknown): T => (single ? x : (x as Record<string, unknown>)[name]) as T;
      const value = pick<N | null>(result.value);
      const stdDev = pick<N | null>(result.stdDev);
      if (value === null || stdDev === null) {
        const reason = single ? Object.values(result.unavailable)[0] : result.unavailable[name];
        const text = reason ?? "no usable uncertainty for this output";
        return [unavailable(text), unavailable(text), text];
      }
      const hits = result.warnings.filter((w) => single || w.output === name);
      const note = hits
        .map((w) => `near_limit${w.input === "" ? "" : `: ${w.input}`}`)
        .join("; ");
      return [value, stdDev, note];
    });
  });
}

/** winder tread, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction WINDER_TREAD_U
 * @param angle The value of angle, as in WINDER_TREAD.
 * @param inner_distance The value of inner_distance, as in WINDER_TREAD.
 * @param stair_width The value of stair_width, as in WINDER_TREAD.
 * @param walkline_distance The value of walkline_distance, as in WINDER_TREAD.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @param inner_distance_sd Standard deviation of inner_distance, in the unit of inner_distance; an empty cell counts as 0.
 * @param stair_width_sd Standard deviation of stair_width, in the unit of stair_width; an empty cell counts as 0.
 * @param walkline_distance_sd Standard deviation of walkline_distance, in the unit of walkline_distance; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const winderTreadU = (angle: N, inner_distance: N, stair_width: N, walkline_distance: N, angle_sd: N, inner_distance_sd: N, stair_width_sd: N, walkline_distance_sd: N): Row =>
  uRows(() => engine().f64.winderTread(m(angle, angle_sd), m(inner_distance, inner_distance_sd), m(stair_width, stair_width_sd), m(walkline_distance, walkline_distance_sd)));

/** flight clear height, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FLIGHT_CLEAR_HEIGHT_U
 * @param total_rise The value of total_rise, as in FLIGHT_CLEAR_HEIGHT.
 * @param total_run The value of total_run, as in FLIGHT_CLEAR_HEIGHT.
 * @param opening_start The value of opening_start, as in FLIGHT_CLEAR_HEIGHT.
 * @param opening_height The value of opening_height, as in FLIGHT_CLEAR_HEIGHT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param total_run_sd Standard deviation of total_run, in the unit of total_run; an empty cell counts as 0.
 * @param opening_start_sd Standard deviation of opening_start, in the unit of opening_start; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const flightClearHeightU = (total_rise: N, total_run: N, opening_start: N, opening_height: N, total_rise_sd: N, total_run_sd: N, opening_start_sd: N, opening_height_sd: N): Row =>
  uRows(() => engine().f64.flightClearHeight(m(total_rise, total_rise_sd), m(total_run, total_run_sd), m(opening_start, opening_start_sd), m(opening_height, opening_height_sd)));

/** winder clear height, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction WINDER_CLEAR_HEIGHT_U
 * @param turn The value of turn, as in WINDER_CLEAR_HEIGHT.
 * @param winder_rise The value of winder_rise, as in WINDER_CLEAR_HEIGHT.
 * @param opening_angle The value of opening_angle, as in WINDER_CLEAR_HEIGHT.
 * @param opening_height The value of opening_height, as in WINDER_CLEAR_HEIGHT.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param winder_rise_sd Standard deviation of winder_rise, in the unit of winder_rise; an empty cell counts as 0.
 * @param opening_angle_sd Standard deviation of opening_angle, in the unit of opening_angle; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const winderClearHeightU = (turn: N, winder_rise: N, opening_angle: N, opening_height: N, turn_sd: N, winder_rise_sd: N, opening_angle_sd: N, opening_height_sd: N): Row =>
  uRows(() => engine().f64.winderClearHeight(m(turn, turn_sd), m(winder_rise, winder_rise_sd), m(opening_angle, opening_angle_sd), m(opening_height, opening_height_sd)));

/** headroom opening start, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HEADROOM_OPENING_START_U
 * @param total_rise The value of total_rise, as in HEADROOM_OPENING_START.
 * @param total_run The value of total_run, as in HEADROOM_OPENING_START.
 * @param opening_height The value of opening_height, as in HEADROOM_OPENING_START.
 * @param min_clear The value of min_clear, as in HEADROOM_OPENING_START.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param total_run_sd Standard deviation of total_run, in the unit of total_run; an empty cell counts as 0.
 * @param opening_height_sd Standard deviation of opening_height, in the unit of opening_height; an empty cell counts as 0.
 * @param min_clear_sd Standard deviation of min_clear, in the unit of min_clear; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const headroomOpeningStartU = (total_rise: N, total_run: N, opening_height: N, min_clear: N, total_rise_sd: N, total_run_sd: N, opening_height_sd: N, min_clear_sd: N): Row =>
  uRows(() => engine().f64.headroomOpeningStart(m(total_rise, total_rise_sd), m(total_run, total_run_sd), m(opening_height, opening_height_sd), m(min_clear, min_clear_sd)));

/** stair landings, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction STAIR_LANDINGS_U
 * @param total_rise The value of total_rise, as in STAIR_LANDINGS.
 * @param max_riser The value of max_riser, as in STAIR_LANDINGS.
 * @param max_flight_rise The value of max_flight_rise, as in STAIR_LANDINGS.
 * @param tread_depth The value of tread_depth, as in STAIR_LANDINGS.
 * @param landing_depth The value of landing_depth, as in STAIR_LANDINGS.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param max_flight_rise_sd Standard deviation of max_flight_rise, in the unit of max_flight_rise; an empty cell counts as 0.
 * @param tread_depth_sd Standard deviation of tread_depth, in the unit of tread_depth; an empty cell counts as 0.
 * @param landing_depth_sd Standard deviation of landing_depth, in the unit of landing_depth; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const stairLandingsU = (total_rise: N, max_riser: N, max_flight_rise: N, tread_depth: N, landing_depth: N, total_rise_sd: N, max_riser_sd: N, max_flight_rise_sd: N, tread_depth_sd: N, landing_depth_sd: N): Row =>
  uRows(() => engine().f64.stairLandings(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(max_flight_rise, max_flight_rise_sd), m(tread_depth, tread_depth_sd), m(landing_depth, landing_depth_sd)));

/** rafter cuts, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAFTER_CUTS_U
 * @param pitch_a The value of pitch_a, as in RAFTER_CUTS.
 * @param pitch_b The value of pitch_b, as in RAFTER_CUTS.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rafterCutsU = (pitch_a: N, pitch_b: N, pitch_a_sd: N, pitch_b_sd: N): Row =>
  uRows(() => engine().f64.rafterCuts(m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd)));

/** overhang fins shade, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_FINS_SHADE_U
 * @param projection The value of projection, as in OVERHANG_FINS_SHADE.
 * @param gap The value of gap, as in OVERHANG_FINS_SHADE.
 * @param left The value of left, as in OVERHANG_FINS_SHADE.
 * @param right The value of right, as in OVERHANG_FINS_SHADE.
 * @param fin_projection The value of fin_projection, as in OVERHANG_FINS_SHADE.
 * @param width The value of width, as in OVERHANG_FINS_SHADE.
 * @param height The value of height, as in OVERHANG_FINS_SHADE.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_FINS_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in OVERHANG_FINS_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param left_sd Standard deviation of left, in the unit of left; an empty cell counts as 0.
 * @param right_sd Standard deviation of right, in the unit of right; an empty cell counts as 0.
 * @param fin_projection_sd Standard deviation of fin_projection, in the unit of fin_projection; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangFinsShadeU = (projection: N, gap: N, left: N, right: N, fin_projection: N, width: N, height: N, vertical_angle: N, horizontal_angle: N, projection_sd: N, gap_sd: N, left_sd: N, right_sd: N, fin_projection_sd: N, width_sd: N, height_sd: N, vertical_angle_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.overhangFinsShade(m(projection, projection_sd), m(gap, gap_sd), m(left, left_sd), m(right, right_sd), m(fin_projection, fin_projection_sd), m(width, width_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(horizontal_angle, horizontal_angle_sd)));

/** The angle of a slope from its rise and run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PITCH_ANGLE_U
 * @param rise The value of rise, as in PITCH_ANGLE.
 * @param run The value of run, as in PITCH_ANGLE.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param run_sd Standard deviation of run, in the unit of run; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const pitchAngleU = (rise: N, run: N, rise_sd: N, run_sd: N): Row =>
  uRows(() => engine().f64.pitchAngle(m(rise, rise_sd), m(run, run_sd)));

/** The pitch (rise / run) of a slope at an angle, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PITCH_FROM_ANGLE_U
 * @param angle The value of angle, as in PITCH_FROM_ANGLE.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const pitchFromAngleU = (angle: N, angle_sd: N): Row =>
  uRows(() => engine().f64.pitchFromAngle(m(angle, angle_sd)));

/** The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SLOPE_FACTOR_U
 * @param pitch The value of pitch, as in SLOPE_FACTOR.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const slopeFactorU = (pitch: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.slopeFactor(m(pitch, pitch_sd)));

/** The length of a common rafter over a horizontal run, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAFTER_LENGTH_U
 * @param run The value of run, as in RAFTER_LENGTH.
 * @param pitch The value of pitch, as in RAFTER_LENGTH.
 * @param run_sd Standard deviation of run, in the unit of run; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rafterLengthU = (run: N, pitch: N, run_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.rafterLength(m(run, run_sd), m(pitch, pitch_sd)));

/** Hip or valley at a right corner, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HIP_VALLEY_U
 * @param rise The value of rise, as in HIP_VALLEY.
 * @param pitch_a The value of pitch_a, as in HIP_VALLEY.
 * @param pitch_b The value of pitch_b, as in HIP_VALLEY.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const hipValleyU = (rise: N, pitch_a: N, pitch_b: N, rise_sd: N, pitch_a_sd: N, pitch_b_sd: N): Row =>
  uRows(() => engine().f64.hipValley(m(rise, rise_sd), m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd)));

/** Sloped surface area from plan area, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ROOF_SURFACE_AREA_U
 * @param plan_area The value of plan_area, as in ROOF_SURFACE_AREA.
 * @param pitch The value of pitch, as in ROOF_SURFACE_AREA.
 * @param plan_area_sd Standard deviation of plan_area, in the unit of plan_area; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const roofSurfaceAreaU = (plan_area: N, pitch: N, plan_area_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.roofSurfaceArea(m(plan_area, plan_area_sd), m(pitch, pitch_sd)));

/** Triangular area of a symmetric gable end, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction GABLE_END_AREA_U
 * @param span The value of span, as in GABLE_END_AREA.
 * @param pitch The value of pitch, as in GABLE_END_AREA.
 * @param span_sd Standard deviation of span, in the unit of span; an empty cell counts as 0.
 * @param pitch_sd Standard deviation of pitch, in the unit of pitch; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const gableEndAreaU = (span: N, pitch: N, span_sd: N, pitch_sd: N): Row =>
  uRows(() => engine().f64.gableEndArea(m(span, span_sd), m(pitch, pitch_sd)));

/** Volume from end and middle cross sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction PRISMOIDAL_VOLUME_U
 * @param a1 The value of a1, as in PRISMOIDAL_VOLUME.
 * @param am The value of am, as in PRISMOIDAL_VOLUME.
 * @param a2 The value of a2, as in PRISMOIDAL_VOLUME.
 * @param length The value of length, as in PRISMOIDAL_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param am_sd Standard deviation of am, in the unit of am; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param length_sd Standard deviation of length, in the unit of length; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const prismoidalVolumeU = (a1: N, am: N, a2: N, length: N, a1_sd: N, am_sd: N, a2_sd: N, length_sd: N): Row =>
  uRows(() => engine().f64.prismoidalVolume(m(a1, a1_sd), m(am, am_sd), m(a2, a2_sd), m(length, length_sd)));

/** Volume from average end area, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction AVERAGE_END_AREA_VOLUME_U
 * @param a1 The value of a1, as in AVERAGE_END_AREA_VOLUME.
 * @param a2 The value of a2, as in AVERAGE_END_AREA_VOLUME.
 * @param length The value of length, as in AVERAGE_END_AREA_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param length_sd Standard deviation of length, in the unit of length; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const averageEndAreaVolumeU = (a1: N, a2: N, length: N, a1_sd: N, a2_sd: N, length_sd: N): Row =>
  uRows(() => engine().f64.averageEndAreaVolume(m(a1, a1_sd), m(a2, a2_sd), m(length, length_sd)));

/** Volume between similar parallel end sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FRUSTUM_VOLUME_U
 * @param a1 The value of a1, as in FRUSTUM_VOLUME.
 * @param a2 The value of a2, as in FRUSTUM_VOLUME.
 * @param height The value of height, as in FRUSTUM_VOLUME.
 * @param a1_sd Standard deviation of a1, in the unit of a1; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, in the unit of a2; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const frustumVolumeU = (a1: N, a2: N, height: N, a1_sd: N, a2_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.frustumVolume(m(a1, a1_sd), m(a2, a2_sd), m(height, height_sd)));

/** Volume between circular end sections, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction CONE_FRUSTUM_VOLUME_U
 * @param r1 The value of r1, as in CONE_FRUSTUM_VOLUME.
 * @param r2 The value of r2, as in CONE_FRUSTUM_VOLUME.
 * @param height The value of height, as in CONE_FRUSTUM_VOLUME.
 * @param r1_sd Standard deviation of r1, in the unit of r1; an empty cell counts as 0.
 * @param r2_sd Standard deviation of r2, in the unit of r2; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const coneFrustumVolumeU = (r1: N, r2: N, height: N, r1_sd: N, r2_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.coneFrustumVolume(m(r1, r1_sd), m(r2, r2_sd), m(height, height_sd)));

/** Volume of a spherical cap, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SPHERICAL_CAP_VOLUME_U
 * @param radius The value of radius, as in SPHERICAL_CAP_VOLUME.
 * @param height The value of height, as in SPHERICAL_CAP_VOLUME.
 * @param radius_sd Standard deviation of radius, in the unit of radius; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const sphericalCapVolumeU = (radius: N, height: N, radius_sd: N, height_sd: N): Row =>
  uRows(() => engine().f64.sphericalCapVolume(m(radius, radius_sd), m(height, height_sd)));

/** Circular arc from chord and rise, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ARC_FROM_CHORD_RISE_U
 * @param chord The value of chord, as in ARC_FROM_CHORD_RISE.
 * @param rise The value of rise, as in ARC_FROM_CHORD_RISE.
 * @param chord_sd Standard deviation of chord, in the unit of chord; an empty cell counts as 0.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const arcFromChordRiseU = (chord: N, rise: N, chord_sd: N, rise_sd: N): Row =>
  uRows(() => engine().f64.arcFromChordRise(m(chord, chord_sd), m(rise, rise_sd)));

/** Circular arc from radius and angle, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction ARC_FROM_RADIUS_ANGLE_U
 * @param radius The value of radius, as in ARC_FROM_RADIUS_ANGLE.
 * @param angle The value of angle, as in ARC_FROM_RADIUS_ANGLE.
 * @param radius_sd Standard deviation of radius, in the unit of radius; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const arcFromRadiusAngleU = (radius: N, angle: N, radius_sd: N, angle_sd: N): Row =>
  uRows(() => engine().f64.arcFromRadiusAngle(m(radius, radius_sd), m(angle, angle_sd)));

/** Straight flight with equal risers, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction STAIR_LAYOUT_U
 * @param total_rise The value of total_rise, as in STAIR_LAYOUT.
 * @param max_riser The value of max_riser, as in STAIR_LAYOUT.
 * @param tread The value of tread, as in STAIR_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param tread_sd Standard deviation of tread, in the unit of tread; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const stairLayoutU = (total_rise: N, max_riser: N, tread: N, total_rise_sd: N, max_riser_sd: N, tread_sd: N): Row =>
  uRows(() => engine().f64.stairLayout(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(tread, tread_sd)));

/** Equal ramp runs with landings between them, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RAMP_LAYOUT_U
 * @param total_rise The value of total_rise, as in RAMP_LAYOUT.
 * @param max_slope The value of max_slope, as in RAMP_LAYOUT.
 * @param max_run_rise The value of max_run_rise, as in RAMP_LAYOUT.
 * @param landing The value of landing, as in RAMP_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_slope_sd Standard deviation of max_slope, in the unit of max_slope; an empty cell counts as 0.
 * @param max_run_rise_sd Standard deviation of max_run_rise, in the unit of max_run_rise; an empty cell counts as 0.
 * @param landing_sd Standard deviation of landing, in the unit of landing; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const rampLayoutU = (total_rise: N, max_slope: N, max_run_rise: N, landing: N, total_rise_sd: N, max_slope_sd: N, max_run_rise_sd: N, landing_sd: N): Row =>
  uRows(() => engine().f64.rampLayout(m(total_rise, total_rise_sd), m(max_slope, max_slope_sd), m(max_run_rise, max_run_rise_sd), m(landing, landing_sd)));

/** Sun angles relative to the wall outward normal, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SHADOW_ANGLES_U
 * @param altitude The value of altitude, as in SHADOW_ANGLES.
 * @param azimuth The value of azimuth, as in SHADOW_ANGLES.
 * @param wall_azimuth The value of wall_azimuth, as in SHADOW_ANGLES.
 * @param altitude_sd Standard deviation of altitude, in the unit of altitude; an empty cell counts as 0.
 * @param azimuth_sd Standard deviation of azimuth, in the unit of azimuth; an empty cell counts as 0.
 * @param wall_azimuth_sd Standard deviation of wall_azimuth, in the unit of wall_azimuth; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const shadowAnglesU = (altitude: N, azimuth: N, wall_azimuth: N, altitude_sd: N, azimuth_sd: N, wall_azimuth_sd: N): Row =>
  uRows(() => engine().f64.shadowAngles(m(altitude, altitude_sd), m(azimuth, azimuth_sd), m(wall_azimuth, wall_azimuth_sd)));

/** Window height fraction shaded by an infinite overhang, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_SHADE_U
 * @param projection The value of projection, as in OVERHANG_SHADE.
 * @param gap The value of gap, as in OVERHANG_SHADE.
 * @param height The value of height, as in OVERHANG_SHADE.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangShadeU = (projection: N, gap: N, height: N, vertical_angle: N, projection_sd: N, gap_sd: N, height_sd: N, vertical_angle_sd: N): Row =>
  uRows(() => engine().f64.overhangShade(m(projection, projection_sd), m(gap, gap_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd)));

/** Projection needed for a shaded height fraction, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction OVERHANG_PROJECTION_U
 * @param gap The value of gap, as in OVERHANG_PROJECTION.
 * @param height The value of height, as in OVERHANG_PROJECTION.
 * @param vertical_angle The value of vertical_angle, as in OVERHANG_PROJECTION.
 * @param fraction The value of fraction, as in OVERHANG_PROJECTION.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param fraction_sd Standard deviation of fraction, in the unit of fraction; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const overhangProjectionU = (gap: N, height: N, vertical_angle: N, fraction: N, gap_sd: N, height_sd: N, vertical_angle_sd: N, fraction_sd: N): Row =>
  uRows(() => engine().f64.overhangProjection(m(gap, gap_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(fraction, fraction_sd)));

/** Window width fraction shaded by an infinite fin, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FIN_SHADE_U
 * @param projection The value of projection, as in FIN_SHADE.
 * @param gap The value of gap, as in FIN_SHADE.
 * @param width The value of width, as in FIN_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in FIN_SHADE.
 * @param projection_sd Standard deviation of projection, in the unit of projection; an empty cell counts as 0.
 * @param gap_sd Standard deviation of gap, in the unit of gap; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const finShadeU = (projection: N, gap: N, width: N, horizontal_angle: N, projection_sd: N, gap_sd: N, width_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.finShade(m(projection, projection_sd), m(gap, gap_sd), m(width, width_sd), m(horizontal_angle, horizontal_angle_sd)));

/** Slopes of a curved ramp and its centreline length, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction CURVED_RAMP_SLOPES_U
 * @param rise The value of rise, as in CURVED_RAMP_SLOPES.
 * @param turn The value of turn, as in CURVED_RAMP_SLOPES.
 * @param centre_radius The value of centre_radius, as in CURVED_RAMP_SLOPES.
 * @param width The value of width, as in CURVED_RAMP_SLOPES.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param centre_radius_sd Standard deviation of centre_radius, in the unit of centre_radius; an empty cell counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const curvedRampSlopesU = (rise: N, turn: N, centre_radius: N, width: N, rise_sd: N, turn_sd: N, centre_radius_sd: N, width_sd: N): Row =>
  uRows(() => engine().f64.curvedRampSlopes(m(rise, rise_sd), m(turn, turn_sd), m(centre_radius, centre_radius_sd), m(width, width_sd)));

/** Resultant of perpendicular running and cross slopes, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction RESULTANT_SLOPE_U
 * @param running The value of running, as in RESULTANT_SLOPE.
 * @param cross The value of cross, as in RESULTANT_SLOPE.
 * @param running_sd Standard deviation of running, in the unit of running; an empty cell counts as 0.
 * @param cross_sd Standard deviation of cross, in the unit of cross; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const resultantSlopeU = (running: N, cross: N, running_sd: N, cross_sd: N): Row =>
  uRows(() => engine().f64.resultantSlope(m(running, running_sd), m(cross, cross_sd)));

/** Hip or valley at an interior corner, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction HIP_VALLEY_AT_CORNER_U
 * @param rise The value of rise, as in HIP_VALLEY_AT_CORNER.
 * @param pitch_a The value of pitch_a, as in HIP_VALLEY_AT_CORNER.
 * @param pitch_b The value of pitch_b, as in HIP_VALLEY_AT_CORNER.
 * @param corner The value of corner, as in HIP_VALLEY_AT_CORNER.
 * @param rise_sd Standard deviation of rise, in the unit of rise; an empty cell counts as 0.
 * @param pitch_a_sd Standard deviation of pitch_a, in the unit of pitch_a; an empty cell counts as 0.
 * @param pitch_b_sd Standard deviation of pitch_b, in the unit of pitch_b; an empty cell counts as 0.
 * @param corner_sd Standard deviation of corner, in the unit of corner; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const hipValleyAtCornerU = (rise: N, pitch_a: N, pitch_b: N, corner: N, rise_sd: N, pitch_a_sd: N, pitch_b_sd: N, corner_sd: N): Row =>
  uRows(() => engine().f64.hipValleyAtCorner(m(rise, rise_sd), m(pitch_a, pitch_a_sd), m(pitch_b, pitch_b_sd), m(corner, corner_sd)));

/** Window area fraction shaded by a finite horizontal overhang, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction FINITE_OVERHANG_SHADE_U
 * @param overhang Four finite lengths as in FINITE_OVERHANG_SHADE.
 * @param width The value of width, as in FINITE_OVERHANG_SHADE.
 * @param height The value of height, as in FINITE_OVERHANG_SHADE.
 * @param vertical_angle The value of vertical_angle, as in FINITE_OVERHANG_SHADE.
 * @param horizontal_angle The value of horizontal_angle, as in FINITE_OVERHANG_SHADE.
 * @param overhang_sd Four standard deviations of the overhang values, same order; empty counts as 0.
 * @param width_sd Standard deviation of width, in the unit of width; an empty cell counts as 0.
 * @param height_sd Standard deviation of height, in the unit of height; an empty cell counts as 0.
 * @param vertical_angle_sd Standard deviation of vertical_angle, in the unit of vertical_angle; an empty cell counts as 0.
 * @param horizontal_angle_sd Standard deviation of horizontal_angle, in the unit of horizontal_angle; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const finiteOverhangShadeU = (overhang: Range, width: N, height: N, vertical_angle: N, horizontal_angle: N, overhang_sd: Range, width_sd: N, height_sd: N, vertical_angle_sd: N, horizontal_angle_sd: N): Row =>
  uRows(() => engine().f64.finiteOverhangShade(...four(overhang, overhang_sd, "overhang"), m(width, width_sd), m(height, height_sd), m(vertical_angle, vertical_angle_sd), m(horizontal_angle, horizontal_angle_sd)));

/** Spiral flight with equal risers and walkline treads, with uncertainty. Row for each output: value, std_dev, note.
 * @customfunction SPIRAL_STAIR_LAYOUT_U
 * @param total_rise The value of total_rise, as in SPIRAL_STAIR_LAYOUT.
 * @param max_riser The value of max_riser, as in SPIRAL_STAIR_LAYOUT.
 * @param turn The value of turn, as in SPIRAL_STAIR_LAYOUT.
 * @param walkline_radius The value of walkline_radius, as in SPIRAL_STAIR_LAYOUT.
 * @param total_rise_sd Standard deviation of total_rise, in the unit of total_rise; an empty cell counts as 0.
 * @param max_riser_sd Standard deviation of max_riser, in the unit of max_riser; an empty cell counts as 0.
 * @param turn_sd Standard deviation of turn, in the unit of turn; an empty cell counts as 0.
 * @param walkline_radius_sd Standard deviation of walkline_radius, in the unit of walkline_radius; an empty cell counts as 0.
 * @returns Row for each output: value, std_dev (unit of the value), note (empty or a near_limit warning). */
export const spiralStairLayoutU = (total_rise: N, max_riser: N, turn: N, walkline_radius: N, total_rise_sd: N, max_riser_sd: N, turn_sd: N, walkline_radius_sd: N): Row =>
  uRows(() => engine().f64.spiralStairLayout(m(total_rise, total_rise_sd), m(max_riser, max_riser_sd), m(turn, turn_sd), m(walkline_radius, walkline_radius_sd)));
