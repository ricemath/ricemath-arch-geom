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
