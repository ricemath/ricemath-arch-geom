# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula
(1/2, 4/405), a number that a standard defines, or a mathematical constant. It is rounded to the
float type one time only. `tools/check_exact_numbers.py` checks this in the gate (step
"Exact numbers") for the files of `tools/exact_scope.txt`. It checks new numbers only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The check

A decimal literal (decimal point, exponent or float suffix) in the code before `#[cfg(test)]`
passes when its value is an integer or has a power of two as denominator, or when a mark is on
its line. Comments, strings, raw strings and character literals are not read. Marks (a `//`
comment that starts with the mark; text after the colon is required):

- `// cited: <source>` and `// cited-begin: <source>` ... `// cited-end`: a number of rule g.
- `// exact-ok: <reason>`: a tolerance or a limit of an algorithm, never a number of a formula.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: a table of constants of rule e.

`python3 -I tools/check_exact_numbers.py --self-test` runs the in-memory cases.

## Scope

`tools/exact_scope.txt` has 28 files: the hand-written `src/**/*.rs` files that pass. No file of
`src/generated/` is in it. Files that are not in the scope, with their refused literals (for a later task):

- `src/uncertain/window_trace.rs`: 3
- `src/stair_headroom.rs`: 1
