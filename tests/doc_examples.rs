//! The Rust code blocks of the documentation pages: one test per block, with the body of the block.

const BASE: &str = "https://github.com/ricemath/ricemath-arch-geom/blob/main/";

#[test]
fn readme_compute_roof_pitch_angle_and_rafter_length() {
    use ricemath_arch_geom::{pitch_angle, rafter_length};

    // Rise 6 over run 12: the pitch (rise / run) is 0.5.
    let angle = pitch_angle(6.0_f64, 12.0).unwrap();
    let degrees = angle.to_degrees();
    assert!((degrees - 26.565_051_177_077_99).abs() < 1e-12);
    // Common rafter over a horizontal run of 12, in the same length unit.
    let rafter = rafter_length(12.0_f64, 0.5).unwrap();
    assert!((rafter - 13.416_407_864_998_739).abs() < 1e-13);
}

#[test]
fn readme_handle_errors_f32_f64_and_no_std() {
    use ricemath_arch_geom::{Error, rafter_length, slope_factor};

    let bad = rafter_length(0.0_f64, 0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "run", .. })));
    assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
    let factor = slope_factor(0.75_f32).unwrap();
    assert!((factor - 1.25).abs() <= 2.0 * f32::EPSILON);
}

#[test]
fn guide_roof_pitch_block_1() {
    use ricemath_arch_geom::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};

    // A 6 in 12 roof: rise 6, run 12 (any one length unit).
    let angle = pitch_angle(6.0_f64, 12.0).unwrap();
    println!("angle = {} degrees", angle.to_degrees());
    let pitch = pitch_from_angle(angle).unwrap();
    let factor = slope_factor(pitch).unwrap();
    let rafter = rafter_length(12.0_f64, pitch).unwrap();
    println!("pitch = {pitch}, slope factor = {factor}, rafter = {rafter}");
    assert!((angle.to_degrees() - 26.565_051_177_077_99).abs() < 1e-12);
    assert!((pitch - 0.5).abs() < 1e-15);
    assert!((rafter - 13.416_407_864_998_739).abs() < 1e-13);
}

#[test]
fn guide_roof_pitch_block_2() {
    use ricemath_arch_geom::{Error, rafter_length};
    let err = rafter_length(0.0_f64, 0.5).unwrap_err();
    println!("{err}");
    assert!(matches!(err, Error::InvalidInput { name, .. } if name == "run"));
}

#[test]
fn guide_stair_layout_block_1() {
    use ricemath_arch_geom::{StairLimits, stair_check, stair_layout};

    // Total rise 2800 mm, largest riser 175 mm, tread 280 mm.
    let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
    println!("{} risers of {} mm", flight.risers, flight.riser);
    assert_eq!(flight.risers, 16);
    assert_eq!(flight.treads, 15);
    assert!((flight.riser - 175.0).abs() < 1e-9);
    assert!((flight.total_run - 4200.0).abs() < 1e-9);
    assert!((flight.step_sum - 630.0).abs() < 1e-9);

    // Your own limits, in the same unit.
    let limits = StairLimits {
        riser_min: 150.0,
        riser_max: 180.0,
        tread_min: 250.0,
        tread_max: 300.0,
        step_sum_min: 600.0,
        step_sum_max: 660.0,
    };
    let check = stair_check(flight.riser, 280.0, &limits).unwrap();
    assert!(check.all_ok());
}

#[test]
fn guide_stair_layout_block_2() {
    use ricemath_arch_geom::{Error, stair_layout};
    let err = stair_layout(-1.0_f64, 175.0, 280.0).unwrap_err();
    println!("{err}");
    assert!(matches!(err, Error::InvalidInput { name, .. } if name == "total_rise"));
}

#[test]
fn guide_ramp_layout_block_1() {
    use ricemath_arch_geom::{ramp_check, ramp_layout};

    // Total rise 1.2 m, slope 0.1 (rise / run), at most 0.6 m of rise per run, landing 1.5 m.
    let ramp = ramp_layout(1.2_f64, 0.1, 0.6, 1.5).unwrap();
    println!("{} runs, run length {} m", ramp.runs, ramp.run_length);
    assert_eq!(ramp.runs, 2);
    assert!((ramp.run_rise - 0.6).abs() < 1e-12);
    assert!((ramp.run_length - 6.0).abs() < 1e-12);
    assert!((ramp.total_length - 13.5).abs() < 1e-12);

    let check = ramp_check(ramp.run_rise, ramp.run_length, 0.1 + 1e-9, 0.6 + 1e-9).unwrap();
    assert!(check.all_ok());
}

#[test]
fn guide_ramp_layout_block_2() {
    use ricemath_arch_geom::{Error, ramp_layout};
    let err = ramp_layout(1.2_f64, 0.0, 0.6, 1.5).unwrap_err();
    println!("{err}");
    assert!(matches!(err, Error::InvalidInput { name, .. } if name == "max_slope"));
}

