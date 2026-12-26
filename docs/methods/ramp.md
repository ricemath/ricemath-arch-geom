# Methods of the module `ramp`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## RampCheck::all_ok

Definition: `slope_ok AND rise_ok`, the logical AND of the two flags that `ramp_check` sets. No input, no error.

## curved_ramp_slopes

What it calculates: running slopes at curved ramp edges and resultant slope.

Equation (symbols and units are in the spec `spec/curved_ramp.yaml`): r_in=centre_radius-width/2; r_out=centre_radius+width/2; slope=rise/(r*turn); centre_length=hypot(centre_radius*turn,rise); resultant=hypot(running,cross)

Range and errors: rise, turn, centre_radius and width finite and positive; width < 2*centre_radius; resultant inputs finite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a curved ramp has a constant rise per radian: the rise `rise` over the turn angle `turn`. At the radius `r` the path in plan has the length `r turn`, so the slope there is `rise/(r turn)`. The slope is steepest at the inner radius `r_in = R - w/2` and flattest at `r_out = R + w/2` (`R` the centre radius, `w` the width, `w < 2 R` so `r_in > 0`). The centre line is a helix on a cylinder of radius `R`; unrolled, the cylinder is a plane and the helix is the hypotenuse of a right triangle with the legs `R turn` and `rise`, so its length is `hypot(R turn, rise)`.

Source: derived in this repository from elementary geometry; no source text was read.

## ramp_check

What it calculates: the layout of a ramp in equal runs with landings, and a check of a run against a slope and a rise of the caller.

Equation (symbols and units are in the spec `spec/ramp.yaml`): n = max(ceil(H / hmax), 1); h = H / n; run = h / s; slope length hypot(run, h); total n run + (n - 1) landing; angle atan(s); checks rise / run <= s, rise <= hmax

Range and errors: lengths and slope finite and > 0; landing finite and >= 0; at most 2^24 runs; no limit value is built in (D13).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the function takes the layout of `ramp_layout` (see there: `n = max(ceil(H/hmax), 1)`, `h = H/n`, run `h/s`, `n - 1` landings) and compares with the limits that the caller gives: the slope `rise/run` must not exceed the limit slope and the rise of a run must not exceed the limit rise; both are inclusive. The result is the logical AND. No limit is built in; the rule is the definition of the check.

Source: derived in this repository from elementary geometry; no source text was read.

## ramp_layout

What it calculates: the layout of a ramp in equal runs with landings, and a check of a run against a slope and a rise of the caller.

Equation (symbols and units are in the spec `spec/ramp.yaml`): n = max(ceil(H / hmax), 1); h = H / n; run = h / s; slope length hypot(run, h); total n run + (n - 1) landing; angle atan(s); checks rise / run <= s, rise <= hmax

Range and errors: lengths and slope finite and > 0; landing finite and >= 0; at most 2^24 runs; no limit value is built in (D13).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: a run with the slope `s` has `rise/run = s`. The smallest number of equal runs with a rise not above `hmax` is `n = max(ceil(H/hmax), 1)`; each has the rise `h = H/n <= hmax`. The horizontal run is `h/s`, the slope length `hypot(run, h)` (Pythagoras) and the angle `atan(s)`. The `n` runs have `n - 1` landings between them, so the total horizontal length is `n run + (n - 1) landing`. The code returns these values.

Source: derived in this repository from elementary geometry; no source text was read.

## resultant_slope

What it calculates: running slopes at curved ramp edges and resultant slope.

Equation (symbols and units are in the spec `spec/curved_ramp.yaml`): r_in=centre_radius-width/2; r_out=centre_radius+width/2; slope=rise/(r*turn); centre_length=hypot(centre_radius*turn,rise); resultant=hypot(running,cross)

Range and errors: rise, turn, centre_radius and width finite and positive; width < 2*centre_radius; resultant inputs finite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: take a plane with the height gradient `(running, cross)`, two slopes at right angles (`z = running x + cross y`). The steepest slope is the length of the gradient, `hypot(running, cross)`, since the slope in the direction `u` (unit) is `gradient . u`, which is greatest when `u` is parallel to the gradient and then equals its length (Cauchy-Schwarz). This is the code.

Source: derived in this repository from elementary geometry; no source text was read.
