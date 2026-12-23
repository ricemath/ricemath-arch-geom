//! C exports of triangulation and clipping against the reference files of tests/data, read in place.
#![cfg(test)]
use ricemath_arch_geom_capi as c;
use std::collections::BTreeMap;

const FILES: [(&str, &str); 3] = [
    (
        "polygon_triangulate",
        include_str!("../../tests/data/polygon_tools/polygon_triangulate.tsv"),
    ),
    (
        "polygon_clip_half_plane",
        include_str!("../../tests/data/polygon_tools/polygon_clip_half_plane.tsv"),
    ),
    (
        "polygon_clip_convex",
        include_str!("../../tests/data/polygon_tools/polygon_clip_convex.tsv"),
    ),
];

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

type Case = (String, Vec<Vec<f64>>, BTreeMap<usize, f64>);

fn cases(text: &str) -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let rings: Vec<Vec<f64>> = f[3]
            .split(';')
            .filter(|r| !r.is_empty())
            .map(|r| r.split(',').map(|x| x.parse().unwrap()).collect())
            .collect();
        let key = f[2].to_string();
        if out.last().is_none_or(|l| l.0 != key) {
            out.push((key, rings, BTreeMap::new()));
        }
        out.last_mut()
            .unwrap()
            .2
            .insert(f[4].parse().unwrap(), f[6].parse().unwrap());
    }
    out
}

fn area(p: &[f64]) -> f64 {
    let n = p.len() / 2;
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            p[2 * i] * p[2 * j + 1] - p[2 * j] * p[2 * i + 1]
        })
        .sum::<f64>()
        / 2.0
}

