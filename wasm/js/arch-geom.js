// @generated number-form sections by tools/gen_wasm_forms.py; the remaining binding is maintained by hand.
/** Plain WebAssembly calls for Node 22 and browsers. Only load() with no argument reads a file. */
/** @typedef {import("./arch-geom.js").Functions} Functions */
/** @typedef {import("./arch-geom.js").LoadedModule} LoadedModule */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NOT_FINITE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_STD_DEV: 6, BAD_CORRELATION: 7, UNAVAILABLE: 8, BAD_CALL: 100,
});

/** A full C status, its kind name, and copied core detail strings. */
export class ArchGeomError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "ArchGeomError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// BEGIN GENERATED NUMBER FORMS
/** @type {readonly (readonly [string, string, number, boolean, boolean, boolean])[]} */
const NUMBER_FORMS = [
  ["pitchAngle", "pitch_angle", 2, true, true, false],
  ["pitchFromAngle", "pitch_from_angle", 1, true, true, false],
  ["slopeFactor", "slope_factor", 1, true, true, false],
  ["rafterLength", "rafter_length", 2, true, true, false],
  ["hipValley", "hip_valley", 3, true, true, false],
  ["roofSurfaceArea", "roof_surface_area", 2, true, true, false],
  ["gableEndArea", "gable_end_area", 2, true, true, true],
  ["prismoidalVolume", "prismoidal_volume", 4, true, true, true],
  ["averageEndAreaVolume", "average_end_area_volume", 3, true, true, true],
  ["frustumVolume", "frustum_volume", 3, true, true, false],
  ["coneFrustumVolume", "cone_frustum_volume", 3, true, true, false],
  ["sphericalCapVolume", "spherical_cap_volume", 2, true, true, false],
  ["arcFromChordRise", "arc_from_chord_rise", 2, true, true, false],
  ["arcFromRadiusAngle", "arc_from_radius_angle", 2, true, true, false],
  ["stairLayout", "stair_layout", 3, true, true, false],
  ["stairCheck", "stair_check", 8, true, false, false],
  ["rampLayout", "ramp_layout", 4, true, true, false],
  ["rampCheck", "ramp_check", 4, true, true, false],
  ["polygonProps", "polygon_props", 1, true, false, false],
  ["polygonVolumeUnderPlane", "polygon_volume_under_plane", 4, true, false, false],
  ["shadowAngles", "shadow_angles", 3, true, true, false],
  ["overhangShade", "overhang_shade", 4, true, true, false],
  ["overhangProjection", "overhang_projection", 4, true, true, false],
  ["finShade", "fin_shade", 4, true, true, false],
  ["polygonWithHolesProps", "polygon_with_holes_props", 1, true, false, false],
  ["curvedRampSlopes", "curved_ramp_slopes", 4, true, true, false],
  ["resultantSlope", "resultant_slope", 2, true, true, false],
  ["hipValleyAtCorner", "hip_valley_at_corner", 4, true, true, false],
  ["finiteOverhangShade", "finite_overhang_shade", 8, true, false, false],
  ["spiralStairLayout", "spiral_stair_layout", 4, true, true, false],
  ["gridVolume", "grid_volume", 5, true, false, false],
  ["truncatedPrismVolume", "truncated_prism_volume", 9, true, false, false],
  ["winderTread", "winder_tread", 4, true, true, false],
  ["flightClearHeight", "flight_clear_height", 4, true, true, false],
  ["winderClearHeight", "winder_clear_height", 4, true, true, true],
  ["stairDesign", "stair_design", 11, true, false, false],
  ["roofAreas", "roof_areas", 5, true, false, false],
  ["headroomOpeningStart", "headroom_opening_start", 4, true, true, true],
  ["stairLandings", "stair_landings", 5, true, true, false],
  ["rafterCuts", "rafter_cuts", 2, true, true, false],
  ["hipRoofFraming", "hip_roof_framing", 4, true, false, false],
  ["overhangFinsShade", "overhang_fins_shade", 9, true, false, false],
  ["windowGridShade", "window_grid_shade", 13, true, false, false],
  ["polygonClipHalfPlane", "polygon_clip_half_plane", 5, true, false, false],
  ["polygonClipConvex", "polygon_clip_convex", 2, true, false, false],
  ["polygonOffset", "polygon_offset", 3, true, false, false],
  ["polygonTriangulate", "polygon_triangulate", 1, true, false, false],
];
// END GENERATED NUMBER FORMS

