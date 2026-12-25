# Methods of the module `stair_winder`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## winder_tread

What it calculates: winder tread widths at the narrow end, the walking line and the wide end, and the tread area.

Equation (symbols and units are in the spec `spec/stair_winder.yaml`): t=tan(angle/2); narrow=2*inner*t; walkline=2*(inner+walkline_distance)*t; wide=2*(inner+stair_width)*t; area=t*stair_width*(2*inner+stair_width)

Range and errors: angle in (0, PI); inner_distance and walkline_distance finite and not negative; stair_width finite and positive; walkline_distance not above stair_width; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary geometry of a wedge cut square to its bisector; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).
