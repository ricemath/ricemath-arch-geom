//! Numbered architectural geometry calls for WebAssembly.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_arch_geom::{
    Float, arc, framing, pitch, polygon, rafter_cuts, ramp, roof, shade, shade_window, stair,
    stair_headroom, stair_winder, volume, whole_task,
};
use ricemath_arch_geom_capi as capi;
mod forms;
mod number;
mod uncertain;
/// Malformed numbered call.
pub const RM_ARCHGEOM_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;
/// A malformed call or a core geometry error with C argument attribution.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number or argument encoding.
    BadCall(&'static str),
    /// Core failure, using the C library's code and detail conversion.
    Core(capi::Fault),
}
#[rustfmt::skip]
fn count(v: f64) -> Result<usize, Fault> { v.to_count() .and_then(|n| usize::try_from(n).ok()) .ok_or(Fault::BadCall("invalid count")) }
#[rustfmt::skip]
fn vertices<T: Float>(values: &[T]) -> Result<Vec<[T; 2]>, Fault> { if values.len() % 2 != 0 { return Err(Fault::BadCall("incomplete vertex")); } Ok(values .chunks_exact(2) .filter_map(|v| match v { [x, y] => Some([*x, *y]), _ => None, }) .collect()) }
#[rustfmt::skip]
fn rings<T: Float>(mut values: &[T]) -> Result<Vec<Vec<[T; 2]>>, Fault> { let mut result = Vec::new(); while let Some((n, rest)) = values.split_first() { let len = count(n.to_f64())? .checked_mul(2) .ok_or(Fault::BadCall("ring too long"))?; let (ring, tail) = rest .split_at_checked(len) .ok_or(Fault::BadCall("short ring"))?; result.push(vertices(ring)?); values = tail; } Ok(result) }
fn closure_result(f: impl FnOnce() -> Result<Vec<f64>, Fault>) -> Result<Vec<f64>, Fault> {
    f()
}
#[rustfmt::skip]
fn validate_rings(mut values: &[f64]) -> Result<(), Fault> { while let Some((n, rest)) = values.split_first() { let len = count(*n)? .checked_mul(2) .ok_or(Fault::BadCall("ring too long"))?; values = rest.get(len..).ok_or(Fault::BadCall("short ring"))?; } Ok(()) }
fn flag(v: bool) -> f64 {
    f64::from(u32::from(v))
}
#[rustfmt::skip]
macro_rules! functions {
    ($( $id:literal, $name:ident, $pattern:pat, $body:expr; )*) => {
        /// Function numbers follow C computing export order, then core module order.
        pub const FUNCTION_NAMES: [&CStr; 47] = [$(functions!(@name $name)),*];
        /// Calls the core, rounding floating arguments to T and widening results to f64.
        /// # Errors
        /// Returns `BadCall` for malformed lists and `Core` for rejected geometry.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > MAX_VALUES { return Err(Fault::BadCall("too many arguments")); }
            if function == 24 || function == 42 { validate_rings(args)?; }
            if function == 30 { if let Some(n) = args.first() { count(*n)?; } }
            let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            let result: Result<Vec<f64>, Fault> = match (function, values.as_slice()) {
                $(($id, $pattern) => { (closure_result(|| $body)) },)*
                _ => Err(Fault::BadCall("unknown function or wrong argument count")),
            };
            out.extend(result?);
            Ok(())
        }
    };
    (@name $name:ident) => { const { match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) { Ok(v) => v, Err(_) => c"" } } };
}
functions! {
    0, pitch_angle, [rise, run], { let r = pitch::pitch_angle(*rise, *run).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["rise"], &["run"]])))?; Ok(vec![r.to_f64()]) };
    1, pitch_from_angle, [angle], { let r = pitch::pitch_from_angle(*angle).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["angle"]])))?; Ok(vec![r.to_f64()]) };
    2, slope_factor, [pitch], { let r = pitch::slope_factor(*pitch).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["pitch"]])))?; Ok(vec![r.to_f64()]) };
    3, rafter_length, [run, pitch], { let r = pitch::rafter_length(*run, *pitch).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["run"], &["pitch"]])))?; Ok(vec![r.to_f64()]) };
    4, hip_valley, [rise, pitch_a, pitch_b], { let r = roof::hip_valley(*rise, *pitch_a, *pitch_b).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["rise"], &["pitch_a"], &["pitch_b"]])))?; Ok(vec![r.plan_length.to_f64(), r.length.to_f64(), r.pitch.to_f64(), r.plan_angle.to_f64(), r.dihedral.to_f64()]) };
    5, roof_surface_area, [plan_area, pitch], { let r = roof::roof_surface_area(*plan_area, *pitch).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["plan_area"], &["pitch"]])))?; Ok(vec![r.to_f64()]) };
    6, gable_end_area, [span, pitch], { let r = roof::gable_end_area(*span, *pitch).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["span"], &["pitch"]])))?; Ok(vec![r.to_f64()]) };
    7, prismoidal_volume, [a1, am, a2, length], { let r = volume::prismoidal_volume(*a1, *am, *a2, *length).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["a1"], &["am"], &["a2"], &["length"]])))?; Ok(vec![r.to_f64()]) };
    8, average_end_area_volume, [a1, a2, length], { let r = volume::average_end_area_volume(*a1, *a2, *length).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["a1"], &["a2"], &["length"]])))?; Ok(vec![r.to_f64()]) };
    9, frustum_volume, [a1, a2, height], { let r = volume::frustum_volume(*a1, *a2, *height).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["a1"], &["a2"], &["height"]])))?; Ok(vec![r.to_f64()]) };
    10, cone_frustum_volume, [r1, r2, height], { let r = volume::cone_frustum_volume(*r1, *r2, *height).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["r1"], &["r2"], &["height"]])))?; Ok(vec![r.to_f64()]) };
    11, spherical_cap_volume, [radius, height], { let r = volume::spherical_cap_volume(*radius, *height).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["radius"], &["height"]])))?; Ok(vec![r.to_f64()]) };
    12, arc_from_chord_rise, [chord, rise], { let r = arc::arc_from_chord_rise(*chord, *rise).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["chord"], &["rise"]])))?; Ok(vec![r.radius.to_f64(), r.angle.to_f64(), r.chord.to_f64(), r.rise.to_f64(), r.arc_length.to_f64(), r.area.to_f64()]) };
    13, arc_from_radius_angle, [radius, angle], { let r = arc::arc_from_radius_angle(*radius, *angle).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["radius"], &["angle"]])))?; Ok(vec![r.radius.to_f64(), r.angle.to_f64(), r.chord.to_f64(), r.rise.to_f64(), r.arc_length.to_f64(), r.area.to_f64()]) };
    14, stair_layout, [total_rise, max_riser, tread], { let r = stair::stair_layout(*total_rise, *max_riser, *tread).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["total_rise"], &["max_riser"], &["tread"]])))?; Ok(vec![f64::from(r.risers), r.riser.to_f64(), f64::from(r.treads), r.total_run.to_f64(), r.angle.to_f64(), r.nosing_line.to_f64(), r.step_sum.to_f64()]) };
    15, stair_check, [riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max], { let r = stair::stair_check(*riser, *tread, &stair::StairLimits { riser_min: *riser_min, riser_max: *riser_max, tread_min: *tread_min, tread_max: *tread_max, step_sum_min: *step_sum_min, step_sum_max: *step_sum_max }).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["riser"], &["tread"], &["limits", "riser_min", "riser_max", "tread_min", "tread_max", "step_sum_min", "step_sum_max"]])))?; Ok(vec![flag(r.riser_ok), flag(r.tread_ok), flag(r.step_sum_ok)]) };
    16, ramp_layout, [total_rise, max_slope, max_run_rise, landing], { let r = ramp::ramp_layout(*total_rise, *max_slope, *max_run_rise, *landing).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["total_rise"], &["max_slope"], &["max_run_rise"], &["landing"]])))?; Ok(vec![f64::from(r.runs), r.run_rise.to_f64(), r.run_length.to_f64(), r.slope_length.to_f64(), r.total_length.to_f64(), r.angle.to_f64()]) };
    17, ramp_check, [rise, run, max_slope, max_run_rise], { let r = ramp::ramp_check(*rise, *run, *max_slope, *max_run_rise).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["rise"], &["run"], &["max_slope"], &["max_run_rise"]])))?; Ok(vec![flag(r.slope_ok), flag(r.rise_ok)]) };
    18, polygon_props, v, { let v = vertices(v)?; let r = polygon::polygon_props(&v).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["vertices"], &["vertices_len"]])))?; Ok(vec![r.area.to_f64(), r.signed_area.to_f64(), r.perimeter.to_f64(), r.cx.to_f64(), r.cy.to_f64()]) };
    19, polygon_volume_under_plane, [z0, gx, gy, v @ ..], { let v = vertices(v)?; let r = polygon::polygon_volume_under_plane(&v, *z0, *gx, *gy).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["vertices"], &["vertices_len"], &["z0"], &["gx"], &["gy"]])))?; Ok(vec![r.to_f64()]) };
    20, shadow_angles, [altitude, azimuth, wall_azimuth], { let r = shade::shadow_angles(*altitude, *azimuth, *wall_azimuth).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["altitude"], &["azimuth"], &["wall_azimuth"]])))?; Ok(vec![r.horizontal.to_f64(), r.vertical.to_f64(), flag(r.facing)]) };
    21, overhang_shade, [projection, gap, height, vertical_angle], { let r = shade::overhang_shade(*projection, *gap, *height, *vertical_angle).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["projection"], &["gap"], &["height"], &["vertical_angle"]])))?; Ok(vec![r.to_f64()]) };
    22, overhang_projection, [gap, height, vertical_angle, fraction], { let r = shade::overhang_projection(*gap, *height, *vertical_angle, *fraction).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["gap"], &["height"], &["vertical_angle"], &["fraction"]])))?; Ok(vec![r.to_f64()]) };
    23, fin_shade, [projection, gap, width, horizontal_angle], { let r = shade::fin_shade(*projection, *gap, *width, *horizontal_angle).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["projection"], &["gap"], &["width"], &["horizontal_angle"]])))?; Ok(vec![r.to_f64()]) };
    24, polygon_with_holes_props, v, { let r = rings(v)?; let (outer, holes) = r.split_first().ok_or(Fault::BadCall("missing outer ring"))?; let holes: Vec<_> = holes.iter().map(Vec::as_slice).collect(); let r = polygon::polygon_with_holes_props(outer, &holes).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["outer"], &["holes"]])))?; Ok(vec![r.area.to_f64(), r.signed_area.to_f64(), r.perimeter.to_f64(), r.cx.to_f64(), r.cy.to_f64()]) };
    25, curved_ramp_slopes, [rise, turn, centre_radius, width], { let r = ramp::curved_ramp_slopes(*rise, *turn, *centre_radius, *width).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["rise"], &["turn"], &["centre_radius"], &["width"]])))?; Ok(vec![r.inner.to_f64(), r.centre.to_f64(), r.outer.to_f64(), r.centre_length.to_f64()]) };
    26, resultant_slope, [running, cross], { let r = ramp::resultant_slope(*running, *cross).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["running"], &["cross"]])))?; Ok(vec![r.to_f64()]) };
    27, hip_valley_at_corner, [rise, pitch_a, pitch_b, corner], { let r = roof::hip_valley_at_corner(*rise, *pitch_a, *pitch_b, *corner).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["rise"], &["pitch_a"], &["pitch_b"], &["corner"]])))?; Ok(vec![r.plan_length.to_f64(), r.length.to_f64(), r.pitch.to_f64(), r.plan_angle.to_f64(), r.dihedral.to_f64()]) };
    28, finite_overhang_shade, [projection, gap, left, right, width, height, vertical_angle, horizontal_angle], { let r = shade::finite_overhang_shade(&shade::FiniteOverhang { projection: *projection, gap: *gap, left: *left, right: *right }, *width, *height, *vertical_angle, *horizontal_angle).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["projection", "gap", "left", "right"], &["width"], &["height"], &["vertical_angle"], &["horizontal_angle"]])))?; Ok(vec![r.to_f64()]) };
    29, spiral_stair_layout, [total_rise, max_riser, turn, walkline_radius], { let r = stair::spiral_stair_layout(*total_rise, *max_riser, *turn, *walkline_radius).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["total_rise"], &["max_riser"], &["turn"], &["walkline_radius"]])))?; Ok(vec![f64::from(r.risers), r.riser.to_f64(), f64::from(r.treads), r.tread_angle.to_f64(), r.walkline_tread.to_f64(), r.walkline_angle.to_f64(), r.rise_per_turn.to_f64()]) };
    30, grid_volume, [columns, dx, dy, datum, h @ ..], { let r = volume::grid_volume(h, count(columns.to_f64())?, *dx, *dy, *datum).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["heights"], &["columns"], &["dx"], &["dy"], &["datum"]])))?; Ok(vec![r.to_f64()]) };
    31, truncated_prism_volume, [x1, y1, x2, y2, x3, y3, h1, h2, h3], { let r = volume::truncated_prism_volume(&[[*x1, *y1], [*x2, *y2], [*x3, *y3]], [*h1, *h2, *h3]).map_err(|e| Fault::Core(capi::fault_of(&e, &[&["vertices"], &["heights"]])))?; Ok(vec![r.to_f64()]) };
    32, winder_tread, [angle, inner_distance, stair_width, walkline_distance], { let r = stair_winder::winder_tread(*angle, *inner_distance, *stair_width, *walkline_distance).map_err(|e| core_fault(&e, &[&["angle"], &["inner_distance"], &["stair_width"], &["walkline_distance"]]))?; Ok(vec![r.narrow_width.to_f64(), r.walkline_width.to_f64(), r.wide_width.to_f64(), r.area.to_f64()]) };
    33, flight_clear_height, [total_rise, total_run, opening_start, opening_height], { let r = stair_headroom::flight_clear_height(*total_rise, *total_run, *opening_start, *opening_height).map_err(|e| core_fault(&e, &[&["total_rise"], &["total_run"], &["opening_start"], &["opening_height"]]))?; Ok(vec![r.vertical.to_f64(), r.normal.to_f64()]) };
    34, winder_clear_height, [turn, winder_rise, opening_angle, opening_height], { let r = stair_headroom::winder_clear_height(*turn, *winder_rise, *opening_angle, *opening_height).map_err(|e| core_fault(&e, &[&["turn"], &["winder_rise"], &["opening_angle"], &["opening_height"]]))?; Ok(vec![r.to_f64()]) };
    35, headroom_opening_start, [total_rise, total_run, opening_height, min_clear], { let r = stair_headroom::headroom_opening_start(*total_rise, *total_run, *opening_height, *min_clear).map_err(|e| core_fault(&e, &[&["total_rise"], &["total_run"], &["opening_height"], &["min_clear"]]))?; Ok(vec![r.to_f64()]) };
    36, stair_landings, [total_rise, max_riser, max_flight_rise, tread_depth, landing_depth], { let r = stair_headroom::stair_landings(*total_rise, *max_riser, *max_flight_rise, *tread_depth, *landing_depth).map_err(|e| core_fault(&e, &[&["total_rise"], &["max_riser"], &["max_flight_rise"], &["tread_depth"], &["landing_depth"]]))?; Ok(vec![f64::from(r.risers), f64::from(r.flights), f64::from(r.landings), f64::from(r.risers_longest), f64::from(r.risers_shortest), r.riser.to_f64(), r.landing_height.to_f64(), r.total_run.to_f64()]) };
    37, rafter_cuts, [pitch_a, pitch_b], { let r = rafter_cuts(*pitch_a, *pitch_b).map_err(|e| core_fault(&e, &[&["pitch_a"], &["pitch_b"]]))?; Ok(vec![r.backing_a.to_f64(), r.backing_b.to_f64(), r.side_cut_a.to_f64(), r.side_cut_b.to_f64()]) };
    38, hip_roof_framing, [length, width, pitch, spacing], { hip_framing(*length, *width, *pitch, *spacing) };
    39, overhang_fins_shade, [projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle], { let r = shade_window::overhang_fins_shade(&shade::FiniteOverhang { projection: *projection, gap: *gap, left: *left, right: *right }, *fin_projection, *width, *height, *vertical_angle, *horizontal_angle).map_err(|e| core_fault(&e, &[&["projection", "gap", "left", "right"], &[], &[], &[], &["fin_projection"], &["width"], &["height"], &["vertical_angle"], &["horizontal_angle"]]))?; Ok(vec![r.to_f64()]) };
    40, window_grid_shade, [projection, gap, left, right, fin_projection, window_width, window_height, spacing_x, spacing_y, columns, rows, vertical_angle, horizontal_angle], { grid_shade_cells(shade::FiniteOverhang { projection: *projection, gap: *gap, left: *left, right: *right }, *fin_projection, [*window_width, *window_height, *spacing_x, *spacing_y], [columns.to_f64(), rows.to_f64()], *vertical_angle, *horizontal_angle) };
    41, polygon_clip_half_plane, [sx, sy, ex, ey, v @ ..], { clip_half_plane([*sx, *sy], [*ex, *ey], v) };
    42, polygon_clip_convex, v, { clip_convex(v) };
    43, polygon_offset, [distance, miter_limit, v @ ..], { offset_ring(*distance, *miter_limit, v) };
    44, polygon_triangulate, v, { triangulate_ring(v) };
    45, stair_design, [total_rise, max_riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, opening_height, min_clear], { design_stair(*total_rise, *max_riser, *tread, stair::StairLimits { riser_min: *riser_min, riser_max: *riser_max, tread_min: *tread_min, tread_max: *tread_max, step_sum_min: *step_sum_min, step_sum_max: *step_sum_max }, *opening_height, *min_clear) };
    46, roof_areas, [kind, length, width, pitch, overhang], { areas_of_roof(kind.to_f64(), *length, *width, *pitch, *overhang) };
}
/// A complete stair: the flight, the three flags, the opening start (NaN when absent) and the
/// flag `has_opening_start`, in the order of the C struct without `all_ok` (the caller derives it).
fn design_stair<T: Float>(
    total_rise: T,
    max_riser: T,
    tread: T,
    limits: stair::StairLimits<T>,
    opening_height: T,
    min_clear: T,
) -> Result<Vec<f64>, Fault> {
    let d = whole_task::stair_design(
        total_rise,
        max_riser,
        tread,
        &limits,
        opening_height,
        min_clear,
    )
    .map_err(|e| {
        core_fault(
            &e,
            &[
                &["total_rise"],
                &["max_riser"],
                &["tread"],
                &[
                    "limits",
                    "riser_min",
                    "riser_max",
                    "tread_min",
                    "tread_max",
                    "step_sum_min",
                    "step_sum_max",
                ],
                &["opening_height"],
                &["min_clear"],
            ],
        )
    })?;
    Ok(vec![
        f64::from(d.layout.risers),
        d.layout.riser.to_f64(),
        f64::from(d.layout.treads),
        d.layout.total_run.to_f64(),
        d.layout.angle.to_f64(),
        d.layout.nosing_line.to_f64(),
        d.layout.step_sum.to_f64(),
        flag(d.check.riser_ok),
        flag(d.check.tread_ok),
        flag(d.check.step_sum_ok),
        d.opening_start.map_or(f64::NAN, Float::to_f64),
        flag(d.opening_start.is_some()),
    ])
}
/// Roof areas and lengths; `kind` is 0 for a gable roof and 1 for a hip roof.
fn areas_of_roof<T: Float>(
    kind: f64,
    length: T,
    width: T,
    pitch: T,
    overhang: T,
) -> Result<Vec<f64>, Fault> {
    let names: &[&[&str]] = &[
        &["kind"],
        &["length"],
        &["width"],
        &["pitch"],
        &["overhang"],
    ];
    let kind = if kind.to_bits() == 0.0_f64.to_bits() {
        whole_task::RoofKind::Gable
    } else if kind.to_bits() == 1.0_f64.to_bits() {
        whole_task::RoofKind::Hip
    } else {
        return Err(core_fault(
            &ricemath_arch_geom::Error::InvalidInput {
                name: "kind",
                reason: "must be 0 (gable) or 1 (hip)",
            },
            names,
        ));
    };
    let r = whole_task::roof_areas(kind, length, width, pitch, overhang)
        .map_err(|e| core_fault(&e, names))?;
    Ok(vec![
        r.plan_area.to_f64(),
        r.roof_area.to_f64(),
        r.eave_length.to_f64(),
        r.ridge_length.to_f64(),
        r.rake_length.to_f64(),
        r.hip_length.to_f64(),
        r.gable_wall_area.to_f64(),
        r.rise.to_f64(),
        r.rafter_length.to_f64(),
    ])
}
/// Core error with C attribution.
fn core_fault(e: &ricemath_arch_geom::Error, params: &[&[&str]]) -> Fault {
    Fault::Core(capi::fault_of(e, params))
}
/// Tools error with C attribution; a split cut becomes invalid input.
fn tools_fault(e: ricemath_arch_geom::PolygonToolsError, params: &[&[&str]]) -> Fault {
    use ricemath_arch_geom::PolygonToolsError as P;
    match e {
        P::Geometry(e) => core_fault(&e, params),
        P::BufferTooSmall { name, .. } => core_fault(
            &ricemath_arch_geom::Error::InvalidInput {
                name,
                reason: "the buffer is too small",
            },
            params,
        ),
        _ => core_fault(
            &ricemath_arch_geom::Error::InvalidInput {
                name: "vertices",
                reason: "the cut has several components",
            },
            params,
        ),
    }
}
/// Runs `f` with a growing capacity until the buffers are big enough; gives the written vertices.
fn grown<T: Float>(
    start: usize,
    mut f: impl FnMut(usize) -> Result<Vec<[T; 2]>, ricemath_arch_geom::PolygonToolsError>,
) -> Result<Vec<[T; 2]>, ricemath_arch_geom::PolygonToolsError> {
    let mut cap = start.max(1);
    loop {
        match f(cap) {
            Err(ricemath_arch_geom::PolygonToolsError::BufferTooSmall { needed, .. })
                if needed > cap =>
            {
                cap = needed;
            }
            other => return other,
        }
    }
}
fn flat<T: Float>(ring: &[[T; 2]]) -> Vec<f64> {
    ring.iter()
        .flat_map(|p| p.iter().map(|c| c.to_f64()))
        .collect()
}
/// Clips a ring to the left of a line: the line start, the line end, then the ring vertices.
fn clip_half_plane<T: Float>(start: [T; 2], end: [T; 2], v: &[T]) -> Result<Vec<f64>, Fault> {
    let v = vertices(v)?;
    let params: &[&[&str]] = &[&["vertices"], &["line_start"], &["line_end"], &["output"]];
    let ring = grown(v.len() + 1, |cap| {
        let mut out = vec![[T::ZERO; 2]; cap];
        let n = ricemath_arch_geom::polygon_clip_half_plane(&v, start, end, &mut out)?;
        out.truncate(n);
        Ok(out)
    })
    .map_err(|e| tools_fault(e, params))?;
    Ok(flat(&ring))
}
/// Clips a ring to a convex ring; the arguments are two counted rings, the subject then the clip.
fn clip_convex<T: Float>(v: &[T]) -> Result<Vec<f64>, Fault> {
    let r = rings(v)?;
    let (Some(subject), Some(clip), 2) = (r.first(), r.get(1), r.len()) else {
        return Err(Fault::BadCall("need a subject ring and a clip ring"));
    };
    let params: &[&[&str]] = &[
        &["vertices"],
        &["clip"],
        &["output"],
        &["scratch_a"],
        &["scratch_b"],
    ];
    let ring = grown(subject.len() + clip.len(), |cap| {
        let mut out = vec![[T::ZERO; 2]; cap];
        let mut a = vec![[T::ZERO; 2]; cap];
        let mut b = vec![[T::ZERO; 2]; cap];
        let n = ricemath_arch_geom::polygon_clip_convex(subject, clip, &mut out, &mut a, &mut b)?;
        out.truncate(n);
        Ok(out)
    })
    .map_err(|e| tools_fault(e, params))?;
    Ok(flat(&ring))
}
/// Offsets a ring: the distance, the miter limit, then the ring vertices.
fn offset_ring<T: Float>(distance: T, miter_limit: T, v: &[T]) -> Result<Vec<f64>, Fault> {
    use ricemath_arch_geom::PolygonOffsetError as P;
    let v = vertices(v)?;
    let params: &[&[&str]] = &[&["vertices"], &["distance"], &["miter_limit"], &["output"]];
    let mut cap = v.len().saturating_mul(2).max(1);
    loop {
        let mut out = vec![[T::ZERO; 2]; cap];
        match ricemath_arch_geom::polygon_offset(&v, distance, miter_limit, &mut out) {
            Ok(n) => return Ok(flat(out.get(..n).unwrap_or(&[]))),
            Err(P::BufferTooSmall { needed }) if needed > cap => cap = needed,
            Err(P::Geometry(e)) => return Err(core_fault(&e, params)),
            Err(e) => {
                let reason = if matches!(e, P::Vanished) {
                    "the offset polygon vanished"
                } else {
                    "the offset polygon crosses itself or splits"
                };
                return Err(core_fault(
                    &ricemath_arch_geom::Error::InvalidInput {
                        name: "distance",
                        reason,
                    },
                    params,
                ));
            }
        }
    }
}
/// Triangulates a ring; gives vertex index triples.
fn triangulate_ring<T: Float>(v: &[T]) -> Result<Vec<f64>, Fault> {
    let v = vertices(v)?;
    let params: &[&[&str]] = &[&["vertices"], &["output"], &["scratch"]];
    let mut out = vec![[0_usize; 3]; v.len().max(3) - 2];
    let mut scratch = vec![0_usize; v.len().max(3)];
    let n = ricemath_arch_geom::polygon_triangulate(&v, &mut out, &mut scratch)
        .map_err(|e| tools_fault(e, params))?;
    Ok(out
        .iter()
        .take(n)
        .flatten()
        .map(|&i| u32::try_from(i).map_or(f64::NAN, f64::from))
        .collect())
}
/// Rafter groups as `kind, count, length` triples; kind is 0 common, 1 hip, 2 jack.
fn hip_framing<T: Float>(length: T, width: T, pitch: T, spacing: T) -> Result<Vec<f64>, Fault> {
    let blank = framing::RafterGroup {
        kind: framing::RafterKind::Common,
        count: 0,
        length: T::ZERO,
    };
    let mut buffer = [blank; 1024];
    let n = match framing::hip_roof_framing(length, width, pitch, spacing, &mut buffer) {
        Err(ricemath_arch_geom::Error::BufferTooSmall { .. }) => {
            return Err(core_fault(
                &ricemath_arch_geom::Error::InvalidInput {
                    name: "spacing",
                    reason: "too small: over 1024 groups are needed",
                },
                &[&[], &[], &[], &["spacing"]],
            ));
        }
        other => other
            .map_err(|e| core_fault(&e, &[&["length"], &["width"], &["pitch"], &["spacing"]]))?,
    };
    let mut out = Vec::with_capacity(n * 3);
    for g in buffer.iter().take(n) {
        let kind = match g.kind {
            framing::RafterKind::Common => 0.0,
            framing::RafterKind::Hip => 1.0,
            _ => 2.0,
        };
        out.extend([kind, f64::from(g.count), g.length.to_f64()]);
    }
    Ok(out)
}
/// Shaded cell areas of a window grid, row-major, followed by their sum.
fn grid_shade_cells<T: Float>(
    overhang: shade::FiniteOverhang<T>,
    fin_projection: T,
    dims: [T; 4],
    counts: [f64; 2],
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<Vec<f64>, Fault> {
    let columns = count(counts[0])?;
    let rows = count(counts[1])?;
    let len = columns
        .checked_mul(rows)
        .filter(|n| *n < MAX_VALUES)
        .ok_or(Fault::BadCall("grid too large"))?;
    let grid = shade_window::WindowGrid {
        window_width: dims[0],
        window_height: dims[1],
        spacing_x: dims[2],
        spacing_y: dims[3],
        columns: u32::try_from(columns).map_err(|_| Fault::BadCall("invalid count"))?,
        rows: u32::try_from(rows).map_err(|_| Fault::BadCall("invalid count"))?,
    };
    let mut cells = vec![T::ZERO; len];
    let sum = shade_window::window_grid_shade(
        &overhang,
        fin_projection,
        &grid,
        vertical_angle,
        horizontal_angle,
        &mut cells,
    )
    .map_err(|e| {
        core_fault(
            &e,
            &[
                &["projection", "gap", "left", "right"],
                &[],
                &[],
                &[],
                &["fin_projection"],
                &["window_width"],
                &["window_height"],
                &["spacing_x"],
                &["spacing_y"],
                &["columns"],
                &["rows"],
                &["vertical_angle"],
                &["horizontal_angle"],
            ],
        )
    })?;
    let mut out: Vec<f64> = cells.iter().map(|v| v.to_f64()).collect();
    out.push(sum.to_f64());
    Ok(out)
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[rustfmt::skip]
    macro_rules! parity {
        ($test:ident, $id:literal, [$($data:expr),*], $pat:pat, $body:expr) => {
            #[test]
            fn $test() {
            fn expected<T: Float>(v: &[T]) -> Result<Vec<f64>, Fault> {
                match v { $pat if !v.is_empty() => $body, _ => Err(Fault::BadCall("test input")) }
            }
            let args = [$($data),*];
            let mut out = Vec::new();
            call::<f64>($id, &args, &mut out).unwrap();
            let wide = expected::<f64>(&args).unwrap();
            assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), wide.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
            let narrow: Vec<f32> = args.into_iter().map(f32::from_f64).collect();
            call::<f32>($id, &args, &mut out).unwrap();
            let narrow = expected(&narrow).unwrap();
            assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), narrow.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
            }
        };
    }
    parity!(pitch_angle, 0, [1.1, 2.3], [rise, run], { let r = pitch::pitch_angle(*rise, *run).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(pitch_from_angle, 1, [0.4], [angle], { let r = pitch::pitch_from_angle(*angle).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(slope_factor, 2, [0.3], [pitch], { let r = pitch::slope_factor(*pitch).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(rafter_length, 3, [2.3, 0.4], [run, pitch], { let r = pitch::rafter_length(*run, *pitch).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(hip_valley, 4, [2.3, 0.4, 0.6], [rise, pitch_a, pitch_b], { let r = roof::hip_valley(*rise, *pitch_a, *pitch_b).unwrap(); Ok(vec![ r.plan_length.to_f64(), r.length.to_f64(), r.pitch.to_f64(), r.plan_angle.to_f64(), r.dihedral.to_f64(), ]) });
    parity!(roof_surface_area, 5, [2.3, 0.4], [plan_area, pitch], { let r = roof::roof_surface_area(*plan_area, *pitch).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(gable_end_area, 6, [2.3, 0.4], [span, pitch], { let r = roof::gable_end_area(*span, *pitch).unwrap(); Ok(vec![r.to_f64()]) });
    parity!( prismoidal_volume, 7, [2.3, 3.7, 4.1, 5.2], [a1, am, a2, length], { let r = volume::prismoidal_volume(*a1, *am, *a2, *length).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( average_end_area_volume, 8, [2.3, 4.1, 5.2], [a1, a2, length], { let r = volume::average_end_area_volume(*a1, *a2, *length).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!(frustum_volume, 9, [2.3, 4.1, 5.2], [a1, a2, height], { let r = volume::frustum_volume(*a1, *a2, *height).unwrap(); Ok(vec![r.to_f64()]) });
    parity!( cone_frustum_volume, 10, [2.3, 4.1, 5.2], [r1, r2, height], { let r = volume::cone_frustum_volume(*r1, *r2, *height).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!(spherical_cap_volume, 11, [2.3, 1.1], [radius, height], { let r = volume::spherical_cap_volume(*radius, *height).unwrap(); Ok(vec![r.to_f64()]) });
    parity!(arc_from_chord_rise, 12, [2.3, 0.4], [chord, rise], { let r = arc::arc_from_chord_rise(*chord, *rise).unwrap(); Ok(vec![ r.radius.to_f64(), r.angle.to_f64(), r.chord.to_f64(), r.rise.to_f64(), r.arc_length.to_f64(), r.area.to_f64(), ]) });
    parity!(arc_from_radius_angle, 13, [2.3, 0.4], [radius, angle], { let r = arc::arc_from_radius_angle(*radius, *angle).unwrap(); Ok(vec![ r.radius.to_f64(), r.angle.to_f64(), r.chord.to_f64(), r.rise.to_f64(), r.arc_length.to_f64(), r.area.to_f64(), ]) });
    parity!( stair_layout, 14, [3.1, 0.7, 0.8], [total_rise, max_riser, tread], { let r = stair::stair_layout(*total_rise, *max_riser, *tread).unwrap(); Ok(vec![ f64::from(r.risers), r.riser.to_f64(), f64::from(r.treads), r.total_run.to_f64(), r.angle.to_f64(), r.nosing_line.to_f64(), r.step_sum.to_f64(), ]) } );
    parity!( stair_check, 15, [0.7, 0.8, 0.1, 1.1, 0.2, 1.2, 0.3, 2.3], [ riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max ], { let r = stair::stair_check( *riser, *tread, &stair::StairLimits { riser_min: *riser_min, riser_max: *riser_max, tread_min: *tread_min, tread_max: *tread_max, step_sum_min: *step_sum_min, step_sum_max: *step_sum_max, }, ) .unwrap(); Ok(vec![ flag(r.riser_ok), flag(r.tread_ok), flag(r.step_sum_ok), ]) } );
    parity!( ramp_layout, 16, [3.1, 0.3, 0.7, 0.8], [total_rise, max_slope, max_run_rise, landing], { let r = ramp::ramp_layout(*total_rise, *max_slope, *max_run_rise, *landing).unwrap(); Ok(vec![ f64::from(r.runs), r.run_rise.to_f64(), r.run_length.to_f64(), r.slope_length.to_f64(), r.total_length.to_f64(), r.angle.to_f64(), ]) } );
    parity!( ramp_check, 17, [0.7, 3.1, 0.4, 1.2], [rise, run, max_slope, max_run_rise], { let r = ramp::ramp_check(*rise, *run, *max_slope, *max_run_rise).unwrap(); Ok(vec![flag(r.slope_ok), flag(r.rise_ok)]) } );
    parity!(polygon_props, 18, [0., 0., 3.1, 0., 0., 2.3], v, { let v = vertices(v)?; let r = polygon::polygon_props(&v).unwrap(); Ok(vec![ r.area.to_f64(), r.signed_area.to_f64(), r.perimeter.to_f64(), r.cx.to_f64(), r.cy.to_f64(), ]) });
    parity!( polygon_volume_under_plane, 19, [2.1, 0.2, 0.3, 0., 0., 3.1, 0., 0., 2.3], [z0, gx, gy, v @ ..], { let v = vertices(v)?; let r = polygon::polygon_volume_under_plane(&v, *z0, *gx, *gy).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( shadow_angles, 20, [0.4, 0.3, 0.2], [altitude, azimuth, wall_azimuth], { let r = shade::shadow_angles(*altitude, *azimuth, *wall_azimuth).unwrap(); Ok(vec![ r.horizontal.to_f64(), r.vertical.to_f64(), flag(r.facing), ]) } );
    parity!( overhang_shade, 21, [1.1, 0.2, 2.3, 0.4], [projection, gap, height, vertical_angle], { let r = shade::overhang_shade(*projection, *gap, *height, *vertical_angle).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( overhang_projection, 22, [0.2, 2.3, 0.4, 0.5], [gap, height, vertical_angle, fraction], { let r = shade::overhang_projection(*gap, *height, *vertical_angle, *fraction).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( fin_shade, 23, [1.1, 0.2, 2.3, 0.4], [projection, gap, width, horizontal_angle], { let r = shade::fin_shade(*projection, *gap, *width, *horizontal_angle).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( polygon_with_holes_props, 24, [ 3., 0., 0., 3.1, 0., 0., 2.3, 3., 0.1, 0.1, 0.2, 0.1, 0.1, 0.2 ], v, { let r = rings(v)?; let (outer, holes) = r .split_first() .ok_or(Fault::BadCall("missing outer ring"))?; let holes: Vec<_> = holes.iter().map(Vec::as_slice).collect(); let r = polygon::polygon_with_holes_props(outer, &holes).unwrap(); Ok(vec![ r.area.to_f64(), r.signed_area.to_f64(), r.perimeter.to_f64(), r.cx.to_f64(), r.cy.to_f64(), ]) } );
    parity!( curved_ramp_slopes, 25, [1.1, 0.7, 3.1, 0.8], [rise, turn, centre_radius, width], { let r = ramp::curved_ramp_slopes(*rise, *turn, *centre_radius, *width).unwrap(); Ok(vec![ r.inner.to_f64(), r.centre.to_f64(), r.outer.to_f64(), r.centre_length.to_f64(), ]) } );
    parity!(resultant_slope, 26, [0.3, 0.4], [running, cross], { let r = ramp::resultant_slope(*running, *cross).unwrap(); Ok(vec![r.to_f64()]) });
    parity!( hip_valley_at_corner, 27, [2.3, 0.4, 0.6, 1.1], [rise, pitch_a, pitch_b, corner], { let r = roof::hip_valley_at_corner(*rise, *pitch_a, *pitch_b, *corner).unwrap(); Ok(vec![ r.plan_length.to_f64(), r.length.to_f64(), r.pitch.to_f64(), r.plan_angle.to_f64(), r.dihedral.to_f64(), ]) } );
    parity!( finite_overhang_shade, 28, [1.1, 0.2, 0.3, 0.4, 2.3, 3.1, 0.4, 0.3], [ projection, gap, left, right, width, height, vertical_angle, horizontal_angle ], { let r = shade::finite_overhang_shade( &shade::FiniteOverhang { projection: *projection, gap: *gap, left: *left, right: *right, }, *width, *height, *vertical_angle, *horizontal_angle, ) .unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( spiral_stair_layout, 29, [3.1, 0.7, 4.1, 2.3], [total_rise, max_riser, turn, walkline_radius], { let r = stair::spiral_stair_layout(*total_rise, *max_riser, *turn, *walkline_radius) .unwrap(); Ok(vec![ f64::from(r.risers), r.riser.to_f64(), f64::from(r.treads), r.tread_angle.to_f64(), r.walkline_tread.to_f64(), r.walkline_angle.to_f64(), r.rise_per_turn.to_f64(), ]) } );
    parity!( grid_volume, 30, [2., 1.1, 2.3, 0.4, 1.2, 2.3, 3.4, 4.5], [columns, dx, dy, datum, h @ ..], { let r = volume::grid_volume(h, count(columns.to_f64())?, *dx, *dy, *datum).unwrap(); Ok(vec![r.to_f64()]) } );
    parity!( truncated_prism_volume, 31, [0., 0., 3.1, 0., 0., 2.3, 1.1, 2.3, 3.4], [x1, y1, x2, y2, x3, y3, h1, h2, h3], { let r = volume::truncated_prism_volume( &[[*x1, *y1], [*x2, *y2], [*x3, *y3]], [*h1, *h2, *h3], ) .unwrap(); Ok(vec![r.to_f64()]) } );
    // Given the worked examples, when the numbered calls run, then values and bits match core.
    #[test]
    fn whole_task_calls() {
        let mut out = Vec::new();
        let args = [2800.0, 175.0, 280.0, 150.0, 190.0, 250.0, 320.0, 590.0, 650.0, 2500.0, 2000.0];
        call::<f64>(45, &args, &mut out).unwrap();
        let lim: stair::StairLimits<f64> = stair::StairLimits { riser_min: 150.0, riser_max: 190.0, tread_min: 250.0, tread_max: 320.0, step_sum_min: 590.0, step_sum_max: 650.0 };
        let d = whole_task::stair_design(2800.0, 175.0, 280.0, &lim, 2500.0, 2000.0).unwrap();
        assert_eq!(out.len(), 12);
        assert_eq!(out[4].to_bits(), d.layout.angle.to_bits());
        assert_eq!(out[10].to_bits(), d.opening_start.unwrap().to_bits());
        assert_eq!((out[0], out[11]), (16.0, 1.0));
        call::<f64>(46, &[1.0, 12.0, 8.0, 0.75, 0.5], &mut out).unwrap();
        let r = whole_task::roof_areas::<f64>(whole_task::RoofKind::Hip, 12.0, 8.0, 0.75, 0.5).unwrap();
        assert_eq!(out[5].to_bits(), r.hip_length.to_bits());
        assert_eq!(out[1].to_bits(), r.roof_area.to_bits());
        // An invalid kind and a NaN input give the code of the argument and its name.
        STATE.with_borrow_mut(|s| { s.args = vec![2.0, 10.0, 8.0, 0.5, 0.5]; s.out = vec![]; s.valid = true; });
        assert_eq!(run::<f64>(46), 257);
        STATE.with_borrow(|s| assert_eq!(s.detail.field.iter().take(4).map(|b| b.to_ne_bytes()[0]).collect::<Vec<_>>(), b"kind"));
        let mut bad = args;
        bad[9] = f64::NAN;
        STATE.with_borrow_mut(|s| { s.args = bad.to_vec(); s.out = vec![]; s.valid = true; });
        assert_eq!(run::<f64>(45) & 255, 1);
        assert_eq!(run::<f64>(45) >> 8, 5);
    }
    #[test]
    fn bad_call_clears_output() {
        let mut out = vec![42.0];
        assert!(call::<f64>(999, &[], &mut out).is_err());
        assert_eq!(out.len(), 0);
        assert!(call::<f32>(0, &[1.0], &mut out).is_err());
        assert_eq!(out.len(), 0);
        assert_eq!(run::<f64>(999), 100);
        assert_eq!(rm_archgeom_wasm_result_len(), 0);
    }
    #[test]
    fn c_exports_and_appended_names() {
        let header = include_str!("../../capi/include/ricemath_archgeom.h");
        // Each published numbered call retains both corresponding C exports. C can also
        // expose buffer APIs without changing the published numbered-call protocol.
        for name in FUNCTION_NAMES {
            let name = name.to_str().unwrap();
            for suffix in ["", "_f32"] {
                let declaration = format!("int32_t rm_archgeom_{name}{suffix}(");
                assert!(header.contains(&declaration), "missing {declaration}");
            }
        }
        assert_eq!(rm_archgeom_wasm_function_count(), 47);
    }
    // Given invalid geometry in each module, both precisions return C codes and core fields.
    #[test]
    #[rustfmt::skip]
    fn core_errors_have_c_details() {
        for (id, args, code, field) in [
            (0, vec![1.0, -1.0], 513, "run"),
            (4, vec![1.0, 0.5, -1.0], 769, "pitch_b"),
            (7, vec![1.0, 1.0, 1.0, -1.0], 1025, "length"),
            (12, vec![1.0, -1.0], 513, "rise"),
            (15, vec![1.0, 1.0, -1.0, 1.0, 0.0, 1.0, 0.0, 1.0], 769, "riser_min"),
            (16, vec![1.0, 0.5, -1.0, 1.0], 769, "max_run_rise"),
            (18, vec![f64::NAN, 0.0, 1.0, 0.0, 0.0, 1.0], 257, "vertices"),
            (21, vec![1.0, 0.0, -1.0, 0.5], 769, "height"),
        ] {
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![42.0]; s.valid = true; });
            assert_eq!(run::<f64>(id), code);
            assert_eq!(run::<f32>(id), code);
            STATE.with_borrow(|s| {
                assert_eq!(s.detail.code, code);
                assert_eq!(s.detail.set, 0);
                let bytes: Vec<_> = s.detail.field.iter().take_while(|&&b| b != 0).map(|b| b.to_ne_bytes()[0]).collect();
                assert_eq!(bytes, field.as_bytes());
                assert_ne!(s.detail.reason.first(), Some(&0));
                assert_eq!(s.out.len(), 0);
            });
        }
    }
    // Given malformed lists and reused buffers, calls reject framing and reset their state.
    #[test]
    #[rustfmt::skip]
    fn framing_and_buffer_lifecycle() {
        let mut out = vec![42.0];
        for (id, args) in [(0, vec![]), (0, vec![1., 2., 3.]), (18, vec![0.]), (24, vec![3., 0., 0.]), (24, vec![2.000_000_01, 0., 0., 1., 1.]), (30, vec![2.000_000_01, 1., 1., 0.])] {
            assert!(matches!(call::<f32>(id, &args, &mut out), Err(Fault::BadCall(_))));
            assert_eq!(out.len(), 0);
        }
        assert_eq!(rm_archgeom_wasm_args(16_777_217), 0);
        assert_eq!(rm_archgeom_wasm_call(18), 100);
        rm_archgeom_wasm_args(2);
        STATE.with_borrow_mut(|s| { assert_eq!(s.args, [0., 0.]); s.args.copy_from_slice(&[1.1, 2.3]); });
        assert_eq!(rm_archgeom_wasm_call(0), 0);
        assert_eq!(rm_archgeom_wasm_result_len(), 1);
        assert_eq!(rm_archgeom_wasm_call_f32(0), 0);
        STATE.with_borrow(|s| assert_eq!(s.detail, empty_detail()));
        assert_eq!(rm_archgeom_wasm_call(999), 100);
        assert_eq!(rm_archgeom_wasm_result_len(), 0);
        assert_eq!(rm_archgeom_wasm_call(0), 0);
        rm_archgeom_wasm_args(0);
        assert_eq!(rm_archgeom_wasm_call(0), 100);
        assert_eq!(rm_archgeom_wasm_function_name(999), 0);
        let large = vec![0.; MAX_VALUES + 1];
        assert!(matches!(call::<f64>(18, &large, &mut out), Err(Fault::BadCall(_))));
    }
}
#[derive(Debug)]
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: capi::RmArchgeomErrorDetail,
    valid: bool,
}
#[rustfmt::skip]
fn empty_detail() -> capi::RmArchgeomErrorDetail { capi::RmArchgeomErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128], } }
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: empty_detail(), valid: true });
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from((ptr as usize) & 0xffff_ffff).unwrap_or(0)
}
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| { s.out.clear();
    let result = if s.valid { call::<T>(function, &s.args, &mut s.out) } else { Err(Fault::BadCall("too many arguments")) };
    s.detail = match result { Ok(()) => empty_detail(), Err(Fault::Core(fault)) => fault.detail(), Err(Fault::BadCall(reason)) => { let mut d = empty_detail();
    d.code = RM_ARCHGEOM_WASM_BAD_CALL;
    for (dst, byte) in d.reason.iter_mut().zip(reason.bytes()) { *dst = core::ffi::c_char::from_ne_bytes([byte]);
    } d } };
    s.detail.code })
}
/// Allocates count f64 slots; returns their address, or zero for an excessive count.
// SAFETY: exports only expose addresses of owned storage; host access follows the ABI lifetime.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_archgeom_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| { s.out.clear();
    s.detail = empty_detail();
    s.args.clear();
    s.valid = usize::try_from(count).is_ok_and(|n| n <= MAX_VALUES);
    if !s.valid { s.detail.code = RM_ARCHGEOM_WASM_BAD_CALL;
    return 0;
    } s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
    address(s.args.as_ptr()) })
}
#[rustfmt::skip]
macro_rules! exports {
    ($( $name:ident ($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr; )*) => {$(
        #[doc = $doc]
        // SAFETY: exported functions only return owned storage addresses or compute safe calls.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )*};
}
exports! {
    rm_archgeom_wasm_call_ratio(function: u32) -> i32, "Calls a numbered ratio form with exact input slots.", number::run(function);
    rm_archgeom_wasm_call(function: u32) -> i32, "Calls a numbered function in f64.", run::<f64>(function);
    rm_archgeom_wasm_call_f32(function: u32) -> i32, "Calls a numbered function with floating inputs rounded to f32.", run::<f32>(function);
    rm_archgeom_wasm_call_u(function: u32) -> i32, "Calls the uncertainty form of a numbered function in f64; the arguments are value and `std_dev` pairs.", uncertain::run(function, false);
    rm_archgeom_wasm_call_u_f32(function: u32) -> i32, "Calls the uncertainty form with f32 inputs; the arguments are value and `std_dev` pairs.", uncertain::run(function, true);
    rm_archgeom_wasm_result_ptr() -> u32, "Returns the current result list address.", STATE.with_borrow(|s| address(s.out.as_ptr()));
    rm_archgeom_wasm_result_len() -> u32, "Returns the current result slot count.", STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0));
    rm_archgeom_wasm_error_ptr() -> u32, "Returns the current 208-byte C detail record address.", STATE.with_borrow(|s| address(&raw const s.detail));
    rm_archgeom_wasm_function_count() -> u32, "Returns the number of numbered functions.", u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0);
    rm_archgeom_wasm_function_name(function: u32) -> u32, "Returns a static C name, or zero for an unknown number.", FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |n| address(n.as_ptr()));
    rm_archgeom_wasm_status_name(status: i32) -> u32, "Returns a static C status name.", if status == RM_ARCHGEOM_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_archgeom_error_kind_name(status)) };
    rm_archgeom_wasm_version() -> u32, "Returns the static C core version string.", address(capi::rm_archgeom_version());
}
