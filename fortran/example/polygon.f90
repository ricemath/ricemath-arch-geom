program polygon
  use, intrinsic :: iso_c_binding
  use ricemath_archgeom
  implicit none
  type(rm_archgeom_error_detail) :: detail
  real(c_double) :: square(8), clip(8), line_start(2), line_end(2), out(16)
  real(c_double) :: scratch_a(16), scratch_b(16)
  integer(c_size_t) :: triangles(3), work(4), count
  integer(c_int32_t) :: code
  square = [0.0_c_double, 0.0_c_double, 4.0_c_double, 0.0_c_double, &
      4.0_c_double, 4.0_c_double, 0.0_c_double, 4.0_c_double]
  clip = [1.0_c_double, 1.0_c_double, 5.0_c_double, 1.0_c_double, &
      5.0_c_double, 5.0_c_double, 1.0_c_double, 5.0_c_double]
  line_start = [2.0_c_double, 0.0_c_double]
  line_end = [2.0_c_double, 4.0_c_double]
  code = rm_archgeom_polygon_triangulate(square, 4_c_size_t, triangles(1), 2_c_size_t, &
      work(1), 4_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_triangulate triangles: ', count
  code = rm_archgeom_polygon_clip_half_plane(square, 4_c_size_t, line_start, line_end, &
      out(1), 8_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_clip_half_plane vertices: ', count
  code = rm_archgeom_polygon_clip_convex(square, 4_c_size_t, clip, 4_c_size_t, out(1), &
      8_c_size_t, scratch_a(1), 16_c_size_t, scratch_b(1), 16_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_clip_convex vertices: ', count
  code = rm_archgeom_polygon_offset(square, 4_c_size_t, -0.5_c_double, 2.0_c_double, &
      out(1), 8_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0,a,es24.12)', 'polygon_offset vertices: ', count, ' first x: ', out(1)
end program polygon
