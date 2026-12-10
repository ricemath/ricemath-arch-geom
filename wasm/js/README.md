# @ricemath/arch-geom

This package calculates architectural geometry: roof pitches, rafters, stairs, ramps, arcs, volumes, polygons and shading. Every number comes from the packaged `arch-geom.wasm` file. The JavaScript code only calls the module and does no geometry.

## Install

```sh
npm install @ricemath/arch-geom
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, ArchGeomError } from "@ricemath/arch-geom";

// With no argument, load() reads the arch-geom.wasm file of the package.
const m = await load();
console.log(m.f64.rafterLength(12, 0.5));
// Output: 13.416407864998739
const stair = m.f64.stairLayout(3, 0.25, 0.5);
console.log(stair.risers, stair.treads, stair.total_run);
// Output: 12 11 5.5
try {
  m.f64.pitchAngle(1, 0);
} catch (error) {
  if (!(error instanceof ArchGeomError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
  // Output: 513 invalid_input run must be finite and greater than 0
}
```

## Example (browser)

`load()` with no argument finds `arch-geom.wasm` next to `arch-geom.js`. It uses `new URL(..., import.meta.url)` and `fetch`.
A bundler can move the `.wasm` file. Then give the bytes to `load`, or give a compiled `WebAssembly.Module`:

```js
import { load } from "@ricemath/arch-geom";

const bytes = await (await fetch("/assets/arch-geom.wasm")).arrayBuffer();
const m = await load(bytes);
// Or: const m = await load(await WebAssembly.compileStreaming(fetch("/assets/arch-geom.wasm")));
```

When you give bytes or a module, `load` does no file or network I/O. Use one loaded instance for each thread.

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same members. Names use camelCase. `call(name, args)` accepts the snake_case names of the module.

| Member | What it does |
|---|---|
| `call` | Calls a module function by its snake_case name. Returns the result slots. |
| `pitchAngle`, `pitchFromAngle`, `slopeFactor` | Roof pitch and angle conversions. |
| `rafterLength`, `roofSurfaceArea`, `gableEndArea` | Rafter length, roof area and gable end area. |
| `hipValley`, `hipValleyAtCorner` | Hip and valley geometry. |
| `prismoidalVolume`, `averageEndAreaVolume` | Volume from end areas. |
| `frustumVolume`, `coneFrustumVolume`, `sphericalCapVolume` | Volume of a frustum, a cone frustum and a spherical cap. |
| `arcFromChordRise`, `arcFromRadiusAngle` | Circular arc segment. |
| `stairLayout`, `stairCheck`, `spiralStairLayout` | Stair layout and check against limits that you give. |
| `rampLayout`, `rampCheck`, `curvedRampSlopes`, `resultantSlope` | Ramp layout, check and slopes. |
| `polygonProps`, `polygonWithHolesProps` | Area, perimeter and centroid of a polygon, with or without holes. |
| `polygonVolumeUnderPlane`, `gridVolume`, `truncatedPrismVolume` | Volume under a plane, over a height grid, or of a truncated prism. |
| `shadowAngles`, `overhangShade`, `overhangProjection`, `finShade`, `finiteOverhangShade` | Shading of a wall by overhangs and fins. |

A packed tail is one array argument: flat coordinate pairs for vertices, count-prefixed ring records for holes, or row-major heights for a grid.

## Errors

An invalid input throws `ArchGeomError`, which extends `Error`. It has these fields:

- `status`: the full number code. It is the kind plus 256 times (argument position plus 1).
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: the text of the reason.

The kinds are 1 `invalid_input`, 2 `not_finite`, 3 `null_pointer`, 4 `panic` and 5 `unknown_error`. The wrapper uses `bad_call` (status 100) for a wrong call, such as an unknown name. A panic in the module traps and throws `WebAssembly.RuntimeError`, not `ArchGeomError`.

## Numbers and accuracy

All numbers are JavaScript numbers (f64). The `f32` object rounds inputs to f32, calculates in f32 and widens the results exactly. Counts are numbers and flags are booleans. The argument limit is 16,777,216 slots.
The module uses `libm` for transcendental math. Results are bit-identical on every platform. Lengths use one unit of your choice, and angles are in radians.
The fixture checks compare with an mpmath oracle at 60 digits. These maxima are over the fixture rows, not bounds for every input. Counts and flags are exact.

## Documentation

See the [module document](https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/wasm.md) for the module ABI, the error statuses and every function:
https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
