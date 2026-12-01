# Sun shadow angles, overhang shading and fin shading

Compute horizontal shadow angle (HSA), vertical shadow angle (VSA or profile angle), and window shading fractions from a supplied sun position.
Angles use radians, dimensions share one length unit, and fractions range from 0 to 1.

## Compute overhang projection and shaded fractions

```rust
use ricemath_arch_geom::{fin_shade, overhang_projection, overhang_shade, shadow_angles};

// Sun in front of the wall, altitude pi/4 radians; azimuths share one convention.
let sun = shadow_angles(core::f64::consts::FRAC_PI_4, 0.0, 0.0).unwrap();
assert!(sun.facing);
// Gap 0 m, window height 2 m, target fraction 0.5.
let projection = overhang_projection(0.0, 2.0, sun.vertical, 0.5).unwrap();
assert!((projection - 1.0).abs() < 1e-12);
let fraction = overhang_shade(projection, 0.0, 2.0, sun.vertical).unwrap();
assert!((fraction - 0.5).abs() < 1e-12);
// A separate sun-side fin: projection 1 m, gap 0 m, width 2 m, HSA -pi/4.
let fin = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4).unwrap();
assert!((fin - 0.5).abs() < 1e-12);
```

Shadow angle geometry projects the sun ray onto the vertical plane normal to the wall.
The wall azimuth is its outward normal, in the same convention as the sun azimuth.
`facing` is true only above the horizon and in front of the wall. Check it before computing shade.
`overhang_shade` clamps `(projection * tan(VSA) - gap) / height` to [0, 1].
`fin_shade` uses `abs(tan(HSA))` and window width instead.

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `altitude` | rad | [-pi/2, pi/2] | `InvalidInput` named `"altitude"` |
| `azimuth`, `wall_azimuth` | rad | [-2 pi, 2 pi] | `InvalidInput` with the name |
| `projection`, `height`, `width` | length | > 0 | `InvalidInput` with the name |
| `gap` | length | >= 0 | `InvalidInput` named `"gap"` |
| `vertical_angle` for shade | rad | [0, pi/2) | `InvalidInput` named `"vertical_angle"` |
| `vertical_angle` for projection | rad | (0, pi/2) | `InvalidInput` named `"vertical_angle"` |
| `horizontal_angle` for fin | rad | (-pi/2, pi/2) | `InvalidInput` named `"horizontal_angle"` |
| `fraction` | none | [0, 1] | `InvalidInput` named `"fraction"` |

## Handle errors

```rust
use ricemath_arch_geom::{Error, overhang_projection};

let err = overhang_projection(0.0_f64, 2.0, 0.0, 0.5).unwrap_err();
assert!(matches!(
    err,
    Error::InvalidInput {
        name: "vertical_angle",
        ..
    }
));
```

The first invalid argument is named. An overflowing projection gives `NotFinite`.

## Accuracy

Worst errors over the [validation report](../validation-report.json) fixture rows, in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `shadow_angles` | 15.01 | 17.63 |
| `overhang_shade` | 0.8634 | 0.7790 |
| `overhang_projection` | 0.8652 | 0.4078 |
| `fin_shade` | 0.5393 | 0.2677 |

These are measured maxima, not bounds for all inputs. Facing flags are exact.
See [shade spec](../../spec/shade.yaml) for validation routes.

## Pitfalls

- The crate does not compute solar position. Supply it yourself.
- The overhang is infinitely long; the fin is infinitely tall and on the sun side.
- Fin shade ignores the sign of HSA; select the correct side yourself.
- A zero target fraction and zero gap return zero projection; `overhang_shade` requires positive projection.
- Behind-wall and below-horizon angles can fall outside the shading functions' input ranges.

## Related

- [Roof surface area](hip-and-valley-length-and-roof-area.md)
- [Guide index](index.md)
