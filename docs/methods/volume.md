# Methods of the module `volume`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## average_end_area_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: take the section area `A(x)` linear in the distance `x` along the axis: `A(x) = A1 + (A2 - A1) x/L`. Then `V = integral of A(x) dx` over `0..L` is `L A1 + (A2 - A1) L/2 = L (A1 + A2)/2`. This is the code. It is exact for a linear `A` and an approximation otherwise; it exceeds the prismoidal value by `L (A1 - 2 Am + A2)/3`, as the difference of the two rules shows.

Source: derived in this repository from elementary geometry; no source text was read.

## cone_frustum_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the end sections of a cone frustum are circles with the areas `A1 = pi r1^2` and `A2 = pi r2^2`. Put them in the frustum formula `V = h (A1 + A2 + sqrt(A1 A2))/3` (see `frustum_volume`): `sqrt(A1 A2) = pi r1 r2` for `r1, r2 >= 0`, so `V = pi h (r1^2 + r1 r2 + r2^2)/3`. For `r1 = r2 = r` this is the cylinder `pi r^2 h`; for `r2 = 0` it is the cone `pi r1^2 h/3`.

Source: derived in this repository from elementary geometry; no source text was read.

## frustum_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a frustum of a pyramid (or cone) with the end areas `A1` and `A2` and the height `h` has similar sections, so every length of a section is linear in the distance `x` from the first end and `sqrt(A)` is linear. With `p = sqrt(A1)` and `q = sqrt(A2)` the middle section has `sqrt(Am) = (p + q)/2`, thus `Am = (p + q)^2/4`. Simpson's rule is exact for the quadratic `A(x)` (see `prismoidal_volume`): `V = h (p^2 + (p + q)^2 + q^2)/6 = h (2 p^2 + 2 p q + 2 q^2)/6 = h (A1 + A2 + sqrt(A1 A2))/3`, because `p q = sqrt(A1 A2)` for `p, q >= 0`. The code returns this value for areas `>= 0`; a zero area gives the pyramid `h A/3`.

Source: derived in this repository from elementary geometry; no source text was read.

## grid_volume

What it calculates: earthwork volume of a height grid by the four-point rule and volume under a triangle with three heights.

Equation (symbols and units are in the spec `spec/grid_volume.yaml`): dx dy / 4 * sum w (h - datum), w = 1 corner, 2 edge, 4 inside; |plan area| (h1 + h2 + h3) / 3

Range and errors: heights and datum finite; dx, dy finite and > 0; columns >= 2 and at least 2 rows; non-zero plan area; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: write normalized cell coordinates `u = x/dx`, `v = y/dy`, each in `[0,1]`. The bilinear interpolant is `z00 (1-u)(1-v) + z10 u(1-v) + z01 (1-u)v + z11 uv`, with `zij = hij - datum`. Each basis factor integrates to `1/2` in its coordinate, so each product integrates to `1/4`; multiplying by the Jacobian `dx dy` gives `dx dy (z00+z10+z01+z11)/4`. Thus, over one cell `dx` by `dy` the height is the bilinear function through the four corner heights `h - datum`. The integral of a bilinear function over a rectangle is the area times the value at the centre, which is the mean of the four corner values, so one cell gives `dx dy (h00 + h10 + h01 + h11)/4`. When the cells are summed, a corner point of the grid lies in one cell, a point on an edge in two cells and an inner point in four cells. The point therefore enters the total with the weight `w = 1, 2, 4`, and `V = (dx dy/4) sum w (h - datum)`. The code applies exactly these weights. Sign: a height below the datum counts negative, so the result is the net volume.

Source: derived in this repository from elementary geometry; no source text was read.

## prismoidal_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the volume is `V = integral of A(x) dx` over `0..L`, `A` the area of the section at the distance `x` along the axis. Simpson's rule `L (A1 + 4 Am + A2)/6`, with `A1 = A(0)`, `Am = A(L/2)`, `A2 = A(L)`, is exact when `A` is a polynomial of degree 3 or less. Check with `A = 1, x, x^2, x^3`: the exact integrals are `L, L^2/2, L^3/3, L^4/4`; the rule gives `L (1 + 4 + 1)/6 = L`, `L (0 + 4 L/2 + L)/6 = L^2/2`, `L (0 + 4 L^2/4 + L^2)/6 = L^3/3`, and `L (0 + 4 L^3/8 + L^3)/6 = L^4/4`. The rule is linear in `A`, so it is exact for every cubic. The code takes `A1`, `Am`, `A2` and `L` as given and returns this value; a prismoid (ends in parallel planes, sides plane) has a section area that is a quadratic in `x`, so the result is exact.

