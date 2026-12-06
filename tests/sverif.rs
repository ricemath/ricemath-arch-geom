//! Independent release verification and recorded counterexamples.
mod common;
use ricemath_arch_geom::{Error, Float, pitch_angle, slope_factor};

#[test]
fn original_pitch_routes_remain_green() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
        Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
    }
    common::replay::<f64, _>("pitch_angle", "-", run);
    common::replay::<f32, _>("pitch_angle", "-", run);
}

#[test]
fn signed_zero_and_error_variants() {
    assert_eq!(slope_factor(-0.0_f64), Ok(1.0));
    assert_eq!(slope_factor(-0.0_f32), Ok(1.0));
    assert!(matches!(
        pitch_angle(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    assert!(matches!(
        ricemath_arch_geom::rafter_length(f32::MAX, 2.0),
        Err(Error::NotFinite)
    ));
}

#[test]
fn fresh_points_are_present() {
    let data = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    assert!(data.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(data.lines().count() > 100);
}

fn evaluate<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_arch_geom::{arc, polygon, ramp, roof, shade, stair, volume};
    macro_rules! scalar {
        ($f:path, $($i:literal),+) => { Ok(vec![$f($(a[$i]),+)?]) };
    }
    macro_rules! record {
        ($v:expr; $($field:ident),+) => {{ let v = $v?; Ok(vec![$(v.$field),+]) }};
    }
    match name {
        "pitch_angle" => scalar!(pitch_angle, 0, 1),
        "pitch_from_angle" => scalar!(ricemath_arch_geom::pitch_from_angle, 0),
        "slope_factor" => scalar!(slope_factor, 0),
        "rafter_length" => scalar!(ricemath_arch_geom::rafter_length, 0, 1),
        "prismoidal_volume" => scalar!(volume::prismoidal_volume, 0, 1, 2, 3),
        "average_end_area_volume" => scalar!(volume::average_end_area_volume, 0, 1, 2),
        "frustum_volume" => scalar!(volume::frustum_volume, 0, 1, 2),
        "cone_frustum_volume" => scalar!(volume::cone_frustum_volume, 0, 1, 2),
        "spherical_cap_volume" => scalar!(volume::spherical_cap_volume, 0, 1),
        "roof_surface_area" => scalar!(roof::roof_surface_area, 0, 1),
        "gable_end_area" => scalar!(roof::gable_end_area, 0, 1),
        "resultant_slope" => scalar!(ramp::resultant_slope, 0, 1),
        "overhang_shade" => scalar!(shade::overhang_shade, 0, 1, 2, 3),
        "overhang_projection" => scalar!(shade::overhang_projection, 0, 1, 2, 3),
        "fin_shade" => scalar!(shade::fin_shade, 0, 1, 2, 3),
        "arc_from_chord_rise" => {
            record!(arc::arc_from_chord_rise(a[0],a[1]); radius, angle, chord, rise, arc_length, area)
        }
        "arc_from_radius_angle" => {
            record!(arc::arc_from_radius_angle(a[0],a[1]); radius, angle, chord, rise, arc_length, area)
        }
        "hip_valley" => {
            record!(roof::hip_valley(a[0],a[1],a[2]); plan_length, length, pitch, plan_angle, dihedral)
        }
        "hip_valley_at_corner" => {
            record!(roof::hip_valley_at_corner(a[0],a[1],a[2],a[3]); plan_length, length, pitch, plan_angle, dihedral)
        }
        "curved_ramp_slopes" => {
            record!(ramp::curved_ramp_slopes(a[0],a[1],a[2],a[3]); inner, centre, outer, centre_length)
        }
        "grid_volume" => Ok(vec![volume::grid_volume(
            &a[4..],
            a[0].to_count().unwrap() as usize,
            a[1],
            a[2],
            a[3],
        )?]),
        "truncated_prism_volume" => Ok(vec![volume::truncated_prism_volume(
            &[[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]],
            [a[6], a[7], a[8]],
        )?]),
        "polygon_props" | "polygon_volume_under_plane" => {
            let start = usize::from(name == "polygon_volume_under_plane") * 3;
            let points: Vec<_> = a[start..].chunks_exact(2).map(|v| [v[0], v[1]]).collect();
            if start == 0 {
                record!(polygon::polygon_props(&points); area, signed_area, perimeter, cx, cy)
            } else {
                Ok(vec![polygon::polygon_volume_under_plane(
                    &points, a[0], a[1], a[2],
                )?])
            }
        }
        "shadow_angles" => {
            let v = shade::shadow_angles(a[0], a[1], a[2])?;
            Ok(vec![
                v.horizontal,
                v.vertical,
                T::from_u32(u32::from(v.facing)),
            ])
        }
        "stair_layout" => {
            let v = stair::stair_layout(a[0], a[1], a[2])?;
            Ok(vec![
                T::from_u32(v.risers),
                v.riser,
                T::from_u32(v.treads),
                v.total_run,
                v.angle,
                v.nosing_line,
                v.step_sum,
            ])
        }
        "spiral_stair_layout" => {
            let v = stair::spiral_stair_layout(a[0], a[1], a[2], a[3])?;
            Ok(vec![
                T::from_u32(v.risers),
                v.riser,
                T::from_u32(v.treads),
                v.tread_angle,
                v.walkline_tread,
                v.walkline_angle,
                v.rise_per_turn,
            ])
        }
        "ramp_layout" => {
            let v = ramp::ramp_layout(a[0], a[1], a[2], a[3])?;
            Ok(vec![
                T::from_u32(v.runs),
                v.run_rise,
                v.run_length,
                v.slope_length,
                v.total_length,
                v.angle,
            ])
        }
        "ramp_check" => {
            let v = ramp::ramp_check(a[0], a[1], a[2], a[3])?;
            Ok([v.slope_ok, v.rise_ok, v.all_ok()]
                .map(|b| T::from_u32(u32::from(b)))
                .to_vec())
        }
        "stair_check" => {
            let limits = stair::StairLimits {
                riser_min: a[2],
                riser_max: a[3],
                tread_min: a[4],
                tread_max: a[5],
                step_sum_min: a[6],
                step_sum_max: a[7],
            };
            let v = stair::stair_check(a[0], a[1], &limits)?;
            Ok([v.riser_ok, v.tread_ok, v.step_sum_ok, v.all_ok()]
                .map(|b| T::from_u32(u32::from(b)))
                .to_vec())
        }
        _ => panic!("unknown function {name}"),
    }
}
fn fresh<T: Float>(kind: &str) {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    for line in text.lines().filter(|l| l.starts_with(kind)) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<_> = f[2]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let values = evaluate(f[1], &a).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let y = values[f[3].parse::<usize>().unwrap()].to_f64();
        let x: f64 = f[5].parse().unwrap();
        let bound =
            f[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
        assert!(
            (y - x).abs() <= bound,
            "{line}: actual {y:.17e}, bound {bound:e}"
        );
    }
}
#[test]
fn fresh_route_x_both_types() {
    fresh::<f64>("f64");
    fresh::<f32>("f32");
}
