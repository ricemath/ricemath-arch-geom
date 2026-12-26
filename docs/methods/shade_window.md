# Methods of the module `shade_window`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## overhang_fins_shade

What it calculates: window area fraction shaded by an overhang with side fins, and shaded area of a window grid.

Equation (symbols and units are in the spec `spec/shade_window.yaml`): shaded fraction = (integral of the overhang fraction over [0, w+D-fw] + the fin strip inside the window) / w, fw=fin_projection*abs(tan(horizontal))

Range and errors: as finite_overhang_shade; fin_projection >= 0; spacings >= 0; columns and rows in 1..=16777216; BufferTooSmall gives rows*columns.

Steps of the code: not yet written here (gap).

Source: Method derived from plane and line geometry in the module doc: shade_window; no source text read. This repository derives it; the full derivation is not yet written (gap).

## window_grid_shade

What it calculates: window area fraction shaded by an overhang with side fins, and shaded area of a window grid.

Equation (symbols and units are in the spec `spec/shade_window.yaml`): shaded fraction = (integral of the overhang fraction over [0, w+D-fw] + the fin strip inside the window) / w, fw=fin_projection*abs(tan(horizontal))

Range and errors: as finite_overhang_shade; fin_projection >= 0; spacings >= 0; columns and rows in 1..=16777216; BufferTooSmall gives rows*columns.

Steps of the code: not yet written here (gap).

Source: Method derived from plane and line geometry in the module doc: shade_window; no source text read. This repository derives it; the full derivation is not yet written (gap).
