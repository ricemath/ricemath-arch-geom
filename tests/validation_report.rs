//! Deterministic validation report from every planned fixture replay.

mod common;

use common::Case;
use core::fmt::Write;
use ricemath_arch_geom::{
    ArcSegment, Error, Float, HipValley, PolygonProps, RampCheck, RampLayout, ShadowAngles,
    StairLayout, StairLimits, arc_from_chord_rise, arc_from_radius_angle, average_end_area_volume,
    cone_frustum_volume, fin_shade, frustum_volume, gable_end_area, hip_valley,
    overhang_projection, overhang_shade, pitch_angle, pitch_from_angle, polygon_props,
    polygon_volume_under_plane, prismoidal_volume, rafter_length, ramp_check, ramp_layout,
    roof_surface_area, shadow_angles, slope_factor, spherical_cap_volume, stair_check,
    stair_layout,
};
use std::path::Path;

fn pitch_angle_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
}

fn pitch_from_angle_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![pitch_from_angle(c.arg(0))?])
}

fn slope_factor_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![slope_factor(c.arg(0))?])
}

fn rafter_length_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![rafter_length(c.arg(0), c.arg(1))?])
}

fn stair_layout_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let s: StairLayout<T> = stair_layout(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        T::from_u32(s.risers),
        s.riser,
        T::from_u32(s.treads),
        s.total_run,
        s.angle,
        s.nosing_line,
        s.step_sum,
    ])
}

fn stair_check_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let limits: StairLimits<T> = StairLimits {
        riser_min: c.arg(2),
        riser_max: c.arg(3),
        tread_min: c.arg(4),
        tread_max: c.arg(5),
        step_sum_min: c.arg(6),
        step_sum_max: c.arg(7),
    };
    let s = stair_check(c.arg(0), c.arg(1), &limits)?;
    Ok(vec![
        T::from_u32(u32::from(s.riser_ok)),
        T::from_u32(u32::from(s.tread_ok)),
        T::from_u32(u32::from(s.step_sum_ok)),
        T::from_u32(u32::from(s.all_ok())),
    ])
}

fn ramp_layout_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let r: RampLayout<T> = ramp_layout(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?;
    Ok(vec![
        T::from_u32(r.runs),
        r.run_rise,
        r.run_length,
        r.slope_length,
        r.total_length,
        r.angle,
    ])
}

fn ramp_check_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let r: RampCheck = ramp_check(c.arg::<T>(0), c.arg::<T>(1), c.arg::<T>(2), c.arg::<T>(3))?;
    Ok(vec![
        T::from_u32(u32::from(r.slope_ok)),
        T::from_u32(u32::from(r.rise_ok)),
        T::from_u32(u32::from(r.all_ok())),
    ])
}

fn vertices_of<T: Float>(c: &Case, start: usize) -> Vec<[T; 2]> {
    let mut vertices = Vec::new();
    let mut i = start;
    while i + 1 < c.arg_count() {
        vertices.push([c.arg(i), c.arg(i + 1)]);
        i += 2;
    }
    vertices
}

fn polygon_props_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let p: PolygonProps<T> = polygon_props(&vertices_of(c, 0))?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}

fn polygon_volume_under_plane_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let v = polygon_volume_under_plane(&vertices_of(c, 3), c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![v])
}

fn prismoidal_volume_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![prismoidal_volume(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn average_end_area_volume_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![average_end_area_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

fn frustum_volume_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![frustum_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

fn cone_frustum_volume_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![cone_frustum_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

fn spherical_cap_volume_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![spherical_cap_volume(c.arg(0), c.arg(1))?])
}

fn hip_valley_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let h: HipValley<T> = hip_valley(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        h.plan_length,
        h.length,
        h.pitch,
        h.plan_angle,
        h.dihedral,
    ])
}

fn roof_surface_area_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![roof_surface_area(c.arg(0), c.arg(1))?])
}

fn gable_end_area_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![gable_end_area(c.arg(0), c.arg(1))?])
}

fn shadow_angles_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let s: ShadowAngles<T> = shadow_angles(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        s.horizontal,
        s.vertical,
        T::from_u32(u32::from(s.facing)),
    ])
}

fn overhang_shade_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![overhang_shade(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn overhang_projection_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![overhang_projection(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn fin_shade_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![fin_shade(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?])
}

fn values<T: Float>(a: ArcSegment<T>) -> Vec<T> {
    vec![a.radius, a.angle, a.chord, a.rise, a.arc_length, a.area]
}

fn arc_from_chord_rise_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(values(arc_from_chord_rise(c.arg(0), c.arg(1))?))
}

fn arc_from_radius_angle_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(values(arc_from_radius_angle(c.arg(0), c.arg(1))?))
}

type Replay<T> = fn(&Case) -> Result<Vec<T>, Error>;

fn adapters<T: Float>() -> [Replay<T>; 24] {
    [
        pitch_angle_case,
        pitch_from_angle_case,
        slope_factor_case,
        rafter_length_case,
        stair_layout_case,
        stair_check_case,
        ramp_layout_case,
        ramp_check_case,
        polygon_props_case,
        polygon_volume_under_plane_case,
        prismoidal_volume_case,
        average_end_area_volume_case,
        frustum_volume_case,
        cone_frustum_volume_case,
        spherical_cap_volume_case,
        hip_valley_case,
        roof_surface_area_case,
        gable_end_area_case,
        shadow_angles_case,
        overhang_shade_case,
        overhang_projection_case,
        fin_shade_case,
        arc_from_chord_rise_case,
        arc_from_radius_angle_case,
    ]
}

fn report_line<T: Float>(function: &str, method: &str, adapter: Replay<T>) -> String {
    let r = common::replay::<T, _>(function, method, adapter);
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    format!(
        "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

#[test]
fn validation_report_matches_committed_output() {
    let mut report = String::new();
    for (((function, method), f64_adapter), f32_adapter) in common::PLAN
        .into_iter()
        .zip(adapters::<f64>())
        .zip(adapters::<f32>())
    {
        writeln!(report, "{}", report_line(function, method, f64_adapter)).unwrap();
        writeln!(report, "{}", report_line(function, method, f32_adapter)).unwrap();
    }
    assert_eq!(report.lines().count(), 48);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("ARCHGEOM_WRITE_REPORT").as_deref() == Ok("1") {
        std::fs::write(path, report).unwrap();
    } else {
        assert_eq!(report, std::fs::read_to_string(path).unwrap());
    }
}
