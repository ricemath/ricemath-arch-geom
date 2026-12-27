# Methods of the module `polygon`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## polygon_props

What it calculates: area, signed area, perimeter and centroid of a simple polygon, and the volume under a sloped plane over it.

Equation (symbols and units are in the spec `spec/polygon.yaml`): shoelace sums about the first vertex: 2A = sum(x_i y_{i+1} - x_{i+1} y_i); cx = sum((x_i + x_{i+1}) c_i) / (6A); V = A (z0 + gx cx + gy cy)

Range and errors: at least 3 finite vertices, nonzero area, either orientation; far from the origin, nearly flat, tiny and huge (f32 NotFinite) tested.

Steps of the code: check that there are at least 3 vertices and that all coordinates are finite; take the first vertex `O` as the origin and form `a_i = P_i - O`; for each edge (the last edge goes back to the first vertex) compute `c_i = a_i x b_i` with `b_i = a_(i+1)` (the cross product `ax*by - bx*ay`), and the sums of `c_i`, of `(ax + bx) c_i`, of `(ay + by) c_i` and of the edge lengths `hypot(dx, dy)`; a zero sum of `c_i` is an error (zero area); `signed_area = sum(c_i)/2`, `area = |signed_area|`, and `cx = Ox + sum((ax + bx) c_i) / (3 sum c_i)`, the same for `cy`.

Derivation: the area of a region `R` with the boundary `C` (counter-clockwise) is `A = (1/2) closed integral over C of (x dy - y dx)`; this is Green's theorem for the field `(-y, x)/2`, whose curl is 1. The boundary of the polygon is the union of the straight edges from `P_i` to `P_(i+1)`. On such an edge, with `P(s) = P_i + s (P_(i+1) - P_i)`, `s` in `[0, 1]`, `x dy - y dx = (x_i + s Dx)(Dy) ds - (y_i + s Dy)(Dx) ds = (x_i Dy - y_i Dx) ds` where `Dx = x_(i+1) - x_i` and `Dy = y_(i+1) - y_i`; the terms in `s` cancel and the integral over `s` is `x_i Dy - y_i Dx = x_i y_(i+1) - x_(i+1) y_i = c_i`. So `2A = sum c_i`. The sign is plus for a counter-clockwise ring and minus for a clockwise ring, so `sum c_i / 2` is the signed area and its absolute value is the area; a sum of 0 has no area and the code refuses it.
First moment: the term `c_i / 2` is also the signed area of the triangle `(O, P_i, P_(i+1))` (half the cross product of its two sides from `O`), and the centroid of that triangle is `(P_i + P_(i+1))/3` (O is the origin of the coordinates). The first moment is additive over the signed triangles: the part of the plane that is covered with the opposite sign cancels, which is Green's theorem again. So `A cx = sum (c_i/2) (x_i + x_(i+1))/3 = sum c_i (x_i + x_(i+1))/6`, and the same for `y`; dividing by `A = sum c_i/2` gives `cx = sum c_i (x_i + x_(i+1)) / (3 sum c_i)`, which is the same for both orientations (numerator and denominator change sign together).
The area and the centroid do not change when the origin is moved by `O` (the signed triangles are replaced, but the sum is the same area, and the centroid is moved by `O`). The code takes the first vertex as the origin: the products `c_i` are formed from small differences, so there is less cancellation for a polygon far from the coordinate origin, and `O` is added to the centroid at the end. For `a_0 = 0` and `a_(n-1)`, two of the terms are 0. The perimeter is the sum of the edge lengths, the Euclidean norm `sqrt(Dx^2 + Dy^2)` of each edge; it does not depend on the orientation or the origin.

Source: derived in this repository from Green's theorem and the geometry of a triangle; no source text was read.

## polygon_volume_under_plane

What it calculates: area, signed area, perimeter and centroid of a simple polygon, and the volume under a sloped plane over it.

Equation (symbols and units are in the spec `spec/polygon.yaml`): shoelace sums about the first vertex: 2A = sum(x_i y_{i+1} - x_{i+1} y_i); cx = sum((x_i + x_{i+1}) c_i) / (6A); V = A (z0 + gx cx + gy cy)

