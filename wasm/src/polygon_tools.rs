//! Owned buffers for the core polygon tools; no host callbacks cross the ABI.
use crate::{Fault, rings, vertices};
use ricemath_arch_geom::{Error, Float, PolygonToolsError};
use ricemath_arch_geom_capi as capi;

fn fault(error: PolygonToolsError, arguments: &[&[&str]]) -> Fault {
    let error = match error {
        PolygonToolsError::Geometry(e) => e,
        PolygonToolsError::Disconnected => Error::InvalidInput {
            name: "vertices",
            reason: "cut has multiple components or a degenerate boundary",
        },
        _ => return Fault::BadCall("polygon buffer failure"),
    };
    Fault::Core(capi::fault_of(&error, arguments))
}
fn packed<T: Float>(points: &[[T; 2]], count: usize) -> Vec<f64> {
    let mut result = vec![f64::from(u32::try_from(count).unwrap_or(u32::MAX))];
    result.extend(points.iter().take(count).flatten().map(|v| v.to_f64()));
    result
}
pub(crate) fn triangulate<T: Float>(args: &[T]) -> Result<Vec<f64>, Fault> {
    let v = vertices(args)?;
    let mut out = vec![[0; 3]; v.len().saturating_sub(2)];
    let n = ricemath_arch_geom::polygon_triangulate(&v, &mut out, &mut vec![0; v.len()])
        .map_err(|e| fault(e, &[&["vertices"]]))?;
    let mut result = vec![f64::from(u32::try_from(n).unwrap_or(u32::MAX))];
    for triangle in out.iter().take(n) {
        result.extend(
            triangle
                .iter()
                .map(|&i| f64::from(u32::try_from(i).unwrap_or(u32::MAX))),
        );
    }
    Ok(result)
}
pub(crate) fn half_plane<T: Float>(args: &[T]) -> Result<Vec<f64>, Fault> {
    let split = args
        .len()
        .checked_sub(4)
        .ok_or(Fault::BadCall("missing line"))?;
    let (points, line) = args.split_at(split);
    let [ax, ay, bx, by] = line else {
        return Err(Fault::BadCall("missing line"));
    };
    let v = vertices(points)?;
    let mut out = vec![[T::ZERO; 2]; v.len().saturating_mul(2)];
    let n = ricemath_arch_geom::polygon_clip_half_plane(&v, [*ax, *ay], [*bx, *by], &mut out)
        .map_err(|e| fault(e, &[&["vertices"], &["line_start"], &["line_end"]]))?;
    Ok(packed(&out, n))
}
pub(crate) fn convex<T: Float>(args: &[T]) -> Result<Vec<f64>, Fault> {
    let r = rings(args)?;
    let [v, clip] = r.as_slice() else {
        return Err(Fault::BadCall("needs two rings"));
    };
    let mut out = vec![[T::ZERO; 2]; v.len()];
    let mut a = out.clone();
    let mut b = out.clone();
    loop {
        match ricemath_arch_geom::polygon_clip_convex(v, clip, &mut out, &mut a, &mut b) {
            Ok(n) => return Ok(packed(&out, n)),
            Err(PolygonToolsError::BufferTooSmall { name, needed }) => {
                if needed > super::MAX_VALUES / 2 {
                    return Err(Fault::BadCall("polygon too large"));
                }
                let buffer = match name {
                    "output" => &mut out,
                    "scratch_a" => &mut a,
                    "scratch_b" => &mut b,
                    _ => return Err(Fault::BadCall("unknown polygon buffer")),
                };
                buffer.resize(needed, [T::ZERO; 2]);
            }
            Err(error) => return Err(fault(error, &[&["vertices"], &["clip"]])),
        }
    }
}
