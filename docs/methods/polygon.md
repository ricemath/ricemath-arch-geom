# Methods of the module `polygon`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## polygon_props

What it calculates: area, signed area, perimeter and centroid of a simple polygon, and the volume under a sloped plane over it.

Equation (symbols and units are in the spec `spec/polygon.yaml`): shoelace sums about the first vertex: 2A = sum(x_i y_{i+1} - x_{i+1} y_i); cx = sum((x_i + x_{i+1}) c_i) / (6A); V = A (z0 + gx cx + gy cy)

Range and errors: at least 3 finite vertices, nonzero area, either orientation; far from the origin, nearly flat, tiny and huge (f32 NotFinite) tested.

Steps of the code: not yet written here (gap).

Source: Green's theorem and the shoelace (surveyor's) formula for the area and the centroid of a polygon (textbook relations; not read). Nobody read it (read: none).

## polygon_volume_under_plane

What it calculates: area, signed area, perimeter and centroid of a simple polygon, and the volume under a sloped plane over it.

Equation (symbols and units are in the spec `spec/polygon.yaml`): shoelace sums about the first vertex: 2A = sum(x_i y_{i+1} - x_{i+1} y_i); cx = sum((x_i + x_{i+1}) c_i) / (6A); V = A (z0 + gx cx + gy cy)

Range and errors: at least 3 finite vertices, nonzero area, either orientation; far from the origin, nearly flat, tiny and huge (f32 NotFinite) tested.

Steps of the code: not yet written here (gap).

Source: Green's theorem and the shoelace (surveyor's) formula for the area and the centroid of a polygon (textbook relations; not read). Nobody read it (read: none).

## polygon_with_holes_props

What it calculates: net area, signed area, total perimeter and centroid of a polygon with holes.

Equation (symbols and units are in the spec `spec/polygon_holes.yaml`): local shoelace sums per ring; A = A_outer - sum A_h; centroid = o + (A_outer*d_outer - sum A_h*d_h)/A; perimeter sums all boundaries

Range and errors: at least three finite vertices and nonzero area per ring; positive net area; no containment or intersection checks.

Steps of the code: not yet written here (gap).

Source: mpmath and numpy (BSD-3-Clause); values only, source not read. Nobody read it (read: none).
