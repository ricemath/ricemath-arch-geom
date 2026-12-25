//! Deterministic validation report from every planned fixture replay.

mod common;

use common::Case;
use core::fmt::Write;
use ricemath_arch_geom::framing::{RafterGroup, RafterKind, hip_roof_framing};
use ricemath_arch_geom::polygon::polygon_with_holes_props;
use ricemath_arch_geom::ramp::{curved_ramp_slopes, resultant_slope};
use ricemath_arch_geom::roof::hip_valley_at_corner;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::shade_window::{WindowGrid, overhang_fins_shade, window_grid_shade};
use ricemath_arch_geom::stair::spiral_stair_layout;
use ricemath_arch_geom::stair_headroom::{
    flight_clear_height, headroom_opening_start, stair_landings, winder_clear_height,
};
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::volume::{grid_volume, truncated_prism_volume};
use ricemath_arch_geom::{
    ArcSegment, Error, Float, HipValley, PolygonProps, RampCheck, RampLayout, ShadowAngles,
    StairLayout, StairLimits, arc_from_chord_rise, arc_from_radius_angle, average_end_area_volume,
    cone_frustum_volume, fin_shade, frustum_volume, gable_end_area, hip_valley,
    overhang_projection, overhang_shade, pitch_angle, pitch_from_angle, polygon_props,
    polygon_volume_under_plane, prismoidal_volume, rafter_length, ramp_check, ramp_layout,
    roof_surface_area, shadow_angles, slope_factor, spherical_cap_volume, stair_check,
    stair_layout,
};
use ricemath_arch_geom::{
    polygon_clip_convex, polygon_clip_half_plane, polygon_offset,
    polygon_props as polygon_props_plain, polygon_triangulate, rafter_cuts,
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

/// One data row of a file outside `tests/fixtures/`: argument groups (split at `;`), the index of
/// the value, the error name, and the oracle, scale, bound factor and route X value.
struct Row {
    groups: Vec<Vec<f64>>,
    index: usize,
    error: String,
    o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn parse_rows(text: &str, function: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next().unwrap().split('\t').count(), 10);
    let mut rows = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        if f[0] != function {
            continue;
        }
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        rows.push(Row {
            groups: f[3]
                .split(';')
                .map(|g| g.split(',').filter(|v| !v.is_empty()).map(num).collect())
                .collect(),
            index: f[4].parse().unwrap(),
            error: f[5].to_string(),
            o: num(f[6]),
            scale: num(f[7]),
            k: num(f[8]),
            x: (f[9] != "-").then(|| num(f[9])),
        });
    }
    rows
}

type Data<T> = fn(&[Vec<T>]) -> Result<Vec<T>, Error>;

fn error_is(want: &str, got: &Error) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => want == "NotFinite" && matches!(got, Error::NotFinite),
    }
}

/// Replays the rows of `function` in a data file with the bounds of the row (route O and route X),
/// the way the test of the function does.
fn data_report<T: Float>(text: &str, function: &str, adapter: Data<T>) -> common::Report {
    let eps = T::EPSILON.to_f64();
    let mut report = common::Report::default();
    for r in parse_rows(text, function) {
        report.rows += 1;
        let groups: Vec<Vec<T>> = r
            .groups
            .iter()
            .map(|g| g.iter().map(|v| T::from_f64(*v)).collect())
            .collect();
        let got = adapter(&groups);
        if r.error != "-" {
            report.error_rows += 1;
            // The single window names its sizes `width` and `height`; the grid file says `window_*`.
            let want = if function == "overhang_fins_shade" {
                r.error
                    .replace("window_width", "width")
                    .replace("window_height", "height")
            } else {
                r.error.clone()
            };
            assert!(
                got.as_ref().is_err_and(|e| error_is(&want, e)),
                "{function}: expected {}, got {got:?}",
                r.error
            );
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{function}: {e:?}"))[r.index].to_f64();
        let bound = r.k * eps * r.scale;
        report.worst = report.worst.max((y - r.o).abs() / (eps * r.scale));
        assert!(
            (y - r.o).abs() <= bound,
            "{function}: O: got {y}, oracle {}",
            r.o
        );
        if let Some(x) = r.x {
            report.x_rows += 1;
            assert!(
                (y - x).abs() <= bound + (x - r.o).abs(),
                "{function}: X: got {y}, x {x}"
            );
        }
    }
    assert!(report.rows > 0, "{function}: no rows");
    report
}

fn flat<T: Float>(g: &[Vec<T>]) -> &[T] {
    &g[0]
}

fn rings<T: Float>(g: &[Vec<T>]) -> Vec<Vec<[T; 2]>> {
    g.iter()
        .map(|r| r.chunks_exact(2).map(|p| [p[0], p[1]]).collect())
        .collect()
}

fn count_of<T: Float>(n: usize) -> T {
    T::from_u32(u32::try_from(n).unwrap())
}

fn hip_roof_framing_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let blank = RafterGroup {
        kind: RafterKind::Common,
        count: 0,
        length: T::ZERO,
    };
    let mut out = vec![blank; 64];
    let n = hip_roof_framing(a[0], a[1], a[2], a[3], &mut out)?;
    let mut v = vec![count_of(n)];
    for x in &out[..n] {
        let kind = match x.kind {
            RafterKind::Common => 0,
            RafterKind::Hip => 1,
            _ => 2,
        };
        v.extend([T::from_u32(kind), T::from_u32(x.count), x.length]);
    }
    Ok(v)
}

