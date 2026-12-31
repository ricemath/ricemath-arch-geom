//! The Rust code blocks of the documentation pages: one test per block, with the body of the block.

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
    let prefix = "](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/";
    for suffix in readme.split(prefix).skip(1) {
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
            if target.starts_with("https://") || target.starts_with('#') {
                continue;
            }
            let file = target.split('#').next().unwrap();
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

#[test]
fn worked_examples_match_the_rust_results() {
    use ricemath_arch_geom::{
        average_end_area_volume, polygon_props, polygon_volume_under_plane, stair_layout,
    };

    let page = include_str!("../docs/pages/examples.md");
    let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
    let stairs = format!(
        "{} risers; riser {:.0} mm; total run {:.0} mm",
        flight.risers, flight.riser, flight.total_run
    );
    let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let floor = polygon_props(&corners).unwrap();
    let volume = polygon_volume_under_plane(&corners, 2.0, 0.0, 0.0).unwrap();
    let floor_result = format!(
        "area {:.0} m2; perimeter {:.0} m; volume {:.0} m3",
        floor.area, floor.perimeter, volume
    );
    let earthwork = format!(
        "estimated volume {:.0} m3",
        average_end_area_volume(10.0_f64, 16.0, 20.0).unwrap()
    );

    for result in [&stairs, &floor_result, &earthwork] {
        assert!(
            page.contains(&format!("```text\n{result}\n```")),
            "missing printed result: {result}"
        );
    }
    assert!(page.contains("stair_layout(2800.0_f64, 175.0, 280.0)"));
    assert!(page.contains("polygon_volume_under_plane(&corners, 2.0, 0.0, 0.0)"));
    assert!(page.contains("average_end_area_volume(10.0_f64, 16.0, 20.0)"));
    assert!(page.contains("ag.stair_layout(2800, 175, 280)"));
    assert!(page.contains("ag.polygon_volume_under_plane(corners, 2, 0, 0)"));
    assert!(page.contains("ag.average_end_area_volume(10, 16, 20)"));
}

// BEGIN README EXAMPLES (the code of each block is the code of its README example)
mod readme_examples {
    use core::cell::RefCell;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    /// The README examples print with `println!`; here it writes into a buffer instead.
    macro_rules! println {
        ($($arg:tt)*) => {
            OUT.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&format!($($arg)*));
                out.push('\n');
            })
        };
    }

    pub(crate) struct Example {
        pub(crate) name: &'static str,
        pub(crate) code: &'static str,
        pub(crate) run: fn(),
    }

    macro_rules! snippet {
        ($name:literal, $body:block) => {
            Example {
                name: $name,
                code: stringify!($body),
                run: || $body,
            }
        };
    }

    macro_rules! program {
        ($name:literal, { $($item:item)* }) => {
            Example {
                name: $name,
                code: stringify!($($item)*),
                run: || {
                    $($item)*
                    main();
                },
            }
        };
    }

    /// Run one example and give what it printed.
    pub(crate) fn output(example: &Example) -> String {
        OUT.with(|out| out.borrow_mut().clear());
        (example.run)();
        OUT.with(|out| out.borrow().clone())
    }

    pub(crate) fn all() -> Vec<Example> {
        let mut all = Vec::new();
        all.extend(group_0());
        all.extend(group_1());
        all.extend(group_2());
        all.extend(group_3());
        all.extend(group_4());
        all.extend(group_5());
        all.extend(group_6());
        all.extend(group_7());
        all
    }

    fn group_0() -> Vec<Example> {
        vec![
            program!("uncertain_rafter", {
                use ricemath_arch_geom::{
                    pitch::rafter_length_u, rafter_length, uncertain::Measured,
                };

                fn main() {
                    let plain = rafter_length(12.0_f64, 0.5).unwrap();
                    let run = Measured::new(12.0_f64, 0.1).unwrap();
                    let pitch = Measured::new(0.5_f64, 0.01).unwrap();
                    let rafter = rafter_length_u(run, pitch).unwrap();
                    println!(
                        "{plain:.4} and {:.4} +/- {:.4}",
                        rafter.value, rafter.std_dev
                    );
                }
            }),
            program!("quick_ok", {
                use ricemath_arch_geom::{pitch_angle, rafter_length};

                fn main() {
                    let angle = pitch_angle(6.0_f64, 12.0).unwrap();
                    println!("pitch angle: {:.4} degrees", angle.to_degrees());
                    let rafter = rafter_length(12.0_f64, 0.5).unwrap();
                    println!("rafter length: {rafter:.4}");
                }
            }),
            program!("quick_err", {
                use ricemath_arch_geom::{Error, rafter_length};

                fn main() {
                    match rafter_length(0.0_f64, 0.5) {
                        Ok(length) => println!("rafter length: {length}"),
                        Err(Error::InvalidInput { name, reason }) => {
                            println!("bad input {name}: {reason}");
                        }
                        Err(other) => println!("error: {other}"),
                    }
                }
            }),
            program!("number_types", {
                use ricemath_arch_geom::{Error, rafter_length, slope_factor};

                fn main() {
                    let narrow = slope_factor(0.75_f32).unwrap();
                    println!("f32 slope factor: {narrow}");
                    let wide = slope_factor(0.75_f64).unwrap();
                    println!("f64 slope factor: {wide}");
                    let overflow = rafter_length(1e30_f32, 1e10);
                    println!("{}", overflow == Err(Error::NotFinite));
                }
            }),
            snippet!("pitch_angle", {
                use ricemath_arch_geom::pitch_angle;

                let angle = pitch_angle(6.0_f64, 12.0).unwrap();
                println!("{:.4} degrees", angle.to_degrees());
            }),
            snippet!("pitch_from_angle", {
                use ricemath_arch_geom::pitch_from_angle;

                let pitch = pitch_from_angle(0.463_647_609_000_806_1_f64).unwrap();
                println!("{pitch:.6}");
            }),
        ]
    }

    fn group_1() -> Vec<Example> {
        vec![
            snippet!("slope_factor", {
                use ricemath_arch_geom::slope_factor;

                let factor = slope_factor(0.75_f64).unwrap();
                println!("{factor}");
            }),
            snippet!("rafter_length", {
                use ricemath_arch_geom::rafter_length;

                let rafter = rafter_length(12.0_f64, 0.5).unwrap();
                println!("{rafter:.4}");
            }),
            snippet!("stair_layout", {
                use ricemath_arch_geom::stair_layout;

                let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
                println!("{flight:?}");
            }),
            snippet!("stair_check", {
                use ricemath_arch_geom::{StairLimits, stair_check};

                let limits = StairLimits {
                    riser_min: 150.0,
                    riser_max: 180.0,
                    tread_min: 250.0,
                    tread_max: 300.0,
                    step_sum_min: 600.0,
                    step_sum_max: 650.0,
                };
                let check = stair_check(175.0_f64, 280.0, &limits).unwrap();
                println!("{check:?}");
            }),
            snippet!("StairCheck::all_ok", {
                use ricemath_arch_geom::{StairLimits, stair_check};

                let limits = StairLimits {
                    riser_min: 150.0,
                    riser_max: 180.0,
                    tread_min: 250.0,
                    tread_max: 300.0,
                    step_sum_min: 600.0,
                    step_sum_max: 650.0,
                };
                let check = stair_check(175.0_f64, 280.0, &limits).unwrap();
                println!("{}", check.all_ok());
            }),
        ]
    }

    fn group_2() -> Vec<Example> {
        vec![
            snippet!("spiral_stair_layout", {
                use ricemath_arch_geom::stair::spiral_stair_layout;

                let spiral =
                    spiral_stair_layout(3000.0_f64, 200.0, core::f64::consts::TAU, 600.0).unwrap();
                println!("{spiral:?}");
            }),
            snippet!("winder_tread", {
                use ricemath_arch_geom::stair_winder::winder_tread;

                let tread = winder_tread(core::f64::consts::FRAC_PI_2, 1.0, 3.0, 1.5).unwrap();
                println!("{tread:?}");
            }),
            snippet!("flight_clear_height", {
                use ricemath_arch_geom::stair_headroom::flight_clear_height;

                let clear = flight_clear_height(3.0_f64, 4.0, 2.0, 5.0).unwrap();
                println!("{clear:?}");
            }),
            snippet!("winder_clear_height", {
                use ricemath_arch_geom::stair_headroom::winder_clear_height;

                let clear = winder_clear_height(1.5_f64, 1.0, 0.75, 4.0).unwrap();
                println!("{clear:?}");
            }),
            snippet!("headroom_opening_start", {
                use ricemath_arch_geom::stair_headroom::headroom_opening_start;

                let start = headroom_opening_start(3.0_f64, 4.0, 5.0, 3.5).unwrap();
                println!("{start:?}");
            }),
            snippet!("stair_landings", {
                use ricemath_arch_geom::stair_headroom::stair_landings;

                let stair = stair_landings(3.0_f64, 0.25, 1.5, 0.25, 1.0).unwrap();
                println!("{stair:?}");
            }),
            snippet!("ramp_layout", {
                use ricemath_arch_geom::ramp_layout;

                let ramp = ramp_layout(1.5_f64, 0.08, 0.75, 1.5).unwrap();
                println!("{ramp:?}");
            }),
            snippet!("ramp_check", {
                use ricemath_arch_geom::ramp_check;

                let check = ramp_check(0.75_f64, 9.0, 0.1, 0.8).unwrap();
                println!("{check:?}");
            }),
            snippet!("RampCheck::all_ok", {
                use ricemath_arch_geom::ramp_check;

                let check = ramp_check(0.75_f64, 9.0, 0.1, 0.8).unwrap();
                println!("{}", check.all_ok());
            }),
            snippet!("curved_ramp_slopes", {
                use ricemath_arch_geom::ramp::curved_ramp_slopes;

                let slopes = curved_ramp_slopes(0.9_f64, core::f64::consts::PI, 4.0, 1.5).unwrap();
                println!("{slopes:?}");
            }),
            snippet!("resultant_slope", {
                use ricemath_arch_geom::ramp::resultant_slope;

                let slope = resultant_slope(0.08_f64, 0.02).unwrap();
                println!("{slope:.6}");
            }),
            snippet!("polygon_props", {
                use ricemath_arch_geom::polygon_props;

                let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
                let props = polygon_props(&corners).unwrap();
                println!("{props:?}");
            }),
            snippet!("polygon_volume_under_plane", {
                use ricemath_arch_geom::polygon_volume_under_plane;

                let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
                let volume = polygon_volume_under_plane(&corners, 1.0, 0.1, 0.0).unwrap();
                println!("{volume}");
            }),
        ]
    }

    fn group_3() -> Vec<Example> {
        vec![
            snippet!("polygon_with_holes_props", {
                use ricemath_arch_geom::polygon::polygon_with_holes_props;

                let outer = [[0.0_f64, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
                let hole = [[4.0_f64, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
                let props = polygon_with_holes_props(&outer, &[&hole]).unwrap();
                println!("{props:?}");
            }),
            snippet!("grid_volume", {
                use ricemath_arch_geom::volume::grid_volume;

                let heights = [1.0_f64, 2.0, 3.0, 1.5, 2.5, 3.5];
                let volume = grid_volume(&heights, 3, 2.0, 2.0, 0.0).unwrap();
                println!("{volume}");
            }),
            snippet!("truncated_prism_volume", {
                use ricemath_arch_geom::volume::truncated_prism_volume;

                let triangle = [[0.0_f64, 0.0], [6.0, 0.0], [0.0, 4.0]];
                let volume = truncated_prism_volume(&triangle, [1.0, 2.0, 3.0]).unwrap();
                println!("{volume}");
            }),
            snippet!("prismoidal_volume", {
                use ricemath_arch_geom::prismoidal_volume;

                let volume = prismoidal_volume(10.0_f64, 14.0, 18.0, 30.0).unwrap();
                println!("{volume}");
            }),
            snippet!("average_end_area_volume", {
                use ricemath_arch_geom::average_end_area_volume;

                let volume = average_end_area_volume(10.0_f64, 18.0, 30.0).unwrap();
                println!("{volume}");
            }),
            snippet!("frustum_volume", {
                use ricemath_arch_geom::frustum_volume;

                let volume = frustum_volume(16.0_f64, 4.0, 3.0).unwrap();
                println!("{volume}");
            }),
            snippet!("cone_frustum_volume", {
                use ricemath_arch_geom::cone_frustum_volume;

                let volume = cone_frustum_volume(2.0_f64, 1.0, 3.0).unwrap();
                println!("{volume:.4}");
            }),
        ]
    }

    fn group_4() -> Vec<Example> {
        vec![
            snippet!("spherical_cap_volume", {
                use ricemath_arch_geom::spherical_cap_volume;

                let volume = spherical_cap_volume(5.0_f64, 2.0).unwrap();
                println!("{volume:.4}");
            }),
            snippet!("hip_valley", {
                use ricemath_arch_geom::hip_valley;

                let hip = hip_valley(6.0_f64, 0.5, 0.5).unwrap();
                println!("{hip:?}");
            }),
            snippet!("hip_valley_at_corner", {
                use ricemath_arch_geom::roof::hip_valley_at_corner;

                let hip =
                    hip_valley_at_corner(6.0_f64, 0.5, 0.5, core::f64::consts::FRAC_PI_2).unwrap();
                println!("{hip:?}");
            }),
            snippet!("roof_surface_area", {
                use ricemath_arch_geom::roof_surface_area;

                let area = roof_surface_area(100.0_f64, 0.75).unwrap();
                println!("{area}");
            }),
            snippet!("gable_end_area", {
                use ricemath_arch_geom::gable_end_area;

                let area = gable_end_area(8.0_f64, 0.5).unwrap();
                println!("{area}");
            }),
            snippet!("shadow_angles", {
                use ricemath_arch_geom::shadow_angles;

                let angles = shadow_angles(0.6_f64, 0.3, 0.0).unwrap();
                println!("{angles:?}");
            }),
            snippet!("overhang_shade", {
                use ricemath_arch_geom::overhang_shade;

                let shaded = overhang_shade(0.6_f64, 0.1, 1.5, 0.9).unwrap();
                println!("{shaded:.4}");
            }),
            snippet!("overhang_projection", {
                use ricemath_arch_geom::overhang_projection;

                let projection = overhang_projection(0.1_f64, 1.5, 0.9, 0.5).unwrap();
                println!("{projection:.4}");
            }),
        ]
    }

    fn group_5() -> Vec<Example> {
        vec![
            snippet!("fin_shade", {
                use ricemath_arch_geom::fin_shade;

                let shaded = fin_shade(0.4_f64, 0.1, 1.2, 0.5).unwrap();
                println!("{shaded:.4}");
            }),
            snippet!("finite_overhang_shade", {
                use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};

                let overhang = FiniteOverhang {
                    projection: 0.6_f64,
                    gap: 0.1,
                    left: 0.2,
                    right: 0.2,
                };
                let shaded = finite_overhang_shade(&overhang, 1.2, 1.5, 0.9, 0.3).unwrap();
                println!("{shaded:.4}");
            }),
            snippet!("arc_from_chord_rise", {
                use ricemath_arch_geom::arc_from_chord_rise;

                let arc = arc_from_chord_rise(8.0_f64, 2.0).unwrap();
                println!("{arc:?}");
            }),
            snippet!("arc_from_radius_angle", {
                use ricemath_arch_geom::arc_from_radius_angle;

                let arc = arc_from_radius_angle(5.0_f64, core::f64::consts::FRAC_PI_2).unwrap();
                println!("{arc:?}");
            }),
            snippet!("Float::from_f64", {
                use ricemath_arch_geom::Float;

                let value = <f64 as Float>::from_f64(0.1);
                println!("{value:?}");
            }),
            snippet!("Float::from_u32", {
                use ricemath_arch_geom::Float;

                let value = <f64 as Float>::from_u32(16);
                println!("{value:?}");
            }),
            snippet!("Float::to_f64", {
                use ricemath_arch_geom::Float;

                let value = Float::to_f64(1.5_f32);
                println!("{value:?}");
            }),
        ]
    }

    fn group_6() -> Vec<Example> {
        vec![
            snippet!("Float::abs", {
                use ricemath_arch_geom::Float;

                let value = Float::abs(-2.5_f64);
                println!("{value:?}");
            }),
            snippet!("Float::min", {
                use ricemath_arch_geom::Float;

                let value = Float::min(2.0_f64, 3.0);
                println!("{value:?}");
            }),
            snippet!("Float::max", {
                use ricemath_arch_geom::Float;

                let value = Float::max(2.0_f64, 3.0);
                println!("{value:?}");
            }),
            snippet!("Float::sqrt", {
                use ricemath_arch_geom::Float;

                let value = Float::sqrt(2.0_f64);
                println!("{value:?}");
            }),
            snippet!("Float::hypot", {
                use ricemath_arch_geom::Float;

                let value = Float::hypot(3.0_f64, 4.0);
                println!("{value:?}");
            }),
            snippet!("Float::sin", {
                use ricemath_arch_geom::Float;

                let value = Float::sin(0.5_f64);
                println!("{value:?}");
            }),
            snippet!("Float::cos", {
                use ricemath_arch_geom::Float;

                let value = Float::cos(0.5_f64);
                println!("{value:?}");
            }),
            snippet!("Float::tan", {
                use ricemath_arch_geom::Float;

                let value = Float::tan(0.5_f64);
                println!("{value:?}");
            }),
        ]
    }

    fn group_7() -> Vec<Example> {
        vec![
            snippet!("Float::atan", {
                use ricemath_arch_geom::Float;

                let value = Float::atan(1.0_f64);
                println!("{value:?}");
            }),
            snippet!("Float::atan2", {
                use ricemath_arch_geom::Float;

                let value = Float::atan2(1.0_f64, 2.0);
                println!("{value:?}");
            }),
            snippet!("Float::floor", {
                use ricemath_arch_geom::Float;

                let value = Float::floor(2.7_f64);
                println!("{value:?}");
            }),
            snippet!("Float::ceil", {
                use ricemath_arch_geom::Float;

                let value = Float::ceil(2.1_f64);
                println!("{value:?}");
            }),
            snippet!("Float::to_count", {
                use ricemath_arch_geom::Float;

                let value = Float::to_count(16.0_f64);
                println!("{value:?}");
            }),
            snippet!("Float::is_nan", {
                use ricemath_arch_geom::Float;

                let value = Float::is_nan(f64::NAN);
                println!("{value:?}");
            }),
            snippet!("Float::is_finite", {
                use ricemath_arch_geom::Float;

                let value = Float::is_finite(1.5_f64);
                println!("{value:?}");
            }),
        ]
    }
}

/// The fenced blocks of the README: the language and the text of each.
fn readme_blocks(readme: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, Vec<&str>)> = None;
    for line in readme.lines() {
        if let Some(language) = line.strip_prefix("```") {
            match open.take() {
                Some((language, lines)) => blocks.push((language, lines.join("\n"))),
                None => open = Some((language.to_string(), Vec::new())),
            }
        } else if let Some((_, lines)) = open.as_mut() {
            lines.push(line);
        }
    }
    blocks
}

fn squash(text: &str) -> String {
    // A call broken over lines in the README has a trailing comma before ")" (the rustfmt way).
    let squashed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    squashed.replace(",)", ")")
}

#[test]
fn readme_examples_run_and_print_the_block_after_them() {
    // Given each Rust block of README.md, when its tested copy runs, then it prints the next block.
    let readme = include_str!("../README.md");
    let blocks = readme_blocks(readme);
    let examples = readme_examples::all();
    let mut found = 0;
    for (at, (language, code)) in blocks.iter().enumerate() {
        if language != "rust" {
            continue;
        }
        let wanted = squash(code);
        let example = examples
            .iter()
            .find(|e| {
                let tested = e.code.strip_prefix('{').and_then(|c| c.strip_suffix('}'));
                squash(tested.unwrap_or(e.code)) == wanted
            })
            .unwrap_or_else(|| panic!("no tested copy of the README block {at}:\n{code}"));
        let (next_language, printed) = &blocks[at + 1];
        assert_eq!(next_language, "text", "{}: no printed result", example.name);
        assert_eq!(
            &readme_examples::output(example),
            &format!("{printed}\n"),
            "{}",
            example.name
        );
        found += 1;
    }
    assert_eq!(found, examples.len(), "each tested copy has a README block");
}

#[test]
fn readme_examples_write_their_printed_results() {
    // Given the tested copies, when they run, then their printed results are saved under target/.
    use core::fmt::Write;
    let mut text = String::new();
    for example in readme_examples::all() {
        writeln!(
            text,
            "=== {}\n{}",
            example.name,
            readme_examples::output(&example)
        )
        .unwrap();
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target/readme_examples.txt");
    assert_ne!(text, "");
    // The file is a help for the person who writes README.md; a missing target folder is no error.
    let _ = std::fs::write(path, text);
}
