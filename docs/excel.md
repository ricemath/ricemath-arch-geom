# ARCHGEOM, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

You use the library in Excel cells as `=ARCHGEOM.<FUNCTION>(...)`. Excel has two add-ins that give the same functions. See [Which add-in to choose](#which-add-in-to-choose).

## Install

- **Office add-in** (Excel on the web, Mac and Windows): build it from a checkout and sideload it. The steps are in [Build and sideload](#build-and-sideload). It needs Node and a local HTTPS server.
- **XLL add-in** (64-bit Excel for Windows only): build one file, `ricemath_archgeom.xll`, and add it in Excel. See [the XLL page](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel-xll.md).
- Neither add-in is in a store or a package registry. Build from a checkout of the repository.
- There is no import line. After the add-in loads, type the formula in a cell.

### Which add-in to choose

- Choose the Office add-in if you use Excel on the web or on a Mac, or if you want an add-in that Office loads from a web address.
- Choose the XLL for Windows desktop Excel when you want no web server.
- Load only one of them in Excel. Both use the same names.

## Quick start

Type this formula in a cell. It gets a result:

```excel
=ARCHGEOM.RAFTER_LENGTH(12, 0.5)
```

```text
13.416407865
```

This formula shows an error. The run is zero, so the cell shows `#NUM!`:

```excel
=ARCHGEOM.PITCH_ANGLE(1, 0)
```

```text
#NUM! invalid input run: must be finite and greater than 0
```

## Functions

The cell formulas use these names. Angles are in radians. Lengths use one unit that you choose; areas and volumes use its square and cube. Pitch and slope are rise divided by run. The add-in checks no limit of a building code; a check function compares with the limits that you give. A function with several results fills one row of cells (a spill). A function that reads points takes a range with one point (x, y) in each row, or an array constant such as `{0,0;4,0;4,3}`. Excel uses double precision only.
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite.

- [`ARC_FROM_CHORD_RISE`](#arc_from_chord_rise)
- [`ARC_FROM_RADIUS_ANGLE`](#arc_from_radius_angle)
- [`AVERAGE_END_AREA_VOLUME`](#average_end_area_volume)
- [`CONE_FRUSTUM_VOLUME`](#cone_frustum_volume)
- [`CURVED_RAMP_SLOPES`](#curved_ramp_slopes)
- [`FIN_SHADE`](#fin_shade)
- [`FINITE_OVERHANG_SHADE`](#finite_overhang_shade)
- [`FRUSTUM_VOLUME`](#frustum_volume)
- [`GABLE_END_AREA`](#gable_end_area)
- [`GRID_VOLUME`](#grid_volume)
- [`HIP_VALLEY`](#hip_valley)
- [`HIP_VALLEY_AT_CORNER`](#hip_valley_at_corner)
- [`OVERHANG_PROJECTION`](#overhang_projection)
- [`OVERHANG_SHADE`](#overhang_shade)
- [`PITCH_ANGLE`](#pitch_angle)
- [`PITCH_FROM_ANGLE`](#pitch_from_angle)
- [`POLYGON_CLIP_CONVEX`](#polygon_clip_convex)
- [`POLYGON_CLIP_HALF_PLANE`](#polygon_clip_half_plane)
- [`POLYGON_OFFSET`](#polygon_offset)
- [`POLYGON_PROPS`](#polygon_props)
- [`POLYGON_TRIANGULATE`](#polygon_triangulate)
- [`POLYGON_VOLUME_UNDER_PLANE`](#polygon_volume_under_plane)
- [`POLYGON_WITH_HOLES_PROPS`](#polygon_with_holes_props)
- [`PRISMOIDAL_VOLUME`](#prismoidal_volume)
- [`RAFTER_LENGTH`](#rafter_length)
- [`RAMP_CHECK`](#ramp_check)
- [`RAMP_LAYOUT`](#ramp_layout)
- [`RESULTANT_SLOPE`](#resultant_slope)
- [`ROOF_AREAS`](#roof_areas)
- [`ROOF_SURFACE_AREA`](#roof_surface_area)
- [`SHADOW_ANGLES`](#shadow_angles)
- [`SLOPE_FACTOR`](#slope_factor)
- [`SPHERICAL_CAP_VOLUME`](#spherical_cap_volume)
- [`SPIRAL_STAIR_LAYOUT`](#spiral_stair_layout)
- [`STAIR_CHECK`](#stair_check)
- [`STAIR_DESIGN`](#stair_design)
- [`STAIR_LAYOUT`](#stair_layout)
- [`TRUNCATED_PRISM_VOLUME`](#truncated_prism_volume)

### `ARC_FROM_CHORD_RISE`

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** `=ARCHGEOM.ARC_FROM_CHORD_RISE(chord, rise)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `chord` | number | L | Positive finite chord length | Positive finite chord length |
  | `rise` | number | L | Positive finite rise length | Positive finite rise length |

- **Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). The result is one row that spills into 6 cells, in this order: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or positive, or a result is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```excel
=ARCHGEOM.ARC_FROM_CHORD_RISE(10, 2)
```

```text
7.25 | 1.52202550845 | 10 | 2 | 11.0346849363 | 13.7507328939
```

### `ARC_FROM_RADIUS_ANGLE`

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** `=ARCHGEOM.ARC_FROM_RADIUS_ANGLE(radius, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | L | Positive finite radius length | Positive finite radius length |
  | `angle` | number | radians | Finite angle in (0 | Finite angle in (0, 2*pi) radians |

- **Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). The result is one row that spills into 6 cells, in this order: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, or a result is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```excel
=ARCHGEOM.ARC_FROM_RADIUS_ANGLE(5, 1.5707963268)
```

```text
5 | 1.5707963268 | 7.07106781188 | 1.46446609408 | 7.853981634 | 7.134954085
```

### `AVERAGE_END_AREA_VOLUME`

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** `=ARCHGEOM.AVERAGE_END_AREA_VOLUME(a1, a2, length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `a2` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `length` | number | L | Positive finite length | Positive finite length |

- **Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length. One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Multiplies the mean of the end areas by the length.

**Example:**

```excel
=ARCHGEOM.AVERAGE_END_AREA_VOLUME(2, 4, 6)
```

```text
18
```

### `CONE_FRUSTUM_VOLUME`

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** `=ARCHGEOM.CONE_FRUSTUM_VOLUME(r1, r2, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r1` | number | see the limits | Finite nonnegative radius length | Finite nonnegative radius length |
  | `r2` | number | see the limits | Finite nonnegative radius length | Finite nonnegative radius length |
  | `height` | number | L | Positive finite height length | Positive finite height length |

- **Result:** Volume (L³). One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the circular cone-frustum formula.

**Example:**

```excel
=ARCHGEOM.CONE_FRUSTUM_VOLUME(2, 1, 3)
```

```text
21.9911485751
```

### `CURVED_RAMP_SLOPES`

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** `=ARCHGEOM.CURVED_RAMP_SLOPES(rise, turn, centre_radius, width)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | Positive finite rise length | Positive finite rise length |
  | `turn` | number | radians | Positive finite turn in radians | Positive finite turn in radians |
  | `centre_radius` | number | L | Positive finite centre radius length | Positive finite centre radius length |
  | `width` | number | L | Positive finite width length | Positive finite width length, less than twice centre_radius |

- **Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L). The result is one row that spills into 4 cells, in this order: `inner`, `centre`, `outer`, `centre_length`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, or a result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

**Example:**

```excel
=ARCHGEOM.CURVED_RAMP_SLOPES(3, 1.5707963268, 10, 4)
```

```text
0.238732414637 | 0.19098593171 | 0.159154943091 | 15.9918763761
```

### `FIN_SHADE`

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** `=ARCHGEOM.FIN_SHADE(projection, gap, width, horizontal_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | number | L | Positive finite projection length | Positive finite projection length |
  | `gap` | number | L | Finite nonnegative gap length | Finite nonnegative gap length |
  | `width` | number | L | Positive finite width length | Positive finite width length |
  | `horizontal_angle` | number | radians | Finite angle in (-pi/2 | Finite angle in (-pi/2, pi/2) radians |

- **Result:** Shaded width fraction, from 0 through 1, with no unit. One number in the cell.
- **Errors:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

**Example:**

```excel
=ARCHGEOM.FIN_SHADE(1, 0.5, 3, 0.5235987756)
```

```text
0.025783423064
```

### `FINITE_OVERHANG_SHADE`

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** `=ARCHGEOM.FINITE_OVERHANG_SHADE(overhang, width, height, vertical_angle, horizontal_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `overhang` | range (cells or array constant) | `FiniteOverhang` | Four finite lengths: projection > 0 | Four finite lengths: projection > 0, gap >= 0, left >= 0, right >= 0; row by row |
  | `width` | number | see the limits | Positive finite window width length | Positive finite window width length |
  | `height` | number | see the limits | Positive finite window height length | Positive finite window height length |
  | `vertical_angle` | number | radians | Finite profile angle in [0 | Finite profile angle in [0, pi/2) radians |
  | `horizontal_angle` | number | radians | Finite angle in (-pi/2 | Finite angle in (-pi/2, pi/2) radians |

- **Result:** Shaded window area fraction, from 0 through 1, with no unit. One number in the cell.
- **Errors:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Integrates the clipped shadow height across the window width.

**Example:**

```excel
=ARCHGEOM.FINITE_OVERHANG_SHADE({2,0.5,1,1}, 4, 4, 0.7853981634, 0.2617993878)
```

```text
0.375000000003
```

### `FRUSTUM_VOLUME`

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** `=ARCHGEOM.FRUSTUM_VOLUME(a1, a2, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `a2` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `height` | number | L | Positive finite height length | Positive finite height length |

- **Result:** Volume (L³). One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

**Example:**

```excel
=ARCHGEOM.FRUSTUM_VOLUME(4, 9, 3)
```

```text
19
```

### `GABLE_END_AREA`

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** `=ARCHGEOM.GABLE_END_AREA(span, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `span` | number | L | Positive finite span length | Positive finite span length |
  | `pitch` | number | ratio, no unit | Finite nonnegative rise/run ratio | Finite nonnegative rise/run ratio |

- **Result:** Gable triangle area (L²). One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the area is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the triangle area with the rise implied by half the span.

**Example:**

```excel
=ARCHGEOM.GABLE_END_AREA(24, 0.5)
```

```text
72
```

### `GRID_VOLUME`

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** `=ARCHGEOM.GRID_VOLUME(heights, columns, dx, dy, datum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heights` | range (cells or array constant) | L | Finite heights in length units | Finite heights in length units, row by row; at least two rows and columns |
  | `columns` | number | count | Finite whole column count in [2 | Finite whole column count in [2, 4294967295]; divides the height count |
  | `dx` | number | see the limits | Positive finite spacing along rows | Positive finite spacing along rows, in length units |
  | `dy` | number | see the limits | Positive finite spacing between rows | Positive finite spacing between rows, in length units |
  | `datum` | number | L | Finite datum height in length units | Finite datum height in length units |

- **Result:** Signed volume (L³). One number in the cell.
- **Errors:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

**Example:**

```excel
=ARCHGEOM.GRID_VOLUME({1,2,3;2,3,4}, 3, 2, 2, 1)
```

```text
12
```

### `HIP_VALLEY`

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** `=ARCHGEOM.HIP_VALLEY(rise, pitch_a, pitch_b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | Positive finite rise length | Positive finite rise length |
  | `pitch_a` | number | see the limits | Positive finite rise/run ratio | Positive finite rise/run ratio |
  | `pitch_b` | number | see the limits | Positive finite rise/run ratio | Positive finite rise/run ratio |

- **Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). The result is one row that spills into 5 cells, in this order: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or positive, or a result is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

**Example:**

```excel
=ARCHGEOM.HIP_VALLEY(5, 0.5, 0.75)
```

```text
12.0185042515 | 13.0170827932 | 0.416025147169 | 0.982793723247 | 0.773397011099
```

### `HIP_VALLEY_AT_CORNER`

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** `=ARCHGEOM.HIP_VALLEY_AT_CORNER(rise, pitch_a, pitch_b, corner)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | Positive finite rise length | Positive finite rise length |
  | `pitch_a` | number | see the limits | Positive finite rise/run ratio | Positive finite rise/run ratio |
  | `pitch_b` | number | see the limits | Positive finite rise/run ratio | Positive finite rise/run ratio |
  | `corner` | number | radians | Finite interior angle in (0 | Finite interior angle in (0, pi) radians |

- **Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). The result is one row that spills into 5 cells, in this order: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, or a checked calculation is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Solves the roof-plane intersection at the supplied corner angle.

**Example:**

```excel
=ARCHGEOM.HIP_VALLEY_AT_CORNER(5, 0.5, 0.75, 1.0471975512)
```

```text
16.7774098561 | 17.5066125073 | 0.29801978034 | 0.638559696101 | 0.950375422311
```

### `OVERHANG_PROJECTION`

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** `=ARCHGEOM.OVERHANG_PROJECTION(gap, height, vertical_angle, fraction)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gap` | number | L | Finite nonnegative gap length | Finite nonnegative gap length |
  | `height` | number | L | Positive finite height length | Positive finite height length |
  | `vertical_angle` | number | radians | Finite profile angle in (0 | Finite profile angle in (0, pi/2) radians |
  | `fraction` | number | no unit | Finite unitless fraction in [0 | Finite unitless fraction in [0, 1] |

- **Result:** Required projection (L) for an overhang whose side ends do not affect shade. One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the projection is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

**Example:**

```excel
=ARCHGEOM.OVERHANG_PROJECTION(0.5, 4, 0.7853981634, 0.5)
```

```text
2.49999999999
```

### `OVERHANG_SHADE`

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** `=ARCHGEOM.OVERHANG_SHADE(projection, gap, height, vertical_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | number | L | Positive finite projection length | Positive finite projection length |
  | `gap` | number | L | Finite nonnegative gap length | Finite nonnegative gap length |
  | `height` | number | L | Positive finite height length | Positive finite height length |
  | `vertical_angle` | number | radians | Finite profile angle in [0 | Finite profile angle in [0, pi/2) radians |

- **Result:** Shaded height fraction, from 0 through 1, with no unit. One number in the cell.
- **Errors:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

**Example:**

```excel
=ARCHGEOM.OVERHANG_SHADE(2, 0.5, 4, 0.7853981634)
```

```text
0.375000000003
```

### `PITCH_ANGLE`

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** `=ARCHGEOM.PITCH_ANGLE(rise, run)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | The rise | The rise, not negative, in the unit of the run |
  | `run` | number | L | The horizontal run | The horizontal run, greater than 0, in the unit of the rise |

- **Result:** Slope angle in radians. One number in the cell.
- **Errors:** An input is not finite or is outside its range. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the two-input inverse tangent of rise and run.

**Example:**

```excel
=ARCHGEOM.PITCH_ANGLE(6, 12)
```

```text
0.463647609001
```

### `PITCH_FROM_ANGLE`

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** `=ARCHGEOM.PITCH_FROM_ANGLE(angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | number | radians | The slope angle in radians | The slope angle in radians, in [0, pi/2) |

- **Result:** Pitch as a ratio with no unit. One number in the cell.
- **Errors:** The angle is not finite or is outside its range, or the result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Takes the tangent of the angle.

**Example:**

```excel
=ARCHGEOM.PITCH_FROM_ANGLE(0.5)
```

```text
0.546302489844
```

### `POLYGON_CLIP_CONVEX`

**In plain words:** Cuts a flat shape to the inside of a convex clip shape. Use it to keep the part of a floor that lies in a zone.

- **Call:** `=ARCHGEOM.POLYGON_CLIP_CONVEX(vertices, clip)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | coordinate pairs, L | Polygon corners, one x, y pair per row | Finite coordinates; at least three corners |
  | `clip` | range (cells or array constant) | coordinate pairs, L | Convex clip polygon, one x, y pair per row | Finite coordinates; at least three corners; strictly convex |

- **Result:** The corners of the clipped shape as x, y pairs, in one row that spills into as many cells as the shape has values. An empty result gives an empty row.
- **Errors:** A corner is not finite, there are too few corners, or the input is not valid for the shape. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Clips the polygon against each edge of the clip polygon in turn.

**Example:**

```excel
=ARCHGEOM.POLYGON_CLIP_CONVEX({0,0;4,0;4,4;0,4}, {1,1;3,1;3,3;1,3})
```

```text
1 | 1 | 3 | 1 | 3 | 3 | 1 | 3
```

### `POLYGON_CLIP_HALF_PLANE`

**In plain words:** Cuts a flat shape at a straight line and keeps the part on the left of the line. Use it to trim a floor at a boundary.

- **Call:** `=ARCHGEOM.POLYGON_CLIP_HALF_PLANE(vertices, line)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | coordinate pairs, L | Polygon corners, one x, y pair per row | Finite coordinates; at least three corners |
  | `line` | range (one row of four) | L | Line start x, y and line end x, y; the left side of the direction is kept | Four finite numbers; the two points differ |

- **Result:** The corners of the clipped shape as x, y pairs, in one row that spills into as many cells as the shape has values. An empty result gives an empty row.
- **Errors:** A corner is not finite, there are too few corners, or the input is not valid for the shape. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Keeps the corners on the left of the directed line and adds the points where the edges cross it.

**Example:**

```excel
=ARCHGEOM.POLYGON_CLIP_HALF_PLANE({0,0;4,0;4,4;0,4}, {2,0,2,4})
```

```text
0 | 0 | 2 | 0 | 2 | 4 | 0 | 4
```

### `POLYGON_OFFSET`

**In plain words:** Moves every edge of a flat shape out by a set distance. Use it for a wall thickness or a setback. A negative distance moves the edges in for a counterclockwise shape.

- **Call:** `=ARCHGEOM.POLYGON_OFFSET(vertices, distance, miterLimit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | coordinate pairs, L | Polygon corners, one x, y pair per row | Finite coordinates; at least three corners |
  | `distance` | number | L | Offset length; positive grows the shape | Finite |
  | `miterLimit` | number | ratio, no unit | Longest corner point as a multiple of the distance | Finite, at least 1 |

- **Result:** The corners of the offset shape as x, y pairs, in one row that spills into as many cells as the shape has values.
- **Errors:** A corner is not finite, there are too few corners, or the input is not valid for the shape. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Moves each edge sideways and joins the moved edges with mitered corners.

**Example:**

```excel
=ARCHGEOM.POLYGON_OFFSET({0,0;4,0;4,4;0,4}, 1, 2)
```

```text
-1 | -1 | 5 | -1 | 5 | 5 | -1 | 5
```

### `POLYGON_PROPS`

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** `=ARCHGEOM.POLYGON_PROPS(vertices)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | pairs of x and y coordinates, L | Finite coordinate pairs | Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units |

- **Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area. The result is one row that spills into 5 cells, in this order: `area`, `signed_area`, `perimeter`, `cx`, `cy`. Flags show TRUE or FALSE.
- **Errors:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

**Example:**

```excel
=ARCHGEOM.POLYGON_PROPS({0,0;4,0;4,3;0,3})
```

```text
12 | 12 | 14 | 2 | 1.5
```

### `POLYGON_TRIANGULATE`

**In plain words:** Splits a flat shape into triangles. Use it to find areas piece by piece or to draw a shape.

- **Call:** `=ARCHGEOM.POLYGON_TRIANGULATE(vertices)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | coordinate pairs, L | Polygon corners, one x, y pair per row | Finite coordinates; at least three corners |

- **Result:** Corner numbers, three for each triangle, counted from 0, in one row that spills into as many cells as needed.
- **Errors:** A corner is not finite, there are too few corners, or the input is not valid for the shape. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Cuts off one ear of the shape at a time.

**Example:**

```excel
=ARCHGEOM.POLYGON_TRIANGULATE({0,0;4,0;4,4;0,4})
```

```text
3 | 0 | 1 | 1 | 2 | 3
```

### `POLYGON_VOLUME_UNDER_PLANE`

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** `=ARCHGEOM.POLYGON_VOLUME_UNDER_PLANE(vertices, z0, gx, gy)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | coordinate pairs, L | Finite coordinate pairs | Finite coordinate pairs, one vertex per row, at least three and nonzero area; length units |
  | `z0` | number | L | Finite plane intercept length | Finite plane intercept length |
  | `gx` | number | see the limits | Finite x gradient ratio | Finite x gradient ratio |
  | `gy` | number | see the limits | Finite y gradient ratio | Finite y gradient ratio |

- **Result:** Signed volume (L³). One number in the cell.
- **Errors:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Multiplies the polygon area by the plane height at its centroid.

**Example:**

```excel
=ARCHGEOM.POLYGON_VOLUME_UNDER_PLANE({0,0;4,0;4,3;0,3}, 2, 0.1, 0)
```

```text
26.4
```

### `POLYGON_WITH_HOLES_PROPS`

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** `=ARCHGEOM.POLYGON_WITH_HOLES_PROPS(outer, holes)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `outer` | range (cells or array constant) | coordinate pairs, L | Finite coordinate pairs in length units | Finite coordinate pairs in length units, one vertex per row; at least three, nonzero area |
  | `holes` | range (cells or array constant) | list of boundaries, coordinate pairs, L | One hole per row of flat x | One hole per row of flat x,y pairs; each has at least three finite vertices and nonzero area; net area positive |

- **Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction. The result is one row that spills into 5 cells, in this order: `area`, `signed_area`, `perimeter`, `cx`, `cy`. Flags show TRUE or FALSE.
- **Errors:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

**Example:**

```excel
=ARCHGEOM.POLYGON_WITH_HOLES_PROPS({0,0;10,0;10,10;0,10}, {2,2,4,2,4,4,2,4})
```

```text
96 | 96 | 48 | 5.08333333333 | 5.08333333333
```

### `PRISMOIDAL_VOLUME`

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** `=ARCHGEOM.PRISMOIDAL_VOLUME(a1, am, a2, length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `am` | number | see the limits | Finite nonnegative middle area in squared units | Finite nonnegative middle area in squared units |
  | `a2` | number | see the limits | Finite nonnegative end area in squared units | Finite nonnegative end area in squared units |
  | `length` | number | L | Positive finite length | Positive finite length |

- **Result:** Volume (L³), exact for a prismoid. One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the prismoidal weighted average of the end and middle areas.

**Example:**

```excel
=ARCHGEOM.PRISMOIDAL_VOLUME(2, 3, 4, 6)
```

```text
18
```

### `RAFTER_LENGTH`

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** `=ARCHGEOM.RAFTER_LENGTH(run, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `run` | number | L | The horizontal run | The horizontal run, greater than 0, in a length unit |
  | `pitch` | number | ratio, no unit | The pitch (rise / run) | The pitch (rise / run), not negative, a ratio without unit |

- **Result:** Length along the rafter (L). One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the length overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Multiplies the run by the slope factor.

**Example:**

```excel
=ARCHGEOM.RAFTER_LENGTH(12, 0.5)
```

```text
13.416407865
```

### `RAMP_CHECK`

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** `=ARCHGEOM.RAMP_CHECK(rise, run, max_slope, max_run_rise)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | Positive finite rise length | Positive finite rise length |
  | `run` | number | L | Positive finite horizontal run length | Positive finite horizontal run length |
  | `max_slope` | number | ratio, no unit | Positive finite rise/run limit | Positive finite rise/run limit |
  | `max_run_rise` | number | L | Positive finite rise limit length | Positive finite rise limit length |

- **Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes. The result is one row that spills into 2 cells, in this order: `slope_ok`, `rise_ok`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or positive. A failed comparison returns a false flag, not an error. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Compares rise divided by run and rise with the supplied upper limits.

**Example:**

```excel
=ARCHGEOM.RAMP_CHECK(10, 150, 0.0833, 30)
```

```text
TRUE | TRUE
```

### `RAMP_LAYOUT`

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** `=ARCHGEOM.RAMP_LAYOUT(total_rise, max_slope, max_run_rise, landing)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | Positive finite total rise length | Positive finite total rise length |
  | `max_slope` | number | ratio, no unit | Positive finite rise/run limit | Positive finite rise/run limit |
  | `max_run_rise` | number | L | Positive finite rise limit length; count at most 2^24 | Positive finite rise limit length; count at most 2^24 |
  | `landing` | number | L | Finite nonnegative landing length | Finite nonnegative landing length |

- **Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included. The result is one row that spills into 6 cells, in this order: `runs`, `run_rise`, `run_length`, `slope_length`, `total_length`, `angle`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

**Example:**

```excel
=ARCHGEOM.RAMP_LAYOUT(30, 0.0833, 30, 60)
```

```text
1 | 30 | 360.144057623 | 361.391397575 | 360.144057623 | 0.0831081283489
```

### `RESULTANT_SLOPE`

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** `=ARCHGEOM.RESULTANT_SLOPE(running, cross)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `running` | number | ratio, no unit | Finite running slope ratio | Finite running slope ratio |
  | `cross` | number | ratio, no unit | Finite cross slope ratio | Finite cross slope ratio |

- **Result:** Nonnegative combined slope (ratio, no unit). One number in the cell.
- **Errors:** An input is not finite or the result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Finds the length of a right triangle whose sides are the two slopes.

**Example:**

```excel
=ARCHGEOM.RESULTANT_SLOPE(0.05, 0.02)
```

```text
0.0538516480713
```

### `ROOF_AREAS`

**In plain words:** Gives the areas and edge lengths of a gable or hip roof in one call. Use it for a takeoff of a whole roof. A caller with measured inputs uses `ROOF_SURFACE_AREA_U` and `GABLE_END_AREA_U`.

- **Call:** `=ARCHGEOM.ROOF_AREAS(kind, length, width, pitch, overhang)`
- **Inputs:** `kind` is 0 for a gable roof and 1 for a hip roof. `length` and `width` are positive finite lengths. `pitch` is a finite rise over run, not negative. `overhang` is a finite length, not negative.
- **Result:** One row that spills into 9 cells, in this order: `plan_area`, `roof_area`, `eave_length`, `ridge_length`, `rake_length`, `hip_length`, `gable_wall_area`, `rise`, `rafter_length`.
- **Errors:** An input is not finite or is outside its range. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** The plan area includes the overhang. The roof area is the plan area times the slope factor. The rafter length follows from the half span and the pitch.

**Example:**

```excel
=ARCHGEOM.ROOF_AREAS(0, 10, 8, 0.5, 0.5)
```

```text
99 | 110.685364886 | 22 | 11 | 20.1246117975 | 0 | 16 | 2.25 | 5.03115294937
```

### `ROOF_SURFACE_AREA`

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** `=ARCHGEOM.ROOF_SURFACE_AREA(plan_area, pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plan_area` | number | L² | Positive finite plan area in squared units | Positive finite plan area in squared units |
  | `pitch` | number | ratio, no unit | Finite nonnegative rise/run ratio | Finite nonnegative rise/run ratio |

- **Result:** Sloping surface area (L²). One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the area is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Multiplies plan area by the slope factor.

**Example:**

```excel
=ARCHGEOM.ROOF_SURFACE_AREA(80, 0.75)
```

```text
100
```

### `SHADOW_ANGLES`

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** `=ARCHGEOM.SHADOW_ANGLES(altitude, azimuth, wall_azimuth)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | number | radians | Finite altitude in [-pi/2 | Finite altitude in [-pi/2, pi/2] radians |
  | `azimuth` | number | radians | Finite azimuth in [-2*pi | Finite azimuth in [-2*pi, 2*pi] radians |
  | `wall_azimuth` | number | radians | Finite outward normal azimuth in [-2*pi | Finite outward normal azimuth in [-2*pi, 2*pi] radians |

- **Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions. The result is one row that spills into 3 cells, in this order: `horizontal`, `vertical`, `facing`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, or a result is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

**Example:**

```excel
=ARCHGEOM.SHADOW_ANGLES(0.7853981634, 0.5235987756, 0)
```

```text
0.5235987756 | 0.857071947853 | TRUE
```

### `SLOPE_FACTOR`

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** `=ARCHGEOM.SLOPE_FACTOR(pitch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pitch` | number | ratio, no unit | The pitch (rise / run) | The pitch (rise / run), not negative, a ratio without unit |

- **Result:** Length multiplier with no unit. One number in the cell.
- **Errors:** Pitch is not finite or is negative, or the result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Finds the length of a right triangle with sides one and pitch.

**Example:**

```excel
=ARCHGEOM.SLOPE_FACTOR(0.75)
```

```text
1.25
```

### `SPHERICAL_CAP_VOLUME`

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** `=ARCHGEOM.SPHERICAL_CAP_VOLUME(radius, height)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | L | Positive finite radius length | Positive finite radius length |
  | `height` | number | L | Finite cap height in [0 | Finite cap height in [0, 2*radius], in length units |

- **Result:** Volume (L³); zero height gives zero volume. One number in the cell.
- **Errors:** An input is not finite or is outside its range, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Uses the spherical-cap formula.

**Example:**

```excel
=ARCHGEOM.SPHERICAL_CAP_VOLUME(3, 1)
```

```text
8.37758040957
```

### `SPIRAL_STAIR_LAYOUT`

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** `=ARCHGEOM.SPIRAL_STAIR_LAYOUT(total_rise, max_riser, turn, walkline_radius)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | Positive finite total rise length | Positive finite total rise length |
  | `max_riser` | number | L | Positive finite riser limit length; count at most 2^24 | Positive finite riser limit length; count at most 2^24 |
  | `turn` | number | radians | Positive finite turn in radians | Positive finite turn in radians |
  | `walkline_radius` | number | L | Positive finite walkline radius length | Positive finite walkline radius length |

- **Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L). The result is one row that spills into 7 cells, in this order: `risers`, `riser`, `treads`, `tread_angle`, `walkline_tread`, `walkline_angle`, `rise_per_turn`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Divides the height into equal risers and the turn among the treads.

**Example:**

```excel
=ARCHGEOM.SPIRAL_STAIR_LAYOUT(100, 8, 3.14159265359, 24)
```

```text
13 | 7.69230769231 | 12 | 0.261799387799 | 6.28318530718 | 0.885886648019 | 184.615384615
```

### `STAIR_CHECK`

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** `=ARCHGEOM.STAIR_CHECK(riser, tread, limits)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `riser` | number | L | Positive finite riser length | Positive finite riser length |
  | `tread` | number | L | Positive finite tread length | Positive finite tread length |
  | `limits` | range (cells or array constant) | `StairLimits` | Six finite nonnegative lengths: riser_min | Six finite nonnegative lengths: riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max; min <= max |

- **Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes. The result is one row that spills into 3 cells, in this order: `riser_ok`, `tread_ok`, `step_sum_ok`. Flags show TRUE or FALSE.
- **Errors:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Compares the riser, tread and step sum with inclusive limits.

**Example:**

```excel
=ARCHGEOM.STAIR_CHECK(7, 11, {4,7,10,11,17,18})
```

```text
TRUE | TRUE | FALSE
```

### `STAIR_DESIGN`

**In plain words:** Gives a complete stair in one call: the layout, the three checks and the start of the headroom opening. A caller with measured inputs uses `STAIR_LAYOUT_U`.

- **Call:** `=ARCHGEOM.STAIR_DESIGN(total_rise, max_riser, tread, limits, opening_height, min_clear)`
- **Inputs:** `total_rise`, `max_riser` and `tread` are positive finite lengths. `limits` is six finite nonnegative lengths: riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, with min not above max. `opening_height` and `min_clear` are finite lengths.
- **Result:** One row that spills into 12 cells, in this order: `risers`, `riser`, `treads`, `total_run`, `angle` (radians), `nosing_line`, `step_sum`, `riser_ok`, `tread_ok`, `step_sum_ok`, `opening_start`, and a last flag that is TRUE when `opening_start` has a value. When the stair has no opening start, `opening_start` is NaN and the flag is FALSE.
- **Errors:** An input or limit is not finite or is outside its range. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Splits the rise into equal risers, sets the run from the treads, then compares the riser, tread and step sum with inclusive limits.

**Example:**

```excel
=ARCHGEOM.STAIR_DESIGN(2800, 175, 280, {150,190,250,320,590,650}, 2500, 2000)
```

```text
16 | 175 | 15 | 4200 | 0.558599315344 | 4952.84009433 | 630 | TRUE | TRUE | TRUE | 750 | TRUE
```

### `STAIR_LAYOUT`

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** `=ARCHGEOM.STAIR_LAYOUT(total_rise, max_riser, tread)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | Positive finite total rise length | Positive finite total rise length |
  | `max_riser` | number | L | Positive finite riser limit length; count at most 2^24 | Positive finite riser limit length; count at most 2^24 |
  | `tread` | number | L | Positive finite tread length | Positive finite tread length |

- **Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step. The result is one row that spills into 7 cells, in this order: `risers`, `riser`, `treads`, `total_run`, `angle`, `nosing_line`, `step_sum`. Flags show TRUE or FALSE.
- **Errors:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Rounds the required riser count up, then divides the height equally.

**Example:**

```excel
=ARCHGEOM.STAIR_LAYOUT(10, 3, 4)
```

```text
4 | 2.5 | 3 | 12 | 0.558599315344 | 14.1509716981 | 9
```

### `TRUNCATED_PRISM_VOLUME`

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** `=ARCHGEOM.TRUNCATED_PRISM_VOLUME(vertices, heights)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | range (cells or array constant) | exactly three x and y pairs, L | Three finite x | Three finite x,y coordinate pairs in length units; nonzero triangle area |
  | `heights` | range (cells or array constant) | exactly three values, L | Three finite vertex heights in length units | Three finite vertex heights in length units, row by row |

- **Result:** Signed volume (L³). One number in the cell.
- **Errors:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. The cell shows `#NUM!` and the hover message names the input. Correct the input that the message names.
- **Method:** Multiplies the triangle area by the mean of its three corner heights.

**Example:**

```excel
=ARCHGEOM.TRUNCATED_PRISM_VOLUME({0,0;4,0;0,3}, {1,2,3})
```

```text
12
```

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `=ARCHGEOM.WINDER_TREAD(angle, inner_distance, stair_width, walkline_distance)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite. | narrow_width, walkline_width and wide_width are L; area is L². Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.FLIGHT_CLEAR_HEIGHT(total_rise, total_run, opening_start, opening_height)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.WINDER_CLEAR_HEIGHT(turn, winder_rise, opening_angle, opening_height)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite. | Vertical clear height in L. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.HEADROOM_OPENING_START(total_rise, total_run, opening_height, min_clear)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite. | Distance from the first riser in L; it can exceed total_run. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.STAIR_LANDINGS(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.RAFTER_CUTS(pitch_a, pitch_b)` | pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.HIP_ROOF_FRAMING(length, width, pitch, spacing)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.OVERHANG_FINS_SHADE(projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle)` | projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite. | Shaded fraction in [0, 1], including overlap only once. Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.WINDOW_GRID_SHADE(projection, gap, left, right, fin_projection, window_width, window_height, spacing_x, spacing_y, columns, rows, vertical_angle, horizontal_angle)` | projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Records spill in field order. Framing spills kind, count and length per row. Grid shading spills all cells followed by total in one row. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

### WINDER_TREAD example

```excel
=ARCHGEOM.WINDER_TREAD(1, 1, 3, 1.5)
```

```text
[[1.092604979687581,2.731512449218952,4.370419918750324,8.194537347656857]]
```

### FLIGHT_CLEAR_HEIGHT example

```excel
=ARCHGEOM.FLIGHT_CLEAR_HEIGHT(3, 4, 2, 5)
```

```text
[[3.5,2.8]]
```

### WINDER_CLEAR_HEIGHT example

```excel
=ARCHGEOM.WINDER_CLEAR_HEIGHT(2, 3, 1, 5)
```

```text
3.5
```

### HEADROOM_OPENING_START example

```excel
=ARCHGEOM.HEADROOM_OPENING_START(3, 4, 5, 2)
```

```text
4
```

### STAIR_LANDINGS example

```excel
=ARCHGEOM.STAIR_LANDINGS(3, 0.2, 1.6, 0.3, 1)
```

```text
[[15,2,1,8,7,0.2,1.6,4.9]]
```

### RAFTER_CUTS example

```excel
=ARCHGEOM.RAFTER_CUTS(0.5, 0.75)
```

```text
[[0.25068692312303453,0.522710087975713,1.0331130737016903,0.6947382761967031]]
```

### HIP_ROOF_FRAMING example

```excel
=ARCHGEOM.HIP_ROOF_FRAMING(10, 6, 0.75, 2)
```

```text
[[0,4,3.75],[1,4,4.802343178074636],[2,8,2.5]]
```

### OVERHANG_FINS_SHADE example

```excel
=ARCHGEOM.OVERHANG_FINS_SHADE(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)
```

```text
0.22124281829231593
```

**Example:**

```excel
=ARCHGEOM.WINDOW_GRID_SHADE(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)
```

```text
[[1.092604979687581,1.3274569097538955,2.4200618894414765]]
```

## Uncertainty

This section is for a reader who has measured values and their standard deviations. Formulas that you already have do not change. `ARCHGEOM.PITCH_ANGLE(1, 2)` gives the same value as before.

The same name cannot take a number with an uncertainty, because a cell holds one number. For this reason each function has a second function with `_U` at the end. Its arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0, which means an exact input. A standard deviation has the unit of its input; for a temperature it is a difference.

The result is a row for each output with three cells: the value, the standard deviation, and a note. The value has the same bits as the value of the plain function. The note cell is empty, or it has the text `near_limit` and the name of the input, when the nominal value plus or minus 2 standard deviations of that input leaves its range. A function with more than one output spills one row for each output, in the order of the plain result. An output that has no usable standard deviation (a jump of the formula) shows `#N/A` in the first two cells and the reason in the note cell.

A standard deviation that is negative, infinite or not a number gives `#NUM!`, and the hover message names `stdDev`. A nominal value outside the range gives `#NUM!`, as in the plain call.

Plain formula and `_U` formula side by side:

```excel
=ARCHGEOM.PITCH_ANGLE(1, 2)
=ARCHGEOM.PITCH_ANGLE_U(1, 2, 0.01, 0.02)
```

```text
0.463647609 | 0.005656854 | (empty note)
```

The `_U` functions are: `ARCHGEOM.WINDER_TREAD_U`, `ARCHGEOM.FLIGHT_CLEAR_HEIGHT_U`, `ARCHGEOM.WINDER_CLEAR_HEIGHT_U`, `ARCHGEOM.HEADROOM_OPENING_START_U`, `ARCHGEOM.STAIR_LANDINGS_U`, `ARCHGEOM.RAFTER_CUTS_U`, `ARCHGEOM.OVERHANG_FINS_SHADE_U`, `ARCHGEOM.PITCH_ANGLE_U`, `ARCHGEOM.PITCH_FROM_ANGLE_U`, `ARCHGEOM.SLOPE_FACTOR_U`, `ARCHGEOM.RAFTER_LENGTH_U`, `ARCHGEOM.HIP_VALLEY_U`, `ARCHGEOM.ROOF_SURFACE_AREA_U`, `ARCHGEOM.GABLE_END_AREA_U`, `ARCHGEOM.PRISMOIDAL_VOLUME_U`, `ARCHGEOM.AVERAGE_END_AREA_VOLUME_U`, `ARCHGEOM.FRUSTUM_VOLUME_U`, `ARCHGEOM.CONE_FRUSTUM_VOLUME_U`, `ARCHGEOM.SPHERICAL_CAP_VOLUME_U`, `ARCHGEOM.ARC_FROM_CHORD_RISE_U`, `ARCHGEOM.ARC_FROM_RADIUS_ANGLE_U`, `ARCHGEOM.STAIR_LAYOUT_U`, `ARCHGEOM.RAMP_LAYOUT_U`, `ARCHGEOM.SHADOW_ANGLES_U`, `ARCHGEOM.OVERHANG_SHADE_U`, `ARCHGEOM.OVERHANG_PROJECTION_U`, `ARCHGEOM.FIN_SHADE_U`, `ARCHGEOM.CURVED_RAMP_SLOPES_U`, `ARCHGEOM.RESULTANT_SLOPE_U`, `ARCHGEOM.HIP_VALLEY_AT_CORNER_U`, `ARCHGEOM.FINITE_OVERHANG_SHADE_U`, `ARCHGEOM.SPIRAL_STAIR_LAYOUT_U`, `ARCHGEOM.TRUNCATED_PRISM_VOLUME_U`.

`ARCHGEOM.TRUNCATED_PRISM_VOLUME_U` takes the nine numbers x1, y1, x2, y2, x3, y3, h1, h2, h3 as single cells, then one standard deviation each. Not available in Excel: the functions that take ranges of vertices (the polygon functions and `GRID_VOLUME`) and the functions that give flags (`RAMP_CHECK`, `STAIR_CHECK`) are not in scope.

## Errors

- `#NUM!`: an input is outside its limits or is not finite, or the result is not finite. The hover message of the cell has the text `invalid input <name>: <reason>` or `no value: <reason>`. Correct the input that is named.
- `#VALUE!`: any other failure, for example a wrong number of values in a range. The message starts with a code, such as `bad_call`.
- Excel shows `#VALUE!` itself for a text argument and `#N/A` for a missing argument, before the add-in runs.

## Number types

- Excel uses double precision (64-bit) numbers only. There is no single-precision function in Excel.
- Every input is a number or a range of numbers. Flags in a result show TRUE or FALSE.

## Accuracy

The add-in calls the Rust library and does not calculate again. The tests replay each function through the add-in code and compare the bits of each result with the native Rust result. The largest difference is zero bits. See [the validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) for the comparison with an exact reference.

## Release notes

- Not released yet. The Excel binding is in this repository only, not in a package registry. Build it from a checkout, as in [Install](#install).
- The version in the checkout is 0.1.2.

See the full list of changes in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Technical notes

The Office add-in uses the TypeScript code in `excel/`. For the XLL, see [the XLL page](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel-xll.md).

### Status

Nothing is published: no AppSource listing and no npm package. The add-in has one custom function for each function of the core crate, with the namespace `ARCHGEOM`.

### How it works

- `excel/src/functions.ts` holds one TypeScript function for each id. The JSDoc tags (`@customfunction`, `@param`, `@returns`) are the source of the descriptions.
- `excel/generated/functions.json` is generated from that JSDoc by `node excel/tools/addin.mjs functions-json`; the gate checks that the file is current (`--check`).
- `excel/src/functions.html` is the shared runtime page. It loads the WebAssembly module once, calls `setEngine`, sets the error factory and associates every function id (`excel/src/register.ts`).
- `excel/src/engine.ts` holds the loaded module and maps errors.
- The Rust bits are the core crate (`ricemath-arch-geom`), the C ABI crate `capi/` and the WebAssembly crate `wasm/`, with its JavaScript wrapper in `wasm/js/arch-geom.js`. The last column of the table names the Rust function of each id.

### Build and sideload

These are owner steps. The gate does not run the sideload, and the URLs in the manifest are placeholders.

1. From the repository root, build the add-in files:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000` (the manifest URLs point there; replace the placeholders for another host).
3. In Excel on the web, choose Insert > Add-ins > Upload My Add-in and select `excel/manifest.xml`.
4. Type a formula such as `=ARCHGEOM.RAFTER_LENGTH(12, 0.5)` in a cell.

The online check `office-addin-manifest validate` needs the network and is also an owner check.

### Lint and tests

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

### Example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
