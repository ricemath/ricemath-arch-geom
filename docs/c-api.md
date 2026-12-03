# C library

`capi/` is a thin C layer for 32 geometry functions in f64 and f32. It has no
formula of its own: it calls the Rust core, and each floating result has the
bits of the Rust result. It is not published. The generated header is
`capi/include/ricemath_archgeom.h`; regenerate it with:

```sh
python3 -I tools/gen_capi.py
```

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-arch-geom-capi
```

Include `ricemath_archgeom.h` in a C99 program. On Linux, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and give the loader its directory:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_arch_geom_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, first install the Rust target `thumbv7em-none-eabihf`,
then build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-arch-geom-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link `target/thumbv7em-none-eabihf/release/libricemath_arch_geom_capi.a` into
firmware with the target linker and its memory layout, without `-ldl -lpthread -lm`.
A firmware links only one Rust static library. This library supplies a panic
handler on a bare target that spins forever. Panics are caught only with `std`;
the host build enables `std` by default.

## Names, data and units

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

## The 32 functions

Names below omit `rm_archgeom_` and the optional `_f32`. Parameters are in C
order, omitting the final `out, detail`. Every row has both precisions. `1`
means dimensionless; `vertices_len` is a `size_t` count and `limits` a pointer
to the matching `stair_limits` precision. Other listed inputs are floating values,
except `vertices`, a pointer to floating coordinate pairs.

| Function | Input parameters (units) | Result (units or struct above) |
|---|---|---|
| `pitch_angle` | `rise` (L), `run` (L) | angle (rad) |
| `pitch_from_angle` | `angle` (rad) | pitch (1) |
| `slope_factor` | `pitch` (1) | factor (1) |
| `rafter_length` | `run` (L), `pitch` (1) | length (L) |
| `hip_valley` | `rise` (L), `pitch_a`, `pitch_b` (1) | `hip_valley_result` (L, 1, rad) |
| `roof_surface_area` | `plan_area` (L^2), `pitch` (1) | area (L^2) |
| `gable_end_area` | `span` (L), `pitch` (1) | area (L^2) |
| `prismoidal_volume` | `a1`, `am`, `a2` (L^2), `length` (L) | volume (L^3) |
| `average_end_area_volume` | `a1`, `a2` (L^2), `length` (L) | volume (L^3) |
| `frustum_volume` | `a1`, `a2` (L^2), `height` (L) | volume (L^3) |
| `cone_frustum_volume` | `r1`, `r2`, `height` (L) | volume (L^3) |
| `spherical_cap_volume` | `radius`, `height` (L) | volume (L^3) |
| `arc_from_chord_rise` | `chord`, `rise` (L) | `arc_segment` (L, rad, L^2) |
| `arc_from_radius_angle` | `radius` (L), `angle` (rad) | `arc_segment` (L, rad, L^2) |
| `stair_layout` | `total_rise`, `max_riser`, `tread` (L) | `stair_layout_result` (counts, L, rad) |
| `stair_check` | `riser`, `tread` (L), `limits` (L fields) | `stair_check_result` (flags) |
| `ramp_layout` | `total_rise` (L), `max_slope` (1), `max_run_rise`, `landing` (L) | `ramp_layout_result` (count, L, rad) |
| `ramp_check` | `rise`, `run` (L), `max_slope` (1), `max_run_rise` (L) | `ramp_check_result` (flags) |
| `polygon_with_holes_props` | `outer` (L pairs), `outer_len`, `holes` (ring pointers, L pairs), `hole_lens`, `hole_count` (counts, at most 64) | `polygon_props_result` (L^2, L) |
| `curved_ramp_slopes` | `rise` (L), `turn` (rad), `centre_radius`, `width` (L) | `curved_ramp_slopes_result` (1, L) |
| `resultant_slope` | `running`, `cross` (1) | 1 |
| `hip_valley_at_corner` | `rise` (L), `pitch_a`, `pitch_b` (1), `corner` (rad) | `hip_valley_result` |
| `polygon_props` | `vertices` (L pairs), `vertices_len` (count) | `polygon_props_result` (L^2, L) |
| `polygon_volume_under_plane` | `vertices` (L pairs), `vertices_len` (count), `z0` (L), `gx`, `gy` (1) | volume under `z = z0 + gx*x + gy*y` (L^3) |
| `shadow_angles` | `altitude`, `azimuth`, `wall_azimuth` (rad) | `shadow_angles_result` (rad, flag) |
| `overhang_shade` | `projection`, `gap`, `height` (L), `vertical_angle` (rad) | shaded height fraction (1) |
| `overhang_projection` | `gap`, `height` (L), `vertical_angle` (rad), `fraction` (1) | projection (L) |
| `fin_shade` | `projection`, `gap`, `width` (L), `horizontal_angle` (rad) | shaded width fraction (1) |
| `finite_overhang_shade` | `overhang` pointer, `width`, `height`, `vertical_angle`, `horizontal_angle` | shaded area fraction |
| `spiral_stair_layout` | `total_rise`, `max_riser`, `turn`, `walkline_radius` | `spiral_stair_layout_result` |
| `grid_volume` | `heights` pointer, `heights_len`, `columns`, `dx`, `dy`, `datum` | signed volume |
| `truncated_prism_volume` | `vertices` pointer, `heights` pointer | signed volume |
`finite_overhang` holds `projection`, `gap`, `left`, `right` (L); these fields map to C argument `overhang`, position 0, in errors.
`spiral_stair_layout_result` holds `risers` (count), `riser` (L), `treads` (count), `tread_angle` (rad), `walkline_tread` (L), `walkline_angle` (rad), `rise_per_turn` (L).
Grid heights are `heights_len` row-major values; `columns` is a `size_t`. Spacing and datum use length units.
A truncated prism requires six coordinate numbers (three x,y pairs) and three heights. Input pointers must be aligned, initialized, readable, and unchanged during the call. The header declares both precisions and their struct types.

## Status codes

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

## Caller-owned error details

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

## Outputs, pointers, panics and threads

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

## Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program using
only the C standard library and this header. The gate builds it with the static
and shared libraries and compares both outputs with the block below.

<!-- expected output of capi/examples/example.c -->
```text
rafter_length: 13.4164078649987
stair_layout: 12 11 5.5
polygon_props: 11 15 1 2.75
arc_from_chord_rise: 2.5 4.63647609000806
rafter_length_f32: 13.4164
error: 513 1 invalid_input 1 pitch must be finite and not negative
```

### Additional shade, stair and volume exports
Each function also has an `_f32` twin; optional details and success-only outputs follow the same contract.
- `rm_archgeom_finite_overhang_shade(overhang, width, height, vertical_angle,
  horizontal_angle, out, detail)` takes a pointer to `rm_archgeom_finite_overhang`
  (`projection`, `gap`, `left`, `right`, in that order) and returns a shaded fraction.
  All lengths share a unit; angles are radians. Core errors in those four fields
  identify C argument `overhang` at position 0 and retain the field name in detail.
- `rm_archgeom_spiral_stair_layout(total_rise, max_riser, turn, walkline_radius,
  out, detail)` writes `rm_archgeom_spiral_stair_layout_result`: `risers`, `riser`,
  `treads`, `tread_angle`, `walkline_tread`, `walkline_angle`, `rise_per_turn`.
- `rm_archgeom_grid_volume(heights, heights_len, columns, dx, dy, datum, out, detail)`
  reads row-major heights and returns signed volume relative to datum. Counts use size_t. At least two rows and columns
  are required; spacing is positive. Heights and datum may be signed.
- `rm_archgeom_truncated_prism_volume(vertices, heights, out, detail)` reads exactly
  three x,y pairs and three heights, returning signed volume over the triangle.
  Vertices must form a nonzero-area triangle; heights may be signed.
All input pointers must be non-null, aligned and readable for the stated lengths,
within isize::MAX bytes. They remain unchanged during the call. Output and detail
storage must not overlap inputs or each other. Nulls are checked in C argument order before core validation, even for an empty grid.
