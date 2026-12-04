# Excel add-in

## Status

| Part | Status |
|---|---|
| 1 to 3: custom functions, `functions.json`, manifest, runtime page and build | done |
| 4: this document and the example | done |

Nothing is published: no AppSource listing and no npm package. The XLL chain (a native add-in over the C library) follows in later rows.

## Functions

The add-in has one custom function for each function of the core crate. The namespace is `ARCHGEOM`, so a cell calls `=ARCHGEOM.<ID>(...)`. Excel uses double precision only: the add-in calls the `f64` interface of the WebAssembly wrapper. A function with several results returns one row (a spilled array); `POLYGON_PROPS` and the other functions that read points take a range with one vertex per row.

Angles are in radians. Lengths are in the unit of the caller, areas in the square of it and volumes in the cube of it. The add-in checks no limit of a building code: a check function compares with the limits that the caller gives.

| Excel name | Arguments (units and ranges) | What it returns | Rust function |
|---|---|---|---|
| `ARCHGEOM.PITCH_ANGLE` | `rise`: The rise, not negative, in the unit of the run.<br>`run`: The horizontal run, greater than 0, in the unit of the rise. | The angle of a slope from its rise and run. | `pitch_angle` |
| `ARCHGEOM.PITCH_FROM_ANGLE` | `angle`: The slope angle in radians, in [0, pi/2). | The pitch (rise / run) of a slope at an angle. | `pitch_from_angle` |
| `ARCHGEOM.SLOPE_FACTOR` | `pitch`: The pitch (rise / run), not negative, a ratio without unit. | The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run. | `slope_factor` |
| `ARCHGEOM.RAFTER_LENGTH` | `run`: The horizontal run, greater than 0, in a length unit.<br>`pitch`: The pitch (rise / run), not negative, a ratio without unit. | The length of a common rafter over a horizontal run. | `rafter_length` |
| `ARCHGEOM.ARC_FROM_CHORD_RISE` | `chord`: Positive finite chord length.<br>`rise`: Positive finite rise length. | Circular arc from chord and rise. | `arc_from_chord_rise` |
| `ARCHGEOM.ARC_FROM_RADIUS_ANGLE` | `radius`: Positive finite radius length.<br>`angle`: Finite angle in (0, 2*pi) radians. | Circular arc from radius and angle. | `arc_from_radius_angle` |
| `ARCHGEOM.POLYGON_PROPS` | `vertices`: Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units. | Area, perimeter and centroid of a simple polygon. | `polygon_props` |
| `ARCHGEOM.POLYGON_VOLUME_UNDER_PLANE` | `vertices`: Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units.<br>`z0`: Finite plane intercept length.<br>`gx`: Finite x gradient ratio.<br>`gy`: Finite y gradient ratio. | Volume under a plane over a polygon. | `polygon_volume_under_plane` |
| `ARCHGEOM.CURVED_RAMP_SLOPES` | `rise`: Positive finite rise length.<br>`turn`: Positive finite turn in radians.<br>`centre_radius`: Positive finite centre radius length.<br>`width`: Positive finite width length, less than twice centre_radius. | Slopes of a curved ramp and its centreline length. | `curved_ramp_slopes` |
| `ARCHGEOM.RESULTANT_SLOPE` | `running`: Finite running slope ratio.<br>`cross`: Finite cross slope ratio. | Resultant of perpendicular running and cross slopes. | `resultant_slope` |
| `ARCHGEOM.RAMP_LAYOUT` | `total_rise`: Positive finite total rise length.<br>`max_slope`: Positive finite rise/run limit.<br>`max_run_rise`: Positive finite rise limit length; count at most 2^24.<br>`landing`: Finite nonnegative landing length. | Equal ramp runs with landings between them. | `ramp_layout` |
| `ARCHGEOM.RAMP_CHECK` | `rise`: Positive finite rise length.<br>`run`: Positive finite horizontal run length.<br>`max_slope`: Positive finite rise/run limit.<br>`max_run_rise`: Positive finite rise limit length. | Compare a ramp with caller limits. | `ramp_check` |
| `ARCHGEOM.HIP_VALLEY` | `rise`: Positive finite rise length.<br>`pitch_a`: Positive finite rise/run ratio.<br>`pitch_b`: Positive finite rise/run ratio. | Hip or valley at a right corner. | `hip_valley` |
| `ARCHGEOM.HIP_VALLEY_AT_CORNER` | `rise`: Positive finite rise length.<br>`pitch_a`: Positive finite rise/run ratio.<br>`pitch_b`: Positive finite rise/run ratio.<br>`corner`: Finite interior angle in (0, pi) radians. | Hip or valley at an interior corner. | `hip_valley_at_corner` |
| `ARCHGEOM.ROOF_SURFACE_AREA` | `plan_area`: Positive finite plan area in squared units.<br>`pitch`: Finite nonnegative rise/run ratio. | Sloped surface area from plan area. | `roof_surface_area` |
| `ARCHGEOM.GABLE_END_AREA` | `span`: Positive finite span length.<br>`pitch`: Finite nonnegative rise/run ratio. | Triangular area of a symmetric gable end. | `gable_end_area` |
| `ARCHGEOM.SHADOW_ANGLES` | `altitude`: Finite altitude in [-pi/2, pi/2] radians.<br>`azimuth`: Finite azimuth in [-2*pi, 2*pi] radians.<br>`wall_azimuth`: Finite outward normal azimuth in [-2*pi, 2*pi] radians. | Sun angles relative to the wall outward normal. | `shadow_angles` |
| `ARCHGEOM.OVERHANG_SHADE` | `projection`: Positive finite projection length.<br>`gap`: Finite nonnegative gap length.<br>`height`: Positive finite height length.<br>`vertical_angle`: Finite profile angle in [0, pi/2) radians. | Window height fraction shaded by an infinite overhang. | `overhang_shade` |
| `ARCHGEOM.OVERHANG_PROJECTION` | `gap`: Finite nonnegative gap length.<br>`height`: Positive finite height length.<br>`vertical_angle`: Finite profile angle in (0, pi/2) radians.<br>`fraction`: Finite unitless fraction in [0, 1]. | Projection needed for a shaded height fraction. | `overhang_projection` |
| `ARCHGEOM.FIN_SHADE` | `projection`: Positive finite projection length.<br>`gap`: Finite nonnegative gap length.<br>`width`: Positive finite width length.<br>`horizontal_angle`: Finite angle in (-pi/2, pi/2) radians. | Window width fraction shaded by an infinite fin. | `fin_shade` |
| `ARCHGEOM.STAIR_LAYOUT` | `total_rise`: Positive finite total rise length.<br>`max_riser`: Positive finite riser limit length; count at most 2^24.<br>`tread`: Positive finite tread length. | Straight flight with equal risers. | `stair_layout` |
| `ARCHGEOM.SPIRAL_STAIR_LAYOUT` | `total_rise`: Positive finite total rise length.<br>`max_riser`: Positive finite riser limit length; count at most 2^24.<br>`turn`: Positive finite turn in radians.<br>`walkline_radius`: Positive finite walkline radius length. | Spiral flight with equal risers and walkline treads. | `spiral_stair_layout` |
| `ARCHGEOM.PRISMOIDAL_VOLUME` | `a1`: Finite nonnegative end area in squared units.<br>`am`: Finite nonnegative middle area in squared units.<br>`a2`: Finite nonnegative end area in squared units.<br>`length`: Positive finite length. | Volume from end and middle cross sections. | `prismoidal_volume` |
| `ARCHGEOM.AVERAGE_END_AREA_VOLUME` | `a1`: Finite nonnegative end area in squared units.<br>`a2`: Finite nonnegative end area in squared units.<br>`length`: Positive finite length. | Volume from average end area. | `average_end_area_volume` |
| `ARCHGEOM.FRUSTUM_VOLUME` | `a1`: Finite nonnegative end area in squared units.<br>`a2`: Finite nonnegative end area in squared units.<br>`height`: Positive finite height length. | Volume between similar parallel end sections. | `frustum_volume` |
| `ARCHGEOM.CONE_FRUSTUM_VOLUME` | `r1`: Finite nonnegative radius length.<br>`r2`: Finite nonnegative radius length.<br>`height`: Positive finite height length. | Volume between circular end sections. | `cone_frustum_volume` |
| `ARCHGEOM.SPHERICAL_CAP_VOLUME` | `radius`: Positive finite radius length.<br>`height`: Finite cap height in [0, 2*radius], in length units. | Volume of a spherical cap. | `spherical_cap_volume` |
| `ARCHGEOM.STAIR_CHECK` | `riser`: Positive finite riser length.<br>`tread`: Positive finite tread length.<br>`limits`: Six finite nonnegative lengths: riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max; min <= max. | Compare stair dimensions with caller limits. | `stair_check` |
| `ARCHGEOM.POLYGON_WITH_HOLES_PROPS` | `outer`: Finite coordinate pairs in length units, one vertex per row; at least three, nonzero area.<br>`holes`: One hole per row of flat x,y pairs; each has at least three finite vertices and nonzero area; net area positive. | Polygon properties with disjoint holes; containment is not checked. | `polygon_with_holes_props` |
| `ARCHGEOM.FINITE_OVERHANG_SHADE` | `overhang`: Four finite lengths: projection > 0, gap >= 0, left >= 0, right >= 0; row by row.<br>`width`: Positive finite window width length.<br>`height`: Positive finite window height length.<br>`vertical_angle`: Finite profile angle in [0, pi/2) radians.<br>`horizontal_angle`: Finite angle in (-pi/2, pi/2) radians. | Window area fraction shaded by a finite horizontal overhang. | `finite_overhang_shade` |
| `ARCHGEOM.GRID_VOLUME` | `heights`: Finite heights in length units, row by row; at least two rows and columns.<br>`columns`: Finite whole column count in [2, 4294967295]; divides the height count.<br>`dx`: Positive finite spacing along rows, in length units.<br>`dy`: Positive finite spacing between rows, in length units.<br>`datum`: Finite datum height in length units. | Signed volume between a bilinear grid and a level datum. | `grid_volume` |
| `ARCHGEOM.TRUNCATED_PRISM_VOLUME` | `vertices`: Three finite x,y coordinate pairs in length units; nonzero triangle area.<br>`heights`: Three finite vertex heights in length units, row by row. | Signed volume under a triangle with vertex heights. | `truncated_prism_volume` |

