//! Builds the pinned text of the plain API: every public Rust signature read from `src/`, every
//! function line of the C header, and the result bits of each public scalar function.

use ricemath_arch_geom::{Error, Float, pitch, ramp, roof, volume};
use std::fs;
use std::path::Path;

/// One scalar function with its argument points.
struct Scalar {
    name: &'static str,
    points: &'static [&'static [f64]],
}

const SCALARS: &[Scalar] = &[
    Scalar {
        name: "pitch_angle",
        points: &[&[3.0, 12.0], &[7.5, 10.0], &[1.25, 0.8]],
    },
    Scalar {
        name: "pitch_from_angle",
        points: &[&[0.25], &[0.6], &[1.1]],
    },
    Scalar {
        name: "slope_factor",
        points: &[&[0.25], &[0.75], &[1.5]],
    },
    Scalar {
        name: "rafter_length",
        points: &[&[12.0, 0.25], &[9.5, 0.6], &[4.0, 1.1]],
    },
    Scalar {
        name: "prismoidal_volume",
        points: &[
            &[10.0, 12.0, 14.0, 30.0],
            &[2.5, 3.0, 4.5, 8.0],
            &[100.0, 90.0, 80.0, 5.5],
        ],
    },
    Scalar {
        name: "average_end_area_volume",
        points: &[&[10.0, 14.0, 30.0], &[2.5, 4.5, 8.0], &[100.0, 80.0, 5.5]],
    },
    Scalar {
        name: "frustum_volume",
        points: &[&[4.0, 9.0, 3.0], &[1.5, 2.5, 7.0], &[20.0, 5.0, 2.2]],
    },
    Scalar {
        name: "cone_frustum_volume",
        points: &[&[2.0, 3.0, 4.0], &[0.5, 1.5, 6.0], &[8.0, 2.0, 1.1]],
    },
    Scalar {
        name: "spherical_cap_volume",
        points: &[&[5.0, 2.0], &[1.5, 0.7], &[10.0, 9.0]],
    },
    Scalar {
        name: "roof_surface_area",
        points: &[&[100.0, 0.25], &[37.5, 0.6], &[12.0, 1.1]],
    },
    Scalar {
        name: "gable_end_area",
        points: &[&[20.0, 0.25], &[7.5, 0.6], &[3.0, 1.1]],
    },
    Scalar {
        name: "resultant_slope",
        points: &[&[0.05, 0.02], &[0.08, 0.0], &[0.1, 0.07]],
    },
];

trait Bits: Float {
    fn hex(self) -> String;
}
impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn call<T: Bits>(name: &str, a: &[T]) -> Option<Result<T, Error>> {
    let at = |i: usize| a.get(i).copied().unwrap_or_else(|| T::from_u32(0));
    Some(match name {
        "pitch_angle" => pitch::pitch_angle(at(0), at(1)),
        "pitch_from_angle" => pitch::pitch_from_angle(at(0)),
        "slope_factor" => pitch::slope_factor(at(0)),
        "rafter_length" => pitch::rafter_length(at(0), at(1)),
        "prismoidal_volume" => volume::prismoidal_volume(at(0), at(1), at(2), at(3)),
        "average_end_area_volume" => volume::average_end_area_volume(at(0), at(1), at(2)),
        "frustum_volume" => volume::frustum_volume(at(0), at(1), at(2)),
        "cone_frustum_volume" => volume::cone_frustum_volume(at(0), at(1), at(2)),
        "spherical_cap_volume" => volume::spherical_cap_volume(at(0), at(1)),
        "roof_surface_area" => roof::roof_surface_area(at(0), at(1)),
        "gable_end_area" => roof::gable_end_area(at(0), at(1)),
        "resultant_slope" => ramp::resultant_slope(at(0), at(1)),
        _ => return None,
    })
}

fn value_lines<T: Bits>(kind: &str, out: &mut Vec<String>) {
    for s in SCALARS {
        for p in s.points {
            let args: Vec<T> = p.iter().map(|v| T::from_f64(*v)).collect();
            let shown: Vec<String> = args.iter().map(|v| v.hex()).collect();
            let result = match call(s.name, &args) {
                Some(Ok(v)) => v.hex(),
                Some(Err(_)) => "error".to_string(),
                None => "unknown".to_string(),
            };
            out.push(format!(
                "val|{kind}|{}|{}|{result}",
                s.name,
                shown.join(",")
            ));
        }
    }
}

fn rust_files(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        // Generated forms inherit the documentation and coverage of their plain function.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "simd") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn signature_lines(out: &mut Vec<String>) {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    files.sort();
    for f in files {
        let text = fs::read_to_string(&f).unwrap_or_default();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("pub fn ") {
            let line_start = rest
                .get(..i)
                .and_then(|h| h.rfind('\n'))
                .map_or(0, |n| n + 1);
            let before = rest.get(line_start..i).unwrap_or("");
            let tail = rest.get(i..).unwrap_or("");
            let end = tail.find('{').unwrap_or(tail.len());
            let sig = tail
                .get(..end)
                .unwrap_or("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let name = sig
                .trim_start_matches("pub fn ")
                .split(['<', '('])
                .next()
                .unwrap_or("");
            if before.trim().is_empty() {
                out.push(format!("sig|{f}|{name}|{sig}"));
            }
            rest = tail.get(7..).unwrap_or("");
        }
    }
}

fn header_lines(out: &mut Vec<String>) {
    let text = fs::read_to_string("capi/include/ricemath_archgeom.h").unwrap_or_default();
    for line in text.lines() {
        if let Some(i) = line.find(" rm_archgeom_") {
            if line.ends_with(");") && !line.starts_with("typedef") && !line.starts_with('#') {
                let name = line
                    .get(i + 1..)
                    .unwrap_or("")
                    .split('(')
                    .next()
                    .unwrap_or("");
                out.push(format!("hdr|{name}|{line}"));
            }
        }
    }
}

/// The whole pinned text, one record per line, in a fixed order.
fn build() -> Vec<String> {
    let mut out = Vec::new();
    signature_lines(&mut out);
    header_lines(&mut out);
    value_lines::<f64>("f64", &mut out);
    value_lines::<f32>("f32", &mut out);
    out
}

const HEADER: &str = "# Pinned plain API. Rewrite with: cargo test --offline --locked -j 2 --test plain_api_write -- --ignored\n# Lines: sig|file|name|signature, hdr|name|declaration, val|type|name|argument bits|result bits.\n";

/// The whole data file as the sources give it now.
pub(crate) fn render() -> String {
    let mut text = String::from(HEADER);
    for line in build() {
        text.push_str(&line);
        text.push('\n');
    }
    text
}
