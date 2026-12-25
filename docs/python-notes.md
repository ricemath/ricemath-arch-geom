# pyrmatharchgeom: notes for Python users

## Number types

A function takes Python `int` and `float` values.
Functions without a suffix calculate in double precision (f64).
Each `_f32` function rounds its inputs to single precision and calculates in f32.
All floating results are Python `float` values.
A string causes `TypeError`.
Counts, for example the argument `columns`, must be an `int`.

```python
import pyrmatharchgeom as ag

print(ag.rafter_length(12, 0.5))
print(ag.rafter_length(12.0, 0.5))
print(ag.rafter_length_f32(12.0, 0.5))
```

## Sequences and results

A list of vertices is a sequence of `(x, y)` pairs.
Lists and tuples both work.
`polygon_with_holes_props` takes an outer ring and a sequence of hole rings, at most 64.
`truncated_prism_volume` takes exactly three vertex pairs and three heights.
Other lengths raise `ValueError`.
A result with more than one value is a frozen dataclass, for example `PolygonProps`.
A count is an `int` and a flag is a `bool`.

```python
import pyrmatharchgeom as ag

props = ag.polygon_props([(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)])
print(props.area, props.perimeter)
print(ag.polygon_props(((0.0, 0.0), (4.0, 0.0), (4.0, 3.0))) == props)
```

## NaN and infinity

An input that is NaN or infinite is not permitted.
The function raises `InvalidInputError`.
The error `name` is the name of the parameter.

```python
import math
import pyrmatharchgeom as ag

try:
    ag.rafter_length(12.0, math.nan)
except ag.InvalidInputError as error:
    print(error)
```

## Exceptions

`ArchGeomError` is the base class of all numeric errors.
Each class is for one error kind of the C library.
Each error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
The status code is the kind plus 256 times the zero-based argument position plus one.
The `position` is `None` when the code is less than 256.

| Exception | Kind | Also a subclass of |
|---|---|---|
| `InvalidInputError` | 1 | `ValueError` |
| `NotFiniteError` | 2 | `ArithmeticError` |
| `NullPointerError` | 3 | none |
| `PanicError` | 4 | none |
| `UnknownError` | 5 | none |

`NotFiniteError` means that a result is not finite.
`LibraryNotFoundError` is a subclass of `OSError`.
The import raises it when the C library file is missing.

```python
import pyrmatharchgeom as ag

try:
    ag.rafter_length(12.0, -0.5)
except ag.ArchGeomError as error:
    print(error.status, error.kind_name, error.position, error.name)

try:
    ag.rafter_length(1e308, 1e308)
except ag.NotFiniteError as error:
    print(error.status, error.kind_name, error.position)
```

## Keyword arguments and defaults

Each parameter takes a position or a keyword.
No parameter has a default value.
The names are the names in the API tables of `docs/python.md`.

```python
import pyrmatharchgeom as ag

print(ag.rafter_length(run=12.0, pitch=0.5))
```

## Threads and the GIL

The compiled module releases the GIL while the Rust code calculates.
The `ctypes` layer also releases the GIL during a C call.
The C library has no state.
Calls on different threads can run at the same time.
Do not change an input sequence while a call reads it.

## The compiled module and the ctypes layer

The compiled module `pyrmatharchgeom._native_pyo3` has four functions and their `_f32` forms.
The functions are `pitch_angle`, `pitch_from_angle`, `slope_factor` and `rafter_length`.
`import pyrmatharchgeom` uses the compiled module for these functions when it is present.
The `ctypes` layer supplies all other functions.
A source checkout has no compiled module, so the `ctypes` layer supplies all functions.
The names, the signatures and the error classes are the same in both layers.
`NATIVE_PYO3` is the compiled module in use, or `None`.

```python
import pyrmatharchgeom as ag

print(ag.NATIVE_PYO3)
print(ag.rafter_length.__module__)
assert ag.NATIVE_PYO3 is None or ag.NATIVE_PYO3.__name__ == "pyrmatharchgeom._native_pyo3"
```

## Differences from the Rust API

- Python has no generic type.
  The plain name is f64 and the name with `_f32` is f32.
- A Rust function returns a `Result`.
  The Python function raises an exception.
- A Rust function with several results returns a struct.
  The Python function returns a frozen dataclass.

## Source package and free-threaded Python

The source package holds the Rust sources of the core crate, of `capi/` and of `python/pyo3/`, and no built library.
The pyo3 module links the C functions as a Rust library, and `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`) makes the linker keep every export, so the ctypes layer loads them from the module file as its last place.
Free-threaded Python 3.14t cannot use abi3 wheels, so the wheel for it is built with `--no-default-features --features free-threaded`, which declares the module with `gil_used = false`.
