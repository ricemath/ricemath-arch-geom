# Polygon area, perimeter and centroid (shoelace formula), and volume under a sloped plane

Use `polygon_props` to get the area, signed area, perimeter and centroid of a simple polygon from
its vertices (shoelace or surveyor's formula, Green's theorem). Use `polygon_volume_under_plane`
for the volume between the polygon and a sloped plane above it.

## Compute polygon area and centroid from vertices

```rust
use ricemath_arch_geom::{polygon_props, polygon_volume_under_plane};

// A 4 m by 3 m rectangle, corners in order (x, y) in metres.
let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let p = polygon_props(&corners).unwrap();
println!("area {} m2, perimeter {} m, centroid ({}, {})", p.area, p.perimeter, p.cx, p.cy);
assert!((p.area - 12.0).abs() < 1e-12);
assert!((p.perimeter - 14.0).abs() < 1e-12);
assert!((p.cx - 2.0).abs() < 1e-12 && (p.cy - 1.5).abs() < 1e-12);

// Plane height z = z0 + gx x + gy y: z0 = 2 m, no slope. Volume = area * 2.
let v = polygon_volume_under_plane(&corners, 2.0, 0.0, 0.0).unwrap();
println!("volume {v} m3");
assert!((v - 24.0).abs() < 1e-12);
```

The volume is `area * (z0 + gx * cx + gy * cy)`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `vertices` | length (x, y) | at least 3, finite, nonzero area, either orientation | `InvalidInput` named `"vertices"` |
| `z0` | height | finite | `InvalidInput` |
| `gx`, `gy` | height / length, no unit | finite | `InvalidInput` |

Do not repeat the first vertex at the end. `signed_area` is positive or negative with the
orientation; `area` is always positive.

## Handle errors

```rust
use ricemath_arch_geom::{Error, polygon_props};

let line = [[0.0_f64, 0.0], [1.0, 1.0], [2.0, 2.0]];
match polygon_props(&line) {
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => println!("failed: {error}"),
    Ok(p) => println!("area {}", p.area),
}
assert!(matches!(polygon_props(&line), Err(Error::InvalidInput { name: "vertices", .. })));
```

Fewer than 3 vertices, a coordinate that is not finite, and zero area all give `"vertices"`.

## Accuracy

Worst error against mpmath at 60 digits, in units of `eps * scale` of its row
(`docs/validation-report.json`):

| Function | f64 worst | f32 worst |
|---|---|---|
| `polygon_props` | 1.212 | 0.617 |
| `polygon_volume_under_plane` | 0.913 | 0.494 |

## Pitfalls

- Area is in the square of your length unit; volume is in its cube.
- The polygon must be simple: edges that cross give a meaningless area.
- Sums run about the first vertex, so a polygon far from the origin is handled; tiny and huge
  polygons are tested, and huge ones in `f32` give `NotFinite`.

## Related

- [Volume of a prismoid, frustum and spherical cap](volume-of-prismoid-frustum-and-spherical-cap.md)
- [Circular arc radius from chord and rise](circular-arc-radius-from-chord-and-rise.md)
