# @ricemath/arch-geom, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

This package runs in Node and in browsers. Every number comes from the packaged `arch-geom.wasm` file (WebAssembly is a compact program format that Node and browsers run). The JavaScript code only calls the module and does no geometry. Type declarations for TypeScript are in `arch-geom.d.ts`.

## Install

```sh
npm install @ricemath/arch-geom
```

- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only, so use `import`.
- The package runs on every platform that has Node 22 or a current browser.

```js
import { load, ArchGeomError } from "@ricemath/arch-geom";
```

## Quick start

All lengths use one unit of your choice. Angles are in radians.

### Get a result in Node

`load()` reads the `arch-geom.wasm` file of the package. Then call a function on `m.f64`.

```js
import { load } from "@ricemath/arch-geom";

const m = await load();
console.log(m.f64.rafterLength(12, 0.5));
// Output: 13.416407864998739
const stair = m.f64.stairLayout(3, 0.25, 0.5);
console.log(stair.risers, stair.treads, stair.total_run);
// Output: 12 11 5.5
```

### Show an error in Node

```js
import { load, ArchGeomError } from "@ricemath/arch-geom";

const m = await load();
try {
  m.f64.pitchAngle(1, 0);
} catch (error) {
  if (!(error instanceof ArchGeomError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
  // Output: 513 invalid_input run must be finite and greater than 0
}
```

### Use it in a browser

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

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same members. Names use camelCase. `call(name, args)` accepts the snake_case names of the module and returns the result slots as an array.

Every example below runs after `const m = await load();` and prints with `console.log`.
A *packed* argument is one array of numbers: flat coordinate pairs for vertices, count-prefixed ring records for holes, or row-major heights for a grid. An array, `Float32Array` or `Float64Array` is accepted.

