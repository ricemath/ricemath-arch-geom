# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and numbered calls | done |
| 2: JavaScript wrapper | done |
| 3: gate, types and fixture replay | done |
| 4: wrapper document and example | done |

## Install from npm

```sh
npm install @ricemath/arch-geom
```

Use Node 22 or later. The package is an ES module and has no dependencies. The npm page is
https://www.npmjs.com/package/@ricemath/arch-geom. The source is
https://github.com/ricemath/ricemath-arch-geom.

## Build

Run from the repository root. Installing the target is an owner step:

```sh
rustup target add wasm32-unknown-unknown
```

With the target installed and the locked dependencies cached, build offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm`.
The gate also copies it to `target/wasm/arch-geom.wasm` for its Node checks.

## Use from Node

Use Node 22 or later. Read the module bytes and pass them to `load`; the wrapper
performs no file or network I/O. From the repository root:

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";

const bytes = await readFile(
  "target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm",
);
const geometry = await load(bytes);
console.log(geometry.f64.rafterLength(12, 0.5));
```

Named members use camelCase; `call` accepts the snake_case ABI names below.
Use `f64` or `f32` on the loaded object to choose the core precision.

## Rules

- Use one instance per thread. Argument, result and error storage belong to that
  instance; do not share it between concurrent callers.
- The WebAssembly import list is empty: no WASI, JavaScript math or other host
  functions are required. `load` instantiates the module without imports.
- The `f32` interface rounds floating inputs to f32 before computation and widens
  floating results exactly to JavaScript numbers. Integer counts and flags retain
  their ABI meaning; JavaScript does no geometry or separate result rounding.
- The argument value limit is 16,777,216 f64 slots, including every packed tail
  value. This is a count limit, not a bound on the magnitude of a numeric input.
  Each function also checks its own finite-input and range rules.
- A panic traps and surfaces as `WebAssembly.RuntimeError`; it is not an
  `ArchGeomError`. Invalid inputs normally produce `ArchGeomError` with the
  status, code, input field and reason described below.
- The JavaScript package is `@ricemath/arch-geom` (`npm install @ricemath/arch-geom`).
  It has no dependencies. `wasm/build-npm.sh` builds the module and copies it with the
  licence files into `wasm/js/`; the workflow `.github/workflows/npm.yml` publishes it
  on an `npm-v*` tag with npm trusted publishing (no token secret).

## Module ABI

| Number | Function | Arguments | Results in field order |
|---|---|---|---|
| 0 | `pitch_angle` | `rise run` | `value` |
| 1 | `pitch_from_angle` | `angle` | `value` |
| 2 | `slope_factor` | `pitch` | `value` |
| 3 | `rafter_length` | `run pitch` | `value` |
| 4 | `hip_valley` | `rise pitch_a pitch_b` | `plan_length length pitch plan_angle dihedral` |
| 5 | `roof_surface_area` | `plan_area pitch` | `value` |
| 6 | `gable_end_area` | `span pitch` | `value` |
| 7 | `prismoidal_volume` | `a1 am a2 length` | `value` |
| 8 | `average_end_area_volume` | `a1 a2 length` | `value` |
| 9 | `frustum_volume` | `a1 a2 height` | `value` |
| 10 | `cone_frustum_volume` | `r1 r2 height` | `value` |
| 11 | `spherical_cap_volume` | `radius height` | `value` |
| 12 | `arc_from_chord_rise` | `chord rise` | `radius angle chord rise arc_length area` |
| 13 | `arc_from_radius_angle` | `radius angle` | `radius angle chord rise arc_length area` |
| 14 | `stair_layout` | `total_rise max_riser tread` | `#risers riser #treads total_run angle nosing_line step_sum` |
| 15 | `stair_check` | `riser tread riser_min riser_max tread_min tread_max step_sum_min step_sum_max` | `?riser_ok ?tread_ok ?step_sum_ok` |
| 16 | `ramp_layout` | `total_rise max_slope max_run_rise landing` | `#runs run_rise run_length slope_length total_length angle` |
| 17 | `ramp_check` | `rise run max_slope max_run_rise` | `?slope_ok ?rise_ok` |
| 18 | `polygon_props` | `v @ ..` | `area signed_area perimeter cx cy` |
| 19 | `polygon_volume_under_plane` | `z0 gx gy v @ ..` | `value` |
| 20 | `shadow_angles` | `altitude azimuth wall_azimuth` | `horizontal vertical ?facing` |
| 21 | `overhang_shade` | `projection gap height vertical_angle` | `value` |
| 22 | `overhang_projection` | `gap height vertical_angle fraction` | `value` |
| 23 | `fin_shade` | `projection gap width horizontal_angle` | `value` |
| 24 | `polygon_with_holes_props` | `v @ ..` | `area signed_area perimeter cx cy` |
| 25 | `curved_ramp_slopes` | `rise turn centre_radius width` | `inner centre outer centre_length` |
| 26 | `resultant_slope` | `running cross` | `value` |
| 27 | `hip_valley_at_corner` | `rise pitch_a pitch_b corner` | `plan_length length pitch plan_angle dihedral` |
| 28 | `finite_overhang_shade` | `projection gap left right width height vertical_angle horizontal_angle` | `value` |
| 29 | `spiral_stair_layout` | `total_rise max_riser turn walkline_radius` | `#risers riser #treads tread_angle walkline_tread walkline_angle rise_per_turn` |
| 30 | `grid_volume` | `columns dx dy datum h @ ..` | `value` |
| 31 | `truncated_prism_volume` | `x1 y1 x2 y2 x3 y3 h1 h2 h3` | `value` |

