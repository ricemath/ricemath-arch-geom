# ricemath-arch-geom, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

The C library is a thin layer over the Rust core. It has 32 geometry functions in f64 (`double`) and in f32 (`float`). Each floating result has the bits of the Rust result. The header `capi/include/ricemath_archgeom.h` also works in C++ (C++11 or later).

## Install

The C library is in this repository. It is not in a package registry, so build it from a checkout. You need a Rust toolchain and a C compiler.

```sh
cargo build --release -p ricemath-arch-geom-capi
```

- Supported language versions: C99 or later, and C++11 or later.
- Platform: the steps below are for Linux with `cc`. The library also builds as a `no_std` static library for the Rust target `thumbv7em-none-eabihf` (a microcontroller).
- Include line: `#include "ricemath_archgeom.h"`, with `-I capi/include`.

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and give the loader its directory:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_arch_geom_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself (SONAME `libricemath_arch_geom_capi.so` on Linux, install name `@rpath/libricemath_arch_geom_capi.dylib` on macOS), so a program finds it through an rpath or a standard folder, not through the build folder.

For a microcontroller, first install the Rust target `thumbv7em-none-eabihf`, then build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-arch-geom-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link `target/thumbv7em-none-eabihf/release/libricemath_arch_geom_capi.a` into firmware with the target linker and its memory layout, without `-ldl -lpthread -lm`.
A firmware links only one Rust static library. On a bare target, this library supplies a panic handler that spins forever. Panics are caught only with `std`; the host build enables `std` by default.

## Quick start

All lengths use one unit of your choice. Angles are in radians.

### Get a result

```c
#include <stdio.h>
#include "ricemath_archgeom.h"

int main(void) {
    double length;
    int32_t status = rm_archgeom_rafter_length(12.0, 0.5, &length, NULL);
    if (status != RM_ARCHGEOM_OK) {
        return 1;
    }
    printf("rafter length: %.15g\n", length);
    return 0;
}
```

```text
rafter length: 13.4164078649987
```

### Show an error

`status / 256 - 1` is the position of the bad argument. `detail.field` names the input and `detail.reason` tells why it failed.

```c
#include <stdio.h>
#include "ricemath_archgeom.h"

int main(void) {
    double angle;
    rm_archgeom_error_detail detail;
    int32_t status = rm_archgeom_pitch_angle(1.0, 0.0, &angle, &detail);
    if (status != RM_ARCHGEOM_OK) {
        printf("status %d kind %s argument %d\n", (int)status,
               rm_archgeom_error_kind_name(status), (int)(status / 256 - 1));
        printf("field %s: %s\n", detail.field, detail.reason);
        return 0;
    }
    printf("angle: %.15g\n", angle);
    return 0;
}
```

```text
status 513 kind invalid_input argument 1
field run: must be finite and greater than 0
```

## Functions

A computing function is named `rm_archgeom_<function>` for `double`, or `rm_archgeom_<function>_f32` for `float`. The section names below leave out the prefix `rm_archgeom_`.
Every function returns an `int32_t` status and takes `out` and then `detail` as its last two arguments. Check the status before you read `out`.
Every example below sits inside `int main(void)` after `#include <stdio.h>` and `#include "ricemath_archgeom.h"`.
Pointer rules for all functions: the caller owns every buffer. A pointer must be aligned and valid for its full length. Input arrays must not change during the call. `out` and `detail` must not overlap each other or an input. Only `detail` may be NULL.

