# Methods of the module `arc`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## arc_from_chord_rise

What it calculates: radius, central angle, chord, rise, arc length and segment area of a circular arc from a chord and a rise or a radius and an angle.

Equation (symbols and units are in the spec `spec/arc.yaml`): tan(angle / 4) = 2 h / c; R = (c^2 / 4 + h^2) / (2 h); c = 2 R sin(angle / 2); h = 2 R sin^2(angle / 4); s = R angle; A = R^2 (angle - sin angle) / 2 (series below 1)

Range and errors: chord, rise, radius finite and > 0; angle in (0, 2 pi); tiny rise (series), semicircle and more tested; f32 overflow gives NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## arc_from_radius_angle

What it calculates: radius, central angle, chord, rise, arc length and segment area of a circular arc from a chord and a rise or a radius and an angle.

Equation (symbols and units are in the spec `spec/arc.yaml`): tan(angle / 4) = 2 h / c; R = (c^2 / 4 + h^2) / (2 h); c = 2 R sin(angle / 2); h = 2 R sin^2(angle / 4); s = R angle; A = R^2 (angle - sin angle) / 2 (series below 1)

Range and errors: chord, rise, radius finite and > 0; angle in (0, 2 pi); tiny rise (series), semicircle and more tested; f32 overflow gives NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).