All argument/result slots are little-endian f64, including the f32 call: it rounds floating inputs to f32, calls the core in f32, and widens floating results exactly. `#` marks a numeric integer count and `?` a numeric boolean (0 or 1). Vertices (`v @ ..`) are x,y pairs through the end of the list. Function 19 places z0,gx,gy first, as in its replay closure. Function 24 encodes each ring as its vertex count followed by x,y pairs: outer first, then zero or more holes, with no ring count. Function 30 puts columns,dx,dy,datum first, then heights (`h @ ..`), in row order. Function 31 has exactly three vertex pairs followed by three heights. Structural counts must be whole numbers in [0,16777216]; they do not undergo f32 rounding. No current result requires an integer wider than 53 bits. Such an integer's ABI encoding is an f64 slot containing `f64::from_bits(integer)`, for a later wrapper to decode as BigInt rather than convert numerically.

The module exports memory and these plain C functions (no wasm-bindgen). Linked C-library exports are also present; consumers use the numbered interface below:

| Export, prefixed `rm_archgeom_wasm_` | Input | Output |
|---|---|---|
| `args` | u32 count | u32 byte address of zeroed f64 slots |
| `call`, `call_f32` | u32 function number | i32 status |
| `result_ptr`, `result_len` | none | u32 byte address, u32 slot count |
| `error_ptr` | none | u32 byte address of detail record |
| `function_count` | none | u32 count |
| `function_name` | u32 number | u32 address of static C string, or 0 |
| `status_name` | i32 status | u32 address of static C string |
| `version` | none | u32 address of static core version C string |

Call `args(count)`, refresh the memory view, fill every slot, then call either precision export. On success, read `result_len()` f64 values at `result_ptr()`. On failure the result list is empty; read `error_ptr()` for details. An unknown number, wrong count, malformed slice framing, or list over 16777216 slots returns 100 (`bad_call`). Excessive `args` returns 0 and subsequent calls return 100 until another valid `args`. Status 0 means success. Core statuses use the C library's kind and argument-position encoding: `kind + 256 * (position + 1)` when attributed. Kinds are 1 invalid_input, 2 not_finite, 3 null_pointer, 4 panic, 5 unknown_error; only core kinds 1, 2 and 5 arise from this safe dispatcher. Other status names come from the C library; unknown kinds give `unknown`. Wasm panics trap.

The detail record is the C library's 208-byte layout, shared by both precisions: code i32 at 0; set u32 at 4; expected/found/index u64 at 8/16/24; expected_value/found_value f64 at 32/40; field C UTF-8 char[32] at 48; reason C UTF-8 char[128] at 80. Success zeroes the entire record. Current errors have set=0 and zero numeric fields; core field/reason text is retained. Codes use C argument positions, including vertices_len at polygon position 1 and limits at stair_check position 2. For appended functions, positions follow their Rust parameters, grouping each struct or slice as one parameter.

