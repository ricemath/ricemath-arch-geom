# Excel XLL

The XLL calls the f64 C library over the Rust core. It provides pure geometry;
every design limit comes from the caller. Lengths must use one consistent unit.
Check results before using them in a design.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not published and is
not signed. The add-in is never code-signed. The build has
no signing step, certificate placeholder or certificate requirement.

### Build

Run from the repository root. The XLL build needs `x86_64-w64-mingw32-gcc` and the
installed Rust target `x86_64-pc-windows-gnu`.

Build the static C library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-arch-geom-capi
```

Then link `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_arch_geom_capi.a`,
`-static-libgcc -shared`, and the native libraries reported by
`cargo rustc -- --print native-static-libs`. The output to copy is
`target/xll/ricemath_archgeom.xll`.

### Install and unblock

1. Build the XLL or get a build from the maker of this library. Copy `ricemath_archgeom.xll` to
   a trusted folder that you control on the Windows computer.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, then select **Apply** and **OK** before adding it to Excel.
   The Unblock box appears only when Windows has marked the file as downloaded.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. At the
   bottom choose **Excel Add-ins**, select **Go**, then **Browse**. Choose
   the XLL in that folder and enable its checkbox.
4. Enter `=ARCHGEOM.RAFTER_LENGTH(12,0.5)` in a cell. Use your Excel locale's
   argument separator if it differs from the comma. Keep only one ARCHGEOM
   add-in route loaded.

The add-in is never code-signed. Windows SmartScreen or Excel may warn about
an unsigned add-in. Only enable a build whose origin you trust. Organization
policy can prevent loading unsigned add-ins even after Unblock; you
must resolve that policy with your administrator. No signing step is part
of installation or the build.

## Which route

Use the Office.js add-in where it is available: Excel on the web, Mac and
Windows. Use this XLL for Windows desktop Excel when you want no web server or
a faster route for large sheets. Speed has not been benchmarked here. Both
routes use the same names, `ARCHGEOM.<ID>`; **load only one route** in Excel.

## Functions

Every row below is a registered UDF. Arguments are in Excel order, without the
C output, detail or slice-length arguments. `L` is the caller's length unit;
`L^2` is area, `L^3` volume, `rad` radians, and `1` a dimensionless ratio or
fraction. Numeric calls use double precision. The C function column names the
f64 entry point from [the C library](c-api.md).

| Excel name | Arguments with units, in order | C function |
|---|---|---|
| `ARCHGEOM.VERSION` | none; returns release text | `rm_archgeom_version` |
| `ARCHGEOM.PITCH_ANGLE` | rise, run (L) | `rm_archgeom_pitch_angle` |
| `ARCHGEOM.PITCH_FROM_ANGLE` | angle (rad) | `rm_archgeom_pitch_from_angle` |
| `ARCHGEOM.SLOPE_FACTOR` | pitch (1) | `rm_archgeom_slope_factor` |
| `ARCHGEOM.RAFTER_LENGTH` | run (L), pitch (1) | `rm_archgeom_rafter_length` |
| `ARCHGEOM.ARC_FROM_CHORD_RISE` | chord, rise (L) | `rm_archgeom_arc_from_chord_rise` |
| `ARCHGEOM.ARC_FROM_RADIUS_ANGLE` | radius (L), angle (rad) | `rm_archgeom_arc_from_radius_angle` |
| `ARCHGEOM.POLYGON_PROPS` | vertices (L pairs) | `rm_archgeom_polygon_props` |
| `ARCHGEOM.POLYGON_VOLUME_UNDER_PLANE` | vertices (L pairs), z0 (L), gx, gy (1) | `rm_archgeom_polygon_volume_under_plane` |
| `ARCHGEOM.POLYGON_WITH_HOLES_PROPS` | outer (L pairs), packed holes (count followed by L pairs per ring) | `rm_archgeom_polygon_with_holes_props` |
| `ARCHGEOM.CURVED_RAMP_SLOPES` | rise (L), turn (rad), centre radius, width (L) | `rm_archgeom_curved_ramp_slopes` |
| `ARCHGEOM.RESULTANT_SLOPE` | running, cross (1) | `rm_archgeom_resultant_slope` |
| `ARCHGEOM.RAMP_LAYOUT` | total rise (L), maximum slope (1), maximum run rise, landing (L) | `rm_archgeom_ramp_layout` |
| `ARCHGEOM.RAMP_CHECK` | rise, run (L), maximum slope (1), maximum run rise (L) | `rm_archgeom_ramp_check` |
| `ARCHGEOM.HIP_VALLEY` | rise (L), pitch a, pitch b (1) | `rm_archgeom_hip_valley` |
| `ARCHGEOM.HIP_VALLEY_AT_CORNER` | rise (L), pitch a, pitch b (1), corner (rad) | `rm_archgeom_hip_valley_at_corner` |
| `ARCHGEOM.ROOF_SURFACE_AREA` | plan area (L^2), pitch (1) | `rm_archgeom_roof_surface_area` |
| `ARCHGEOM.GABLE_END_AREA` | span (L), pitch (1) | `rm_archgeom_gable_end_area` |
| `ARCHGEOM.SHADOW_ANGLES` | sun altitude, sun azimuth, wall azimuth (rad) | `rm_archgeom_shadow_angles` |
| `ARCHGEOM.OVERHANG_SHADE` | projection, gap, height (L), vertical angle (rad) | `rm_archgeom_overhang_shade` |
| `ARCHGEOM.OVERHANG_PROJECTION` | gap, height (L), vertical angle (rad), fraction (1) | `rm_archgeom_overhang_projection` |
| `ARCHGEOM.FIN_SHADE` | projection, gap, width (L), horizontal angle (rad) | `rm_archgeom_fin_shade` |
| `ARCHGEOM.FINITE_OVERHANG_SHADE` | overhang (four L values), width, height (L), vertical, horizontal angle (rad) | `rm_archgeom_finite_overhang_shade` |
| `ARCHGEOM.STAIR_LAYOUT` | total rise, maximum riser, tread (L) | `rm_archgeom_stair_layout` |
| `ARCHGEOM.STAIR_CHECK` | riser, tread (L), limits (six L values) | `rm_archgeom_stair_check` |
| `ARCHGEOM.SPIRAL_STAIR_LAYOUT` | total rise, maximum riser (L), turn (rad), walkline radius (L) | `rm_archgeom_spiral_stair_layout` |
| `ARCHGEOM.PRISMOIDAL_VOLUME` | a1, am, a2 (L^2), length (L) | `rm_archgeom_prismoidal_volume` |
| `ARCHGEOM.AVERAGE_END_AREA_VOLUME` | a1, a2 (L^2), length (L) | `rm_archgeom_average_end_area_volume` |
| `ARCHGEOM.FRUSTUM_VOLUME` | a1, a2 (L^2), height (L) | `rm_archgeom_frustum_volume` |
| `ARCHGEOM.CONE_FRUSTUM_VOLUME` | r1, r2, height (L) | `rm_archgeom_cone_frustum_volume` |
| `ARCHGEOM.SPHERICAL_CAP_VOLUME` | radius, height (L) | `rm_archgeom_spherical_cap_volume` |
| `ARCHGEOM.GRID_VOLUME` | heights (L), columns (integer count), dx, dy, datum (L) | `rm_archgeom_grid_volume` |
| `ARCHGEOM.TRUNCATED_PRISM_VOLUME` | vertices (three L pairs), heights (three L values) | `rm_archgeom_truncated_prism_volume` |

Supply array arguments as numeric ranges or numeric arrays. They are flattened
in row order. An N-by-2 range is convenient for x,y vertices. Polygon rings
must be simple; self-crossing is not checked. Packed holes contain a vertex
count, then that many x,y pairs, repeated for each hole (at most 64 holes).
The limits array is `riser_min, riser_max, tread_min, tread_max, step_sum_min,
step_sum_max`. The overhang array is `projection, gap, left, right` (L).
Grid heights are row-major with the supplied integer column count.

Structured results are horizontal numeric arrays in this order. In Excel
versions with dynamic arrays, leave the cells to the right free for the result;
otherwise enter an array formula across the required number of cells.

| Result | Fields with units, in order |
|---|---|
| Arc | radius (L), angle (rad), chord, rise, arc length (L), area (L^2) |
| Polygon | area, signed area (L^2), perimeter, centroid x, centroid y (L) |
| Curved ramp | inner, centre, outer slopes (1), centre length (L) |
| Ramp layout | runs (count), run rise, run length, slope length, total length (L), angle (rad) |
| Ramp check | slope ok, rise ok, all ok (flags) |
| Hip or valley | plan length, length (L), pitch (1), plan angle, dihedral (rad) |
| Shadow angles | horizontal, vertical (rad), facing (flag) |
| Stair layout | risers (count), riser (L), treads (count), total run (L), angle (rad), nosing line, step sum (L) |
| Stair check | riser ok, tread ok, step sum ok, all ok (flags) |
| Spiral stair | risers (count), riser (L), treads (count), tread angle (rad), walkline tread (L), walkline angle (rad), rise per turn (L) |

Flags are numeric 0 (false) or 1 (true), not Excel Boolean operands. There are
no caller-selected enum arguments. Internally, C status-kind enum numbers are
0 success, 1 invalid input, 2 nonfinite result, 3 null pointer, 4 caught panic,
and 5 unknown error. They are converted to Excel errors rather than returned
as numbers. Excel's error enum numbers used here are 36 (`#NUM!`) and 15
(`#VALUE!`).

