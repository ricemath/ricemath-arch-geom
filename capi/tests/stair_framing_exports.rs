//! The C exports of stair winders, headroom, landings, rafter cuts, framing and window shading
//! agree with the reference rows of `tests/data/` and report errors with a code and a detail.
#![cfg(test)]
use ricemath_arch_geom::Float;
use ricemath_arch_geom_capi as c;

type Call = fn(&str, &[f64]) -> (i32, String, u64, Vec<f64>);

fn field(d: &c::RmArchgeomErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .map(|v| v.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}

macro_rules! caller {
    ($name:ident, $t:ty, $w:ident, $fl:ident, $wc:ident, $ho:ident, $sl:ident,
     $rc:ident, $hf:ident, $of:ident, $wg:ident) => {
        fn $name(func: &str, raw: &[f64]) -> (i32, String, u64, Vec<f64>) {
            type T = $t;
            let a: Vec<T> = raw.iter().map(|v| <T as Float>::from_f64(*v)).collect();
            // SAFETY: the structs are plain numbers, so all-zero is a valid value.
            let mut d: c::RmArchgeomErrorDetail = unsafe { core::mem::zeroed() };
            let mut flat: Vec<T> = Vec::new();
            let mut one: T = <T as Float>::ZERO;
            let code = match func {
                "winder_tread" => {
                    // SAFETY: as above.
                    let mut r: c::RmArchgeomWinderTreadResult<T> = unsafe { core::mem::zeroed() };
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$w(a[0], a[1], a[2], a[3], &mut r, &mut d) };
                    flat = vec![r.narrow_width, r.walkline_width, r.wide_width, r.area];
                    code
                }
                "flight_clear_height" => {
                    // SAFETY: as above.
                    let mut r: c::RmArchgeomFlightClearanceResult<T> =
                        unsafe { core::mem::zeroed() };
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$fl(a[0], a[1], a[2], a[3], &mut r, &mut d) };
                    flat = vec![r.vertical, r.normal];
                    code
                }
                "winder_clear_height" => {
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$wc(a[0], a[1], a[2], a[3], &mut one, &mut d) };
                    flat = vec![one];
                    code
                }
                "headroom_opening_start" => {
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$ho(a[0], a[1], a[2], a[3], &mut one, &mut d) };
                    flat = vec![one];
                    code
                }
                "stair_landings" => {
                    // SAFETY: as above.
                    let mut r: c::RmArchgeomLandingLayoutResult<T> = unsafe { core::mem::zeroed() };
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$sl(a[0], a[1], a[2], a[3], a[4], &mut r, &mut d) };
                    let n = <T as Float>::from_u32;
                    flat = vec![
                        n(r.risers),
                        n(r.flights),
                        n(r.landings),
                        n(r.risers_longest),
                        n(r.risers_shortest),
                        r.riser,
                        r.landing_height,
                        r.total_run,
                    ];
                    code
                }
                "rafter_cuts" => {
                    // SAFETY: as above.
                    let mut r: c::RmArchgeomRafterCutsResult<T> = unsafe { core::mem::zeroed() };
                    // SAFETY: valid output and detail pointers.
                    let code = unsafe { c::$rc(a[0], a[1], &mut r, &mut d) };
                    flat = vec![r.backing_a, r.backing_b, r.side_cut_a, r.side_cut_b];
                    code
                }
                "hip_roof_framing" => {
                    // SAFETY: as above.
                    let mut groups: Vec<c::RmArchgeomRafterGroup<T>> =
                        vec![unsafe { core::mem::zeroed() }; 1024];
                    let mut written = 0_usize;
                    // SAFETY: groups holds 1024 groups; written and detail are valid.
                    let code = unsafe {
                        c::$hf(
                            a[0],
                            a[1],
                            a[2],
                            a[3],
                            groups.as_mut_ptr(),
                            groups.len(),
                            &mut written,
                            &mut d,
                        )
                    };
                    flat.push(<T as Float>::from_u32(u32::try_from(written).unwrap()));
                    for g in &groups[..written] {
                        flat.extend([
                            <T as Float>::from_u32(g.kind),
                            <T as Float>::from_u32(g.count),
                            g.length,
                        ]);
                    }
                    code
                }
                "overhang_fins_shade" => {
                    let plate = c::RmArchgeomFiniteOverhang {
                        projection: a[0],
                        gap: a[1],
                        left: a[2],
                        right: a[3],
                    };
                    // SAFETY: valid input, output and detail pointers.
                    let code =
                        unsafe { c::$of(&plate, a[4], a[5], a[6], a[11], a[12], &mut one, &mut d) };
                    flat = vec![one * a[5] * a[6]];
                    code
                }
                "window_grid_shade" => {
                    let plate = c::RmArchgeomFiniteOverhang {
                        projection: a[0],
                        gap: a[1],
                        left: a[2],
                        right: a[3],
                    };
                    let grid = c::RmArchgeomWindowGrid {
                        window_width: a[5],
                        window_height: a[6],
                        spacing_x: a[7],
                        spacing_y: a[8],
                        columns: raw[9] as u32,
                        rows: raw[10] as u32,
                    };
                    let len = (grid.columns * grid.rows) as usize;
                    let mut cells = vec![<T as Float>::ZERO; len];
                    // SAFETY: valid input, cell, output and detail pointers.
                    let code = unsafe {
                        c::$wg(
                            &plate,
                            a[4],
                            &grid,
                            a[11],
                            a[12],
                            cells.as_mut_ptr(),
                            len,
                            &mut one,
                            &mut d,
                        )
                    };
                    flat = cells;
                    flat.push(one);
                    code
                }
                other => panic!("unknown function {other}"),
            };
            (
                code,
                field(&d),
                d.expected,
                flat.iter().map(|v| v.to_f64()).collect(),
            )
        }
    };
}
caller!(
    call64,
    f64,
    rm_archgeom_winder_tread,
    rm_archgeom_flight_clear_height,
    rm_archgeom_winder_clear_height,
    rm_archgeom_headroom_opening_start,
    rm_archgeom_stair_landings,
    rm_archgeom_rafter_cuts,
    rm_archgeom_hip_roof_framing,
    rm_archgeom_overhang_fins_shade,
    rm_archgeom_window_grid_shade
);
caller!(
    call32,
    f32,
    rm_archgeom_winder_tread_f32,
    rm_archgeom_flight_clear_height_f32,
    rm_archgeom_winder_clear_height_f32,
    rm_archgeom_headroom_opening_start_f32,
    rm_archgeom_stair_landings_f32,
    rm_archgeom_rafter_cuts_f32,
    rm_archgeom_hip_roof_framing_f32,
    rm_archgeom_overhang_fins_shade_f32,
    rm_archgeom_window_grid_shade_f32
);

