# Methods of the module `whole_task`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## roof_areas

What it calculates: the areas and edge lengths of a gable or hip roof over a rectangle house, in one record.

Equation (symbols and units are in the spec `spec/whole_task.yaml`): L=length+2*overhang; W=width+2*overhang; plan_area=L*W; roof_area=roof_surface_area(plan_area,pitch); rise=W/2*pitch; rafter_length=W/2*slope_factor(pitch); gable: eave=2L, ridge=L, rake=4*(W/2)*f, wall=2*gable_end_area(width,pitch); hip: eave=2(L+W), ridge=L-W, hip=4*(W/2)*sqrt(2+pitch^2).

Range and errors: lengths finite and above 0, pitch above 0, overhang 0 or more; Hip needs length not less than width; nonfinite results give NotFinite.

Steps of the code: not yet written here (gap).

Source: plane geometry of a rectangle roof; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).

## stair_design

What it calculates: a complete straight stair: layout, check against caller limits, and the smallest opening start that keeps the clear height.

Equation (symbols and units are in the spec `spec/whole_task.yaml`): the join of stair_layout, stair_check(layout.riser, tread, limits) and headroom_opening_start(total_rise, total_run, opening_height, min_clear).

Range and errors: as the three functions; opening_height and min_clear above 0 with min_clear not above opening_height; no opening start when the flight has no tread.

Steps of the code: not yet written here (gap).

Source: join of the stair functions; derived in the module doc. This repository derives it; the full derivation is not yet written (gap).
