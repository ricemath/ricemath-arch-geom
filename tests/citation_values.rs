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

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

#[test]
fn shadow_angles_and_overhang_follow_the_derivation() {
    use ricemath_arch_geom::{fin_shade, overhang_projection, overhang_shade, shadow_angles};
    let (alt, az, wall) = (0.6_f64, 0.9_f64, 0.2_f64);
    let s = shadow_angles(alt, az, wall).unwrap();
    let h = az - wall;
    near(s.horizontal, h, 1e-14);
    // the sun vector (cos alt cos H, cos alt sin H, sin alt) and its profile projection
    near(s.vertical.tan(), alt.sin() / (alt.cos() * h.cos()), 1e-12);
    assert!(s.facing);
    // the wrap to (-pi, pi]
    let w = shadow_angles(alt, 3.0, -3.0).unwrap();
    near(w.horizontal, 6.0 - core::f64::consts::TAU, 1e-12);
    // overhang: shadow edge P tan(VSA) - g below the window top
    let (p, g, hh) = (1.2_f64, 0.3_f64, 2.0_f64);
    near(
        overhang_shade(p, g, hh, s.vertical).unwrap(),
        clamp01((p * s.vertical.tan() - g) / hh),
        1e-12,
    );
    // projection is the inverse on [0, 1]
    let f = 0.4_f64;
    let proj = overhang_projection(g, hh, s.vertical, f).unwrap();
    near(proj, (g + f * hh) / s.vertical.tan(), 1e-12);
    near(overhang_shade(proj, g, hh, s.vertical).unwrap(), f, 1e-12);
    // fin: the same drawing in plan with the angle HSA
    near(
        fin_shade(1.5, 0.1, 2.0, s.horizontal).unwrap(),
        clamp01((1.5 * s.horizontal.tan().abs() - 0.1) / 2.0),
        1e-12,
    );
}

/// Mean over `x` in `[0, w]` (midpoint rule) of the shaded height fraction of the column at `x`
/// by a plate of depth `p` that ends `far` past the sun-side window edge; the strip `[strip, w]`
/// is shaded fully.
fn mean_shade(
    (p, g, far): (f64, f64, f64),
    (w, h): (f64, f64),
    (v, t): (f64, f64),
    strip: f64,
) -> f64 {
    let n = 200_000_u32;
    let mut sum = 0.0;
    for i in 0..n {
        let x = (f64::from(i) + 0.5) / f64::from(n) * w;
        let d = if t == 0.0 {
            p
        } else {
            p.min((w + far - x) / t)
        };
        let f = clamp01((v * d - g) / h);
        sum += if x >= strip { 1.0 } else { f };
    }
    sum / f64::from(n)
}

#[test]
fn finite_overhang_and_fins_follow_the_derivation() {
    use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
    use ricemath_arch_geom::shade_window::{WindowGrid, overhang_fins_shade, window_grid_shade};
    let plate = FiniteOverhang {
        projection: 1.0_f64,
        gap: 0.2,
        left: 0.3,
        right: 0.5,
    };
    let (w, h, vert, hor) = (2.0_f64, 1.5_f64, 0.9_f64, 0.5_f64);
    let (v, t) = (vert.tan(), hor.tan().abs());
    let sun_right = mean_shade((1.0, 0.2, 0.5), (w, h), (v, t), w);
    near(
        finite_overhang_shade(&plate, w, h, vert, hor).unwrap(),
        sun_right,
        1e-6,
    );
    // a negative angle mirrors the window and uses the left extension
    let sun_left = mean_shade((1.0, 0.2, 0.3), (w, h), (v, t), w);
    near(
        finite_overhang_shade(&plate, w, h, vert, -hor).unwrap(),
        sun_left,
        1e-6,
    );
    // with a fin of depth F the strip of the width F t is shaded over the full height
    let fin = 0.8_f64;
    let strip = w - fin * t;
    near(
        overhang_fins_shade(&plate, fin, w, h, vert, hor).unwrap(),
        mean_shade((1.0, 0.2, 0.5), (w, h), (v, t), strip),
        1e-5,
    );
    near(
        overhang_fins_shade(&plate, 0.0, w, h, vert, hor).unwrap(),
        sun_right,
        1e-6,
    );
    // a grid: row r is lower by r (h + spacing_y); a window with `beyond` windows on the sun side
    // has the extension `right + beyond (w + spacing_x)` and the fin strip starts at
    // `w + offset - F t`
    let grid = WindowGrid {
        window_width: 1.0_f64,
        window_height: 0.8,
        spacing_x: 0.3,
        spacing_y: 0.2,
        columns: 2,
        rows: 2,
    };
    let mut cells = [0.0_f64; 4];
    let total = window_grid_shade(&plate, fin, &grid, vert, hor, &mut cells).unwrap();
    let mut expected_total = 0.0;
    for r in 0..2_u32 {
        for c in 0..2_u32 {
            let beyond = f64::from(1 - c);
            let offset = beyond * 1.3;
            let gap = 0.2 + f64::from(r) * 1.0;
            let fraction = mean_shade(
                (1.0, gap, 0.5 + offset),
                (1.0, 0.8),
                (v, t),
                (1.0 + offset - fin * t).clamp(0.0, 1.0),
            );
            let area = fraction * 0.8;
            let index = usize::try_from(r * 2 + c).unwrap();
            near(cells[index], area, 1e-5);
            expected_total += area;
        }
    }
    near(total, expected_total, 1e-5);
}