Storage belongs to the instance; do not free, resize, or write result/detail/string storage. Argument storage remains valid until the next `args`; results until the next allocation/call; detail until the next allocation/call. Refresh all memory views after an export that may allocate, since memory growth detaches old views. Strings are static, null-terminated UTF-8. Use one call at a time per instance. Native state is thread-local. Numbers 0–23 preserve C export order; 24–31 append core-only functions by module order because they have no root re-export yet. The crate requires std for its buffers; the geometry core remains allocation-free.
| 32 | `winder_tread` | `angle inner_distance stair_width walkline_distance` | narrow_width, walkline_width and wide_width are L; area is L². |
| 33 | `flight_clear_height` | `total_rise total_run opening_start opening_height` | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. |
| 34 | `winder_clear_height` | `turn winder_rise opening_angle opening_height` | Vertical clear height in L. |
| 35 | `headroom_opening_start` | `total_rise total_run opening_height min_clear` | Distance from the first riser in L; it can exceed total_run. |
| 36 | `stair_landings` | `total_rise max_riser max_flight_rise tread_depth landing_depth` | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. |
| 37 | `rafter_cuts` | `pitch_a pitch_b` | backing_a, backing_b, side_cut_a and side_cut_b are radians. |
| 38 | `hip_roof_framing` | `length width pitch spacing` | kind, count, length triples |
| 39 | `overhang_fins_shade` | `projection gap left right fin_projection width height vertical_angle horizontal_angle` | Shaded fraction in [0, 1], including overlap only once. |
| 40 | `window_grid_shade` | `projection gap left right fin_projection window_width window_height spacing_x spacing_y columns rows vertical_angle horizontal_angle` | cell areas then total |

## JavaScript wrapper

`wasm/js/arch-geom.js` is an ES module for Node 22 and browsers. It exports
`STATUS` (frozen C kinds and `BAD_CALL: 100`), `ArchGeomError`, and `load(source)`.
The package has no dependencies. The adjacent declarations are hand-written.
`load` accepts an `ArrayBuffer`, a typed array view (respecting its offset and length),
or a compiled `WebAssembly.Module`; then it performs no I/O. With no argument, `load()`
reads the packaged `arch-geom.wasm` next to `arch-geom.js` (`new URL(..., import.meta.url)`:
`node:fs/promises` in Node, `fetch` in a browser).
It returns exactly `version`, `exports`, `functionNames`, `f64`, and `f32`.
`exports` exposes the raw instance exports; `functionNames` is a frozen list from the module.

Both precision objects provide `call(name, args)`, returning copied numeric slots.
Names are the snake_case names in the ABI table; numbers are discovered from the module.
Unknown names throw status 100 before any module call. Named members below take positional
arguments in ABI order. A packed tail is one array argument: flat coordinate pairs for
vertices, count-prefixed ring records for holes, or row-major grid heights. For example,
`polygonVolumeUnderPlane(z0, gx, gy, vertices)` and `gridVolume(columns, dx, dy, datum, heights)`.
Named scalar results are numbers; struct results are frozen objects with the Rust field
names listed above. Counts remain numbers; flags become booleans. No geometry is computed
in JavaScript. Memory views are created after exports return, including after memory grows.

| Member | Module function |
|---|---|
| `pitchAngle` | `pitch_angle` |
| `pitchFromAngle` | `pitch_from_angle` |
| `slopeFactor` | `slope_factor` |
| `rafterLength` | `rafter_length` |
| `hipValley` | `hip_valley` |
| `roofSurfaceArea` | `roof_surface_area` |
| `gableEndArea` | `gable_end_area` |
| `prismoidalVolume` | `prismoidal_volume` |
| `averageEndAreaVolume` | `average_end_area_volume` |
| `frustumVolume` | `frustum_volume` |
| `coneFrustumVolume` | `cone_frustum_volume` |
| `sphericalCapVolume` | `spherical_cap_volume` |
| `arcFromChordRise` | `arc_from_chord_rise` |
| `arcFromRadiusAngle` | `arc_from_radius_angle` |
| `stairLayout` | `stair_layout` |
| `stairCheck` | `stair_check` |
| `rampLayout` | `ramp_layout` |
| `rampCheck` | `ramp_check` |
| `polygonProps` | `polygon_props` |
| `polygonVolumeUnderPlane` | `polygon_volume_under_plane` |
| `shadowAngles` | `shadow_angles` |
| `overhangShade` | `overhang_shade` |
| `overhangProjection` | `overhang_projection` |
| `finShade` | `fin_shade` |
| `polygonWithHolesProps` | `polygon_with_holes_props` |
| `curvedRampSlopes` | `curved_ramp_slopes` |
| `resultantSlope` | `resultant_slope` |
| `hipValleyAtCorner` | `hip_valley_at_corner` |
| `finiteOverhangShade` | `finite_overhang_shade` |
| `spiralStairLayout` | `spiral_stair_layout` |
| `gridVolume` | `grid_volume` |
| `truncatedPrismVolume` | `truncated_prism_volume` |

