//! Numeric checks of the derivations in `docs/methods/`: each test evaluates the derived formula
//! with `std` maths on one input and compares the crate result with a tolerance.

mod common;

use common::Case;
use ricemath_arch_geom::arc::{arc_from_chord_rise, arc_from_radius_angle};
use ricemath_arch_geom::framing::{RafterGroup, RafterKind, hip_roof_framing};
use ricemath_arch_geom::pitch::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};
use ricemath_arch_geom::rafter_cuts::rafter_cuts;
use ricemath_arch_geom::ramp::{curved_ramp_slopes, ramp_check, ramp_layout, resultant_slope};
use ricemath_arch_geom::roof::{
    gable_end_area, hip_valley, hip_valley_at_corner, roof_surface_area,
};
use ricemath_arch_geom::stair::{StairLimits, spiral_stair_layout, stair_check, stair_layout};
use ricemath_arch_geom::stair_headroom::{
    flight_clear_height, headroom_opening_start, stair_landings, winder_clear_height,
};
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::volume::{
    average_end_area_volume, cone_frustum_volume, frustum_volume, grid_volume, prismoidal_volume,
    spherical_cap_volume, truncated_prism_volume,
};
use ricemath_arch_geom::{Error, Float};

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} vs {b}");
}

#[test]
fn arc_chord_rise_satisfies_the_derivation() {
    let (c, h) = (6.0_f64, 1.0_f64);
    let a = arc_from_chord_rise(c, h).unwrap();
    let r = (c * c / 4.0 + h * h) / (2.0 * h);
    near(a.radius, r, 1e-12);
    near((a.angle / 4.0).tan(), 2.0 * h / c, 1e-12);
    near(a.radius * a.angle, r * 4.0 * (2.0 * h / c).atan(), 1e-12);
    // the starting equations c = 2 R sin(t/2) and h = R - R cos(t/2)
    near(2.0 * a.radius * (a.angle / 2.0).sin(), c, 1e-12);
    near(a.radius - a.radius * (a.angle / 2.0).cos(), h, 1e-12);
    let b = arc_from_radius_angle(a.radius, a.angle).unwrap();
    near(b.chord, c, 1e-12);
    near(b.rise, h, 1e-12);
}

#[test]
fn volumes_follow_the_derivations() {
    let tol = 1e-12;
    near(
        prismoidal_volume(2.0_f64, 5.0, 8.0, 3.0).unwrap(),
        3.0 * (2.0 + 20.0 + 8.0) / 6.0,
        tol,
    );
    near(
        average_end_area_volume(2.0_f64, 8.0, 3.0).unwrap(),
        3.0 * 10.0 / 2.0,
        tol,
    );
    let (a1, a2, h) = (4.0_f64, 9.0_f64, 2.0_f64);
    near(
        frustum_volume(a1, a2, h).unwrap(),
        h * (a1 + a2 + (a1 * a2).sqrt()) / 3.0,
        tol,
    );
    // Simpson on the linear sqrt(A) equals the closed form
    let (p, q) = (a1.sqrt(), a2.sqrt());
    near(
        frustum_volume(a1, a2, h).unwrap(),
        h * (p * p + (p + q).powi(2) + q * q) / 6.0,
        tol,
    );
    let (r1, r2) = (1.5_f64, 2.5_f64);
    let pi = core::f64::consts::PI;
    near(
        cone_frustum_volume(r1, r2, 4.0).unwrap(),
        pi * 4.0 * (r1 * r1 + r1 * r2 + r2 * r2) / 3.0,
        tol,
    );
    let (r, h) = (3.0_f64, 2.0_f64);
    near(
        spherical_cap_volume(r, h).unwrap(),
        pi * h * h * (3.0 * r - h) / 3.0,
        tol,
    );
    near(
        spherical_cap_volume(r, 2.0 * r).unwrap(),
        4.0 * pi * r.powi(3) / 3.0,
        tol,
    );
}

#[test]
fn pitch_and_roof_follow_the_derivations() {
    let tol = 1e-12;
    near(pitch_angle(3.0_f64, 4.0).unwrap(), 0.75_f64.atan(), tol);
    near(pitch_from_angle(0.5_f64).unwrap(), 0.5_f64.tan(), tol);
    near(slope_factor(0.75_f64).unwrap(), 1.25, tol);
    near(rafter_length(4.0_f64, 0.75).unwrap(), 5.0, tol);
    near(roof_surface_area(100.0_f64, 0.75).unwrap(), 125.0, tol);
    near(gable_end_area(8.0_f64, 0.5).unwrap(), 64.0 * 0.5 / 4.0, tol);
    let (rise, pa, pb) = (2.0_f64, 0.5_f64, 1.0_f64);
    let v = hip_valley(rise, pa, pb).unwrap();
    let plan = (rise / pa).hypot(rise / pb);
    near(v.plan_length, plan, tol);
    near(v.length, plan.hypot(rise), tol);
    near(v.pitch, rise / plan, tol);
    near(v.plan_angle, pb.atan2(pa), tol);
    near(
        v.dihedral,
        (pa * pa + pb * pb + pa * pa * pb * pb).sqrt().atan(),
        tol,
    );
}

