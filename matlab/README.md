# MATLAB and Octave bindings

See [the full MATLAB guide](../docs/matlab.md) for installation and examples.

## Whole task functions

`ricemath.archgeom.roof_areas(kind, length, width, pitch, overhang)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`ricemath.archgeom.stair_design(total_rise, max_riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, opening_height, min_clear)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (has_opening_start is false and opening_start is NaN for a single riser). Inputs broadcast as for the other wrappers; single inputs compute in single precision.