macro_rules! suite {
    ($t:ty, $n1:ident, $n2:ident, $n3:ident, $tri:ident, $half:ident, $conv:ident) => {
        // Given the reference rows, when each C export runs, then counts, coordinates and areas agree.
        #[test]
        fn $n1() {
            let tol = |o: f64| 16.0 * f64::from(<$t>::EPSILON) * o.abs().max(1.0);
            let file = "polygon_triangulate";
            let text = FILES.iter().find(|f| f.0 == file).unwrap().1;
            for (case, rings, expect) in cases(text) {
                let v: Vec<$t> = rings[0]
                    .iter()
                    .map(|&x| x.to_string().parse::<$t>().unwrap())
                    .collect();
                let n = v.len() / 2;
                let mut count = 99usize;
                let mut result = vec![0.0f64];
                let mut idx = vec![0usize; 3 * n];
                let mut scratch = vec![0usize; n];
                // SAFETY: buffers are live and sized as documented.
                let code = unsafe {
                    c::$tri(
                        v.as_ptr(),
                        n,
                        idx.as_mut_ptr(),
                        n - 2,
                        scratch.as_mut_ptr(),
                        n,
                        &raw mut count,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{case}");
                let sum: f64 = idx[..3 * count]
                    .chunks(3)
                    .map(|t| {
                        let p: Vec<f64> = t
                            .iter()
                            .flat_map(|&i| [f64::from(v[2 * i]), f64::from(v[2 * i + 1])])
                            .collect();
                        area(&p).abs()
                    })
                    .sum();
                result = vec![num(count), sum];

                for (&i, &o) in &expect {
                    let y = *result.get(i).unwrap_or(&0.0);
                    assert!(
                        (y - o).abs() <= tol(o),
                        "{file} {case} index {i}: {y} vs {o}"
                    );
                }
            }
        }
        #[test]
        fn $n2() {
            let tol = |o: f64| 16.0 * f64::from(<$t>::EPSILON) * o.abs().max(1.0);
            let file = "polygon_clip_half_plane";
            let text = FILES.iter().find(|f| f.0 == file).unwrap().1;
            for (case, rings, expect) in cases(text) {
                let v: Vec<$t> = rings[0]
                    .iter()
                    .map(|&x| x.to_string().parse::<$t>().unwrap())
                    .collect();
                let n = v.len() / 2;
                let mut count = 99usize;
                let mut result = vec![0.0f64];
                let s: Vec<$t> = rings[1]
                    .iter()
                    .map(|&x| x.to_string().parse::<$t>().unwrap())
                    .collect();
                let mut out = vec![<$t>::default(); 2 * (n + 2)];
                // SAFETY: buffers are live and sized as documented.
                let code = unsafe {
                    c::$half(
                        v.as_ptr(),
                        n,
                        s.as_ptr(),
                        s[2..].as_ptr(),
                        out.as_mut_ptr(),
                        n + 2,
                        &raw mut count,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{case}");
                result.extend(out[..2 * count].iter().map(|&x| f64::from(x)));
                result[0] = num(count);

                for (&i, &o) in &expect {
                    let y = *result.get(i).unwrap_or(&0.0);
                    assert!(
                        (y - o).abs() <= tol(o),
                        "{file} {case} index {i}: {y} vs {o}"
                    );
                }
            }
        }
        #[test]
        fn $n3() {
            let tol = |o: f64| 16.0 * f64::from(<$t>::EPSILON) * o.abs().max(1.0);
            let file = "polygon_clip_convex";
            let text = FILES.iter().find(|f| f.0 == file).unwrap().1;
            for (case, rings, expect) in cases(text) {
                let v: Vec<$t> = rings[0]
                    .iter()
                    .map(|&x| x.to_string().parse::<$t>().unwrap())
                    .collect();
                let n = v.len() / 2;
                let mut count = 99usize;
                let mut result = vec![0.0f64];
                let k: Vec<$t> = rings[1]
                    .iter()
                    .map(|&x| x.to_string().parse::<$t>().unwrap())
                    .collect();
                let m = 2 * (n + k.len() / 2) + 4;
                let mut o = vec![<$t>::default(); m];
                let mut a = vec![<$t>::default(); m];
                let mut b = vec![<$t>::default(); m];
                // SAFETY: buffers are live, separate and sized as documented.
                let code = unsafe {
                    c::$conv(
                        v.as_ptr(),
                        n,
                        k.as_ptr(),
                        k.len() / 2,
                        o.as_mut_ptr(),
                        m / 2,
                        a.as_mut_ptr(),
                        m / 2,
                        b.as_mut_ptr(),
                        m / 2,
                        &raw mut count,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{case}");
                result.extend(o[..2 * count].iter().map(|&x| f64::from(x)));
                result[0] = num(count);

                for (&i, &o) in &expect {
                    let y = *result.get(i).unwrap_or(&0.0);
                    assert!(
                        (y - o).abs() <= tol(o),
                        "{file} {case} index {i}: {y} vs {o}"
                    );
                }
            }
        }
    };
}
suite!(
    f64,
    tri_f64,
    half_f64,
    conv_f64,
    rm_archgeom_polygon_triangulate,
    rm_archgeom_polygon_clip_half_plane,
    rm_archgeom_polygon_clip_convex
);
suite!(
    f32,
    tri_f32,
    half_f32,
    conv_f32,
    rm_archgeom_polygon_triangulate_f32,
    rm_archgeom_polygon_clip_half_plane_f32,
    rm_archgeom_polygon_clip_convex_f32
);

// Given invalid input, when called, then the code names the argument; a buffer error gives the needed length.
#[test]
fn invalid_inputs() {
    let line = [0.0f64, 0.0, 1.0, 1.0, 2.0, 2.0];
    let mut idx = [0usize; 3];
    let mut scratch = [0usize; 3];
    let mut count = 7usize;
    // SAFETY: buffers are live and sized as documented.
    let code = unsafe {
        c::rm_archgeom_polygon_triangulate(
            line.as_ptr(),
            3,
            idx.as_mut_ptr(),
            1,
            scratch.as_mut_ptr(),
            3,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    let tri = [0.0f64, 0.0, 4.0, 0.0, 0.0, 3.0];
    // SAFETY: as above; the output holds no triple, so a buffer error follows.
    let code = unsafe {
        c::rm_archgeom_polygon_triangulate(
            tri.as_ptr(),
            3,
            idx.as_mut_ptr(),
            0,
            scratch.as_mut_ptr(),
            3,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((code & 255, count), (1, 1));
    // SAFETY: a null vertices pointer is rejected before any access.
    let code = unsafe {
        c::rm_archgeom_polygon_triangulate(
            core::ptr::null(),
            3,
            idx.as_mut_ptr(),
            1,
            scratch.as_mut_ptr(),
            3,
            &raw mut count,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 259);
}
