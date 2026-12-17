program rafter
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_archgeom
  implicit none

  type(rm_archgeom_error_detail) :: detail
  real(c_double) :: length
  integer(c_int32_t) :: code

  code = rm_archgeom_rafter_length(4.0_c_double, 0.75_c_double, length, detail)
  if (code == RM_ARCHGEOM_OK) print '(a, f0.3)', 'rafter length: ', length

  code = rm_archgeom_rafter_length(-4.0_c_double, 0.75_c_double, length, detail)
  if (code /= RM_ARCHGEOM_OK) then
    print '(5a)', rm_archgeom_error_kind_name(code), ' in ', &
        rm_archgeom_text(detail%field), ': ', rm_archgeom_text(detail%reason)
  end if
end program rafter
