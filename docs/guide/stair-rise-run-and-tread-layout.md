# Stair rise, run and tread layout, with the 2R + T step sum (Blondel)

Use `stair_layout` to split a total rise into equal risers for a straight flight, and
`stair_check` to compare a riser, a tread and the step sum 2R + T (the Blondel rule) with limits
that you give. The crate holds no limit of any building code.

## Lay out a flight from the total rise

```rust
use ricemath_arch_geom::{StairLimits, stair_check, stair_layout};

// Total rise 2800 mm, largest riser 175 mm, tread 280 mm.
let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
println!("{} risers of {} mm, {} treads", flight.risers, flight.riser, flight.treads);
println!("run {} mm, step sum {} mm", flight.total_run, flight.step_sum);
assert_eq!(flight.risers, 16);
assert_eq!(flight.treads, 15);
assert!((flight.riser - 175.0).abs() < 1e-9);
assert!((flight.total_run - 4200.0).abs() < 1e-9);
assert!((flight.step_sum - 630.0).abs() < 1e-9);

// Your own limits, in the same unit.
let limits = StairLimits {
    riser_min: 150.0, riser_max: 180.0, tread_min: 250.0, tread_max: 300.0,
    step_sum_min: 600.0, step_sum_max: 660.0,
};
let check = stair_check(flight.riser, 280.0, &limits).unwrap();
println!("all ok: {}", check.all_ok());
assert!(check.all_ok());
```

The count is `n = max(ceil(total_rise / max_riser), 1)`. There are `n - 1` treads. The riser is
`total_rise / n`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `total_rise`, `max_riser`, `tread` | length | finite, > 0 | `InvalidInput` with the name |
| `riser`, `tread` (check) | length | finite, > 0 | `InvalidInput` with the name |
| limits | same length unit | finite, >= 0, min <= max | `InvalidInput`; a max below its min names the max |

A count above 16 777 216 gives `InvalidInput` named `"max_riser"`. The checks are inclusive: a
value equal to a limit passes.

## Handle errors

```rust
use ricemath_arch_geom::{Error, stair_layout};

match stair_layout(-1.0_f64, 175.0, 280.0) {
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => println!("failed: {error}"),
    Ok(flight) => println!("{} risers", flight.risers),
}
assert!(matches!(stair_layout(-1.0_f64, 175.0, 280.0), Err(Error::InvalidInput { name: "total_rise", .. })));
```

## Accuracy

Worst error against mpmath at 60 digits, in units of `eps * scale` of its row
(`docs/validation-report.json`):

| Function | f64 worst | f32 worst |
|---|---|---|
| `stair_layout` | 0.850 | 0.543 |
| `stair_check` | 0 | 0 |

`stair_check` gives flags, so it has no numeric error.

## Pitfalls

- Use one length unit for every input and every limit.
- The riser is at most `max_riser`; it is usually smaller, because the count is rounded up.
- A flight with `n` risers has `n - 1` treads: the floor or landing at the top is the last step.
- `angle` is in radians.

## Related

- [Ramp layout](ramp-slope-and-landing-layout.md)
- [Roof pitch and rafter length](roof-pitch-and-rafter-length.md)
