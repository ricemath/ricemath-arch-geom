# Methods of the module `ramp`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## RampCheck::all_ok

Definition: `slope_ok AND rise_ok`, the logical AND of the two flags that `ramp_check` sets. No input, no error.

## curved_ramp_slopes

What it calculates: running slopes at curved ramp edges and resultant slope.

Equation (symbols and units are in the spec `spec/curved_ramp.yaml`): r_in=centre_radius-width/2; r_out=centre_radius+width/2; slope=rise/(r*turn); centre_length=hypot(centre_radius*turn,rise); resultant=hypot(running,cross)

Range and errors: rise, turn, centre_radius and width finite and positive; width < 2*centre_radius; resultant inputs finite.

Steps of the code: not yet written here (gap).

Source: Elementary geometry; no source text read. This repository derives it; the full derivation is not yet written (gap).

## ramp_check

What it calculates: the layout of a ramp in equal runs with landings, and a check of a run against a slope and a rise of the caller.

Equation (symbols and units are in the spec `spec/ramp.yaml`): n = max(ceil(H / hmax), 1); h = H / n; run = h / s; slope length hypot(run, h); total n run + (n - 1) landing; angle atan(s); checks rise / run <= s, rise <= hmax

Range and errors: lengths and slope finite and > 0; landing finite and >= 0; at most 2^24 runs; no limit value is built in (D13).

Steps of the code: not yet written here (gap).

Source: Ramp geometry (slope, runs and landings), as in architectural texts (not read); the limits are inputs of the caller. Nobody read it (read: none).

## ramp_layout

What it calculates: the layout of a ramp in equal runs with landings, and a check of a run against a slope and a rise of the caller.

Equation (symbols and units are in the spec `spec/ramp.yaml`): n = max(ceil(H / hmax), 1); h = H / n; run = h / s; slope length hypot(run, h); total n run + (n - 1) landing; angle atan(s); checks rise / run <= s, rise <= hmax

Range and errors: lengths and slope finite and > 0; landing finite and >= 0; at most 2^24 runs; no limit value is built in (D13).

Steps of the code: not yet written here (gap).

Source: Ramp geometry (slope, runs and landings), as in architectural texts (not read); the limits are inputs of the caller. Nobody read it (read: none).

## resultant_slope

What it calculates: running slopes at curved ramp edges and resultant slope.

Equation (symbols and units are in the spec `spec/curved_ramp.yaml`): r_in=centre_radius-width/2; r_out=centre_radius+width/2; slope=rise/(r*turn); centre_length=hypot(centre_radius*turn,rise); resultant=hypot(running,cross)

Range and errors: rise, turn, centre_radius and width finite and positive; width < 2*centre_radius; resultant inputs finite.

Steps of the code: not yet written here (gap).

Source: Elementary geometry; no source text read. This repository derives it; the full derivation is not yet written (gap).
