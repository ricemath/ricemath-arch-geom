# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm) and `Error`.
- `pitch_angle`, `pitch_from_angle`, `slope_factor`, `rafter_length`: roof pitch, with unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for stair and ramp layouts and checks, polygon takeoffs, volumes, hips and
  valleys, sun shading and circular arcs; fixtures for all of them from an mpmath oracle, an independent
  mpmath route and numpy values; fixture, spec and lint checks in the gate.
