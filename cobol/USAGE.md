# Stair openings, framing and shading from COBOL

Use the caller-owned records in `cobol/copy/`. The double calls take COMP-2
scalars. Float records and buffers use COMP-1; use the generated
`rm_cobol_<name>_f32` entry points for float calls because COBOL promotes scalar
value arguments. These adapters only cast inputs and call the existing C export.

Generate and build from the checkout:

```sh
python3 -I cobol/gen_cobol.py
cc -std=c99 -Icapi/include -c cobol/generated/float_calls.c -o target/cobol/float_calls.o
cobc -x -free -I cobol/copy cobol/test/replay.cob target/cobol/float_calls.o target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/replay
target/cobol/replay target/wasm/fixture_results.tsv
```

The replay reads the reference records in place, compares all result bits and
C error positions, and requires all 41 functions in both precisions. Its output
for this checkout is `replay: 3984 rows agree`.

## `winder_tread`

```cobol
           CALL STATIC "rm_archgeom_winder_tread" USING
               BY VALUE ANGLE
               BY VALUE INNER-DISTANCE
               BY VALUE STAIR-WIDTH
               BY VALUE WALKLINE-DISTANCE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

The widths and area of a wedge-shaped stair tread.

Inputs: angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numeric inputs must be finite. Record fields follow the C header order.

Result: narrow_width, walkline_width and wide_width are L; area is L². Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `flight_clear_height`

```cobol
           CALL STATIC "rm_archgeom_flight_clear_height" USING
               BY VALUE TOTAL-RISE
               BY VALUE TOTAL-RUN
               BY VALUE OPENING-START
               BY VALUE OPENING-HEIGHT
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

Clear height above a straight flight at an opening edge.

Inputs: total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numeric inputs must be finite. Record fields follow the C header order.

Result: vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `winder_clear_height`

```cobol
           CALL STATIC "rm_archgeom_winder_clear_height" USING
               BY VALUE TURN
               BY VALUE WINDER-RISE
               BY VALUE OPENING-ANGLE
               BY VALUE OPENING-HEIGHT
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

Clear height above a winder flight at an opening angle.

Inputs: turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numeric inputs must be finite. Record fields follow the C header order.

Result: Vertical clear height in L. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `headroom_opening_start`

```cobol
           CALL STATIC "rm_archgeom_headroom_opening_start" USING
               BY VALUE TOTAL-RISE
               BY VALUE TOTAL-RUN
               BY VALUE OPENING-HEIGHT
               BY VALUE MIN-CLEAR
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

The latest opening edge that gives your requested clear height.

Inputs: total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numeric inputs must be finite. Record fields follow the C header order.

Result: Distance from the first riser in L; it can exceed total_run. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `stair_landings`

```cobol
           CALL STATIC "rm_archgeom_stair_landings" USING
               BY VALUE TOTAL-RISE
               BY VALUE MAX-RISER
               BY VALUE MAX-FLIGHT-RISE
               BY VALUE TREAD-DEPTH
               BY VALUE LANDING-DEPTH
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

Splits equal risers into flights with landings.

Inputs: total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numeric inputs must be finite. Record fields follow the C header order.

Result: risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `rafter_cuts`

```cobol
           CALL STATIC "rm_archgeom_rafter_cuts" USING
               BY VALUE PITCH-A
               BY VALUE PITCH-B
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

Backing and side-cut angles at a right-angle roof corner.

Inputs: pitch_a and pitch_b are positive rise/run ratios. All numeric inputs must be finite. Record fields follow the C header order.

Result: backing_a, backing_b, side_cut_a and side_cut_b are radians. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `hip_roof_framing`

```cobol
           CALL STATIC "rm_archgeom_hip_roof_framing" USING
               BY VALUE LENGTH
               BY VALUE WIDTH
               BY VALUE PITCH
               BY VALUE SPACING
               BY REFERENCE GROUPS
               BY VALUE OUT-LEN
               BY REFERENCE WRITTEN
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

Lists common, hip and jack rafters for an equal-pitch rectangular roof.

Inputs: length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numeric inputs must be finite. Record fields follow the C header order.

Result: Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `overhang_fins_shade`

```cobol
           CALL STATIC "rm_archgeom_overhang_fins_shade" USING
               BY REFERENCE OVERHANG
               BY VALUE FIN-PROJECTION
               BY VALUE WIDTH
               BY VALUE HEIGHT
               BY VALUE VERTICAL-ANGLE
               BY VALUE HORIZONTAL-ANGLE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

The fraction of a window shaded by an overhang and side fins.

Inputs: overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. All numeric inputs must be finite. Record fields follow the C header order.

Result: Shaded fraction in [0, 1], including overlap only once. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## `window_grid_shade`

```cobol
           CALL STATIC "rm_archgeom_window_grid_shade" USING
               BY REFERENCE OVERHANG
               BY VALUE FIN-PROJECTION
               BY REFERENCE GRID
               BY VALUE VERTICAL-ANGLE
               BY VALUE HORIZONTAL-ANGLE
               BY REFERENCE CELLS
               BY VALUE OUT-LEN
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING CODE-V
```

The shaded area of each window in a rectangular grid.

Inputs: overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. All numeric inputs must be finite. Record fields follow the C header order.

Result: cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing.

Errors: nonzero CODE-V and the detail record report the invalid field, overflow or a short buffer. The `_f32` adapter has the same result fields.

## Example

[`examples/stair_framing.cob`](examples/stair_framing.cob) calls all nine functions
and prints their fields in the reference order. Build and run it with:

```sh
cobc -x -free -I cobol/copy cobol/examples/stair_framing.cob target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/example
target/cobol/example
```

```text
winder_tread: 1.092604 2.731512 4.370419 8.194537  
flight_clear_height: 3.500000 2.799999  
winder_clear_height: 3.500000  
headroom_opening_start: 4.000000  
stair_landings: 16.000000 2.000000 1.000000 8.000000 8.000000 0.187500 1.500000 5.200000  
rafter_cuts: 0.250686 0.522710 1.033113 0.694738  
hip_roof_framing: 0.000000 4.000000 3.750000 1.000000 4.000000 4.802343 2.000000 8.000000 2.500000  
overhang_fins_shade: 0.221242  
window_grid_shade: 1.092604 1.327456 2.420061  
```