fn polygon_with_holes_props_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let r = rings(g);
    let (outer, holes) = r.split_first().unwrap();
    let holes: Vec<_> = holes.iter().map(Vec::as_slice).collect();
    let p = polygon_with_holes_props(outer, &holes)?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}

fn clip_values<T: Float>(out: &[[T; 2]], n: usize) -> Vec<T> {
    let mut v = vec![count_of(n)];
    v.extend(out[..n].iter().flatten());
    v
}

fn polygon_clip_convex_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let r = rings(g);
    let mut out = [[T::ZERO; 2]; 32];
    let n = polygon_clip_convex(
        &r[0],
        &r[1],
        &mut out,
        &mut [[T::ZERO; 2]; 32],
        &mut [[T::ZERO; 2]; 32],
    )
    .map_err(|_| Error::NotFinite)?;
    Ok(clip_values(&out, n))
}

fn polygon_clip_half_plane_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let r = rings(g);
    let mut out = [[T::ZERO; 2]; 32];
    let n =
        polygon_clip_half_plane(&r[0], r[1][0], r[1][1], &mut out).map_err(|_| Error::NotFinite)?;
    Ok(clip_values(&out, n))
}

fn polygon_offset_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let points = rings(&g[..1]);
    let mut out = vec![[T::ZERO; 2]; 2 * g[0].len()];
    let n = polygon_offset(&points[0], g[1][0], g[1][1], &mut out).map_err(|_| Error::NotFinite)?;
    Ok(clip_values(&out, n))
}

fn polygon_triangulate_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let r = rings(g);
    let mut triangles = [[0; 3]; 32];
    let n = polygon_triangulate(&r[0], &mut triangles, &mut [0; 32]).unwrap();
    let mut total = T::ZERO;
    for &[a, b, c] in &triangles[..n] {
        total = total + polygon_props_plain(&[r[0][a], r[0][b], r[0][c]])?.area;
    }
    Ok(vec![count_of(n), total])
}

fn rafter_cuts_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let c = rafter_cuts(a[0], a[1])?;
    Ok(vec![c.backing_a, c.backing_b, c.side_cut_a, c.side_cut_b])
}

fn curved_ramp_slopes_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let r = curved_ramp_slopes(a[0], a[1], a[2], a[3])?;
    Ok(vec![r.inner, r.centre, r.outer, r.centre_length])
}

fn resultant_slope_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    Ok(vec![resultant_slope(a[0], a[1])?])
}

fn hip_valley_at_corner_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let h = hip_valley_at_corner(a[0], a[1], a[2], a[3])?;
    Ok(vec![
        h.plan_length,
        h.length,
        h.pitch,
        h.plan_angle,
        h.dihedral,
    ])
}

fn plate<T: Float>(a: &[T]) -> FiniteOverhang<T> {
    FiniteOverhang {
        projection: a[0],
        gap: a[1],
        left: a[2],
        right: a[3],
    }
}

fn finite_overhang_shade_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let p = FiniteOverhang {
        projection: a[0],
        gap: a[3],
        left: a[4],
        right: a[5],
    };
    Ok(vec![finite_overhang_shade(&p, a[1], a[2], a[6], a[7])?])
}

fn overhang_fins_shade_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    Ok(vec![
        overhang_fins_shade(&plate(a), a[4], a[5], a[6], a[11], a[12])? * a[5] * a[6],
    ])
}

