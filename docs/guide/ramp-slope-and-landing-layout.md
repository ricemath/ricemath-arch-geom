# Ramp slope, run length and landings

Use `ramp_layout` to split a ramp into equal runs with level landings between them, from the
total rise and a slope that you choose. Use `ramp_check` to compare one run with a slope and a
rise that you give. The crate holds no limit of any building code.

## Lay out a ramp with landings

```rust
use ricemath_arch_geom::{ramp_check, ramp_layout};

// Total rise 1.2 m, slope 0.1 (rise / run), at most 0.6 m of rise per run, landing 1.5 m.
let ramp = ramp_layout(1.2_f64, 0.1, 0.6, 1.5).unwrap();
println!("{} runs, run length {} m", ramp.runs, ramp.run_length);
println!("slope length {} m, total length {} m", ramp.slope_length, ramp.total_length);
assert_eq!(ramp.runs, 2);
assert!((ramp.run_rise - 0.6).abs() < 1e-12);
assert!((ramp.run_length - 6.0).abs() < 1e-12);
assert!((ramp.total_length - 13.5).abs() < 1e-12);

let check = ramp_check(ramp.run_rise, ramp.run_length, 0.1 + 1e-9, 0.6 + 1e-9).unwrap();
assert!(check.all_ok());
```

The count is `n = max(ceil(total_rise / max_run_rise), 1)`. The total length is
`n * run_length + (n - 1) * landing`. There is no landing at the ends.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `total_rise`, `max_run_rise` | length | finite, > 0 | `InvalidInput` with the name |
| `max_slope` | rise / run, no unit | finite, > 0 | `InvalidInput` named `"max_slope"` |
| `landing` | length | finite, >= 0 | `InvalidInput` named `"landing"` |
| `rise`, `run` (check) | length | finite, > 0 | `InvalidInput` with the name |

More than 2^24 runs gives `InvalidInput` named `"max_run_rise"`.

## Handle errors

```rust
use ricemath_arch_geom::{Error, ramp_layout};

match ramp_layout(1.2_f64, 0.0, 0.6, 1.5) {
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => println!("failed: {error}"),
    Ok(ramp) => println!("{} runs", ramp.runs),
}
assert!(matches!(ramp_layout(1.2_f64, 0.0, 0.6, 1.5), Err(Error::InvalidInput { name: "max_slope", .. })));
```

## Accuracy

Worst error against mpmath at 60 digits, in units of `eps * scale` of its row
(`docs/validation-report.json`):

| Function | f64 worst | f32 worst |
|---|---|---|
| `ramp_layout` | 0.852 | 0.638 |
| `ramp_check` | 0 | 0 |

## Pitfalls

- The slope is a ratio (0.1 is 1 in 10), not a percentage and not an angle. `angle` is
  `atan(max_slope)` in radians.
- A limit met exactly passes `ramp_check`. Rounding in the layout can put a run a few `eps`
  above its limit: allow a small margin when you check a computed run.
- Rise, run and landing must share one length unit.

## Related

- [Stair layout](stair-rise-run-and-tread-layout.md)
- [Roof pitch and rafter length](roof-pitch-and-rafter-length.md)
