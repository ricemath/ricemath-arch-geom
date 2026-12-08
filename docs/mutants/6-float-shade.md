Previously not caught: 11; killed by this row: 0; equivalent: 11.

Locations are the line and column numbers of the work packet; the function and the
operator find the place if lines move. Equivalence is for the sealed `Float`
implementations (`f32` and `f64`) and for calls through the public API. The same 11
sites are in `docs/mutants/4-float-shade.md` and `docs/mutants/5-float-shade.md`; this
row read each claim again in the code.

| Location | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `src/float.rs:146:30`, `f64_to_f32` | first `\|` to `^` | `0x7f80_0000` has only bits 23 to 30 and `low_u32(fraction >> 29)` has only bits 0 to 22, so OR and XOR give the same bits. |
| `src/float.rs:149:51`, `f64_to_f32` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is clear and OR and XOR with `1 << 52` give the same value. |
| `src/float.rs:152:76`, `f64_to_f32` | `\|` to `^` | The same masked `fraction` has bit 52 clear, so OR and XOR with `1 << 52` give the same rounding input. |
| `src/float.rs:156:25`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31 and every `magnitude` arm is at most `0x7fff_ffff` (the normal arm reaches at most `0x7f80_0000` after a carry), so OR and XOR give the same bits. |
| `src/float.rs:189:54`, `whole_to_u32` | `\|` to `^` | The mask `0x000f_ffff_ffff_ffff` clears bit 52, so OR and XOR with `1 << 52` give the same significand. |
| `src/polygon.rs:292:36`, `polygon_with_holes_props` | `<` to `<=` | The two differ only when `sums.cross` is zero, and then `area` starts at zero, each hole only subtracts, and the `area <= T::ZERO` check returns an error before `signed_area` is used. |
| `src/shade.rs:79:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI` (`TAU` is exactly `2 * PI`), and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:82:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI`, and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:96:42`, `shadow_angles` | `>` to `>=` | `cd` is the libm cosine of a finite `d` in `(-PI, PI]`, and no binary32 or binary64 value is close enough to plus or minus pi/2 for the cosine to round to zero (scan in `tests/mutants_5_float_shade.rs`). |
| `src/shade.rs:262:10`, `clamp_fraction` | `<` to `<=` | At equality `v` is exactly one, so returning `v` or `T::ONE` gives the same bits. |
| `src/shade.rs:335:41`, `finite_overhang_shade` | `>` to `>=` | A zero `horizontal_angle` of either sign has a zero tangent, so the earlier `t == T::ZERO` branch returns before the extension is chosen. |

`tests/mutants_6_float_shade.rs` adds evidence for the `float.rs` and `polygon.rs`
claims: every sampled `f32` value (subnormal, normal, binade edge, largest finite, both
signs) goes through `f64` and back with the same bits, exact midpoints round to even,
NaN keeps its sign, counts at powers of two up to 2^24 are exact, and a flat outer ring
with or without a hole gives an error. These tests cannot kill an equivalent mutant.
