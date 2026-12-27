# Methods of the module `stair`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## StairCheck::all_ok

Definition: `riser_ok AND tread_ok AND step_sum_ok`, the logical AND of the three flags that `stair_check` sets. No input, no error.

## spiral_stair_layout

What it calculates: spiral stair layout on the walking line: equal risers, tread angle, walkline tread, rise per turn.

Equation (symbols and units are in the spec `spec/spiral_stair.yaml`): n=ceil(total_rise/max_riser).max(1); riser=total_rise/n; treads=n-1; tread_angle=turn/treads; walkline_tread=walkline_radius*tread_angle; walkline_angle=atan2(riser,walkline_tread); rise_per_turn=riser*(TAU/tread_angle)

Range and errors: total_rise, max_riser, turn and walkline_radius finite and positive; one riser gives InvalidInput naming max_riser; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the risers are found as in `stair_layout`: `n = max(ceil(H/Rmax), 1)` and `R = H/n`. The upper floor is the last step, so there are `n - 1` treads, and the turn is shared equally: the tread angle is `turn/(n - 1)`. The arc length on the walk line is the radius times the angle (definition of the radian), `walkline_tread = walkline_radius tread_angle`. The slope on that line is `atan2(R, walkline_tread)`. One full turn has `2 pi/tread_angle` treads, each with one riser, so the rise per turn is `R 2 pi/tread_angle`. One riser gives no tread, so the code returns the error `InvalidInput` naming `max_riser`.

Source: derived in this repository from elementary geometry; no source text was read.

## stair_check

What it calculates: the layout of a straight flight from the total rise, and a check of riser, tread and 2R + T against limits of the caller.

Equation (symbols and units are in the spec `spec/stair.yaml`): n = max(ceil(H / Rmax), 1); R = H / n; treads n - 1; run (n - 1) T; angle atan2(R, T); nosing line (n - 1) hypot(R, T); 2 R + T; checks inclusive

Range and errors: all lengths finite and > 0; limits finite and >= 0 with min <= max; at most 2^24 risers; no limit value is built in (D13).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the function takes the layout of `stair_layout` (see there: `R = H/n`, `n - 1` treads, run, angle) and compares three numbers with limits that the caller gives: the riser `R`, the tread `T` and the step sum `2 R + T`. Each comparison is inclusive: `min <= value <= max`. The result is the logical AND of the three. No limit is built in; the rule is the definition of the check, and the code reports every single result besides the sum.

Source: derived in this repository from elementary geometry; no source text was read.

## stair_layout

What it calculates: the layout of a straight flight from the total rise, and a check of riser, tread and 2R + T against limits of the caller.

Equation (symbols and units are in the spec `spec/stair.yaml`): n = max(ceil(H / Rmax), 1); R = H / n; treads n - 1; run (n - 1) T; angle atan2(R, T); nosing line (n - 1) hypot(R, T); 2 R + T; checks inclusive

Range and errors: all lengths finite and > 0; limits finite and >= 0 with min <= max; at most 2^24 risers; no limit value is built in (D13).

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the riser count `n` is the smallest whole number of equal risers none higher than `Rmax`, so `n = ceil(H/Rmax)` and at least 1; the riser is `R = H/n`, which does not exceed `Rmax` because `n >= H/Rmax`. The upper floor is the last step, so the flight has `n - 1` treads. The run is `(n - 1) T`. The slope angle is `atan2(R, T)`, since one step rises `R` over the run `T`. The nosings lie on a line; for each step the line goes `hypot(R, T)`, so its length is `(n - 1) hypot(R, T)`. The code adds `2 R + T` (the step sum) as a number for the caller.

Source: derived in this repository from elementary geometry; no source text was read.
