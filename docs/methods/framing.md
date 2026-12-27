# Methods of the module `framing`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## hip_roof_framing

What it calculates: common, hip and jack rafter groups of a hip roof over a rectangle, into a caller buffer.

Equation (symbols and units are in the spec `spec/framing.yaml`): common=(w/2)*sqrt(1+p^2); hip=(w/2)*hypot(sqrt 2,p); jack k=k*s*sqrt(1+p^2), 8 per k with k*s<w/2; commons at x=k*s with w/2<=x<=l-w/2, two sides

Range and errors: length >= width > 0, pitch > 0, spacing > 0 with at most 1000000 spacings along the length; BufferTooSmall gives the needed group count.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the plan has the width `w`, the length `l` and four equal pitches `p`. A common rafter goes from the eave to the ridge, the plan run is `w/2`, so its length is `(w/2) sqrt(1 + p^2)` (see `rafter_length`). Equal pitches meet along the 45 degree line in plan, so the hip has the plan run `(w/2) sqrt(2)` (the diagonal of a square with the side `w/2`) and the rise `p w/2`. Pythagoras gives the length `sqrt((w/2)^2 2 + (p w/2)^2) = (w/2) sqrt(2 + p^2)`. A jack rafter that starts at the distance `k s` from the corner (`s` the spacing, `k = 1, 2, ...`) meets the 45 degree hip after the plan run `k s`, since the hip line `y = x` gives equal distances to both eaves; its length is `k s sqrt(1 + p^2)`. It exists while `k s < w/2`. There are four corners with two eaves each, so there are 8 jacks for each `k`. The common rafters stand at the same marks `x = k s` between the two hips, in the range `w/2 <= x <= l - w/2`, on two sides of the ridge. The code counts these and writes the lengths.

Source: derived in this repository from elementary geometry; no source text was read.
