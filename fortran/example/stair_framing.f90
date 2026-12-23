program stair_framing
  use, intrinsic :: iso_c_binding
  use ricemath_archgeom
  implicit none
  type(rm_archgeom_error_detail) :: detail
  type(rm_archgeom_winder_tread_result) :: w
  type(rm_archgeom_flight_clearance_result) :: h
  type(rm_archgeom_landing_layout_result) :: landing
  type(rm_archgeom_rafter_cuts_result) :: cuts
  type(rm_archgeom_rafter_group) :: groups(1024)
  type(rm_archgeom_finite_overhang) :: plate
  type(rm_archgeom_window_grid) :: grid
  integer(c_size_t) :: written
  integer(c_int32_t) :: code
  real(c_double) :: value, cells(2)
  plate = rm_archgeom_finite_overhang(1.0_c_double,0.0_c_double,0.0_c_double,0.0_c_double)
  grid = rm_archgeom_window_grid(2.0_c_double,3.0_c_double,0.2_c_double,0.2_c_double,2_c_int32_t,1_c_int32_t)
  code = rm_archgeom_winder_tread(1.0_c_double,1.0_c_double,3.0_c_double,1.5_c_double,w,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'winder_tread narrow_width: ',w%narrow_width
  code = rm_archgeom_flight_clear_height(3.0_c_double,4.0_c_double,2.0_c_double,5.0_c_double,h,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'flight_clear_height vertical: ',h%vertical
  code = rm_archgeom_winder_clear_height(2.0_c_double,3.0_c_double,1.0_c_double,5.0_c_double,value,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'winder_clear_height: ',value
  code = rm_archgeom_headroom_opening_start(3.0_c_double,4.0_c_double,5.0_c_double,2.0_c_double,value,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'headroom_opening_start: ',value
  code = rm_archgeom_stair_landings(3.0_c_double,0.2_c_double,1.6_c_double,0.3_c_double,1.0_c_double,landing,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'stair_landings total_run: ',landing%total_run
  code = rm_archgeom_rafter_cuts(0.5_c_double,0.75_c_double,cuts,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'rafter_cuts backing_a: ',cuts%backing_a
  code = rm_archgeom_hip_roof_framing(10.0_c_double,6.0_c_double,0.75_c_double,2.0_c_double, &
      groups(1),1024_c_size_t,written,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'hip_roof_framing groups: ',written
  code = rm_archgeom_overhang_fins_shade(plate,0.5_c_double,2.0_c_double,3.0_c_double, &
      0.5_c_double,0.2_c_double,value,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'overhang_fins_shade fraction: ',value
  code = rm_archgeom_window_grid_shade(plate,0.5_c_double,grid,0.5_c_double,0.2_c_double, &
      cells(1),2_c_size_t,value,detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,es24.12)', 'window_grid_shade total: ',value
end program stair_framing
