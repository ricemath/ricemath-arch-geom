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

fn zero<R>() -> R {
    // SAFETY: the result structs are plain numbers, so all-zero is a valid value.
    unsafe { core::mem::zeroed() }
}

type Det = c::RmArchgeomErrorDetail;
type Out = (i32, Vec<f64>);

trait Api: Float + Copy {
    fn winder(a: &[Self], r: &mut c::RmArchgeomWinderTreadResult<Self>, d: &mut Det) -> i32;
    fn flight(a: &[Self], r: &mut c::RmArchgeomFlightClearanceResult<Self>, d: &mut Det) -> i32;
    fn clear(a: &[Self], r: &mut Self, d: &mut Det) -> i32;
    fn opening(a: &[Self], r: &mut Self, d: &mut Det) -> i32;
    fn landings(a: &[Self], r: &mut c::RmArchgeomLandingLayoutResult<Self>, d: &mut Det) -> i32;
    fn cuts(a: &[Self], r: &mut c::RmArchgeomRafterCutsResult<Self>, d: &mut Det) -> i32;
    fn hip(a: &[Self], g: &mut [c::RmArchgeomRafterGroup<Self>], w: &mut usize, d: &mut Det)
    -> i32;
    fn fins(p: &c::RmArchgeomFiniteOverhang<Self>, a: &[Self], r: &mut Self, d: &mut Det) -> i32;
    fn grid(
        p: &c::RmArchgeomFiniteOverhang<Self>,
        g: &c::RmArchgeomWindowGrid<Self>,
        a: &[Self],
        cells: &mut [Self],
        r: &mut Self,
        d: &mut Det,
    ) -> i32;
}

