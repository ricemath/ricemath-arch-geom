# Roof pitch angle, slope factor and rafter length

Use `pitch_angle`, `pitch_from_angle`, `slope_factor` and `rafter_length` to turn a roof pitch
(rise over run, such as 6 in 12) into an angle, a slope factor and a common rafter length.
Angles are in radians. Lengths use the unit that you give.

## Compute rafter length and angle from rise and run

```rust
use ricemath_arch_geom::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};

// A 6 in 12 roof: rise 6, run 12 (any one length unit).
let angle = pitch_angle(6.0_f64, 12.0).unwrap();
println!("angle = {} degrees", angle.to_degrees());
let pitch = pitch_from_angle(angle).unwrap();
let factor = slope_factor(pitch).unwrap();
let rafter = rafter_length(12.0_f64, pitch).unwrap();
println!("pitch = {pitch}, slope factor = {factor}, rafter = {rafter}");
assert!((angle.to_degrees() - 26.565_051_177_077_99).abs() < 1e-12);
assert!((pitch - 0.5).abs() < 1e-15);
assert!((rafter - 13.416_407_864_998_739).abs() < 1e-13);
```

The result: 26.565 degrees, pitch 0.5, slope factor 1.118, rafter 13.416.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `rise` | length | finite, >= 0 | `InvalidInput` named `"rise"` |
| `run` | length | finite, > 0 | `InvalidInput` named `"run"` |
| `pitch` | rise / run, no unit | finite, >= 0 | `InvalidInput` named `"pitch"` |
| `angle` | radians | finite, in [0, pi/2) | `InvalidInput` named `"angle"` |

The function checks inputs in argument order. The first bad input is the name in the error.

## Handle errors

```rust
use ricemath_arch_geom::{Error, rafter_length};

match rafter_length(0.0_f64, 0.5) {
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => println!("failed: {error}"),
    Ok(length) => println!("rafter = {length}"),
}
assert!(matches!(rafter_length(0.0_f64, 0.5), Err(Error::InvalidInput { name: "run", .. })));
```

The last arm covers `NotFinite` (valid inputs, but the result overflows the type). `Error` is `#[non_exhaustive]`, so a match needs that arm.

## Accuracy

`docs/validation-report.json` compares each function with mpmath at 60 digits. The worst error
is in units of `eps * scale` of its row (`eps` is the machine epsilon of the type):

| Function | f64 worst | f32 worst |
|---|---|---|
| `pitch_angle` | 0.752 | 0.566 |
| `pitch_from_angle` | 0.500 | 0.433 |
| `slope_factor` | 0.997 | 0.279 |
| `rafter_length` | 0.506 | 0.421 |

## Pitfalls

- Angles are radians. Call `to_degrees()` to print degrees.
- A pitch of 6 in 12 is the number 0.5, not 6.
- `pitch_from_angle` rejects pi/2 and above: a vertical slope has no pitch.
- With `f32`, `rafter_length(1e30_f32, 1e10)` gives `NotFinite`.
- The run is the horizontal run, not the length along the slope.

## Related

- [Hip and valley length and roof area](hip-and-valley-length-and-roof-area.md)
- [Stair layout](stair-rise-run-and-tread-layout.md)
- [Ramp layout](ramp-slope-and-landing-layout.md)
