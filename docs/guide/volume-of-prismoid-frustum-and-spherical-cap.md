# Volume of a prismoid, frustum and spherical cap

Compute prismoidal, average end area, pyramid frustum, cone frustum (truncated cone), and spherical cap volumes in cubic length units.
These functions use elementary solid geometry; choose the formula that matches the shape and the sections you know.

## Compute volume from end sections or radii

```rust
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
```

The prismoidal formula is `length * (a1 + 4 * am + a2) / 6`.
Use the actual mid-length area `am`; it is exact for section area polynomial in distance of degree at most 3.
The average end area method is exact for linearly varying section area.
`frustum_volume` requires similar, parallel end sections and perpendicular height.

## Inputs

All inputs must be finite. Lengths use one unit, areas its square, and volumes its cube.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `a1`, `am`, `a2` | area | >= 0 | `InvalidInput` with the name |
| `length`, frustum `height` | length | > 0 | `InvalidInput` with the name |
| `r1`, `r2` | length | >= 0 | `InvalidInput` with the name |
| sphere `radius` | length | > 0 | `InvalidInput` named `"radius"` |
| cap `height` | length | [0, 2 radius] | `InvalidInput` named `"height"` |

## Handle errors

```rust
use ricemath_arch_geom::{Error, spherical_cap_volume};

let err = spherical_cap_volume(1.0_f64, 3.0).unwrap_err();
assert!(matches!(err, Error::InvalidInput { name: "height", .. }));
assert_eq!(spherical_cap_volume(1.0_f64, 0.0).unwrap(), 0.0);
```

Inputs are checked in argument order. `NotFinite` means intermediate or final arithmetic is not finite.

## Accuracy

Worst errors over the [validation report](../validation-report.json) fixture rows, in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `prismoidal_volume` | 0.000 | 0.1684 |
| `average_end_area_volume` | 0.6944 | 0.1250 |
| `frustum_volume` | 0.5082 | 0.2403 |
| `cone_frustum_volume` | 1.091 | 1.052 |
| `spherical_cap_volume` | 1.078 | 0.6460 |

These are measured maxima, not bounds for all inputs. See [volume spec](../../spec/volume.yaml) for validation routes.

## Pitfalls

- Give radii, not diameters, to `cone_frustum_volume`.
- A zero end area or radius gives a pyramid or cone. Zero cap height gives zero volume.
- Cap radius is the sphere radius, not the radius of the cut circle.
- Large intermediate products can overflow, especially in `f32`.

## Related

- [Polygon area and volume under a sloped plane](polygon-area-perimeter-and-centroid.md)
- [Circular arc and segment area](circular-arc-radius-from-chord-and-rise.md)
- [Guide index](index.md)