#[test]
fn stairs_ramps_and_winders_follow_the_derivations() {
    let tol = 1e-12;
    let s = stair_layout(2.8_f64, 0.2, 0.25).unwrap();
    let n = (2.8_f64 / 0.2).ceil();
    near(s.riser, 2.8 / n, tol);
    near(s.total_run, (n - 1.0) * 0.25, tol);
    near(s.angle, (2.8 / n).atan2(0.25), tol);
    near(s.nosing_line, (n - 1.0) * (2.8 / n).hypot(0.25), tol);
    let t = (0.6_f64 / 2.0).tan();
    let w = winder_tread(0.6_f64, 0.1, 0.9, 0.3).unwrap();
    near(w.narrow_width, 2.0 * 0.1 * t, tol);
    near(w.walkline_width, 2.0 * 0.4 * t, tol);
    near(w.wide_width, 2.0 * 1.0 * t, tol);
    near(w.area, t * 0.9 * (0.2 + 0.9), tol);
    near(resultant_slope(0.03_f64, 0.04).unwrap(), 0.05, tol);
    let r = ramp_layout(1.0_f64, 0.1, 0.4, 1.5).unwrap();
    assert_eq!(r.runs, 3);
    near(r.run_rise, 1.0 / 3.0, tol);
    near(r.run_length, (1.0 / 3.0) / 0.1, tol);
}

fn pitch_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
}

#[test]
fn citation_formulas_replay_existing_oracles() {
    let a = common::replay::<f64, _>("pitch_angle", "-", pitch_case);
    let b = common::replay::<f32, _>("pitch_angle", "-", pitch_case);
    assert!(a.rows > 0 && b.rows > 0);
}

#[test]
fn grid_and_triangle_integrate_linear_height() {
    // z = x + 2y - 3 on [0, 2] by [0, 2]; integral = 0.
    let heights = [0.0_f64, 1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 6.0];
    near(grid_volume(&heights, 3, 1.0, 1.0, 3.0).unwrap(), 0.0, 1e-12);
    // On the triangle (0,0), (2,0), (0,2), integral of x+2y is 4.
    let triangle = [[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]];
    near(
        truncated_prism_volume(&triangle, [0.0, 2.0, 4.0]).unwrap(),
        4.0,
        1e-12,
    );
    let reversed = [triangle[0], triangle[2], triangle[1]];
    near(
        truncated_prism_volume(&reversed, [0.0, 4.0, 2.0]).unwrap(),
        4.0,
        1e-12,
    );
}

#[test]
fn oblique_hip_satisfies_both_roof_planes() {
    for corner in [0.8_f64, core::f64::consts::FRAC_PI_2, 2.4] {
        let (rise, pa, pb) = (2.0_f64, 0.5_f64, 0.8_f64);
        let hip = hip_valley_at_corner(rise, pa, pb, corner).unwrap();
        let x = hip.plan_length * hip.plan_angle.cos();
        let y = hip.plan_length * hip.plan_angle.sin();
        near(pa * y, rise, 1e-12);
        near(pb * (x * corner.sin() - y * corner.cos()), rise, 1e-12);
        near(hip.length.powi(2), x * x + y * y + rise * rise, 1e-12);
        let dot = 1.0 - pa * pb * corner.cos();
        let norms = (1.0 + pa * pa).sqrt() * (1.0 + pb * pb).sqrt();
        near(hip.dihedral.cos(), dot / norms, 1e-12);
    }
}

#[test]
fn rafter_cuts_follow_perpendicular_plane_normals() {
    let (pa, pb) = (0.5_f64, 0.8_f64);
    let d = [pa, pb, pa * pb];
    let n0 = [-pa * pa * pb, -pa * pb * pb, pa * pa + pb * pb];
    let dot = |u: [f64; 3], v: [f64; 3]| u.iter().zip(v).map(|(a, b)| a * b).sum::<f64>();
    let norm = |u| dot(u, u).sqrt();
    let cuts = rafter_cuts(pa, pb).unwrap();
    for (normal, jack, backing, side) in [
        (
            [0.0, -pa, 1.0],
            [0.0, 1.0, pa],
            cuts.backing_a,
            cuts.side_cut_a,
        ),
        (
            [-pb, 0.0, 1.0],
            [1.0, 0.0, pb],
            cuts.backing_b,
            cuts.side_cut_b,
        ),
    ] {
        near(dot(normal, d), 0.0, 1e-12);
        near(dot(n0, d), 0.0, 1e-12);
        near(
            backing.cos(),
            dot(n0, normal) / (norm(n0) * norm(normal)),
            1e-12,
        );
        near(side.sin(), dot(jack, d) / (norm(jack) * norm(d)), 1e-12);
    }
}

