# Methods of the module `polygon_triangulate`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## polygon_triangulate

What it calculates: ear clipping into original indices; length units for coordinates, dimensionless indices and counts.

Equation (symbols and units are in the spec `spec/polygon_triangulate.yaml`): oriented determinant ear containment; remove n-3 ears and emit last triangle

Range and errors: finite simple rings, either orientation; no consecutive collinear points, repeated closing point, or touching edges; exact predicates in T; buffer errors give needed counts; disconnected clipping is rejected.

Steps of the code: not yet written here (gap).

Source: elementary determinant geometry and ear clipping, derived without reading source text. This repository derives it; the full derivation is not yet written (gap).
