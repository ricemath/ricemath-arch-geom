# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner-approved oracle
environment `ricemath-oracles`; no other virtual environment). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Route O (each stated closed form at 60 digits; the segment area at 120) and route S (an independent mpmath calculation: asin and sin / cos forms, a search for the counts, Green's theorem by `mpmath.quad` along polygon edges, `mpmath.quad` of cross-section areas, plane normals and cross products, the sun vector and the wall normal, `mpmath.quad` of a circular segment). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the method of the seed code and of each stub module doc. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The cases, the input error rows, the scales and the tolerance factors; route X (numpy and math float64 of the plain forms). Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ by more than 1e-30 of the value, when the oracle and the mirror do not agree on a finite result, or when the mirror differs from the oracle on a count or a flag. |

Run from the repository root (about 10 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
