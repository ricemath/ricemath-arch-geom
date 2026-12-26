//! Numeric checks of the derivations in `docs/methods/`: each test evaluates the derived formula
//! with `std` maths on one input and compares the crate result with a tolerance.

use ricemath_arch_geom::arc::{arc_from_chord_rise, arc_from_radius_angle};
use ricemath_arch_geom::pitch::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};
use ricemath_arch_geom::ramp::{ramp_layout, resultant_slope};
use ricemath_arch_geom::roof::{gable_end_area, hip_valley, roof_surface_area};
use ricemath_arch_geom::stair::stair_layout;
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::volume::{
    average_end_area_volume, cone_frustum_volume, frustum_volume, prismoidal_volume,
    spherical_cap_volume,
};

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
