program measured_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_archgeom_measured
  implicit none

  type(rm_measured_result) :: result
  real(c_double) :: angle
  integer(c_int32_t) :: code

  ! The plain call.
  code = rm_archgeom_pitch_angle(3.0_c_double, 12.0_c_double, angle)
  print '(a, f0.6)', 'plain angle: ', angle

  ! The same call with measured inputs: each is a value and a standard deviation.
  code = rm_archgeom_pitch_angle(rm_measured(3.0_c_double, 0.05_c_double), &
      rm_measured(12.0_c_double, 0.1_c_double), result)
  print '(a, f0.6)', 'nominal angle: ', result%nominal(1)
  print '(a, f0.6)', 'standard deviation: ', result%std_dev(1)
  print '(a, f0.6)', 'gradient wrt rise: ', result%gradient(1, 1)

  ! A pitch of 0.1 with a standard deviation of 0.1 reaches below 0: a note, not a failure.
  code = rm_archgeom_slope_factor(rm_measured(0.1_c_double, 0.1_c_double), result)
  print '(a, i0, 2a)', 'status ', code, ' note: ', rm_measured_note_text(result%note(1))
end program measured_example
