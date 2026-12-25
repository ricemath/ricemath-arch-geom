# Methods of the module `stair_headroom`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## flight_clear_height

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary line and counting geometry of a flight; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).

## headroom_opening_start

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary line and counting geometry of a flight; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).

## stair_landings

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary line and counting geometry of a flight; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).

## winder_clear_height

What it calculates: clear height under an opening above a straight or winder flight, the opening position for a clear height, and flights with landings.

Equation (symbols and units are in the spec `spec/stair_headroom.yaml`): vertical=opening_height-total_rise*opening_start/total_run; normal=vertical*total_run/hypot(total_rise,total_run); winder=opening_height-winder_rise*opening_angle/turn; start=(opening_height-min_clear)*total_run/total_rise; risers=ceil(total_rise/max_riser); flights=ceil(total_rise/max_flight_rise); total_run=(risers-flights)*tread_depth+(flights-1)*landing_depth

Range and errors: lengths finite and positive (landing_depth not negative); opening_start in [0, total_run]; opening_angle in [0, turn]; min_clear not above opening_height; counts at most 2^24; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: Elementary line and counting geometry of a flight; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).