Range and errors: at least 3 finite vertices, nonzero area, either orientation; far from the origin, nearly flat, tiny and huge (f32 NotFinite) tested.

Steps of the code: the sums of `polygon_props` about the first vertex `O`; check that `z0`, `gx`, `gy` are finite; the mean height at the centroid is `zc = (z0 + gx Ox + gy Oy) + (gx mx + gy my)` with `mx = sum((ax + bx) c_i) / (3 sum c_i)` and `my` likewise (the centroid relative to `O`); the result is `|sum c_i / 2| * zc`.

Derivation: the volume between the polygon `R` and the plane `z = z0 + gx x + gy y` is `V = integral over R of (z0 + gx x + gy y) dA`. The integral is linear in the function, so `V = z0 A + gx integral x dA + gy integral y dA`. By the definition of the centroid, `integral x dA = A cx` and `integral y dA = A cy`, so `V = A (z0 + gx cx + gy cy)`, which is the area times the height of the plane at the centroid. The area and the centroid come from the derivation of `polygon_props`. The sign: where the plane is below the `z = 0` plane the volume counts as negative (the formula is a signed integral), and the area is the positive area `|A|`, so a clockwise ring gives the same volume as the counter-clockwise ring. The code evaluates the plane at `O + (mx, my)` as `(z0 + gx Ox) + gy Oy` plus `gx mx + gy my`, which is the same value with smaller terms added last.

Source: derived in this repository from the integral over a polygon and `polygon_props`; no source text was read.

## polygon_with_holes_props

What it calculates: net area, signed area, total perimeter and centroid of a polygon with holes.

Equation (symbols and units are in the spec `spec/polygon_holes.yaml`): local shoelace sums per ring; A = A_outer - sum A_h; centroid = o + (A_outer*d_outer - sum A_h*d_h)/A; perimeter sums all boundaries

Range and errors: at least three finite vertices and nonzero area per ring; positive net area; no containment or intersection checks.

Steps of the code: the shoelace sums of the outer ring about its first vertex `o`: area `A_o = |sum c_i/2|`, centroid offset `d_o` from `o`; for each hole the same sums about its own first vertex `h`: area `A_h`, centroid offset `d_h = (h - o) + (moment / (3 sum c_i))` from `o`; `A = A_o - sum A_h`; the moments `A_o d_o - sum A_h d_h` in x and y; the perimeter is the sum of the perimeters of all rings; an `A` that is not positive is an error; the centroid is `o + moment / A`; the signed area has the sign of the outer ring.

Derivation: the region is the outer polygon without the holes: `R = R_outer minus (the union of the holes)`. The holes lie inside the outer ring and do not meet each other (the function does not check this; the caller guarantees it). Then the indicator of `R` is `1_outer - sum 1_h`, and integrals are linear in the indicator, so for any integrable `g`: `integral over R of g = integral over R_outer of g - sum integral over R_h of g`. With `g = 1` this gives the area `A = A_outer - sum A_h`. With `g = x` and `g = y` it gives the first moments `A cx = A_outer cx_outer - sum A_h cx_h` and the same for `y`. Each ring is treated with the derivation of `polygon_props` (area `A_o`, `A_h` as positive numbers, centroid by the shoelace sums about the ring's first vertex); the moments are expressed relative to the common point `o`, the first vertex of the outer ring, so `d_h = (h - o) + (centroid of the hole relative to h)`. Dividing the net moment by `A` and adding `o` gives the centroid of the region; this is the same as the formula with the minus sign for a hole. The boundary of the region is the outer ring and all hole rings, so the perimeter is the sum of all edge lengths. The signed area has the sign of the outer ring (its orientation); the holes are taken with their absolute areas, so the orientation of a hole does not change the result. If `A <= 0` the holes cover the outer region or more, which is an input error.

Source: derived in this repository from the additivity of the area integral and `polygon_props`; no source text was read.
