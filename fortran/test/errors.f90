! Input that the C library rejects gives a status, and the program goes on.
program errors
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_archgeom
  implicit none

  type(rm_archgeom_error_detail) :: detail
  type(rm_archgeom_polygon_props_result) :: props
  real(c_double) :: out, nan, none(1)
  integer(c_int32_t) :: code

  nan = ieee_value(nan, ieee_quiet_nan)
  out = -7

  code = rm_archgeom_pitch_angle(1.0_c_double, 0.0_c_double, out, detail)
  call check(rm_archgeom_error_kind(code) == RM_ARCHGEOM_INVALID_INPUT, 'zero run')
  call check(rm_archgeom_text(detail%field) == 'run', 'field name')
  call check(len(rm_archgeom_text(detail%reason)) > 0, 'reason')
  call check(nint(out) == -7, 'output is not written')

  code = rm_archgeom_pitch_angle(nan, 1.0_c_double, out)
  call check(rm_archgeom_error_kind(code) == RM_ARCHGEOM_INVALID_INPUT, 'NaN without detail')
  call check(len(rm_archgeom_error_kind_name(code)) > 0, 'kind name')

  none = 0
  code = rm_archgeom_polygon_props(none, 0_c_size_t, props, detail)
  call check(rm_archgeom_error_kind(code) == RM_ARCHGEOM_INVALID_INPUT, 'empty polygon')

  code = rm_archgeom_pitch_angle(1.0_c_double, 1.0_c_double, out, detail)
  call check(code == RM_ARCHGEOM_OK .and. detail%code == 0, 'a good call after errors')
  call check(abs(out - atan(1.0_c_double)) < 1e-12_c_double, 'pitch angle of 1')
  call check(len(rm_archgeom_version()) > 0, 'version')
  print '(a)', 'errors: all checks passed'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    print '(2a)', 'failed: ', what
    error stop 1
  end subroutine check
end program errors
