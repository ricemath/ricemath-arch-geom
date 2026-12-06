Previously not caught: 11; killed by this row: 0; equivalent: 11.

These locations use the original line numbers from the work packet; the function and
expression identify the mutation if lines move. Equivalence concerns the sealed
`Float` implementations (`f32` and `f64`) and calls through the public API.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/float.rs:116`, `f64_to_f32`, column 30 | first `\|` to `^` | The exponent mask `0x7f80_0000` occupies bits 23–30 and `fraction >> 29` occupies only bits 0–22, so their OR and XOR agree before the separate quiet-NaN bit is ORed in. |
| `src/float.rs:119`, `f64_to_f32` | `\|` to `^` | The fraction mask clears bit 52, so OR and XOR both insert the hidden bit without changing any fraction bit. |
| `src/float.rs:122`, `f64_to_f32` | `\|` to `^` | The same masked fraction has bit 52 clear in the normal-number arm, so inserting the hidden bit with OR or XOR gives identical rounding input. |
| `src/float.rs:126`, `f64_to_f32` | `\|` to `^` | `sign` contains only bit 31 and every magnitude arm leaves bit 31 clear, so their OR and XOR give identical result bits. |
| `src/float.rs:157`, `whole_to_u32` | `\|` to `^` | Masking with `0x000f_ffff_ffff_ffff` clears bit 52, so OR and XOR insert the same hidden bit. |
| `src/polygon.rs:278`, `polygon_with_holes_props` | `<` to `<=` | The only differing case is a zero outer cross sum, which `shoelace` rejects before returning its sums. |
| `src/shade.rs:73`, `shadow_angles`, first positive wrap | `>` to `>=` | At the newly included `d == PI` case, subtraction gives exactly `-PI` and the later negative-wrap correction restores exactly `PI` before any result uses `d`. |
| `src/shade.rs:76`, `shadow_angles`, second positive wrap | `>` to `>=` | At `d == PI` the additional subtraction similarly produces exactly `-PI`, which the subsequent negative-wrap correction restores exactly to `PI`. |
| `src/shade.rs:90`, `shadow_angles`, cosine comparison | `>` to `>=` | The sealed types use libm cosine on a finite wrapped angle near `[-PI, PI]`, whose represented inputs cannot reach either irrational zero at plus or minus mathematical pi/2 or approach it closely enough for cosine to round to zero. |
| `src/shade.rs:249`, `clamp_fraction` | `<` to `<=` | At equality the argument is exactly positive one, so returning the argument or `T::ONE` gives the same bits. |
| `src/shade.rs:316`, `finite_overhang_shade` | `>` to `>=` | Either signed zero horizontal angle has zero tangent and returns through the earlier `t == T::ZERO` branch, so the extension choice cannot see equality. |

The cosine claim includes the rounding boundary: binary64 `FRAC_PI_2` and its
successor straddle the mathematical root, whereas binary32 `FRAC_PI_2` and its
predecessor straddle it; their cosine magnitudes are normal numbers, many orders
above underflow, and the other represented angles in this interval are farther
from the roots. The new grazing test checks both adjacent inputs and their negatives.
The wrap endpoint test checks both types and three-pi differences, allowing for
rounding when the azimuth difference is first formed in binary32.

`tests/mutants_3_float_shade.rs` also checks rejection of zero-area outer rings,
exact saturation at one and both signed zero horizontal angles with unequal
extensions. These tests support the equivalence arguments; they cannot kill an
equivalent mutation. Existing float unit tests already check every binary32 exponent,
rounding ties, signed special values and integer-count binade boundaries.

Validation uses cargo-mutants 27.1.0. The full three-file enumeration was attempted,
but its measured build time exceeded the session budget. The gate initially encountered
exhausted shared temporary storage. A focused run selects all eleven listed locations
(and the other generated operator replacements at those same locations). Temporary
files and tool caches are redirected into ignored `target/` directories where needed;
no repository configuration is changed. The full enumeration is not claimed complete.

The focused run tested 28 generated mutations: 17 caught, 11 missed, zero timeouts
and zero unviable mutations. Its eleven MISSED entries are exactly the eleven
rows above; the tool exits 2 because equivalent mutations still count as missed.
The five new tests pass in both default and `no_std` gate runs (0.03 seconds total
in the initial focused test run). No line in `src/` was changed.

Gate limitation: all stages through the XLL build and static analysis pass, but
the installed Wine launcher fails before the UDF harness starts because it tries
to create its server directory under read-only `/run/user/1000`; runtime-directory
overrides did not change that path. The gate therefore exits 1 and does not reach
`GATE GREEN`. No gate check or protected configuration was weakened to bypass it.

The remaining MATLAB gate commands passed separately: generated-file checks,
lint, metrics, MEX compilation and the Octave suite, including 2,034 fixture rows
with zero differences (7.434 seconds). Octave's package test requires temporary
output outside the repository, so it used the task's writable temporary root.
Thus the Wine harness is the only gate stage not executed successfully.
