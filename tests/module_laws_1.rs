//! Fixed-seed geometric laws for framing, polygons, cuts, window shade and stairs.
#![cfg(test)]

use ricemath_arch_geom::framing::{RafterGroup, RafterKind, hip_roof_framing};
use ricemath_arch_geom::shade::FiniteOverhang;
use ricemath_arch_geom::shade_window::{WindowGrid, overhang_fins_shade, window_grid_shade};
use ricemath_arch_geom::stair_headroom::{
    flight_clear_height, headroom_opening_start, stair_landings, winder_clear_height,
};
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::{
    polygon_clip_convex, polygon_clip_half_plane, polygon_offset, polygon_props,
    polygon_triangulate, rafter_cuts,
};

/// Xorshift64, with an independent nonzero seed in each law.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.word()) / 4_294_967_296.0
    }
}

/// Each failure reports the seed, iteration, real inputs and integer choice.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N], u32)) {
    let mut random = Random(seed);
    for case in 0..2000 {
        let input = limits.map(|(low, high)| random.number(low, high));
        let choice = random.word();
        let result =
            std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| check(input, choice)));
        assert!(
            result.is_ok(),
            "seed={seed}, case={case}, input={input:?}, choice={choice}"
        );
    }
}

fn close(got: f64, want: f64, bound: f64) {
    assert!(
        (got - want).abs() <= bound,
        "got={got:e}, want={want:e}, bound={bound:e}"
    );
}

/// Convex ellipse or a simple concave star, with 3..=9 vertices and no collinear triples.
fn ring(width: f64, height: f64, choice: u32, concave: bool) -> Vec<[f64; 2]> {
    let count = 3 + choice % 7;
    (0..count)
        .map(|i| {
            let angle = core::f64::consts::TAU * f64::from(i) / f64::from(count);
            let radius = if concave && i % 2 == 1 { 0.6 } else { 1.0 };
            [
                width * radius * libm::cos(angle),
                height * radius * libm::sin(angle),
            ]
        })
        .collect()
}

// Tolerance source: docs/methods/framing.md, homogeneous length formulas.
// Doubling all lengths is exact in binary arithmetic in this finite, normal range;
// spacing ratios and group counts must be unchanged, so no tolerance is needed.
#[test]
fn framing_doubling_dimensions_preserves_counts_and_doubles_lengths() {
    law(
        101,
        [(1.0, 20.0), (1.0, 3.0), (0.05, 2.0), (0.1, 1.0)],
        |[width, aspect, pitch, relative_spacing], _| {
            let length = width * aspect;
            let spacing = width * relative_spacing;
            let blank = RafterGroup {
                kind: RafterKind::Common,
                count: 0,
                length: 0.0,
            };
            let mut one = [blank; 16];
            let mut two = [blank; 16];
            let n = hip_roof_framing(length, width, pitch, spacing, &mut one).unwrap();
            let m = hip_roof_framing(2.0 * length, 2.0 * width, pitch, 2.0 * spacing, &mut two)
                .unwrap();
            assert_eq!(n, m);
            for (a, b) in one[..n].iter().zip(&two[..m]) {
                assert_eq!((a.kind, a.count), (b.kind, b.count));
                close(b.length, 2.0 * a.length, 0.0);
            }
        },
    );
}

// Tolerance source: spec/polygon_clip.yaml, k=16 epsilon max(1,abs(value)).
// Area conservation combines two clipped areas and the original: three such bounds.
#[test]
fn polygon_clip_complementary_half_planes_conserve_area() {
    law(
        103,
        [(1.0, 10.0), (1.0, 10.0), (-0.3, 0.3)],
        |[w, h, fraction], choice| {
            let v = ring(w, h, choice, false);
            let x = fraction * w;
            let mut left = [[0.0; 2]; 12];
            let mut right = left;
            let n = polygon_clip_half_plane(&v, [x, -2.0 * h], [x, 2.0 * h], &mut left).unwrap();
            let m = polygon_clip_half_plane(&v, [x, 2.0 * h], [x, -2.0 * h], &mut right).unwrap();
            let area = polygon_props(&v).unwrap().area;
            let sum =
                polygon_props(&left[..n]).unwrap().area + polygon_props(&right[..m]).unwrap().area;
            close(sum, area, 3.0 * 16.0 * f64::EPSILON * area.max(1.0));
        },
    );
}

