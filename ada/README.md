# Architectural geometry for Ada

See [the Ada guide](../docs/ada.md) for installation, units and error values.

Instantiate `Ricemath_Arch_Geom.Whole_Task (Real)` for the combined
`Stair_Design` and `Roof_Areas` calls. Each returns a result with `Ok`, then
`Value` on success or `Failure` on error. `Stair_Design` combines a stair layout,
caller-supplied limit checks and the headroom opening. `Roof_Areas` returns
areas and edge lengths for a gable or hip roof. Both support `Float` and
`Long_Float`; the expansion tests replay the shared double-precision reference data and
check edge cases for both types.
