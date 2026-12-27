# Methods of the module `shade`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## fin_shade

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: check the inputs (`projection` and `width` > 0, `gap` >= 0, `|horizontal_angle|` < pi/2); evaluate `(projection * |tan(horizontal_angle)| - gap) / width`; clamp to `[0, 1]`; check that the result is finite.

Derivation: the plan view is the horizontal plane. Let the wall be the line `y = 0` with the outward normal along `+n`, and let `s` be the coordinate along the wall. The unit vector to the sun, projected on the horizontal plane and scaled to length 1, is `(cos H, sin H)` in the axes `(n, s)`; its angle with the normal is the horizontal shadow angle `HSA = H`, so `tan HSA = sin H / cos H` is the ratio of the sideways to the outward component. A vertical fin of depth `P` (measured out from the wall), taller than the window and at one side edge of the window, has its outer edge at the point `(n, s) = (P, 0)` of the fin side. A sun ray through this edge continues away from the sun: for each unit that it goes back along `-n` it moves `|tan HSA|` sideways, away from the sun side. When it reaches the wall after the distance `P` it has moved `P |tan HSA|` along the wall, towards the window if the fin is on the sun side of the window. The fin has the gap `g` between its own plane and the window edge, so the shadow edge enters the window at `P |tan HSA| - g` from the window side edge. The shaded fraction of the width `W` is this length divided by `W`; a negative value means that the shadow ends before the window (no shade, clamp to 0) and a value above 1 means that the whole width is shaded (clamp to 1). Because the fin has no height limit, the same fraction holds at each height. Only the absolute value of `tan HSA` matters: the caller puts the fin on the sun side, as the sign of `H` says. The range `|HSA| < pi/2` keeps `tan` finite; at `HSA = 0` the shadow length is 0 and the result is 0 for every `gap >= 0`.

Source: derived in this repository from plane geometry; no source text was read.

## finite_overhang_shade

What it calculates: window area fraction shaded by a finite overhang with side extensions.

Equation (symbols and units are in the spec `spec/finite_overhang.yaml`): v=tan(vertical); t=abs(tan(horizontal)); e=right for positive horizontal, left otherwise; integrate clamp((min(projection,(width+e-x)/t)*v-gap)/height,0,1) over x in [0,width], divide by width; t=0 uses infinite overhang

Range and errors: projection, width, height finite positive; gap, left, right finite nonnegative; vertical in [0,pi/2), horizontal in (-pi/2,pi/2); checked intermediate overflow gives NotFinite.

Steps of the code: check the inputs in the order of the error list; `v = tan(vertical)`, `reach = P v`; if `reach <= gap` return 0; `t = |tan(horizontal)|`; if `t = 0` return `clamp((reach - gap)/H)`; choose `e` (right extension for a positive horizontal angle, left otherwise); `span = w + e`; the plateau value is `clamp((reach - gap)/H)`; the breakpoints are `full = clip(span - min(P, (gap + H)/v) t)` and `end = clip(span - gap t / v)`, with `clip` to `[0, w]`; the result is the plateau area up to `full` plus the trapezoid between `full` and `end`, divided by `w`, and clamped.

