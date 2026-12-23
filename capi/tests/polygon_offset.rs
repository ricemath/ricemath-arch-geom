//! Offset exports preserve core results and report buffer and geometry failures.
use ricemath_arch_geom_capi as c;

#[test]
fn offset_buffers_and_invalid_input() {
    let vertices = [0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0];
    let mut output = [99.0; 16];
    let mut count = 0;
    // SAFETY: arrays are live, aligned, separate and sized for the documented counts.
    let code = unsafe {
        c::rm_archgeom_polygon_offset(
            vertices.as_ptr(),
            4,
            1.0,
            2.0,
            output.as_mut_ptr(),
            0,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, 1);
    assert_eq!(count, 4);
    assert_eq!(output, [99.0; 16]);
    // SAFETY: as above; eight writable coordinate pairs are available.
    let code = unsafe {
        c::rm_archgeom_polygon_offset(
            vertices.as_ptr(),
            4,
            1.0,
            2.0,
            output.as_mut_ptr(),
            8,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(count, 4);
    assert_eq!(output[..8], [-1.0, -1.0, 5.0, -1.0, 5.0, 5.0, -1.0, 5.0]);
    // SAFETY: as above; an invalid miter limit is rejected by the core.
    let code = unsafe {
        c::rm_archgeom_polygon_offset(
            vertices.as_ptr(),
            4,
            1.0,
            0.0,
            output.as_mut_ptr(),
            8,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, 1);
}

macro_rules! replay_offset {
    ($test:ident, $t:ty, $export:ident) => {
        // Given reference rows, when the C export runs, then every coordinate meets the Rust bound.
        #[test]
        fn $test() {
            let data = include_str!("../../tests/data/polygon_tools/polygon_offset.tsv");
            let mut checked = 0;
            for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let f: Vec<_> = line.split('\t').collect();
                let (vertices, params) = f[3].split_once(';').unwrap();
                let v: Vec<$t> = vertices.split(',').map(|v| v.parse().unwrap()).collect();
                let p: Vec<$t> = params.split(',').map(|v| v.parse().unwrap()).collect();
                let mut out = vec![<$t>::default(); 4 * v.len()];
                let mut count = 0;
                // SAFETY: buffers are initialized, separate and sized as documented.
                let code = unsafe {
                    c::$export(
                        v.as_ptr(),
                        v.len() / 2,
                        p[0],
                        p[1],
                        out.as_mut_ptr(),
                        out.len() / 2,
                        &raw mut count,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{line}");
                let index: usize = f[4].parse().unwrap();
                let got = if index == 0 {
                    f64::from(u32::try_from(count).unwrap())
                } else {
                    f64::from(out[index - 1])
                };
                let oracle: f64 = f[6].parse().unwrap();
                let bound = f[8].parse::<f64>().unwrap()
                    * f64::from(<$t>::EPSILON)
                    * f[7].parse::<f64>().unwrap();
                assert!((got - oracle).abs() <= bound, "{line}: {got}");
                checked += 1;
            }
            assert!(checked > 80);
        }
    };
}
replay_offset!(offset_reference_f64, f64, rm_archgeom_polygon_offset);
replay_offset!(offset_reference_f32, f32, rm_archgeom_polygon_offset_f32);

#[test]
fn offset_failures_preserve_outputs_and_name_the_argument() {
    let vertices = [0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0];
    let mut output = [99.0; 16];
    let mut count = 77;
    let mut detail = core::mem::MaybeUninit::<c::RmArchgeomErrorDetail>::uninit();
    // SAFETY: all buffers are aligned, live and separate with the documented lengths.
    let code = unsafe {
        c::rm_archgeom_polygon_offset(
            vertices.as_ptr(),
            4,
            -2.0,
            2.0,
            output.as_mut_ptr(),
            8,
            &raw mut count,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 769);
    assert_eq!(count, 77);
    assert_eq!(output, [99.0; 16]);
    // SAFETY: finish writes the entire detail on every return path.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.field[0], 100);
}