| `ARCHGEOM.WINDER_TREAD` | winder tread |
| `ARCHGEOM.FLIGHT_CLEAR_HEIGHT` | flight clear height |
| `ARCHGEOM.WINDER_CLEAR_HEIGHT` | winder clear height |
| `ARCHGEOM.HEADROOM_OPENING_START` | headroom opening start |
| `ARCHGEOM.STAIR_LANDINGS` | stair landings |
| `ARCHGEOM.RAFTER_CUTS` | rafter cuts |
| `ARCHGEOM.HIP_ROOF_FRAMING` | hip roof framing |
| `ARCHGEOM.OVERHANG_FINS_SHADE` | overhang fins shade |
| `ARCHGEOM.WINDOW_GRID_SHADE` | window grid shade |

The framing result holds at most 1024 groups, as kind, count and length triples.
The window-grid result holds at most 8191 cell areas followed by their total.
A request that exceeds either buffer returns `#NUM!`. All other input ranges
match the [Python function descriptions](python.md); lengths share one unit
and angles are radians.

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `=ARCHGEOM.WINDER_TREAD(angle, inner_distance, stair_width, walkline_distance)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite. | narrow_width, walkline_width and wide_width are L; area is L². Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.FLIGHT_CLEAR_HEIGHT(total_rise, total_run, opening_start, opening_height)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.WINDER_CLEAR_HEIGHT(turn, winder_rise, opening_angle, opening_height)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite. | Vertical clear height in L. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.HEADROOM_OPENING_START(total_rise, total_run, opening_height, min_clear)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite. | Distance from the first riser in L; it can exceed total_run. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.STAIR_LANDINGS(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.RAFTER_CUTS(pitch_a, pitch_b)` | pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.HIP_ROOF_FRAMING(length, width, pitch, spacing)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.OVERHANG_FINS_SHADE(overhang_range, fin_projection, width, height, vertical_angle, horizontal_angle)` | projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite. | Shaded fraction in [0, 1], including overlap only once. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |
| `=ARCHGEOM.WINDOW_GRID_SHADE(overhang_range, fin_projection, grid_range, vertical_angle, horizontal_angle)` | projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row. |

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
[[0,4,3.75,1,4,4.802343178074636,2,8,2.5]]
```

