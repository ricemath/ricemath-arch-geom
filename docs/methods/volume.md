# Methods of the module `volume`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## average_end_area_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## cone_frustum_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## frustum_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## grid_volume

What it calculates: earthwork volume of a height grid by the four-point rule and volume under a triangle with three heights.

Equation (symbols and units are in the spec `spec/grid_volume.yaml`): dx dy / 4 * sum w (h - datum), w = 1 corner, 2 edge, 4 inside; |plan area| (h1 + h2 + h3) / 3

Range and errors: heights and datum finite; dx, dy finite and > 0; columns >= 2 and at least 2 rows; non-zero plan area; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and numerical integration (textbook relations; no book was read). Nobody read it (read: none).

## prismoidal_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## spherical_cap_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and trigonometry (textbook relations; no book was read for the seed). Nobody read it (read: none).

## truncated_prism_volume

What it calculates: earthwork volume of a height grid by the four-point rule and volume under a triangle with three heights.

Equation (symbols and units are in the spec `spec/grid_volume.yaml`): dx dy / 4 * sum w (h - datum), w = 1 corner, 2 edge, 4 inside; |plan area| (h1 + h2 + h3) / 3

Range and errors: heights and datum finite; dx, dy finite and > 0; columns >= 2 and at least 2 rows; non-zero plan area; f32 overflow gives NotFinite (tested).

Steps of the code: not yet written here (gap).

Source: Elementary plane and solid geometry and numerical integration (textbook relations; no book was read). Nobody read it (read: none).