fn triangle_moments(ring: &[[f64; 2]]) -> (f64, f64, f64) {
    // area and first moments from signed triangles (P0, Pi, Pi+1), centroid (P0 + Pi + Pi+1)/3
    let (mut a, mut mx, mut my) = (0.0, 0.0, 0.0);
    let p0 = ring[0];
    for k in 1..ring.len() - 1 {
        let (p, q) = (ring[k], ring[k + 1]);
        let area = ((p[0] - p0[0]) * (q[1] - p0[1]) - (q[0] - p0[0]) * (p[1] - p0[1])) / 2.0;
        a += area;
        mx += area * (p0[0] + p[0] + q[0]) / 3.0;
        my += area * (p0[1] + p[1] + q[1]) / 3.0;
    }
    (a, mx, my)
}

#[test]
fn polygon_properties_follow_the_derivation() {
    use ricemath_arch_geom::polygon::polygon_with_holes_props;
    use ricemath_arch_geom::{polygon_props, polygon_volume_under_plane};
    for shift in [0.0_f64, 1000.0] {
        let ring = [
            [shift, shift],
            [shift + 4.0, shift],
            [shift + 5.0, shift + 3.0],
            [shift + 1.0, shift + 2.0],
        ];
        let props = polygon_props(&ring).unwrap();
        let (a, mx, my) = triangle_moments(&ring);
        near(props.signed_area, a, 1e-9);
        near(props.cx, mx / a, 1e-9);
        near(props.cy, my / a, 1e-9);
        let per: f64 = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(p, q)| (q[0] - p[0]).hypot(q[1] - p[1]))
            .sum();
        near(props.perimeter, per, 1e-12);
        // volume: area times the plane at the centroid (exact for a linear function)
        let (z0, gx, gy) = (1.0_f64, 0.2_f64, -0.1_f64);
        near(
            polygon_volume_under_plane(&ring, z0, gx, gy).unwrap(),
            a * (z0 + gx * props.cx + gy * props.cy),
            1e-9,
        );
    }
    // reversed orientation: the same area and centroid
    let cw = [[0.0_f64, 0.0], [1.0, 2.0], [5.0, 3.0], [4.0, 0.0]];
    let ccw = [[0.0_f64, 0.0], [4.0, 0.0], [5.0, 3.0], [1.0, 2.0]];
    near(
        polygon_props(&cw).unwrap().cx,
        polygon_props(&ccw).unwrap().cx,
        1e-12,
    );
    // holes: areas and first moments of disjoint regions add, a hole with the sign minus
    let outer = [[0.0_f64, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    let h1 = [[2.0_f64, 2.0], [2.0, 5.0], [4.0, 5.0], [4.0, 2.0]];
    let h2 = [[6.0_f64, 6.0], [8.0, 6.0], [8.0, 7.0], [6.0, 7.0]];
    let holes: [&[[f64; 2]]; 2] = [&h1, &h2];
    let r = polygon_with_holes_props(&outer, &holes).unwrap();
    near(r.area, 92.0, 1e-12);
    near(r.cx, (500.0 - 18.0 - 14.0) / 92.0, 1e-12);
    near(r.cy, (500.0 - 21.0 - 13.0) / 92.0, 1e-12);
    near(r.perimeter, 40.0 + 10.0 + 6.0, 1e-12);
}

#[test]
fn polygon_clip_follows_the_derivation() {
    use ricemath_arch_geom::polygon_clip::{polygon_clip_convex, polygon_clip_half_plane};
    use ricemath_arch_geom::polygon_props;
    let square = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let (a, b) = ([1.0_f64, -1.0], [3.0, 5.0]);
    let d = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut out = [[0.0_f64; 2]; 8];
    let n = polygon_clip_half_plane(&square, a, b, &mut out).unwrap();
    assert_eq!(n, 4);
    // every kept point has d >= 0 and the new points lie on the line (d = 0)
    let mut on_line = 0;
    for p in &out[..n] {
        assert!(d(*p) >= -1e-12);
        if d(*p).abs() < 1e-12 {
            on_line += 1;
        }
    }
    assert_eq!(on_line, 2);
    // the crossing on the edge (0,0) -> (4,0): t = d(p)/(d(p) - d(q))
    let t = d([0.0, 0.0]) / (d([0.0, 0.0]) - d([4.0, 0.0]));
    assert!(
        out[..n]
            .iter()
            .any(|p| (p[0] - 4.0 * t).abs() < 1e-12 && p[1].abs() < 1e-12)
    );
    // convex clip: the intersection of two squares, for both orientations of the clip ring
    let clip = [[2.0_f64, 2.0], [6.0, 2.0], [6.0, 6.0], [2.0, 6.0]];
    let clip_cw = [[2.0_f64, 2.0], [2.0, 6.0], [6.0, 6.0], [6.0, 2.0]];
    for ring in [clip, clip_cw] {
        let mut result = [[0.0_f64; 2]; 16];
        let (mut s1, mut s2) = ([[0.0_f64; 2]; 16], [[0.0_f64; 2]; 16]);
        let m = polygon_clip_convex(&square, &ring, &mut result, &mut s1, &mut s2).unwrap();
        near(polygon_props(&result[..m]).unwrap().area, 4.0, 1e-12);
    }
}

#[test]
fn polygon_offset_follows_the_derivation() {
    use ricemath_arch_geom::polygon_offset;
    let tri = [[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]];
    let (d, mut out) = (0.5_f64, [[0.0_f64; 2]; 6]);
    let n = polygon_offset(&tri, d, 100.0, &mut out).unwrap();
    assert_eq!(n, 3);
    let unit = |p: [f64; 2], q: [f64; 2]| {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let len = dx.hypot(dy);
        [dy / len, -dx / len]
    };
    for i in 0..3 {
        let (a, p, b) = (tri[(i + 2) % 3], tri[i], tri[(i + 1) % 3]);
        let (n1, n2) = (unit(a, p), unit(p, b));
        let v = [out[i][0] - p[0], out[i][1] - p[1]];
        // the new vertex is on both moved edges: v.n1 = v.n2 = d
        near(v[0] * n1[0] + v[1] * n1[1], d, 1e-12);
        near(v[0] * n2[0] + v[1] * n2[1], d, 1e-12);
        // |v|^2 / d^2 = 2 / (1 + n1.n2)
        let c = n1[0] * n2[0] + n1[1] * n2[1];
        near(
            (v[0] * v[0] + v[1] * v[1]) / (d * d),
            2.0 / (1.0 + c),
            1e-12,
        );
    }
    // a miter limit of 1 cuts every sharp corner by two points
    let cut = polygon_offset(&tri, d, 1.0, &mut out).unwrap();
    assert!(cut > 3 && cut <= 6);
}

#[test]
fn polygon_triangulate_follows_the_derivation() {
    use ricemath_arch_geom::{polygon_props, polygon_triangulate};
    let ring = [
        [0.0_f64, 0.0],
        [4.0, 0.0],
        [4.0, 4.0],
        [2.0, 1.0],
        [0.0, 4.0],
    ];
    let (mut tris, mut scratch) = ([[0_usize; 3]; 3], [0_usize; 5]);
    let n = polygon_triangulate(&ring, &mut tris, &mut scratch).unwrap();
    assert_eq!(n, ring.len() - 2);
    let mut sum = 0.0;
    for t in &tris[..n] {
        let (p, q, r) = (ring[t[0]], ring[t[1]], ring[t[2]]);
        let c = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        assert!(c > 0.0, "positive orientation like the ring");
        sum += c / 2.0;
    }
    near(sum, polygon_props(&ring).unwrap().area, 1e-12);
}
