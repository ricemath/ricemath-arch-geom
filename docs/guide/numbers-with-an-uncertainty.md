# Numbers with an uncertainty

Most calls in this library take plain numbers. Some measured inputs are not exact: a tape reading
is good to 2 mm, an angle to 0.5 degrees. Use the uncertain form of a call when you want to know
how far the result can be from the true value because of this.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its types and its error messages. It gives the same
result bits and runs at the same speed. It takes no new argument, and you install nothing more.
A reader who never uses the uncertain form can use the whole library.

## When to use it

Use it when you can state a standard deviation (std_dev) for an input. The std_dev has the unit of
its input. For a temperature or an angle it is a difference. A std_dev of 0 means an exact input.
The result then has a std_dev of 0, too.

## One small change

Give one measured number for each input, in the order of the plain call. In Rust, `Measured::new(value, std_dev)`
makes one, and the call has the suffix `_u`. The value of the result is the plain result, bit for bit.

Plain call:

```rust
use ricemath_arch_geom::rafter_length;

let rafter = rafter_length(12.0_f64, 0.5).unwrap();
println!("rafter length: {rafter:.4}");
```

Uncertain call:

```rust
use ricemath_arch_geom::{pitch::rafter_length_u, uncertain::Measured};

let run = Measured::new(12.0_f64, 0.1).unwrap();
let pitch = Measured::new(0.5_f64, 0.01).unwrap();
let rafter = rafter_length_u(run, pitch).unwrap();
println!("rafter length: {:.4} +/- {:.4}", rafter.value, rafter.std_dev);
```

The first call prints this:

```text
rafter length: 13.4164
```

The second call prints this:

```text
rafter length: 13.4164 +/- 0.1240
```

A std_dev that is negative, infinite or NaN gives an error that names std_dev. In JavaScript, Perl
and MATLAB the inputs count as independent.

In C#, give `new Measured(value, stdDev)` for each input to the method of the same name. It returns a
`PropagationResult` with `Value`, `StdDev`, `Gradient` and `Warnings`. `Measured.Exact(x)` is an exact
input. The method with the ending `Propagate` takes spans and a correlation matrix.

```csharp
var rafter = ArchGeom.RafterLength(new Measured(12.0, 0.1), new Measured(0.5, 0.01));
```

## Warnings

A warning `near_limit` means that the nominal value plus or minus 2 std_dev leaves the range of
an input. You get the full result and a warning that names the input. It is not a failure. A
nominal value outside the range is an error, as in the plain call.

```rust
use ricemath_arch_geom::{pitch::rafter_length_u, uncertain::Measured};

let run = Measured::new(0.1_f64, 0.06).unwrap();
let rafter = rafter_length_u(run, Measured::exact(0.5_f64)).unwrap();
println!("{rafter}");
```

```text
0.1118033988749895 +/- 0.0670820393249937 (warning: near_limit: run)
```

Some calls change their formula at a place, a corner. Near a corner the result has the warning, and the
larger +/- is given.

## An output that is unavailable

At a jump (the output changes by more than its std_dev, for example when the number of stair risers
changes) that output is unavailable, with the reason. The other outputs are normal. A call with one
output gives an error. Then use a plain call at each side of the jump, or reduce the std_dev.

## Correlated inputs

By default the inputs are independent. If two inputs share an error, for example two lengths read with the
same tape, give a correlation matrix to the `_propagate` form of the call. It also gives the
partial derivatives. The variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with g the
partial derivatives, u the std_dev values and r the correlation matrix. The default r is the identity.

## The method is first order

The std_dev comes from the slope of the result at the nominal point. It is a good guide when the std_dev
is small against the size of the input. For a large std_dev, or near a corner, check with a few plain
calls at the edges of the range.

## Related

- [Roof pitch angle, slope factor and rafter length](roof-pitch-and-rafter-length.md)
- [All functions](../pages/functions.md)

## Shared types

The measured-value types are shared by the ricemath libraries (crate `ricemath-core`). A measured value made for one library goes into a `_u` function of another with no conversion.