macro_rules! api {
    ($t:ty, $w:ident, $fl:ident, $wc:ident, $ho:ident, $sl:ident,
     $rc:ident, $hf:ident, $of:ident, $wg:ident) => {
        impl Api for $t {
            fn winder(a: &[$t], r: &mut c::RmArchgeomWinderTreadResult<$t>, d: &mut Det) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$w(a[0], a[1], a[2], a[3], r, d) }
            }
            fn flight(
                a: &[$t],
                r: &mut c::RmArchgeomFlightClearanceResult<$t>,
                d: &mut Det,
            ) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$fl(a[0], a[1], a[2], a[3], r, d) }
            }
            fn clear(a: &[$t], r: &mut $t, d: &mut Det) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$wc(a[0], a[1], a[2], a[3], r, d) }
            }
            fn opening(a: &[$t], r: &mut $t, d: &mut Det) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$ho(a[0], a[1], a[2], a[3], r, d) }
            }
            fn landings(
                a: &[$t],
                r: &mut c::RmArchgeomLandingLayoutResult<$t>,
                d: &mut Det,
            ) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$sl(a[0], a[1], a[2], a[3], a[4], r, d) }
            }
            fn cuts(a: &[$t], r: &mut c::RmArchgeomRafterCutsResult<$t>, d: &mut Det) -> i32 {
                // SAFETY: valid output and detail pointers.
                unsafe { c::$rc(a[0], a[1], r, d) }
            }
            fn hip(
                a: &[$t],
                g: &mut [c::RmArchgeomRafterGroup<$t>],
                w: &mut usize,
                d: &mut Det,
            ) -> i32 {
                // SAFETY: g holds g.len() groups; w and d are valid.
                unsafe { c::$hf(a[0], a[1], a[2], a[3], g.as_mut_ptr(), g.len(), w, d) }
            }
            fn fins(p: &c::RmArchgeomFiniteOverhang<$t>, a: &[$t], r: &mut $t, d: &mut Det) -> i32 {
                // SAFETY: valid input, output and detail pointers.
                unsafe { c::$of(p, a[4], a[5], a[6], a[11], a[12], r, d) }
            }
            fn grid(
                p: &c::RmArchgeomFiniteOverhang<$t>,
                g: &c::RmArchgeomWindowGrid<$t>,
                a: &[$t],
                cells: &mut [$t],
                r: &mut $t,
                d: &mut Det,
            ) -> i32 {
                // SAFETY: valid input, cell, output and detail pointers.
                unsafe {
                    c::$wg(
                        p,
                        a[4],
                        g,
                        a[11],
                        a[12],
                        cells.as_mut_ptr(),
                        cells.len(),
                        r,
                        d,
                    )
                }
            }
        }
    };
}
api!(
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
api!(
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

fn plate<T: Api>(a: &[T]) -> c::RmArchgeomFiniteOverhang<T> {
    c::RmArchgeomFiniteOverhang {
        projection: a[0],
        gap: a[1],
        left: a[2],
        right: a[3],
    }
}

fn count(v: f64) -> u32 {
    v.round().to_string().parse().unwrap()
}

fn stairs<T: Api>(func: &str, a: &[T], d: &mut Det) -> Out {
    let n = <T as Float>::from_u32;
    let mut one = <T as Float>::ZERO;
    match func {
        "winder_tread" => {
            let mut r = zero();
            let code = T::winder(a, &mut r, d);
            (
                code,
                vec![r.narrow_width, r.walkline_width, r.wide_width, r.area].into_f64(),
            )
        }
        "flight_clear_height" => {
            let mut r = zero();
            let code = T::flight(a, &mut r, d);
            (code, vec![r.vertical, r.normal].into_f64())
        }
        "winder_clear_height" => (T::clear(a, &mut one, d), vec![one].into_f64()),
        "headroom_opening_start" => (T::opening(a, &mut one, d), vec![one].into_f64()),
        _ => {
            let mut r = zero();
            let code = T::landings(a, &mut r, d);
            let flat = vec![
                n(r.risers),
                n(r.flights),
                n(r.landings),
                n(r.risers_longest),
                n(r.risers_shortest),
                r.riser,
                r.landing_height,
                r.total_run,
            ];
            (code, flat.into_f64())
        }
    }
}

fn framing<T: Api>(func: &str, a: &[T], d: &mut Det) -> Out {
    if func == "rafter_cuts" {
        let mut r = zero();
        let code = T::cuts(a, &mut r, d);
        return (
            code,
            vec![r.backing_a, r.backing_b, r.side_cut_a, r.side_cut_b].into_f64(),
        );
    }
    let mut groups: Vec<c::RmArchgeomRafterGroup<T>> = (0..1024).map(|_| zero()).collect();
    let mut written = 0_usize;
    let code = T::hip(a, &mut groups, &mut written, d);
    let mut flat = vec![<T as Float>::from_u32(u32::try_from(written).unwrap())];
    for g in &groups[..written] {
        flat.extend([
            <T as Float>::from_u32(g.kind),
            <T as Float>::from_u32(g.count),
            g.length,
        ]);
    }
    (code, flat.into_f64())
}

fn shading<T: Api>(func: &str, a: &[T], raw: &[f64], d: &mut Det) -> Out {
    let mut one = <T as Float>::ZERO;
    let p = plate(a);
    if func == "overhang_fins_shade" {
        let code = T::fins(&p, a, &mut one, d);
        return (code, vec![one * a[5] * a[6]].into_f64());
    }
    let grid = c::RmArchgeomWindowGrid {
        window_width: a[5],
        window_height: a[6],
        spacing_x: a[7],
        spacing_y: a[8],
        columns: count(raw[9]),
        rows: count(raw[10]),
    };
    let len = usize::try_from(grid.columns * grid.rows).unwrap();
    let mut cells = vec![<T as Float>::ZERO; len];
    let code = T::grid(&p, &grid, a, &mut cells, &mut one, d);
    cells.push(one);
    (code, cells.into_f64())
}

trait IntoF64 {
    fn into_f64(self) -> Vec<f64>;
}

impl<T: Float> IntoF64 for Vec<T> {
    fn into_f64(self) -> Vec<f64> {
        self.iter().map(|v| v.to_f64()).collect()
    }
}

fn run<T: Api>(func: &str, raw: &[f64]) -> (i32, String, u64, Vec<f64>) {
    let a: Vec<T> = raw.iter().map(|v| <T as Float>::from_f64(*v)).collect();
    let mut d: Det = zero();
    let (code, flat) = match func {
        "winder_tread"
        | "flight_clear_height"
        | "winder_clear_height"
        | "headroom_opening_start"
        | "stair_landings" => stairs(func, &a, &mut d),
        "rafter_cuts" | "hip_roof_framing" => framing(func, &a, &mut d),
        "overhang_fins_shade" | "window_grid_shade" => shading(func, &a, raw, &mut d),
        other => panic!("unknown function {other}"),
    };
    (code, field(&d), d.expected, flat)
}

fn call64(func: &str, raw: &[f64]) -> (i32, String, u64, Vec<f64>) {
    run::<f64>(func, raw)
}

fn call32(func: &str, raw: &[f64]) -> (i32, String, u64, Vec<f64>) {
    run::<f32>(func, raw)
}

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
    let mut d: Det = zero();
    let mut groups: Vec<c::RmArchgeomRafterGroup<f64>> = vec![zero(), zero()];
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
            &raw mut written,
            &raw mut d,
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
