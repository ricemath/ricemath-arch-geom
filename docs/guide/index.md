# Architectural geometry how-to guides

Find roof pitch, stair and ramp layout, polygon area, solid volume, sun shading, and circular arc calculations in Rust.
Lengths share one caller-selected unit; areas use its square, volumes its cube, and angles radians.
Examples use the public crate-root API and run in [documentation example tests](../../tests/doc_examples.rs).

## What you can compute

The pages follow the task groups and order in the [README](../../README.md).

- [Roof pitch angle, slope factor and rafter length](roof-pitch-and-rafter-length.md): Convert rise/run to an angle and compute a common rafter length.
- [Stair rise, run and tread layout (Blondel)](stair-rise-run-and-tread-layout.md): Split a flight into equal risers and compare riser, tread and 2R + T with your limits.
- [Ramp slope, run length and landings](ramp-slope-and-landing-layout.md): Split a rise into equal ramp runs and check your slope and rise limits.
- [Polygon area, perimeter, centroid and volume under a plane](polygon-area-perimeter-and-centroid.md): Use the shoelace formula for a simple outline and integrate a sloped plane over it.
- [Prismoidal, frustum and spherical cap volumes](volume-of-prismoid-frustum-and-spherical-cap.md): Choose a solid-volume formula from end sections, a middle section, radii or cap height.
- [Hip and valley length and roof area](hip-and-valley-length-and-roof-area.md): Compute a roof intersection over a square corner, sloped surface area and gable triangle area.
- [Sun shadow angles, overhang and fin shading](sun-shadow-angles-overhang-and-fin-shading.md): Convert a supplied sun position into shadow angles and shaded window fractions.
- [Circular arc radius from chord and rise](circular-arc-radius-from-chord-and-rise.md): Find radius, arc length and circular segment area from sagitta or central angle.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a standard deviation for each measured input and get one for the result. The plain calls do not change.

## Which function do I need?

| Question or search words | Public functions | Page |
|---|---|---|
| What is the roof angle, rise over run, slope multiplier or common rafter length? | `pitch_angle`, `pitch_from_angle`, `slope_factor`, `rafter_length` | [Roof pitch](roof-pitch-and-rafter-length.md) |
| How many stair risers and treads? What is the Blondel step sum, 2R + T? | `stair_layout`, `stair_check` | [Stair layout](stair-rise-run-and-tread-layout.md) |
| How long is a ramp, and how many runs and intermediate landings? | `ramp_layout`, `ramp_check` | [Ramp layout](ramp-slope-and-landing-layout.md) |
| What are an outline's area, perimeter, centroid or volume below a sloped plane? Shoelace, surveyor's formula, Green's theorem? | `polygon_props`, `polygon_volume_under_plane` | [Polygon takeoff](polygon-area-perimeter-and-centroid.md) |
| What is earthwork volume from end areas, prismoidal volume, truncated pyramid or cone volume, or spherical cap volume? | `prismoidal_volume`, `average_end_area_volume`, `frustum_volume`, `cone_frustum_volume`, `spherical_cap_volume` | [Solid volumes](volume-of-prismoid-frustum-and-spherical-cap.md) |
| How long is a hip or valley rafter? What are the roof surface and gable areas? | `hip_valley`, `roof_surface_area`, `gable_end_area` | [Roof intersection and area](hip-and-valley-length-and-roof-area.md) |
| What are HSA, VSA, profile angle, shaded window fraction or required overhang depth? | `shadow_angles`, `overhang_shade`, `overhang_projection`, `fin_shade` | [Sun shading](sun-shadow-angles-overhang-and-fin-shading.md) |
| What is an arch's circle radius from chord and sagitta, curved wall length or circular segment area? | `arc_from_chord_rise`, `arc_from_radius_angle` | [Circular arcs](circular-arc-radius-from-chord-and-rise.md) |

All README task groups have pages. Each page gives inputs, errors, measured fixture errors and pitfalls.
The checks use limits you supply; the crate embeds no building-code limits.
See the [validation report](../validation-report.json) for measured errors and the [project plan](../../PLAN.md) for scope.
