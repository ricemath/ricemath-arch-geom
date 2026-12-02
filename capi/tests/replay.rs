//! C fixture replay and concurrent calls preserve core bits and caller-owned details.
#![cfg(test)]
use core::ptr;
use ricemath_arch_geom::{Error, Float, arc, pitch, polygon, ramp, roof, shade, stair, volume};
use ricemath_arch_geom_capi as c;

const F64: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
trait Bits {
    fn bits(&self) -> Vec<u64>;
}
trait Marker {
    fn marker() -> Self;
}
macro_rules! scalar {
    ($t:ty, $v:ident, $bits:expr, $marker:expr) => {
        impl Bits for $t {
            fn bits(&self) -> Vec<u64> {
                let $v = *self;
                vec![$bits]
            }
        }
        impl Marker for $t {
            fn marker() -> Self {
                $marker
            }
        }
    };
}
scalar!(f64, v, v.to_bits(), 7.0);
scalar!(f32, v, u64::from(v.to_bits()), 7.0);
scalar!(u32, v, u64::from(v), 7);
scalar!(i32, v, u64::try_from(v).unwrap(), 7);
scalar!(bool, v, u64::from(v), true);
macro_rules! record {
    ($ty:ty, [$($field:ident),*] $(, $method:ident)?) => {
        impl Bits for $ty {
            fn bits(&self) -> Vec<u64> {
                [$(self.$field.bits(),)* $(self.$method().bits(),)?].concat()
            }
        }
    };
}
macro_rules! pair {
    ($core:ty, $c:ty, [$($field:ident),*]) => {
        record!($core, [$($field),*]);
        record!($c, [$($field),*]);
        impl Marker for $c {
            fn marker() -> Self { Self { $($field: Marker::marker(),)* } }
        }
    };
}
macro_rules! records {
    ($t:ty) => {
        pair!(
            roof::HipValley<$t>,
            c::RmArchgeomHipValleyResult<$t>,
            [plan_length, length, pitch, plan_angle, dihedral]
        );
        pair!(
            arc::ArcSegment<$t>,
            c::RmArchgeomArcSegment<$t>,
            [radius, angle, chord, rise, arc_length, area]
        );
        pair!(
            stair::StairLayout<$t>,
            c::RmArchgeomStairLayoutResult<$t>,
            [
                risers,
                riser,
                treads,
                total_run,
                angle,
                nosing_line,
                step_sum
            ]
        );
        pair!(
            ramp::RampLayout<$t>,
            c::RmArchgeomRampLayoutResult<$t>,
            [
                runs,
                run_rise,
                run_length,
                slope_length,
                total_length,
                angle
            ]
        );
        pair!(
            polygon::PolygonProps<$t>,
            c::RmArchgeomPolygonPropsResult<$t>,
            [area, signed_area, perimeter, cx, cy]
        );
        pair!(
            shade::ShadowAngles<$t>,
            c::RmArchgeomShadowAnglesResult<$t>,
            [horizontal, vertical, facing]
        );
    };
}
records!(f64);
records!(f32);
record!(stair::StairCheck, [riser_ok, tread_ok, step_sum_ok], all_ok);
record!(ramp::RampCheck, [slope_ok, rise_ok], all_ok);
macro_rules! checks {
    ($ty:ty, [$($field:ident),*]) => {
        record!($ty, [$($field),*]);
        impl Marker for $ty {
            fn marker() -> Self { Self { $($field: 7,)* } }
        }
    };
}
checks!(
    c::RmArchgeomStairCheckResult,
    [riser_ok, tread_ok, step_sum_ok, all_ok]
);
checks!(c::RmArchgeomRampCheckResult, [slope_ok, rise_ok, all_ok]);
fn detail(marker: bool) -> c::RmArchgeomErrorDetail {
    c::RmArchgeomErrorDetail {
        code: if marker { -1 } else { 0 },
        set: if marker { 31 } else { 0 },
        expected: if marker { 7 } else { 0 },
        found: if marker { 7 } else { 0 },
        index: if marker { 7 } else { 0 },
        expected_value: if marker { 7.0 } else { 0.0 },
        found_value: if marker { 7.0 } else { 0.0 },
        field: [i8::from(marker); 32],
        reason: [i8::from(marker); 128],
    }
}
#[derive(Debug, PartialEq)]
struct Call {
    code: i32,
    bits: Vec<u64>,
    detail: c::RmArchgeomErrorDetail,
}
#[derive(Debug)]
struct Evaluation {
    call: Call,
    valid: bool,
    kind: usize,
}
fn evaluate<C: Bits, O: Bits + Marker>(
    core: Result<C, Error>,
    positions: &[(&str, usize)],
    error: &str,
    mut invoke: impl FnMut(&mut O, *mut c::RmArchgeomErrorDetail) -> i32,
) -> Evaluation {
    let mut out = O::marker();
    let marker = out.bits();
    let mut d = detail(true);
    let code = invoke(&mut out, &mut d);
    let bits = out.bits();
    let (expected, expected_bits, expected_detail, kind) = match core {
        Ok(v) => (0, v.bits(), detail(false), 0),
        Err(e) => {
            let (expected, kind) = match e {
                Error::InvalidInput { name, .. } => {
                    let p = positions
                        .iter()
                        .find(|(n, _)| *n == name)
                        .unwrap_or_else(|| panic!("missing error position for {name}"));
                    (1 + 256 * (i32::try_from(p.1).unwrap() + 1), 1)
                }
                Error::NotFinite => (2, 2),
                _ => panic!("unknown core error {e:?}"),
            };
            let mut params = vec![Vec::new(); positions.iter().map(|p| p.1).max().unwrap_or(0) + 1];
            for &(name, p) in positions {
                params[p].push(name);
            }
            let params: Vec<&[&str]> = params.iter().map(Vec::as_slice).collect();
            let expected_detail = c::fault_of(&e, &params).detail();
            let mut fresh = O::marker();
            let null_code = invoke(&mut fresh, ptr::null_mut());
            return Evaluation {
                valid: error != "-"
                    && code == expected
                    && bits == marker
                    && d == expected_detail
                    && null_code == expected
                    && fresh.bits() == marker,
                call: Call {
                    code,
                    bits,
                    detail: d,
                },
                kind,
            };
        }
    };
    Evaluation {
        valid: error == "-" && code == expected && bits == expected_bits && d == expected_detail,
        call: Call {
            code,
            bits,
            detail: d,
        },
        kind,
    }
}