### OVERHANG_FINS_SHADE example

```excel
=ARCHGEOM.OVERHANG_FINS_SHADE({1,0,0,0}, 0.5, 2, 3, 0.5, 0.2)
```

```text
0.22124281829231593
```

**Example:**

```excel
=ARCHGEOM.WINDOW_GRID_SHADE({1,0,0,0}, 0.5, {2,3,0.2,0.2,2,1}, 0.5, 0.2)
```

```text
[[1.092604979687581,1.3274569097538955,2.4200618894414765]]
```

## Uncertainty

Formulas that you already have do not change. `ARCHGEOM.PITCH_ANGLE(1, 2)` gives the same value as before.

The same name cannot take a number with an uncertainty, because a cell holds one number. For this reason each function that has uncertainty data has a second function with `_U` at the end. Its arguments are the inputs of the plain function in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0 (an exact input). A standard deviation has the unit of its input.

The result is one row for each output with three cells: value, standard deviation and note. The value has the same bits as the plain result. The note cell is empty, or has the text `near_limit` with the name of the input, when the input plus or minus 2 standard deviations leaves its range. An output with no usable standard deviation shows `#N/A` in the first two cells and the reason in the note cell. A negative, infinite or not-a-number standard deviation, or an input outside its range, shows `#NUM!`.

