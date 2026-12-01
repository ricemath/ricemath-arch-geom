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
    for suffix in readme.split("](docs/guide/").skip(1) {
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
fn guide_volume_of_prismoid_frustum_and_spherical_cap_block_2() {
    use ricemath_arch_geom::{Error, spherical_cap_volume};

    let err = spherical_cap_volume(1.0_f64, 3.0).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "height", .. }));
    assert_eq!(spherical_cap_volume(1.0_f64, 0.0).unwrap(), 0.0);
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
fn guide_hip_and_valley_length_and_roof_area_block_2() {
    use ricemath_arch_geom::{Error, hip_valley, roof_surface_area};

    let err = hip_valley(3.0_f64, 0.0, 0.5).unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidInput {
            name: "pitch_a",
            ..
        }
    ));
    assert_eq!(roof_surface_area(12.0_f64, 0.0).unwrap(), 12.0);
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
fn guide_sun_shadow_angles_overhang_and_fin_shading_block_2() {
    use ricemath_arch_geom::{Error, overhang_projection};

    let err = overhang_projection(0.0_f64, 2.0, 0.0, 0.5).unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidInput {
            name: "vertical_angle",
            ..
        }
    ));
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
fn guide_circular_arc_radius_from_chord_and_rise_block_2() {
    use ricemath_arch_geom::{Error, arc_from_chord_rise, arc_from_radius_angle};

    let err = arc_from_chord_rise(2.0_f64, 0.0).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "rise", .. }));
    assert!(arc_from_radius_angle(1.0_f64, core::f64::consts::TAU).is_err());
}