#[test]
fn guide_polygon_area_block_1() {
    use ricemath_arch_geom::{polygon_props, polygon_volume_under_plane};

    // A 4 m by 3 m rectangle, corners in order (x, y) in metres.
    let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let p = polygon_props(&corners).unwrap();
    println!(
        "area {} m2, perimeter {} m, centroid ({}, {})",
        p.area, p.perimeter, p.cx, p.cy
    );
    assert!((p.area - 12.0).abs() < 1e-12);
    assert!((p.perimeter - 14.0).abs() < 1e-12);
    assert!((p.cx - 2.0).abs() < 1e-12 && (p.cy - 1.5).abs() < 1e-12);

    // Plane height z = z0 + gx x + gy y: z0 = 2 m, no slope. Volume = area * 2.
    let v = polygon_volume_under_plane(&corners, 2.0, 0.0, 0.0).unwrap();
    assert!((v - 24.0).abs() < 1e-12);
}

#[test]
fn guide_polygon_area_block_2() {
    use ricemath_arch_geom::{Error, polygon_props};
    let line = [[0.0_f64, 0.0], [1.0, 1.0], [2.0, 2.0]];
    let err = polygon_props(&line).unwrap_err();
    println!("{err}");
    assert!(matches!(err, Error::InvalidInput { name, .. } if name == "vertices"));
}

#[test]
fn guide_index_covers_readme_task_groups() {
    // Given README task groups, when opening the index, then each page is linked there.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    for suffix in readme.split(&format!("]({BASE}docs/guide/")).skip(1) {
        let page = suffix.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(page), "index omits {page}");
    }
    assert!(index.contains("## Which function do I need?"));
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given documentation links, when resolving each relative target, then its file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let source = std::fs::read_to_string(&page).unwrap();
        for suffix in source.split("](").skip(1) {
            let target = suffix.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            if target.starts_with('#') || (file.starts_with("https://") && !file.starts_with(BASE))
            {
                continue;
            }
            if let Some(path) = file.strip_prefix(BASE) {
                assert!(root.join(path).is_file(), "{}: {target}", page.display());
                continue;
            }
            assert!(
                page.parent().unwrap().join(file).is_file(),
                "{}: {target}",
                page.display()
            );
        }
    }
}

#[test]
fn guide_volume_of_prismoid_frustum_and_spherical_cap_block_1() {
    use ricemath_arch_geom::{
        average_end_area_volume, cone_frustum_volume, frustum_volume, prismoidal_volume,
        spherical_cap_volume,
    };

    // Areas in m2, lengths in m: results in m3.
    let prism = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0).unwrap();
    assert!((prism - 12.0).abs() < 1e-12);
    let earthwork = average_end_area_volume(10.0_f64, 16.0, 20.0).unwrap();
    assert!((earthwork - 260.0).abs() < 1e-12);
    let frustum = frustum_volume(16.0_f64, 4.0, 3.0).unwrap();
    assert!((frustum - 28.0).abs() < 1e-12);
    let cone = cone_frustum_volume(2.0_f64, 0.0, 6.0).unwrap();
    assert!((cone - 8.0 * core::f64::consts::PI).abs() < 1e-12);
    let hemisphere = spherical_cap_volume(1.0_f64, 1.0).unwrap();
    assert!((hemisphere - 2.0 * core::f64::consts::PI / 3.0).abs() < 1e-12);
}

#[test]
fn guide_hip_and_valley_length_and_roof_area_block_1() {
    use ricemath_arch_geom::{gable_end_area, hip_valley, roof_surface_area};

    // Rise in m; both pitches are rise/run ratios over a right-angle corner.
    let hip = hip_valley(3.0_f64, 0.5, 0.5).unwrap();
    assert!((hip.plan_angle - core::f64::consts::FRAC_PI_4).abs() < 1e-12);
    assert!((hip.length - 9.0).abs() < 1e-12);
    assert!(hip.plan_length < hip.length);
    // Plan area in m2, span in m; areas in m2.
    let roof = roof_surface_area(12.0_f64, 0.75).unwrap();
    assert!((roof - 15.0).abs() < 1e-12);
    let gable = gable_end_area(8.0_f64, 0.5).unwrap();
    assert!((gable - 8.0).abs() < 1e-12);
}