// Tolerance source: spec/polygon_clip.yaml, k=16 epsilon max(1,abs(value));
// two independently clipped areas give two bounds. Clip orientations must agree.
#[test]
fn polygon_clip_convex_intersection_is_symmetric() {
    law(
        107,
        [(1.0, 10.0), (1.0, 10.0), (0.5, 1.5)],
        |[w, h, scale], choice| {
            let v = ring(w, h, choice, false);
            let mut clip = ring(w * scale, h * scale, choice / 7, false);
            clip.reverse();
            let mut a = [[0.0; 2]; 24];
            let mut b = a;
            let mut scratch_a = a;
            let mut scratch_b = a;
            let n = polygon_clip_convex(&v, &clip, &mut a, &mut scratch_a, &mut scratch_b).unwrap();
            let m = polygon_clip_convex(&clip, &v, &mut b, &mut scratch_a, &mut scratch_b).unwrap();
            let area = polygon_props(&a[..n]).unwrap().area;
            close(
                polygon_props(&b[..m]).unwrap().area,
                area,
                2.0 * 16.0 * f64::EPSILON * area.max(1.0),
            );
        },
    );
}

// Tolerance source: spec/polygon_offset.yaml, k=32 epsilon max(1,abs(value)).
// Reversing a ring and offsetting again compares two independently rounded tips.
#[test]
fn polygon_offset_reversing_orientation_preserves_the_boundary() {
    law(
        109,
        [(2.0, 5.0), (2.0, 5.0), (-0.1, 0.3), (1.0, 4.0)],
        |[w, h, d, limit], choice| {
            let v = ring(w, h, choice, false);
            let mut reversed = v.clone();
            reversed.reverse();
            let mut a = [[0.0; 2]; 20];
            let mut b = a;
            let n = polygon_offset(&v, d, limit, &mut a).unwrap();
            let m = polygon_offset(&reversed, d, limit, &mut b).unwrap();
            assert_eq!(n, m);
            let bound = 2.0 * 32.0 * f64::EPSILON * (w.max(h) + d.abs()).max(1.0);
            for p in &a[..n] {
                assert!(
                    b[..m]
                        .iter()
                        .any(|q| (p[0] - q[0]).abs() <= bound && (p[1] - q[1]).abs() <= bound),
                    "missing vertex {p:?}, reverse={:?}",
                    &b[..m]
                );
            }
            assert!(polygon_props(&a[..n]).unwrap().signed_area > 0.0);
            assert!(polygon_props(&b[..m]).unwrap().signed_area < 0.0);
        },
    );
}

// Tolerance source: spec/polygon_triangulate.yaml, k=16 epsilon max(1,abs(value)).
// Sum at most n-2 triangle areas plus the original, budgeting n such bounds.
#[test]
fn polygon_triangulate_signed_triangle_areas_sum_to_polygon_area() {
    law(113, [(1.0, 10.0), (1.0, 10.0)], |[w, h], choice| {
        let mut v = ring(w, h, choice, true);
        if choice % 2 == 0 {
            v.reverse();
        }
        let mut out = [[0; 3]; 7];
        let mut scratch = [0; 9];
        let n = polygon_triangulate(&v, &mut out, &mut scratch).unwrap();
        assert_eq!(n, v.len() - 2);
        let area = polygon_props(&v).unwrap().signed_area;
        let mut sum = 0.0;
        for &[a, b, c] in &out[..n] {
            let triangle = polygon_props(&[v[a], v[b], v[c]]).unwrap().signed_area;
            assert!(
                triangle * area > 0.0,
                "wrong orientation: {triangle}, polygon={area}"
            );
            sum += triangle;
        }
        close(
            sum,
            area,
            f64::from(u32::try_from(v.len()).unwrap()) * 16.0 * f64::EPSILON * area.abs().max(1.0),
        );
    });
}

