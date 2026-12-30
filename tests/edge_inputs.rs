//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
// not here: error_kind: C boundary helper that maps a code to a number; it has no float argument
// not here: error_kind_name: C boundary helper that gives a text; it has no float argument
// not here: version: C boundary helper that gives a text; it has no float argument
// not here: batch_kernel: names the active kernel; it has no argument
// not here: all_ok: a method of the check result that reads three flags; it has no float argument

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_arch_geom::polygon::polygon_with_holes_props;
use ricemath_arch_geom::ramp::{curved_ramp_slopes, resultant_slope};
use ricemath_arch_geom::roof::hip_valley_at_corner;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::stair::spiral_stair_layout;
use ricemath_arch_geom::stair_headroom::{
    flight_clear_height, headroom_opening_start, stair_landings, winder_clear_height,
};
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::volume::{grid_volume, truncated_prism_volume};
use ricemath_arch_geom::whole_task::{RoofKind, roof_areas, stair_design};
use ricemath_arch_geom::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn pitch_and_roof() {
    sweeps! {
        pitch_angle(a = 3.0, b = 12.0) => pitch_angle(a, b);
        pitch_from_angle(a = 0.5) => pitch_from_angle(a);
        slope_factor(a = 0.5) => slope_factor(a);
        rafter_length(a = 12.0, b = 0.5) => rafter_length(a, b);
        rafter_cuts(a = 0.5, b = 0.7) => rafter_cuts(a, b);
        roof_surface_area(a = 100.0, b = 0.5) => roof_surface_area(a, b);
        gable_end_area(a = 10.0, b = 0.5) => gable_end_area(a, b);
        hip_valley(a = 5.0, b = 0.5, c = 0.7) => hip_valley(a, b, c);
        hip_valley_at_corner(a = 5.0, b = 0.5, c = 0.7, d = 1.2) => hip_valley_at_corner(a, b, c, d);
        arc_from_chord_rise(a = 10.0, b = 2.0) => arc_from_chord_rise(a, b);
        arc_from_radius_angle(a = 10.0, b = 1.0) => arc_from_radius_angle(a, b);
        hip_roof_framing(a = 10.0, b = 6.0, c = 0.5, d = 0.4) => {
            let blank = RafterGroup { kind: RafterKind::Common, count: 0, length: 0.0 };
            let mut out = [blank; 64];
            hip_roof_framing(a, b, c, d, &mut out)
        };
        roof_areas(a = 10.0, b = 6.0, c = 0.5, d = 0.3) => roof_areas(RoofKind::Hip, a, b, c, d);
    }
}

#[test]
fn stairs_and_ramps() {
    sweeps! {
        stair_layout(a = 100.0, b = 7.0, c = 11.0) => stair_layout(a, b, c);
        stair_check(a = 7.0, b = 11.0, c = 5.0, d = 8.0, e = 9.0, f = 12.0, g = 24.0, h = 26.0) => {
            let limits = StairLimits { riser_min: c, riser_max: d, tread_min: e, tread_max: f, step_sum_min: g, step_sum_max: h };
            stair_check(a, b, &limits)
        };
        stair_design(a = 100.0, b = 7.0, c = 11.0, d = 80.0, e = 6.0) => {
            let limits = StairLimits { riser_min: 4.0, riser_max: 8.0, tread_min: 9.0, tread_max: 14.0, step_sum_min: 20.0, step_sum_max: 30.0 };
            stair_design(a, b, c, &limits, d, e)
        };
        spiral_stair_layout(a = 100.0, b = 7.0, c = 6.0, d = 20.0) => spiral_stair_layout(a, b, c, d);
        flight_clear_height(a = 100.0, b = 150.0, c = 20.0, d = 80.0) => flight_clear_height(a, b, c, d);
        winder_clear_height(a = 1.5, b = 20.0, c = 1.0, d = 80.0) => winder_clear_height(a, b, c, d);
        headroom_opening_start(a = 100.0, b = 150.0, c = 80.0, d = 70.0) => headroom_opening_start(a, b, c, d);
        stair_landings(a = 200.0, b = 7.0, c = 100.0, d = 11.0, e = 36.0) => stair_landings(a, b, c, d, e);
        winder_tread(a = 0.5, b = 5.0, c = 36.0, d = 18.0) => winder_tread(a, b, c, d);
        curved_ramp_slopes(a = 10.0, b = 1.5, c = 60.0, d = 36.0) => curved_ramp_slopes(a, b, c, d);
        resultant_slope(a = 0.08, b = 0.02) => resultant_slope(a, b);
        ramp_layout(a = 30.0, b = 0.08, c = 30.0, d = 60.0) => ramp_layout(a, b, c, d);
        ramp_check(a = 10.0, b = 150.0, c = 0.08, d = 30.0) => ramp_check(a, b, c, d);
    }
}

