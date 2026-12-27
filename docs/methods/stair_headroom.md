# Methods of the module `stair_headroom`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## flight_clear_height

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the line of nosings rises with the slope `total_rise/total_run`. At the start of the opening, at the distance `s` along the run, the nosing line is at the height `total_rise s/total_run` and the vertical space is `opening_height - total_rise s/total_run`. The flight has the angle `g` with `cos g = total_run/hypot(total_rise, total_run)`. The distance from the opening edge to the nosing line, at right angles to the line, is the vertical distance times `cos g` (the vertical segment makes the angle `g` with the normal of the line). So `normal = vertical total_run/hypot(total_rise, total_run)`. The code returns both values.

Source: derived in this repository from elementary geometry; no source text was read.

## headroom_opening_start

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: from `flight_clear_height` the vertical space at the distance `s` is `opening_height - total_rise s/total_run`. Set it equal to `min_clear` and solve the linear equation for `s`: `s = (opening_height - min_clear) total_run/total_rise`. The value is at least 0 because `min_clear <= opening_height`. The result is not clamped to `total_run`: a value above the run means that every position in the flight meets the requested vertical clearance. A zero run is rejected as `InvalidInput`; the function returns a scalar result, not an optional value.

Source: derived in this repository from elementary geometry; no source text was read.

## stair_landings

Difference from the task formula: the supplied rule counts flights from a caller allowance of risers per flight. This API instead accepts `max_flight_rise` and uses `ceil(total_rise/max_flight_rise)`. Rounding the shared riser counts can make the longest flight exceed that height: for total rise 10, maximum riser 3 and maximum flight rise 4, there are four risers and three flights, with the longest flight rising 5. The citation gap remains open; no computing code changes.

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: the number of risers is `n = max(ceil(total_rise/max_riser), 1)` and the riser `total_rise/n`, as in `stair_layout`. The number of flights is `g = max(ceil(total_rise/max_flight_rise), 1)`, the smallest count whose average flight rise does not exceed `max_flight_rise`; the code gives the error `InvalidInput` when `g > n` (a flight with no riser). The landings lie between the flights, so there are `g - 1`. The risers are shared as evenly as whole numbers allow: the shortest flight has `n div g` risers and the longest `ceil(n/g)`. In each flight the last riser leads onto a landing or the upper floor, so there are `n - g` treads. The run is `(n - g) tread_depth + (g - 1) landing_depth`; the landing height is the longest flight's risers times the riser.

Source: derived in this repository from elementary geometry; no source text was read.

## winder_clear_height

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: see the derivation below; the code evaluates the formulas of the derivation in that order.

Derivation: in a winder the height of the nosing line is linear in the turn angle: it gains `winder_rise` over the whole `turn`, so at the angle `a` it is `winder_rise a/turn`. The clear height is the opening height less this, `opening_height - winder_rise a/turn`, the code. The angle must be in `[0, turn]`.

Source: derived in this repository from elementary geometry; no source text was read.