// Tolerance source: src/rafter_cuts.rs public example, absolute angle error <1e-15.
#[test]
fn rafter_cuts_swapping_pitches_swaps_all_angles() {
    law(127, [(0.05, 3.0), (0.05, 3.0)], |[pa, pb], _| {
        let a = rafter_cuts(pa, pb).unwrap();
        let b = rafter_cuts(pb, pa).unwrap();
        for (x, y) in [
            (a.backing_a, b.backing_b),
            (a.backing_b, b.backing_a),
            (a.side_cut_a, b.side_cut_b),
            (a.side_cut_b, b.side_cut_a),
        ] {
            close(x, y, 1e-15);
            assert!(x > 0.0 && x < core::f64::consts::FRAC_PI_2);
        }
    });
}

// Tolerance source: src/shade_window.rs overhang_fins_shade example, 1e-12 fraction.
#[test]
fn shade_window_mirroring_the_sun_and_plate_preserves_shade() {
    law(
        131,
        [
            (0.1, 3.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (0.0, 2.0),
            (0.0, 3.0),
            (0.5, 4.0),
            (0.5, 4.0),
            (0.0, 1.3),
            (-1.3, 1.3),
        ],
        |[
            projection,
            gap,
            left,
            right,
            fin,
            w,
            h,
            vertical,
            horizontal,
        ],
         _| {
            let plate = FiniteOverhang {
                projection,
                gap,
                left,
                right,
            };
            let mirror = FiniteOverhang {
                left: right,
                right: left,
                ..plate
            };
            let a = overhang_fins_shade(&plate, fin, w, h, vertical, horizontal).unwrap();
            let b = overhang_fins_shade(&mirror, fin, w, h, vertical, -horizontal).unwrap();
            close(a, b, 1e-12);
            assert!((0.0..=1.0).contains(&a));
            let without = overhang_fins_shade(&plate, 0.0, w, h, vertical, horizontal).unwrap();
            assert!(
                a + 1e-12 >= without,
                "fins removed shade: {a}, without={without}"
            );
        },
    );
}

// Tolerance source: src/shade_window.rs single-window example, 1e-12 fraction.
// Compare each grid window with the single-window model from docs/methods/shade_window.md;
// the per-window area bound is that fraction times its area; totals sum those bounds.
#[test]
fn shade_window_grid_matches_individual_windows_and_total() {
    law(
        137,
        [
            (0.1, 3.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (0.0, 2.0),
            (0.0, 3.0),
            (0.5, 4.0),
            (0.5, 4.0),
            (0.0, 1.0),
            (0.0, 1.3),
            (-1.3, 1.3),
        ],
        |[
            projection,
            gap,
            left,
            right,
            fin,
            w,
            h,
            spacing,
            vertical,
            horizontal,
        ],
         choice| {
            let plate = FiniteOverhang {
                projection,
                gap,
                left,
                right,
            };
            let grid = WindowGrid {
                window_width: w,
                window_height: h,
                spacing_x: spacing,
                spacing_y: spacing,
                columns: 1 + choice % 5,
                rows: 1 + (choice / 5) % 4,
            };
            let count = usize::try_from(grid.columns * grid.rows).unwrap();
            let mut out = vec![0.0; count];
            let total =
                window_grid_shade(&plate, fin, &grid, vertical, horizontal, &mut out).unwrap();
            // Without fins, each window has the plate extended over its neighbouring columns.
            let mut no_fins = vec![0.0; count];
            window_grid_shade(&plate, 0.0, &grid, vertical, horizontal, &mut no_fins).unwrap();
            for row in 0..grid.rows {
                for column in 0..grid.columns {
                    let local = FiniteOverhang {
                        gap: gap + f64::from(row) * (h + spacing),
                        left: left + f64::from(column) * (w + spacing),
                        right: right + f64::from(grid.columns - 1 - column) * (w + spacing),
                        ..plate
                    };
                    let fraction =
                        overhang_fins_shade(&local, 0.0, w, h, vertical, horizontal).unwrap();
                    let index = usize::try_from(row * grid.columns + column).unwrap();
                    close(no_fins[index], fraction * w * h, 1e-12 * w * h);
                    assert!(out[index] + 1e-12 * w * h >= no_fins[index]);
                }
            }
            close(
                total,
                out.iter().sum(),
                1e-12 * w * h * f64::from(grid.columns * grid.rows),
            );
        },
    );
}

// Tolerance source: src/stair_headroom.rs clearance and inverse examples, absolute 1e-12.
// Keep rise/run/height <=20 and clearance positive to avoid cancellation at zero.
#[test]
fn stair_headroom_opening_start_round_trip_and_winder_identity() {
    law(
        139,
        [
            (0.1, 10.0),
            (0.1, 20.0),
            (0.0, 1.0),
            (0.1, 10.0),
            (0.1, 6.0),
        ],
        |[rise, run, fraction, extra, turn], _| {
            let height = rise + extra;
            let start = fraction * run;
            let clear = flight_clear_height(rise, run, start, height).unwrap();
            close(
                headroom_opening_start(rise, run, height, clear.vertical).unwrap(),
                start,
                1e-12,
            );
            close(
                winder_clear_height(turn, rise, fraction * turn, height).unwrap(),
                clear.vertical,
                1e-12,
            );
            close(
                clear.normal * libm::hypot(rise, run) / run,
                clear.vertical,
                1e-12,
            );
            // End points exercise opening_start and opening_angle boundaries.
            close(
                flight_clear_height(rise, run, 0.0, height)
                    .unwrap()
                    .vertical,
                height,
                1e-12,
            );
            close(
                winder_clear_height(turn, rise, turn, height).unwrap(),
                extra,
                1e-12,
            );
        },
    );
}

// Tolerance source: docs/methods/stair_headroom.md, homogeneous landing layout formulas.
// Binary doubling preserves all count ratios and scales lengths exactly in this range.
#[test]
fn stair_headroom_landings_preserve_counts_under_length_scaling() {
    law(
        149,
        [(0.5, 20.0), (0.1, 0.5), (1.0, 6.0), (0.1, 1.0), (0.0, 2.0)],
        |[rise, riser, flight_factor, tread, landing], _| {
            let a = stair_landings(rise, riser, riser * flight_factor, tread, landing).unwrap();
            let b = stair_landings(
                2.0 * rise,
                2.0 * riser,
                2.0 * riser * flight_factor,
                2.0 * tread,
                2.0 * landing,
            )
            .unwrap();
            assert_eq!(
                (
                    a.risers,
                    a.flights,
                    a.landings,
                    a.risers_longest,
                    a.risers_shortest
                ),
                (
                    b.risers,
                    b.flights,
                    b.landings,
                    b.risers_longest,
                    b.risers_shortest
                )
            );
            assert_eq!(a.landings + 1, a.flights);
            assert!(a.risers_longest - a.risers_shortest <= 1);
            close(b.riser, 2.0 * a.riser, 0.0);
            close(b.landing_height, 2.0 * a.landing_height, 0.0);
            close(b.total_run, 2.0 * a.total_run, 0.0);
        },
    );
}

// Tolerance source: src/stair_winder.rs public example, absolute width error 1e-12.
// The trapezoid identity scales width error by stair width; the scale law uses
// exact binary doubling from docs/methods/stair_winder.md.
#[test]
fn stair_winder_trapezoid_area_and_length_scaling() {
    law(
        151,
        [(0.01, 2.8), (0.0, 5.0), (0.1, 5.0), (0.0, 1.0)],
        |[angle, inner, width, fraction], _| {
            let a = winder_tread(angle, inner, width, fraction * width).unwrap();
            let b = winder_tread(angle, 2.0 * inner, 2.0 * width, 2.0 * fraction * width).unwrap();
            close(
                a.area,
                (a.narrow_width + a.wide_width) * width / 2.0,
                1e-12 * width,
            );
            close(b.narrow_width, 2.0 * a.narrow_width, 0.0);
            close(b.walkline_width, 2.0 * a.walkline_width, 0.0);
            close(b.wide_width, 2.0 * a.wide_width, 0.0);
            close(b.area, 4.0 * a.area, 0.0);
            close(
                a.walkline_width,
                a.narrow_width + fraction * (a.wide_width - a.narrow_width),
                1e-12,
            );
            close(
                winder_tread(angle, inner, width, 0.0)
                    .unwrap()
                    .walkline_width,
                a.narrow_width,
                0.0,
            );
            close(
                winder_tread(angle, inner, width, width)
                    .unwrap()
                    .walkline_width,
                a.wide_width,
                0.0,
            );
        },
    );
}

const MODULES: [&str; 8] = [
    "framing",
    "polygon_clip",
    "polygon_offset",
    "polygon_triangulate",
    "rafter_cuts",
    "shade_window",
    "stair_headroom",
    "stair_winder",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