#[test]
fn shade() {
    sweeps! {
        shadow_angles(a = 0.5, b = 1.0, c = 0.2) => shadow_angles(a, b, c);
        overhang_shade(a = 2.0, b = 0.5, c = 5.0, d = 0.6) => overhang_shade(a, b, c, d);
        overhang_projection(a = 0.5, b = 5.0, c = 0.6, d = 0.5) => overhang_projection(a, b, c, d);
        fin_shade(a = 2.0, b = 0.5, c = 4.0, d = 0.3) => fin_shade(a, b, c, d);
        finite_overhang_shade(a = 2.0, b = 0.5, c = 1.0, d = 1.0, e = 4.0, f = 5.0, g = 0.6, h = 0.3) => {
            let o = FiniteOverhang { projection: a, gap: b, left: c, right: d };
            finite_overhang_shade(&o, e, f, g, h)
        };
        overhang_fins_shade(a = 2.0, b = 0.5, c = 1.0, d = 1.0, e = 1.5, f = 4.0, g = 5.0, h = 0.6, i = 0.3) => {
            let o = FiniteOverhang { projection: a, gap: b, left: c, right: d };
            overhang_fins_shade(&o, e, f, g, h, i)
        };
        window_grid_shade(a = 2.0, b = 0.5, c = 1.0, d = 1.5, e = 4.0, f = 5.0, g = 0.5, h = 0.6, i = 0.3) => {
            let o = FiniteOverhang { projection: a, gap: b, left: c, right: c };
            let grid = WindowGrid { window_width: e, window_height: f, spacing_x: g, spacing_y: g, columns: 2, rows: 2 };
            let mut out = [0.0; 4];
            window_grid_shade(&o, d, &grid, h, i, &mut out)
        };
    }
}

#[test]
fn volumes() {
    sweeps! {
        prismoidal_volume(a = 10.0, b = 12.0, c = 14.0, d = 30.0) => prismoidal_volume(a, b, c, d);
        average_end_area_volume(a = 10.0, b = 14.0, c = 30.0) => average_end_area_volume(a, b, c);
        frustum_volume(a = 4.0, b = 9.0, c = 3.0) => frustum_volume(a, b, c);
        cone_frustum_volume(a = 2.0, b = 3.0, c = 4.0) => cone_frustum_volume(a, b, c);
        spherical_cap_volume(a = 5.0, b = 2.0) => spherical_cap_volume(a, b);
        grid_volume(a = 1.0, b = 2.0, c = 3.0, d = 4.0, e = 1.0, f = 0.5) => {
            grid_volume(&[a, b, c, d], 2, e, e, f)
        };
        truncated_prism_volume(a = 0.0, b = 4.0, c = 0.0, d = 3.0, e = 1.0, f = 2.0) => {
            truncated_prism_volume(&[[0.0, 0.0], [a + b, c], [c, d]], [e, f, 3.0])
        };
    }
}

#[test]
fn batches() {
    sweeps! {
        prismoidal_volume_batch(a = 10.0, b = 12.0, c = 14.0, d = 30.0) => {
            let mut out = [Ok(0.0); 1];
            prismoidal_volume_batch(&[a], &[b], &[c], &[d], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| out[0].map_err(|e| format!("{e:?}")))
        };
        average_end_area_volume_batch(a = 10.0, b = 14.0, c = 30.0) => {
            let mut out = [Ok(0.0); 1];
            average_end_area_volume_batch(&[a], &[b], &[c], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| out[0].map_err(|e| format!("{e:?}")))
        };
        frustum_volume_batch(a = 4.0, b = 9.0, c = 3.0) => {
            let mut out = [Ok(0.0); 1];
            frustum_volume_batch(&[a], &[b], &[c], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| out[0].map_err(|e| format!("{e:?}")))
        };
        cone_frustum_volume_batch(a = 2.0, b = 3.0, c = 4.0) => {
            let mut out = [Ok(0.0); 1];
            cone_frustum_volume_batch(&[a], &[b], &[c], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| out[0].map_err(|e| format!("{e:?}")))
        };
        spherical_cap_volume_batch(a = 5.0, b = 2.0) => {
            let mut out = [Ok(0.0); 1];
            spherical_cap_volume_batch(&[a], &[b], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| out[0].map_err(|e| format!("{e:?}")))
        };
    }
}

