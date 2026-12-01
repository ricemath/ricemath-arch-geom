# Circular arc radius from chord and rise, arc length and segment area

Compute circular arc radius from chord and rise (sagitta), or arc length and circular segment area from radius and central angle.
Lengths share one unit, areas use its square, and angles are radians.

## Compute arch geometry from chord and sagitta

```rust
use ricemath_arch_geom::{arc_from_chord_rise, arc_from_radius_angle};

// Chord 2 m, rise (sagitta) 1 m: a semicircle.
let arch = arc_from_chord_rise(2.0_f64, 1.0).unwrap();
assert!((arch.radius - 1.0).abs() < 1e-12);
assert!((arch.angle - core::f64::consts::PI).abs() < 1e-12);
assert!((arch.arc_length - core::f64::consts::PI).abs() < 1e-12);
assert!((arch.area - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
let rebuilt = arc_from_radius_angle(arch.radius, arch.angle).unwrap();
assert!((rebuilt.chord - arch.chord).abs() < 1e-12);
assert!((rebuilt.rise - arch.rise).abs() < 1e-12);
```

Both functions return `ArcSegment`: radius, angle, chord, rise, arc length and segment area.
Elementary circular geometry gives `radius = (chord * chord / 4 + rise * rise) / (2 * rise)`.
Arc length is `radius * angle`. Segment area is `radius * radius * (angle - sin(angle)) / 2`.
The implementation uses a series below one radian to avoid cancellation in the segment area.

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `chord`, `rise`, `radius` | length | > 0 | `InvalidInput` with the name |
| `angle` | rad | (0, 2 pi) | `InvalidInput` named `"angle"` |

## Handle errors

```rust
use ricemath_arch_geom::{Error, arc_from_chord_rise, arc_from_radius_angle};

let err = arc_from_chord_rise(2.0_f64, 0.0).unwrap_err();
assert!(matches!(err, Error::InvalidInput { name: "rise", .. }));
assert!(arc_from_radius_angle(1.0_f64, core::f64::consts::TAU).is_err());
```

The first invalid argument is named. Any nonfinite result field gives `NotFinite`.

## Accuracy

Worst errors over the [validation report](../validation-report.json) fixture rows, in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `arc_from_chord_rise` | 1.482 | 1.429 |
| `arc_from_radius_angle` | 1.582 | 1.482 |

These are measured maxima, not bounds for all inputs. The oracle uses 120 digits for segment area.
See [arc spec](../../spec/arc.yaml) for validation routes.

## Pitfalls

- Rise is the greatest distance from chord to arc, not the circle radius.
- Rise above half the chord describes a major arc, larger than a semicircle.
- Segment area is the area between chord and arc, not the circular sector area.
- Zero rise and a full-circle angle are excluded. Very small rises or large lengths can exceed the floating-point range.

## Related

- [Polygon area and centroid](polygon-area-perimeter-and-centroid.md)
- [Solid volumes](volume-of-prismoid-frustum-and-spherical-cap.md)
- [Guide index](index.md)
