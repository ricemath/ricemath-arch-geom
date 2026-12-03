# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and numbered calls | Implemented |
| 2: JavaScript wrapper | Pending |
| 3: gate, types and fixture replay | Pending |
| 4: wrapper document and example | Pending |

## Module ABI

| Number | Function | Arguments | Results in field order |
|---|---|---|---|
| 0 | `pitch_angle` | `rise run` | `value` |
| 1 | `pitch_from_angle` | `angle` | `value` |
| 2 | `slope_factor` | `pitch` | `value` |
| 3 | `rafter_length` | `run pitch` | `value` |
| 4 | `hip_valley` | `rise pitch_a pitch_b` | `plan_length length pitch plan_angle dihedral` |
| 5 | `roof_surface_area` | `plan_area pitch` | `value` |
| 6 | `gable_end_area` | `span pitch` | `value` |
| 7 | `prismoidal_volume` | `a1 am a2 length` | `value` |
| 8 | `average_end_area_volume` | `a1 a2 length` | `value` |
| 9 | `frustum_volume` | `a1 a2 height` | `value` |
| 10 | `cone_frustum_volume` | `r1 r2 height` | `value` |
| 11 | `spherical_cap_volume` | `radius height` | `value` |
| 12 | `arc_from_chord_rise` | `chord rise` | `radius angle chord rise arc_length area` |
| 13 | `arc_from_radius_angle` | `radius angle` | `radius angle chord rise arc_length area` |
| 14 | `stair_layout` | `total_rise max_riser tread` | `#risers riser #treads total_run angle nosing_line step_sum` |
| 15 | `stair_check` | `riser tread riser_min riser_max tread_min tread_max step_sum_min step_sum_max` | `?riser_ok ?tread_ok ?step_sum_ok` |
| 16 | `ramp_layout` | `total_rise max_slope max_run_rise landing` | `#runs run_rise run_length slope_length total_length angle` |
| 17 | `ramp_check` | `rise run max_slope max_run_rise` | `?slope_ok ?rise_ok` |
| 18 | `polygon_props` | `v @ ..` | `area signed_area perimeter cx cy` |
| 19 | `polygon_volume_under_plane` | `z0 gx gy v @ ..` | `value` |
| 20 | `shadow_angles` | `altitude azimuth wall_azimuth` | `horizontal vertical ?facing` |
| 21 | `overhang_shade` | `projection gap height vertical_angle` | `value` |
| 22 | `overhang_projection` | `gap height vertical_angle fraction` | `value` |
| 23 | `fin_shade` | `projection gap width horizontal_angle` | `value` |
| 24 | `polygon_with_holes_props` | `v @ ..` | `area signed_area perimeter cx cy` |
| 25 | `curved_ramp_slopes` | `rise turn centre_radius width` | `inner centre outer centre_length` |
| 26 | `resultant_slope` | `running cross` | `value` |
| 27 | `hip_valley_at_corner` | `rise pitch_a pitch_b corner` | `plan_length length pitch plan_angle dihedral` |
| 28 | `finite_overhang_shade` | `projection gap left right width height vertical_angle horizontal_angle` | `value` |
| 29 | `spiral_stair_layout` | `total_rise max_riser turn walkline_radius` | `#risers riser #treads tread_angle walkline_tread walkline_angle rise_per_turn` |
| 30 | `grid_volume` | `columns dx dy datum h @ ..` | `value` |
| 31 | `truncated_prism_volume` | `x1 y1 x2 y2 x3 y3 h1 h2 h3` | `value` |

All argument/result slots are little-endian f64, including the f32 call: it rounds floating inputs to f32, calls the core in f32, and widens floating results exactly. `#` marks a numeric integer count and `?` a numeric boolean (0 or 1). Vertices (`v @ ..`) are x,y pairs through the end of the list. Function 19 places z0,gx,gy first, as in its replay closure. Function 24 encodes each ring as its vertex count followed by x,y pairs: outer first, then zero or more holes, with no ring count. Function 30 puts columns,dx,dy,datum first, then heights (`h @ ..`), in row order. Function 31 has exactly three vertex pairs followed by three heights. Structural counts must be whole numbers in [0,16777216]; they do not undergo f32 rounding. No current result requires an integer wider than 53 bits. Such an integer's ABI encoding is an f64 slot containing `f64::from_bits(integer)`, for a later wrapper to decode as BigInt rather than convert numerically.

The module exports memory and these plain C functions (no wasm-bindgen). Linked C-library exports are also present; consumers use the numbered interface below:

| Export, prefixed `rm_archgeom_wasm_` | Input | Output |
|---|---|---|
| `args` | u32 count | u32 byte address of zeroed f64 slots |
| `call`, `call_f32` | u32 function number | i32 status |
| `result_ptr`, `result_len` | none | u32 byte address, u32 slot count |
| `error_ptr` | none | u32 byte address of detail record |
| `function_count` | none | u32 count |
| `function_name` | u32 number | u32 address of static C string, or 0 |
| `status_name` | i32 status | u32 address of static C string |
| `version` | none | u32 address of static core version C string |

Call `args(count)`, refresh the memory view, fill every slot, then call either precision export. On success, read `result_len()` f64 values at `result_ptr()`. On failure the result list is empty; read `error_ptr()` for details. An unknown number, wrong count, malformed slice framing, or list over 16777216 slots returns 100 (`bad_call`). Excessive `args` returns 0 and subsequent calls return 100 until another valid `args`. Status 0 means success. Core statuses use the C library's kind and argument-position encoding: `kind + 256 * (position + 1)` when attributed. Kinds are 1 invalid_input, 2 not_finite, 3 null_pointer, 4 panic, 5 unknown_error; only core kinds 1, 2 and 5 arise from this safe dispatcher. Other status names come from the C library; unknown kinds give `unknown`. Wasm panics trap.

The detail record is the C library's 208-byte layout, shared by both precisions: code i32 at 0; set u32 at 4; expected/found/index u64 at 8/16/24; expected_value/found_value f64 at 32/40; field C UTF-8 char[32] at 48; reason C UTF-8 char[128] at 80. Success zeroes the entire record. Current errors have set=0 and zero numeric fields; core field/reason text is retained. Codes use C argument positions, including vertices_len at polygon position 1 and limits at stair_check position 2. For appended functions, positions follow their Rust parameters, grouping each struct or slice as one parameter.

Storage belongs to the instance; do not free, resize, or write result/detail/string storage. Argument storage remains valid until the next `args`; results until the next allocation/call; detail until the next allocation/call. Refresh all memory views after an export that may allocate, since memory growth detaches old views. Strings are static, null-terminated UTF-8. Use one call at a time per instance. Native state is thread-local. Numbers 0–23 preserve C export order; 24–31 append core-only functions by module order because they have no root re-export yet. The crate requires std for its buffers; the geometry core remains allocation-free.