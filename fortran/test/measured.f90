! Checks of the measured generics: bits, correlation, diagnostics, notes, seams.
program measured
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_archgeom_measured
  implicit none

  type(rm_archgeom_error_detail) :: detail
  type(rm_measured_result) :: r
  real(c_double) :: plain, g1, g2, var
  real(c_double) :: cor(2, 2)
  integer(c_int32_t) :: code
  integer :: failures

  failures = 0
  ! Plain call and measured call give the same nominal bits.
  code = rm_archgeom_pitch_angle(1.0_c_double, 2.0_c_double, plain, detail)
  call expect(code == RM_ARCHGEOM_OK, 'plain call')
  code = rm_archgeom_pitch_angle(rm_measured(1.0_c_double, 0.01_c_double), &
      rm_measured(2.0_c_double, 0.02_c_double), r)
  call expect(code == RM_ARCHGEOM_OK, 'measured call')
  call expect(transfer(plain, 0_int64) == transfer(r%nominal(1), 0_int64), 'nominal bits')
  call expect(r%outputs == 1 .and. r%inputs == 2 .and. r%note(1) == 0, 'counts, no note')
  g1 = r%gradient(1, 1)
  g2 = r%gradient(1, 2)
  var = (g1 * 0.01_c_double)**2 + (g2 * 0.02_c_double)**2
  call expect(near(r%std_dev(1)**2, var), 'identity when correlation is omitted')

  ! Full correlated sum.
  cor = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
  code = rm_archgeom_pitch_angle(rm_measured(1.0_c_double, 0.01_c_double), &
      rm_measured(2.0_c_double, 0.02_c_double), r, cor)
  call expect(code == RM_ARCHGEOM_OK, 'correlated call')
  var = var + 2 * 0.5_c_double * g1 * g2 * 0.01_c_double * 0.02_c_double
  call expect(near(r%std_dev(1)**2, var), 'correlated variance')

  ! All inputs exact.
  code = rm_archgeom_pitch_angle(rm_exact(1.0_c_double), rm_exact(2.0_c_double), r)
  call expect(code == RM_ARCHGEOM_OK .and. is_zero(r%std_dev(1)), 'exact inputs, zero deviation')

  ! Diagnostics.
  code = rm_archgeom_pitch_angle(rm_measured(1.0_c_double, -0.1_c_double), rm_exact(2.0_c_double), &
      r, detail=detail)
  call expect(modulo(code, 256) == RM_ARCH_GEOM_BAD_STD_DEV, 'negative std_dev')
  call expect(index(rm_archgeom_text(detail%reason), 'std_dev') > 0, 'std_dev named')
  code = rm_archgeom_pitch_angle(rm_measured(1.0_c_double, transfer(9218868437227405312_int64, 1.0_c_double)), &
      rm_exact(2.0_c_double), r)
  call expect(modulo(code, 256) == RM_ARCH_GEOM_BAD_STD_DEV, 'infinite std_dev')
  code = rm_archgeom_pitch_angle(rm_measured(1.0_c_double, ieee_nan()), rm_exact(2.0_c_double), r)
  call expect(modulo(code, 256) == RM_ARCH_GEOM_BAD_STD_DEV, 'NaN std_dev')
  code = rm_archgeom_pitch_angle(rm_exact(-1.0_c_double), rm_exact(2.0_c_double), r, detail=detail)
  call expect(modulo(code, 256) == RM_ARCHGEOM_INVALID_INPUT, 'invalid nominal')
  code = rm_archgeom_pitch_angle(rm_exact(-1.0_c_double), rm_exact(2.0_c_double), &
      r, detail=detail)
  call expect(len(rm_archgeom_text(detail%reason)) > 0, 'plain failure reason kept')
  code = rm_archgeom_pitch_angle(rm_exact(1.0_c_double), rm_exact(2.0_c_double), r, &
      reshape([1.0_c_double], [1, 1]), detail)
  call expect(code == RM_ARCH_GEOM_BAD_CORRELATION, 'wrong correlation shape')

  ! A limit crossing keeps the full result and names the input.
  code = rm_archgeom_slope_factor(rm_measured(0.1_c_double, 0.1_c_double), r)
  call expect(code == RM_ARCHGEOM_OK, 'limit crossing succeeds')
  call expect(rm_measured_note_kind(r%note(1)) == RM_NOTE_NEAR_LIMIT, 'near_limit kind')
  call expect(rm_measured_note_input(r%note(1)) == 1, 'near_limit input position')
  call expect(index(rm_measured_note_text(r%note(1)), 'near_limit') > 0, 'note text')
  call expect(index(rm_measured_note_text(r%note(1), ['pitch']), 'pitch') > 0, 'note names the input')

  ! A jump seam leaves no usable output: the call fails with the unavailable kind.
  code = rm_archgeom_stair_layout(rm_measured(1.25_c_double, 0.002_c_double), &
      rm_exact(0.25_c_double), rm_exact(0.28_c_double), r)
  call expect(modulo(code, 256) == RM_ARCH_GEOM_UNAVAILABLE, 'seam with no usable output fails')
  ! Away from the seam the same call has no note.
  code = rm_archgeom_stair_layout(rm_measured(1.2_c_double, 0.002_c_double), &
      rm_exact(0.25_c_double), rm_exact(0.28_c_double), r)
  call expect(code == RM_ARCHGEOM_OK .and. all(r%note(1:7) == 0), 'no seam, no note')

  ! The finite overhang takes a measured overhang.
  code = rm_archgeom_finite_overhang_shade(rm_measured_overhang(rm_exact(1.0_c_double), &
      rm_exact(0.1_c_double), rm_exact(0.2_c_double), rm_exact(0.2_c_double)), &
      rm_exact(1.0_c_double), rm_exact(1.5_c_double), rm_exact(0.5_c_double), &
      rm_exact(0.1_c_double), r)
  call expect(code == RM_ARCHGEOM_OK .and. r%inputs == 8, 'measured overhang')

  if (failures /= 0) error stop 'Fortran measured check failed'
  print '(a)', 'measured checks ok'

contains

  logical function near(a, b)
    real(c_double), intent(in) :: a, b
    near = abs(a - b) <= 1.0e-12_c_double * max(abs(b), 1.0e-300_c_double)
  end function near

  logical function is_zero(a)
    real(c_double), intent(in) :: a
    is_zero = transfer(a, 0_int64) == 0_int64
  end function is_zero

  function ieee_nan() result(x)
    real(c_double) :: x
    x = transfer(9221120237041090560_int64, x)
  end function ieee_nan

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'failed: ', what
    end if
  end subroutine expect
end program measured
