# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not published and is
not signed. Owner decision D55: this add-in is never code-signed. The build has
no signing step, certificate placeholder or certificate requirement.

The XLL calls the f64 C library over the Rust core. It provides pure geometry;
every design limit comes from the caller. Lengths must use one consistent unit.
Check results before using them in a design.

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

### `WINDER_TREAD`

- **Call:** `=ARCHGEOM.WINDER_TREAD(angle, inner_distance, stair_width, walkline_distance)`
- **In plain words:** The widths and area of a wedge-shaped stair tread.
- **Inputs:** angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite.
- **Result:** narrow_width, walkline_width and wide_width are L; area is L². Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Widths come from the half-angle tangent; area is the difference of two triangles.

**Example:**

```excel
=ARCHGEOM.WINDER_TREAD(1, 1, 3, 1.5)
```

```text
[[1.092604979687581,2.731512449218952,4.370419918750324,8.194537347656857]]
```

### `FLIGHT_CLEAR_HEIGHT`

- **Call:** `=ARCHGEOM.FLIGHT_CLEAR_HEIGHT(total_rise, total_run, opening_start, opening_height)`
- **In plain words:** Clear height above a straight flight at an opening edge.
- **Inputs:** total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite.
- **Result:** vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Subtracts the nosing line height, then projects normal to that line.

**Example:**

```excel
=ARCHGEOM.FLIGHT_CLEAR_HEIGHT(3, 4, 2, 5)
```

```text
[[3.5,2.8]]
```

### `WINDER_CLEAR_HEIGHT`

- **Call:** `=ARCHGEOM.WINDER_CLEAR_HEIGHT(turn, winder_rise, opening_angle, opening_height)`
- **In plain words:** Clear height above a winder flight at an opening angle.
- **Inputs:** turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite.
- **Result:** Vertical clear height in L. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Subtracts the height gained at the opening angle.

**Example:**

```excel
=ARCHGEOM.WINDER_CLEAR_HEIGHT(2, 3, 1, 5)
```

```text
3.5
```

### `HEADROOM_OPENING_START`

- **Call:** `=ARCHGEOM.HEADROOM_OPENING_START(total_rise, total_run, opening_height, min_clear)`
- **In plain words:** The latest opening edge that gives your requested clear height.
- **Inputs:** total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite.
- **Result:** Distance from the first riser in L; it can exceed total_run. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Solves the straight nosing line height for the supplied clear height.

**Example:**

```excel
=ARCHGEOM.HEADROOM_OPENING_START(3, 4, 5, 2)
```

```text
4
```

### `STAIR_LANDINGS`

- **Call:** `=ARCHGEOM.STAIR_LANDINGS(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)`
- **In plain words:** Splits equal risers into flights with landings.
- **Inputs:** total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite.
- **Result:** risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Divides the rise into equal risers and balances them among flights.

**Example:**

```excel
=ARCHGEOM.STAIR_LANDINGS(3, 0.2, 1.6, 0.3, 1)
```

```text
[[15,2,1,8,7,0.2,1.6,4.9]]
```

### `RAFTER_CUTS`

- **Call:** `=ARCHGEOM.RAFTER_CUTS(pitch_a, pitch_b)`
- **In plain words:** Backing and side-cut angles at a right-angle roof corner.
- **Inputs:** pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite.
- **Result:** backing_a, backing_b, side_cut_a and side_cut_b are radians. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Projects the two roof planes onto sections through their shared rafter.

**Example:**

```excel
=ARCHGEOM.RAFTER_CUTS(0.5, 0.75)
```

```text
[[0.25068692312303453,0.522710087975713,1.0331130737016903,0.6947382761967031]]
```

### `HIP_ROOF_FRAMING`

- **Call:** `=ARCHGEOM.HIP_ROOF_FRAMING(length, width, pitch, spacing)`
- **In plain words:** Lists common, hip and jack rafters for an equal-pitch rectangular roof.
- **Inputs:** length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite.
- **Result:** Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Counts rafters at the supplied spacing and computes their sloping lengths.

**Example:**

```excel
=ARCHGEOM.HIP_ROOF_FRAMING(10, 6, 0.75, 2)
```

```text
[[0,4,3.75,1,4,4.802343178074636,2,8,2.5]]
```

### `OVERHANG_FINS_SHADE`

- **Call:** `=ARCHGEOM.OVERHANG_FINS_SHADE(overhang_range, fin_projection, width, height, vertical_angle, horizontal_angle)`
- **In plain words:** The fraction of a window shaded by an overhang and side fins.
- **Inputs:** projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite.
- **Result:** Shaded fraction in [0, 1], including overlap only once. Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Integrates the union of the overhang shadow and the fin strip.

**Example:**

```excel
=ARCHGEOM.OVERHANG_FINS_SHADE({1,0,0,0}, 0.5, 2, 3, 0.5, 0.2)
```

```text
0.22124281829231593
```

### `WINDOW_GRID_SHADE`

- **Call:** `=ARCHGEOM.WINDOW_GRID_SHADE(overhang_range, fin_projection, grid_range, vertical_angle, horizontal_angle)`
- **In plain words:** The shaded area of each window in a rectangular grid.
- **Inputs:** projection is positive L; gap, left, right and fin_projection are nonnegative L. Window dimensions are positive L; grid gaps are nonnegative L. Grid counts are positive integers at most 2**24. vertical_angle is in [0, pi/2) and abs(horizontal_angle) is less than pi/2 radians. All numbers must be finite.
- **Result:** cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Records spill in field order. Framing spills kind, count and length triples in one row. Grid shading spills all cells followed by total in one row.
- **Errors:** `#NUM!` names an invalid input or reports a result overflow.
- **Method:** Applies the shared shade geometry at each window position.

**Example:**

```excel
=ARCHGEOM.WINDOW_GRID_SHADE({1,0,0,0}, 0.5, {2,3,0.2,0.2,2,1}, 0.5, 0.2)
```

```text
[[1.092604979687581,1.3274569097538955,2.4200618894414765]]
```

## Errors

`#NUM!` means invalid numeric input (including a malformed or nonnumeric array,
a noninteger grid column count, or a wrong array length) or a nonfinite result.
`#VALUE!` represents other C-library failures, including null pointers, caught
panics and unknown errors. Excel can also reject an argument before calling
the UDF. Detailed C error fields are not exposed in worksheet results.

## Build

Run from the repository root. The full gate is:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc` and the installed Rust target
`x86_64-pc-windows-gnu`; the runtime harness additionally requires Wine. The
gate reports missing prerequisites as `SKIPPED`. A full XLL check requires all
three. The final line of a successful gate is `GATE GREEN`.

The gate builds the static C library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-arch-geom-capi
```

It then links `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_arch_geom_capi.a`,
`-static-libgcc -shared`, and the native libraries reported by
`cargo rustc -- --print native-static-libs`. The output to copy is
`target/xll/ricemath_archgeom.xll`. The same gate builds
`target/xll/harness.exe` from `harness.c`, `replay.c` and `docs.c` as separate
translation units, so the document check runs in the existing harness step.

## Install and unblock (owner steps)

1. Build the XLL or obtain the owner's build. Copy `ricemath_archgeom.xll` to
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

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. Only enable a build whose origin you trust. Organization
policy can prevent loading unsigned add-ins even after Unblock; the owner
must resolve that policy with their administrator. No signing step is part
of installation or the build.

## The declarations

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

## Lint and tests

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
the XLL interface without installing Excel; the owner still checks loading
and worksheet behavior in Excel on Windows.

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
