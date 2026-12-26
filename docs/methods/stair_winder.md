# Methods of the module `stair_winder`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## winder_tread

What it calculates: winder tread widths at the narrow end, the walking line and the wide end, and the tread area.

Equation (symbols and units are in the spec `spec/stair_winder.yaml`): t=tan(angle/2); narrow=2*inner*t; walkline=2*(inner+walkline_distance)*t; wide=2*(inner+stair_width)*t; area=t*stair_width*(2*inner+stair_width)

Range and errors: angle in (0, PI); inner_distance and walkline_distance finite and not negative; stair_width finite and positive; walkline_distance not above stair_width; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a winder tread is an isosceles wedge with the apex angle `a`, bounded by two straight lines from the apex. At the distance `d` from the apex along the bisector the width at right angles to the bisector is `2 d tan(a/2)` (half the width `d tan(a/2)` in the right triangle with the angle `a/2`). With `d = inner`, `inner + walkline_distance` and `inner + stair_width` the three widths are `narrow = 2 inner t`, `walkline = 2 (inner + walkline_distance) t`, `wide = 2 (inner + stair_width) t`, `t = tan(a/2)`. The area of the trapezoid is the stair width times the mean of the narrow and the wide width: `stair_width (2 inner t + 2 (inner + stair_width) t)/2 = t stair_width (2 inner + stair_width)`. Check by the difference of two triangles: the wedge up to the distance `d` has the area `t d^2`, so `t [(inner + w)^2 - inner^2] = t w (2 inner + w)`.

Source: derived in this repository from elementary geometry; no source text was read.