Source: derived in this repository from elementary geometry; no source text was read.

## spherical_cap_volume

What it calculates: volumes of prismoids, average end areas, pyramid and cone frustums and spherical caps.

Equation (symbols and units are in the spec `spec/volume.yaml`): L (A1 + 4 Am + A2) / 6; L (A1 + A2) / 2; h (A1 + A2 + sqrt(A1 A2)) / 3; pi h (r1^2 + r1 r2 + r2^2) / 3; pi h^2 (3 r - h) / 3

Range and errors: areas and radii finite and >= 0; lengths finite and > 0; cap height in [0, 2 r]; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a sphere of radius `r`; the cap has the height `h` (0 to `2 r`) and the section at the depth `x` below the top has the radius squared `r^2 - (r - x)^2 = 2 r x - x^2` (Pythagoras on the sphere). Its area is `pi (2 r x - x^2)`. The integral over `0..h` is `pi (r h^2 - h^3/3) = pi h^2 (3 r - h)/3`. This is the code. Check: `h = 2 r` gives `pi 4 r^2 (3 r - 2 r)/3 = 4 pi r^3/3`, the whole sphere; `h = 0` gives 0.

Source: derived in this repository from elementary geometry; no source text was read.

## truncated_prism_volume

What it calculates: earthwork volume of a height grid by the four-point rule and volume under a triangle with three heights.

Equation (symbols and units are in the spec `spec/grid_volume.yaml`): dx dy / 4 * sum w (h - datum), w = 1 corner, 2 edge, 4 inside; |plan area| (h1 + h2 + h3) / 3

Range and errors: heights and datum finite; dx, dy finite and > 0; columns >= 2 and at least 2 rows; non-zero plan area; f32 overflow gives NotFinite (tested).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: parameterize the triangle by `P = P1 + u(P2-P1) + v(P3-P1)`, with `0 <= u <= 1`, `0 <= v <= 1-u`. The affine height is `h1(1-u-v) + h2 u + h3 v`. The Jacobian is twice the absolute plan area. On this reference triangle, the integrals of `u` and `v` are both `1/6`, since `integral_0^1 u(1-u) du = 1/6` and the domain is symmetric. The integral of `1` is `1/2`, so `1-u-v` also integrates to `1/6`. Multiplying gives `|plan area| (h1+h2+h3)/3`, independent of vertex orientation. Equivalently, over a plan triangle the height is a linear function of the plan position, through the three corner heights `h1, h2, h3` (measured from the datum). The integral of a linear function over a triangle is the area times the value at the centroid. The value of a linear function at the centroid is the mean of its values at the three corners, `(h1 + h2 + h3)/3`. Hence `V = |plan area| (h1 + h2 + h3)/3`. The code uses the absolute value of the plan area, so the order of the corners does not change the sign; a zero plan area is an error.

Source: derived in this repository from elementary geometry; no source text was read.

## grid_volume_u

Derivation: with fixed grid topology, write `S = sum w_i (h_i - datum)` and
`A = dx dy / 4`. The value is obtained by calling the plain function on
the nominal inputs in the caller's work slice, preserving its operation order.
The analytic partial derivatives are `dV/dh_i = A w_i`,
`dV/ddatum = -A sum w_i`, `dV/ddx = S dy / 4`, and `dV/ddy = S dx / 4`.
Independent contributions are accumulated with hypot, avoiding squared overflow.
Exact inputs contribute zero even if their unused derivative would overflow.

Precision: derivatives and standard deviation are evaluated in f64, then the
standard deviation is rounded to the caller's type. The nominal value uses the
plain function in the caller's type. Spacings within two standard deviations
of zero produce a near-limit warning. Correlations require a caller model.

Source: derived here from the weighted sum; no source text was read.
