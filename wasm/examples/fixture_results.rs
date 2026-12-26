//! Emit native numbered-call results for every committed fixture row.
use core::error::Error;
use ricemath_arch_geom::Float;
use ricemath_arch_geom_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn Error>>;

macro_rules! files {
    ($($path:literal),* $(,)?) => { [$(
        (include_str!(concat!("../../tests/", $path, ".tsv")),
         include_str!(concat!("../../tests/", $path, "_f32.tsv"))),
    )*] };
}
const FILES: [(&str, &str); 12] = files![
    "fixtures/cases",
    "data/curved_ramp",
    "data/finite_overhang",
    "data/polygon_holes",
    "data/roof_corner",
    "data/spiral_stair",
    "data/grid_volume",
    "data/stair_winder",
    "data/stair_headroom",
    "data/rust/rafter_cuts",
    "data/rust/framing",
    "data/rust/shade_window",
];

/// Files with one table for both precisions: the status column is the same, the values are re-run.
const SHARED: [&str; 5] = [
    include_str!("../../tests/data/whole_task.tsv"),
    include_str!("../../tests/data/polygon_tools/polygon_clip_half_plane.tsv"),
    include_str!("../../tests/data/polygon_tools/polygon_clip_convex.tsv"),
    include_str!("../../tests/data/polygon_tools/polygon_offset.tsv"),
    include_str!("../../tests/data/polygon_tools/polygon_triangulate.tsv"),
];

/// Packs the `ring;other` arguments of the polygon tool tables into the numbered-call layout.
fn tool_arguments(name: &str, text: &str) -> Result<Vec<f64>> {
    let (ring, other) = text
        .split_once(';')
        .ok_or("missing ';' in tool arguments")?;
    let ring = numbers(ring)?;
    let other = numbers(other)?;
    let counted = |v: &[f64]| -> Result<Vec<f64>> {
        let mut packed = vec![f64::from(u32::try_from(v.len() / 2)?)];
        packed.extend_from_slice(v);
        Ok(packed)
    };
    Ok(match name {
        "polygon_clip_half_plane" | "polygon_offset" => [other, ring].concat(),
        "polygon_clip_convex" => [counted(&ring)?, counted(&other)?].concat(),
        _ => ring,
    })
}

fn numbers(text: &str) -> Result<Vec<f64>> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse().map_err(Into::into))
        .collect()
}

fn arguments(name: &str, text: &str) -> Result<Vec<f64>> {
    if name.starts_with("polygon_clip_") || matches!(name, "polygon_offset" | "polygon_triangulate")
    {
        return tool_arguments(name, text);
    }
    if name == "polygon_with_holes_props" {
        let mut packed = Vec::new();
        for ring in text.split(';') {
            let values = numbers(ring)?;
            let count = u32::try_from(values.len() / 2)?;
            if values.len() % 2 != 0 {
                return Err("incomplete fixture vertex".into());
            }
            packed.push(f64::from(count));
            packed.extend(values);
        }
        return Ok(packed);
    }
    let mut values = numbers(text)?;
    if matches!(name, "polygon_props" | "polygon_volume_under_plane") {
        let prefix = usize::from(name == "polygon_volume_under_plane") * 3;
        if values.len().saturating_sub(prefix) % 2 != 0 {
            values.pop();
        }
    }
    if name == "finite_overhang_shade" {
        let [
            projection,
            width,
            height,
            gap,
            left,
            right,
            vertical,
            horizontal,
        ] = values.as_slice()
        else {
            return Err("invalid finite overhang fixture arguments".into());
        };
        return Ok(vec![
            *projection,
            *gap,
            *left,
            *right,
            *width,
            *height,
            *vertical,
            *horizontal,
        ]);
    }
    if name == "overhang_fins_shade" {
        // The fixture row has the window grid layout: keep the nine arguments of the call.
        let [a, b, c, d, e, f, g, _, _, _, _, h, i] = values.as_slice() else {
            return Err("invalid fins fixture arguments".into());
        };
        return Ok(vec![*a, *b, *c, *d, *e, *f, *g, *h, *i]);
    }
    Ok(values)
}

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn outcome(result: &core::result::Result<(), Fault>, expected: &str) -> Result<(i32, String)> {
    let (code, field) = match result {
        Ok(()) => (0, String::new()),
        Err(Fault::BadCall(reason)) => return Err(format!("BadCall: {reason}").into()),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let bytes: Vec<_> = detail
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| v.to_ne_bytes()[0])
                .collect();
            (detail.code, String::from_utf8(bytes)?)
        }
    };
    let actual = match code & 255 {
        0 => "-".into(),
        1 => format!("InvalidInput:{field}"),
        2 => "NotFinite".into(),
        _ => return Err(format!("unexpected status {code}").into()),
    };
    if actual != expected {
        return Err(format!("expected {expected}, got {actual}").into());
    }
    Ok((code, if field.is_empty() { "-".into() } else { field }))
}

fn replay<T: Float>(text: &str, precision: &str, out: &mut impl Write) -> Result<usize> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some("function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx") {
        return Err("invalid fixture header".into());
    }
    let mut count = 0;
    for line in lines {
        let columns: Vec<_> = line.split('\t').collect();
        let [name, method, label, args, _, error, _, _, _, _] = columns.as_slice() else {
            return Err(format!("invalid fixture row {line}").into());
        };
        if *method != "-" {
            return Err(format!("unexpected method {method}").into());
        }
        let id = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
            .ok_or_else(|| format!("unknown fixture function {name}"))?;
        let args = arguments(name, args)?;
        let renamed;
        let error = if *name == "overhang_fins_shade" {
            // The single window call names its fields width and height.
            renamed = error
                .replace(":window_width", ":width")
                .replace(":window_height", ":height");
            renamed.as_str()
        } else {
            error
        };
        let mut values = Vec::new();
        let result = call::<T>(u32::try_from(id)?, &args, &mut values);
        let (status, field) =
            outcome(&result, error).map_err(|e| format!("{precision} {name} {label}: {e}"))?;
        writeln!(
            out,
            "R\t{precision}\t{id}\t{label}\t{}\t{}\t{status}\t{field}",
            bits(&args),
            bits(&values)
        )?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    for (wide, narrow) in FILES {
        count += replay::<f64>(wide, "f64", &mut out)?;
        count += replay::<f32>(narrow, "f32", &mut out)?;
    }
    for text in SHARED {
        count += replay::<f64>(text, "f64", &mut out)?;
        count += replay::<f32>(text, "f32", &mut out)?;
    }
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