fn replay(text: &str, eps: f64, call: Call) -> (u32, u32) {
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let args: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let (code, name, _, flat) = call(f[0], &args);
        if f[5] != "-" {
            let want = f[5].strip_prefix("InvalidInput:").unwrap_or(f[5]);
            let want = match (f[0], want) {
                ("overhang_fins_shade", "window_width") => "width",
                ("overhang_fins_shade", "window_height") => "height",
                _ => want,
            };
            if want == "NotFinite" {
                assert_eq!(code & 255, 2, "{line}");
            } else {
                assert_eq!((code & 255, name.as_str()), (1, want), "{line}");
            }
            if want != "NotFinite" {
                assert!(code >= 256, "{line}");
            }
            errors += 1;
            continue;
        }
        assert_eq!(code, 0, "{line}");
        let y = flat[f[4].parse::<usize>().unwrap()];
        let n: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
        let bound = n[2] * eps * n[1];
        assert!((y - n[0]).abs() <= bound, "O: {line}; got {y}");
        assert!((y - n[3]).abs() <= bound + (n[3] - n[0]).abs(), "X: {line}");
        values += 1;
    }
    (values, errors)
}

#[test]
fn stair_rows_agree_with_reference_files() {
    let cases: [(&str, f64, Call); 4] = [
        (
            include_str!("../../tests/data/stair_winder.tsv"),
            f64::EPSILON,
            call64,
        ),
        (
            include_str!("../../tests/data/stair_winder_f32.tsv"),
            f64::from(f32::EPSILON),
            call32,
        ),
        (
            include_str!("../../tests/data/stair_headroom.tsv"),
            f64::EPSILON,
            call64,
        ),
        (
            include_str!("../../tests/data/stair_headroom_f32.tsv"),
            f64::from(f32::EPSILON),
            call32,
        ),
    ];
    for (text, eps, call) in cases {
        let (values, errors) = replay(text, eps, call);
        assert!(values > 100 && errors > 0, "{values} {errors}");
    }
}

#[test]
fn rafter_framing_shading_rows_agree_with_reference_files() {
    let cases: [(&str, f64, Call); 6] = [
        (
            include_str!("../../tests/data/rust/rafter_cuts.tsv"),
            f64::EPSILON,
            call64,
        ),
        (
            include_str!("../../tests/data/rust/rafter_cuts_f32.tsv"),
            f64::from(f32::EPSILON),
            call32,
        ),
        (
            include_str!("../../tests/data/rust/framing.tsv"),
            f64::EPSILON,
            call64,
        ),
        (
            include_str!("../../tests/data/rust/framing_f32.tsv"),
            f64::from(f32::EPSILON),
            call32,
        ),
        (
            include_str!("../../tests/data/rust/shade_window.tsv"),
            f64::EPSILON,
            call64,
        ),
        (
            include_str!("../../tests/data/rust/shade_window_f32.tsv"),
            f64::from(f32::EPSILON),
            call32,
        ),
    ];
    for (text, eps, call) in cases {
        let (values, errors) = replay(text, eps, call);
        assert!(values > 20 && errors > 0, "{values} {errors}");
    }
}

#[test]
fn short_buffers_give_invalid_input_with_the_needed_count() {
    let mut d: c::RmArchgeomErrorDetail = unsafe { core::mem::zeroed() };
    let mut groups: Vec<c::RmArchgeomRafterGroup<f64>> = vec![unsafe { core::mem::zeroed() }; 2];
    let mut written = 99_usize;
    // SAFETY: groups holds 2 groups; written and detail are valid.
    let code = unsafe {
        c::rm_archgeom_hip_roof_framing(
            10.0,
            6.0,
            0.75,
            2.0,
            groups.as_mut_ptr(),
            2,
            &mut written,
            &mut d,
        )
    };
    assert_eq!(code, 1 + 256 * 6);
    assert_eq!((d.expected, d.set & c::RM_ARCHGEOM_DETAIL_EXPECTED), (3, 1));
    assert_eq!((field(&d).as_str(), written), ("out_len", 99));
}

#[test]
fn null_pointers_are_reported() {
    // SAFETY: a null output is allowed and reported as an error.
    let code = unsafe {
        c::rm_archgeom_rafter_cuts(0.5, 0.5, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code, c::RM_ARCHGEOM_NULL_POINTER + 256 * 3);
}