Derivation: use the wall coordinates `x` along the window (`0 <= x <= w`) and `y` down from the underside of the plate; the window top is `gap` below the plate and its bottom is `gap + H` below it. The plate lies at `x` from `-left` to `w + right`, from the wall out to the depth `P`. The sun ray that reaches the wall at `(x, y)` comes from the sun side; going back from the wall along the ray, the ray rises by `v` for each unit of distance in front of the wall (`v = tan VSA`) and moves sideways by `t` for each unit (`t = |tan HSA|`). It is at the height of the plate when the distance in front of the wall is `d = y / v` (for `v = 0` no point with `y > 0` is in shade). At this distance the ray has moved sideways to `x + d t` (the horizontal angle is positive when the sun side is the side of `+x`; for a negative angle mirror the axis, which exchanges `left` and `right`; this is why the code takes `e = right` for a positive angle). The ray hits the plate if (1) `d <= P` (not past the outer edge) and (2) the point `x + d t` is not past the end: `x + d t <= w + e`, that is `d <= (w + e - x)/t` for `t > 0`. The ray point cannot be past the other end, because `x + d t >= x >= 0 > -left`. So the point `(x, y)` is in shade exactly when `y <= v D(x)` with `D(x) = min(P, (w + e - x)/t)`, and the shadow depth below the plate at `x` is `s(x) = v D(x)`. For `t = 0` the end condition is empty and `D = P`. The shadow covers the window height from `gap` to `gap + H` in the amount `clamp(s(x) - gap, 0, H)`, so the shaded fraction of the column at `x` is `f(x) = clamp((s(x) - gap)/H, 0, 1)`, and the area fraction is the mean `(1/w) times the integral of f(x) dx` over `[0, w]`.
`D` is the smaller of a constant and a straight line that falls with slope `-1/t`, so `s(x)` is constant for `x <= x0 = w + e - P t` and falls linearly after that; `f` is a clamp of a linear function of `s`, so `f` is piecewise linear with these parts: `f = plateau = clamp((P v - gap)/H, 0, 1)` while `s >= gap + H` or `s` is constant (this ends at `full`, where `s = min(P v, gap + H)`, that is `D = min(P, (gap + H)/v)`, so `full = w + e - min(P, (gap + H)/v) t`); a linear part between `full` and `end`, where `s` reaches `gap` (`D = gap/v`, so `end = w + e - gap t / v`); and 0 after `end`. Both breakpoints are clipped to `[0, w]`. A piecewise linear function has an exact integral: the plateau area `plateau * full` plus the trapezoid `(end - full)(f(full) + f(end))/2`; `f(end) = 0` by the definition of `end` unless `end` was clipped, and the code evaluates `f` at the clipped points so the formula is exact in each case. If `P v <= gap` the shadow never reaches the window and the result is 0 (the early return). The division by `w` gives the fraction in `[0, 1]`.

Source: derived in this repository from plane and line geometry; no source text was read.

## overhang_projection

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: check `gap >= 0`, `height > 0`, `vertical_angle` in `(0, pi/2)` and `fraction` in `[0, 1]`; evaluate `(gap + fraction * height) / tan(vertical_angle)`; check that the result is finite.

Derivation: see `overhang_shade` below for the drawing. The shadow edge of an overhang of the projection `P` is `P tan VSA - g` below the top of the window, and the shaded fraction of the height `H` is `f = (P tan VSA - g)/H` when `0 <= f <= 1`. Solve this for `P`: `f H = P tan VSA - g`, so `P = (g + f H)/tan VSA`. The division is allowed because `VSA` is in `(0, pi/2)`, where `tan VSA > 0` and finite. The clamp of `overhang_shade` is not needed: a fraction in `[0, 1]` that is the input is the same as the unclamped value, so this function is the inverse of `overhang_shade` on that range. With `f = 0` the projection is the least depth that reaches the window top (`g / tan VSA`); with `f = 1` it is the least depth that shades the whole height. A larger `tan VSA` (higher sun) needs a smaller projection. The result is not negative because `g >= 0`, `f >= 0`, `H > 0`.

Source: derived in this repository from plane geometry; no source text was read.

## overhang_shade

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: check `projection > 0`, `gap >= 0`, `height > 0`, `vertical_angle` in `[0, pi/2)`; evaluate `(projection * tan(vertical_angle) - gap) / height`; clamp to `[0, 1]`; check that the result is finite.