#[test]
fn framing_lengths_and_counts_follow_plan_geometry() {
    let mut groups = [RafterGroup {
        kind: RafterKind::Common,
        count: 0,
        length: 0.0_f64,
    }; 8];
    let count = hip_roof_framing(10.0, 6.0, 0.5, 1.0, &mut groups).unwrap();
    assert_eq!(count, 4);
    assert_eq!(groups[0].kind, RafterKind::Common);
    assert_eq!(groups[0].count, 10); // Marks 3 through 7, on two sides.
    near(groups[0].length.powi(2), 3.0 * 3.0 + 1.5 * 1.5, 1e-12);
    assert_eq!(groups[1].kind, RafterKind::Hip);
    assert_eq!(groups[1].count, 4);
    near(groups[1].length.powi(2), 2.0 * 3.0 * 3.0 + 1.5 * 1.5, 1e-12);
    for (jack, run) in groups[2..count].iter().zip([1.0_f64, 2.0]) {
        assert_eq!(jack.kind, RafterKind::Jack);
        assert_eq!(jack.count, 8);
        near(jack.length.powi(2), run * run + (0.5 * run).powi(2), 1e-12);
    }
}

#[test]
fn clearances_follow_nosing_line_and_its_normal() {
    let (rise, run, height, required) = (3.0_f64, 4.0_f64, 5.0_f64, 2.0_f64);
    let start = headroom_opening_start(rise, run, height, required).unwrap();
    let clear = flight_clear_height(rise, run, start, height).unwrap();
    near(clear.vertical, required, 1e-12);
    near(clear.normal, required * run / rise.hypot(run), 1e-12);
    for angle in [0.0_f64, 0.6, 1.2] {
        near(
            winder_clear_height(1.2_f64, rise, angle, height).unwrap(),
            height - rise * angle / 1.2,
            1e-12,
        );
    }
    assert!(flight_clear_height(rise, 0.0, 0.0, height).is_err());
    // The inverse returns the scalar solution even beyond the end of the flight.
    near(
        headroom_opening_start(rise, run, 8.0, 2.0).unwrap(),
        8.0,
        1e-12,
    );
}

#[test]
fn landing_count_difference_remains_observable() {
    let layout = stair_landings(10.0_f64, 3.0, 4.0, 1.0, 2.0).unwrap();
    assert_eq!((layout.risers, layout.flights, layout.landings), (4, 3, 2));
    near(layout.landing_height, 5.0, 1e-12);
    assert!(layout.landing_height > 4.0);
}

#[test]
fn spiral_and_curved_ramp_follow_unrolled_paths() {
    let spiral = spiral_stair_layout(3.0_f64, 0.5, 2.0, 4.0).unwrap();
    near(
        spiral.walkline_tread * f64::from(spiral.treads),
        4.0 * 2.0,
        1e-12,
    );
    near(
        spiral.walkline_angle.tan(),
        spiral.riser / spiral.walkline_tread,
        1e-12,
    );
    near(
        spiral.rise_per_turn / core::f64::consts::TAU,
        spiral.riser / spiral.tread_angle,
        1e-12,
    );
    let ramp = curved_ramp_slopes(2.0_f64, 1.5, 4.0, 2.0).unwrap();
    near(ramp.inner * 3.0 * 1.5, 2.0, 1e-12);
    near(ramp.centre * 4.0 * 1.5, 2.0, 1e-12);
    near(ramp.outer * 5.0 * 1.5, 2.0, 1e-12);
    near(
        ramp.centre_length.powi(2),
        (4.0_f64 * 1.5).powi(2) + 4.0,
        1e-12,
    );
    assert!(ramp.inner > ramp.centre && ramp.centre > ramp.outer);
}

#[test]
fn checks_use_inclusive_caller_limits() {
    let limits = StairLimits {
        riser_min: 2.0_f64,
        riser_max: 2.0,
        tread_min: 3.0,
        tread_max: 3.0,
        step_sum_min: 7.0,
        step_sum_max: 7.0,
    };
    assert!(stair_check(2.0, 3.0, &limits).unwrap().all_ok());
    assert!(!stair_check(2.1, 3.0, &limits).unwrap().all_ok());
    assert!(ramp_check(2.0_f64, 4.0, 0.5, 2.0).unwrap().all_ok());
    assert!(!ramp_check(2.0_f64, 4.0, 0.49, 2.0).unwrap().all_ok());
}
