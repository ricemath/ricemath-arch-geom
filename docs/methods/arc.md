# Methods of the module `arc`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## arc_from_chord_rise

What it calculates: radius, central angle, chord, rise, arc length and segment area of a circular arc from a chord and a rise or a radius and an angle.

Equation (symbols and units are in the spec `spec/arc.yaml`): tan(angle / 4) = 2 h / c; R = (c^2 / 4 + h^2) / (2 h); c = 2 R sin(angle / 2); h = 2 R sin^2(angle / 4); s = R angle; A = R^2 (angle - sin angle) / 2 (series below 1)

Range and errors: chord, rise, radius finite and > 0; angle in (0, 2 pi); tiny rise (series), semicircle and more tested; f32 overflow gives NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: let the circle have radius `R`, centre `O`, and let the chord `c` subtend the central angle `t` (`angle` in the code). The bisector of `t` meets the chord at right angles at its middle, so the right triangle with the hypotenuse `R` and the angle `t/2` at `O` gives `c/2 = R sin(t/2)` and the distance from `O` to the chord `R cos(t/2)`. The rise is `h = R - R cos(t/2)`; with `1 - cos(u) = 2 sin^2(u/2)` and `u = t/2` this is `h = 2 R sin^2(t/4)`. Dividing the two relations, `h/(c/2) = (1 - cos(t/2))/sin(t/2)`, and with the half-angle rules `1 - cos(u) = 2 sin^2(u/2)` and `sin(u) = 2 sin(u/2) cos(u/2)` the quotient is `tan(u/2) = tan(t/4)`, so `tan(t/4) = 2h/c` and `t = 4 atan(2h/c)`. Pythagoras in the right triangle `O`, middle of the chord, end of the chord gives `R^2 = (c/2)^2 + (R - h)^2`; the terms `R^2` cancel and `2 R h = c^2/4 + h^2`, so `R = (c^2/4 + h^2)/(2h)`. The arc length is `s = R t` (definition of the radian). The segment is the sector `R^2 t/2` less the triangle `O`, `A`, `B` of area `(1/2) R^2 sin(t)`, so `A = R^2 (t - sin t)/2`. For small `t` the subtraction `t - sin t` loses digits; the series `t - sin t = t^3/6 - t^5/120 + t^7/5040 - ...` has no cancellation and the code uses it where the text of the range says (series below 1). Range: `t` in `(0, 2 pi)`; for `t > pi` the same formulas hold with `h > R` because `cos(t/2) < 0`.

Source: derived in this repository from elementary geometry; no source text was read.

## arc_from_radius_angle

What it calculates: radius, central angle, chord, rise, arc length and segment area of a circular arc from a chord and a rise or a radius and an angle.

Equation (symbols and units are in the spec `spec/arc.yaml`): tan(angle / 4) = 2 h / c; R = (c^2 / 4 + h^2) / (2 h); c = 2 R sin(angle / 2); h = 2 R sin^2(angle / 4); s = R angle; A = R^2 (angle - sin angle) / 2 (series below 1)

Range and errors: chord, rise, radius finite and > 0; angle in (0, 2 pi); tiny rise (series), semicircle and more tested; f32 overflow gives NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: let the circle have radius `R`, centre `O`, and let the chord `c` subtend the central angle `t` (`angle` in the code). The bisector of `t` meets the chord at right angles at its middle, so the right triangle with the hypotenuse `R` and the angle `t/2` at `O` gives `c/2 = R sin(t/2)` and the distance from `O` to the chord `R cos(t/2)`. The rise is `h = R - R cos(t/2)`; with `1 - cos(u) = 2 sin^2(u/2)` and `u = t/2` this is `h = 2 R sin^2(t/4)`. Dividing the two relations, `h/(c/2) = (1 - cos(t/2))/sin(t/2)`, and with the half-angle rules `1 - cos(u) = 2 sin^2(u/2)` and `sin(u) = 2 sin(u/2) cos(u/2)` the quotient is `tan(u/2) = tan(t/4)`, so `tan(t/4) = 2h/c` and `t = 4 atan(2h/c)`. Pythagoras in the right triangle `O`, middle of the chord, end of the chord gives `R^2 = (c/2)^2 + (R - h)^2`; the terms `R^2` cancel and `2 R h = c^2/4 + h^2`, so `R = (c^2/4 + h^2)/(2h)`. The arc length is `s = R t` (definition of the radian). The segment is the sector `R^2 t/2` less the triangle `O`, `A`, `B` of area `(1/2) R^2 sin(t)`, so `A = R^2 (t - sin t)/2`. For small `t` the subtraction `t - sin t` loses digits; the series `t - sin t = t^3/6 - t^5/120 + t^7/5040 - ...` has no cancellation and the code uses it where the text of the range says (series below 1). Range: `t` in `(0, 2 pi)`; for `t > pi` the same formulas hold with `h > R` because `cos(t/2) < 0`.

Source: derived in this repository from elementary geometry; no source text was read.
