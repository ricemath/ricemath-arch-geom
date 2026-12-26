//! The C exports `rm_archgeom_stair_design` and `rm_archgeom_roof_areas` give the worked
//! examples, the same bits as the Rust functions, and the error of the package.
#![cfg(test)]
use ricemath_arch_geom::StairLimits;
use ricemath_arch_geom::whole_task::{RoofKind, roof_areas, stair_design};
use ricemath_arch_geom_capi as c;

fn zero<R>() -> R {
    // SAFETY: the result and detail structs are plain numbers, so all-zero is valid.
    unsafe { core::mem::zeroed() }
}

fn field(d: &c::RmArchgeomErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .map(|v| v.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}

const LIM: c::RmArchgeomStairLimits<f64> = c::RmArchgeomStairLimits {
    riser_min: 150.0,
    riser_max: 190.0,
    tread_min: 250.0,
    tread_max: 320.0,
    step_sum_min: 590.0,
    step_sum_max: 650.0,
};

fn design(
    rise: f64,
    riser: f64,
    tread: f64,
    oh: f64,
    mc: f64,
) -> (
    i32,
    c::RmArchgeomStairDesignResult<f64>,
    c::RmArchgeomErrorDetail,
) {
    let mut out = zero();
    let mut d = zero();
    // SAFETY: valid limits, output and detail pointers.
    let code = unsafe {
        c::rm_archgeom_stair_design(rise, riser, tread, &LIM, oh, mc, &raw mut out, &raw mut d)
    };
    (code, out, d)
}

fn roof(
    kind: i32,
    l: f64,
    w: f64,
    p: f64,
    o: f64,
) -> (
    i32,
    c::RmArchgeomRoofAreasResult<f64>,
    c::RmArchgeomErrorDetail,
) {
    let mut out = zero();
    let mut d = zero();
    // SAFETY: valid output and detail pointers.
    let code = unsafe { c::rm_archgeom_roof_areas(kind, l, w, p, o, &raw mut out, &raw mut d) };
    (code, out, d)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} vs {b}");
}

// Given the worked stair examples, when C is called, then fields agree and match Rust bits.
#[test]
fn stair_design_examples_and_bits() {
    let (code, o, _) = design(2800.0, 175.0, 280.0, 2500.0, 2000.0);
    assert_eq!(code, 0);
    assert_eq!(
        (o.risers, o.treads, o.all_ok, o.has_opening_start),
        (16, 15, 1, 1)
    );
    close(o.riser, 175.0);
    close(o.total_run, 4200.0);
    close(o.angle, 0.558_599_315_344);
    close(o.nosing_line, 4_952.840_094_33);
    close(o.step_sum, 630.0);
    close(o.opening_start, 750.0);
    let lim: StairLimits<f64> = StairLimits {
        riser_min: 150.0,
        riser_max: 190.0,
        tread_min: 250.0,
        tread_max: 320.0,
        step_sum_min: 590.0,
        step_sum_max: 650.0,
    };
    let r = stair_design(2800.0, 175.0, 280.0, &lim, 2500.0, 2000.0).unwrap();
    assert_eq!(o.angle.to_bits(), r.layout.angle.to_bits());
    assert_eq!(o.nosing_line.to_bits(), r.layout.nosing_line.to_bits());
    assert_eq!(
        o.opening_start.to_bits(),
        r.opening_start.unwrap().to_bits()
    );
    let (code, o, _) = design(3000.0, 190.0, 250.0, 2700.0, 2000.0);
    assert_eq!(code, 0);
    assert_eq!(o.risers, 16);
    close(o.riser, 187.5);
    close(o.total_run, 3750.0);
    close(o.angle, 0.643_501_108_793);
    close(o.nosing_line, 4687.5);
    close(o.step_sum, 625.0);
    close(o.opening_start, 875.0);
}

// Given the worked roof examples, when C is called, then fields agree and match Rust bits.
#[test]
fn roof_areas_examples_and_bits() {
    let (code, o, _) = roof(c::RM_ARCHGEOM_ROOF_GABLE, 10.0, 8.0, 0.5, 0.5);
    assert_eq!(code, 0);
    close(o.plan_area, 99.0);
    close(o.roof_area, 110.685_364_886);
    close(o.eave_length, 22.0);
    close(o.ridge_length, 11.0);
    close(o.rake_length, 20.124_611_797_5);
    assert_eq!(o.hip_length, 0.0);
    close(o.gable_wall_area, 16.0);
    close(o.rise, 2.25);
    close(o.rafter_length, 5.031_152_949_37);
    let r = roof_areas(RoofKind::Gable, 10.0, 8.0, 0.5, 0.5).unwrap();
    assert_eq!(o, c::RmArchgeomRoofAreasResult::from(r));
    let (code, o, _) = roof(c::RM_ARCHGEOM_ROOF_HIP, 12.0, 8.0, 0.75, 0.5);
    assert_eq!(code, 0);
    close(o.roof_area, 146.25);
    close(o.hip_length, 28.814_059_068_4);
    close(o.eave_length, 44.0);
    close(o.ridge_length, 4.0);
    close(o.rafter_length, 5.625);
    assert_eq!(o.rake_length, 0.0);
    let r = roof_areas(RoofKind::Hip, 12.0, 8.0, 0.75, 0.5).unwrap();
    assert_eq!(o, c::RmArchgeomRoofAreasResult::from(r));
}

// Given invalid inputs, when C is called, then the code and the detail name the argument.
#[test]
fn errors_name_the_argument() {
    let (code, _, d) = design(2800.0, 175.0, 280.0, f64::NAN, 2000.0);
    assert_ne!(code, 0);
    assert_eq!(code & 255, 1);
    assert_eq!(field(&d), "opening_height");
    let (code, _, d) = design(2800.0, 175.0, 280.0, 2500.0, 3000.0);
    assert_eq!((code, field(&d).as_str()), (1 + 256 * 6, "min_clear"));
    let (code, _, d) = roof(c::RM_ARCHGEOM_ROOF_GABLE, 10.0, 8.0, f64::INFINITY, 0.5);
    assert_ne!(code, 0);
    assert_eq!(field(&d), "pitch");
    let (code, _, d) = roof(7, 10.0, 8.0, 0.5, 0.5);
    assert_eq!((code, field(&d).as_str()), (1 + 256, "kind"));
    let (code, _, d) = roof(c::RM_ARCHGEOM_ROOF_HIP, 6.0, 8.0, 0.5, 0.5);
    assert_eq!((code, field(&d).as_str()), (1 + 256 * 2, "length"));
}

// Given a null pointer, when C is called, then the null pointer code names its place.
#[test]
fn null_pointers_are_refused() {
    let mut out = zero::<c::RmArchgeomStairDesignResult<f64>>();
    let mut d = zero::<c::RmArchgeomErrorDetail>();
    // SAFETY: the null limits is the case under test; the others are valid.
    let code = unsafe {
        c::rm_archgeom_stair_design(
            2800.0,
            175.0,
            280.0,
            core::ptr::null(),
            2500.0,
            2000.0,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((code, field(&d).as_str()), (3 + 256 * 4, "limits"));
    let mut d = zero::<c::RmArchgeomErrorDetail>();
    // SAFETY: the null output is the case under test.
    let code = unsafe {
        c::rm_archgeom_roof_areas(0, 10.0, 8.0, 0.5, 0.5, core::ptr::null_mut(), &raw mut d)
    };
    assert_eq!((code, field(&d).as_str()), (3 + 256 * 6, "out"));
}
