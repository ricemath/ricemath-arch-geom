# Methods of the module `polygon_offset`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## polygon_offset

What it calculates: mitred inward and outward offset of a simple polygon with a miter limit; length units for coordinates and distance, dimensionless limit and counts.

Equation (symbols and units are in the spec `spec/polygon_offset.yaml`): tip = p + d(n1+n2)/(1+n1.n2); mitre ratio^2 = 2/(1+n1.n2); bevel p+d n1, p+d n2 at a diverging corner when ratio > miter_limit

Range and errors: finite simple rings, either orientation kept; positive distance outward, negative inward; miter_limit >= 1; output holds n to 2n vertices; vanishing gives Vanished; crossing, touching or splitting gives SelfIntersecting (no polygon list).

Steps of the code: not yet written here (gap).

Source: elementary offset-line geometry, derived without reading source text. This repository derives it; the full derivation is not yet written (gap).
