Mutants not caught before this row: 8; killed by this row: 2; listed as equivalent: 6.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/polygon.rs `polygon_with_holes_props`, `sums.cross < T::ZERO` | `<` to `<=` | `shoelace` returns an error for a zero cross sum, so `cross == 0` never reaches this line. |
| src/shade.rs `shadow_angles`, first `d > T::PI` | `>` to `>=` | For `d == PI` the mutant gives `-PI`, and the next test `d <= -PI` adds `TAU` and gives `PI` again, exactly. |
| src/shade.rs `shadow_angles`, second `d > T::PI` | `>` to `>=` | For `d == PI` the mutant gives `-PI`, and the next test `d <= -PI` adds `TAU` and gives `PI` again, exactly. |
| src/shade.rs `shadow_angles`, `cd > T::ZERO` | `>` to `>=` | `cd` is `cos(d)` of a float, which is never exactly 0, so the two comparisons agree. |
| src/shade.rs `clamp_fraction`, `v < T::ONE` | `<` to `<=` | For `v == 1` both branches return 1. |
| src/shade.rs `finite_overhang_shade`, `horizontal_angle > T::ZERO` | `>` to `>=` | Only `horizontal_angle == 0` differs, and it returns earlier because `t == 0`. |

Killed by this row: `<` to `==` and `delete -` at src/polygon.rs line 278, by the clockwise ring test in tests/mutants_2_shade_polygon.rs.