fn small_count<T: Float>(x: T) -> u32 {
    format!("{}", x.to_f64()).parse().unwrap()
}

fn window_grid_shade_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let grid = WindowGrid {
        window_width: a[5],
        window_height: a[6],
        spacing_x: a[7],
        spacing_y: a[8],
        columns: small_count(a[9]),
        rows: small_count(a[10]),
    };
    let mut out = vec![T::ZERO; (grid.columns * grid.rows) as usize];
    let total = window_grid_shade(&plate(a), a[4], &grid, a[11], a[12], &mut out)?;
    out.push(total);
    Ok(out)
}

fn spiral_stair_layout_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let s = spiral_stair_layout(a[0], a[1], a[2], a[3])?;
    Ok(vec![
        T::from_u32(s.risers),
        s.riser,
        T::from_u32(s.treads),
        s.tread_angle,
        s.walkline_tread,
        s.walkline_angle,
        s.rise_per_turn,
    ])
}

fn flight_clear_height_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let r = flight_clear_height(a[0], a[1], a[2], a[3])?;
    Ok(vec![r.vertical, r.normal])
}

fn winder_clear_height_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    Ok(vec![winder_clear_height(a[0], a[1], a[2], a[3])?])
}

fn headroom_opening_start_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    Ok(vec![headroom_opening_start(a[0], a[1], a[2], a[3])?])
}

fn stair_landings_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let r = stair_landings(a[0], a[1], a[2], a[3], a[4])?;
    let n = |v: u32| T::from_u32(v);
    Ok(vec![
        n(r.risers),
        n(r.flights),
        n(r.landings),
        n(r.risers_longest),
        n(r.risers_shortest),
        r.riser,
        r.landing_height,
        r.total_run,
    ])
}

fn winder_tread_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let r = winder_tread(a[0], a[1], a[2], a[3])?;
    Ok(vec![r.narrow_width, r.walkline_width, r.wide_width, r.area])
}

fn grid_volume_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    let columns = format!("{}", a[0].to_f64()).parse().unwrap();
    Ok(vec![grid_volume(&a[4..], columns, a[1], a[2], a[3])?])
}

fn truncated_prism_volume_data<T: Float>(g: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let a = flat(g);
    Ok(vec![truncated_prism_volume(
        &[[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]],
        [a[6], a[7], a[8]],
    )?])
}

/// The functions that are replayed from a data file of their own: the function, the f64 file, the
/// f32 file and the adapter. The order is the order of the new lines of the report.
type DataEntry<T> = (&'static str, &'static str, Data<T>);

fn data_functions_0<T: Float>() -> Vec<DataEntry<T>> {
    let wide = T::MANTISSA_DIGITS == 53;
    let pick = |a: &'static str, b: &'static str| if wide { a } else { b };
    vec![
        (
            "hip_roof_framing",
            pick(
                include_str!("data/rust/framing.tsv"),
                include_str!("data/rust/framing_f32.tsv"),
            ),
            hip_roof_framing_data,
        ),
        (
            "polygon_with_holes_props",
            pick(
                include_str!("data/polygon_holes.tsv"),
                include_str!("data/polygon_holes_f32.tsv"),
            ),
            polygon_with_holes_props_data,
        ),
        (
            "polygon_clip_convex",
            include_str!("data/polygon_tools/polygon_clip_convex.tsv"),
            polygon_clip_convex_data,
        ),
        (
            "polygon_clip_half_plane",
            include_str!("data/polygon_tools/polygon_clip_half_plane.tsv"),
            polygon_clip_half_plane_data,
        ),
        (
            "polygon_offset",
            include_str!("data/polygon_tools/polygon_offset.tsv"),
            polygon_offset_data,
        ),
        (
            "polygon_triangulate",
            include_str!("data/polygon_tools/polygon_triangulate.tsv"),
            polygon_triangulate_data,
        ),
        (
            "rafter_cuts",
            pick(
                include_str!("data/rust/rafter_cuts.tsv"),
                include_str!("data/rust/rafter_cuts_f32.tsv"),
            ),
            rafter_cuts_data,
        ),
    ]
}

