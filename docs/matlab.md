# ricemath.archgeom, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

You call the library from MATLAB and Octave as `ricemath.archgeom.<function>`. The binding uses a MEX file, which is a compiled routine that MATLAB or Octave loads. It works on `double` and `single` numbers.

## Install

- Supported: Octave 8.0.0 or newer, or MATLAB with a C compiler that `mex` supports (the build uses the `-R2018a` interface). Linux is the tested platform. Build again for each host.
- Build it from a checkout of the repository with Rust installed, as described in the build steps below.
- Build the Rust library, then the MEX file, as in the steps under [Build with Octave](#build-with-octave) or [Build with MATLAB](#build-with-matlab).
- In Octave, install the package file with `pkg install -local` and load it with `pkg load ricemath-archgeom`. In MATLAB, add the source folders with `addpath`.
- There is no import line. Call a function by its full name, `ricemath.archgeom.<function>`.

## Quick start

Run this after the paths are set (see [Install](#install)). It gets a result:

```matlab
angle = ricemath.archgeom.pitch_angle(6, 12);
fprintf('%.12g\n', angle);
```

```text
0.463647609001
```

This one shows an error. The pitch is negative, so the call returns an error struct and no result:

```matlab
[result, err] = ricemath.archgeom.rafter_length(2, -1);
fprintf('%s\n', err.message);
```

```text
invalid input pitch: must be finite and not negative
```

## Functions

Inputs must be real, full arrays, all `double` or all `single`. Scalars broadcast. Arrays must have the same shape. The result keeps that shape. Lengths use one unit that you choose; areas and volumes use its square and cube. Angles are in radians. Pitch and slope are rise divided by run. All limits are inputs that you give.
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite.

The Rust methods for all_ok are the `all_ok` fields of the result structs of `stair_check` and `ramp_check`.

- [`arc_from_chord_rise`](#arc_from_chord_rise)
- [`arc_from_radius_angle`](#arc_from_radius_angle)
- [`average_end_area_volume`](#average_end_area_volume)
- [`cone_frustum_volume`](#cone_frustum_volume)
- [`curved_ramp_slopes`](#curved_ramp_slopes)
- [`fin_shade`](#fin_shade)
- [`finite_overhang_shade`](#finite_overhang_shade)
- [`frustum_volume`](#frustum_volume)
- [`gable_end_area`](#gable_end_area)
- [`grid_volume`](#grid_volume)
- [`hip_valley`](#hip_valley)
- [`hip_valley_at_corner`](#hip_valley_at_corner)
- [`overhang_projection`](#overhang_projection)
- [`overhang_shade`](#overhang_shade)
- [`pitch_angle`](#pitch_angle)
- [`pitch_from_angle`](#pitch_from_angle)
- [`polygon_clip_convex`](#polygon_clip_convex)
- [`polygon_clip_half_plane`](#polygon_clip_half_plane)
- [`polygon_offset`](#polygon_offset)
- [`polygon_props`](#polygon_props)
- [`polygon_triangulate`](#polygon_triangulate)
- [`polygon_volume_under_plane`](#polygon_volume_under_plane)
- [`polygon_with_holes_props`](#polygon_with_holes_props)
- [`prismoidal_volume`](#prismoidal_volume)
- [`rafter_length`](#rafter_length)
- [`ramp_check`](#ramp_check)
- [`ramp_layout`](#ramp_layout)
- [`resultant_slope`](#resultant_slope)
- [`roof_surface_area`](#roof_surface_area)
- [`shadow_angles`](#shadow_angles)
- [`slope_factor`](#slope_factor)
- [`spherical_cap_volume`](#spherical_cap_volume)
- [`spiral_stair_layout`](#spiral_stair_layout)
- [`stair_check`](#stair_check)
- [`stair_layout`](#stair_layout)
- [`truncated_prism_volume`](#truncated_prism_volume)

### `arc_from_chord_rise`

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** `ricemath.archgeom.arc_from_chord_rise(chord, rise)`; for an error object use `[result, err] = ricemath.archgeom.arc_from_chord_rise(chord, rise)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `chord` | real scalar or array, `double` or `single` | L | straight distance between arc ends | positive |
  | `rise` | real scalar or array, `double` or `single` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). One struct with these fields, in this order: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or positive, or a result is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```matlab
r = ricemath.archgeom.arc_from_chord_rise(10, 2);
fprintf('radius=%.12g angle=%.12g chord=%.12g rise=%.12g arc_length=%.12g area=%.12g\n', r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area);
```

```text
radius=7.25 angle=1.52202550845 chord=10 rise=2 arc_length=11.0346849363 area=13.7507328939
```

### `arc_from_radius_angle`

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** `ricemath.archgeom.arc_from_radius_angle(radius, angle)`; for an error object use `[result, err] = ricemath.archgeom.arc_from_radius_angle(radius, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | real scalar or array, `double` or `single` | L | circle radius | positive |
  | `angle` | real scalar or array, `double` or `single` | radians | central angle | greater than 0 and less than TAU |

- **Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). One struct with these fields, in this order: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, or a result is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```matlab
r = ricemath.archgeom.arc_from_radius_angle(5, 1.5707963268);
fprintf('radius=%.12g angle=%.12g chord=%.12g rise=%.12g arc_length=%.12g area=%.12g\n', r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area);
```

```text
radius=5 angle=1.5707963268 chord=7.07106781188 rise=1.46446609408 arc_length=7.853981634 area=7.134954085
```

### `average_end_area_volume`

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** `ricemath.archgeom.average_end_area_volume(a1, a2, length)`; for an error object use `[result, err] = ricemath.archgeom.average_end_area_volume(a1, a2, length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | real scalar or array, `double` or `single` | none | `a2` (L²) | end cross-section areas, nonnegative |
  | `a2` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `length` | real scalar or array, `double` or `single` | L | distance between ends | positive |

- **Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Multiplies the mean of the end areas by the length.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.average_end_area_volume(2, 4, 6));
```

```text
18
```

### `cone_frustum_volume`

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** `ricemath.archgeom.cone_frustum_volume(r1, r2, height)`; for an error object use `[result, err] = ricemath.archgeom.cone_frustum_volume(r1, r2, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r1` | real scalar or array, `double` or `single` | none | `r2` (L) | end radii, nonnegative |
  | `r2` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `height` | real scalar or array, `double` or `single` | L | perpendicular distance between ends | positive |

- **Result:** Volume (L³). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the circular cone-frustum formula.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.cone_frustum_volume(2, 1, 3));
```

```text
21.9911485751
```

### `curved_ramp_slopes`

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** `ricemath.archgeom.curved_ramp_slopes(rise, turn, centre_radius, width)`; for an error object use `[result, err] = ricemath.archgeom.curved_ramp_slopes(rise, turn, centre_radius, width)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | real scalar or array, `double` or `single` | L | height gain | positive |
  | `turn` | real scalar or array, `double` or `single` | radians | rotation along the ramp | positive with no upper bound |
  | `centre_radius` | real scalar or array, `double` or `single` | L | radius of the centre path | positive |
  | `width` | real scalar or array, `double` or `single` | L | ramp width | positive and less than twice the centre radius |

- **Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L). One struct with these fields, in this order: `inner`, `centre`, `outer`, `centre_length`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, or a result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

**Example:**

```matlab
r = ricemath.archgeom.curved_ramp_slopes(3, 1.5707963268, 10, 4);
fprintf('inner=%.12g centre=%.12g outer=%.12g centre_length=%.12g\n', r.inner, r.centre, r.outer, r.centre_length);
```

```text
inner=0.238732414637 centre=0.19098593171 outer=0.159154943091 centre_length=15.9918763761
```

### `fin_shade`

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** `ricemath.archgeom.fin_shade(projection, gap, width, horizontal_angle)`; for an error object use `[result, err] = ricemath.archgeom.fin_shade(projection, gap, width, horizontal_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | real scalar or array, `double` or `single` | L | reach out from the wall | positive |
  | `gap` | real scalar or array, `double` or `single` | L | horizontal distance beside the window | nonnegative |
  | `width` | real scalar or array, `double` or `single` | L | window width | positive |
  | `horizontal_angle` | real scalar or array, `double` or `single` | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** Shaded width fraction, from 0 through 1, with no unit. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.fin_shade(1, 0.5, 3, 0.5235987756));
```

```text
0.025783423064
```

### `finite_overhang_shade`

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** `ricemath.archgeom.finite_overhang_shade(projection, gap, left, right, width, height, vertical_angle, horizontal_angle)`; for an error object use `[result, err] = ricemath.archgeom.finite_overhang_shade(projection, gap, left, right, width, height, vertical_angle, horizontal_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `gap` | real scalar or array, `double` or `single` | L | nonnegative height above the window | see the meaning |
  | `left` | real scalar or array, `double` or `single` | none | `right` (L) | nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive |
  | `right` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `width` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `height` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `vertical_angle` | real scalar or array, `double` or `single` | radians | at least 0 and less than pi/2 | see the meaning |
  | `horizontal_angle` | real scalar or array, `double` or `single` | radians | greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension | see the meaning |

- **Result:** Shaded window area fraction, from 0 through 1, with no unit. A real number of the same class and shape as the inputs.
- **Errors:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Integrates the clipped shadow height across the window width.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.finite_overhang_shade(2, 0.5, 1, 1, 4, 4, 0.7853981634, 0.2617993878));
```

```text
0.375000000003
```

### `frustum_volume`

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** `ricemath.archgeom.frustum_volume(a1, a2, height)`; for an error object use `[result, err] = ricemath.archgeom.frustum_volume(a1, a2, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | real scalar or array, `double` or `single` | none | `a2` (L²) | areas of the similar parallel ends, nonnegative |
  | `a2` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `height` | real scalar or array, `double` or `single` | L | perpendicular distance between ends | positive |

- **Result:** Volume (L³). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.frustum_volume(4, 9, 3));
```

```text
19
```

### `gable_end_area`

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** `ricemath.archgeom.gable_end_area(span, pitch)`; for an error object use `[result, err] = ricemath.archgeom.gable_end_area(span, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `span` | real scalar or array, `double` or `single` | L | full width between the roof supports | positive |
  | `pitch` | real scalar or array, `double` or `single` | ratio, no unit | roof steepness | nonnegative |

- **Result:** Gable triangle area (L²). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the area is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the triangle area with the rise implied by half the span.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.gable_end_area(24, 0.5));
```

```text
72
```

### `grid_volume`

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** `ricemath.archgeom.grid_volume(heights, columns, dx, dy, datum)`; for an error object use `[result, err] = ricemath.archgeom.grid_volume(heights, columns, dx, dy, datum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heights` | real vector (row-major grid, or three values), double or single | L | finite grid heights listed row by row | see the meaning |
  | `columns` | real whole-number scalar, same class | count | at least 2 | with an exact number of complete rows and at least 2 rows |
  | `dx` | real scalar or array, `double` or `single` | none | `dy` (L) | positive column and row spacing |
  | `dy` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `datum` | real scalar or array, `double` or `single` | L | finite reference height of either sign | see the meaning |

- **Result:** Signed volume (L³). A real number of the same class and shape as the inputs.
- **Errors:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.grid_volume([1, 2, 3, 2, 3, 4], 3, 2, 2, 1));
```

```text
12
```

### `hip_valley`

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** `ricemath.archgeom.hip_valley(rise, pitch_a, pitch_b)`; for an error object use `[result, err] = ricemath.archgeom.hip_valley(rise, pitch_a, pitch_b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | real scalar or array, `double` or `single` | L | height of the join | positive |
  | `pitch_a` | real scalar or array, `double` or `single` | none | `pitch_b` (ratios | no unit), the two roof pitches, positive |
  | `pitch_b` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |

- **Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). One struct with these fields, in this order: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or positive, or a result is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

**Example:**

```matlab
r = ricemath.archgeom.hip_valley(5, 0.5, 0.75);
fprintf('plan_length=%.12g length=%.12g pitch=%.12g plan_angle=%.12g dihedral=%.12g\n', r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral);
```

```text
plan_length=12.0185042515 length=13.0170827932 pitch=0.416025147169 plan_angle=0.982793723247 dihedral=0.773397011099
```

### `hip_valley_at_corner`

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** `ricemath.archgeom.hip_valley_at_corner(rise, pitch_a, pitch_b, corner)`; for an error object use `[result, err] = ricemath.archgeom.hip_valley_at_corner(rise, pitch_a, pitch_b, corner)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | real scalar or array, `double` or `single` | L | height of the join | positive |
  | `pitch_a` | real scalar or array, `double` or `single` | none | `pitch_b` (ratios | no unit), roof pitches, positive |
  | `pitch_b` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `corner` | real scalar or array, `double` or `single` | radians | interior plan corner angle | greater than 0 and less than pi |

- **Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). One struct with these fields, in this order: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, or a checked calculation is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Solves the roof-plane intersection at the supplied corner angle.

**Example:**

```matlab
r = ricemath.archgeom.hip_valley_at_corner(5, 0.5, 0.75, 1.0471975512);
fprintf('plan_length=%.12g length=%.12g pitch=%.12g plan_angle=%.12g dihedral=%.12g\n', r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral);
```

```text
plan_length=16.7774098561 length=17.5066125073 pitch=0.29801978034 plan_angle=0.638559696101 dihedral=0.950375422311
```

### `overhang_projection`

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** `ricemath.archgeom.overhang_projection(gap, height, vertical_angle, fraction)`; for an error object use `[result, err] = ricemath.archgeom.overhang_projection(gap, height, vertical_angle, fraction)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gap` | real scalar or array, `double` or `single` | L | vertical distance above the window | nonnegative |
  | `height` | real scalar or array, `double` or `single` | L | window height | positive |
  | `vertical_angle` | real scalar or array, `double` or `single` | radians | vertical shadow angle | greater than 0 and less than pi/2 |
  | `fraction` | real scalar or array, `double` or `single` | no unit | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:** Required projection (L) for an overhang whose side ends do not affect shade. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the projection is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.overhang_projection(0.5, 4, 0.7853981634, 0.5));
```

```text
2.49999999999
```

### `overhang_shade`

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** `ricemath.archgeom.overhang_shade(projection, gap, height, vertical_angle)`; for an error object use `[result, err] = ricemath.archgeom.overhang_shade(projection, gap, height, vertical_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | real scalar or array, `double` or `single` | L | reach out from the wall | positive |
  | `gap` | real scalar or array, `double` or `single` | L | vertical distance above the window | nonnegative |
  | `height` | real scalar or array, `double` or `single` | L | window height | positive |
  | `vertical_angle` | real scalar or array, `double` or `single` | radians | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:** Shaded height fraction, from 0 through 1, with no unit. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.overhang_shade(2, 0.5, 4, 0.7853981634));
```

```text
0.375000000003
```

### `pitch_angle`

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** `ricemath.archgeom.pitch_angle(rise, run)`; for an error object use `[result, err] = ricemath.archgeom.pitch_angle(rise, run)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | real scalar or array, `double` or `single` | L | height gained | nonnegative |
  | `run` | real scalar or array, `double` or `single` | L | horizontal reach | positive |

- **Result:** Slope angle in radians. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the two-input inverse tangent of rise and run.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.pitch_angle(6, 12));
```

```text
0.463647609001
```

### `pitch_from_angle`

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** `ricemath.archgeom.pitch_from_angle(angle)`; for an error object use `[result, err] = ricemath.archgeom.pitch_from_angle(angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | real scalar or array, `double` or `single` | radians | slope above horizontal | at least 0 and less than pi/2 |

- **Result:** Pitch as a ratio with no unit. A real number of the same class and shape as the inputs.
- **Errors:** The angle is not finite or is outside its range, or the result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Takes the tangent of the angle.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.pitch_from_angle(0.5));
```

```text
0.546302489844
```

### `polygon_clip_convex`

**In plain words:** Cuts a flat shape to the inside of a convex shape. Use it to find the part of a floor plan that lies in a room outline.

- **Call:** `ricemath.archgeom.polygon_clip_convex(vertices, clip)`; for an error object use `[result, err] = ricemath.archgeom.polygon_clip_convex(vertices, clip)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the ring to cut | at least three points, simple ring |
  | `clip` | real vector `[x1, y1, ...]`, same class | coordinate pairs, L | the convex ring that stays | strictly convex, either direction |

- **Result:** A row vector `[x1, y1, x2, y2, ...]` of the clipped ring, in the class of the inputs. It is empty when nothing remains.
- **Errors:** A ring is not valid, the clip ring is not strictly convex, a coordinate is not finite, or the cut splits the shape in two pieces. It throws `ricemath:archgeom:invalid_input`; an odd count of numbers throws `ricemath:archgeom:size`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Cuts the ring once for each edge of the clip ring (see the Rust function).

**Example:**

```matlab
r = ricemath.archgeom.polygon_clip_convex([0, 0, 4, 0, 4, 4, 0, 4], [1, 1, 3, 1, 3, 3, 1, 3]);
fprintf('%g ', r); fprintf('\n');
```

```text
1 1 3 1 3 3 1 3
```

### `polygon_clip_half_plane`

**In plain words:** Cuts a flat shape at a straight line and keeps the part on the left of the line. Use it to trim a floor plan at a boundary.

- **Call:** `ricemath.archgeom.polygon_clip_half_plane(vertices, line_start, line_end)`; for an error object use `[result, err] = ricemath.archgeom.polygon_clip_half_plane(vertices, line_start, line_end)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the ring to cut | at least three points, simple ring |
  | `line_start` | real vector of two numbers, same class | coordinate pair, L | first point of the line | finite |
  | `line_end` | real vector of two numbers, same class | coordinate pair, L | second point of the line | finite, not equal to `line_start` |

- **Result:** A row vector `[x1, y1, x2, y2, ...]` of the kept ring, in the class of the inputs. It is empty when nothing remains.
- **Errors:** A ring is not valid, the line has zero length, a coordinate is not finite, or the cut gives two pieces. It throws `ricemath:archgeom:invalid_input`; a wrong count of numbers throws `ricemath:archgeom:size`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Keeps the points whose cross product with the line direction is not negative, and adds the crossing points.

**Example:**

```matlab
r = ricemath.archgeom.polygon_clip_half_plane([0, 0, 4, 0, 4, 4, 0, 4], [2, -1], [2, 5]);
fprintf('%g ', r); fprintf('\n');
```

```text
0 0 2 0 2 4 0 4
```

### `polygon_offset`

**In plain words:** Moves every edge of a flat shape out or in by a distance. Use it for a margin around a floor plan.

- **Call:** `ricemath.archgeom.polygon_offset(vertices, distance, miter_limit)`; for an error object use `[result, err] = ricemath.archgeom.polygon_offset(vertices, distance, miter_limit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the ring to offset | at least three points, simple ring |
  | `distance` | real scalar, same class | L | positive moves the edges out for a ring in counter-clockwise order, negative moves them in | finite |
  | `miter_limit` | real scalar, same class | dimensionless | longest corner point as a multiple of the distance; a longer corner is cut | positive |

- **Result:** A row vector `[x1, y1, x2, y2, ...]` of the offset ring, in the class of the inputs.
- **Errors:** A ring is not valid, a value is not finite, the miter limit is not positive, or an edge vanishes, splits or crosses. It throws `ricemath:archgeom:invalid_input`; a wrong count of numbers throws `ricemath:archgeom:size`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Moves each edge along its normal and joins the moved edges at their crossing points.

**Example:**

```matlab
r = ricemath.archgeom.polygon_offset([0, 0, 4, 0, 4, 4, 0, 4], 1, 2);
fprintf('%g ', r); fprintf('\n');
```

```text
-1 -1 5 -1 5 5 -1 5
```

### `polygon_props`

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** `ricemath.archgeom.polygon_props(vertices)`; for an error object use `[result, err] = ricemath.archgeom.polygon_props(vertices)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | pairs of x and y coordinates, L | at least three finite points in boundary order | with nonzero area. Either direction is allowed. Edges must not cross |

- **Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area. One struct with these fields, in this order: `area`, `signed_area`, `perimeter`, `cx`, `cy`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

**Example:**

```matlab
r = ricemath.archgeom.polygon_props([0, 0, 4, 0, 4, 3, 0, 3]);
fprintf('area=%.12g signed_area=%.12g perimeter=%.12g cx=%.12g cy=%.12g\n', r.area, r.signed_area, r.perimeter, r.cx, r.cy);
```

```text
area=12 signed_area=12 perimeter=14 cx=2 cy=1.5
```

### `polygon_triangulate`

**In plain words:** Splits a flat shape into triangles. Use it to find the parts of an L-shaped or other concave plan.

- **Call:** `ricemath.archgeom.polygon_triangulate(vertices)`; for an error object use `[result, err] = ricemath.archgeom.polygon_triangulate(vertices)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the ring to split | at least three points, simple ring |

- **Result:** A T-by-3 double matrix. Each row holds the three 1-based vertex numbers of one triangle. A ring of n points gives n-2 rows.
- **Errors:** A ring is not valid or a coordinate is not finite. It throws `ricemath:archgeom:invalid_input`; an odd count of numbers throws `ricemath:archgeom:size`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Cuts off one ear of the ring at a time (see the Rust function).

**Example:**

```matlab
t = ricemath.archgeom.polygon_triangulate([0, 0, 4, 0, 4, 4, 0, 4]);
fprintf('%d %d %d\n', t');
```

```text
4 1 2
2 3 4
```

### `polygon_volume_under_plane`

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** `ricemath.archgeom.polygon_volume_under_plane(vertices, z0, gx, gy)`; for an error object use `[result, err] = ricemath.archgeom.polygon_volume_under_plane(vertices, z0, gx, gy)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the same range as `polygon_props` | see the meaning |
  | `z0` | real scalar or array, `double` or `single` | L | surface height at the coordinate origin | see the meaning |
  | `gx` | real scalar or array, `double` or `single` | none | `gy` (ratios | no unit), height changes per unit x and y distance |
  | `gy` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |

- **Result:** Signed volume (L³). A real number of the same class and shape as the inputs.
- **Errors:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Multiplies the polygon area by the plane height at its centroid.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.polygon_volume_under_plane([0, 0, 4, 0, 4, 3, 0, 3], 2, 0.1, 0));
```

```text
26.4
```

### `polygon_with_holes_props`

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** `ricemath.archgeom.polygon_with_holes_props(outer, holes)`; for an error object use `[result, err] = ricemath.archgeom.polygon_with_holes_props(outer, holes)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `outer` | real vector `[x1, y1, x2, y2, ...]`, double or single | coordinate pairs, L | the outer boundary | see the meaning |
  | `holes` | cell vector of at most 64 real vectors, same class as `outer` (empty `{}` for none) | list of boundaries, coordinate pairs, L | possibly empty. Each boundary needs at least three finite points and nonzero area | in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing |

- **Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction. One struct with these fields, in this order: `area`, `signed_area`, `perimeter`, `cx`, `cy`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

**Example:**

```matlab
r = ricemath.archgeom.polygon_with_holes_props([0, 0, 10, 0, 10, 10, 0, 10], {[2, 2, 4, 2, 4, 4, 2, 4]});
fprintf('area=%.12g signed_area=%.12g perimeter=%.12g cx=%.12g cy=%.12g\n', r.area, r.signed_area, r.perimeter, r.cx, r.cy);
```

```text
area=96 signed_area=96 perimeter=48 cx=5.08333333333 cy=5.08333333333
```

### `prismoidal_volume`

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** `ricemath.archgeom.prismoidal_volume(a1, am, a2, length)`; for an error object use `[result, err] = ricemath.archgeom.prismoidal_volume(a1, am, a2, length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | real scalar or array, `double` or `single` | none | `am` | `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative |
  | `am` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `a2` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `length` | real scalar or array, `double` or `single` | L | distance between ends | positive |

- **Result:** Volume (L³), exact for a prismoid. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the prismoidal weighted average of the end and middle areas.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.prismoidal_volume(2, 3, 4, 6));
```

```text
18
```

### `rafter_length`

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** `ricemath.archgeom.rafter_length(run, pitch)`; for an error object use `[result, err] = ricemath.archgeom.rafter_length(run, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `run` | real scalar or array, `double` or `single` | L | horizontal reach | positive |
  | `pitch` | real scalar or array, `double` or `single` | ratio, no unit | roof steepness | nonnegative |

- **Result:** Length along the rafter (L). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the length overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Multiplies the run by the slope factor.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.rafter_length(12, 0.5));
```

```text
13.416407865
```

### `ramp_check`

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** `ricemath.archgeom.ramp_check(rise, run, max_slope, max_run_rise)`; for an error object use `[result, err] = ricemath.archgeom.ramp_check(rise, run, max_slope, max_run_rise)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | real scalar or array, `double` or `single` | L | run height gain | positive |
  | `run` | real scalar or array, `double` or `single` | L | horizontal distance | positive |
  | `max_slope` | real scalar or array, `double` or `single` | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | real scalar or array, `double` or `single` | L | your largest run height gain | positive |

- **Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes. One struct with these fields, in this order: `slope_ok`, `rise_ok`, `all_ok`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or positive. A failed comparison returns a false flag, not an error. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Compares rise divided by run and rise with the supplied upper limits.

**Example:**

```matlab
r = ricemath.archgeom.ramp_check(10, 150, 0.0833, 30);
fprintf('slope_ok=%.12g rise_ok=%.12g all_ok=%.12g\n', r.slope_ok, r.rise_ok, r.all_ok);
```

```text
slope_ok=1 rise_ok=1 all_ok=1
```

### `ramp_layout`

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** `ricemath.archgeom.ramp_layout(total_rise, max_slope, max_run_rise, landing)`; for an error object use `[result, err] = ricemath.archgeom.ramp_layout(total_rise, max_slope, max_run_rise, landing)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | real scalar or array, `double` or `single` | L | total height | positive |
  | `max_slope` | real scalar or array, `double` or `single` | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | real scalar or array, `double` or `single` | L | your largest height gain per run | positive |
  | `landing` | real scalar or array, `double` or `single` | L | length of each intermediate landing | nonnegative |

- **Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included. One struct with these fields, in this order: `runs`, `run_rise`, `run_length`, `slope_length`, `total_length`, `angle`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

**Example:**

```matlab
r = ricemath.archgeom.ramp_layout(30, 0.0833, 30, 60);
fprintf('runs=%.12g run_rise=%.12g run_length=%.12g slope_length=%.12g total_length=%.12g angle=%.12g\n', r.runs, r.run_rise, r.run_length, r.slope_length, r.total_length, r.angle);
```

```text
runs=1 run_rise=30 run_length=360.144057623 slope_length=361.391397575 total_length=360.144057623 angle=0.0831081283489
```

### `resultant_slope`

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** `ricemath.archgeom.resultant_slope(running, cross)`; for an error object use `[result, err] = ricemath.archgeom.resultant_slope(running, cross)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `running` | real scalar or array, `double` or `single` | ratio, no unit | slope along the path | see the meaning |
  | `cross` | real scalar or array, `double` or `single` | ratio, no unit | slope across it | see the meaning |

- **Result:** Nonnegative combined slope (ratio, no unit). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or the result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Finds the length of a right triangle whose sides are the two slopes.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.resultant_slope(0.05, 0.02));
```

```text
0.0538516480713
```

### `roof_surface_area`

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** `ricemath.archgeom.roof_surface_area(plan_area, pitch)`; for an error object use `[result, err] = ricemath.archgeom.roof_surface_area(plan_area, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plan_area` | real scalar or array, `double` or `single` | L² | area seen from above | positive |
  | `pitch` | real scalar or array, `double` or `single` | ratio, no unit | roof steepness | nonnegative |

- **Result:** Sloping surface area (L²). A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the area is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Multiplies plan area by the slope factor.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.roof_surface_area(80, 0.75));
```

```text
100
```

### `shadow_angles`

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** `ricemath.archgeom.shadow_angles(altitude, azimuth, wall_azimuth)`; for an error object use `[result, err] = ricemath.archgeom.shadow_angles(altitude, azimuth, wall_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | real scalar or array, `double` or `single` | radians | sun angle above the horizon | from -pi/2 through pi/2 |
  | `azimuth` | real scalar or array, `double` or `single` | radians | sun direction | from -TAU through TAU |
  | `wall_azimuth` | real scalar or array, `double` or `single` | radians | outward wall-normal direction in the same convention | from -TAU through TAU |

- **Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions. One struct with these fields, in this order: `horizontal`, `vertical`, `facing`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, or a result is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

**Example:**

```matlab
r = ricemath.archgeom.shadow_angles(0.7853981634, 0.5235987756, 0);
fprintf('horizontal=%.12g vertical=%.12g facing=%.12g\n', r.horizontal, r.vertical, r.facing);
```

```text
horizontal=0.5235987756 vertical=0.857071947853 facing=1
```

### `slope_factor`

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** `ricemath.archgeom.slope_factor(pitch)`; for an error object use `[result, err] = ricemath.archgeom.slope_factor(pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pitch` | real scalar or array, `double` or `single` | ratio, no unit | rise per unit run | nonnegative |

- **Result:** Length multiplier with no unit. A real number of the same class and shape as the inputs.
- **Errors:** Pitch is not finite or is negative, or the result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Finds the length of a right triangle with sides one and pitch.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.slope_factor(0.75));
```

```text
1.25
```

### `spherical_cap_volume`

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** `ricemath.archgeom.spherical_cap_volume(radius, height)`; for an error object use `[result, err] = ricemath.archgeom.spherical_cap_volume(radius, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | real scalar or array, `double` or `single` | L | sphere radius | positive |
  | `height` | real scalar or array, `double` or `single` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:** Volume (L³); zero height gives zero volume. A real number of the same class and shape as the inputs.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Uses the spherical-cap formula.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.spherical_cap_volume(3, 1));
```

```text
8.37758040957
```

### `spiral_stair_layout`

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** `ricemath.archgeom.spiral_stair_layout(total_rise, max_riser, turn, walkline_radius)`; for an error object use `[result, err] = ricemath.archgeom.spiral_stair_layout(total_rise, max_riser, turn, walkline_radius)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | real scalar or array, `double` or `single` | L | total height | positive |
  | `max_riser` | real scalar or array, `double` or `single` | L | largest step height | positive |
  | `turn` | real scalar or array, `double` or `single` | radians | total rotation | positive with no upper bound |
  | `walkline_radius` | real scalar or array, `double` or `single` | L | distance from the centre to the walking path | positive |

- **Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L). One struct with these fields, in this order: `risers`, `riser`, `treads`, `tread_angle`, `walkline_tread`, `walkline_angle`, `rise_per_turn`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Divides the height into equal risers and the turn among the treads.

**Example:**

```matlab
r = ricemath.archgeom.spiral_stair_layout(100, 8, 3.14159265359, 24);
fprintf('risers=%.12g riser=%.12g treads=%.12g tread_angle=%.12g walkline_tread=%.12g walkline_angle=%.12g rise_per_turn=%.12g\n', r.risers, r.riser, r.treads, r.tread_angle, r.walkline_tread, r.walkline_angle, r.rise_per_turn);
```

```text
risers=13 riser=7.69230769231 treads=12 tread_angle=0.261799387799 walkline_tread=6.28318530718 walkline_angle=0.885886648019 rise_per_turn=184.615384615
```

### `stair_check`

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** `ricemath.archgeom.stair_check(riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max)`; for an error object use `[result, err] = ricemath.archgeom.stair_check(riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `riser` | real scalar or array, `double` or `single` | L | step height | positive |
  | `tread` | real scalar or array, `double` or `single` | L | step depth | positive |
  | `riser_min` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `riser_max` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `tread_min` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `tread_max` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `step_sum_min` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |
  | `step_sum_max` | real scalar or array, `double` or `single` | none | see the plain words above | see the plain words above |

- **Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes. One struct with these fields, in this order: `riser_ok`, `tread_ok`, `step_sum_ok`, `all_ok`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Compares the riser, tread and step sum with inclusive limits.

**Example:**

```matlab
r = ricemath.archgeom.stair_check(7, 11, 4, 7, 10, 11, 17, 18);
fprintf('riser_ok=%.12g tread_ok=%.12g step_sum_ok=%.12g all_ok=%.12g\n', r.riser_ok, r.tread_ok, r.step_sum_ok, r.all_ok);
```

```text
riser_ok=1 tread_ok=1 step_sum_ok=0 all_ok=0
```

### `stair_layout`

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** `ricemath.archgeom.stair_layout(total_rise, max_riser, tread)`; for an error object use `[result, err] = ricemath.archgeom.stair_layout(total_rise, max_riser, tread)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | real scalar or array, `double` or `single` | L | floor-to-floor height | positive |
  | `max_riser` | real scalar or array, `double` or `single` | L | your largest permitted step height | positive |
  | `tread` | real scalar or array, `double` or `single` | L | depth of each tread | positive |

- **Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step. One struct with these fields, in this order: `risers`, `riser`, `treads`, `total_run`, `angle`, `nosing_line`, `step_sum`. Counts and flags (1 for yes, 0 for no) use the same class as the inputs.
- **Errors:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Rounds the required riser count up, then divides the height equally.

**Example:**

```matlab
r = ricemath.archgeom.stair_layout(10, 3, 4);
fprintf('risers=%.12g riser=%.12g treads=%.12g total_run=%.12g angle=%.12g nosing_line=%.12g step_sum=%.12g\n', r.risers, r.riser, r.treads, r.total_run, r.angle, r.nosing_line, r.step_sum);
```

```text
risers=4 riser=2.5 treads=3 total_run=12 angle=0.558599315344 nosing_line=14.1509716981 step_sum=9
```

### `truncated_prism_volume`

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** `ricemath.archgeom.truncated_prism_volume(vertices, heights)`; for an error object use `[result, err] = ricemath.archgeom.truncated_prism_volume(vertices, heights)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | real vector `[x1, y1, x2, y2, ...]`, double or single | exactly three x and y pairs, L | finite points forming a nonzero-area triangle | see the meaning |
  | `heights` | real vector (row-major grid, or three values), double or single | exactly three values, L | finite heights at the corresponding corners | with either sign allowed |

- **Result:** Signed volume (L³). A real number of the same class and shape as the inputs.
- **Errors:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. It throws `ricemath:archgeom:invalid_input` or `ricemath:archgeom:not_finite`. Correct the input that the message names, or catch the error as shown in [Errors](#errors).
- **Method:** Multiplies the triangle area by the mean of its three corner heights.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.archgeom.truncated_prism_volume([0, 0, 4, 0, 0, 3], [1, 2, 3]));
```

```text
12
```

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `ricemath.archgeom.winder_tread(1, 1, 3, 1.5)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite. Give all inputs as `single` to compute in single precision. | narrow_width, walkline_width and wide_width are L; area is L². Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.flight_clear_height(3, 4, 2, 5)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite. Give all inputs as `single` to compute in single precision. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.winder_clear_height(2, 3, 1, 5)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite. Give all inputs as `single` to compute in single precision. | Vertical clear height in L. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.headroom_opening_start(3, 4, 5, 2)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite. Give all inputs as `single` to compute in single precision. | Distance from the first riser in L; it can exceed total_run. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.stair_landings(3, 0.2, 1.6, 0.3, 1)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite. Give all inputs as `single` to compute in single precision. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.rafter_cuts(0.5, 0.75)` | pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite. Give all inputs as `single` to compute in single precision. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.hip_roof_framing(10, 6, 0.75, 2)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite. Give all inputs as `single` to compute in single precision. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.overhang_fins_shade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)` | Give projection, gap, left and right first, then fin_projection. All are L; projection is positive and the other four are nonnegative. Give positive window dimensions in L. For the grid, follow with nonnegative spacing_x and spacing_y in L, then positive whole columns and rows. End with vertical_angle in [0, pi/2) and horizontal_angle in (-pi/2, pi/2), in radians. All numbers must be finite. Give all inputs as `single` to compute in single precision. | Shaded fraction in [0, 1], including overlap only once. Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |
| `ricemath.archgeom.window_grid_shade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)` | Give projection, gap, left and right first, then fin_projection. All are L; projection is positive and the other four are nonnegative. Give positive window dimensions in L. For the grid, follow with nonnegative spacing_x and spacing_y in L, then positive whole columns and rows. End with vertical_angle in [0, pi/2) and horizontal_angle in (-pi/2, pi/2), in radians. All numbers must be finite. Give all inputs as `single` to compute in single precision. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Framing returns a struct of kind, count and length vectors; grid shading returns cells and total. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

- **Uncertain inputs:** give `vertices` and `heights` as struct arrays with the fields `value` and `std_dev` (one element for each number), or mix them with plain number arrays. The result is a struct with `value`, `std_dev`, `gradient` (9 numbers) and `unavailable`.

### Examples

```matlab
r = ricemath.archgeom.winder_tread(1, 1, 3, 1.5); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.flight_clear_height(3, 4, 2, 5); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.winder_clear_height(2, 3, 1, 5); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.headroom_opening_start(3, 4, 5, 2); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.stair_landings(3, 0.2, 1.6, 0.3, 1); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.rafter_cuts(0.5, 0.75); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.hip_roof_framing(10, 6, 0.75, 2); fprintf('%s\n', jsonencode(r));
r = ricemath.archgeom.overhang_fins_shade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2); fprintf('%s\n', jsonencode(r));
```

```text
{"narrow_width":1.092604979687581,"walkline_width":2.731512449218952,"wide_width":4.370419918750324,"area":8.194537347656857}
{"vertical":3.5,"normal":2.8}
3.5
4
{"risers":15,"flights":2,"landings":1,"risers_longest":8,"risers_shortest":7,"riser":0.2,"landing_height":1.6,"total_run":4.9}
{"backing_a":0.25068692312303456,"backing_b":0.522710087975713,"side_cut_a":1.0331130737016903,"side_cut_b":0.6947382761967031}
{"kind":[0,1,2],"count":[4,4,8],"length":[3.75,4.802343178074636,2.5]}
0.22124281829231594
```








```matlab
r = ricemath.archgeom.window_grid_shade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2); fprintf('%s\n', jsonencode(r));
```

```text
{"cells":[1.092604979687581,1.3274569097538956],"total":2.4200618894414767}
```

## Uncertain inputs

Use this section when your inputs are measured and you know how far each can be wrong. The plain call and the call with uncertain inputs sit side by side:

```matlab
% Plain call: numbers in, one number out.
angle = ricemath.archgeom.pitch_angle(1, 2);

% Same call with a measured rise and run. Each measured input is a scalar struct
% with the fields value and std_dev (one standard deviation, in the unit of the input).
m = @(value, deviation) struct('value', value, 'std_dev', deviation);
r = ricemath.archgeom.pitch_angle(m(1, 0.01), m(2, 0.02));
fprintf('%.12g %.12g\n', r.value, r.std_dev);
fprintf('%.12g %.12g\n', r.gradient);
```

```text
0.463647609001 0.00565685424949
0.4 -0.2
```

- **Plain calls do not change.** A call with only numbers has the same signature, result class, result bits and errors as before.
- **Inputs are independent.** Each std_dev is a separate measurement error. The std_dev of the result is the square root of the sum of (gradient times std_dev) squared over all inputs. This holds for the call above and for every call with measured structs.
- A plain number can be mixed with structs, in the same argument order. A plain number has std_dev 0. Arguments must be scalars. A struct array is an error that asks for a scalar struct.
- The result is a struct with `value`, `std_dev`, `gradient` and `unavailable`. For a function with several outputs, the first three hold one field for each output. `gradient` holds the partial derivatives of an output with respect to each input, in argument order. `value` has the same bits as the plain call.
- A negative, infinite or NaN `std_dev` is an error that names `std_dev`.
- If the nominal input is within two standard deviations of its range limit, or of a seam, the call gives the result and a warning with the identifier `ricemath:archgeom:near_limit`. The warning names the input.
- An output that has no usable std_dev holds NaN in `value` and `std_dev`. The struct `unavailable` has one field for it, with the reason. If no output remains, the call is an error.

### Linked inputs

If two inputs share one error, they are not independent. Use the gradient and add the linked term yourself:

```matlab
r = ricemath.archgeom.rafter_length(m(12, 0.1), m(0.75, 0.01));
u = [0.1, 0.01];
c = [1, 0.5; 0.5, 1];            % correlation of run and pitch
variance = (r.gradient .* u) * c * (r.gradient .* u)';
linked_std_dev = sqrt(variance);
```

The sum is g(i) g(j) u(i) u(j) c(i,j) over all pairs. With c equal to the identity matrix it gives `r.std_dev`.

### Uncertain handles in other RiceMath libraries

A RiceMath Uncertain handle that is stored as a `double` is only a number in MATLAB. The gateway cannot tell it from any other number. Pass a struct with `value` and `std_dev` instead.

## Errors

- A call without an error output throws an error. A call with two outputs, `[result, err] = ...`, returns `result = []` and a struct `err` (empty `[]` on success).
- The struct has the fields `status`, `kind_name`, `field`, `reason` and `message`.
- The thrown identifiers are `ricemath:archgeom:invalid_input` (a value is outside its limits), `ricemath:archgeom:not_finite` (an input or result is not finite), `ricemath:archgeom:null_pointer`, `ricemath:archgeom:panic` and `ricemath:archgeom:unknown_error`.
- Wrong sizes, classes or call forms throw `ricemath:archgeom:size`, `ricemath:archgeom:invalid_input` or `ricemath:archgeom:usage`.
- Catch one with `try ... catch e; disp(e.identifier); end`.
- With several elements, the call stops at the first element that fails.

## Number types

- Inputs must be all `double` or all `single`. The result has the same class. `single` uses 32-bit float calculations. `double` uses 64-bit.
- Integer, sparse, complex and mixed-class inputs fail.
- **MATLAB and Octave differ** in the build (`mex` or `mkoctfile`) and in the install (Octave uses `pkg`; MATLAB uses `addpath`). The calls and results are the same.

## Accuracy

The binding copies the results of the Rust library and does not calculate again. The tests compare the bits of each result with the native Rust result for `double` and `single`, with `num2hex`. The largest difference is zero bits. The results are as close to exact real arithmetic as the Rust library is; see [the validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json).

## Release notes

- Build the MATLAB and Octave binding from a checkout, as described in [Install](#install).
- The version in the checkout is 0.1.2.

See the full list of changes in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Whole task functions

`ricemath.archgeom.roof_areas(kind, length, width, pitch, overhang)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`ricemath.archgeom.stair_design(total_rise, max_riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, opening_height, min_clear)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (has_opening_start is false and opening_start is NaN for a single riser). Inputs broadcast as for the other wrappers; single inputs compute in single precision.

## Technical notes

### Status

The unpublished `matlab/` binding calls Rust through the C library and one MEX gateway. The local Octave binary package is host-specific. No File Exchange upload has been made.

### Build with Octave

From the repository root, with Rust, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-capi
mkdir -p target/matlab
mkoctfile --mex -std=c99 -Wall -Wextra -Werror -Icapi/include -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_archgeom_mex
```

In Octave, from the repository root:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
fprintf('%s\n', ricemath.archgeom.version());
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', ...
                                    ['ricemath_archgeom_mex.', mexext()]));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
clear ricemath_archgeom_mex ricemath_archgeom_call;
pkg('load', 'ricemath-archgeom');
assert(ricemath.archgeom.rafter_length(3, 0) == 3);
```

`build_pkg(out_dir, mex_file)` writes `ricemath-archgeom-0.1.2.tar.gz` outside the repository and cleans its temporary staging folder. The archive contains `DESCRIPTION`, an `INDEX` from the gateway function list, `gateway-source/`, both
licences and MIT `COPYING`. Its `inst/` contains the generated namespace, call helper and prebuilt MEX binary; installation does not compile the included source. Rebuild for each target host. Remove with `pkg unload ricemath-archgeom` and
`pkg uninstall -local ricemath-archgeom`. The package test uses a temporary prefix and list file.

### Build with MATLAB

Build the Rust static library as above, then use a supported C compiler in MATLAB. For a Linux host, from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_arch_geom_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_archgeom_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust libraries and system link flags for other platforms. This build needs a MATLAB licence. MATLAB `checkcode` and build verification are checks that you can run. MATLAB uses source folders and its own MEX binary;
`pkg` is Octave-only.

### API

Calls use `ricemath.archgeom`; the table lists double C exports. Single inputs select `_f32` twins. List computing functions with `ricemath_archgeom_mex('functions')`. `version()` calls `rm_archgeom_version` and returns text.
`rm_archgeom_error_kind` and `rm_archgeom_error_kind_name` decode failures internally and have no MATLAB wrappers.

Numeric inputs must be real, full arrays, all `double` or all `single`; mixed classes, integers, sparse and complex arrays fail. Scalars broadcast; nonscalars require identical shapes. Results preserve that shape and floating class,
including counts and flags (0/1). Structured results are one struct with array fields.

Lengths use one caller-chosen unit; areas and volumes use its square and cube. Angles are radians; pitches and slopes are rise/run ratios. All limits are caller inputs, with no building-code or design-code values supplied.

Polygon inputs are row/column vectors `[x1, y1, x2, y2, ...]`; self-intersection is not checked. `holes` is a cell vector of at most 64 same-class rings (empty means none). Grid heights are row-major with same-class integer `columns`. A
truncated prism takes six coordinates and three heights. Slice calls return one result; other numeric arguments must be scalars.

| C export (double) | MATLAB call | Arguments in order | Result fields or value |
|---|---|---|---|
| `rm_archgeom_arc_from_chord_rise` | `ricemath.archgeom.arc_from_chord_rise(...)` | `chord, rise` | radius, angle, chord, rise, arc_length, area |
| `rm_archgeom_arc_from_radius_angle` | `ricemath.archgeom.arc_from_radius_angle(...)` | `radius, angle` | radius, angle, chord, rise, arc_length, area |
| `rm_archgeom_average_end_area_volume` | `ricemath.archgeom.average_end_area_volume(...)` | `a1, a2, length` | numeric value |
| `rm_archgeom_cone_frustum_volume` | `ricemath.archgeom.cone_frustum_volume(...)` | `r1, r2, height` | numeric value |
| `rm_archgeom_curved_ramp_slopes` | `ricemath.archgeom.curved_ramp_slopes(...)` | `rise, turn, centre_radius, width` | inner, centre, outer, centre_length |
| `rm_archgeom_fin_shade` | `ricemath.archgeom.fin_shade(...)` | `projection, gap, width, horizontal_angle` | numeric value |
| `rm_archgeom_finite_overhang_shade` | `ricemath.archgeom.finite_overhang_shade(...)` | `projection, gap, left, right, width, height, vertical_angle, horizontal_angle` | numeric value |
| `rm_archgeom_frustum_volume` | `ricemath.archgeom.frustum_volume(...)` | `a1, a2, height` | numeric value |
| `rm_archgeom_gable_end_area` | `ricemath.archgeom.gable_end_area(...)` | `span, pitch` | numeric value |
| `rm_archgeom_grid_volume` | `ricemath.archgeom.grid_volume(...)` | `heights, columns, dx, dy, datum` | numeric value |
| `rm_archgeom_hip_valley` | `ricemath.archgeom.hip_valley(...)` | `rise, pitch_a, pitch_b` | plan_length, length, pitch, plan_angle, dihedral |
| `rm_archgeom_hip_valley_at_corner` | `ricemath.archgeom.hip_valley_at_corner(...)` | `rise, pitch_a, pitch_b, corner` | plan_length, length, pitch, plan_angle, dihedral |
| `rm_archgeom_overhang_projection` | `ricemath.archgeom.overhang_projection(...)` | `gap, height, vertical_angle, fraction` | numeric value |
| `rm_archgeom_overhang_shade` | `ricemath.archgeom.overhang_shade(...)` | `projection, gap, height, vertical_angle` | numeric value |
| `rm_archgeom_pitch_angle` | `ricemath.archgeom.pitch_angle(...)` | `rise, run` | numeric value |
| `rm_archgeom_pitch_from_angle` | `ricemath.archgeom.pitch_from_angle(...)` | `angle` | numeric value |
| `rm_archgeom_polygon_clip_convex` | `ricemath.archgeom.polygon_clip_convex(...)` | `vertices, clip` | row vector of the ring |
| `rm_archgeom_polygon_clip_half_plane` | `ricemath.archgeom.polygon_clip_half_plane(...)` | `vertices, line_start, line_end` | row vector of the ring |
| `rm_archgeom_polygon_offset` | `ricemath.archgeom.polygon_offset(...)` | `vertices, distance, miter_limit` | row vector of the ring |
| `rm_archgeom_polygon_props` | `ricemath.archgeom.polygon_props(...)` | `vertices` | area, signed_area, perimeter, cx, cy |
| `rm_archgeom_polygon_triangulate` | `ricemath.archgeom.polygon_triangulate(...)` | `vertices` | triangle index matrix |
| `rm_archgeom_polygon_volume_under_plane` | `ricemath.archgeom.polygon_volume_under_plane(...)` | `vertices, z0, gx, gy` | numeric value |
| `rm_archgeom_polygon_with_holes_props` | `ricemath.archgeom.polygon_with_holes_props(...)` | `outer, holes` | area, signed_area, perimeter, cx, cy |
| `rm_archgeom_prismoidal_volume` | `ricemath.archgeom.prismoidal_volume(...)` | `a1, am, a2, length` | numeric value |
| `rm_archgeom_rafter_length` | `ricemath.archgeom.rafter_length(...)` | `run, pitch` | numeric value |
| `rm_archgeom_ramp_check` | `ricemath.archgeom.ramp_check(...)` | `rise, run, max_slope, max_run_rise` | slope_ok, rise_ok, all_ok |
| `rm_archgeom_ramp_layout` | `ricemath.archgeom.ramp_layout(...)` | `total_rise, max_slope, max_run_rise, landing` | runs, run_rise, run_length, slope_length, total_length, angle |
| `rm_archgeom_resultant_slope` | `ricemath.archgeom.resultant_slope(...)` | `running, cross` | numeric value |
| `rm_archgeom_roof_surface_area` | `ricemath.archgeom.roof_surface_area(...)` | `plan_area, pitch` | numeric value |
| `rm_archgeom_shadow_angles` | `ricemath.archgeom.shadow_angles(...)` | `altitude, azimuth, wall_azimuth` | horizontal, vertical, facing |
| `rm_archgeom_slope_factor` | `ricemath.archgeom.slope_factor(...)` | `pitch` | numeric value |
| `rm_archgeom_spherical_cap_volume` | `ricemath.archgeom.spherical_cap_volume(...)` | `radius, height` | numeric value |
| `rm_archgeom_spiral_stair_layout` | `ricemath.archgeom.spiral_stair_layout(...)` | `total_rise, max_riser, turn, walkline_radius` | risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn |
| `rm_archgeom_stair_check` | `ricemath.archgeom.stair_check(...)` | `riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max` | riser_ok, tread_ok, step_sum_ok, all_ok |
| `rm_archgeom_stair_layout` | `ricemath.archgeom.stair_layout(...)` | `total_rise, max_riser, tread` | risers, riser, treads, total_run, angle, nosing_line, step_sum |
| `rm_archgeom_truncated_prism_volume` | `ricemath.archgeom.truncated_prism_volume(...)` | `vertices, heights` | numeric value |
| `rm_archgeom_version` | `ricemath.archgeom.version()` | none | version text |

### Error forms

`result = ricemath.archgeom.rafter_length(2, 0)` returns a result or throws. `[result, err] = ricemath.archgeom.rafter_length(2, -1)` returns `result = []` and an error struct; success returns `err = []`. Broadcast calls stop at the first
failing element and discard the result. Errors contain `status`, `kind_name`, `field`, `reason`, `message`. Optional `expected`, `found`, `index`, `expected_value`, `found_value` follow C detail presence flags; integer details are `uint64`.
See [C error details](c-api.md). Status is kind + 256 * (C argument position + 1), or kind alone without an argument. Hidden lengths count.

Thrown core identifiers have prefix `ricemath:archgeom:` and suffix `invalid_input`, `not_finite`, `null_pointer`, `panic`, `unknown_error`. Gateway failures throw in both output forms: `size` for dimensions/vector lengths, `invalid_input`
for types/precision, `usage` for commands/arity.

### Bits

The gateway copies Rust/C results without recomputation: `single` uses f32, `double` f64, and transcendental functions use core `libm`. Native replay checks `num2hex` in both classes, structured fields, counts, flags, status codes and error
fields; slice/broadcast tests also run. No fixtures change. See [validation](validation-report.json) for oracle bounds; matching native bits does not imply exact real arithmetic.

### Lint and tests

Run the complete gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate checks generation with `python3 -I tools/matlab/gen_mex.py --check`, then runs available `mh_lint --brief matlab` and `mh_metric --ci matlab`. Gateway C lint uses C99 and `-Wall -Wextra -Werror`; C-library checks also use available
clang-tidy and cppcheck. Generated wrappers have local lint exclusions. Exceptions use `% mh:ignore_style -- reason` on the smallest line; this row needs none.

The Octave step builds the gateway with the command above and creates a native Rust fixture-results stream. To run that step separately after the build:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --quiet --eval "addpath('matlab/src', 'matlab/generated', 'matlab/tests', 'target/matlab'); run_tests"
```

`matlab/tests/run_tests.m` runs errors, shapes, native replay, documentation and package tests in under one minute. `test_docs.m` checks script text, output lines and function coverage, including a changed-output failure naming its line.
`test_pkg.m` builds, installs with a temporary prefix/list, removes source paths, loads, calls and uninstalls the package. `onCleanup` restores paths and removes temporary folders even on failure.

#### Example

Run from the repository root after adding the binding folders: `eval(fileread('matlab/examples/example.m'))`.

```matlab
%EXAMPLE  Geometry calls with caller-chosen units and limits.
angle = ricemath.archgeom.pitch_angle(6, 12);
fprintf('pitch angle: %.12g radians\n', angle);
stairs = ricemath.archgeom.stair_layout(10, 3, 4);
fprintf('stairs: %.12g risers, %.12g run\n', stairs.risers, stairs.total_run);
polygon = ricemath.archgeom.polygon_props([0, 0, 4, 0, 4, 3, 0, 3]);
fprintf('polygon: %.12g area, %.12g perimeter\n', polygon.area, polygon.perimeter);
volume = ricemath.archgeom.prismoidal_volume(2, 3, 4, 6);
fprintf('volume: %.12g\n', volume);
arc = ricemath.archgeom.arc_from_chord_rise(4, 2);
fprintf('arc: %.12g radius, %.12g length\n', arc.radius, arc.arc_length);
[result, err] = ricemath.archgeom.rafter_length(2, -1);
fprintf('error: %.12g, %s\n', err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
pitch angle: 0.463647609001 radians
stairs: 4 risers, 12 run
polygon: 12 area, 14 perimeter
volume: 18
arc: 2 radius, 6.28318530718 length
error: 513, invalid input pitch: must be finite and not negative
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
