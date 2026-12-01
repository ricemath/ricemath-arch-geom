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

    match rafter_length(0.0_f64, 0.5) {
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => println!("failed: {error}"),
        Ok(length) => println!("rafter = {length}"),
    }
    assert!(matches!(
        rafter_length(0.0_f64, 0.5),
        Err(Error::InvalidInput { name: "run", .. })
    ));
}

#[test]
fn guide_stair_layout_block_1() {
    use ricemath_arch_geom::{StairLimits, stair_check, stair_layout};

    // Total rise 2800 mm, largest riser 175 mm, tread 280 mm.
    let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
    println!(
        "{} risers of {} mm, {} treads",
        flight.risers, flight.riser, flight.treads
    );
    println!(
        "run {} mm, step sum {} mm",
        flight.total_run, flight.step_sum
    );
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
    println!("all ok: {}", check.all_ok());
    assert!(check.all_ok());
}

#[test]
fn guide_stair_layout_block_2() {
    use ricemath_arch_geom::{Error, stair_layout};

    match stair_layout(-1.0_f64, 175.0, 280.0) {
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => println!("failed: {error}"),
        Ok(flight) => println!("{} risers", flight.risers),
    }
    assert!(matches!(
        stair_layout(-1.0_f64, 175.0, 280.0),
        Err(Error::InvalidInput {
            name: "total_rise",
            ..
        })
    ));
}

#[test]
fn guide_ramp_layout_block_1() {
    use ricemath_arch_geom::{ramp_check, ramp_layout};

    // Total rise 1.2 m, slope 0.1 (rise / run), at most 0.6 m of rise per run, landing 1.5 m.
    let ramp = ramp_layout(1.2_f64, 0.1, 0.6, 1.5).unwrap();
    println!("{} runs, run length {} m", ramp.runs, ramp.run_length);
    println!(
        "slope length {} m, total length {} m",
        ramp.slope_length, ramp.total_length
    );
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

    match ramp_layout(1.2_f64, 0.0, 0.6, 1.5) {
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => println!("failed: {error}"),
        Ok(ramp) => println!("{} runs", ramp.runs),
    }
    assert!(matches!(
        ramp_layout(1.2_f64, 0.0, 0.6, 1.5),
        Err(Error::InvalidInput {
            name: "max_slope",
            ..
        })
    ));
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
    println!("volume {v} m3");
    assert!((v - 24.0).abs() < 1e-12);
}

#[test]
fn guide_polygon_area_block_2() {
    use ricemath_arch_geom::{Error, polygon_props};

    let line = [[0.0_f64, 0.0], [1.0, 1.0], [2.0, 2.0]];
    match polygon_props(&line) {
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => println!("failed: {error}"),
        Ok(p) => println!("area {}", p.area),
    }
    assert!(matches!(
        polygon_props(&line),
        Err(Error::InvalidInput {
            name: "vertices",
            ..
        })
    ));
}
