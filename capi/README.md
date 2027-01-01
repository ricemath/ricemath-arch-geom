# ricemath-arch-geom C library

The header is `include/ricemath_archgeom.h`; the full guide is `docs/c-api.md`.

## Number types

The forms are `_f32` (`float`), `_ratio` (`rm_ratio` for each real input) and `_i64` (`int64_t` for each real input, never rounded above 2^53). Read the section `Number types` of `docs/c-api.md` for one example of each form and its output, and for the functions that have no such form (a list, a structure or an array as input or output). `tools/gen_capi_forms.py` writes these functions from `docs/number-forms.tsv`.

Example: `examples/number_forms.c`. Its output:

```text
f32: code 0, angle 0.463648
ratio: code 0, angle 0.463648
ratio, exact: code 0, volume 260/1
i64, exact: code 0, volume 260/1
i64, 2^53 + 1: kind 1
ratio, denominator 0: kind 1
ratio, 1/2: code 0, factor 1.118034
```
