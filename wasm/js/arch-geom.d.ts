/** Frozen C error kinds; full statuses also encode the C argument position. */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NOT_FINITE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export class ArchGeomError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export type HipValley = Readonly<{ plan_length: number; length: number; pitch: number; plan_angle: number; dihedral: number }>;
export type ArcSegment = Readonly<{ radius: number; angle: number; chord: number; rise: number; arc_length: number; area: number }>;
export type StairLayout = Readonly<{ risers: number; riser: number; treads: number; total_run: number; angle: number; nosing_line: number; step_sum: number }>;
export type StairCheck = Readonly<{ riser_ok: boolean; tread_ok: boolean; step_sum_ok: boolean }>;
export type RampLayout = Readonly<{ runs: number; run_rise: number; run_length: number; slope_length: number; total_length: number; angle: number }>;
export type RampCheck = Readonly<{ slope_ok: boolean; rise_ok: boolean }>;
export type PolygonProps = Readonly<{ area: number; signed_area: number; perimeter: number; cx: number; cy: number }>;
export type ShadowAngles = Readonly<{ horizontal: number; vertical: number; facing: boolean }>;
export type CurvedRampSlopes = Readonly<{ inner: number; centre: number; outer: number; centre_length: number }>;
export type SpiralStairLayout = Readonly<{ risers: number; riser: number; treads: number; tread_angle: number; walkline_tread: number; walkline_angle: number; rise_per_turn: number }>;
/** Packed coordinates, ring records, or row-major heights, as documented by the ABI. */
export type NumericArray = readonly number[] | Float32Array | Float64Array;
/** Identical members for f64 and f32; named results own their copied values. */
export type WinderTread = Readonly<{ narrow_width: number; walkline_width: number; wide_width: number; area: number }>;
export type FlightClearance = Readonly<{ vertical: number; normal: number }>;
export type LandingLayout = Readonly<{ risers: number; flights: number; landings: number; risers_longest: number; risers_shortest: number; riser: number; landing_height: number; total_run: number }>;
export type RafterCuts = Readonly<{ backing_a: number; backing_b: number; side_cut_a: number; side_cut_b: number }>;
export type RafterGroup = Readonly<{ kind: number; count: number; length: number }>;
export type WindowGridShade = Readonly<{ cells: readonly number[]; total: number }>;
export interface Functions {
  winderTread(angle: number, inner_distance: number, stair_width: number, walkline_distance: number): WinderTread;
  flightClearHeight(total_rise: number, total_run: number, opening_start: number, opening_height: number): FlightClearance;
  winderClearHeight(turn: number, winder_rise: number, opening_angle: number, opening_height: number): number;
  headroomOpeningStart(total_rise: number, total_run: number, opening_height: number, min_clear: number): number;
  stairLandings(total_rise: number, max_riser: number, max_flight_rise: number, tread_depth: number, landing_depth: number): LandingLayout;
  rafterCuts(pitch_a: number, pitch_b: number): RafterCuts;
  hipRoofFraming(length: number, width: number, pitch: number, spacing: number): readonly RafterGroup[];
  overhangFinsShade(projection: number, gap: number, left: number, right: number, fin_projection: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
  windowGridShade(projection: number, gap: number, left: number, right: number, fin_projection: number, window_width: number, window_height: number, spacing_x: number, spacing_y: number, columns: number, rows: number, vertical_angle: number, horizontal_angle: number): WindowGridShade;

  /** Clips a ring to the left of the line; gives the packed x, y pairs of the new ring. */
  polygonClipHalfPlane(line_start_x: number, line_start_y: number, line_end_x: number, line_end_y: number, vertices: NumericArray): readonly number[];
  /** Clips a ring to a strictly convex ring; gives the packed x, y pairs of the new ring. */
  polygonClipConvex(vertices: NumericArray, clip: NumericArray): readonly number[];
  /** Offsets a ring by a distance (inward is negative for a counterclockwise ring); gives packed x, y pairs. */
  polygonOffset(distance: number, miter_limit: number, vertices: NumericArray): readonly number[];
  /** Splits a ring into triangles; gives vertex indices in threes. */
  polygonTriangulate(vertices: NumericArray): readonly number[];

  call(name: string, args: readonly number[]): number[];
  pitchAngle(rise: number, run: number): number;
  pitchFromAngle(angle: number): number;
  slopeFactor(pitch: number): number;
  rafterLength(run: number, pitch: number): number;
  hipValley(rise: number, pitch_a: number, pitch_b: number): HipValley;
  roofSurfaceArea(plan_area: number, pitch: number): number;
  gableEndArea(span: number, pitch: number): number;
  prismoidalVolume(a1: number, am: number, a2: number, length: number): number;
  averageEndAreaVolume(a1: number, a2: number, length: number): number;
  frustumVolume(a1: number, a2: number, height: number): number;
  coneFrustumVolume(r1: number, r2: number, height: number): number;
  sphericalCapVolume(radius: number, height: number): number;
  arcFromChordRise(chord: number, rise: number): ArcSegment;
  arcFromRadiusAngle(radius: number, angle: number): ArcSegment;
  stairLayout(total_rise: number, max_riser: number, tread: number): StairLayout;
  stairCheck(riser: number, tread: number, riser_min: number, riser_max: number, tread_min: number, tread_max: number, step_sum_min: number, step_sum_max: number): StairCheck;
  rampLayout(total_rise: number, max_slope: number, max_run_rise: number, landing: number): RampLayout;
  rampCheck(rise: number, run: number, max_slope: number, max_run_rise: number): RampCheck;
  polygonProps(vertices: NumericArray): PolygonProps;
  polygonVolumeUnderPlane(z0: number, gx: number, gy: number, vertices: NumericArray): number;
  shadowAngles(altitude: number, azimuth: number, wall_azimuth: number): ShadowAngles;
  overhangShade(projection: number, gap: number, height: number, vertical_angle: number): number;
  overhangProjection(gap: number, height: number, vertical_angle: number, fraction: number): number;
  finShade(projection: number, gap: number, width: number, horizontal_angle: number): number;
  polygonWithHolesProps(rings: NumericArray): PolygonProps;
  curvedRampSlopes(rise: number, turn: number, centre_radius: number, width: number): CurvedRampSlopes;
  resultantSlope(running: number, cross: number): number;
  hipValleyAtCorner(rise: number, pitch_a: number, pitch_b: number, corner: number): HipValley;
  finiteOverhangShade(projection: number, gap: number, left: number, right: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
  spiralStairLayout(total_rise: number, max_riser: number, turn: number, walkline_radius: number): SpiralStairLayout;
  gridVolume(columns: number, dx: number, dy: number, datum: number, heights: NumericArray): number;
  truncatedPrismVolume(x1: number, y1: number, x2: number, y2: number, x3: number, y3: number, h1: number, h2: number, h3: number): number;
}
export interface LoadedModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Readonly<Functions>;
  readonly f32: Readonly<Functions>;
}
/** Supply bytes (including a view with an offset) or a compiled module; with no argument, load the packaged arch-geom.wasm (node:fs in Node, fetch in a browser). */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<LoadedModule>;