#[test]
fn guide_sun_shadow_angles_overhang_and_fin_shading_block_1() {
    use ricemath_arch_geom::{fin_shade, overhang_projection, overhang_shade, shadow_angles};

    // Sun in front of the wall, altitude pi/4 radians; azimuths share one convention.
    let sun = shadow_angles(core::f64::consts::FRAC_PI_4, 0.0, 0.0).unwrap();
    assert!(sun.facing);
    // Gap 0 m, window height 2 m, target fraction 0.5.
    let projection = overhang_projection(0.0, 2.0, sun.vertical, 0.5).unwrap();
    assert!((projection - 1.0).abs() < 1e-12);
    let fraction = overhang_shade(projection, 0.0, 2.0, sun.vertical).unwrap();
    assert!((fraction - 0.5).abs() < 1e-12);
    // A separate sun-side fin: projection 1 m, gap 0 m, width 2 m, HSA -pi/4.
    let fin = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4).unwrap();
    assert!((fin - 0.5).abs() < 1e-12);
}

#[test]
fn guide_circular_arc_radius_from_chord_and_rise_block_1() {
    use ricemath_arch_geom::{arc_from_chord_rise, arc_from_radius_angle};

    // Chord 2 m, rise (sagitta) 1 m: a semicircle.
    let arch = arc_from_chord_rise(2.0_f64, 1.0).unwrap();
    assert!((arch.radius - 1.0).abs() < 1e-12);
    assert!((arch.angle - core::f64::consts::PI).abs() < 1e-12);
    assert!((arch.arc_length - core::f64::consts::PI).abs() < 1e-12);
    assert!((arch.area - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    let rebuilt = arc_from_radius_angle(arch.radius, arch.angle).unwrap();
    assert!((rebuilt.chord - arch.chord).abs() < 1e-12);
    assert!((rebuilt.rise - arch.rise).abs() < 1e-12);
}

/// Find the first code block of `kind` after `start` and give its text and the end of the block.
fn block(text: &str, start: usize, kind: &str) -> (String, usize) {
    let open = format!("```{kind}\n");
    let from = text[start..].find(&open).expect("no block") + start + open.len();
    let to = text[from..].find("\n```").expect("block not closed") + from;
    (text[from..to].to_string(), to)
}

#[test]
fn readme_examples_print() {
    // Given each README example, when it runs, then it prints its result (used to fill the page).
    for (_, id, _, run) in README_EXAMPLES {
        println!("{id}|{}", run());
    }
}

#[test]
fn readme_examples_give_the_printed_result() {
    // Given each README example block, when its tested copy runs, then the output equals the block after it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for (key, id, code, run) in README_EXAMPLES {
        let heading = format!("\n### {key}\n");
        let at = readme
            .find(&heading)
            .unwrap_or_else(|| panic!("no section {key}"));
        let start = readme[at..].find("**Example:**").map_or(at, |n| n + at);
        let start = if key.contains(' ') { at } else { start };
        let (shown, end) = block(&readme, start, "rust");
        assert_eq!(
            &shown, code,
            "{id}: the README code differs from the tested copy"
        );
        let (printed, _) = block(&readme, end, "text");
        assert_eq!(printed, run(), "{id}: the printed result differs");
    }
}

#[test]
fn readme_has_one_section_per_public_function() {
    // Given the public functions of the crate, when reading README.md, then each has its own section.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in source.lines().filter(|l| l.starts_with("pub fn ")) {
            let name = line["pub fn ".len()..].split(['<', '(']).next().unwrap();
            assert!(
                readme.contains(&format!("\n### `{name}`\n")),
                "no section {name}"
            );
        }
    }
    for label in [
        "In plain words",
        "Call",
        "Inputs",
        "Result",
        "Errors",
        "Example",
        "Method",
    ] {
        let count = readme.matches(&format!("**{label}:**")).count();
        assert!(count >= README_EXAMPLES.len() - 2, "{label}: {count}");
    }
}

// BEGIN GENERATED by docs/worker-notes/gen_readme.py: README examples (code text and function).
fn ex_pitch_angle() -> String {
    use ricemath_arch_geom::pitch::pitch_angle;
    let result = pitch_angle(6.0_f64, 12.0);
    format!("{result:?}")
}

fn ex_pitch_from_angle() -> String {
    use ricemath_arch_geom::pitch::pitch_from_angle;
    let result = pitch_from_angle(0.5_f64);
    format!("{result:?}")
}

fn ex_slope_factor() -> String {
    use ricemath_arch_geom::pitch::slope_factor;
    let result = slope_factor(0.75_f64);
    format!("{result:?}")
}

fn ex_rafter_length() -> String {
    use ricemath_arch_geom::pitch::rafter_length;
    let result = rafter_length(12.0_f64, 0.5);
    format!("{result:?}")
}

fn ex_stair_layout() -> String {
    use ricemath_arch_geom::stair::stair_layout;
    let result = stair_layout(2800.0_f64, 175.0, 280.0);
    format!("{result:?}")
}

fn ex_stair_check() -> String {
    use ricemath_arch_geom::stair::{StairLimits, stair_check};
    let limits = StairLimits {
        riser_min: 100.0,
        riser_max: 180.0,
        tread_min: 250.0,
        tread_max: 350.0,
        step_sum_min: 600.0,
        step_sum_max: 650.0,
    };
    let result = stair_check(175.0_f64, 280.0, &limits);
    format!("{result:?}")
}

