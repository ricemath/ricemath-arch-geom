Not caught before this row: 21; killed by this row: 17; listed as equivalent: 4.

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| src/shade.rs `shadow_angles`, first `if d > T::PI` (line 59 at the old commit) | `>` to `>=` | For d equal to pi the step gives -pi, and the next `d <= -T::PI` step adds TAU and gives exactly pi again. |
| src/shade.rs `shadow_angles`, second `if d > T::PI` (line 62 at the old commit) | `>` to `>=` | For d equal to pi the step gives -pi, and the next `d <= -T::PI` step adds TAU and gives exactly pi again. |
| src/shade.rs `shadow_angles`, `cd > T::ZERO` in `facing` (line 76 at the old commit, col 42) | `>` to `>=` | The cosine of a float near pi/2 is never exactly zero (about 6e-17 for f64), so `cd` is never equal to zero. |
| src/shade.rs `clamp_fraction`, `v < T::ONE` (line 193 at the old commit) | `<` to `<=` | When v equals one, both branches return a value with the bits of one. |
