Previously not caught: 11; killed by this row: 0; equivalent: 11.

Locations are the line and column numbers of the work packet; the function and the
operator find the place if lines move. Equivalence is for the sealed `Float`
implementations (`f32` and `f64`) and for calls through the public API.

| Location | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `src/float.rs:146:30`, `f64_to_f32` | first `\|` to `^` | `0x7f80_0000` has only bits 23 to 30 and `low_u32(fraction >> 29)` has only bits 0 to 22, so OR and XOR give the same bits. |
| `src/float.rs:149:51`, `f64_to_f32` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is clear and OR and XOR with `1 << 52` give the same value. |
| `src/float.rs:152:76`, `f64_to_f32` | `\|` to `^` | The same masked `fraction` has bit 52 clear, so OR and XOR with `1 << 52` give the same rounding input. |
| `src/float.rs:156:25`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31 and every `magnitude` arm is at most `0x7fff_ffff`, so OR and XOR give the same bits. |
| `src/float.rs:189:54`, `whole_to_u32` | `\|` to `^` | The mask `0x000f_ffff_ffff_ffff` clears bit 52, so OR and XOR with `1 << 52` give the same significand. |
| `src/polygon.rs:292:36`, `polygon_with_holes_props` | `<` to `<=` | The two differ only when `sums.cross` is zero, and then `area` is zero and the `area <= T::ZERO` check returns an error before `signed_area` is used. |
| `src/shade.rs:79:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI`, and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:82:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI`, and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:96:42`, `shadow_angles` | `>` to `>=` | `cd` is the libm cosine of a finite `d` in `(-PI, PI]`, and no binary32 or binary64 value is close enough to plus or minus pi/2 for the cosine to round to zero. |
| `src/shade.rs:262:10`, `clamp_fraction` | `<` to `<=` | At equality `v` is exactly one, so returning `v` or `T::ONE` gives the same bits. |
| `src/shade.rs:335:41`, `finite_overhang_shade` | `>` to `>=` | A zero `horizontal_angle` of either sign has a zero tangent, so the earlier `t == T::ZERO` branch returns before the extension is chosen. |

`tests/mutants_4_float_shade.rs` checks the binary32 bits of NaN inputs (sign, quiet
bit, payload), of negative values in each magnitude arm, the counts at each power of
two up to 2^24, and the exact value one at the clamp of `overhang_shade`. These tests
support the claims above; they cannot kill an equivalent mutant. The `shadow_angles`
wrap, the grazing cosine and the signed zero horizontal angle are checked by
`tests/mutants_3_float_shade.rs`.

Validation: in this session the `cargo mutants` command was not permitted to run. The
mutants at `src/float.rs:146:30` and `src/float.rs:156:25` were applied by hand
together; the library tests and `tests/mutants_4_float_shade.rs` still passed, and the
edit was undone. The other nine entries rest on the code facts in the table.
