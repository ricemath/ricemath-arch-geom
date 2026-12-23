#include "ricemath_archgeom.h"
#include <stdio.h>
int main(void) {
    rm_archgeom_error_detail detail = {0};
    rm_archgeom_winder_tread_result w;
    rm_archgeom_flight_clearance_result h;
    rm_archgeom_landing_layout_result l;
    rm_archgeom_rafter_cuts_result r;
    rm_archgeom_rafter_group groups[1024]; size_t written = 0;
    rm_archgeom_finite_overhang plate = {1,0,0,0};
    rm_archgeom_window_grid grid = {2,3,0.2,0.2,2,1};
    double value = 0; double cells[2];
    if (rm_archgeom_winder_tread(1,1,3,1.5,&w,&detail)) { return 1; }
    printf("winder_tread narrow_width: %.12g\n", w.narrow_width);
    if (rm_archgeom_flight_clear_height(3,4,2,5,&h,&detail)) { return 1; }
    printf("flight_clear_height vertical: %.12g\n", h.vertical);
    if (rm_archgeom_winder_clear_height(2,3,1,5,&value,&detail)) { return 1; }
    printf("winder_clear_height: %.12g\n", value);
    if (rm_archgeom_headroom_opening_start(3,4,5,2,&value,&detail)) { return 1; }
    printf("headroom_opening_start: %.12g\n", value);
    if (rm_archgeom_stair_landings(3,0.2,1.6,0.3,1,&l,&detail)) { return 1; }
    printf("stair_landings total_run: %.12g\n", l.total_run);
    if (rm_archgeom_rafter_cuts(0.5,0.75,&r,&detail)) { return 1; }
    printf("rafter_cuts backing_a: %.12g\n", r.backing_a);
    if (rm_archgeom_hip_roof_framing(10,6,0.75,2,groups,1024,&written,&detail)) { return 1; }
    printf("hip_roof_framing groups: %zu\n", written);
    if (rm_archgeom_overhang_fins_shade(&plate,0.5,2,3,0.5,0.2,&value,&detail)) { return 1; }
    printf("overhang_fins_shade fraction: %.12g\n", value);
    if (rm_archgeom_window_grid_shade(&plate,0.5,&grid,0.5,0.2,cells,2,&value,&detail)) { return 1; }
    printf("window_grid_shade total: %.12g\n", value);
    return 0;
}