## Errors

A function maps an error of the wrapper to an Excel error. The hover message of the cell holds the text.

| Wrapper error | Excel error | Hover message |
|---|---|---|
| `invalid_input` | `#NUM!` | `invalid input <name>: <reason>` |
| `not_finite` | `#NUM!` | `no value: <reason>` |
| any other code (for example `bad_call`) | `#VALUE!` | `<code>: <reason>` |

An exception that is not an error of the wrapper is not changed. Excel itself shows `#VALUE!` for a text argument and `#N/A` for a missing one before the function runs.

## How it works

- `excel/src/functions.ts` holds one TypeScript function for each id. The JSDoc tags (`@customfunction`, `@param`, `@returns`) are the source of the descriptions.
- `excel/generated/functions.json` is generated from that JSDoc by `node excel/tools/addin.mjs functions-json`; the gate checks that the file is current (`--check`).
- `excel/src/functions.html` is the shared runtime page. It loads the WebAssembly module once, calls `setEngine`, sets the error factory and associates every function id (`excel/src/register.ts`).
- `excel/src/engine.ts` holds the loaded module and maps errors.
- The Rust bits are the core crate (`ricemath-arch-geom`), the C ABI crate `capi/` and the WebAssembly crate `wasm/`, with its JavaScript wrapper in `wasm/js/arch-geom.js`. The last column of the table names the Rust function of each id.

