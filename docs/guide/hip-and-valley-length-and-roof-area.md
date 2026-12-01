# Hip and valley length, roof surface area and gable end area

Compute hip or valley true length and plan angle, sloped roof area, and triangular gable area from roof pitches (rise/run).
Lengths use your length unit, areas its square, and angles radians.

## Compute a hip or valley from two roof pitches

```rust
use ricemath_arch_geom::{gable_end_area, hip_valley, roof_surface_area};

// Rise in m; both pitches are rise/run ratios over a right-angle corner.
let hip = hip_valley(3.0_f64, 0.5, 0.5).unwrap();
assert!((hip.plan_angle - core::f64::consts::FRAC_PI_4).abs() < 1e-12);
assert!((hip.length - 9.0).abs() < 1e-12);
assert!(hip.plan_length < hip.length);
// Plan area in m2, span in m; areas in m2.
let roof = roof_surface_area(12.0_f64, 0.75).unwrap();
assert!((roof - 15.0).abs() < 1e-12);
let gable = gable_end_area(8.0_f64, 0.5).unwrap();
assert!((gable - 8.0).abs() < 1e-12);
```

Roof framing geometry uses planes `z = pitch_a * y` and `z = pitch_b * x` over a square corner.
`hip_valley` returns their intersection up to `rise`: plan length, true length, pitch, plan angle from wall A, and dihedral.
The dihedral is the angle between plane normals. Hip and valley lengths follow the same geometry.
`roof_surface_area` multiplies horizontal plan area by the slope factor; `gable_end_area` uses `span * span * pitch / 4`.

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `rise` | length | > 0 | `InvalidInput` named `"rise"` |
| `pitch_a`, `pitch_b` | rise/run ratio | > 0 | `InvalidInput` with the name |
| `plan_area` | area | > 0 | `InvalidInput` named `"plan_area"` |
| `span` | length | > 0 | `InvalidInput` named `"span"` |
| area functions' `pitch` | rise/run ratio | >= 0 | `InvalidInput` named `"pitch"` |

## Handle errors

```rust
use ricemath_arch_geom::{Error, hip_valley, roof_surface_area};

let err = hip_valley(3.0_f64, 0.0, 0.5).unwrap_err();
assert!(matches!(
    err,
    Error::InvalidInput {
        name: "pitch_a",
        ..
    }
));
assert_eq!(roof_surface_area(12.0_f64, 0.0).unwrap(), 12.0);
```

The first invalid argument is named. A nonfinite result gives `NotFinite`.

## Accuracy

Worst errors over the [validation report](../validation-report.json) fixture rows, in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `hip_valley` | 0.9549 | 0.8591 |
| `roof_surface_area` | 0.9541 | 0.2731 |
| `gable_end_area` | 0.000 | 0.5144 |

These are measured maxima, not bounds for all inputs. See [roof spec](../../spec/roof.yaml) for validation routes.

## Pitfalls

- `hip_valley` requires a right-angle plan corner; it does not compute rafter side cuts or backing cuts.
- Give pitches as ratios, not degrees. Convert an angle with `pitch_from_angle` first.
- `gable_end_area` assumes a symmetric roof and uses the full span.
- Roof area is for one plane; add the areas of separate roof planes yourself.

## Related

- [Roof pitch and common rafter length](roof-pitch-and-rafter-length.md)
- [Polygon plan area](polygon-area-perimeter-and-centroid.md)
- [Guide index](index.md)
