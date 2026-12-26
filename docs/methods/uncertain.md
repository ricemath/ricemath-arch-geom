# Methods of the module `uncertain`

One section for each public function that is not a same-as form. Form: docs/bibliography/README.md.

## Measured::exact

Definition: builds a value whose standard deviation is zero. No error.

## Measured::new

Definition: builds a value with its standard deviation. It returns `UncertainError::BadStdDev` when the standard deviation is not finite or is below zero, and the pair otherwise. The value is stored as it is.

## Measured accessors

Definition: `value` returns the stored nominal number and `std_dev` returns the stored standard deviation, both unchanged and in the units of the input. No error.
