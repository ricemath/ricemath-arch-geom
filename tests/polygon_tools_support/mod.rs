//! Replay independently generated rational O and numpy X polygon-tool references.
use ricemath_arch_geom::{
    Float, polygon_clip_convex, polygon_clip_half_plane, polygon_props, polygon_triangulate,
};
pub(crate) fn replay<T: Float>(text: &str) {
    let mut checked = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let rings: Vec<Vec<[T; 2]>> = f[3]
            .split(';')
            .map(|r| {
                let values: Vec<T> = r
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|x| T::from_f64(x.parse().unwrap()))
                    .collect();
                values.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
            })
            .collect();
        let mut output = [[T::ZERO; 2]; 32];
        let values = match f[0] {
            "polygon_triangulate" => {
                let mut triangles = [[0; 3]; 32];
                let n = polygon_triangulate(&rings[0], &mut triangles, &mut [0; 32]).unwrap();
                let mut total = T::ZERO;
                for &[a, b, c] in &triangles[..n] {
                    total = total
                        + polygon_props(&[rings[0][a], rings[0][b], rings[0][c]])
                            .unwrap()
                            .area;
                }
                vec![T::from_f64(f64::from(u32::try_from(n).unwrap())), total]
            }
            function => {
                let n = if function == "polygon_clip_half_plane" {
                    polygon_clip_half_plane(&rings[0], rings[1][0], rings[1][1], &mut output)
                        .unwrap()
                } else {
                    polygon_clip_convex(
                        &rings[0],
                        &rings[1],
                        &mut output,
                        &mut [[T::ZERO; 2]; 32],
                        &mut [[T::ZERO; 2]; 32],
                    )
                    .unwrap()
                };
                let mut values = vec![T::from_f64(f64::from(u32::try_from(n).unwrap()))];
                values.extend(output[..n].iter().flatten());
                values
            }
        };
        let got = values[f[4].parse::<usize>().unwrap()].to_f64();
        let oracle: f64 = f[6].parse().unwrap();
        let coarse: f64 = f[9].parse().unwrap();
        let bound =
            f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
        assert!((got - oracle).abs() <= bound, "{line}: O got {got}");
        assert!(
            (got - coarse).abs() <= bound + (oracle - coarse).abs(),
            "{line}: X got {got}"
        );
        checked += 1;
    }
    assert!(checked > 0);
}