| Function | What it does |
|---|---|
| [`pitchAngle`](#pitchangle) | Tells you how steep a roof is as an angle. |
| [`pitchFromAngle`](#pitchfromangle) | Converts a roof angle to the height gained for each unit of horizontal distance. |
| [`slopeFactor`](#slopefactor) | Tells you how much longer a sloping line is than its horizontal reach. |
| [`rafterLength`](#rafterlength) | Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. |
| [`roofSurfaceArea`](#roofsurfacearea) | Finds how much sloping roof surface covers a horizontal area. |
| [`gableEndArea`](#gableendarea) | Finds the triangular wall area below a roof with two equal slopes. |
| [`hipValley`](#hipvalley) | Finds the length and direction of a roof join above a right-angle corner. |
| [`hipValleyAtCorner`](#hipvalleyatcorner) | Finds a roof join above a corner that need not be a right angle. |
| [`prismoidalVolume`](#prismoidalvolume) | Finds a solid's volume from slices at its two ends and middle. |
| [`averageEndAreaVolume`](#averageendareavolume) | Estimates volume from the areas at two ends. |
| [`frustumVolume`](#frustumvolume) | Finds the volume of a pyramid with its tip cut off. |
| [`coneFrustumVolume`](#conefrustumvolume) | Finds the volume of a cone with its tip cut off. |
| [`sphericalCapVolume`](#sphericalcapvolume) | Finds the volume of a rounded cap cut from a sphere. |
| [`arcFromChordRise`](#arcfromchordrise) | Finds the circle size and curved length of an arch from its width and rise. |
| [`arcFromRadiusAngle`](#arcfromradiusangle) | Finds the size of a circular arc when you know its circle radius and angle. |
| [`stairLayout`](#stairlayout) | Splits a stair height into equal steps. |
| [`stairCheck`](#staircheck) | Checks a stair step against the limits you supply. |
| [`spiralStairLayout`](#spiralstairlayout) | Splits a turning stair into equal steps. |
| [`winderTread`](#windertread) | Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. |
| [`flightClearHeight`](#flightclearheight) | Gives the clear height between the nosing line of a straight flight and an opening or flight above. |
| [`winderClearHeight`](#winderclearheight) | Gives the clear height straight up under an opening above a winder flight. |
| [`headroomOpeningStart`](#headroomopeningstart) | Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need. |
| [`stairLandings`](#stairlandings) | Splits a tall stair into equal risers and into flights with landings between them. |
| [`rampLayout`](#ramplayout) | Splits a ramp into equal sloping runs with level landings between them. |
| [`rampCheck`](#rampcheck) | Checks a ramp run against the slope and height limits you supply. |
| [`curvedRampSlopes`](#curvedrampslopes) | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`resultantSlope`](#resultantslope) | Combines steepness along a path with steepness across it. |
| [`polygonProps`](#polygonprops) | Finds the area, edge length and balance point of a flat shape with straight sides. |
| [`polygonWithHolesProps`](#polygonwithholesprops) | Finds the usable area and balance point of a flat shape with openings. |
| [`polygonVolumeUnderPlane`](#polygonvolumeunderplane) | Finds how much space lies between a flat base shape and a sloping surface. |
| [`gridVolume`](#gridvolume) | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`truncatedPrismVolume`](#truncatedprismvolume) | Finds the volume over a triangular base with a height at each corner. |
| [`polygonTriangulate`](#polygontriangulate) | Splits a polygon into triangles using its existing corners. |
| [`polygonClipHalfPlane`](#polygoncliphalfplane) | Keeps the part of a polygon on the left of a line. |
| [`polygonClipConvex`](#polygonclipconvex) | Keeps the part of a polygon inside a convex polygon. |
| [`polygonOffset`](#polygonoffset) | Grows or shrinks a polygon by a distance, with sharp corners cut at a limit. |
| [`shadowAngles`](#shadowangles) | Tells you where the sun is relative to a wall. |
| [`overhangShade`](#overhangshade) | Finds the part of a window's height shaded by an overhang. |
| [`overhangProjection`](#overhangprojection) | Finds how far an overhang must reach to shade a chosen part of a window. |
| [`finShade`](#finshade) | Finds the part of a window's width shaded by a side fin. |
| [`finiteOverhangShade`](#finiteoverhangshade) | Finds the part of a window's area shaded by an overhang with a limited width. |
| [`overhangFinsShade`](#overhangfinsshade) | Finds the part of a window's area shaded by an overhang with side fins. |
| [`windowGridShade`](#windowgridshade) | Finds the shaded area of a grid of equal windows under one overhang with fins. |
| [`rafterCuts`](#raftercuts) | Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. |
| [`hipRoofFraming`](#hiproofframing) | Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. |
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite
These are Rust methods. JavaScript has numbers and booleans, so it needs no number methods. The check results have no `all_ok` member: combine the flags yourself.

### `pitchAngle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:**

```ts
pitchAngle(rise: number, run: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `number` | L | height gained | nonnegative |
| `run` | `number` | L | horizontal reach | positive |

- **Result:** `number`. Slope angle in radians.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.pitchAngle` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.pitchAngle(6, 12));
```

```text
0.4636476090008061
```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitchFromAngle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:**

```ts
pitchFromAngle(angle: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | rad | slope above horizontal | at least 0 and less than pi/2 |

- **Result:** `number`. Pitch as a ratio with no unit.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: The angle is not finite or is outside its range, or the result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.pitchFromAngle` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.pitchFromAngle(0.5));
```

```text
0.5463024898437905
```

- **Method:** Takes the tangent of the angle.

### `slopeFactor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:**

```ts
slopeFactor(pitch: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pitch` | `number` | ratio | rise per unit run | nonnegative |

- **Result:** `number`. Length multiplier with no unit.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: Pitch is not finite or is negative, or the result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.slopeFactor` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.slopeFactor(0.5));
```

```text
1.118033988749895
```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafterLength`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:**

```ts
rafterLength(run: number, pitch: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `run` | `number` | L | horizontal reach | positive |
| `pitch` | `number` | ratio | roof steepness | nonnegative |

- **Result:** `number`. Length along the rafter (L).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the length overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.rafterLength` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.rafterLength(12, 0.5));
```

```text
13.416407864998739
```

- **Method:** Multiplies the run by the slope factor.

### `roofSurfaceArea`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:**

```ts
roofSurfaceArea(plan_area: number, pitch: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plan_area` | `number` | L² | area seen from above | positive |
| `pitch` | `number` | ratio | roof steepness | nonnegative |

- **Result:** `number`. Sloping surface area (L²).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the area is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.roofSurfaceArea` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.roofSurfaceArea(100, 0.5));
```

```text
111.80339887498948
```

- **Method:** Multiplies plan area by the slope factor.

### `gableEndArea`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:**

```ts
gableEndArea(span: number, pitch: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | L | full width between the roof supports | positive |
| `pitch` | `number` | ratio | roof steepness | nonnegative |

- **Result:** `number`. Gable triangle area (L²).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the area is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.gableEndArea` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.gableEndArea(8, 0.5));
```

```text
8
```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `hipValley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:**

```ts
hipValley(rise: number, pitch_a: number, pitch_b: number): HipValley;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `number` | L | height of the join | positive |
| `pitch_a` | `number` | ratio | the two roof pitches | positive |
| `pitch_b` | `number` | ratio | the two roof pitches | positive |

- **Result:** `HipValley`, a frozen object. plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

| Field | Type | Unit |
|---|---|---|
| `plan_length` | number | L |
| `length` | number | L |
| `pitch` | number | ratio |
| `plan_angle` | number | rad |
| `dihedral` | number | rad |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or positive, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.hipValley` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.hipValley(6, 0.5, 0.75));
```

```text
{
  plan_length: 14.422205101855956,
  length: 15.620499351813308,
  pitch: 0.41602514716892186,
  plan_angle: 0.982793723247329,
  dihedral: 0.7733970110987475
}
```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hipValleyAtCorner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:**

```ts
hipValleyAtCorner(rise: number, pitch_a: number, pitch_b: number, corner: number): HipValley;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `number` | L | height of the join | positive |
| `pitch_a` | `number` | ratio | roof pitches | positive |
| `pitch_b` | `number` | ratio | roof pitches | positive |
| `corner` | `number` | rad | interior plan corner angle | greater than 0 and less than pi |

- **Result:** `HipValley`, a frozen object. plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

| Field | Type | Unit |
|---|---|---|
| `plan_length` | number | L |
| `length` | number | L |
| `pitch` | number | ratio |
| `plan_angle` | number | rad |
| `dihedral` | number | rad |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a checked calculation is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.hipValleyAtCorner` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.hipValleyAtCorner(6, 0.5, 0.75, 1.5));
```

```text
{
  plan_length: 14.922997604224035,
  length: 16.084024915911947,
  pitch: 0.40206399271294313,
  plan_angle: 0.9342070980094459,
  dihedral: 0.8002031419970527
}
```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `prismoidalVolume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:**

```ts
prismoidalVolume(a1: number, am: number, a2: number, length: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `number` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `am` | `number` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `a2` | `number` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `length` | `number` | L | distance between ends | positive |

- **Result:** `number`. Volume (L³), exact for a prismoid.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.prismoidalVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.prismoidalVolume(10, 12, 14, 6));
```

```text
72
```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `averageEndAreaVolume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:**

```ts
averageEndAreaVolume(a1: number, a2: number, length: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `number` | L² | end cross-section areas | nonnegative |
| `a2` | `number` | L² | end cross-section areas | nonnegative |
| `length` | `number` | L | distance between ends | positive |

- **Result:** `number`. Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.averageEndAreaVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.averageEndAreaVolume(10, 14, 6));
```

```text
72
```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustumVolume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:**

```ts
frustumVolume(a1: number, a2: number, height: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `number` | L² | areas of the similar parallel ends | nonnegative |
| `a2` | `number` | L² | areas of the similar parallel ends | nonnegative |
| `height` | `number` | L | perpendicular distance between ends | positive |

- **Result:** `number`. Volume (L³).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.frustumVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.frustumVolume(4, 9, 3));
```

```text
19
```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `coneFrustumVolume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:**

```ts
coneFrustumVolume(r1: number, r2: number, height: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `number` | L | end radii | nonnegative |
| `r2` | `number` | L | end radii | nonnegative |
| `height` | `number` | L | perpendicular distance between ends | positive |

- **Result:** `number`. Volume (L³).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.coneFrustumVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.coneFrustumVolume(1, 2, 3));
```

```text
21.991148575128552
```

- **Method:** Uses the circular cone-frustum formula.

### `sphericalCapVolume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:**

```ts
sphericalCapVolume(radius: number, height: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `number` | L | sphere radius | positive |
| `height` | `number` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:** `number`. Volume (L³); zero height gives zero volume.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.sphericalCapVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.sphericalCapVolume(2, 1));
```

```text
5.235987755982989
```

- **Method:** Uses the spherical-cap formula.

### `arcFromChordRise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:**

```ts
arcFromChordRise(chord: number, rise: number): ArcSegment;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `chord` | `number` | L | straight distance between arc ends | positive |
| `rise` | `number` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:** `ArcSegment`, a frozen object. radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

| Field | Type | Unit |
|---|---|---|
| `radius` | number | L |
| `angle` | number | rad |
| `chord` | number | L |
| `rise` | number | L |
| `arc_length` | number | L |
| `area` | number | L² |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or positive, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.arcFromChordRise` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.arcFromChordRise(10, 2));
```

```text
{
  radius: 7.25,
  angle: 1.5220255084494596,
  chord: 10,
  rise: 2,
  arc_length: 11.034684936258582,
  area: 13.75073289393736
}
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arcFromRadiusAngle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:**

```ts
arcFromRadiusAngle(radius: number, angle: number): ArcSegment;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `number` | L | circle radius | positive |
| `angle` | `number` | rad | central angle | greater than 0 and less than TAU |

- **Result:** `ArcSegment`, a frozen object. radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

| Field | Type | Unit |
|---|---|---|
| `radius` | number | L |
| `angle` | number | rad |
| `chord` | number | L |
| `rise` | number | L |
| `arc_length` | number | L |
| `area` | number | L² |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.arcFromRadiusAngle` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.arcFromRadiusAngle(5, 1));
```

```text
{
  radius: 5,
  angle: 1,
  chord: 4.79425538604203,
  rise: 0.6120871905481364,
  arc_length: 5,
  area: 1.9816126899012936
}
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `stairLayout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:**

```ts
stairLayout(total_rise: number, max_riser: number, tread: number): StairLayout;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | floor-to-floor height | positive |
| `max_riser` | `number` | L | your largest permitted step height | positive |
| `tread` | `number` | L | depth of each tread | positive |

- **Result:** `StairLayout`, a frozen object. riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

| Field | Type | Unit |
|---|---|---|
| `risers` | number | count |
| `riser` | number | L |
| `treads` | number | count |
| `total_run` | number | L |
| `angle` | number | rad |
| `nosing_line` | number | L |
| `step_sum` | number | L |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.stairLayout` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.stairLayout(3, 0.25, 0.5));
```

```text
{
  risers: 12,
  riser: 0.25,
  treads: 11,
  total_run: 5.5,
  angle: 0.4636476090008061,
  nosing_line: 6.149186938124422,
  step_sum: 1
}
```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stairCheck`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:**

```ts
stairCheck(riser: number, tread: number, riser_min: number, riser_max: number, tread_min: number, tread_max: number, step_sum_min: number, step_sum_max: number): StairCheck;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `riser` | `number` | L | step height | positive |
| `tread` | `number` | L | step depth | positive |
| `riser_min` | `number` | L | lowest permitted riser | nonnegative; at most `riser_max` |
| `riser_max` | `number` | L | highest permitted riser | nonnegative |
| `tread_min` | `number` | L | lowest permitted tread | nonnegative; at most `tread_max` |
| `tread_max` | `number` | L | highest permitted tread | nonnegative |
| `step_sum_min` | `number` | L | lowest permitted step sum | nonnegative; at most `step_sum_max` |
| `step_sum_max` | `number` | L | highest permitted step sum | nonnegative |

- **Result:** `StairCheck`, a frozen object. It has `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

| Field | Type | Unit |
|---|---|---|
| `riser_ok` | boolean | flag |
| `tread_ok` | boolean | flag |
| `step_sum_ok` | boolean | flag |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.stairCheck` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.stairCheck(0.2, 0.3, 0.1, 0.25, 0.25, 0.35, 0.5, 0.9));
```

```text
{ riser_ok: true, tread_ok: true, step_sum_ok: true }
```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `spiralStairLayout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:**

```ts
spiralStairLayout(total_rise: number, max_riser: number, turn: number, walkline_radius: number): SpiralStairLayout;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | total height | positive |
| `max_riser` | `number` | L | largest step height | positive |
| `turn` | `number` | rad | total rotation | positive with no upper bound |
| `walkline_radius` | `number` | L | distance from the centre to the walking path | positive |

- **Result:** `SpiralStairLayout`, a frozen object. riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

| Field | Type | Unit |
|---|---|---|
| `risers` | number | count |
| `riser` | number | L |
| `treads` | number | count |
| `tread_angle` | number | rad |
| `walkline_tread` | number | L |
| `walkline_angle` | number | rad |
| `rise_per_turn` | number | L |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.spiralStairLayout` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.spiralStairLayout(3, 0.2, 6, 1));
```

```text
{
  risers: 15,
  riser: 0.2,
  treads: 14,
  tread_angle: 0.42857142857142855,
  walkline_tread: 0.42857142857142855,
  walkline_angle: 0.4366271598135414,
  rise_per_turn: 2.932153143350474
}
```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `winderTread`

- **In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

- **Call:**

```ts
winderTread(angle: number, inner_distance: number, stair_width: number, walkline_distance: number): WinderTread;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | rad | turn of the tread | above 0 and below pi |
| `inner_distance` | `number` | L | pivot to narrow end | nonnegative |
| `stair_width` | `number` | L | narrow end to wide end | positive |
| `walkline_distance` | `number` | L | narrow end to the walking line | from 0 to stair_width |

- **Result:** `WinderTread`, a frozen object: `narrow_width`, `walkline_width` and `wide_width` (L) and `area` (L²).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.winderTread` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.winderTread(Math.PI / 2, 1, 3, 1.5));
```

```text
{
  narrow_width: 1.9999999999999998,
  walkline_width: 4.999999999999999,
  wide_width: 7.999999999999999,
  area: 14.999999999999998
}
```

- **Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).

### `flightClearHeight`

- **In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

- **Call:**

```ts
flightClearHeight(total_rise: number, total_run: number, opening_start: number, opening_height: number): FlightClearance;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | total height of the flight | positive |
| `total_run` | `number` | L | total length of the flight | positive |
| `opening_start` | `number` | L | distance from the first riser to the opening edge | from 0 to total_run |
| `opening_height` | `number` | L | height of the edge above the lower floor | positive |

- **Result:** `FlightClearance`, a frozen object: `vertical`, the clear height straight up (L), and `normal`, the clear height square to the nosing line (L).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.flightClearHeight` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.flightClearHeight(3, 5, 1, 2.5));
```

```text
{ vertical: 1.9, normal: 1.6292365588538338 }
```

- **Method:** Height of the edge minus the height of the nosing line at that distance.

### `winderClearHeight`

- **In plain words:** Gives the clear height straight up under an opening above a winder flight.

- **Call:**

```ts
winderClearHeight(turn: number, winder_rise: number, opening_angle: number, opening_height: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `turn` | `number` | rad | total turn of the winders | positive |
| `winder_rise` | `number` | L | rise of the winders | positive |
| `opening_angle` | `number` | rad | turn angle of the opening edge | from 0 to turn |
| `opening_height` | `number` | L | height of the edge above the lower floor | positive |

- **Result:** `number`. Clear height in L.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.winderClearHeight` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.winderClearHeight(Math.PI / 2, 1.5, Math.PI / 4, 2.5));
```

```text
1.75
```

- **Method:** Nosing height is taken as proportional to the turn angle.

### `headroomOpeningStart`

- **In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

- **Call:**

```ts
headroomOpeningStart(total_rise: number, total_run: number, opening_height: number, min_clear: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | total height of the flight | positive |
| `total_run` | `number` | L | total length of the flight | positive |
| `opening_height` | `number` | L | height of the edge above the lower floor | positive |
| `min_clear` | `number` | L | smallest clear height that you need | positive, not above opening_height |

- **Result:** `number`. Distance from the first riser in L. It can exceed `total_run`.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.headroomOpeningStart` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.headroomOpeningStart(3, 5, 2.5, 2));
```

```text
0.8333333333333334
```

- **Method:** Solves the clear-height line for the distance.

### `stairLandings`

- **In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

- **Call:**

```ts
stairLandings(total_rise: number, max_riser: number, max_flight_rise: number, tread_depth: number, landing_depth: number): LandingLayout;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | total height | positive |
| `max_riser` | `number` | L | largest step height | positive |
| `max_flight_rise` | `number` | L | largest height of one flight | positive |
| `tread_depth` | `number` | L | depth of one tread | positive |
| `landing_depth` | `number` | L | depth of one landing | nonnegative |

- **Result:** `LandingLayout`, a frozen object: the counts `risers`, `flights`, `landings`, `risers_longest` and `risers_shortest`; `riser` and `landing_height` (L); `total_run` (L).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.stairLandings` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.stairLandings(3, 0.25, 1.5, 0.3, 1));
```

```text
{
  risers: 12,
  flights: 2,
  landings: 1,
  risers_longest: 6,
  risers_shortest: 6,
  riser: 0.25,
  landing_height: 1.5,
  total_run: 4
}
```

- **Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.

### `rampLayout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:**

```ts
rampLayout(total_rise: number, max_slope: number, max_run_rise: number, landing: number): RampLayout;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `number` | L | total height | positive |
| `max_slope` | `number` | ratio | your largest slope | positive |
| `max_run_rise` | `number` | L | your largest height gain per run | positive |
| `landing` | `number` | L | length of each intermediate landing | nonnegative |

- **Result:** `RampLayout`, a frozen object. run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

| Field | Type | Unit |
|---|---|---|
| `runs` | number | count |
| `run_rise` | number | L |
| `run_length` | number | L |
| `slope_length` | number | L |
| `total_length` | number | L |
| `angle` | number | rad |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.rampLayout` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.rampLayout(1.2, 0.08, 0.7, 1.5));
```

```text
{
  runs: 2,
  run_rise: 0.6,
  run_length: 7.5,
  slope_length: 7.523961722390672,
  total_length: 16.5,
  angle: 0.07982998571223732
}
```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `rampCheck`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:**

```ts
rampCheck(rise: number, run: number, max_slope: number, max_run_rise: number): RampCheck;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `number` | L | run height gain | positive |
| `run` | `number` | L | horizontal distance | positive |
| `max_slope` | `number` | ratio | your largest slope | positive |
| `max_run_rise` | `number` | L | your largest run height gain | positive |

- **Result:** `RampCheck`, a frozen object. It has `slope_ok` and `rise_ok` flags. A value on a limit passes.

| Field | Type | Unit |
|---|---|---|
| `slope_ok` | boolean | flag |
| `rise_ok` | boolean | flag |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or positive. A failed comparison returns a false flag, not an error. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.rampCheck` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.rampCheck(0.5, 6, 0.1, 0.7));
```

```text
{ slope_ok: true, rise_ok: true }
```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `curvedRampSlopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:**

```ts
curvedRampSlopes(rise: number, turn: number, centre_radius: number, width: number): CurvedRampSlopes;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `number` | L | height gain | positive |
| `turn` | `number` | rad | rotation along the ramp | positive with no upper bound |
| `centre_radius` | `number` | L | radius of the centre path | positive |
| `width` | `number` | L | ramp width | positive and less than twice the centre radius |

- **Result:** `CurvedRampSlopes`, a frozen object. `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

| Field | Type | Unit |
|---|---|---|
| `inner` | number | ratio |
| `centre` | number | ratio |
| `outer` | number | ratio |
| `centre_length` | number | L |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.curvedRampSlopes` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.curvedRampSlopes(1, 3, 4, 1.2));
```

```text
{
  inner: 0.09803921568627451,
  centre: 0.08333333333333333,
  outer: 0.07246376811594203,
  centre_length: 12.041594578792296
}
```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultantSlope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:**

```ts
resultantSlope(running: number, cross: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `running` | `number` | ratio | slope along the path | none beyond finite |
| `cross` | `number` | ratio | slope across it; both finite | with either sign allowed |

- **Result:** `number`. Nonnegative combined slope (ratio, no unit).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or the result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.resultantSlope` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.resultantSlope(0.05, 0.03));
```

```text
0.05830951894845301
```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygonProps`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:**

```ts
polygonProps(vertices: NumericArray): PolygonProps;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `NumericArray` | L | flat list of coordinates: x0, y0, x1, y1, .. | at least three finite points in boundary order, with nonzero area; either direction; edges must not cross (not checked) |

- **Result:** `PolygonProps`, a frozen object. positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

| Field | Type | Unit |
|---|---|---|
| `area` | number | L² |
| `signed_area` | number | L² |
| `perimeter` | number | L |
| `cx` | number | L |
| `cy` | number | L |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonProps` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonProps([0, 0, 4, 0, 4, 3, 0, 3]));
```

```text
{ area: 12, signed_area: 12, perimeter: 14, cx: 2, cy: 1.5 }
```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygonWithHolesProps`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:**

```ts
polygonWithHolesProps(rings: NumericArray): PolygonProps;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rings` | `NumericArray` | L | ring records: the vertex count, then the x,y pairs; the outer ring first, then each hole; no ring count | each ring needs at least 3 finite points with nonzero area; the remaining area must be positive; holes inside the outer ring, not overlapping (not checked) |

- **Result:** `PolygonProps`, a frozen object. net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

| Field | Type | Unit |
|---|---|---|
| `area` | number | L² |
| `signed_area` | number | L² |
| `perimeter` | number | L |
| `cx` | number | L |
| `cy` | number | L |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonWithHolesProps` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonWithHolesProps([4, 0, 0, 10, 0, 10, 10, 0, 10, 4, 2, 2, 4, 2, 4, 4, 2, 4]));
```

```text
{
  area: 96,
  signed_area: 96,
  perimeter: 48,
  cx: 5.083333333333333,
  cy: 5.083333333333333
}
```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `polygonVolumeUnderPlane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:**

```ts
polygonVolumeUnderPlane(z0: number, gx: number, gy: number, vertices: NumericArray): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z0` | `number` | L | surface height at the coordinate origin | none beyond finite |
| `gx` | `number` | ratio | height changes per unit x and y distance; these three values must be finite and may have either sign | none beyond finite |
| `gy` | `number` | ratio | height changes per unit x and y distance; these three values must be finite and may have either sign | none beyond finite |
| `vertices` | `NumericArray` | L | flat list of coordinates: x0, y0, x1, y1, .. | at least three finite points in boundary order, with nonzero area; either direction; edges must not cross (not checked) |

- **Result:** `number`. Signed volume (L³).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonVolumeUnderPlane` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonVolumeUnderPlane(1, 0, 0.1, [0, 0, 2, 0, 2, 2, 0, 2]));
```

```text
4.4
```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `gridVolume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:**

```ts
gridVolume(columns: number, dx: number, dy: number, datum: number, heights: NumericArray): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `columns` | `number` | count | number of heights in each row | at least 2; heights hold a whole number of rows, at least 2 rows |
| `dx` | `number` | L | positive column and row spacing | none beyond finite |
| `dy` | `number` | L | positive column and row spacing | none beyond finite |
| `datum` | `number` | L | finite reference height of either sign | none beyond finite |
| `heights` | `NumericArray` | L | heights row by row | finite; a whole number of rows, at least 2 rows |

- **Result:** `number`. Signed volume (L³).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.gridVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.gridVolume(3, 1, 1, 0, [1, 2, 3, 2, 3, 4]));
```

```text
5
```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncatedPrismVolume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:**

```ts
truncatedPrismVolume(x1: number, y1: number, x2: number, y2: number, x3: number, y3: number, h1: number, h2: number, h3: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x1` | `number` | L | x of corner 1 | finite |
| `y1` | `number` | L | y of corner 1 | finite |
| `x2` | `number` | L | x of corner 2 | finite |
| `y2` | `number` | L | y of corner 2 | finite |
| `x3` | `number` | L | x of corner 3 | finite |
| `y3` | `number` | L | y of corner 3 | finite |
| `h1` | `number` | L | height at corner 1 | finite, either sign |
| `h2` | `number` | L | height at corner 2 | finite, either sign |
| `h3` | `number` | L | height at corner 3 | finite, either sign |

- **Result:** `number`. Signed volume (L³).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.truncatedPrismVolume` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.truncatedPrismVolume(0, 0, 4, 0, 0, 3, 1, 2, 3));
```

```text
12
```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `polygonTriangulate`

- **In plain words:** Splits a polygon into triangles using its existing corners.

- **Call:**

```ts
polygonTriangulate(vertices: NumericArray): readonly number[];
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `NumericArray` | L | x, y pairs of the ring | at least three points; a simple ring |

- **Result:** `readonly number[]`. Vertex indices in threes; each three is one triangle. A ring with n points gives n - 2 triangles.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: The ring is invalid. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonTriangulate` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonTriangulate([0, 0, 2, 0, 2, 2, 0, 2]));
```

```text
[ 3, 0, 1, 1, 2, 3 ]
```

- **Method:** Remove convex ears that contain no other active vertex.

### `polygonClipHalfPlane`

- **In plain words:** Keeps the part of a polygon on the left of a line.

- **Call:**

```ts
polygonClipHalfPlane(line_start_x: number, line_start_y: number, line_end_x: number, line_end_y: number, vertices: NumericArray): readonly number[];
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line_start_x`, `line_start_y` | `number` | L | first point of the line | different from the second point |
| `line_end_x`, `line_end_y` | `number` | L | second point of the line | different from the first point |
| `vertices` | `NumericArray` | L | x, y pairs of the ring | at least three points; a simple ring |

- **Result:** `readonly number[]`. Packed x, y pairs of the clipped ring. The list is empty for an empty or boundary-only contact.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: The ring or line is invalid, the result is disconnected or degenerate. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonClipHalfPlane` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonClipHalfPlane(1, 0, 1, 2, [0, 0, 2, 0, 2, 2, 0, 2]));
```

```text
[
  0, 0, 1, 0,
  1, 2, 0, 2
]
```

- **Method:** Intersect edges using their signed distances from the line.

### `polygonClipConvex`

- **In plain words:** Keeps the part of a polygon inside a convex polygon.

- **Call:**

```ts
polygonClipConvex(vertices: NumericArray, clip: NumericArray): readonly number[];
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `NumericArray` | L | x, y pairs of the ring | at least three points; a simple ring |
| `clip` | `NumericArray` | L | x, y pairs of the clip ring | strictly convex |

- **Result:** `readonly number[]`. Packed x, y pairs of the clipped ring. The list is empty for an empty or boundary-only contact.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: A ring is invalid, the clip is not strictly convex, a cut is disconnected or degenerate. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonClipConvex` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonClipConvex([0, 0, 4, 0, 4, 4, 0, 4], [1, 1, 5, 1, 5, 5, 1, 5]));
```

```text
[
  4, 1, 4, 4,
  1, 4, 1, 1
]
```

- **Method:** Apply one closed half-plane cut for each clip edge.

### `polygonOffset`

- **In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

- **Call:**

```ts
polygonOffset(distance: number, miter_limit: number, vertices: NumericArray): readonly number[];
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `number` | L | signed offset distance | positive outward, negative inward |
| `miter_limit` | `number` | — | limit for sharp corners | at least 1 |
| `vertices` | `NumericArray` | L | x, y pairs of the ring | at least three points; a simple ring |

- **Result:** `readonly number[]`. Packed x, y pairs of the offset ring, in the same order direction as the input. Each corner gives one point, or two where it is cut.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: The ring or a number is invalid, the polygon vanishes (`Vanished`), or the offset ring crosses or touches itself or splits (`SelfIntersecting`). Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.polygonOffset` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.polygonOffset(-0.5, 2, [0, 0, 4, 0, 4, 4, 0, 4]));
```

```text
[
  0.5, 0.5, 3.5,
  0.5, 3.5, 3.5,
  0.5, 3.5
]
```

- **Method:** Shift each edge line by the distance and meet neighbours at the mitre tip. Where the shifted lines diverge and the tip is farther than the limit times the distance from the vertex, use a bevel of two vertices instead.

### `shadowAngles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:**

```ts
shadowAngles(altitude: number, azimuth: number, wall_azimuth: number): ShadowAngles;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `number` | rad | sun angle above the horizon | from -pi/2 through pi/2 |
| `azimuth` | `number` | rad | sun direction | from -TAU through TAU |
| `wall_azimuth` | `number` | rad | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |

- **Result:** `ShadowAngles`, a frozen object. horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

| Field | Type | Unit |
|---|---|---|
| `horizontal` | number | rad |
| `vertical` | number | rad |
| `facing` | boolean | flag |

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.shadowAngles` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.shadowAngles(0.6, 1, 0.5));
```

```text
{ horizontal: 0.5, vertical: 0.662158729035234, facing: true }
```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhangShade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:**

```ts
overhangShade(projection: number, gap: number, height: number, vertical_angle: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `number` | L | reach out from the wall | positive |
| `gap` | `number` | L | vertical distance above the window | nonnegative |
| `height` | `number` | L | window height | positive |
| `vertical_angle` | `number` | rad | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:** `number`. Shaded height fraction, from 0 through 1, with no unit.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.overhangShade` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.overhangShade(0.5, 0.2, 2, 0.8));
```

```text
0.15740963926259102
```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhangProjection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:**

```ts
overhangProjection(gap: number, height: number, vertical_angle: number, fraction: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gap` | `number` | L | vertical distance above the window | nonnegative |
| `height` | `number` | L | window height | positive |
| `vertical_angle` | `number` | rad | vertical shadow angle | greater than 0 and less than pi/2 |
| `fraction` | `number` | ratio | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:** `number`. Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or the projection is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.overhangProjection` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.overhangProjection(0.2, 2, 0.8, 0.5));
```

```text
1.165457520780569
```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `finShade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:**

```ts
finShade(projection: number, gap: number, width: number, horizontal_angle: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `number` | L | reach out from the wall | positive |
| `gap` | `number` | L | horizontal distance beside the window | nonnegative |
| `width` | `number` | L | window width | positive |
| `horizontal_angle` | `number` | rad | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** `number`. Shaded width fraction, from 0 through 1, with no unit.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.finShade` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.finShade(0.3, 0.1, 1.5, 0.7));
```

```text
0.1017910094259492
```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finiteOverhangShade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:**

```ts
finiteOverhangShade(projection: number, gap: number, left: number, right: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `number` | L | reach of the overhang from the wall | positive |
| `gap` | `number` | L | height of the overhang above the window | nonnegative |
| `left` | `number` | L | overhang extension past the left window edge | nonnegative |
| `right` | `number` | L | overhang extension past the right window edge | nonnegative |
| `width` | `number` | L | window width | positive |
| `height` | `number` | L | window height | positive |
| `vertical_angle` | `number` | rad | vertical shadow angle | at least 0 and less than pi/2 |
| `horizontal_angle` | `number` | rad | horizontal shadow angle; positive uses the right extension, negative the left | greater than -pi/2 and less than pi/2 |

- **Result:** `number`. Shaded window area fraction, from 0 through 1, with no unit.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.finiteOverhangShade` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.finiteOverhangShade(0.5, 0.2, 0.3, 0.3, 2, 1.5, 0.8, 0.7));
```

```text
0.20688947267078284
```

- **Method:** Integrates the clipped shadow height across the window width.

### `overhangFinsShade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

- **Call:**

```ts
overhangFinsShade(projection: number, gap: number, left: number, right: number, fin_projection: number, width: number, height: number, vertical_angle: number, horizontal_angle: number): number;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `number` | L | reach of the overhang from the wall | positive |
| `gap` | `number` | L | height of the overhang above the window | nonnegative |
| `left` | `number` | L | overhang extension past the left window edge | nonnegative |
| `right` | `number` | L | overhang extension past the right window edge | nonnegative |
| `fin_projection` | `number` | L | fin depth | nonnegative |
| `width` | `number` | L | window width | positive |
| `height` | `number` | L | window height | positive |
| `vertical_angle` | `number` | rad | vertical shadow angle | at least 0 and less than pi/2 |
| `horizontal_angle` | `number` | rad | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** `number`. Shaded window area fraction, from 0 through 1, with no unit. An overlap counts once.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not finite or is outside its range, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.overhangFinsShade` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.overhangFinsShade(0.5, 0.2, 0.3, 0.3, 0.2, 2, 1.5, 0.8, 0.7));
```

```text
0.276430449046594
```

- **Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.

### `windowGridShade`

- **In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

- **Call:**

```ts
windowGridShade(projection: number, gap: number, left: number, right: number, fin_projection: number, window_width: number, window_height: number, spacing_x: number, spacing_y: number, columns: number, rows: number, vertical_angle: number, horizontal_angle: number): WindowGridShade;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `number` | L | reach of the overhang from the wall | positive |
| `gap` | `number` | L | height of the overhang above the window | nonnegative |
| `left` | `number` | L | overhang extension past the left window edge | nonnegative |
| `right` | `number` | L | overhang extension past the right window edge | nonnegative |
| `fin_projection` | `number` | L | fin depth | nonnegative |
| `window_width` | `number` | L | width of one window | positive |
| `window_height` | `number` | L | height of one window | positive |
| `spacing_x` | `number` | L | gap between window columns | nonnegative |
| `spacing_y` | `number` | L | gap between window rows | nonnegative |
| `columns` | `number` | count | number of window columns | positive integer |
| `rows` | `number` | count | number of window rows | positive integer |
| `vertical_angle` | `number` | rad | vertical shadow angle | at least 0 and less than pi/2 |
| `horizontal_angle` | `number` | rad | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** `WindowGridShade`, a frozen object: `cells`, the shaded area of each window in row-major order (L²), and `total`, their sum (L²).

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is outside its range, or a result overflows. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.windowGridShade` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.windowGridShade(0.5, 0.2, 0.3, 0.3, 0.2, 1, 1.5, 0.2, 0.2, 2, 2, 0.8, 0.7));
```

```text
{
  cells: [ 0.31481927852518204, 0.5144720686145997, 0, 0.2526865141389238 ],
  total: 1.0819778612787057
}
```

- **Method:** Moves the window across the grid and sums the shaded area of each window.

### `rafterCuts`

- **In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

- **Call:**

```ts
rafterCuts(pitch_a: number, pitch_b: number): RafterCuts;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pitch_a` | `number` | — | rise over run of the first roof plane | finite and greater than 0 |
| `pitch_b` | `number` | — | rise over run of the second roof plane | finite and greater than 0 |

- **Result:** `RafterCuts`, a frozen object: `backing_a`, `backing_b`, `side_cut_a` and `side_cut_b` in radians.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: A pitch is not finite or not greater than 0, or a result is not finite. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.rafterCuts` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.rafterCuts(0.5, 0.75));
```

```text
{
  backing_a: 0.25068692312303453,
  backing_b: 0.522710087975713,
  side_cut_a: 1.0331130737016903,
  side_cut_b: 0.6947382761967031
}
```

- **Method:** Measures the angles between the plane normals and the hip line direction.

### `hipRoofFraming`

- **In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

- **Call:**

```ts
hipRoofFraming(length: number, width: number, pitch: number, spacing: number): readonly RafterGroup[];
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `number` | L | plan length of the roof | positive, not below width |
| `width` | `number` | L | plan width of the roof | positive |
| `pitch` | `number` | — | rise over run | positive |
| `spacing` | `number` | L | rafter spacing | positive |

- **Result:** `readonly RafterGroup[]`. Each group has `kind` (0 common, 1 hip, 2 jack), `count` and `length` (L). Common and hip groups come before the jack groups.

- **Errors:** The call throws `ArchGeomError` (`code` `invalid_input` or `not_finite`) when this happens: An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length. Read `error.input` and `error.reason`, then correct that input.

- **Single precision:** `m.f32.hipRoofFraming` takes the same arguments. It rounds the inputs to f32, calculates in f32 and widens the result to a JavaScript number.

- **Example:**

```js
console.log(m.f64.hipRoofFraming(10, 6, 0.5, 0.6));
```

```text
[
  { kind: 0, count: 14, length: 3.3541019662496847 },
  { kind: 1, count: 4, length: 4.500000000000001 },
  { kind: 2, count: 8, length: 0.6708203932499369 },
  { kind: 2, count: 8, length: 1.3416407864998738 },
  { kind: 2, count: 8, length: 2.0124611797498106 },
  { kind: 2, count: 8, length: 2.6832815729997477 }
]
```

- **Method:** Places rafters at each spacing and takes each length from the plan run and the rise.

## Uncertain inputs

Plain calls do not change. A number with a standard deviation is a `{ value, stdDev }` record. Use a record in place of a number, under the same function name and in the same argument order. Records and numbers can be mixed. A plain number is exact (standard deviation 0). Each call below is shown plain and measured side by side:

```js
import { load } from "@ricemath/arch-geom";

const m = await load();
// Plain call: a number.
console.log(m.f64.pitchAngle(1, 2));
// Output: 0.4636476090008061
// Measured call: the same name and order, with records.
const r = m.f64.pitchAngle({ value: 1, stdDev: 0.01 }, { value: 2, stdDev: 0.02 });
console.log(r.value, r.stdDev.toFixed(6), r.gradient);
// Output: 0.4636476090008061 0.005657 [ 0.4, -0.2 ]
```

The result of a function with one output has `value` (the plain result, bit for bit), `stdDev`, `gradient` (the partial derivative for each input, in the order of the arguments), `warnings` and `unavailable`. A function with several outputs gives records keyed by output name: `r.value.riser`, `r.stdDev.riser` and `r.gradient.riser`. A count (such as `risers`) is exact: its `stdDev` is 0.

**The inputs are independent.** The result variance is the sum of the squares of gradient times `stdDev` for each input. For correlated inputs, use the gradient `g` and your own covariance: the variance is the sum over `i` and `j` of `g[i] * g[j] * cov[i][j]`. This example gives the `stdDev` of the example above when `rise` and `run` have the correlation 0.5:

```js
const [gr, gn] = r.gradient;
const [sr, sn] = [0.01, 0.02];
const rho = 0.5;
const variance = (gr * sr) ** 2 + (gn * sn) ** 2 + 2 * rho * gr * gn * sr * sn;
console.log(Math.sqrt(variance).toFixed(6));
// Output: 0.004000
```

- `warnings` holds `{ kind: "near_limit", input, output }` when an interval of two standard deviations around an input leaves its range, or a seam of the formula (for example a clamp) is that close. `input` is empty for a seam. Each warning is also given to `console.warn`.
- A result that has no usable uncertainty (a jump of the formula) is `null` in `value`, `stdDev` and `gradient`, and `unavailable` maps its output name to the reason. When no output remains, the call throws an `ArchGeomError` with the code `unavailable`.
- A `stdDev` that is negative, infinite or NaN throws the code `bad_std_dev` and names the input. A nominal value outside the range throws `invalid_input`, as in a plain call.
- An object of the RiceMath `Uncertain` class is rejected, because its correlations would be lost. Pass `{ value, stdDev }` records.
- The functions without an uncertainty form (`stairCheck`, `rampCheck`, the polygon calls, `gridVolume`, `truncatedPrismVolume`, `hipRoofFraming`, `windowGridShade`) accept numbers only.

## Errors

An invalid input throws `ArchGeomError`, which extends `Error`. It has these fields:

- `status`: the full number code. It is the kind plus 256 times (argument position plus 1).
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: the text of the reason.

| Kind | code | When |
|---|---|---|
| 1 | `invalid_input` | An input is outside its range. |
| 2 | `not_finite` | An input or the result is not finite. |
| 3 | `null_pointer` | The module got a null pointer. |
| 4 | `panic` | The module had an internal error. |
| 5 | `unknown_error` | The module gave an error that the wrapper does not know. |
| 100 | `bad_call` | The wrapper rejected the call, for example an unknown name passed to `call`. |

`STATUS` holds these kinds as frozen numbers. A panic in the module traps and throws `WebAssembly.RuntimeError`, not `ArchGeomError`.
A result is never returned together with an error: read the result only when no error is thrown.

## Number types

Plain functions take JavaScript numbers (f64). The ending `F32` rounds every real
input with `Math.fround` and gives single-precision results. Counts remain numbers
and flags remain booleans. The existing `m.f32` functions keep their behavior.

The ending `Ratio` takes `bigint` integers or `{ num, den }` ratios with bigint
parts, mixed in one call. Each input part must fit a signed 64-bit integer.
Exact formulas give a reduced `{ num, den }` result with bigint parts; other
formulas round ratios once and give the plain result (a number or named fields).
A rounded form rejects an integer such as `2n ** 53n + 1n` that f64 cannot hold
exactly. A zero denominator, an out-of-range integer or f32 overflow is an error.
Use a ratio record when you intend to round a fraction.

```js
console.log(m.f64.rafterLengthF32(12, 0));
// Output: 12
console.log(m.f64.averageEndAreaVolumeRatio(10n, 16n, 20n));
// Output: { num: 260n, den: 1n }
console.log(m.f64.rafterLengthRatio(12n, { num: 0n, den: 1n }));
// Output: 12
```

<!-- BEGIN GENERATED NUMBER FORM EXCEPTIONS -->
`stairCheckRatio`, `polygonVolumeUnderPlaneRatio`, `finiteOverhangShadeRatio`, `gridVolumeRatio`, `stairDesignRatio`, `roofAreasRatio`, `hipRoofFramingRatio`, `overhangFinsShadeRatio`: no ratio form. Their current ABI packs a list, structure or array into number slots; it has no exact input layout or caller-owned exact work buffer. Their F32 forms retain the packed layout.
<!-- END GENERATED NUMBER FORM EXCEPTIONS -->
- `m.f32` rounds inputs to f32, calculates in f32 and widens the results exactly.
- Counts are numbers and flags are booleans.
- The argument limit is 16,777,216 slots.
- The module uses `libm` for transcendental math (sine, tangent and similar), so results are bit-identical on every platform.
- Lengths use one unit of your choice. Angles are in radians.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) compares results of the Rust core with an mpmath reference at 60 digits.
It covers 24 of the 32 functions, with 731 f64 and 703 f32 test rows.
The largest error is 15.01 (f64) and 17.63 (f32), both for `shadow_angles`.
For the other functions in the report, the error is at most 1.582.
The unit is `EPSILON * scale` of each row.
These values are maxima over the test rows, not bounds for every input.
Counts and flags are exact.
Check every result that a design depends on.

## Release notes

### JavaScript 0.1.1, 2026-12-10

- Install `@ricemath/arch-geom` from npm for JavaScript and TypeScript.
- Run the Rust calculations through WebAssembly in Node and browsers.
- Choose `f64` or `f32` calls with typed errors.

### Rust core 0.1.0, 2026-12-07

These calculations come from the Rust core that the module wraps.

- Find roof pitch angles, slope factors and common rafter lengths.
- Lay out straight stairs with equal step heights. Check step height, tread depth and step sum against limits you supply.
- Lay out equal ramp runs with level landings between them. Check slope and rise against limits you supply.
- Find polygon area, perimeter and balance point, or volume below a sloping plane.
- Find volumes from end and middle areas, or from cone, pyramid and sphere dimensions.
- Find hip and valley lengths above a right-angle corner, roof surface area and gable area.
- Find sun shadow angles, window shade from overhangs and fins, and required overhang reach.
- Find circular arc size from chord and rise, or from radius and angle.
- Choose `f32` or `f64` numbers and your own length unit.

Read the [full change log](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Technical notes

- The [module document](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/wasm.md) holds the module ABI, the error statuses and every function slot.
- `call(name, args)` is the lowest layer: it copies the arguments into module memory, calls the export and copies the result slots out. The named members add the packing and the result objects.
- Results and error details are copied before the next call. Use one call at a time for each instance.
- The wasm tests compare the module with the native build for the same bits, check the types and run every example on this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
