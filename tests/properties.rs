//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_arch_geom::ramp::resultant_slope;
use ricemath_arch_geom::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// A few operations of rounding in `f64` (each below 1.2e-16 relative) stay below this bound.
const ROUND: f64 = 1.0e-12;

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn pitch_angle_and_pitch_are_inverse_functions() {
    law(13, [(0.5, 50.0), (0.5, 50.0)], |[rise, run]| {
        let angle = pitch_angle(rise, run).unwrap();
        close("pitch", pitch_from_angle(angle).unwrap(), rise / run, ROUND);
    });
}

#[test]
fn rafter_length_is_run_times_slope_factor() {
    law(17, [(1.0, 100.0), (0.05, 1.4)], |[run, pitch]| {
        let factor = slope_factor(pitch).unwrap();
        close(
            "rafter",
            rafter_length(run, pitch).unwrap(),
            run * factor,
            ROUND,
        );
        assert!(factor >= 1.0, "the slope factor is below 1: {factor}");
    });
}

#[test]
fn roof_area_is_linear_in_plan_area() {
    law(
        19,
        [(1.0, 500.0), (0.05, 1.4), (1.5, 8.0)],
        |[area, pitch, k]| {
            let one = roof_surface_area(area, pitch).unwrap();
            let many = roof_surface_area(area * k, pitch).unwrap();
            close("area", many, one * k, ROUND);
        },
    );
}

#[test]
fn volumes_are_symmetric_and_follow_the_scale_law() {
    law(
        23,
        [(0.5, 20.0), (0.5, 20.0), (0.5, 20.0), (0.5, 4.0)],
        |[r1, r2, h, k]| {
            let v = cone_frustum_volume(r1, r2, h).unwrap();
            close(
                "symmetry",
                cone_frustum_volume(r2, r1, h).unwrap(),
                v,
                ROUND,
            );
            close(
                "scale",
                cone_frustum_volume(k * r1, k * r2, k * h).unwrap(),
                v * k * k * k,
                ROUND,
            );
            let f = frustum_volume(r1, r2, h).unwrap();
            close(
                "frustum symmetry",
                frustum_volume(r2, r1, h).unwrap(),
                f,
                ROUND,
            );
        },
    );
}

#[test]
fn prismoidal_with_the_mean_section_is_the_average_end_area_volume() {
    // For a middle area equal to the mean of the end areas the prismoidal sum is exact for a linear change.
    law(
        29,
        [(1.0, 100.0), (1.0, 100.0), (1.0, 50.0)],
        |[a1, a2, length]| {
            let mean = prismoidal_volume(a1, f64::midpoint(a1, a2), a2, length).unwrap();
            close(
                "volume",
                mean,
                average_end_area_volume(a1, a2, length).unwrap(),
                ROUND,
            );
        },
    );
}

#[test]
fn arc_from_radius_angle_and_from_chord_rise_agree() {
    law(31, [(1.0, 100.0), (0.1, 3.0)], |[radius, angle]| {
        let arc = arc_from_radius_angle(radius, angle).unwrap();
        let back = arc_from_chord_rise(arc.chord, arc.rise).unwrap();
        close("radius", back.radius, radius, 1.0e-9);
        close("angle", back.angle, angle, 1.0e-9);
    });
}

#[test]
fn polygon_area_has_the_scale_law_and_ignores_the_direction() {
    law(37, [(1.0, 20.0), (1.0, 20.0), (0.5, 4.0)], |[w, h, k]| {
        let square = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
        let scaled = square.map(|[x, y]| [k * x, k * y]);
        let mut reversed = square;
        reversed.reverse();
        let props = polygon_props(&square).unwrap();
        close("area", props.area, w * h, ROUND);
        close(
            "scale",
            polygon_props(&scaled).unwrap().area,
            props.area * k * k,
            ROUND,
        );
        let back = polygon_props(&reversed).unwrap();
        close("reverse", back.area, props.area, ROUND);
        close("signed", back.signed_area, -props.signed_area, ROUND);
        close("perimeter", props.perimeter, 2.0 * (w + h), ROUND);
    });
}

#[test]
fn stair_layout_risers_add_up_to_the_rise() {
    law(
        41,
        [(20.0, 300.0), (6.0, 9.0), (9.0, 14.0)],
        |[rise, max_riser, tread]| {
            let layout = stair_layout(rise, max_riser, tread).unwrap();
            close("rise", f64::from(layout.risers) * layout.riser, rise, ROUND);
            assert!(layout.riser <= max_riser, "the riser is above the largest");
            close(
                "run",
                f64::from(layout.treads) * tread,
                layout.total_run,
                ROUND,
            );
        },
    );
}

#[test]
fn resultant_slope_is_symmetric_in_its_two_slopes() {
    law(43, [(0.0, 0.5), (0.0, 0.5)], |[a, b]| {
        let one = resultant_slope(a, b).unwrap();
        close("symmetry", resultant_slope(b, a).unwrap(), one, ROUND);
        assert!(
            one >= a.max(b) * (1.0 - ROUND),
            "the resultant is below a part"
        );
    });
}

#[test]
fn overhang_shade_does_not_fall_when_the_projection_grows() {
    law(
        47,
        [(0.1, 3.0), (0.1, 3.0), (0.0, 0.5), (1.0, 6.0), (0.1, 1.4)],
        |[p, extra, gap, height, angle]| {
            let small = overhang_shade(p, gap, height, angle).unwrap();
            let large = overhang_shade(p + extra, gap, height, angle).unwrap();
            assert!(large >= small - ROUND, "shade fell: {small} then {large}");
        },
    );
}
