/** Frozen C error kinds; full statuses also encode the C argument position. */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NOT_FINITE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_STD_DEV: 6; BAD_CORRELATION: 7; UNAVAILABLE: 8; BAD_CALL: 100 }>;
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
/** A measured input: a nominal value and its standard deviation (0 for an exact input). Inputs are independent. */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** A plain number or a measured record. */
export type Input = number | Measured;
/** A near_limit warning: the input within two standard deviations of a limit or seam ("" for a seam) and the affected output. */
export type UncertainWarning = Readonly<{ kind: "near_limit"; input: string; output: string }>;
/** Result of a measured call with one output. Unavailable outputs are null and named in unavailable. */
export type Uncertain = Readonly<{ value: number | null; stdDev: number | null; gradient: readonly number[] | null; warnings: readonly UncertainWarning[]; unavailable: Readonly<Record<string, string>> }>;
/** Result of a measured call with several outputs, keyed by output name. */
export type UncertainFields<K extends string> = Readonly<{ value: Readonly<Record<K, number | null>>; stdDev: Readonly<Record<K, number | null>>; gradient: Readonly<Record<K, readonly number[] | null>>; warnings: readonly UncertainWarning[]; unavailable: Readonly<Record<string, string>> }>;
/** A complete stair; `opening_start` is `null` when the flight has no tread. */
export type StairDesign = Readonly<{
  risers: number; riser: number; treads: number; total_run: number; angle: number;
  nosing_line: number; step_sum: number; riser_ok: boolean; tread_ok: boolean;
  step_sum_ok: boolean; all_ok: boolean; opening_start: number | null;
}>;
/** Areas and lengths of a rectangle roof. */
export type RoofAreas = Readonly<{
  plan_area: number; roof_area: number; eave_length: number; ridge_length: number;
  rake_length: number; hip_length: number; gable_wall_area: number; rise: number;
  rafter_length: number;
}>;
export interface Functions {
  winderTread(angle: number, inner_distance: number, stair_width: number, walkline_distance: number): WinderTread;
  winderTread(angle: Input, inner_distance: Input, stair_width: Input, walkline_distance: Input): UncertainFields<"narrow_width" | "walkline_width" | "wide_width" | "area">;
  flightClearHeight(total_rise: number, total_run: number, opening_start: number, opening_height: number): FlightClearance;
  flightClearHeight(total_rise: Input, total_run: Input, opening_start: Input, opening_height: Input): UncertainFields<"vertical" | "normal">;
  winderClearHeight(turn: number, winder_rise: number, opening_angle: number, opening_height: number): number;
  winderClearHeight(turn: Input, winder_rise: Input, opening_angle: Input, opening_height: Input): Uncertain;
  headroomOpeningStart(total_rise: number, total_run: number, opening_height: number, min_clear: number): number;
  headroomOpeningStart(total_rise: Input, total_run: Input, opening_height: Input, min_clear: Input): Uncertain;
  stairLandings(total_rise: number, max_riser: number, max_flight_rise: number, tread_depth: number, landing_depth: number): LandingLayout;
  stairLandings(total_rise: Input, max_riser: Input, max_flight_rise: Input, tread_depth: Input, landing_depth: Input): UncertainFields<"risers" | "flights" | "riser" | "landing_height" | "total_run">;
  rafterCuts(pitch_a: number, pitch_b: number): RafterCuts;
  rafterCuts(pitch_a: Input, pitch_b: Input): UncertainFields<"backing_a" | "backing_b" | "side_cut_a" | "side_cut_b">;
  hipRoofFraming(length: number, width: number, pitch: number, spacing: number): readonly RafterGroup[];
  overhangFinsShade(projection: number, gap: number, left: number, right: number, fin_projection: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
  overhangFinsShade(projection: Input, gap: Input, left: Input, right: Input, fin_projection: Input, width: Input, height: Input, vertical_angle: Input, horizontal_angle: Input): Uncertain;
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
  pitchAngle(rise: Input, run: Input): Uncertain;
  pitchFromAngle(angle: number): number;
  pitchFromAngle(angle: Input): Uncertain;
  slopeFactor(pitch: number): number;
  slopeFactor(pitch: Input): Uncertain;
  rafterLength(run: number, pitch: number): number;
  rafterLength(run: Input, pitch: Input): Uncertain;
  hipValley(rise: number, pitch_a: number, pitch_b: number): HipValley;
  hipValley(rise: Input, pitch_a: Input, pitch_b: Input): UncertainFields<"plan_length" | "length" | "pitch" | "plan_angle" | "dihedral">;
  roofSurfaceArea(plan_area: number, pitch: number): number;
  roofSurfaceArea(plan_area: Input, pitch: Input): Uncertain;
  gableEndArea(span: number, pitch: number): number;
  gableEndArea(span: Input, pitch: Input): Uncertain;
  prismoidalVolume(a1: number, am: number, a2: number, length: number): number;
  prismoidalVolume(a1: Input, am: Input, a2: Input, length: Input): Uncertain;
  averageEndAreaVolume(a1: number, a2: number, length: number): number;
  averageEndAreaVolume(a1: Input, a2: Input, length: Input): Uncertain;
  frustumVolume(a1: number, a2: number, height: number): number;
  frustumVolume(a1: Input, a2: Input, height: Input): Uncertain;
  coneFrustumVolume(r1: number, r2: number, height: number): number;
  coneFrustumVolume(r1: Input, r2: Input, height: Input): Uncertain;
  sphericalCapVolume(radius: number, height: number): number;
  sphericalCapVolume(radius: Input, height: Input): Uncertain;
  arcFromChordRise(chord: number, rise: number): ArcSegment;
  arcFromChordRise(chord: Input, rise: Input): UncertainFields<"radius" | "angle" | "chord" | "rise" | "arc_length" | "area">;
  arcFromRadiusAngle(radius: number, angle: number): ArcSegment;
  arcFromRadiusAngle(radius: Input, angle: Input): UncertainFields<"radius" | "angle" | "chord" | "rise" | "arc_length" | "area">;
  stairLayout(total_rise: number, max_riser: number, tread: number): StairLayout;
  stairLayout(total_rise: Input, max_riser: Input, tread: Input): UncertainFields<"risers" | "riser" | "treads" | "total_run" | "angle" | "nosing_line" | "step_sum">;
  /** A complete stair in one call. Plain numbers only; for a measured input use `stairLayout`, `roofSurfaceArea` and `gableEndArea`. */
  stairDesign(total_rise: number, max_riser: number, tread: number, riser_min: number, riser_max: number, tread_min: number, tread_max: number, step_sum_min: number, step_sum_max: number, opening_height: number, min_clear: number): StairDesign;
  /** Areas and lengths of a roof; `kind` is 0 for a gable roof and 1 for a hip roof. */
  roofAreas(kind: 0 | 1, length: number, width: number, pitch: number, overhang: number): RoofAreas;
  stairCheck(riser: number, tread: number, riser_min: number, riser_max: number, tread_min: number, tread_max: number, step_sum_min: number, step_sum_max: number): StairCheck;
  rampLayout(total_rise: number, max_slope: number, max_run_rise: number, landing: number): RampLayout;
  rampLayout(total_rise: Input, max_slope: Input, max_run_rise: Input, landing: Input): UncertainFields<"runs" | "run_rise" | "run_length" | "slope_length" | "total_length" | "angle">;
  rampCheck(rise: number, run: number, max_slope: number, max_run_rise: number): RampCheck;
  polygonProps(vertices: NumericArray): PolygonProps;
  polygonVolumeUnderPlane(z0: number, gx: number, gy: number, vertices: NumericArray): number;
  shadowAngles(altitude: number, azimuth: number, wall_azimuth: number): ShadowAngles;
  shadowAngles(altitude: Input, azimuth: Input, wall_azimuth: Input): UncertainFields<"horizontal" | "vertical" | "facing">;
  overhangShade(projection: number, gap: number, height: number, vertical_angle: number): number;
  overhangShade(projection: Input, gap: Input, height: Input, vertical_angle: Input): Uncertain;
  overhangProjection(gap: number, height: number, vertical_angle: number, fraction: number): number;
  overhangProjection(gap: Input, height: Input, vertical_angle: Input, fraction: Input): Uncertain;
  finShade(projection: number, gap: number, width: number, horizontal_angle: number): number;
  finShade(projection: Input, gap: Input, width: Input, horizontal_angle: Input): Uncertain;
  polygonWithHolesProps(rings: NumericArray): PolygonProps;
  curvedRampSlopes(rise: number, turn: number, centre_radius: number, width: number): CurvedRampSlopes;
  curvedRampSlopes(rise: Input, turn: Input, centre_radius: Input, width: Input): UncertainFields<"inner" | "centre" | "outer" | "centre_length">;
  resultantSlope(running: number, cross: number): number;
  resultantSlope(running: Input, cross: Input): Uncertain;
  hipValleyAtCorner(rise: number, pitch_a: number, pitch_b: number, corner: number): HipValley;
  hipValleyAtCorner(rise: Input, pitch_a: Input, pitch_b: Input, corner: Input): UncertainFields<"plan_length" | "length" | "pitch" | "plan_angle" | "dihedral">;
  finiteOverhangShade(projection: number, gap: number, left: number, right: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
  finiteOverhangShade(projection: Input, gap: Input, left: Input, right: Input, width: Input, height: Input, vertical_angle: Input, horizontal_angle: Input): Uncertain;
  spiralStairLayout(total_rise: number, max_riser: number, turn: number, walkline_radius: number): SpiralStairLayout;
  spiralStairLayout(total_rise: Input, max_riser: Input, turn: Input, walkline_radius: Input): UncertainFields<"risers" | "riser" | "treads" | "tread_angle" | "walkline_tread" | "walkline_angle" | "rise_per_turn">;
  gridVolume(columns: number, dx: number, dy: number, datum: number, heights: NumericArray): number;
  truncatedPrismVolume(x1: number, y1: number, x2: number, y2: number, x3: number, y3: number, h1: number, h2: number, h3: number): number;
  truncatedPrismVolume(x1: Input, y1: Input, x2: Input, y2: Input, x3: Input, y3: Input, h1: Input, h2: Input, h3: Input): Uncertain;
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