#[test]
fn polygons() {
    sweeps! {
        polygon_props(a = 0.0, b = 4.0, c = 3.0) => polygon_props(&[[a, a], [b, a], [b, c], [a, c]]);
        polygon_volume_under_plane(a = 0.0, b = 4.0, c = 3.0, d = 1.0, e = 0.5) => {
            polygon_volume_under_plane(&[[a, a], [b, a], [b, c], [a, c]], d, e, e)
        };
        polygon_with_holes_props(a = 0.0, b = 10.0, c = 4.0, d = 6.0) => {
            let hole = [[c, c], [d, c], [d, d], [c, d]];
            polygon_with_holes_props(&[[a, a], [b, a], [b, b], [a, b]], &[&hole[..]])
        };
        polygon_clip_half_plane(a = 0.0, b = 4.0, c = 2.0) => {
            let mut out = [[0.0; 2]; 16];
            polygon_clip_half_plane(&[[a, a], [b, a], [b, b], [a, b]], [c, a], [c, b], &mut out)
        };
        polygon_clip_convex(a = 0.0, b = 4.0, c = 1.0, d = 6.0) => {
            let mut out = [[0.0; 2]; 32];
            let mut s1 = [[0.0; 2]; 32];
            let mut s2 = [[0.0; 2]; 32];
            polygon_clip_convex(&[[a, a], [b, a], [b, b], [a, b]], &[[c, c], [d, c], [d, d], [c, d]], &mut out, &mut s1, &mut s2)
        };
        polygon_offset(a = 0.0, b = 4.0, c = 0.5, d = 2.0) => {
            let mut out = [[0.0; 2]; 16];
            polygon_offset(&[[a, a], [b, a], [b, b], [a, b]], c, d, &mut out)
        };
        polygon_triangulate(a = 0.0, b = 4.0, c = 3.0) => {
            let mut out = [[0usize; 3]; 8];
            let mut scratch = [0usize; 8];
            polygon_triangulate(&[[a, a], [b, a], [b, c], [a, c]], &mut out, &mut scratch)
        };
    }
}

/// Lists of a wrong length or with no element give an error, never a panic.
#[test]
fn wrong_lengths() {
    let square = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let none: [[f64; 2]; 0] = [];
    let mut tiny = [[0.0; 2]; 1];
    let mut tri = [[0usize; 3]; 1];
    let mut scratch = [0usize; 1];
    let mut s1 = [[0.0; 2]; 1];
    let mut s2 = [[0.0; 2]; 1];
    let mut out4 = [0.0; 1];
    let mut rafters: [RafterGroup<f64>; 0] = [];
    let mut results = [Ok(0.0); 1];
    let o = FiniteOverhang {
        projection: 1.0,
        gap: 0.5,
        left: 0.0,
        right: 0.0,
    };
    let grid = WindowGrid {
        window_width: 1.0,
        window_height: 1.0,
        spacing_x: 0.5,
        spacing_y: 0.5,
        columns: 2,
        rows: 2,
    };
    let checks: [(&str, bool); 15] = [
        (
            "polygon_props",
            catch_unwind(|| polygon_props::<f64>(&none).is_err()).unwrap_or(false),
        ),
        (
            "polygon_props",
            catch_unwind(|| polygon_props(&square[..2]).is_err()).unwrap_or(false),
        ),
        (
            "polygon_volume_under_plane",
            catch_unwind(|| polygon_volume_under_plane::<f64>(&none, 0.0, 0.0, 0.0).is_err())
                .unwrap_or(false),
        ),
        (
            "polygon_clip_half_plane",
            catch_unwind(AssertUnwindSafe(|| {
                polygon_clip_half_plane(&square, [2.0, 0.0], [2.0, 4.0], &mut tiny).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "polygon_clip_convex",
            catch_unwind(AssertUnwindSafe(|| {
                polygon_clip_convex(&square, &square, &mut tiny, &mut s1, &mut s2).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "polygon_offset",
            catch_unwind(AssertUnwindSafe(|| {
                polygon_offset(&square, 0.5, 2.0, &mut tiny).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "polygon_triangulate",
            catch_unwind(AssertUnwindSafe(|| {
                polygon_triangulate(&square, &mut tri, &mut scratch).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "hip_roof_framing",
            catch_unwind(AssertUnwindSafe(|| {
                hip_roof_framing(10.0, 6.0, 0.5, 0.4, &mut rafters).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "window_grid_shade",
            catch_unwind(AssertUnwindSafe(|| {
                window_grid_shade(&o, 0.5, &grid, 0.5, 0.2, &mut out4).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "grid_volume",
            catch_unwind(|| grid_volume::<f64>(&[], 2, 1.0, 1.0, 0.0).is_err()).unwrap_or(false),
        ),
        (
            "grid_volume",
            catch_unwind(|| grid_volume(&[1.0, 2.0, 3.0], 2, 1.0, 1.0, 0.0).is_err())
                .unwrap_or(false),
        ),
        (
            "grid_volume",
            catch_unwind(|| grid_volume(&[1.0, 2.0], 0, 1.0, 1.0, 0.0).is_err()).unwrap_or(false),
        ),
        (
            "prismoidal_volume_batch",
            catch_unwind(AssertUnwindSafe(|| {
                prismoidal_volume_batch(&[1.0, 2.0], &[1.0], &[1.0], &[1.0], &mut results).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "average_end_area_volume_batch",
            catch_unwind(AssertUnwindSafe(|| {
                average_end_area_volume_batch(&[1.0], &[1.0], &[1.0], &mut []).is_err()
            }))
            .unwrap_or(false),
        ),
        (
            "polygon_with_holes_props",
            catch_unwind(|| polygon_with_holes_props::<f64>(&none, &[]).is_err()).unwrap_or(false),
        ),
    ];
    for (name, ok) in checks {
        assert!(ok, "{name}: a wrong length gave no error, or a panic");
    }
}