`ArchGeomError extends Error` provides `status` (the full C code, including argument
position), `code` (the module status name, such as `invalid_input`), `input` (the detail
field), and `reason` (the detail reason). Wrapper argument errors use `bad_call`, status
100, and an empty input. Detail strings and results are copied before another call.
Direct mutation through `exports` follows the ABI storage rules above.

```js
import { load, ArchGeomError } from "./wasm/js/arch-geom.js";
// bytes is an ArrayBuffer or typed array supplied by the application.
const m = await load(bytes);
console.log(m.f64.rafterLength(4, 0.5));
console.log(m.f32.stairLayout(3, 0.2, 0.3));
try { m.f64.pitchAngle(1, 0); }
catch (error) {
  if (!(error instanceof ArchGeomError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

### Verification

Build once from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-wasm --target wasm32-unknown-unknown
```

Given the built module, the following Node checks prove named values, structured errors,
and declaration parity. Each check is bounded to a few calls and runs in under a minute.
They also cover both precisions, offset views, module inputs, packed tails, frozen results,
and reuse after memory growth. The raw call provides the core values for comparison.

```sh
node --input-type=module <<'JS'
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, STATUS, ArchGeomError } from "./wasm/js/arch-geom.js";
const bytes = readFileSync("target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm");
const m = await load(bytes);
assert.deepEqual(Object.keys(m), ["version", "exports", "functionNames", "f64", "f32"]);
assert(Object.isFrozen(STATUS));
for (const f of [m.f64, m.f32]) {
  assert.equal(f.rafterLength(4, 0.5), f.call("rafter_length", [4, 0.5])[0]);
  const stair = f.stairLayout(3, 0.2, 0.3);
  assert.deepEqual(Object.values(stair), f.call("stair_layout", [3, 0.2, 0.3]));
  assert(Object.isFrozen(stair));
  assert.equal(typeof f.rampCheck(1, 10, 0.2, 2).slope_ok, "boolean");
  const vertices = new Float64Array([0, 0, 2, 0, 0, 2]);
  assert.deepEqual(Object.values(f.polygonProps(vertices)), f.call("polygon_props", [...vertices]));
  assert.throws(() => f.pitchAngle(1, 0), e => e instanceof ArchGeomError &&
    e.status === 513 && e.code === "invalid_input" && e.input === "run" && e.reason.length > 0);
  assert.throws(() => f.call("missing", []), e => e instanceof ArchGeomError && e.status === STATUS.BAD_CALL);
  assert.throws(() => f.call("pitch_angle", []), e => e instanceof ArchGeomError && e.code === "bad_call");
  const before = f.rafterLength(4, 0.5);
  m.exports.memory.grow(1);
  assert.equal(f.rafterLength(4, 0.5), before);
}
const cases = [
  [1, 2], [0.4], [0.5], [4, 0.5],
  [2, 0.5, 0.7], [10, 0.5], [4, 0.5], [2, 3, 4, 5],
  [2, 4, 5], [2, 4, 5], [1, 2, 3], [2, 1],
  [4, 1], [3, 1], [3, 0.2, 0.3], [0.2, 0.3, 0.1, 0.3, 0.2, 0.4, 0.5, 0.9],
  [1, 0.1, 0.5, 1], [1, 10, 0.2, 2], [[0, 0, 2, 0, 0, 2]], [1, 0.1, 0.2, [0, 0, 2, 0, 0, 2]],
  [0.6, 0.2, 0], [1, 0, 2, 0.5], [0, 2, 0.5, 0.5], [1, 0, 2, 0.5],
  [[3, 0, 0, 2, 0, 0, 2]], [1, 1, 3, 1], [0.1, 0.2], [2, 0.5, 0.7, 1.5],
  [1, 0, 1, 1, 2, 2, 0.5, 0.2], [3, 0.2, 4, 1], [2, 1, 1, 0, [1, 2, 3, 4]], [0, 0, 2, 0, 0, 2, 1, 2, 3],
];
for (const f of [m.f64, m.f32]) for (const [i, name] of m.functionNames.entries()) {
  const member = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
  const result = f[member](...cases[i]);
  const values = typeof result === "number" ? [result] : Object.values(result).map(Number);
  assert.deepEqual(values, f.call(name, cases[i].flat()));
  if (typeof result === "object") assert(Object.isFrozen(result));
}
let calls = 0;
const instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = async module => ({ exports: Object.fromEntries(Object.entries((await instantiate(module)).exports)
  .map(([name, value]) => [name, typeof value === "function" ? (...args) => { calls++; return value(...args); } : value])) });
let observed;
try { observed = await load(bytes); } finally { WebAssembly.instantiate = instantiate; }
const initialCalls = calls;
assert.throws(() => observed.f64.call("missing", []), ArchGeomError);
assert.equal(calls, initialCalls);
const declarations = readFileSync("wasm/js/arch-geom.d.ts", "utf8");
const body = declarations.match(/export interface Functions \{([\s\S]*?)\n\}/)[1];
const members = [...body.matchAll(/^  (\w+)\(/gm)].map(match => match[1]).sort();
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), members);
const module = await WebAssembly.compile(bytes);
for (const source of [module, bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength)]) {
  assert.equal((await load(source)).version, m.version);
}
console.log(m.f64.rafterLength(4, 0.5), JSON.stringify(m.f32.stairLayout(3, 0.2, 0.3)));
console.log("PASS: 32 members in both precisions, errors, declarations, sources, memory growth, unknown name without exports");
JS
```