// Member, module function name, positional argument names (.. marks a packed tail).
/** @type {readonly (readonly [string, string, string])[]} */
const MEMBERS = [
  ["pitchAngle", "pitch_angle", "rise run"],
  ["pitchFromAngle", "pitch_from_angle", "angle"],
  ["slopeFactor", "slope_factor", "pitch"],
  ["rafterLength", "rafter_length", "run pitch"],
  ["hipValley", "hip_valley", "rise pitch_a pitch_b"],
  ["roofSurfaceArea", "roof_surface_area", "plan_area pitch"],
  ["gableEndArea", "gable_end_area", "span pitch"],
  ["prismoidalVolume", "prismoidal_volume", "a1 am a2 length"],
  ["averageEndAreaVolume", "average_end_area_volume", "a1 a2 length"],
  ["frustumVolume", "frustum_volume", "a1 a2 height"],
  ["coneFrustumVolume", "cone_frustum_volume", "r1 r2 height"],
  ["sphericalCapVolume", "spherical_cap_volume", "radius height"],
  ["arcFromChordRise", "arc_from_chord_rise", "chord rise"],
  ["arcFromRadiusAngle", "arc_from_radius_angle", "radius angle"],
  ["stairLayout", "stair_layout", "total_rise max_riser tread"],
  ["stairCheck", "stair_check", "riser tread riser_min riser_max tread_min tread_max step_sum_min step_sum_max"],
  ["rampLayout", "ramp_layout", "total_rise max_slope max_run_rise landing"],
  ["rampCheck", "ramp_check", "rise run max_slope max_run_rise"],
  ["polygonProps", "polygon_props", "..vertices"],
  ["polygonVolumeUnderPlane", "polygon_volume_under_plane", "z0 gx gy ..vertices"],
  ["shadowAngles", "shadow_angles", "altitude azimuth wall_azimuth"],
  ["overhangShade", "overhang_shade", "projection gap height vertical_angle"],
  ["overhangProjection", "overhang_projection", "gap height vertical_angle fraction"],
  ["finShade", "fin_shade", "projection gap width horizontal_angle"],
  ["polygonWithHolesProps", "polygon_with_holes_props", "..rings"],
  ["curvedRampSlopes", "curved_ramp_slopes", "rise turn centre_radius width"],
  ["resultantSlope", "resultant_slope", "running cross"],
  ["hipValleyAtCorner", "hip_valley_at_corner", "rise pitch_a pitch_b corner"],
  ["finiteOverhangShade", "finite_overhang_shade", "projection gap left right width height vertical_angle horizontal_angle"],
  ["spiralStairLayout", "spiral_stair_layout", "total_rise max_riser turn walkline_radius"],
  ["gridVolume", "grid_volume", "columns dx dy datum ..heights"],
  ["truncatedPrismVolume", "truncated_prism_volume", "x1 y1 x2 y2 x3 y3 h1 h2 h3"],
  ["winderTread", "winder_tread", "angle inner_distance stair_width walkline_distance"],
  ["flightClearHeight", "flight_clear_height", "total_rise total_run opening_start opening_height"],
  ["winderClearHeight", "winder_clear_height", "turn winder_rise opening_angle opening_height"],
  ["stairDesign", "stair_design", "total_rise max_riser tread riser_min riser_max tread_min tread_max step_sum_min step_sum_max opening_height min_clear"],
  ["roofAreas", "roof_areas", "kind length width pitch overhang"],
  ["headroomOpeningStart", "headroom_opening_start", "total_rise total_run opening_height min_clear"],
  ["stairLandings", "stair_landings", "total_rise max_riser max_flight_rise tread_depth landing_depth"],
  ["rafterCuts", "rafter_cuts", "pitch_a pitch_b"],
  ["hipRoofFraming", "hip_roof_framing", "length width pitch spacing"],
  ["overhangFinsShade", "overhang_fins_shade", "projection gap left right fin_projection width height vertical_angle horizontal_angle"],
  ["windowGridShade", "window_grid_shade", "projection gap left right fin_projection window_width window_height spacing_x spacing_y columns rows vertical_angle horizontal_angle"],
  ["polygonClipHalfPlane", "polygon_clip_half_plane", "line_start_x line_start_y line_end_x line_end_y ..vertices"],
  ["polygonClipConvex", "polygon_clip_convex", "#vertices #clip"],
  ["polygonOffset", "polygon_offset", "distance miter_limit ..vertices"],
  ["polygonTriangulate", "polygon_triangulate", "..vertices"],
];
/** Calls that give a packed list: x, y pairs, or triangle vertex indices in threes. */
const LISTS = new Set(["polygon_clip_half_plane", "polygon_clip_convex", "polygon_offset", "polygon_triangulate"]);
/** @type {Record<string, string>} */
const FIELDS = {
  roof_areas: "plan_area roof_area eave_length ridge_length rake_length hip_length gable_wall_area rise rafter_length",
  winder_tread: "narrow_width walkline_width wide_width area",
  flight_clear_height: "vertical normal",
  stair_landings: "risers flights landings risers_longest risers_shortest riser landing_height total_run",
  rafter_cuts: "backing_a backing_b side_cut_a side_cut_b",

  hip_valley: "plan_length length pitch plan_angle dihedral",
  hip_valley_at_corner: "plan_length length pitch plan_angle dihedral",
  arc_from_chord_rise: "radius angle chord rise arc_length area",
  arc_from_radius_angle: "radius angle chord rise arc_length area",
  stair_layout: "risers riser treads total_run angle nosing_line step_sum",
  stair_check: "?riser_ok ?tread_ok ?step_sum_ok",
  ramp_layout: "runs run_rise run_length slope_length total_length angle",
  ramp_check: "?slope_ok ?rise_ok",
  polygon_props: "area signed_area perimeter cx cy",
  polygon_with_holes_props: "area signed_area perimeter cx cy",
  shadow_angles: "horizontal vertical ?facing",
  curved_ramp_slopes: "inner centre outer centre_length",
  spiral_stair_layout: "risers riser treads tread_angle walkline_tread walkline_angle rise_per_turn",
};
/** Output names of the uncertainty form of each in-scope call; a single output is a number, not a record. */
const UNCERTAIN_OUTPUTS = {
  pitch_angle: "angle",
  pitch_from_angle: "pitch",
  slope_factor: "slope_factor",
  rafter_length: "length",
  hip_valley: "plan_length length pitch plan_angle dihedral",
  roof_surface_area: "area",
  gable_end_area: "area",
  prismoidal_volume: "volume",
  average_end_area_volume: "volume",
  frustum_volume: "volume",
  cone_frustum_volume: "volume",
  spherical_cap_volume: "volume",
  arc_from_chord_rise: "radius angle chord rise arc_length area",
  arc_from_radius_angle: "radius angle chord rise arc_length area",
  stair_layout: "risers riser treads total_run angle nosing_line step_sum",
  ramp_layout: "runs run_rise run_length slope_length total_length angle",
  shadow_angles: "horizontal vertical facing",
  overhang_shade: "fraction",
  overhang_projection: "projection",
  fin_shade: "fraction",
  curved_ramp_slopes: "inner centre outer centre_length",
  resultant_slope: "slope",
  hip_valley_at_corner: "plan_length length pitch plan_angle dihedral",
  finite_overhang_shade: "fraction",
  spiral_stair_layout: "risers riser treads tread_angle walkline_tread walkline_angle rise_per_turn",
  truncated_prism_volume: "volume",
  winder_tread: "narrow_width walkline_width wide_width area",
  flight_clear_height: "vertical normal",
  winder_clear_height: "clear_height",
  headroom_opening_start: "opening_start",
  stair_landings: "risers flights riser landing_height total_run",
  rafter_cuts: "backing_a backing_b side_cut_a side_cut_b",
  overhang_fins_shade: "fraction",
};