fn ex_staircheck_all_ok() -> String {
    use ricemath_arch_geom::stair::StairCheck;
    let check = StairCheck {
        riser_ok: true,
        tread_ok: true,
        step_sum_ok: false,
    };
    let result = check.all_ok();
    format!("{result:?}")
}

fn ex_spiral_stair_layout() -> String {
    use ricemath_arch_geom::stair::spiral_stair_layout;
    let result = spiral_stair_layout(2800.0_f64, 175.0, core::f64::consts::TAU, 1000.0);
    format!("{result:?}")
}

fn ex_ramp_layout() -> String {
    use ricemath_arch_geom::ramp::ramp_layout;
    let result = ramp_layout(900.0_f64, 0.08, 300.0, 1500.0);
    format!("{result:?}")
}

fn ex_ramp_check() -> String {
    use ricemath_arch_geom::ramp::ramp_check;
    let result = ramp_check(300.0_f64, 3000.0, 0.1, 400.0);
    format!("{result:?}")
}

fn ex_rampcheck_all_ok() -> String {
    use ricemath_arch_geom::ramp::RampCheck;
    let check = RampCheck {
        slope_ok: true,
        rise_ok: false,
    };
    let result = check.all_ok();
    format!("{result:?}")
}

fn ex_curved_ramp_slopes() -> String {
    use ricemath_arch_geom::ramp::curved_ramp_slopes;
    let result = curved_ramp_slopes(600.0_f64, core::f64::consts::FRAC_PI_2, 5000.0, 1200.0);
    format!("{result:?}")
}

fn ex_resultant_slope() -> String {
    use ricemath_arch_geom::ramp::resultant_slope;
    let result = resultant_slope(0.05_f64, 0.02);
    format!("{result:?}")
}

fn ex_polygon_props() -> String {
    use ricemath_arch_geom::polygon::polygon_props;
    let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let result = polygon_props(&room);
    format!("{result:?}")
}

fn ex_polygon_volume_under_plane() -> String {
    use ricemath_arch_geom::polygon::polygon_volume_under_plane;
    let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let result = polygon_volume_under_plane(&room, 1.0, 0.1, 0.0);
    format!("{result:?}")
}

fn ex_polygon_with_holes_props() -> String {
    use ricemath_arch_geom::polygon::polygon_with_holes_props;
    let outer = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let hole: &[[f64; 2]] = &[[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];
    let result = polygon_with_holes_props(&outer, &[hole]);
    format!("{result:?}")
}

fn ex_grid_volume() -> String {
    use ricemath_arch_geom::volume::grid_volume;
    let result = grid_volume(&[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 1.0, 1.0, 0.0);
    format!("{result:?}")
}

fn ex_truncated_prism_volume() -> String {
    use ricemath_arch_geom::volume::truncated_prism_volume;
    let result = truncated_prism_volume(&[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]], [1.0, 2.0, 3.0]);
    format!("{result:?}")
}

fn ex_prismoidal_volume() -> String {
    use ricemath_arch_geom::volume::prismoidal_volume;
    let result = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0);
    format!("{result:?}")
}

fn ex_average_end_area_volume() -> String {
    use ricemath_arch_geom::volume::average_end_area_volume;
    let result = average_end_area_volume(10.0_f64, 16.0, 20.0);
    format!("{result:?}")
}

fn ex_frustum_volume() -> String {
    use ricemath_arch_geom::volume::frustum_volume;
    let result = frustum_volume(16.0_f64, 4.0, 3.0);
    format!("{result:?}")
}

fn ex_cone_frustum_volume() -> String {
    use ricemath_arch_geom::volume::cone_frustum_volume;
    let result = cone_frustum_volume(2.0_f64, 0.0, 6.0);
    format!("{result:?}")
}

fn ex_spherical_cap_volume() -> String {
    use ricemath_arch_geom::volume::spherical_cap_volume;
    let result = spherical_cap_volume(1.0_f64, 1.0);
    format!("{result:?}")
}

fn ex_hip_valley() -> String {
    use ricemath_arch_geom::roof::hip_valley;
    let result = hip_valley(3.0_f64, 0.5, 0.5);
    format!("{result:?}")
}

fn ex_hip_valley_at_corner() -> String {
    use ricemath_arch_geom::roof::hip_valley_at_corner;
    let result = hip_valley_at_corner(3.0_f64, 0.5, 0.5, core::f64::consts::FRAC_PI_2);
    format!("{result:?}")
}

fn ex_roof_surface_area() -> String {
    use ricemath_arch_geom::roof::roof_surface_area;
    let result = roof_surface_area(12.0_f64, 0.75);
    format!("{result:?}")
}