## Build and sideload

These are owner steps. The gate does not run the sideload, and the URLs in the manifest are placeholders.

1. From the repository root, build the add-in files:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000` (the manifest URLs point there; replace the placeholders for another host).
3. In Excel on the web, choose Insert > Add-ins > Upload My Add-in and select `excel/manifest.xml`.
4. Type a formula such as `=ARCHGEOM.RAFTER_LENGTH(12, 0.5)` in a cell.

The online check `office-addin-manifest validate` needs the network and is also an owner check.

## Lint and tests

The gate runs these steps for `excel/`: `functions-json --check`, the type check (`tsc`), `eslint` with `--max-warnings 0`, `prettier --check`, `check-manifest`, the Node tests `excel/tests/*.test.ts` and the add-in build. A step that needs a missing tool is skipped with a message.

Install the host tools with the prefix that the gate reads:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Run the tests by hand with the module that the gate builds:

```sh
RICEMATH_ARCH_GEOM_WASM="$PWD/target/wasm/arch-geom.wasm" node --experimental-strip-types --test excel/tests/*.test.ts
```

An exception to a lint rule is a line comment with the rule name and a reason, on the line before the code:

```ts
// eslint-disable-next-line <rule-name> -- <reason>
```

A disable comment without a reason fails the gate.

## Example

`excel/examples/example.ts` loads the module that is its first argument, calls `setEngine` and prints what a cell shows for seven formulas: values with 12 significant digits, a `#NUM!` with its message and a `#VALUE!`. For a function with a row result the table shows the first value. `excel/tests/docs.test.ts` runs it and compares the output with the block below.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/arch-geom.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
=ARCHGEOM.PITCH_ANGLE(6, 12)            0.463647609001
=ARCHGEOM.SLOPE_FACTOR(0.75)            1.25
=ARCHGEOM.RAFTER_LENGTH(12, 0.5)        13.416407865
=ARCHGEOM.ARC_FROM_CHORD_RISE(10, 2)    7.25
=ARCHGEOM.CONE_FRUSTUM_VOLUME(2, 1, 3)  21.9911485751
=ARCHGEOM.PITCH_ANGLE(1, 0)             #NUM! invalid input run: must be finite and greater than 0
=ARCHGEOM.NO_SUCH_FUNCTION()            #VALUE! bad_call: unknown function: no_such_function
```

```ts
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
```
