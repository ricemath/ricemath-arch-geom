//! Numbered uncertainty calls: the C `_propagate` exports behind one pair of WebAssembly exports.
//! The arguments are `value, std_dev` pairs in the order of the plain call. The result is, for each
//! output, `value, std_dev, note`, then the gradient of each output (one number for each input).
use super::{RM_ARCHGEOM_WASM_BAD_CALL, STATE, empty_detail};
use ricemath_arch_geom::Float;
use ricemath_arch_geom_capi as capi;

type Call<T> = unsafe extern "C" fn(
    *const capi::RmMeasured<T>,
    *const T,
    *mut capi::RmMeasuredOut<T>,
    *mut T,
    *mut capi::RmArchgeomErrorDetail,
) -> i32;

/// Runs one C propagate export with identity correlation; writes the packed result on success.
fn propagate<T: Float, const N: usize, const K: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    detail: &mut capi::RmArchgeomErrorDetail,
    call: Call<T>,
) -> Result<(), &'static str> {
    if args.len() != 2 * N {
        return Err("wrong argument count");
    }
    let inputs: Vec<capi::RmMeasured<T>> = args
        .chunks_exact(2)
        .filter_map(|c| match c {
            [v, s] => Some(capi::RmMeasured {
                value: T::from_f64(*v),
                std_dev: T::from_f64(*s),
            }),
            _ => None,
        })
        .collect();
    let mut rows = vec![
        capi::RmMeasuredOut {
            value: T::ZERO,
            std_dev: T::ZERO,
            note: 0
        };
        K
    ];
    let mut gradient = vec![T::ZERO; K * N];
    // SAFETY: `inputs` holds N entries, `rows` K outputs and `gradient` K * N numbers; a null
    // correlation means identity; `detail` is a live exclusive record.
    let status = unsafe {
        call(
            inputs.as_ptr(),
            core::ptr::null(),
            rows.as_mut_ptr(),
            gradient.as_mut_ptr(),
            detail,
        )
    };
    if status != 0 {
        return Err("");
    }
    for r in &rows {
        out.extend([r.value.to_f64(), r.std_dev.to_f64(), f64::from(r.note)]);
    }
    out.extend(gradient.iter().map(|g| g.to_f64()));
    Ok(())
}