Given the current checkout, run `nice -n 10 tools/gate.sh`; success requires exit 0
and the final line `GATE GREEN`. Gate integration of wrapper fixture replay remains part 3.

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.winderTread(1, 1, 3, 1.5)));` | `angle inner_distance stair_width walkline_distance`. angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. | narrow_width, walkline_width and wide_width are L; area is L². The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.flightClearHeight(3, 4, 2, 5)));` | `total_rise total_run opening_start opening_height`. total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.winderClearHeight(2, 3, 1, 5)));` | `turn winder_rise opening_angle opening_height`. turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. | Vertical clear height in L. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.headroomOpeningStart(3, 4, 5, 2)));` | `total_rise total_run opening_height min_clear`. total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. | Distance from the first riser in L; it can exceed total_run. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.stairLandings(3, 0.2, 1.6, 0.3, 1)));` | `total_rise max_riser max_flight_rise tread_depth landing_depth`. total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.rafterCuts(0.5, 0.75)));` | `pitch_a pitch_b`. pitch_a and pitch_b are positive rise/run ratios. | backing_a, backing_b, side_cut_a and side_cut_b are radians. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.hipRoofFraming(10, 6, 0.75, 2)));` | `length width pitch spacing`. length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.overhangFinsShade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)));` | `projection gap left right fin_projection width height vertical_angle horizontal_angle`. projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. | Shaded fraction in [0, 1], including overlap only once. The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |
| `import { readFile } from "node:fs/promises"; import { load } from "./wasm/js/arch-geom.js"; const geometry = await load(await readFile("target/wasm/arch-geom.wasm")); console.log(JSON.stringify(geometry.f64.windowGridShade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)));` | `projection gap left right fin_projection window_width window_height spacing_x spacing_y columns rows vertical_angle horizontal_angle`. projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². The f32 member has the same shape. Framing returns an array of group records; grid shading returns cells and total. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

### winderTread example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.winderTread(1, 1, 3, 1.5)));
```

```text
{"narrow_width":1.092604979687581,"walkline_width":2.731512449218952,"wide_width":4.370419918750324,"area":8.194537347656857}
```

### flightClearHeight example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.flightClearHeight(3, 4, 2, 5)));
```