/** Marks a non-number argument that may be a measured record. */
const NOT_NUMBER = Symbol("not-number");
/** Kind names that the C status name does not give. */
const UNCERTAIN_CODES = { 6: "bad_std_dev", 7: "bad_correlation", 8: "unavailable" };
/** @param {unknown} value @returns {boolean} */
function isUncertainObject(value) {
  const object = /** @type {Record<string, unknown>} */ (value);
  return object.constructor?.name === "Uncertain" || "correlation" in object || "correlations" in object
    || "covariance" in object || "variance" in object;
}
/** @param {string} reason @returns {never} */
function badCall(reason) { throw new ArchGeomError(STATUS.BAD_CALL, "bad_call", "", reason); }

/** File name of the module packaged next to this file. */
const WASM_FILE = "arch-geom.wasm";
/**
 * Read the packaged module: node:fs for a file URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers held in variables keep the declarations free of Node types.
    /** @type {string} */ const fsName = "node:fs/promises";
    /** @type {string} */ const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}
/**
 * Instantiate supplied bytes or a compiled module; with no argument, the packaged module.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<LoadedModule>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  // WebAssembly.compile validates the backing buffer at runtime.
  const module = input instanceof WebAssembly.Module ? input
    : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module);
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {number[]} args @returns {number} */
  function invoke(name, ...args) {
    const fn = /** @type {(...values: number[]) => number} */ (exports[`rm_archgeom_wasm_${name}`]);
    return fn(...args) >>> 0;
  }
  const decoder = new TextDecoder();
  /** @param {number} pointer @param {number} [limit] */
  function text(pointer, limit = memory.buffer.byteLength - pointer) {
    const bytes = new Uint8Array(memory.buffer, pointer, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const version = text(invoke("version"));
  const functionNames = Object.freeze(Array.from({ length: invoke("function_count") },
    (_, i) => text(invoke("function_name", i))));
  /** @param {boolean} narrow @returns {Functions} */
  function precision(narrow) {
    /** @param {string} name @param {readonly number[]} args */
    function call(name, args) {
      const id = functionNames.indexOf(name);
      if (id < 0) badCall(`unknown function: ${name}`);
      if (args.length > 16777216) badCall("too many arguments");
      if (!Array.from(args).every(value => typeof value === "number")) badCall("arguments must be numbers");
      const pointer = invoke("args", args.length);
      const input = new DataView(memory.buffer);
      args.forEach((value, i) => input.setFloat64(pointer + i * 8, value, true));
      const status = invoke(narrow ? "call_f32" : "call", id);
      if (status !== STATUS.OK) {
        const detail = invoke("error_ptr");
        const code = text(invoke("status_name", status));
        throw new ArchGeomError(status, code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const result = invoke("result_ptr");
      const length = invoke("result_len");
      const output = new DataView(memory.buffer);
      return Array.from({ length }, (_, i) => output.getFloat64(result + i * 8, true));
    }

    /**
     * The uncertainty form: records mixed with numbers, inputs independent.
     * @param {string} name @param {readonly string[]} names @param {readonly unknown[]} args
     */
    function uncertain(name, names, args) {
      const outputs = /** @type {Record<string, string>} */ (UNCERTAIN_OUTPUTS)[name];
      if (outputs === undefined) badCall("expected a number");
      const pairs = args.flatMap((value, i) => {
        if (typeof value === "number") return [value, 0];
        if (typeof value !== "object" || value === null || Array.isArray(value)) badCall("expected a number or a { value, stdDev } record");
        const record = /** @type {Record<string, unknown>} */ (value);
        if (isUncertainObject(record)) {
          badCall(`RiceMath Uncertain objects are not accepted (${names[i]}): their correlations would be lost; pass { value, stdDev } records`);
        }
        if (typeof record.value !== "number") badCall(`record ${names[i]}: value must be a number`);
        if (typeof record.stdDev !== "number") badCall(`record ${names[i]}: stdDev must be a number`);
        return [record.value, record.stdDev];
      });
      const id = functionNames.indexOf(name);
      const pointer = invoke("args", pairs.length);
      const input = new DataView(memory.buffer);
      pairs.forEach((value, i) => input.setFloat64(pointer + i * 8, value, true));
      const status = invoke(narrow ? "call_u_f32" : "call_u", id);
      if (status !== STATUS.OK) {
        const detail = invoke("error_ptr");
        const kind = status & 255;
        const code = UNCERTAIN_CODES[/** @type {6 | 7 | 8} */ (kind)] ?? text(invoke("status_name", status));
        const field = text(detail + 48, 32);
        const reason = kind === STATUS.BAD_STD_DEV ? `stdDev of ${field} is negative, infinite or NaN` : text(detail + 80, 128);
        throw new ArchGeomError(status, code, field, reason);
      }
      const result = invoke("result_ptr");
      const raw = new DataView(memory.buffer);
      const fields = outputs.split(" ");
      const count = names.length;
      const at = (/** @type {number} */ i) => raw.getFloat64(result + i * 8, true);
      /** @type {{ kind: string, input: string, output: string }[]} */ const warnings = [];
      /** @type {Record<string, string>} */ const unavailable = {};
      const value = /** @type {Record<string, number | null>} */ ({});
      const stdDev = /** @type {Record<string, number | null>} */ ({});
      const gradient = /** @type {Record<string, readonly number[] | null>} */ ({});
      fields.forEach((field, j) => {
        const note = at(j * 3 + 2);
        const kind = note & 255;
        const place = (note >> 8) - 1;
        const source = place >= 0 ? names[place] ?? "" : "";
        if (kind === 2) {
          unavailable[field] = `no usable uncertainty for this output${source ? ` (${source})` : ""}`;
          value[field] = null; stdDev[field] = null; gradient[field] = null;
          return;
        }
        value[field] = at(j * 3);
        stdDev[field] = at(j * 3 + 1);
        gradient[field] = Object.freeze(Array.from({ length: count }, (_, i) => at(fields.length * 3 + j * count + i)));
        if (kind === 1) warnings.push(Object.freeze({ kind: "near_limit", input: source, output: field }));
      });
      for (const w of warnings) {
        console.warn(`near_limit: ${name} ${w.output}${w.input ? ` (input ${w.input})` : ""}: within two standard deviations of a limit or seam`);
      }
      const common = { warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable) };
      const [only] = fields;
      if (fields.length === 1 && only !== undefined) {
        return Object.freeze({ value: value[only], stdDev: stdDev[only], gradient: gradient[only], ...common });
      }
      return Object.freeze({ value: Object.freeze(value), stdDev: Object.freeze(stdDev), gradient: Object.freeze(gradient), ...common });
    }
    const members = MEMBERS.map(([member, name, parameters]) => {
      const names = parameters.split(" ");
      /** @param {...(number | readonly number[])} args */
      const fn = (...args) => {
        if (args.length !== names.length) badCall(`wrong argument count: ${name}`);
        /** @type {number[]} */ let packed;
        try {
          packed = args.flatMap((value, i) => {
          if (names[i]?.startsWith("#")) {
            // A counted ring: the vertex count, then the packed x, y pairs.
            if (!Array.isArray(value) && !(value instanceof Float32Array) && !(value instanceof Float64Array)) badCall("expected a packed numeric array");
            const ring = Array.from(/** @type {ArrayLike<number>} */ (value));
            return [ring.length / 2, ...ring];
          }
          if (names[i]?.startsWith("..")) {
            if (!Array.isArray(value) && !(value instanceof Float32Array) && !(value instanceof Float64Array)) badCall("expected a packed numeric array");
            return Array.from(/** @type {ArrayLike<number>} */ (value));
          }
          if (typeof value !== "number") {
            if (typeof value === "object" && value !== null && !Array.isArray(value)) throw NOT_NUMBER;
            badCall("expected a number");
          }
          return [value];
        });
        } catch (error) {
          if (error !== NOT_NUMBER) throw error;
          return uncertain(name, names, args);
        }
        const values = call(name, packed);
        if (name === "hip_roof_framing") return Object.freeze(
          Array.from({ length: values.length / 3 }, (_, i) => Object.freeze({
            kind: values[i * 3], count: values[i * 3 + 1], length: values[i * 3 + 2],
          })),
        );
        if (name === "window_grid_shade") return Object.freeze({
          cells: Object.freeze(values.slice(0, -1)), total: values.at(-1),
        });
        if (LISTS.has(name)) return Object.freeze(values);
        if (name === "stair_design") {
          const [risers, riser, treads, total_run, angle, nosing_line, step_sum, a, b, c, start, has] = values;
          return Object.freeze({
            risers, riser, treads, total_run, angle, nosing_line, step_sum,
            riser_ok: Boolean(a), tread_ok: Boolean(b), step_sum_ok: Boolean(c),
            all_ok: Boolean(a && b && c), opening_start: has ? start : null,
          });
        }
        const fields = FIELDS[name];
        if (!fields) return values[0];
        return Object.freeze(Object.fromEntries(fields.split(" ").map((field, i) =>
          [field.replace(/^\?/, ""), field.startsWith("?") ? Boolean(values[i])
            : values[i]])));
      };
      return [member, fn];
    });
    return /** @type {Functions} */ ({ call, ...Object.fromEntries(members) });
  }
  const f64 = precision(false);
  const f32 = precision(true);
  /** @param {unknown} value @returns {[bigint, bigint, bigint]} */
  function exactInput(value) {
    const integer = typeof value === "bigint";
    const pair = /** @type {import("./arch-geom.js").Ratio | null} */ (value);
    const num = integer ? value : pair?.num;
    const den = integer ? 1n : pair?.den;
    if (typeof num !== "bigint" || typeof den !== "bigint") badCall("expected bigint or { num, den } with bigint parts");
    const low = -(1n << 63n), high = (1n << 63n) - 1n;
    if (num < low || num > high || den < low || den > high) badCall("exact input exceeds signed 64-bit range");
    if (den === 0n) badCall("denominator must not be zero");
    return [num, den, integer ? 1n : 0n];
  }
  /** @param {string} name @param {number} count @param {boolean} exact @param {unknown[]} args */
  function ratioCall(name, count, exact, args) {
    if (args.length !== count) badCall(`wrong argument count: ${name}`);
    const packed = args.flatMap(exactInput);
    const pointer = invoke("args", packed.length);
    const input = new DataView(memory.buffer);
    packed.forEach((value, i) => input.setBigInt64(pointer + i * 8, value, true));
    const status = invoke("call_ratio", functionNames.indexOf(name));
    if (status !== STATUS.OK) {
      const detail = invoke("error_ptr");
      throw new ArchGeomError(status, text(invoke("status_name", status)), text(detail + 48, 32), text(detail + 80, 128));
    }
    const result = invoke("result_ptr");
    const view = new DataView(memory.buffer);
    if (exact) {
      /** @param {number} offset */
      const big = offset => view.getBigUint64(result + offset, true)
        + (view.getBigInt64(result + offset + 8, true) << 64n);
      return Object.freeze({ num: big(0), den: big(16) });
    }
    const length = invoke("result_len");
    const values = Array.from({ length }, (_, i) => view.getFloat64(result + i * 8, true));
    const fields = FIELDS[name];
    if (!fields) return values[0];
    return Object.freeze(Object.fromEntries(fields.split(" ").map((field, i) =>
      [field.replace(/^\?/, ""), field.startsWith("?") ? Boolean(values[i]) : values[i]])));
  }
  for (const [member, name, count, single, ratio, exact] of NUMBER_FORMS) {
    for (const target of [f64, f32]) {
      if (single) Reflect.set(target, member + "F32", (...args) => {
        const fn = Reflect.get(f32, member);
        return fn(...args.map(value => typeof value === "number" ? Math.fround(value)
          : Array.isArray(value) || value instanceof Float32Array || value instanceof Float64Array
            ? Array.from(value, Math.fround) : badCall("expected number or packed numeric array")));
      });
      if (ratio) Reflect.set(target, member + "Ratio", (...args) => ratioCall(name, count, exact, args));
    }
  }
  return Object.freeze({ version, exports, functionNames, f64: Object.freeze(f64), f32: Object.freeze(f32) });
}