/// Builds the call of the uncertainty form of each numbered function from its two C exports.
#[rustfmt::skip]
macro_rules! forms {
    ($($id:literal, $n:literal, $k:literal, $wide:path, $narrow:path;)*) => {
        /// Calls the uncertainty form of a numbered function; the error text is empty for a core failure.
        pub(crate) fn dispatch(function: u32, narrow: bool, args: &[f64], out: &mut Vec<f64>, d: &mut capi::RmArchgeomErrorDetail) -> Result<(), &'static str> {
            match function {
                $($id => if narrow { propagate::<f32, $n, $k>(args, out, d, $narrow) } else { propagate::<f64, $n, $k>(args, out, d, $wide) },)*
                _ => Err("this function has no uncertainty form"),
            }
        }
    };
}
#[rustfmt::skip]
forms! {
    0, 2, 1, capi::rm_arch_geom_pitch_angle_propagate, capi::rm_arch_geom_pitch_angle_propagate_f32;
    1, 1, 1, capi::rm_arch_geom_pitch_from_angle_propagate, capi::rm_arch_geom_pitch_from_angle_propagate_f32;
    2, 1, 1, capi::rm_arch_geom_slope_factor_propagate, capi::rm_arch_geom_slope_factor_propagate_f32;
    3, 2, 1, capi::rm_arch_geom_rafter_length_propagate, capi::rm_arch_geom_rafter_length_propagate_f32;
    4, 3, 5, capi::rm_arch_geom_hip_valley_propagate, capi::rm_arch_geom_hip_valley_propagate_f32;
    5, 2, 1, capi::rm_arch_geom_roof_surface_area_propagate, capi::rm_arch_geom_roof_surface_area_propagate_f32;
    6, 2, 1, capi::rm_arch_geom_gable_end_area_propagate, capi::rm_arch_geom_gable_end_area_propagate_f32;
    7, 4, 1, capi::rm_arch_geom_prismoidal_volume_propagate, capi::rm_arch_geom_prismoidal_volume_propagate_f32;
    8, 3, 1, capi::rm_arch_geom_average_end_area_volume_propagate, capi::rm_arch_geom_average_end_area_volume_propagate_f32;
    9, 3, 1, capi::rm_arch_geom_frustum_volume_propagate, capi::rm_arch_geom_frustum_volume_propagate_f32;
    10, 3, 1, capi::rm_arch_geom_cone_frustum_volume_propagate, capi::rm_arch_geom_cone_frustum_volume_propagate_f32;
    11, 2, 1, capi::rm_arch_geom_spherical_cap_volume_propagate, capi::rm_arch_geom_spherical_cap_volume_propagate_f32;
    12, 2, 6, capi::rm_arch_geom_arc_from_chord_rise_propagate, capi::rm_arch_geom_arc_from_chord_rise_propagate_f32;
    13, 2, 6, capi::rm_arch_geom_arc_from_radius_angle_propagate, capi::rm_arch_geom_arc_from_radius_angle_propagate_f32;
    14, 3, 7, capi::rm_arch_geom_stair_layout_propagate, capi::rm_arch_geom_stair_layout_propagate_f32;
    16, 4, 6, capi::rm_arch_geom_ramp_layout_propagate, capi::rm_arch_geom_ramp_layout_propagate_f32;
    20, 3, 3, capi::rm_arch_geom_shadow_angles_propagate, capi::rm_arch_geom_shadow_angles_propagate_f32;
    21, 4, 1, capi::rm_arch_geom_overhang_shade_propagate, capi::rm_arch_geom_overhang_shade_propagate_f32;
    22, 4, 1, capi::rm_arch_geom_overhang_projection_propagate, capi::rm_arch_geom_overhang_projection_propagate_f32;
    23, 4, 1, capi::rm_arch_geom_fin_shade_propagate, capi::rm_arch_geom_fin_shade_propagate_f32;
    25, 4, 4, capi::rm_arch_geom_curved_ramp_slopes_propagate, capi::rm_arch_geom_curved_ramp_slopes_propagate_f32;
    26, 2, 1, capi::rm_arch_geom_resultant_slope_propagate, capi::rm_arch_geom_resultant_slope_propagate_f32;
    27, 4, 5, capi::rm_arch_geom_hip_valley_at_corner_propagate, capi::rm_arch_geom_hip_valley_at_corner_propagate_f32;
    28, 8, 1, capi::rm_arch_geom_finite_overhang_shade_propagate, capi::rm_arch_geom_finite_overhang_shade_propagate_f32;
    29, 4, 7, capi::rm_arch_geom_spiral_stair_layout_propagate, capi::rm_arch_geom_spiral_stair_layout_propagate_f32;
    31, 9, 1, capi::rm_arch_geom_truncated_prism_volume_propagate, capi::rm_arch_geom_truncated_prism_volume_propagate_f32;
    32, 4, 4, capi::rm_arch_geom_winder_tread_propagate, capi::rm_arch_geom_winder_tread_propagate_f32;
    33, 4, 2, capi::rm_arch_geom_flight_clear_height_propagate, capi::rm_arch_geom_flight_clear_height_propagate_f32;
    34, 4, 1, capi::rm_arch_geom_winder_clear_height_propagate, capi::rm_arch_geom_winder_clear_height_propagate_f32;
    35, 4, 1, capi::rm_arch_geom_headroom_opening_start_propagate, capi::rm_arch_geom_headroom_opening_start_propagate_f32;
    36, 5, 5, capi::rm_arch_geom_stair_landings_propagate, capi::rm_arch_geom_stair_landings_propagate_f32;
    37, 2, 4, capi::rm_arch_geom_rafter_cuts_propagate, capi::rm_arch_geom_rafter_cuts_propagate_f32;
    39, 9, 1, capi::rm_arch_geom_overhang_fins_shade_propagate, capi::rm_arch_geom_overhang_fins_shade_propagate_f32;
}

/// Runs an uncertainty call and fills the shared state like `run`.
pub(crate) fn run(function: u32, narrow: bool) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.out.clear();
        s.detail = empty_detail();
        let mut detail = empty_detail();
        let result = if s.valid {
            dispatch(function, narrow, &s.args, &mut s.out, &mut detail)
        } else {
            Err("too many arguments")
        };
        match result {
            Ok(()) => {}
            Err("") => {
                s.out.clear();
                s.detail = detail;
            }
            Err(reason) => {
                s.out.clear();
                s.detail.code = RM_ARCHGEOM_WASM_BAD_CALL;
                for (dst, byte) in s.detail.reason.iter_mut().zip(reason.bytes()) {
                    *dst = core::ffi::c_char::from_ne_bytes([byte]);
                }
            }
        }
        s.detail.code
    })
}