| Function | What it does |
|---|---|
| [`pitch_angle`](#pitch_angle) | Tells you how steep a roof is as an angle. |
| [`pitch_from_angle`](#pitch_from_angle) | Converts a roof angle to the height gained for each unit of horizontal distance. |
| [`slope_factor`](#slope_factor) | Tells you how much longer a sloping line is than its horizontal reach. |
| [`rafter_length`](#rafter_length) | Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. |
| [`roof_surface_area`](#roof_surface_area) | Finds how much sloping roof surface covers a horizontal area. |
| [`gable_end_area`](#gable_end_area) | Finds the triangular wall area below a roof with two equal slopes. |
| [`hip_valley`](#hip_valley) | Finds the length and direction of a roof join above a right-angle corner. |
| [`hip_valley_at_corner`](#hip_valley_at_corner) | Finds a roof join above a corner that need not be a right angle. |
| [`prismoidal_volume`](#prismoidal_volume) | Finds a solid's volume from slices at its two ends and middle. |
| [`average_end_area_volume`](#average_end_area_volume) | Estimates volume from the areas at two ends. |
| [`frustum_volume`](#frustum_volume) | Finds the volume of a pyramid with its tip cut off. |
| [`cone_frustum_volume`](#cone_frustum_volume) | Finds the volume of a cone with its tip cut off. |
| [`spherical_cap_volume`](#spherical_cap_volume) | Finds the volume of a rounded cap cut from a sphere. |
| [`arc_from_chord_rise`](#arc_from_chord_rise) | Finds the circle size and curved length of an arch from its width and rise. |
| [`arc_from_radius_angle`](#arc_from_radius_angle) | Finds the size of a circular arc when you know its circle radius and angle. |
| [`stair_layout`](#stair_layout) | Splits a stair height into equal steps. |
| [`stair_check`](#stair_check) | Checks a stair step against the limits you supply. |
| [`spiral_stair_layout`](#spiral_stair_layout) | Splits a turning stair into equal steps. |
| [`ramp_layout`](#ramp_layout) | Splits a ramp into equal sloping runs with level landings between them. |
| [`ramp_check`](#ramp_check) | Checks a ramp run against the slope and height limits you supply. |
| [`curved_ramp_slopes`](#curved_ramp_slopes) | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`resultant_slope`](#resultant_slope) | Combines steepness along a path with steepness across it. |
| [`polygon_props`](#polygon_props) | Finds the area, edge length and balance point of a flat shape with straight sides. |
| [`polygon_with_holes_props`](#polygon_with_holes_props) | Finds the usable area and balance point of a flat shape with openings. |
| [`polygon_volume_under_plane`](#polygon_volume_under_plane) | Finds how much space lies between a flat base shape and a sloping surface. |
| [`grid_volume`](#grid_volume) | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`truncated_prism_volume`](#truncated_prism_volume) | Finds the volume over a triangular base with a height at each corner. |
| [`shadow_angles`](#shadow_angles) | Tells you where the sun is relative to a wall. |
| [`overhang_shade`](#overhang_shade) | Finds the part of a window's height shaded by an overhang. |
| [`overhang_projection`](#overhang_projection) | Finds how far an overhang must reach to shade a chosen part of a window. |
| [`fin_shade`](#fin_shade) | Finds the part of a window's width shaded by a side fin. |
| [`finite_overhang_shade`](#finite_overhang_shade) | Finds the part of a window's area shaded by an overhang with a limited width. |
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite, StairCheck::all_ok, RampCheck::all_ok

The `all_ok` field of the check results holds the answer of the Rust methods `StairCheck::all_ok` and `RampCheck::all_ok`.

### `pitch_angle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** the C function is `rm_archgeom_pitch_angle`.

```c
int32_t rm_archgeom_pitch_angle(
    double rise,
    double run,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `double` | L | height gained | nonnegative |
| `run` | `double` | L | horizontal reach | positive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Slope angle in radians.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_pitch_angle_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_pitch_angle(6.0, 12.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.463647609000806
```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** the C function is `rm_archgeom_pitch_from_angle`.

```c
int32_t rm_archgeom_pitch_from_angle(
    double angle,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` | rad | slope above horizontal | at least 0 and less than pi/2 |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Pitch as a ratio with no unit.

- **Errors:** The function returns a nonzero status when this happens: The angle is not finite or is outside its range, or the result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_pitch_from_angle_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_pitch_from_angle(0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.54630248984379
```

- **Method:** Takes the tangent of the angle.

### `slope_factor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** the C function is `rm_archgeom_slope_factor`.

```c
int32_t rm_archgeom_slope_factor(
    double pitch,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pitch` | `double` | ratio | rise per unit run | nonnegative |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Length multiplier with no unit.

- **Errors:** The function returns a nonzero status when this happens: Pitch is not finite or is negative, or the result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_slope_factor_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_slope_factor(0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
1.11803398874989
```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** the C function is `rm_archgeom_rafter_length`.

```c
int32_t rm_archgeom_rafter_length(
    double run,
    double pitch,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `run` | `double` | L | horizontal reach | positive |
| `pitch` | `double` | ratio | roof steepness | nonnegative |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Length along the rafter (L).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the length overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_rafter_length_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_rafter_length(12.0, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
13.4164078649987
```

- **Method:** Multiplies the run by the slope factor.

### `roof_surface_area`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** the C function is `rm_archgeom_roof_surface_area`.

```c
int32_t rm_archgeom_roof_surface_area(
    double plan_area,
    double pitch,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plan_area` | `double` | L² | area seen from above | positive |
| `pitch` | `double` | ratio | roof steepness | nonnegative |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Sloping surface area (L²).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the area is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_roof_surface_area_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_roof_surface_area(100.0, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
111.803398874989
```

- **Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** the C function is `rm_archgeom_gable_end_area`.

```c
int32_t rm_archgeom_gable_end_area(
    double span,
    double pitch,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `double` | L | full width between the roof supports | positive |
| `pitch` | `double` | ratio | roof steepness | nonnegative |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Gable triangle area (L²).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the area is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_gable_end_area_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_gable_end_area(8.0, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
8
```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `hip_valley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** the C function is `rm_archgeom_hip_valley`.

```c
int32_t rm_archgeom_hip_valley(
    double rise,
    double pitch_a,
    double pitch_b,
    rm_archgeom_hip_valley_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `double` | L | height of the join | positive |
| `pitch_a` | `double` | ratio | the two roof pitches | positive |
| `pitch_b` | `double` | ratio | the two roof pitches | positive |
| `out` | `rm_archgeom_hip_valley_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_hip_valley_result`. plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

| Field | C type | Unit |
|---|---|---|
| `plan_length` | `double` | L |
| `length` | `double` | L |
| `pitch` | `double` | ratio |
| `plan_angle` | `double` | rad |
| `dihedral` | `double` | rad |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or positive, or a result is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_hip_valley_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_hip_valley_result_f32`.

- **Example:**

```c
rm_archgeom_hip_valley_result out;
int32_t status = rm_archgeom_hip_valley(6.0, 0.5, 0.75, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("plan_length %.15g\n", out.plan_length);
printf("length %.15g\n", out.length);
printf("pitch %.15g\n", out.pitch);
printf("plan_angle %.15g\n", out.plan_angle);
printf("dihedral %.15g\n", out.dihedral);
```

```text
plan_length 14.422205101856
length 15.6204993518133
pitch 0.416025147168922
plan_angle 0.982793723247329
dihedral 0.773397011098747
```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** the C function is `rm_archgeom_hip_valley_at_corner`.

```c
int32_t rm_archgeom_hip_valley_at_corner(
    double rise,
    double pitch_a,
    double pitch_b,
    double corner,
    rm_archgeom_hip_valley_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `double` | L | height of the join | positive |
| `pitch_a` | `double` | ratio | roof pitches | positive |
| `pitch_b` | `double` | ratio | roof pitches | positive |
| `corner` | `double` | rad | interior plan corner angle | greater than 0 and less than pi |
| `out` | `rm_archgeom_hip_valley_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_hip_valley_result`. plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

| Field | C type | Unit |
|---|---|---|
| `plan_length` | `double` | L |
| `length` | `double` | L |
| `pitch` | `double` | ratio |
| `plan_angle` | `double` | rad |
| `dihedral` | `double` | rad |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or a checked calculation is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_hip_valley_at_corner_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_hip_valley_result_f32`.

- **Example:**

```c
rm_archgeom_hip_valley_result out;
int32_t status = rm_archgeom_hip_valley_at_corner(6.0, 0.5, 0.75, 1.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("plan_length %.15g\n", out.plan_length);
printf("length %.15g\n", out.length);
printf("pitch %.15g\n", out.pitch);
printf("plan_angle %.15g\n", out.plan_angle);
printf("dihedral %.15g\n", out.dihedral);
```

```text
plan_length 14.922997604224
length 16.0840249159119
pitch 0.402063992712943
plan_angle 0.934207098009446
dihedral 0.800203141997053
```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `prismoidal_volume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** the C function is `rm_archgeom_prismoidal_volume`.

```c
int32_t rm_archgeom_prismoidal_volume(
    double a1,
    double am,
    double a2,
    double length,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `double` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `am` | `double` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `a2` | `double` | L² | first-end | middle and second-end cross-section areas, nonnegative |
| `length` | `double` | L | distance between ends | positive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Volume (L³), exact for a prismoid.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_prismoidal_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_prismoidal_volume(10.0, 12.0, 14.0, 6.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
72
```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** the C function is `rm_archgeom_average_end_area_volume`.

```c
int32_t rm_archgeom_average_end_area_volume(
    double a1,
    double a2,
    double length,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `double` | L² | end cross-section areas | nonnegative |
| `a2` | `double` | L² | end cross-section areas | nonnegative |
| `length` | `double` | L | distance between ends | positive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_average_end_area_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_average_end_area_volume(10.0, 14.0, 6.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
72
```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** the C function is `rm_archgeom_frustum_volume`.

```c
int32_t rm_archgeom_frustum_volume(
    double a1,
    double a2,
    double height,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `double` | L² | areas of the similar parallel ends | nonnegative |
| `a2` | `double` | L² | areas of the similar parallel ends | nonnegative |
| `height` | `double` | L | perpendicular distance between ends | positive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Volume (L³).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_frustum_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_frustum_volume(4.0, 9.0, 3.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
19
```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** the C function is `rm_archgeom_cone_frustum_volume`.

```c
int32_t rm_archgeom_cone_frustum_volume(
    double r1,
    double r2,
    double height,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `double` | L | end radii | nonnegative |
| `r2` | `double` | L | end radii | nonnegative |
| `height` | `double` | L | perpendicular distance between ends | positive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Volume (L³).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_cone_frustum_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_cone_frustum_volume(1.0, 2.0, 3.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
21.9911485751286
```

- **Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** the C function is `rm_archgeom_spherical_cap_volume`.

```c
int32_t rm_archgeom_spherical_cap_volume(
    double radius,
    double height,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `double` | L | sphere radius | positive |
| `height` | `double` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Volume (L³); zero height gives zero volume.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_spherical_cap_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_spherical_cap_volume(2.0, 1.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
5.23598775598299
```

- **Method:** Uses the spherical-cap formula.

### `arc_from_chord_rise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** the C function is `rm_archgeom_arc_from_chord_rise`.

```c
int32_t rm_archgeom_arc_from_chord_rise(
    double chord,
    double rise,
    rm_archgeom_arc_segment *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `chord` | `double` | L | straight distance between arc ends | positive |
| `rise` | `double` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |
| `out` | `rm_archgeom_arc_segment *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_arc_segment`. radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

| Field | C type | Unit |
|---|---|---|
| `radius` | `double` | L |
| `angle` | `double` | rad |
| `chord` | `double` | L |
| `rise` | `double` | L |
| `arc_length` | `double` | L |
| `area` | `double` | L² |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or positive, or a result is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_arc_from_chord_rise_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_arc_segment_f32`.

- **Example:**

```c
rm_archgeom_arc_segment out;
int32_t status = rm_archgeom_arc_from_chord_rise(10.0, 2.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("radius %.15g\n", out.radius);
printf("angle %.15g\n", out.angle);
printf("chord %.15g\n", out.chord);
printf("rise %.15g\n", out.rise);
printf("arc_length %.15g\n", out.arc_length);
printf("area %.15g\n", out.area);
```

```text
radius 7.25
angle 1.52202550844946
chord 10
rise 2
arc_length 11.0346849362586
area 13.7507328939374
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** the C function is `rm_archgeom_arc_from_radius_angle`.

```c
int32_t rm_archgeom_arc_from_radius_angle(
    double radius,
    double angle,
    rm_archgeom_arc_segment *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `double` | L | circle radius | positive |
| `angle` | `double` | rad | central angle | greater than 0 and less than TAU |
| `out` | `rm_archgeom_arc_segment *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_arc_segment`. radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

| Field | C type | Unit |
|---|---|---|
| `radius` | `double` | L |
| `angle` | `double` | rad |
| `chord` | `double` | L |
| `rise` | `double` | L |
| `arc_length` | `double` | L |
| `area` | `double` | L² |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or a result is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_arc_from_radius_angle_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_arc_segment_f32`.

- **Example:**

```c
rm_archgeom_arc_segment out;
int32_t status = rm_archgeom_arc_from_radius_angle(5.0, 1.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("radius %.15g\n", out.radius);
printf("angle %.15g\n", out.angle);
printf("chord %.15g\n", out.chord);
printf("rise %.15g\n", out.rise);
printf("arc_length %.15g\n", out.arc_length);
printf("area %.15g\n", out.area);
```

```text
radius 5
angle 1
chord 4.79425538604203
rise 0.612087190548136
arc_length 5
area 1.98161268990129
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `stair_layout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** the C function is `rm_archgeom_stair_layout`.

```c
int32_t rm_archgeom_stair_layout(
    double total_rise,
    double max_riser,
    double tread,
    rm_archgeom_stair_layout_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `double` | L | floor-to-floor height | positive |
| `max_riser` | `double` | L | your largest permitted step height | positive |
| `tread` | `double` | L | depth of each tread | positive |
| `out` | `rm_archgeom_stair_layout_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_stair_layout_result`. riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

| Field | C type | Unit |
|---|---|---|
| `risers` | `uint32_t` | count |
| `riser` | `double` | L |
| `treads` | `uint32_t` | count |
| `total_run` | `double` | L |
| `angle` | `double` | rad |
| `nosing_line` | `double` | L |
| `step_sum` | `double` | L |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_stair_layout_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_stair_layout_result_f32`.

- **Example:**

```c
rm_archgeom_stair_layout_result out;
int32_t status = rm_archgeom_stair_layout(3.0, 0.25, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("risers %u\n", (unsigned)out.risers);
printf("riser %.15g\n", out.riser);
printf("treads %u\n", (unsigned)out.treads);
printf("total_run %.15g\n", out.total_run);
printf("angle %.15g\n", out.angle);
printf("nosing_line %.15g\n", out.nosing_line);
printf("step_sum %.15g\n", out.step_sum);
```

```text
risers 12
riser 0.25
treads 11
total_run 5.5
angle 0.463647609000806
nosing_line 6.14918693812442
step_sum 1
```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stair_check`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** the C function is `rm_archgeom_stair_check`.

```c
int32_t rm_archgeom_stair_check(
    double riser,
    double tread,
    const rm_archgeom_stair_limits *limits,
    rm_archgeom_stair_check_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `riser` | `double` | L | step height | positive |
| `tread` | `double` | L | step depth | positive |
| `limits` | `const rm_archgeom_stair_limits *` | L | pointer to `rm_archgeom_stair_limits`: `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min`, `step_sum_max` | all nonnegative; each minimum at most its maximum |
| `out` | `rm_archgeom_stair_check_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_stair_check_result`. It has `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

| Field | C type | Unit |
|---|---|---|
| `riser_ok` | `int32_t` | flag |
| `tread_ok` | `int32_t` | flag |
| `step_sum_ok` | `int32_t` | flag |
| `all_ok` | `int32_t` | flag |

- **Errors:** The function returns a nonzero status when this happens: An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged. An error in a limit names the C argument `limits` (position 2); `detail->field` keeps the limit name.

- **Single precision:** `rm_archgeom_stair_check_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
const rm_archgeom_stair_limits limits = {0.1, 0.25, 0.25, 0.35, 0.5, 0.9};
rm_archgeom_stair_check_result out;
int32_t status = rm_archgeom_stair_check(0.2, 0.3, &limits, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("riser_ok %d\n", (int)out.riser_ok);
printf("tread_ok %d\n", (int)out.tread_ok);
printf("step_sum_ok %d\n", (int)out.step_sum_ok);
printf("all_ok %d\n", (int)out.all_ok);
```

```text
riser_ok 1
tread_ok 1
step_sum_ok 1
all_ok 1
```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `spiral_stair_layout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** the C function is `rm_archgeom_spiral_stair_layout`.

```c
int32_t rm_archgeom_spiral_stair_layout(
    double total_rise,
    double max_riser,
    double turn,
    double walkline_radius,
    rm_archgeom_spiral_stair_layout_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `double` | L | total height | positive |
| `max_riser` | `double` | L | largest step height | positive |
| `turn` | `double` | rad | total rotation | positive with no upper bound |
| `walkline_radius` | `double` | L | distance from the centre to the walking path | positive |
| `out` | `rm_archgeom_spiral_stair_layout_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_spiral_stair_layout_result`. riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

| Field | C type | Unit |
|---|---|---|
| `risers` | `uint32_t` | count |
| `riser` | `double` | L |
| `treads` | `uint32_t` | count |
| `tread_angle` | `double` | rad |
| `walkline_tread` | `double` | L |
| `walkline_angle` | `double` | rad |
| `rise_per_turn` | `double` | L |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_spiral_stair_layout_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_spiral_stair_layout_result_f32`.

- **Example:**

```c
rm_archgeom_spiral_stair_layout_result out;
int32_t status = rm_archgeom_spiral_stair_layout(3.0, 0.2, 6.0, 1.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("risers %u\n", (unsigned)out.risers);
printf("riser %.15g\n", out.riser);
printf("treads %u\n", (unsigned)out.treads);
printf("tread_angle %.15g\n", out.tread_angle);
printf("walkline_tread %.15g\n", out.walkline_tread);
printf("walkline_angle %.15g\n", out.walkline_angle);
printf("rise_per_turn %.15g\n", out.rise_per_turn);
```

```text
risers 15
riser 0.2
treads 14
tread_angle 0.428571428571429
walkline_tread 0.428571428571429
walkline_angle 0.436627159813541
rise_per_turn 2.93215314335047
```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `ramp_layout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** the C function is `rm_archgeom_ramp_layout`.

```c
int32_t rm_archgeom_ramp_layout(
    double total_rise,
    double max_slope,
    double max_run_rise,
    double landing,
    rm_archgeom_ramp_layout_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `double` | L | total height | positive |
| `max_slope` | `double` | ratio | your largest slope | positive |
| `max_run_rise` | `double` | L | your largest height gain per run | positive |
| `landing` | `double` | L | length of each intermediate landing | nonnegative |
| `out` | `rm_archgeom_ramp_layout_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_ramp_layout_result`. run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

| Field | C type | Unit |
|---|---|---|
| `runs` | `uint32_t` | count |
| `run_rise` | `double` | L |
| `run_length` | `double` | L |
| `slope_length` | `double` | L |
| `total_length` | `double` | L |
| `angle` | `double` | rad |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_ramp_layout_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_ramp_layout_result_f32`.

- **Example:**

```c
rm_archgeom_ramp_layout_result out;
int32_t status = rm_archgeom_ramp_layout(1.2, 0.08, 0.7, 1.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("runs %u\n", (unsigned)out.runs);
printf("run_rise %.15g\n", out.run_rise);
printf("run_length %.15g\n", out.run_length);
printf("slope_length %.15g\n", out.slope_length);
printf("total_length %.15g\n", out.total_length);
printf("angle %.15g\n", out.angle);
```

```text
runs 2
run_rise 0.6
run_length 7.5
slope_length 7.52396172239067
total_length 16.5
angle 0.0798299857122373
```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** the C function is `rm_archgeom_ramp_check`.

```c
int32_t rm_archgeom_ramp_check(
    double rise,
    double run,
    double max_slope,
    double max_run_rise,
    rm_archgeom_ramp_check_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `double` | L | run height gain | positive |
| `run` | `double` | L | horizontal distance | positive |
| `max_slope` | `double` | ratio | your largest slope | positive |
| `max_run_rise` | `double` | L | your largest run height gain | positive |
| `out` | `rm_archgeom_ramp_check_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_ramp_check_result`. It has `slope_ok` and `rise_ok` flags. A value on a limit passes.

| Field | C type | Unit |
|---|---|---|
| `slope_ok` | `int32_t` | flag |
| `rise_ok` | `int32_t` | flag |
| `all_ok` | `int32_t` | flag |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or positive. A failed comparison returns a false flag, not an error. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_ramp_check_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
rm_archgeom_ramp_check_result out;
int32_t status = rm_archgeom_ramp_check(0.5, 6.0, 0.1, 0.7, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("slope_ok %d\n", (int)out.slope_ok);
printf("rise_ok %d\n", (int)out.rise_ok);
printf("all_ok %d\n", (int)out.all_ok);
```

```text
slope_ok 1
rise_ok 1
all_ok 1
```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `curved_ramp_slopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** the C function is `rm_archgeom_curved_ramp_slopes`.

```c
int32_t rm_archgeom_curved_ramp_slopes(
    double rise,
    double turn,
    double centre_radius,
    double width,
    rm_archgeom_curved_ramp_slopes_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `double` | L | height gain | positive |
| `turn` | `double` | rad | rotation along the ramp | positive with no upper bound |
| `centre_radius` | `double` | L | radius of the centre path | positive |
| `width` | `double` | L | ramp width | positive and less than twice the centre radius |
| `out` | `rm_archgeom_curved_ramp_slopes_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_curved_ramp_slopes_result`. `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

| Field | C type | Unit |
|---|---|---|
| `inner` | `double` | ratio |
| `centre` | `double` | ratio |
| `outer` | `double` | ratio |
| `centre_length` | `double` | L |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or a result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_curved_ramp_slopes_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_curved_ramp_slopes_result_f32`.

- **Example:**

```c
rm_archgeom_curved_ramp_slopes_result out;
int32_t status = rm_archgeom_curved_ramp_slopes(1.0, 3.0, 4.0, 1.2, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("inner %.15g\n", out.inner);
printf("centre %.15g\n", out.centre);
printf("outer %.15g\n", out.outer);
printf("centre_length %.15g\n", out.centre_length);
```

```text
inner 0.0980392156862745
centre 0.0833333333333333
outer 0.072463768115942
centre_length 12.0415945787923
```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** the C function is `rm_archgeom_resultant_slope`.

```c
int32_t rm_archgeom_resultant_slope(
    double running,
    double cross,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `running` | `double` | ratio | slope along the path | none beyond finite |
| `cross` | `double` | ratio | slope across it; both finite | with either sign allowed |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Nonnegative combined slope (ratio, no unit).

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or the result overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_resultant_slope_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_resultant_slope(0.05, 0.03, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.058309518948453
```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygon_props`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** the C function is `rm_archgeom_polygon_props`.

```c
int32_t rm_archgeom_polygon_props(
    const double *vertices,
    size_t vertices_len,
    rm_archgeom_polygon_props_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `const double *` | L | x,y pairs in one array | at least three finite points in boundary order, with nonzero area; either direction; edges must not cross (not checked) |
| `vertices_len` | `size_t` | count | number of vertices (not numbers, not bytes) | at least 3 |
| `out` | `rm_archgeom_polygon_props_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_polygon_props_result`. positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

| Field | C type | Unit |
|---|---|---|
| `area` | `double` | L² |
| `signed_area` | `double` | L² |
| `perimeter` | `double` | L |
| `cx` | `double` | L |
| `cy` | `double` | L |

- **Errors:** The function returns a nonzero status when this happens: There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_polygon_props_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_polygon_props_result_f32`.

- **Example:**

```c
const double vertices[8] = {0.0, 0.0, 4.0, 0.0, 4.0, 3.0, 0.0, 3.0};
rm_archgeom_polygon_props_result out;
int32_t status = rm_archgeom_polygon_props(vertices, 4, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("area %.15g\n", out.area);
printf("signed_area %.15g\n", out.signed_area);
printf("perimeter %.15g\n", out.perimeter);
printf("cx %.15g\n", out.cx);
printf("cy %.15g\n", out.cy);
```

```text
area 12
signed_area 12
perimeter 14
cx 2
cy 1.5
```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_with_holes_props`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** the C function is `rm_archgeom_polygon_with_holes_props`.

```c
int32_t rm_archgeom_polygon_with_holes_props(
    const double *outer,
    size_t outer_len,
    const double *const *holes,
    const size_t *hole_lens,
    size_t hole_count,
    rm_archgeom_polygon_props_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `outer` | `const double *` | L | x,y pairs of the outer boundary | at least three finite points in boundary order, with nonzero area; either direction; edges must not cross (not checked) |
| `outer_len` | `size_t` | count | number of outer vertices | at least 3 |
| `holes` | `const double *const *` | L | array of pointers, one for each hole boundary (x,y pairs) | may be NULL only when `hole_count` is 0 |
| `hole_lens` | `const size_t *` | count | number of vertices of each hole | may be NULL only when `hole_count` is 0 |
| `hole_count` | `size_t` | count | number of holes | at most 64 |
| `out` | `rm_archgeom_polygon_props_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_polygon_props_result`. net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

| Field | C type | Unit |
|---|---|---|
| `area` | `double` | L² |
| `signed_area` | `double` | L² |
| `perimeter` | `double` | L |
| `cx` | `double` | L |
| `cy` | `double` | L |

- **Errors:** The function returns a nonzero status when this happens: A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_polygon_with_holes_props_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_polygon_props_result_f32`.

- **Example:**

```c
const double outer[8] = {0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0};
const double hole[8] = {2.0, 2.0, 4.0, 2.0, 4.0, 4.0, 2.0, 4.0};
const double *const holes[1] = {hole};
const size_t hole_lens[1] = {4};
rm_archgeom_polygon_props_result out;
int32_t status = rm_archgeom_polygon_with_holes_props(outer, 4, holes, hole_lens, 1, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("area %.15g\n", out.area);
printf("signed_area %.15g\n", out.signed_area);
printf("perimeter %.15g\n", out.perimeter);
printf("cx %.15g\n", out.cx);
printf("cy %.15g\n", out.cy);
```

```text
area 96
signed_area 96
perimeter 48
cx 5.08333333333333
cy 5.08333333333333
```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `polygon_volume_under_plane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** the C function is `rm_archgeom_polygon_volume_under_plane`.

```c
int32_t rm_archgeom_polygon_volume_under_plane(
    const double *vertices,
    size_t vertices_len,
    double z0,
    double gx,
    double gy,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `const double *` | L | x,y pairs in one array | at least three finite points in boundary order, with nonzero area; either direction; edges must not cross (not checked) |
| `vertices_len` | `size_t` | count | number of vertices (not numbers, not bytes) | at least 3 |
| `z0` | `double` | L | surface height at the coordinate origin | none beyond finite |
| `gx` | `double` | ratio | height changes per unit x and y distance; these three values must be finite and may have either sign | none beyond finite |
| `gy` | `double` | ratio | height changes per unit x and y distance; these three values must be finite and may have either sign | none beyond finite |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Signed volume (L³).

- **Errors:** The function returns a nonzero status when this happens: The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_polygon_volume_under_plane_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
const double vertices[8] = {0.0, 0.0, 2.0, 0.0, 2.0, 2.0, 0.0, 2.0};
double out;
int32_t status = rm_archgeom_polygon_volume_under_plane(vertices, 4, 1.0, 0.0, 0.1, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
4.4
```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `grid_volume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** the C function is `rm_archgeom_grid_volume`.

```c
int32_t rm_archgeom_grid_volume(
    const double *heights,
    size_t heights_len,
    size_t columns,
    double dx,
    double dy,
    double datum,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `heights` | `const double *` | L | heights row by row (row-major) | finite; a whole number of rows, at least 2 rows |
| `heights_len` | `size_t` | count | number of heights | a multiple of `columns`, at least 2 rows |
| `columns` | `size_t` | count | number of heights in each row | at least 2; heights hold a whole number of rows, at least 2 rows |
| `dx` | `double` | L | positive column and row spacing | none beyond finite |
| `dy` | `double` | L | positive column and row spacing | none beyond finite |
| `datum` | `double` | L | finite reference height of either sign | none beyond finite |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Signed volume (L³).

- **Errors:** The function returns a nonzero status when this happens: Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_grid_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
const double heights[6] = {1.0, 2.0, 3.0, 2.0, 3.0, 4.0};
double out;
int32_t status = rm_archgeom_grid_volume(heights, 6, 3, 1.0, 1.0, 0.0, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
5
```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** the C function is `rm_archgeom_truncated_prism_volume`.

```c
int32_t rm_archgeom_truncated_prism_volume(
    const double *vertices,
    const double *heights,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `const double *` | L | three x,y corner pairs: x1, y1, x2, y2, x3, y3 | exactly 6 finite numbers; the triangle must have nonzero area |
| `heights` | `const double *` | L | heights at the three corners | exactly 3 finite numbers, either sign |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Signed volume (L³).

- **Errors:** The function returns a nonzero status when this happens: A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_truncated_prism_volume_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
const double vertices[6] = {0.0, 0.0, 4.0, 0.0, 0.0, 3.0};
const double heights[3] = {1.0, 2.0, 3.0};
double out;
int32_t status = rm_archgeom_truncated_prism_volume(vertices, heights, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
12
```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `shadow_angles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** the C function is `rm_archgeom_shadow_angles`.

```c
int32_t rm_archgeom_shadow_angles(
    double altitude,
    double azimuth,
    double wall_azimuth,
    rm_archgeom_shadow_angles_result *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `double` | rad | sun angle above the horizon | from -pi/2 through pi/2 |
| `azimuth` | `double` | rad | sun direction | from -TAU through TAU |
| `wall_azimuth` | `double` | rad | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |
| `out` | `rm_archgeom_shadow_angles_result *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. Written to `out` as `rm_archgeom_shadow_angles_result`. horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

| Field | C type | Unit |
|---|---|---|
| `horizontal` | `double` | rad |
| `vertical` | `double` | rad |
| `facing` | `int32_t` | flag |

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or a result is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_shadow_angles_f32` takes the same arguments with `float` in place of `double` and the types `rm_archgeom_shadow_angles_result_f32`.

- **Example:**

```c
rm_archgeom_shadow_angles_result out;
int32_t status = rm_archgeom_shadow_angles(0.6, 1.0, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("horizontal %.15g\n", out.horizontal);
printf("vertical %.15g\n", out.vertical);
printf("facing %d\n", (int)out.facing);
```

```text
horizontal 0.5
vertical 0.662158729035234
facing 1
```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** the C function is `rm_archgeom_overhang_shade`.

```c
int32_t rm_archgeom_overhang_shade(
    double projection,
    double gap,
    double height,
    double vertical_angle,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `double` | L | reach out from the wall | positive |
| `gap` | `double` | L | vertical distance above the window | nonnegative |
| `height` | `double` | L | window height | positive |
| `vertical_angle` | `double` | rad | vertical shadow angle | at least 0 and less than pi/2 |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Shaded height fraction, from 0 through 1, with no unit.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_overhang_shade_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_overhang_shade(0.5, 0.2, 2.0, 0.8, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.157409639262591
```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** the C function is `rm_archgeom_overhang_projection`.

```c
int32_t rm_archgeom_overhang_projection(
    double gap,
    double height,
    double vertical_angle,
    double fraction,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gap` | `double` | L | vertical distance above the window | nonnegative |
| `height` | `double` | L | window height | positive |
| `vertical_angle` | `double` | rad | vertical shadow angle | greater than 0 and less than pi/2 |
| `fraction` | `double` | ratio | wanted shaded height fraction | from 0 through 1, inclusive |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range, or the projection is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_overhang_projection_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_overhang_projection(0.2, 2.0, 0.8, 0.5, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
1.16545752078057
```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** the C function is `rm_archgeom_fin_shade`.

```c
int32_t rm_archgeom_fin_shade(
    double projection,
    double gap,
    double width,
    double horizontal_angle,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `double` | L | reach out from the wall | positive |
| `gap` | `double` | L | horizontal distance beside the window | nonnegative |
| `width` | `double` | L | window width | positive |
| `horizontal_angle` | `double` | rad | horizontal shadow angle | greater than -pi/2 and less than pi/2 |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Shaded width fraction, from 0 through 1, with no unit.

- **Errors:** The function returns a nonzero status when this happens: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged.

- **Single precision:** `rm_archgeom_fin_shade_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
double out;
int32_t status = rm_archgeom_fin_shade(0.3, 0.1, 1.5, 0.7, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.101791009425949
```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finite_overhang_shade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** the C function is `rm_archgeom_finite_overhang_shade`.

```c
int32_t rm_archgeom_finite_overhang_shade(
    const rm_archgeom_finite_overhang *overhang,
    double width,
    double height,
    double vertical_angle,
    double horizontal_angle,
    double *out,
    rm_archgeom_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `overhang` | `const rm_archgeom_finite_overhang *` | L | pointer to `rm_archgeom_finite_overhang`: `projection`, `gap`, `left`, `right` | projection positive; gap, left, right nonnegative |
| `width` | `double` | L | window width | positive |
| `height` | `double` | L | window height | positive |
| `vertical_angle` | `double` | rad | vertical shadow angle | at least 0 and less than pi/2 |
| `horizontal_angle` | `double` | rad | horizontal shadow angle; positive uses the right extension, negative the left | greater than -pi/2 and less than pi/2 |
| `out` | `double *` |  | where the result is written; owned by the caller; written only on success | must not be NULL; aligned; must not overlap an input |
| `detail` | `rm_archgeom_error_detail *` |  | where the error detail is written; owned by the caller; written on every outcome | may be NULL; one struct for each call in progress |

- **Result:** The return value is an `int32_t` status: 0 (`RM_ARCHGEOM_OK`) on success. A `double` written to `out`. Shaded window area fraction, from 0 through 1, with no unit.

- **Errors:** The function returns a nonzero status when this happens: An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. Divide the status by 256 and subtract 1 to find the position of the bad argument. Read `detail->field` and `detail->reason`, then correct that input. A NULL pointer that must not be NULL gives kind 3 (`RM_ARCHGEOM_NULL_POINTER`); `out` stays unchanged. An error in a field of the overhang struct names the C argument `overhang` (position 0); `detail->field` keeps the field name.

- **Single precision:** `rm_archgeom_finite_overhang_shade_f32` takes the same arguments with `float` in place of `double`.

- **Example:**

```c
const rm_archgeom_finite_overhang overhang = {0.5, 0.2, 0.3, 0.3};
double out;
int32_t status = rm_archgeom_finite_overhang_shade(&overhang, 2.0, 1.5, 0.8, 0.7, &out, NULL);
if (status != RM_ARCHGEOM_OK) { return 1; }
printf("%.15g\n", out);
```

```text
0.206889472670783
```

- **Method:** Integrates the clipped shadow height across the window width.

## Errors

Success is 0. An error is `kind + 256 * (position + 1)`, where `position` is the zero-based place of the argument in the C parameter list, counting lengths and outputs. When no argument applies, the code is the kind alone.

| Kind | Macro (prefix `RM_ARCHGEOM_`) | Name | Meaning |
|---|---|---|---|
| 0 | `OK` | `ok` | success |
| 1 | `INVALID_INPUT` | `invalid_input` | an input check failed |
| 2 | `NOT_FINITE` | `not_finite` | a result is not finite |
| 3 | `NULL_POINTER` | `null_pointer` | a required pointer is NULL |
| 4 | `PANIC` | `panic` | an internal panic was caught (only with std) |
| 5 | `UNKNOWN_ERROR` | `unknown_error` | an error that the library does not know |

- `rm_archgeom_error_kind(code)` returns the kind (`code & 255`).
- `rm_archgeom_error_kind_name(code)` returns a static, null-terminated name, or `unknown`. Do not free or change it.
- `rm_archgeom_version()` returns the core version as a static, null-terminated string.
- The first NULL pointer in argument order wins, even when an earlier number is invalid.
- An output is written only on success. On an error it stays unchanged.

Every computing function takes a caller-owned `rm_archgeom_error_detail *detail` last. NULL is allowed. The library writes the whole struct on every outcome and sets all fields to zero on success. No error state stays between calls, so each call in progress needs its own struct.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | the full return code |
| `set` | `uint32_t` | bits that tell which numeric fields hold a value |
| `expected`, `found`, `index` | `uint64_t` | numeric detail; valid when the `set` bit is on |
| `expected_value`, `found_value` | `double` | numeric detail; valid when the `set` bit is on |
| `field` | `char[32]` | the name of the failed input, null-terminated UTF-8 |
| `reason` | `char[128]` | the reason, null-terminated UTF-8 |

The `set` bits are `RM_ARCHGEOM_DETAIL_EXPECTED` (1), `_FOUND` (2), `_INDEX` (4), `_EXPECTED_VALUE` (8) and `_FOUND_VALUE` (16). Today no error sets a number, so `set` is 0. A caught panic has an empty `field` and the reason `the library had an internal error`.

## Number types

- Floating inputs and results are `double` (f64) or `float` (f32). The `_f32` functions and the `_f32` structs use `float`.
- Counts are `uint32_t`, with at most 2^24 layout steps. Array lengths are `size_t`.
- Flags are `int32_t`, exactly 0 or 1.
- Result structs and the limit structs have an `_f32` variant. The two check-result structs hold only flags, so they serve both precisions.
- Use the header types directly so that the compiler gives the C alignment and padding.
- Lengths use one caller-chosen unit `L`, areas `L²`, volumes `L³`, angles radians (`rad`). Pitches and slopes are rise divided by run, with no unit.

### The f32, ratio and int64_t forms

Some functions have more forms than the plain one. The name shows the form:

- `rm_archgeom_NAME_f32` takes and gives `float`.
- `rm_archgeom_NAME_ratio` takes a `rm_ratio` (`struct { int64_t num; int64_t den; }`) for each real input. A denominator of 0 is an invalid input.
- `rm_archgeom_NAME_i64` takes an `int64_t` for each real input. It is needed because C changes an `int64_t` to `double` with no message, also above 2^53, where `double` rounds. Here a value above 2^53 is an error, and it is never rounded. An `int32_t` goes into this form with no loss.

A result that is a rounded number is a `double`. A result that is exact (a sum, a product or a quotient of the inputs) is a `rm_ratio`; when it does not fit in two `int64_t`, the call gives an error. The functions do not allocate.

Example (`capi/examples/number_forms.c`), with its output:

```c
code = rm_archgeom_pitch_angle_f32(6.0f, 12.0f, &narrow, NULL);
code = rm_archgeom_pitch_angle_ratio((rm_ratio){6, 1}, (rm_ratio){12, 1}, &angle, NULL);
code = rm_archgeom_average_end_area_volume_ratio(ten, sixteen, twenty, &volume, NULL);
code = rm_archgeom_average_end_area_volume_i64(10, 16, 20, &volume, NULL);
code = rm_archgeom_slope_factor_i64(9007199254740993, &rounded, NULL);
code = rm_archgeom_slope_factor_ratio((rm_ratio){1, 0}, &rounded, NULL);
```

```text
f32: code 0, angle 0.463648
ratio: code 0, angle 0.463648
ratio, exact: code 0, volume 260/1
i64, exact: code 0, volume 260/1
i64, 2^53 + 1: kind 1
ratio, denominator 0: kind 1
ratio, 1/2: code 0, factor 1.118034
```

The functions that have no `_ratio` or `_i64` form are the ones with a list, a structure or an array as input or output (vertex lists, ring lists, result structures, groups, grids and buffers): a form for them would need an allocation by the library or a structure of ratios, so these forms are not in this release. The list `docs/number-forms.tsv` names the forms of each function; the test `capi/tests/number_forms/main.rs` fails when a form of the list is missing.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) compares results of the Rust core with an mpmath reference at 60 digits.
It covers 24 of the 32 functions, with 731 f64 and 703 f32 test rows.
The largest error is 15.01 (f64) and 17.63 (f32), both for `shadow_angles`.
For the other functions in the report, the error is at most 1.582.
The unit is `EPSILON * scale` of each row.
These values are maxima over the test rows, not bounds for every input.
Counts and flags are exact.
Check every result that a design depends on.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-arch-geom/releases).
A tag that starts with `v` or `c-v` makes the workflow build and attach them.

The normal archive name is `ricemath-arch-geom-capi-<version>-<target>.tar.gz`.
An archive for a fixed processor level has the level at the end: `ricemath-arch-geom-capi-<version>-<target>-<level>.tar.gz`.
On Windows, the name ends in `.zip`.

Use the normal (baseline) archive unless you have a reason to pick another. It runs on every processor of its target.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-arch-geom-capi-<version>-x86_64-unknown-linux-gnu` | Linux, x86-64 | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-x86_64-apple-darwin` | macOS, Intel | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-aarch64-apple-darwin` | macOS, Apple silicon | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-x86_64-pc-windows-msvc` | Windows, x86-64 | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-aarch64-pc-windows-msvc` | Windows, ARM64 | baseline | Normal and recommended |
| `ricemath-arch-geom-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-arch-geom-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64 | x86-64-v4 | Processors with AVX-512 |
| `ricemath-arch-geom-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-arch-geom-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64 | x86-64-v4 | Processors with AVX-512 |

The level builds use `-C target-feature=-fma`, so that no fused multiply-add changes a result bit.
Each one gives the same bits as the baseline build.
A level archive is replayed against the baseline results before release.
When the build runner has no x86-64-v4, the release text says `<target> <level>: built and not run`.

A program stops on a processor below the level of its archive.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3 (supported, searched)` or `x86-64-v4 (supported, searched)` for each level that the processor has.

Each archive holds the C99 header, the shared library, the static library and the license files.

Each release has a `SHA256SUMS.txt` file.
Download it with the archives.
Then run `sha256sum -c SHA256SUMS.txt`.

## Release notes

### Rust 0.1.1, 2026-12-08

- The C interface provides calls in both number types and caller-owned error details.
- The C library is in this repository only. It is not in a package registry. Build it from a checkout with the steps above.

### Rust 0.1.0, 2026-12-07

These calculations come from the Rust core that the library wraps.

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

## Stair openings, framing and window grids

| Plain call | Inputs and units | Result |
|---|---|---|
| `int32_t rm_archgeom_winder_tread(double angle, double inner_distance, double stair_width, double walkline_distance, rm_archgeom_winder_tread_result *out, rm_archgeom_error_detail *detail);` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. | narrow_width, walkline_width and wide_width are L; area is L². Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_flight_clear_height(double total_rise, double total_run, double opening_start, double opening_height, rm_archgeom_flight_clearance_result *out, rm_archgeom_error_detail *detail);` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_winder_clear_height(double turn, double winder_rise, double opening_angle, double opening_height, double *out, rm_archgeom_error_detail *detail);` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. | Vertical clear height in L. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_headroom_opening_start(double total_rise, double total_run, double opening_height, double min_clear, double *out, rm_archgeom_error_detail *detail);` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. | Distance from the first riser in L; it can exceed total_run. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_stair_landings(double total_rise, double max_riser, double max_flight_rise, double tread_depth, double landing_depth, rm_archgeom_landing_layout_result *out, rm_archgeom_error_detail *detail);` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_rafter_cuts(double pitch_a, double pitch_b, rm_archgeom_rafter_cuts_result *out, rm_archgeom_error_detail *detail);` | pitch_a and pitch_b are positive rise/run ratios. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_hip_roof_framing(double length, double width, double pitch, double spacing, rm_archgeom_rafter_group *groups, size_t out_len, size_t *written, rm_archgeom_error_detail *detail);` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_overhang_fins_shade(const rm_archgeom_finite_overhang *overhang, double fin_projection, double width, double height, double vertical_angle, double horizontal_angle, double *out, rm_archgeom_error_detail *detail);` | overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. | Shaded fraction in [0, 1], including overlap only once. Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |
| `int32_t rm_archgeom_window_grid_shade(const rm_archgeom_finite_overhang *overhang, double fin_projection, const rm_archgeom_window_grid *grid, double vertical_angle, double horizontal_angle, double *cells, size_t out_len, double *out, rm_archgeom_error_detail *detail);` | overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. | cells is the caller array of shaded areas in row-major order, in L². The separate out value is their sum in L². Use caller buffers for framing groups and row-major grid cells. The grid total is a separate output. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. C and Fortran calls also report null pointers and short buffers. The single precision forms take the same inputs and return the same fields.


The following example runs all nine calls.

```c
#include "ricemath_archgeom.h"
#include <stdio.h>
int main(void) {
    rm_archgeom_error_detail detail = {0};
    rm_archgeom_winder_tread_result w;
    rm_archgeom_flight_clearance_result h;
    rm_archgeom_landing_layout_result l;
    rm_archgeom_rafter_cuts_result r;
    rm_archgeom_rafter_group groups[1024]; size_t written = 0;
    rm_archgeom_finite_overhang plate = {1,0,0,0};
    rm_archgeom_window_grid grid = {2,3,0.2,0.2,2,1};
    double value = 0; double cells[2];
    if (rm_archgeom_winder_tread(1,1,3,1.5,&w,&detail)) { return 1; }
    printf("winder_tread narrow_width: %.12g\n", w.narrow_width);
    if (rm_archgeom_flight_clear_height(3,4,2,5,&h,&detail)) { return 1; }
    printf("flight_clear_height vertical: %.12g\n", h.vertical);
    if (rm_archgeom_winder_clear_height(2,3,1,5,&value,&detail)) { return 1; }
    printf("winder_clear_height: %.12g\n", value);
    if (rm_archgeom_headroom_opening_start(3,4,5,2,&value,&detail)) { return 1; }
    printf("headroom_opening_start: %.12g\n", value);
    if (rm_archgeom_stair_landings(3,0.2,1.6,0.3,1,&l,&detail)) { return 1; }
    printf("stair_landings total_run: %.12g\n", l.total_run);
    if (rm_archgeom_rafter_cuts(0.5,0.75,&r,&detail)) { return 1; }
    printf("rafter_cuts backing_a: %.12g\n", r.backing_a);
    if (rm_archgeom_hip_roof_framing(10,6,0.75,2,groups,1024,&written,&detail)) { return 1; }
    printf("hip_roof_framing groups: %zu\n", written);
    if (rm_archgeom_overhang_fins_shade(&plate,0.5,2,3,0.5,0.2,&value,&detail)) { return 1; }
    printf("overhang_fins_shade fraction: %.12g\n", value);
    if (rm_archgeom_window_grid_shade(&plate,0.5,&grid,0.5,0.2,cells,2,&value,&detail)) { return 1; }
    printf("window_grid_shade total: %.12g\n", value);
    return 0;
}
```

```text
winder_tread narrow_width: 1.09260497969
flight_clear_height vertical: 3.5
winder_clear_height: 3.5
headroom_opening_start: 4
stair_landings total_run: 4.9
rafter_cuts backing_a: 0.250686923123
hip_roof_framing groups: 3
overhang_fins_shade fraction: 0.221242818292
window_grid_shade total: 2.42006188944
```


## Polygon tools

Call `rm_archgeom_polygon_triangulate`, `rm_archgeom_polygon_clip_half_plane`,
`rm_archgeom_polygon_clip_convex` or `rm_archgeom_polygon_offset` with double coordinates.
Append `_f32` for float coordinates and float arithmetic. All return a status code;
`detail` is the final, optional caller-owned error detail pointer.

Coordinates are flat x,y pairs. Ring lengths and output capacities count vertices,
not scalars. Triangulation output capacity counts index triples; scratch capacity counts
indices. The output and every scratch buffer must be separate from each other and from inputs.
All pointers are non-null, aligned and valid, even when their count is zero. A successful
call writes its output count. A buffer error writes the required capacity to `count` and
names the buffer in `detail.field`. Other failures leave `count` unchanged.

- Triangulation takes `vertices, vertices_len, output, output_len, scratch, scratch_len,
  count, detail`. Allocate n-2 triples and n scratch indices. Indices are zero-based `size_t`.
- Half-plane clipping takes `vertices, vertices_len, line_start, line_end, output,
  output_len, count, detail`. Each line endpoint holds two coordinates. It retains the
  left side and includes the line. An empty intersection returns count zero.
- Convex clipping takes `vertices, vertices_len, clip, clip_len, output, output_len,
  scratch_a, scratch_a_len, scratch_b, scratch_b_len, count, detail`. The clip ring must
  be strictly convex; either orientation is accepted. Retry with the required capacity
  when a scratch buffer is too small. Output is written only on success.
- Offset takes `vertices, vertices_len, distance, miter_limit, output, output_len, count,
  detail`. A positive distance grows the ring; a negative distance shrinks it. Allocate
  at most twice the input vertex count for mitres and bevels. The positive miter limit
  has no unit. Distance and coordinates use the same length unit.

All rings are finite, simple, nonzero-area rings with at least three vertices, no repeated
closing point, consecutive collinear corners, crossings or touches. Invalid geometry returns
`InvalidInput`; arithmetic overflow returns `NotFinite`. A disconnected clip names `vertices`.
A vanished or self-intersecting offset names `distance` and explains the failure in `detail.reason`.
Offset may write output before detecting vanished or self-intersecting geometry. Discard its
output on failure. A buffer-capacity failure writes no offset coordinates.
These functions store no state and do not take callbacks.

```c
const double square[] = {0, 0, 4, 0, 4, 4, 0, 4};
double output[16];
size_t count = 0;
int32_t status = rm_archgeom_polygon_offset(square, 4, 1.0, 2.0,
    output, 8, &count, NULL);
/* status = 0; count = 4; output begins {-1,-1,5,-1,5,5,-1,5}. */
```

`capi/tests/polygon_offset.rs` checks the reference rows for both precisions and buffer errors.
`capi/tests/polygon_tools.rs` checks clipping and triangulation reference rows in place.


## Uncertainty calls

`grid_volume_u`: not exported, the C form comes with its own task.

The optional header `ricemath_arch_geom_uncertain.h` includes the plain header and adds one `rm_arch_geom_<function>_propagate` export (and `_f32`) for each function in scope of `docs/uncertainty-scope.md`. Each takes `inputs` (one `rm_measured` for each real input, in the order of the plain call), `correlation` (row-major, or NULL for the identity), `out` (one `rm_measured_out` for each output), `gradient` (NULL, or row-major outputs by inputs) and `detail`. Counts and flags are exact outputs. A note of 0 is nothing to report; otherwise it is kind + 256 * (input position + 1), with kind 1 near_limit and kind 2 unavailable (value and std_dev are NaN); `rm_arch_geom_note_text` gives a static text. New error kinds: 6 bad std_dev, 7 bad correlation, 8 no usable uncertainty. A complete failure leaves every output unchanged. The types are guarded by `RM_MEASURED_DEFINED`, `RM_MEASURED_OUT_DEFINED`, `RM_MEASURED_F32_DEFINED` and `RM_MEASURED_OUT_F32_DEFINED`, so two headers that define them can be included in any order.

## Numbers with an uncertainty

The C release archive holds two headers in `include/`: `ricemath_archgeom.h` (the plain calls above) and `ricemath_arch_geom_uncertain.h`, which includes the plain header and adds measured calls. A program that only includes the plain header needs none of the uncertainty declarations. Every measured name is the plain name with the prefix `rm_arch_geom_` and the suffix `_u` (double) or `_f32_u` (float).

A plain call and its measured call, side by side:

```c
double length = 0;
rm_archgeom_rafter_length(12, 0.5, &length, NULL);          /* plain */

rm_measured run = {12, 0.1}, pitch = {0.5, 0.01};         /* value, standard deviation */
rm_measured_out out;
rm_arch_geom_rafter_length_u(run, pitch, &out, NULL);      /* measured */
```

- **Standard deviations.** Each `rm_measured` is a value and a standard deviation (one sigma, in the unit of the value). The standard deviation must be finite and not negative; the inputs are independent.
- **Exact inputs.** A standard deviation of 0 marks an exact input. If every input is exact, the result has standard deviation 0. Counts, such as the number of risers, are exact outputs: `std_dev` is 0 and `note` is 0.
- **Successful warnings.** A status of 0 does not mean that every field is clean. Read `note` of every output. A note of 0 is nothing to report. Otherwise the low 8 bits are the kind and `note >> 8` is the input position plus 1. Kind 1 (`near_limit`) means a corner or input limit is within 2 standard deviations: `value` is valid, but the linear `std_dev` can be too small.
- **Unavailable fields.** Kind 2 (`unavailable`) means that this output jumps, so `value` and `std_dev` are NaN. When one of several outputs jumps, the status is still 0 and only that output has the note; the other outputs stay valid. Never use an unavailable field as a measurement.
- **Errors.** A nonzero status is an error and the output memory is unchanged. The new kinds are 6 (bad standard deviation), 7 (bad correlation) and 8 (no output has a usable uncertainty). The `detail` argument names the parameter and the reason, as for the plain calls.
- **Inspecting note.** Test the kind with `note & 255` against `RM_ARCH_GEOM_NOTE_NEAR_LIMIT` or `RM_ARCH_GEOM_NOTE_UNAVAILABLE`. `rm_arch_geom_note_text(note)` returns a static text such as `near_limit`.

[`capi/examples/example_measured.c`](../capi/examples/example_measured.c) shows ordinary, exact, near-limit, partly unavailable, gradient and error results. Its output is the block below.

<!-- expected output of capi/examples/example_measured.c -->
```text
plain rafter_length: 13.4164
measured rafter_length: 13.4164 +- 0.124
exact run: 13.4164 +- 0.0537
near limit: 14.1014 +- 9.99 warning (near_limit: an input range limit or a seam is within two standard deviations)
shadow horizontal: unavailable (unavailable: no usable uncertainty for this output)
shadow vertical: 2.54159 +- 7.42e-06
gradient: 1.11803 5.36656
error: 262 6 unchanged=1
```

### Lower-level propagation interface

Each `rm_arch_geom_<function>_propagate` export (and `_f32`) takes the inputs as an array and returns the same results as the `_u` call, with these extras:

- **Correlation layout.** `correlation` is a row-major n by n matrix of the correlations of the n inputs, in the order of the plain call. It has unit diagonal, is symmetric, and is positive semidefinite. Pass NULL for independent inputs. A bad matrix gives error kind 7.
- **Optional gradients.** `gradient` is NULL, or room for outputs times inputs numbers, row-major (one row for each output). The library writes the partial derivatives of each output by each input.
- **Outputs.** `out` is an array of `rm_measured_out`, one for each output, in the order of the plain result.

```c
rm_measured in[2] = {{12, 0.1}, {0.5, 0.01}};
double correlation[4] = {1, 0.3, 0.3, 1};
double gradient[2];
rm_arch_geom_rafter_length_propagate(in, correlation, &out, gradient, NULL);
```

## Technical notes

This section is for maintainers.

- The header is generated by `tools/gen_capi.py`. Regenerate it with `python3 -I tools/gen_capi.py`.
- `capi/` has no formula of its own: it calls the Rust core, and each floating result has the bits of the Rust result.
- The gate builds `capi/examples/example.c` with the static and the shared library and compares both outputs with the block below.
- The gate also runs every example on this page and compares its output with the block after it.

#### Names, data and units

A computing function is named `rm_archgeom_<function>` for `double` (f64),
or `rm_archgeom_<function>_f32` for `float` (f32). It returns an `int32_t`
status and takes `out` followed by optional `detail` as its last two arguments.
Scalar results use `double *` or `float *`; structured results use the types
below. Result and limit structs with floating fields have an `_f32` variant;
the two check-result structs contain only flags and serve both precisions.
Use the header types directly so that the compiler supplies C alignment and padding.

Counts are `uint32_t`, with at most 2^24 layout steps. Flags are `int32_t`,
exactly 0 or 1. The Rust methods `StairCheck::all_ok` and `RampCheck::all_ok`
are represented by the `all_ok` field, with no separate C function.

The following fields are listed in declaration order. Floating fields are
`double` or `float` according to precision, except in the error detail struct.
Lengths use one caller-selected unit `L`, areas `L^2`, volumes `L^3`, angles
radians (`rad`), and pitches and slopes rise/run (dimensionless).

| Type (prefix `rm_archgeom_`) | Fields and units |
|---|---|
| `hip_valley_result` | `plan_length`, `length` (L); `pitch` (ratio); `plan_angle`, `dihedral` (rad) |
| `arc_segment` | `radius` (L), `angle` (rad), `chord`, `rise`, `arc_length` (L), `area` (L^2) |
| `stair_layout_result` | `risers` (count), `riser` (L), `treads` (count), `total_run` (L), `angle` (rad), `nosing_line`, `step_sum` (L) |
| `stair_check_result` | `riser_ok`, `tread_ok`, `step_sum_ok`, `all_ok` (flags) |
| `ramp_layout_result` | `runs` (count), `run_rise`, `run_length`, `slope_length`, `total_length` (L), `angle` (rad) |
| `ramp_check_result` | `slope_ok`, `rise_ok`, `all_ok` (flags) |
| `curved_ramp_slopes_result` | `inner`, `centre`, `outer` (1); `centre_length` (L) |
| `polygon_props_result` | `area`, `signed_area` (L^2); `perimeter`, `cx`, `cy` (L) |
| `shadow_angles_result` | `horizontal`, `vertical` (rad); `facing` (flag) |
| `stair_limits` | `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min`, `step_sum_max` (L) |

`vertices` points to x,y pairs, with `vertices_len` counting vertices, not
numbers or bytes. It must hold `2 * vertices_len` initialized numbers in one
allocation, aligned and within `isize::MAX` bytes. Null vertices is an error
even at zero length. Input storage must remain readable without mutation during
the call. Polygons must be simple (not self-crossing); this is not checked.
Either winding is accepted; `signed_area` is positive for counterclockwise vertices.

This is pure geometry with no building-code limit. The caller supplies every
limit. Sun position also comes from the caller; azimuth differences use the
caller's convention, with `wall_azimuth` the outward wall normal.

### Status codes

Success is 0. An error is `kind + 256 * (position + 1)`, where `position` is
the zero-based place in the C parameter list, counting lengths and outputs.
When no parameter applies, the code is the kind alone. Null checks precede the
core call; the first null pointer in parameter order wins, even if an earlier
scalar input is invalid. A null `detail` is allowed and does not participate.

| Kind | Macro (prefix `RM_ARCHGEOM_`) | Kind name | Meaning |
|---|---|---|---|
| 0 | `OK` | `ok` | success |
| 1 | `INVALID_INPUT` | `invalid_input` | core input check failed |
| 2 | `NOT_FINITE` | `not_finite` | result is not finite |
| 3 | `NULL_POINTER` | `null_pointer` | required pointer is null |
| 4 | `PANIC` | `panic` | internal panic caught with `std` |
| 5 | `UNKNOWN_ERROR` | `unknown_error` | unrecognized core error variant |

Core error names identify the same-named C parameter, with this exception:

| Function | Core names | C parameter | Position |
|---|---|---|---|
| `stair_check` (both precisions) | `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min`, `step_sum_max` | `limits` | 2 |

For example, `rm_archgeom_rafter_length(12, -1, &out, &d)` rejects `pitch`
at position 1, giving `1 + 256 * (1 + 1) = 513`. Decode the position only
when the code includes one: `code / 256 - 1`; a kind-only code has no position.
The detail field is `pitch` and its reason describes the failed check.
For a rejected `riser_max` in `stair_check`, the code identifies `limits`
at position 2, while the detail field remains `riser_max`.

`rm_archgeom_error_kind(code)` returns the low-byte kind (`code & 255`).
`rm_archgeom_error_kind_name(code)` accepts the full code and returns the static,
null-terminated name above, or `unknown` for an unrecognized kind.
`rm_archgeom_version()` returns the core version as a static, null-terminated
string. These three functions have no detail argument. Do not free or modify
their returned strings.

There is no `last_error` function and no stored error. Async code and virtual
threads can change the OS thread between two calls. The reason and the core
name reach the caller only through its own detail struct.

### Caller-owned error details

Every computing call accepts `rm_archgeom_error_detail *detail` last; `NULL`
is allowed. Supply aligned, exclusively writable storage for one complete
struct, with no overlap with another argument. Use one struct for each call
in progress. The library writes the whole detail once on every outcome, and
all fields are zero after success. No error state is retained between calls.

The shared layout for both precisions has size 208 bytes:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` holds the full return code. `set` selects present numeric fields:

| Bit macro | Value | Field |
|---|---|---|
| `RM_ARCHGEOM_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ARCHGEOM_DETAIL_FOUND` | 2 | `found` |
| `RM_ARCHGEOM_DETAIL_INDEX` | 4 | `index` |
| `RM_ARCHGEOM_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ARCHGEOM_DETAIL_FOUND_VALUE` | 16 | `found_value` |

No present error sets a number, so `set` is 0 and numeric fields are zero.
`field` retains the core name; the code identifies the C argument as described
above. `reason` holds the core reason. Both arrays are null-terminated UTF-8,
truncated at a character boundary if needed. A C null-pointer error uses the
C parameter name and reason `the pointer is null`. A caught panic has an empty
field and reason `the library had an internal error`. Errors without core text
have empty text fields. Unused fields are zero; caller storage needs no prior
initialization.

### Outputs, pointers, panics and threads

An output is written once and only on success; on error it remains unchanged.
Check the status before reading a result. Required null pointers return a code;
non-null pointers must be aligned and valid for their full input or output.
The library cannot validate a dangling pointer or undersized buffer. Output
storage must be exclusively writable and must not overlap input arrays or
other arrays. Input limit structs must be aligned and readable for one struct.

With `std`, unwinding panics inside the guarded computation become kind 4;
invalid pointer use is not a catchable input error. Without `std`, there is
no panic catching; the bare-target handler spins forever as described above.

The library has no state. Concurrent calls are safe with separate output
storage and separate detail structs for each call in progress. Inputs shared
between calls must remain readable and unmodified throughout those calls.

### Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program using
only the C standard library and this header. It builds with the static
and shared libraries and gives the output in the block below.

<!-- expected output of capi/examples/example.c -->
```text
rafter_length: 13.4164078649987
stair_layout: 12 11 5.5
polygon_props: 11 15 1 2.75
arc_from_chord_rise: 2.5 4.63647609000806
rafter_length_f32: 13.4164
error: 513 1 invalid_input 1 pitch must be finite and not negative
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
