//! Offset exports preserve core results and report buffer and geometry failures.
use ricemath_arch_geom_capi as c;

#[test]
fn offset_buffers_and_invalid_input() {
    let vertices = [0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0];
    let mut output = [99.0; 16];
    let mut count = 0;
    // SAFETY: all arrays are live, aligned, separate and sized for the documented counts.
    unsafe {
        assert_eq!(
            c::rm_archgeom_polygon_offset(
                vertices.as_ptr(),
                4,
                1.0,
                2.0,
                output.as_mut_ptr(),
                0,
                &raw mut count,
                core::ptr::null_mut()
            ) & 255,
            1
        );
        assert_eq!(count, 4);
        assert_eq!(output, [99.0; 16]);
        assert_eq!(
            c::rm_archgeom_polygon_offset(
                vertices.as_ptr(),
                4,
                1.0,
                2.0,
                output.as_mut_ptr(),
                8,
                &raw mut count,
                core::ptr::null_mut()
            ),
            0
        );
        assert_eq!(count, 4);
        assert_eq!(
            c::rm_archgeom_polygon_offset(
                vertices.as_ptr(),
                4,
                1.0,
                0.0,
                output.as_mut_ptr(),
                8,
                &raw mut count,
                core::ptr::null_mut()
            ) & 255,
            1
        );
    }
}