Plain formula and `_U` formula side by side:

```excel
=ARCHGEOM.PITCH_ANGLE(1, 2)
=ARCHGEOM.PITCH_ANGLE_U(1, 2, 0.01, 0.02)
```

| Excel name | Arguments | C function |
|---|---|---|
| `ARCHGEOM.ARC_FROM_CHORD_RISE_U` | `ARCHGEOM.ARC_FROM_CHORD_RISE` inputs, then one standard deviation each | `rm_arch_geom_arc_from_chord_rise_propagate` |
| `ARCHGEOM.ARC_FROM_RADIUS_ANGLE_U` | `ARCHGEOM.ARC_FROM_RADIUS_ANGLE` inputs, then one standard deviation each | `rm_arch_geom_arc_from_radius_angle_propagate` |
| `ARCHGEOM.AVERAGE_END_AREA_VOLUME_U` | `ARCHGEOM.AVERAGE_END_AREA_VOLUME` inputs, then one standard deviation each | `rm_arch_geom_average_end_area_volume_propagate` |
| `ARCHGEOM.CONE_FRUSTUM_VOLUME_U` | `ARCHGEOM.CONE_FRUSTUM_VOLUME` inputs, then one standard deviation each | `rm_arch_geom_cone_frustum_volume_propagate` |
| `ARCHGEOM.CURVED_RAMP_SLOPES_U` | `ARCHGEOM.CURVED_RAMP_SLOPES` inputs, then one standard deviation each | `rm_arch_geom_curved_ramp_slopes_propagate` |
| `ARCHGEOM.FIN_SHADE_U` | `ARCHGEOM.FIN_SHADE` inputs, then one standard deviation each | `rm_arch_geom_fin_shade_propagate` |
| `ARCHGEOM.FINITE_OVERHANG_SHADE_U` | `ARCHGEOM.FINITE_OVERHANG_SHADE` inputs, then one standard deviation each | `rm_arch_geom_finite_overhang_shade_propagate` |
| `ARCHGEOM.FLIGHT_CLEAR_HEIGHT_U` | `ARCHGEOM.FLIGHT_CLEAR_HEIGHT` inputs, then one standard deviation each | `rm_arch_geom_flight_clear_height_propagate` |
| `ARCHGEOM.FRUSTUM_VOLUME_U` | `ARCHGEOM.FRUSTUM_VOLUME` inputs, then one standard deviation each | `rm_arch_geom_frustum_volume_propagate` |
| `ARCHGEOM.GABLE_END_AREA_U` | `ARCHGEOM.GABLE_END_AREA` inputs, then one standard deviation each | `rm_arch_geom_gable_end_area_propagate` |
| `ARCHGEOM.HEADROOM_OPENING_START_U` | `ARCHGEOM.HEADROOM_OPENING_START` inputs, then one standard deviation each | `rm_arch_geom_headroom_opening_start_propagate` |
| `ARCHGEOM.HIP_VALLEY_U` | `ARCHGEOM.HIP_VALLEY` inputs, then one standard deviation each | `rm_arch_geom_hip_valley_propagate` |
| `ARCHGEOM.HIP_VALLEY_AT_CORNER_U` | `ARCHGEOM.HIP_VALLEY_AT_CORNER` inputs, then one standard deviation each | `rm_arch_geom_hip_valley_at_corner_propagate` |
| `ARCHGEOM.OVERHANG_FINS_SHADE_U` | `ARCHGEOM.OVERHANG_FINS_SHADE` inputs, then one standard deviation each | `rm_arch_geom_overhang_fins_shade_propagate` |
| `ARCHGEOM.OVERHANG_PROJECTION_U` | `ARCHGEOM.OVERHANG_PROJECTION` inputs, then one standard deviation each | `rm_arch_geom_overhang_projection_propagate` |
| `ARCHGEOM.OVERHANG_SHADE_U` | `ARCHGEOM.OVERHANG_SHADE` inputs, then one standard deviation each | `rm_arch_geom_overhang_shade_propagate` |
| `ARCHGEOM.PITCH_ANGLE_U` | `ARCHGEOM.PITCH_ANGLE` inputs, then one standard deviation each | `rm_arch_geom_pitch_angle_propagate` |
| `ARCHGEOM.PITCH_FROM_ANGLE_U` | `ARCHGEOM.PITCH_FROM_ANGLE` inputs, then one standard deviation each | `rm_arch_geom_pitch_from_angle_propagate` |
| `ARCHGEOM.PRISMOIDAL_VOLUME_U` | `ARCHGEOM.PRISMOIDAL_VOLUME` inputs, then one standard deviation each | `rm_arch_geom_prismoidal_volume_propagate` |
| `ARCHGEOM.RAFTER_CUTS_U` | `ARCHGEOM.RAFTER_CUTS` inputs, then one standard deviation each | `rm_arch_geom_rafter_cuts_propagate` |
| `ARCHGEOM.RAFTER_LENGTH_U` | `ARCHGEOM.RAFTER_LENGTH` inputs, then one standard deviation each | `rm_arch_geom_rafter_length_propagate` |
| `ARCHGEOM.RAMP_LAYOUT_U` | `ARCHGEOM.RAMP_LAYOUT` inputs, then one standard deviation each | `rm_arch_geom_ramp_layout_propagate` |
| `ARCHGEOM.RESULTANT_SLOPE_U` | `ARCHGEOM.RESULTANT_SLOPE` inputs, then one standard deviation each | `rm_arch_geom_resultant_slope_propagate` |
| `ARCHGEOM.ROOF_SURFACE_AREA_U` | `ARCHGEOM.ROOF_SURFACE_AREA` inputs, then one standard deviation each | `rm_arch_geom_roof_surface_area_propagate` |
| `ARCHGEOM.SHADOW_ANGLES_U` | `ARCHGEOM.SHADOW_ANGLES` inputs, then one standard deviation each | `rm_arch_geom_shadow_angles_propagate` |
| `ARCHGEOM.SLOPE_FACTOR_U` | `ARCHGEOM.SLOPE_FACTOR` inputs, then one standard deviation each | `rm_arch_geom_slope_factor_propagate` |
| `ARCHGEOM.SPHERICAL_CAP_VOLUME_U` | `ARCHGEOM.SPHERICAL_CAP_VOLUME` inputs, then one standard deviation each | `rm_arch_geom_spherical_cap_volume_propagate` |
| `ARCHGEOM.SPIRAL_STAIR_LAYOUT_U` | `ARCHGEOM.SPIRAL_STAIR_LAYOUT` inputs, then one standard deviation each | `rm_arch_geom_spiral_stair_layout_propagate` |
| `ARCHGEOM.STAIR_LANDINGS_U` | `ARCHGEOM.STAIR_LANDINGS` inputs, then one standard deviation each | `rm_arch_geom_stair_landings_propagate` |
| `ARCHGEOM.STAIR_LAYOUT_U` | `ARCHGEOM.STAIR_LAYOUT` inputs, then one standard deviation each | `rm_arch_geom_stair_layout_propagate` |
| `ARCHGEOM.TRUNCATED_PRISM_VOLUME_U` | the nine scalar inputs x1, y1, x2, y2, x3, y3, h1, h2, h3, then one standard deviation each | `rm_arch_geom_truncated_prism_volume_propagate` |
| `ARCHGEOM.WINDER_CLEAR_HEIGHT_U` | `ARCHGEOM.WINDER_CLEAR_HEIGHT` inputs, then one standard deviation each | `rm_arch_geom_winder_clear_height_propagate` |
| `ARCHGEOM.WINDER_TREAD_U` | `ARCHGEOM.WINDER_TREAD` inputs, then one standard deviation each | `rm_arch_geom_winder_tread_propagate` |