fn data_functions_1<T: Float>() -> Vec<DataEntry<T>> {
    let wide = T::MANTISSA_DIGITS == 53;
    let pick = |a: &'static str, b: &'static str| if wide { a } else { b };
    vec![
        (
            "curved_ramp_slopes",
            pick(
                include_str!("data/curved_ramp.tsv"),
                include_str!("data/curved_ramp_f32.tsv"),
            ),
            curved_ramp_slopes_data,
        ),
        (
            "resultant_slope",
            pick(
                include_str!("data/curved_ramp.tsv"),
                include_str!("data/curved_ramp_f32.tsv"),
            ),
            resultant_slope_data,
        ),
        (
            "hip_valley_at_corner",
            pick(
                include_str!("data/roof_corner.tsv"),
                include_str!("data/roof_corner_f32.tsv"),
            ),
            hip_valley_at_corner_data,
        ),
        (
            "finite_overhang_shade",
            pick(
                include_str!("data/finite_overhang.tsv"),
                include_str!("data/finite_overhang_f32.tsv"),
            ),
            finite_overhang_shade_data,
        ),
        (
            "overhang_fins_shade",
            pick(
                include_str!("data/rust/shade_window.tsv"),
                include_str!("data/rust/shade_window_f32.tsv"),
            ),
            overhang_fins_shade_data,
        ),
        (
            "window_grid_shade",
            pick(
                include_str!("data/rust/shade_window.tsv"),
                include_str!("data/rust/shade_window_f32.tsv"),
            ),
            window_grid_shade_data,
        ),
        (
            "spiral_stair_layout",
            pick(
                include_str!("data/spiral_stair.tsv"),
                include_str!("data/spiral_stair_f32.tsv"),
            ),
            spiral_stair_layout_data,
        ),
    ]
}

fn data_functions_2<T: Float>() -> Vec<DataEntry<T>> {
    let wide = T::MANTISSA_DIGITS == 53;
    let pick = |a: &'static str, b: &'static str| if wide { a } else { b };
    vec![
        (
            "flight_clear_height",
            pick(
                include_str!("data/stair_headroom.tsv"),
                include_str!("data/stair_headroom_f32.tsv"),
            ),
            flight_clear_height_data,
        ),
        (
            "headroom_opening_start",
            pick(
                include_str!("data/stair_headroom.tsv"),
                include_str!("data/stair_headroom_f32.tsv"),
            ),
            headroom_opening_start_data,
        ),
        (
            "stair_landings",
            pick(
                include_str!("data/stair_headroom.tsv"),
                include_str!("data/stair_headroom_f32.tsv"),
            ),
            stair_landings_data,
        ),
        (
            "winder_clear_height",
            pick(
                include_str!("data/stair_headroom.tsv"),
                include_str!("data/stair_headroom_f32.tsv"),
            ),
            winder_clear_height_data,
        ),
        (
            "winder_tread",
            pick(
                include_str!("data/stair_winder.tsv"),
                include_str!("data/stair_winder_f32.tsv"),
            ),
            winder_tread_data,
        ),
        (
            "grid_volume",
            pick(
                include_str!("data/grid_volume.tsv"),
                include_str!("data/grid_volume_f32.tsv"),
            ),
            grid_volume_data,
        ),
        (
            "truncated_prism_volume",
            pick(
                include_str!("data/grid_volume.tsv"),
                include_str!("data/grid_volume_f32.tsv"),
            ),
            truncated_prism_volume_data,
        ),
    ]
}

fn data_functions<T: Float>() -> Vec<DataEntry<T>> {
    let mut all = data_functions_0();
    all.extend(data_functions_1());
    all.extend(data_functions_2());
    all
}

fn kind_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    }
}

fn line_of(function: &str, kind: &str, r: common::Report) -> String {
    format!(
        "{{\"function\":\"{function}\",\"method\":\"-\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

fn data_line<T: Float>(function: &str, text: &str, adapter: Data<T>) -> String {
    line_of(
        function,
        kind_of::<T>(),
        data_report(text, function, adapter),
    )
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
    for ((function, text64, a64), (_, text32, a32)) in data_functions::<f64>()
        .into_iter()
        .zip(data_functions::<f32>())
    {
        writeln!(report, "{}", data_line::<f64>(function, text64, a64)).unwrap();
        writeln!(report, "{}", data_line::<f32>(function, text32, a32)).unwrap();
    }
    assert_eq!(report.lines().count(), 90);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("ARCHGEOM_WRITE_REPORT").as_deref() == Ok("1") {
        std::fs::write(path, report).unwrap();
    } else {
        assert_eq!(report, std::fs::read_to_string(path).unwrap());
    }
}