```text
{"vertical":3.5,"normal":2.8}
```

### winderClearHeight example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.winderClearHeight(2, 3, 1, 5)));
```

```text
3.5
```

### headroomOpeningStart example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.headroomOpeningStart(3, 4, 5, 2)));
```

```text
4
```

### stairLandings example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.stairLandings(3, 0.2, 1.6, 0.3, 1)));
```

```text
{"risers":15,"flights":2,"landings":1,"risers_longest":8,"risers_shortest":7,"riser":0.2,"landing_height":1.6,"total_run":4.9}
```

### rafterCuts example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.rafterCuts(0.5, 0.75)));
```

```text
{"backing_a":0.25068692312303453,"backing_b":0.522710087975713,"side_cut_a":1.0331130737016903,"side_cut_b":0.6947382761967031}
```

### hipRoofFraming example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.hipRoofFraming(10, 6, 0.75, 2)));
```

```text
[{"kind":0,"count":4,"length":3.75},{"kind":1,"count":4,"length":4.802343178074636},{"kind":2,"count":8,"length":2.5}]
```

### overhangFinsShade example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.overhangFinsShade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)));
```

```text
0.22124281829231593
```

### windowGridShade example

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/arch-geom.js";
const geometry = await load(await readFile("target/wasm/arch-geom.wasm"));
console.log(JSON.stringify(geometry.f64.windowGridShade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)));
```

```text
{"cells":[1.092604979687581,1.3274569097538955],"total":2.4200618894414765}
```

## Tests and proof of equal bits

Given Node and the `wasm32-unknown-unknown` target, running `nice -n 10 tools/gate.sh`
builds the release module and copies it to `target/wasm/arch-geom.wasm`. The gate runs
`wasm/tests/check-types.mjs`, then the native `wasm/examples/fixture_results.rs` example,
and finally `wasm/tests/replay.mjs`. A missing Node executable or target prints `SKIPPED:`.

The native example embeds both precisions of all seven fixture sets with `include_str!`:
`cases`, `curved_ramp`, `finite_overhang`, `polygon_holes`, `roof_corner`, `spiral_stair`,
and `grid_volume`. It calls the numbered interface once per row, including repeated
components. It rejects unexpected success, a wrong error kind or field, and every
`BadCall`. Packing follows the existing Rust test closures: polygon coordinate pairs
discard an unmatched last coordinate, hole rings get vertex counts, and finite overhang
arguments move into ABI order. Fixtures remain unchanged.

Each tab-separated record has eight columns:
`R`, precision (`f64` or `f32`), function number, case, arguments, results, status,
and detail field. Numeric lists use comma-separated, lowercase, 16-digit f64 bit
patterns; empty lists and empty fields use `-`. The f32 call returns exact widened
f32 results. The final line is `END <count>`. This format is also suitable for
other language replays; it contains native results, not oracle approximations.

Given these records, the Node replay requires an empty WebAssembly import list,
loads the module through `load`, and compares every result bit (including NaN bits),
full status, and detail field. It checks the final count and coverage of every function
in both precisions. At most 20 differences print before failure. Three named members
(`rafterLength`, `stairLayout`, `rampCheck`) are also compared with `call` in both
precisions. Successful runs print `wasm replay: <n> fixture rows with equal bits`.
This proves agreement with this native build; the existing Rust fixture tests provide
the independent oracle checks.

Given the wrapper and its declarations, the types check compares JavaScript value
exports with runtime exports and declaration value exports in both directions, and
compares `Functions` with both precision objects. It rejects export lists and default
exports and requires a public package with no dependencies. Success prints
`types check:` with the export and member counts.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) reads the module path from its
first command-line argument. It prints values from five geometry modules,
including an f32 arc result, then the module's error status, code, input and reason.
Run from the repository root after the build:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm
```

The gate runs this example and compares its output exactly with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
rafterLength: 13.416407864998739
stairLayout: 12 11 5.5
polygonProps: 12 14 2 1.5
arcFromChordRise (f32): 2.5 4.636476039886475
prismoidalVolume: 15
error: 513 invalid_input run must be finite and greater than 0
```
