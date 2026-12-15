Counts: 11 mutants not caught before this row, 0 killed by this row, 11 listed as equivalent.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/float.rs 146 (f64_to_f32) col 30 | `\|` to `^` | `0x7f80_0000` and `low_u32(fraction >> 29)` (23 bits) share no set bit, so OR and XOR give the same value. |
| src/float.rs 149 (f64_to_f32) col 51 | `\|` to `^` | `fraction` has 52 bits and `1 << 52` is above them, so the operands share no bit. |
| src/float.rs 152 (f64_to_f32) col 76 | `\|` to `^` | Same as line 149: `fraction` never has bit 52 set. |
| src/float.rs 156 (f64_to_f32) col 25 | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, so bit 31 is never in both. |
| src/float.rs 189 (whole_to_u32) col 54 | `\|` to `^` | The masked fraction has 52 bits and `1 << 52` is above them, so the operands share no bit. |
| src/polygon.rs 292 (polygon_with_holes_props) col 36 | `<` to `<=` | Only `sums.cross == 0` differs, and then `divisor` is 0 so the earlier `finite(...)` calls return an error before this line. |
| src/shade.rs 79 (shadow_angles) col 10 | `>` to `>=` | For `d == PI` the mutant gives `-PI`, and the later `d <= -PI` step adds `TAU` and gives `PI` again. |
| src/shade.rs 82 (shadow_angles) col 10 | `>` to `>=` | Same: a value that is exactly `PI` goes to `-PI` and the `d <= -PI` steps bring it back to `PI`. |
| src/shade.rs 96 (shadow_angles) col 42 | `>` to `>=` | `cd` is `cos` of a float angle, which is never exactly 0 (`cos(FRAC_PI_2)` is about 6e-17), so `cd == 0` does not occur. |
| src/shade.rs 262 (clamp_fraction) col 10 | `<` to `<=` | Only `v == ONE` differs, and both branches then give `ONE`. |
| src/shade.rs 335 (finite_overhang_shade) col 41 | `>` to `>=` | Only `horizontal_angle == 0` differs, but `t == ZERO` returns on the line before, so the branch is not reached. |
