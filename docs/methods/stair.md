# Methods of the module `stair`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## StairCheck::all_ok

Definition: `riser_ok AND tread_ok AND step_sum_ok`, the logical AND of the three flags that `stair_check` sets. No input, no error.

## spiral_stair_layout

What it calculates: spiral stair layout on the walking line: equal risers, tread angle, walkline tread, rise per turn.

Equation (symbols and units are in the spec `spec/spiral_stair.yaml`): n=ceil(total_rise/max_riser).max(1); riser=total_rise/n; treads=n-1; tread_angle=turn/treads; walkline_tread=walkline_radius*tread_angle; walkline_angle=atan2(riser,walkline_tread); rise_per_turn=riser*(TAU/tread_angle)

Range and errors: total_rise, max_riser, turn and walkline_radius finite and positive; one riser gives InvalidInput naming max_riser; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary arc and rise geometry of equal steps around a turn; no source text read. This repository derives it; the full derivation is not yet written (gap).

## stair_check

What it calculates: the layout of a straight flight from the total rise, and a check of riser, tread and 2R + T against limits of the caller.

Equation (symbols and units are in the spec `spec/stair.yaml`): n = max(ceil(H / Rmax), 1); R = H / n; treads n - 1; run (n - 1) T; angle atan2(R, T); nosing line (n - 1) hypot(R, T); 2 R + T; checks inclusive

Range and errors: all lengths finite and > 0; limits finite and >= 0 with min <= max; at most 2^24 risers; no limit value is built in (D13).

Steps of the code: not yet written here (gap).

Source: Stair geometry (riser and tread, the 2R + T step rule attributed to Blondel), as in architectural texts (not read); the range is an input of the caller. Nobody read it (read: none).

## stair_layout

What it calculates: the layout of a straight flight from the total rise, and a check of riser, tread and 2R + T against limits of the caller.

Equation (symbols and units are in the spec `spec/stair.yaml`): n = max(ceil(H / Rmax), 1); R = H / n; treads n - 1; run (n - 1) T; angle atan2(R, T); nosing line (n - 1) hypot(R, T); 2 R + T; checks inclusive

Range and errors: all lengths finite and > 0; limits finite and >= 0 with min <= max; at most 2^24 risers; no limit value is built in (D13).

Steps of the code: not yet written here (gap).

Source: Stair geometry (riser and tread, the 2R + T step rule attributed to Blondel), as in architectural texts (not read); the range is an input of the caller. Nobody read it (read: none).