Derivation: take the vertical plane at right angles to the wall (the profile plane). The overhang is long (no sideways end), so every vertical plane of this family gives the same section: the outer edge of the overhang is the point at the distance `P` in front of the wall and at the height `g` above the top of the window. The sun ray in this plane makes the angle `VSA` above the horizontal; going back from the sun, the ray falls by `tan VSA` for each unit of distance towards the wall. The ray that passes the outer edge falls by `P tan VSA` while it goes the distance `P` to the wall, so it reaches the wall `P tan VSA` below the plate, which is `P tan VSA - g` below the top of the window. All wall points above this height are in the shadow of the plate (the plate shades at each smaller depth, too) and all points below it are lit. The shaded height of the window is `P tan VSA - g` limited to `0 .. H`, so the shaded fraction is `clamp((P tan VSA - g)/H, 0, 1)`. The value is 0 when `P tan VSA <= g` (the shadow ends above the window; in particular for `VSA = 0`) and 1 when the shadow reaches the bottom. The fraction of the window area is the same, because the window is a rectangle and the shadow edge is a horizontal line. `VSA < pi/2` keeps `tan` finite.

Source: derived in this repository from plane geometry; no source text was read.

## shadow_angles

What it calculates: horizontal and vertical shadow angles of the sun on a wall, and the shaded fraction of a window under an overhang or beside a fin.

Equation (symbols and units are in the spec `spec/shade.yaml`): HSA = wrap(az - wall az); VSA = atan2(sin alt, cos alt cos HSA); overhang clamp((P tan VSA - g) / H, 0, 1); projection (g + f H) / tan VSA; fin clamp((P |tan HSA| - g) / W, 0, 1)

Range and errors: altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi]; shading angles below pi/2; lengths > 0, gap >= 0, fraction in [0, 1]; the sun position is an input (with ricemath-solar, not a dependency).

Steps of the code: check each input for finiteness and range; `d = azimuth - wall_azimuth`; reduce `d` to `(-pi, pi]` with two conditional subtractions of `2 pi` for `d > pi` and two conditional additions for `d <= -pi`; `horizontal = d`; `vertical = atan2(sin alt, cos alt cos d)`; `facing = (alt > 0 and cos d > 0)`.

Derivation: take the axes `(n, s, z)`: `n` along the outward normal of the wall, `s` along the wall, `z` up. The azimuth of the wall is the azimuth of `n`; if the azimuth of the sun is `a` and that of the wall is `a_w`, the sun direction in the horizontal plane makes the angle `H = a - a_w` with `n`, measured towards `s`. The altitude `alt` is the angle above the horizontal plane. The unit vector to the sun is thus `(cos alt cos H, cos alt sin H, sin alt)`: the horizontal part has the length `cos alt` and the direction `H`, the vertical part is `sin alt`. A change of `H` by a whole turn does not change the vector, so `H` is reduced to `(-pi, pi]`; the inputs lie in `[-2 pi, 2 pi]`, so `a - a_w` lies in `[-4 pi, 4 pi]`, and two steps of `2 pi` at each end are enough. This reduced `H` is the horizontal shadow angle: the angle between `n` and the projection of the ray on the horizontal plane. The profile plane is the plane that holds `n` and the vertical; the projection of the ray on it drops the `s` component and has the components `(cos alt cos H, sin alt)` in the axes `(n, z)`. The vertical shadow angle is the angle of this projection above the horizontal, `VSA = atan2(sin alt, cos alt cos H)`; the function `atan2` keeps the right quadrant, so `VSA` lies in `(-pi, pi]` and for `cos H < 0` (the sun behind the wall) it is larger than `pi/2`. For `cos H > 0` and `alt >= 0`, `tan VSA = tan alt / cos H >= tan alt`, so the profile angle is at least the altitude, and equal for `H = 0`. The sun is in front of the wall and above the horizon exactly when the `n` component `cos alt cos H` and the `z` component `sin alt` are both positive, which is `alt > 0` and `cos H > 0` (for `|alt| < pi/2`); the code writes this as `facing`.

Source: derived in this repository from vector geometry; no source text was read.