`ARCHGEOM.TRUNCATED_PRISM_VOLUME_U` takes the nine corner and height numbers as single cells, not the ranges of the plain function. The polygon functions, `GRID_VOLUME` and the flag functions (`RAMP_CHECK`, `STAIR_CHECK`) are not in scope.

## Errors

`#NUM!` means invalid numeric input (including a malformed or nonnumeric array,
a noninteger grid column count, or a wrong array length) or a nonfinite result.
`#VALUE!` represents other C-library failures, including null pointers, caught
panics and unknown errors. Excel can also reject an argument before calling
the UDF. Detailed C error fields are not exposed in worksheet results.

## Polygon tools

| Function | Inputs | Result |
|---|---|---|
| `ARCHGEOM.POLYGON_TRIANGULATE` | Ring as flat x,y pairs | Triangle count then zero-based index triples |
| `ARCHGEOM.POLYGON_CLIP_HALF_PLANE` | Ring; four line coordinates x0,y0,x1,y1 | Vertex count then clipped x,y pairs |
| `ARCHGEOM.POLYGON_CLIP_CONVEX` | Ring; strictly convex clip ring | Vertex count then clipped x,y pairs |
| `ARCHGEOM.POLYGON_OFFSET` | Ring; signed distance; positive miter limit | Vertex count then offset x,y pairs |