fn ex_gable_end_area() -> String {
    use ricemath_arch_geom::roof::gable_end_area;
    let result = gable_end_area(8.0_f64, 0.5);
    format!("{result:?}")
}

fn ex_shadow_angles() -> String {
    use ricemath_arch_geom::shade::shadow_angles;
    let result = shadow_angles(core::f64::consts::FRAC_PI_4, 0.0, 0.0);
    format!("{result:?}")
}

fn ex_overhang_shade() -> String {
    use ricemath_arch_geom::shade::overhang_shade;
    let result = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4);
    format!("{result:?}")
}

fn ex_overhang_projection() -> String {
    use ricemath_arch_geom::shade::overhang_projection;
    let result = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5);
    format!("{result:?}")
}

fn ex_fin_shade() -> String {
    use ricemath_arch_geom::shade::fin_shade;
    let result = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4);
    format!("{result:?}")
}

fn ex_finite_overhang_shade() -> String {
    use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
    let overhang = FiniteOverhang {
        projection: 1.0_f64,
        gap: 0.0,
        left: 0.5,
        right: 0.5,
    };
    let result = finite_overhang_shade(&overhang, 2.0, 2.0, core::f64::consts::FRAC_PI_4, 0.0);
    format!("{result:?}")
}

fn ex_arc_from_chord_rise() -> String {
    use ricemath_arch_geom::arc::arc_from_chord_rise;
    let result = arc_from_chord_rise(2.0_f64, 1.0);
    format!("{result:?}")
}

fn ex_arc_from_radius_angle() -> String {
    use ricemath_arch_geom::arc::arc_from_radius_angle;
    let result = arc_from_radius_angle(1.0_f64, core::f64::consts::PI);
    format!("{result:?}")
}

fn ex_float_from_f64() -> String {
    use ricemath_arch_geom::Float;
    let result = <f32 as Float>::from_f64(0.1);
    format!("{result:?}")
}

fn ex_float_from_u32() -> String {
    use ricemath_arch_geom::Float;
    let result = <f64 as Float>::from_u32(7);
    format!("{result:?}")
}

fn ex_float_to_f64() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::to_f64(0.5_f32);
    format!("{result:?}")
}

fn ex_float_abs() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::abs(-2.5_f64);
    format!("{result:?}")
}

fn ex_float_min() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::min(2.0_f64, 3.0);
    format!("{result:?}")
}

fn ex_float_max() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::max(2.0_f64, 3.0);
    format!("{result:?}")
}

fn ex_float_sqrt() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::sqrt(2.0_f64);
    format!("{result:?}")
}

fn ex_float_hypot() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::hypot(3.0_f64, 4.0);
    format!("{result:?}")
}

fn ex_float_sin() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::sin(core::f64::consts::FRAC_PI_2);
    format!("{result:?}")
}

fn ex_float_cos() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::cos(0.0_f64);
    format!("{result:?}")
}

fn ex_float_tan() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::tan(core::f64::consts::FRAC_PI_4);
    format!("{result:?}")
}

fn ex_float_atan() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::atan(1.0_f64);
    format!("{result:?}")
}

fn ex_float_atan2() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::atan2(1.0_f64, 1.0);
    format!("{result:?}")
}

fn ex_float_floor() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::floor(2.7_f64);
    format!("{result:?}")
}

fn ex_float_ceil() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::ceil(2.1_f64);
    format!("{result:?}")
}

fn ex_float_to_count() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::to_count(12.0_f64);
    format!("{result:?}")
}

fn ex_float_is_nan() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::is_nan(f64::NAN);
    format!("{result:?}")
}

fn ex_float_is_finite() -> String {
    use ricemath_arch_geom::Float;
    let result = Float::is_finite(f64::INFINITY);
    format!("{result:?}")
}

fn ex_quick_result() -> String {
    use ricemath_arch_geom::pitch::{pitch_angle, rafter_length};
    let angle = pitch_angle(6.0_f64, 12.0);
    let rafter = rafter_length(12.0_f64, 0.5);
    let result = (angle.map(f64::to_degrees), rafter);
    format!("{result:?}")
}

fn ex_quick_error() -> String {
    use ricemath_arch_geom::pitch::rafter_length;
    let result = rafter_length(0.0_f64, 0.5);
    format!("{result:?}")
}