// Each entry supplies the core path and both C names once; positions are C argument positions.
macro_rules! table {
    ($call:ident, $t:ty, $a:ident, $v:ident, $flat:ident, $lim:ident) => {
        $call!(
            pitch::pitch_angle,
            rm_archgeom_pitch_angle,
            rm_archgeom_pitch_angle_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("rise", 0), ("run", 1)]
        );
        $call!(
            pitch::pitch_from_angle,
            rm_archgeom_pitch_from_angle,
            rm_archgeom_pitch_from_angle_f32,
            [$a[0]],
            [$a[0]],
            &[("angle", 0)]
        );
        $call!(
            pitch::slope_factor,
            rm_archgeom_slope_factor,
            rm_archgeom_slope_factor_f32,
            [$a[0]],
            [$a[0]],
            &[("pitch", 0)]
        );
        $call!(
            pitch::rafter_length,
            rm_archgeom_rafter_length,
            rm_archgeom_rafter_length_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("run", 0), ("pitch", 1)]
        );
        $call!(
            roof::hip_valley,
            rm_archgeom_hip_valley,
            rm_archgeom_hip_valley_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("rise", 0), ("pitch_a", 1), ("pitch_b", 2)]
        );
        $call!(
            roof::roof_surface_area,
            rm_archgeom_roof_surface_area,
            rm_archgeom_roof_surface_area_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("plan_area", 0), ("pitch", 1)]
        );
        $call!(
            roof::gable_end_area,
            rm_archgeom_gable_end_area,
            rm_archgeom_gable_end_area_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("span", 0), ("pitch", 1)]
        );
        $call!(
            volume::prismoidal_volume,
            rm_archgeom_prismoidal_volume,
            rm_archgeom_prismoidal_volume_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[("a1", 0), ("am", 1), ("a2", 2), ("length", 3)]
        );
        $call!(
            volume::average_end_area_volume,
            rm_archgeom_average_end_area_volume,
            rm_archgeom_average_end_area_volume_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("a1", 0), ("a2", 1), ("length", 2)]
        );
        $call!(
            volume::frustum_volume,
            rm_archgeom_frustum_volume,
            rm_archgeom_frustum_volume_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("a1", 0), ("a2", 1), ("height", 2)]
        );
        $call!(
            volume::cone_frustum_volume,
            rm_archgeom_cone_frustum_volume,
            rm_archgeom_cone_frustum_volume_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("r1", 0), ("r2", 1), ("height", 2)]
        );
        $call!(
            volume::spherical_cap_volume,
            rm_archgeom_spherical_cap_volume,
            rm_archgeom_spherical_cap_volume_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("radius", 0), ("height", 1)]
        );
        $call!(
            arc::arc_from_chord_rise,
            rm_archgeom_arc_from_chord_rise,
            rm_archgeom_arc_from_chord_rise_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("chord", 0), ("rise", 1)]
        );
        $call!(
            arc::arc_from_radius_angle,
            rm_archgeom_arc_from_radius_angle,
            rm_archgeom_arc_from_radius_angle_f32,
            [$a[0], $a[1]],
            [$a[0], $a[1]],
            &[("radius", 0), ("angle", 1)]
        );
        $call!(
            stair::stair_layout,
            rm_archgeom_stair_layout,
            rm_archgeom_stair_layout_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("total_rise", 0), ("max_riser", 1), ("tread", 2)]
        );
        $call!(
            stair::stair_check,
            rm_archgeom_stair_check,
            rm_archgeom_stair_check_f32,
            [
                $a[0],
                $a[1],
                &stair::StairLimits {
                    riser_min: $a[2],
                    riser_max: $a[3],
                    tread_min: $a[4],
                    tread_max: $a[5],
                    step_sum_min: $a[6],
                    step_sum_max: $a[7]
                }
            ],
            [$a[0], $a[1], &$lim],
            &[
                ("riser", 0),
                ("tread", 1),
                ("riser_min", 2),
                ("riser_max", 2),
                ("tread_min", 2),
                ("tread_max", 2),
                ("step_sum_min", 2),
                ("step_sum_max", 2)
            ]
        );
        $call!(
            ramp::ramp_layout,
            rm_archgeom_ramp_layout,
            rm_archgeom_ramp_layout_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[
                ("total_rise", 0),
                ("max_slope", 1),
                ("max_run_rise", 2),
                ("landing", 3)
            ]
        );
        $call!(
            ramp::ramp_check,
            rm_archgeom_ramp_check,
            rm_archgeom_ramp_check_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[
                ("rise", 0),
                ("run", 1),
                ("max_slope", 2),
                ("max_run_rise", 3)
            ]
        );
        $call!(
            polygon::polygon_props,
            rm_archgeom_polygon_props,
            rm_archgeom_polygon_props_f32,
            [&$v],
            [$flat.as_ptr(), $v.len()],
            &[("vertices", 0)]
        );
        $call!(
            polygon::polygon_volume_under_plane,
            rm_archgeom_polygon_volume_under_plane,
            rm_archgeom_polygon_volume_under_plane_f32,
            [&$v, $a[0], $a[1], $a[2]],
            [$flat.as_ptr(), $v.len(), $a[0], $a[1], $a[2]],
            &[("vertices", 0), ("z0", 2), ("gx", 3), ("gy", 4)]
        );
        $call!(
            shade::shadow_angles,
            rm_archgeom_shadow_angles,
            rm_archgeom_shadow_angles_f32,
            [$a[0], $a[1], $a[2]],
            [$a[0], $a[1], $a[2]],
            &[("altitude", 0), ("azimuth", 1), ("wall_azimuth", 2)]
        );
        $call!(
            shade::overhang_shade,
            rm_archgeom_overhang_shade,
            rm_archgeom_overhang_shade_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[
                ("projection", 0),
                ("gap", 1),
                ("height", 2),
                ("vertical_angle", 3)
            ]
        );
        $call!(
            shade::overhang_projection,
            rm_archgeom_overhang_projection,
            rm_archgeom_overhang_projection_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[
                ("gap", 0),
                ("height", 1),
                ("vertical_angle", 2),
                ("fraction", 3)
            ]
        );
        $call!(
            shade::fin_shade,
            rm_archgeom_fin_shade,
            rm_archgeom_fin_shade_f32,
            [$a[0], $a[1], $a[2], $a[3]],
            [$a[0], $a[1], $a[2], $a[3]],
            &[
                ("projection", 0),
                ("gap", 1),
                ("width", 2),
                ("horizontal_angle", 3)
            ]
        );
    };
}
macro_rules! select {
    (f64, $a:ident, $b:ident) => {
        c::$a
    };
    (f32, $a:ident, $b:ident) => {
        c::$b
    };
}
macro_rules! runner {
    ($run:ident, $t:ident, $d:tt) => {
        fn $run(row: &Row) -> Option<Evaluation> {
            let a: Vec<$t> = row.args.iter().map(|&x| <$t as Float>::from_f64(x)).collect();
            let start = if row.function == "polygon_volume_under_plane" { 3 } else { 0 };
            let v: Vec<[$t; 2]> = a[start..].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
            let flat: Vec<$t> = v.iter().flatten().copied().collect();
            let mut padded = a.clone();
            padded.resize(8.max(a.len()), 0.0);
            let lim = c::RmArchgeomStairLimits {
                riser_min: padded[2], riser_max: padded[3], tread_min: padded[4],
                tread_max: padded[5], step_sum_min: padded[6], step_sum_max: padded[7],
            };
            macro_rules! call {
                ($d module:ident::$d name:ident, $d c64:ident, $d c32:ident,
                 [$d ($d core_arg:expr),*], [$d ($d c_arg:expr),*], $d positions:expr) => {
                    if row.function == stringify!($d name) {
                        return Some(evaluate($d module::$d name($d ($d core_arg),*), $d positions, row.error,
                            |out, detail| {
                                // SAFETY: separate live inputs, output and detail; empty arrays are non-null.
                                unsafe { select!($t, $d c64, $d c32)($d ($d c_arg,)* out, detail) }
                            }));
                    }
                };
            }
            table!(call, $t, a, v, flat, lim);
            None
        }
    };
}
runner!(run_f64, f64, $);
runner!(run_f32, f32, $);
#[derive(Debug)]
struct Row {
    function: &'static str,
    label: &'static str,
    args: Vec<f64>,
    error: &'static str,
    line: usize,
}
fn read(text: &'static str) -> Vec<Row> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, s)| !s.starts_with('#'));
    assert_eq!(
        lines.next().unwrap().1,
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"
    );
    lines
        .map(|(line, s)| {
            let fields: Vec<_> = s.split('\t').collect();
            assert_eq!(fields.len(), 10);
            Row {
                function: fields[0],
                label: fields[2],
                args: fields[3]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse().unwrap())
                    .collect(),
                error: fields[5],
                line: line + 1,
            }
        })
        .collect()
}
#[test]
fn replay() {
    for (file, text, run, expected) in [
        (
            "cases.tsv",
            F64,
            run_f64 as fn(&Row) -> Option<Evaluation>,
            (731, 97, 0),
        ),
        ("cases_f32.tsv", F32, run_f32, (703, 98, 13)),
    ] {
        let mut counts = [0; 3];
        let mut seen = std::collections::BTreeSet::new();
        let mut skipped = 0;
        let mut failures = Vec::new();
        for row in read(text) {
            if let Some(e) = run(&row) {
                counts[e.kind] += 1;
                seen.insert(row.function);
                if !e.valid && failures.len() < 20 {
                    failures.push(format!(
                        "{file}:{} {} {}: {e:?}",
                        row.line, row.function, row.label
                    ));
                }
            } else {
                skipped += 1;
            }
        }
        let rows: usize = counts.iter().sum();
        eprintln!(
            "{file}: {rows} rows, {} errors ({} InvalidInput, {} NotFinite), {skipped} skipped",
            counts[1] + counts[2],
            counts[1],
            counts[2]
        );
        assert_eq!((rows, counts[1], counts[2]), expected);
        assert_eq!(seen.len(), 24);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
#[test]
fn threads() {
    let rows: Vec<_> = read(F32)
        .into_iter()
        .filter(|r| {
            matches!(
                r.function,
                "pitch_angle" | "stair_layout" | "polygon_props" | "arc_from_chord_rise"
            )
        })
        .collect();
    let baseline: Vec<_> = rows.iter().map(|r| run_f32(r).unwrap()).collect();
    let errors = baseline.iter().filter(|e| e.kind != 0).count();
    let nonfinite = baseline.iter().filter(|e| e.kind == 2).count();
    assert_eq!((rows.len(), errors, nonfinite), (218, 22, 3));
    assert!(baseline.iter().all(|e| e.valid));
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let (rows, baseline) = (&rows, &baseline);
            scope.spawn(move || {
                for round in 0..3 {
                    for offset in 0..rows.len() {
                        let i = (offset + thread * rows.len() / 4 + round) % rows.len();
                        let actual = run_f32(&rows[i]).unwrap();
                        assert!(actual.valid, "{} {}", rows[i].function, rows[i].label);
                        assert_eq!(
                            actual.call, baseline[i].call,
                            "{} {}",
                            rows[i].function, rows[i].label
                        );
                    }
                }
            });
        }
    });
}