Call `=ARCHGEOM.POLYGON_OFFSET(A1:H1,1,2)` for the square
`0,0,4,0,4,4,0,4`. It spills `4,-1,-1,5,-1,5,5,-1,5`.
Coordinates and distance use one length unit. Counts, indices and the miter limit
have no unit. Positive distance grows the ring; negative distance shrinks it.
The directed line keeps its left side, including its boundary. An empty clip returns 0.
All calculations use double precision. Rings must be simple, finite, nonzero-area rings
with no repeated closing point or consecutive collinear corners. Either orientation works.
Invalid, disconnected, vanished or self-intersecting geometry returns `#NUM!`.
A range that cannot be read returns `#NUM!`. Results above 4095 coordinate pairs
or 2730 triangles return `#NUM!`; convex scratch capacity is also 4095 pairs.
Reference rows are read in place by `excel-xll/tests/replay.c`, including the square example.

## Example

Enter the three successful formulas below with a leading `=` in Excel. They
exercise pitch, roof and volume modules; the fourth rejects a zero run. The
harness prints these results at 12 significant digits and checks this block.

<!-- expected output of the XLL harness example -->
```text
ARCHGEOM.RAFTER_LENGTH(12,0.5) = 13.416407865
ARCHGEOM.ROOF_SURFACE_AREA(80,0.75) = 100
ARCHGEOM.SPHERICAL_CAP_VOLUME(3,1) = 8.37758040957
ARCHGEOM.RAFTER_LENGTH(0,0.5) = #NUM!
```

## Technical notes

The full gate is run from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc` and the installed Rust target
`x86_64-pc-windows-gnu`; the runtime harness additionally requires Wine. The
gate reports missing prerequisites as `SKIPPED`. A full XLL check requires all
three. The final line of a successful gate is `GATE GREEN`.

The same gate builds
`target/xll/harness.exe` from `harness.c`, `replay.c` and `docs.c` as separate
translation units, so the document check runs in the existing harness step.

### The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations for the
public Excel C interface, expressed from the public reference. No Microsoft
SDK file is in the tree or fetched by the build. These declarations are project
text under MIT OR Apache-2.0, not a redistributed SDK header. No additional
reference citation or claim of having read reference text is made here.

Compile-time size checks pin the supported layout: 8-byte pointers, 2-byte
UTF-16 `XCHAR`, 32-byte `XLOPER12`, and its `xltype` at byte offset 24. The
reference arm requires a union padded to 24 bytes with 8-byte alignment. Registration and UDF calls
are exercised by the harness; the assertions do not claim support for 32-bit
Excel or other platforms.

### Lint and tests

The cross build uses C11, `-O2`, `-Werror`, and these GCC flags:

```text
-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

The gate runs clang-tidy with `excel-xll/.clang-tidy`, the Windows GNU target
and MinGW system headers when installed. It runs cppcheck with `--platform=win64`,
`--std=c11`, `--enable=warning,style,performance,portability`,
`--error-exitcode=1` and `--inline-suppr` when installed. An exception must use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The Wine harness checks registration of all 32 UDFs, error mapping and result
bits against the native fixture replay. It also requires exactly one table
row for every registered Excel ID and compares the four example lines below
with exported UDF results formatted with 12 significant digits. On a mismatch
it prints the first differing document line, the computed value and the text
found. Missing documentation, missing markers and truncated blocks fail.
Run the gate to generate `target/xll/fixture_results.tsv`, or rerun the built
harness from the repository root with the gate's environment:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_archgeom.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix stays in `target/xll/wine`. The DLL overrides disable `mscoree` and
`mshtml`; the harness does not need Wine's .NET or HTML components. Wine tests
the XLL interface without installing Excel; you still check loading
and worksheet behavior in Excel on Windows.
