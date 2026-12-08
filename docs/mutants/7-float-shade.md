Previously not caught: 11; killed by this row: 0; equivalent: 11.

Locations are line and column numbers; the function and the operator find the place if
lines move. Equivalence is for the sealed `Float` implementations (`f32` and `f64`) and
for calls through the public API. The same 11 sites are in
`docs/mutants/6-float-shade.md`; this row read each claim again in the code.

| Location | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `src/float.rs:146:30`, `f64_to_f32` | first `\|` to `^` | `0x7f80_0000` has only bits 23 to 30 and `low_u32(fraction >> 29)` has only bits 0 to 22, so OR and XOR give the same bits. |
| `src/float.rs:149:51`, `f64_to_f32` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is clear and OR and XOR with `1 << 52` give the same value. |
| `src/float.rs:152:76`, `f64_to_f32` | `\|` to `^` | The same masked `fraction` has bit 52 clear, so OR and XOR with `1 << 52` give the same rounding input. |
| `src/float.rs:156:25`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31 and no `magnitude` arm sets bit 31, so OR and XOR give the same bits. |
| `src/float.rs:189:54`, `whole_to_u32` | `\|` to `^` | The mask `0x000f_ffff_ffff_ffff` clears bit 52, so OR and XOR with `1 << 52` give the same significand. |
| `src/polygon.rs:292:36`, `polygon_with_holes_props` | `<` to `<=` | The two differ only when `sums.cross` is zero, and `shoelace` returns the "has zero area" error for that outer ring before this line. |
| `src/shade.rs:79:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI` (`TAU` is exactly `2 * PI`), and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:82:10`, `shadow_angles` | `>` to `>=` | At `d == PI` the subtraction gives exactly `-PI`, and the `d <= -T::PI` correction gives back exactly `PI` before `d` is used. |
| `src/shade.rs:96:42`, `shadow_angles` | `>` to `>=` | `cd` is the libm cosine of a finite `d`, and it is not zero for the values next to plus or minus pi/2 (scan in `tests/mutants_5_float_shade.rs`). |
| `src/shade.rs:262:10`, `clamp_fraction` | `<` to `<=` | At equality `v` is exactly one, so returning `v` or `T::ONE` gives the same bits. |
| `src/shade.rs:335:41`, `finite_overhang_shade` | `>` to `>=` | A zero `horizontal_angle` of either sign has a zero tangent, so the earlier `t == T::ZERO` branch returns before the extension is chosen. |

`tests/mutants_7_float_shade.rs` adds evidence for the two wraps of `shadow_angles`: a
difference of exactly a half turn gives `+PI` and a sun that does not face the wall.