const README_EXAMPLES: &[(&str, &str, &str, fn() -> String)] = &[
    (
        "`pitch_angle`",
        "pitch_angle",
        r####"use ricemath_arch_geom::pitch::pitch_angle;
let result = pitch_angle(6.0_f64, 12.0);
println!("{result:?}");"####,
        ex_pitch_angle,
    ),
    (
        "`pitch_from_angle`",
        "pitch_from_angle",
        r####"use ricemath_arch_geom::pitch::pitch_from_angle;
let result = pitch_from_angle(0.5_f64);
println!("{result:?}");"####,
        ex_pitch_from_angle,
    ),
    (
        "`slope_factor`",
        "slope_factor",
        r####"use ricemath_arch_geom::pitch::slope_factor;
let result = slope_factor(0.75_f64);
println!("{result:?}");"####,
        ex_slope_factor,
    ),
    (
        "`rafter_length`",
        "rafter_length",
        r####"use ricemath_arch_geom::pitch::rafter_length;
let result = rafter_length(12.0_f64, 0.5);
println!("{result:?}");"####,
        ex_rafter_length,
    ),
    (
        "`stair_layout`",
        "stair_layout",
        r####"use ricemath_arch_geom::stair::stair_layout;
let result = stair_layout(2800.0_f64, 175.0, 280.0);
println!("{result:?}");"####,
        ex_stair_layout,
    ),
    (
        "`stair_check`",
        "stair_check",
        r####"use ricemath_arch_geom::stair::{StairLimits, stair_check};
let limits = StairLimits { riser_min: 100.0, riser_max: 180.0, tread_min: 250.0, tread_max: 350.0, step_sum_min: 600.0, step_sum_max: 650.0 };
let result = stair_check(175.0_f64, 280.0, &limits);
println!("{result:?}");"####,
        ex_stair_check,
    ),
    (
        "`StairCheck::all_ok`",
        "staircheck_all_ok",
        r####"use ricemath_arch_geom::stair::StairCheck;
let check = StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: false };
let result = check.all_ok();
println!("{result:?}");"####,
        ex_staircheck_all_ok,
    ),
    (
        "`spiral_stair_layout`",
        "spiral_stair_layout",
        r####"use ricemath_arch_geom::stair::spiral_stair_layout;
let result = spiral_stair_layout(2800.0_f64, 175.0, core::f64::consts::TAU, 1000.0);
println!("{result:?}");"####,
        ex_spiral_stair_layout,
    ),
    (
        "`ramp_layout`",
        "ramp_layout",
        r####"use ricemath_arch_geom::ramp::ramp_layout;
let result = ramp_layout(900.0_f64, 0.08, 300.0, 1500.0);
println!("{result:?}");"####,
        ex_ramp_layout,
    ),
    (
        "`ramp_check`",
        "ramp_check",
        r####"use ricemath_arch_geom::ramp::ramp_check;
let result = ramp_check(300.0_f64, 3000.0, 0.1, 400.0);
println!("{result:?}");"####,
        ex_ramp_check,
    ),
    (
        "`RampCheck::all_ok`",
        "rampcheck_all_ok",
        r####"use ricemath_arch_geom::ramp::RampCheck;
let check = RampCheck { slope_ok: true, rise_ok: false };
let result = check.all_ok();
println!("{result:?}");"####,
        ex_rampcheck_all_ok,
    ),
    (
        "`curved_ramp_slopes`",
        "curved_ramp_slopes",
        r####"use ricemath_arch_geom::ramp::curved_ramp_slopes;
let result = curved_ramp_slopes(600.0_f64, core::f64::consts::FRAC_PI_2, 5000.0, 1200.0);
println!("{result:?}");"####,
        ex_curved_ramp_slopes,
    ),
    (
        "`resultant_slope`",
        "resultant_slope",
        r####"use ricemath_arch_geom::ramp::resultant_slope;
let result = resultant_slope(0.05_f64, 0.02);
println!("{result:?}");"####,
        ex_resultant_slope,
    ),
    (
        "`polygon_props`",
        "polygon_props",
        r####"use ricemath_arch_geom::polygon::polygon_props;
let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let result = polygon_props(&room);
println!("{result:?}");"####,
        ex_polygon_props,
    ),
    (
        "`polygon_volume_under_plane`",
        "polygon_volume_under_plane",
        r####"use ricemath_arch_geom::polygon::polygon_volume_under_plane;
let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let result = polygon_volume_under_plane(&room, 1.0, 0.1, 0.0);
println!("{result:?}");"####,
        ex_polygon_volume_under_plane,
    ),
    (
        "`polygon_with_holes_props`",
        "polygon_with_holes_props",
        r####"use ricemath_arch_geom::polygon::polygon_with_holes_props;
let outer = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let hole: &[[f64; 2]] = &[[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];
let result = polygon_with_holes_props(&outer, &[hole]);
println!("{result:?}");"####,
        ex_polygon_with_holes_props,
    ),
    (
        "`grid_volume`",
        "grid_volume",
        r####"use ricemath_arch_geom::volume::grid_volume;
let result = grid_volume(&[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 1.0, 1.0, 0.0);
println!("{result:?}");"####,
        ex_grid_volume,
    ),
    (
        "`truncated_prism_volume`",
        "truncated_prism_volume",
        r####"use ricemath_arch_geom::volume::truncated_prism_volume;
let result = truncated_prism_volume(&[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]], [1.0, 2.0, 3.0]);
println!("{result:?}");"####,
        ex_truncated_prism_volume,
    ),
    (
        "`prismoidal_volume`",
        "prismoidal_volume",
        r####"use ricemath_arch_geom::volume::prismoidal_volume;
let result = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0);
println!("{result:?}");"####,
        ex_prismoidal_volume,
    ),
    (
        "`average_end_area_volume`",
        "average_end_area_volume",
        r####"use ricemath_arch_geom::volume::average_end_area_volume;
let result = average_end_area_volume(10.0_f64, 16.0, 20.0);
println!("{result:?}");"####,
        ex_average_end_area_volume,
    ),
    (
        "`frustum_volume`",
        "frustum_volume",
        r####"use ricemath_arch_geom::volume::frustum_volume;
let result = frustum_volume(16.0_f64, 4.0, 3.0);
println!("{result:?}");"####,
        ex_frustum_volume,
    ),
    (
        "`cone_frustum_volume`",
        "cone_frustum_volume",
        r####"use ricemath_arch_geom::volume::cone_frustum_volume;
let result = cone_frustum_volume(2.0_f64, 0.0, 6.0);
println!("{result:?}");"####,
        ex_cone_frustum_volume,
    ),
    (
        "`spherical_cap_volume`",
        "spherical_cap_volume",
        r####"use ricemath_arch_geom::volume::spherical_cap_volume;
let result = spherical_cap_volume(1.0_f64, 1.0);
println!("{result:?}");"####,
        ex_spherical_cap_volume,
    ),
    (
        "`hip_valley`",
        "hip_valley",
        r####"use ricemath_arch_geom::roof::hip_valley;
let result = hip_valley(3.0_f64, 0.5, 0.5);
println!("{result:?}");"####,
        ex_hip_valley,
    ),
    (
        "`hip_valley_at_corner`",
        "hip_valley_at_corner",
        r####"use ricemath_arch_geom::roof::hip_valley_at_corner;
let result = hip_valley_at_corner(3.0_f64, 0.5, 0.5, core::f64::consts::FRAC_PI_2);
println!("{result:?}");"####,
        ex_hip_valley_at_corner,
    ),
    (
        "`roof_surface_area`",
        "roof_surface_area",
        r####"use ricemath_arch_geom::roof::roof_surface_area;
let result = roof_surface_area(12.0_f64, 0.75);
println!("{result:?}");"####,
        ex_roof_surface_area,
    ),
    (
        "`gable_end_area`",
        "gable_end_area",
        r####"use ricemath_arch_geom::roof::gable_end_area;
let result = gable_end_area(8.0_f64, 0.5);
println!("{result:?}");"####,
        ex_gable_end_area,
    ),
    (
        "`shadow_angles`",
        "shadow_angles",
        r####"use ricemath_arch_geom::shade::shadow_angles;
let result = shadow_angles(core::f64::consts::FRAC_PI_4, 0.0, 0.0);
println!("{result:?}");"####,
        ex_shadow_angles,
    ),
    (
        "`overhang_shade`",
        "overhang_shade",
        r####"use ricemath_arch_geom::shade::overhang_shade;
let result = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4);
println!("{result:?}");"####,
        ex_overhang_shade,
    ),
    (
        "`overhang_projection`",
        "overhang_projection",
        r####"use ricemath_arch_geom::shade::overhang_projection;
let result = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5);
println!("{result:?}");"####,
        ex_overhang_projection,
    ),
    (
        "`fin_shade`",
        "fin_shade",
        r####"use ricemath_arch_geom::shade::fin_shade;
let result = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4);
println!("{result:?}");"####,
        ex_fin_shade,
    ),
    (
        "`finite_overhang_shade`",
        "finite_overhang_shade",
        r####"use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
let overhang = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.5, right: 0.5 };
let result = finite_overhang_shade(&overhang, 2.0, 2.0, core::f64::consts::FRAC_PI_4, 0.0);
println!("{result:?}");"####,
        ex_finite_overhang_shade,
    ),
    (
        "`arc_from_chord_rise`",
        "arc_from_chord_rise",
        r####"use ricemath_arch_geom::arc::arc_from_chord_rise;
let result = arc_from_chord_rise(2.0_f64, 1.0);
println!("{result:?}");"####,
        ex_arc_from_chord_rise,
    ),
    (
        "`arc_from_radius_angle`",
        "arc_from_radius_angle",
        r####"use ricemath_arch_geom::arc::arc_from_radius_angle;
let result = arc_from_radius_angle(1.0_f64, core::f64::consts::PI);
println!("{result:?}");"####,
        ex_arc_from_radius_angle,
    ),
    (
        "`Float::from_f64`",
        "float_from_f64",
        r####"use ricemath_arch_geom::Float;
let result = <f32 as Float>::from_f64(0.1);
println!("{result:?}");"####,
        ex_float_from_f64,
    ),
    (
        "`Float::from_u32`",
        "float_from_u32",
        r####"use ricemath_arch_geom::Float;
let result = <f64 as Float>::from_u32(7);
println!("{result:?}");"####,
        ex_float_from_u32,
    ),
    (
        "`Float::to_f64`",
        "float_to_f64",
        r####"use ricemath_arch_geom::Float;
let result = Float::to_f64(0.5_f32);
println!("{result:?}");"####,
        ex_float_to_f64,
    ),
    (
        "`Float::abs`",
        "float_abs",
        r####"use ricemath_arch_geom::Float;
let result = Float::abs(-2.5_f64);
println!("{result:?}");"####,
        ex_float_abs,
    ),
    (
        "`Float::min`",
        "float_min",
        r####"use ricemath_arch_geom::Float;
let result = Float::min(2.0_f64, 3.0);
println!("{result:?}");"####,
        ex_float_min,
    ),
    (
        "`Float::max`",
        "float_max",
        r####"use ricemath_arch_geom::Float;
let result = Float::max(2.0_f64, 3.0);
println!("{result:?}");"####,
        ex_float_max,
    ),
    (
        "`Float::sqrt`",
        "float_sqrt",
        r####"use ricemath_arch_geom::Float;
let result = Float::sqrt(2.0_f64);
println!("{result:?}");"####,
        ex_float_sqrt,
    ),
    (
        "`Float::hypot`",
        "float_hypot",
        r####"use ricemath_arch_geom::Float;
let result = Float::hypot(3.0_f64, 4.0);
println!("{result:?}");"####,
        ex_float_hypot,
    ),
    (
        "`Float::sin`",
        "float_sin",
        r####"use ricemath_arch_geom::Float;
let result = Float::sin(core::f64::consts::FRAC_PI_2);
println!("{result:?}");"####,
        ex_float_sin,
    ),
    (
        "`Float::cos`",
        "float_cos",
        r####"use ricemath_arch_geom::Float;
let result = Float::cos(0.0_f64);
println!("{result:?}");"####,
        ex_float_cos,
    ),
    (
        "`Float::tan`",
        "float_tan",
        r####"use ricemath_arch_geom::Float;
let result = Float::tan(core::f64::consts::FRAC_PI_4);
println!("{result:?}");"####,
        ex_float_tan,
    ),
    (
        "`Float::atan`",
        "float_atan",
        r####"use ricemath_arch_geom::Float;
let result = Float::atan(1.0_f64);
println!("{result:?}");"####,
        ex_float_atan,
    ),
    (
        "`Float::atan2`",
        "float_atan2",
        r####"use ricemath_arch_geom::Float;
let result = Float::atan2(1.0_f64, 1.0);
println!("{result:?}");"####,
        ex_float_atan2,
    ),
    (
        "`Float::floor`",
        "float_floor",
        r####"use ricemath_arch_geom::Float;
let result = Float::floor(2.7_f64);
println!("{result:?}");"####,
        ex_float_floor,
    ),
    (
        "`Float::ceil`",
        "float_ceil",
        r####"use ricemath_arch_geom::Float;
let result = Float::ceil(2.1_f64);
println!("{result:?}");"####,
        ex_float_ceil,
    ),
    (
        "`Float::to_count`",
        "float_to_count",
        r####"use ricemath_arch_geom::Float;
let result = Float::to_count(12.0_f64);
println!("{result:?}");"####,
        ex_float_to_count,
    ),
    (
        "`Float::is_nan`",
        "float_is_nan",
        r####"use ricemath_arch_geom::Float;
let result = Float::is_nan(f64::NAN);
println!("{result:?}");"####,
        ex_float_is_nan,
    ),
    (
        "`Float::is_finite`",
        "float_is_finite",
        r####"use ricemath_arch_geom::Float;
let result = Float::is_finite(f64::INFINITY);
println!("{result:?}");"####,
        ex_float_is_finite,
    ),
    (
        "Get a result",
        "quick_result",
        r####"use ricemath_arch_geom::pitch::{pitch_angle, rafter_length};

fn main() {
    let angle = pitch_angle(6.0_f64, 12.0);
    let rafter = rafter_length(12.0_f64, 0.5);
    let result = (angle.map(f64::to_degrees), rafter);
    println!("{result:?}");
}"####,
        ex_quick_result,
    ),
    (
        "Show an error",
        "quick_error",
        r####"use ricemath_arch_geom::pitch::rafter_length;

fn main() {
    let result = rafter_length(0.0_f64, 0.5);
    println!("{result:?}");
}"####,
        ex_quick_error,
    ),
];
// END GENERATED
