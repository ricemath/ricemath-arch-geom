# Worked examples

These examples use lengths in the unit that you choose and keep that unit throughout each calculation.

## Set out a stair flight

A floor rises 2800 mm. Use a largest riser of 175 mm and a tread depth of 280 mm.

```rust
use ricemath_arch_geom::stair_layout;

let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
println!("{} risers; riser {:.0} mm; total run {:.0} mm", flight.risers, flight.riser, flight.total_run);
```

```python
import pyrmatharchgeom as ag

flight = ag.stair_layout(2800, 175, 280)
print(f"{flight.risers} risers; riser {flight.riser:.0f} mm; total run {flight.total_run:.0f} mm")
```

```text
16 risers; riser 175 mm; total run 4200 mm
```

The flight has 16 equal risers and 15 treads across a total run of 4200 mm.

## Measure a floor outline

A rectangular room is 4 m by 3 m. Its floor is 2 m deep at every point for a simple volume estimate.

```rust
use ricemath_arch_geom::{polygon_props, polygon_volume_under_plane};

let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let floor = polygon_props(&corners).unwrap();
let volume = polygon_volume_under_plane(&corners, 2.0, 0.0, 0.0).unwrap();
println!("area {:.0} m2; perimeter {:.0} m; volume {:.0} m3", floor.area, floor.perimeter, volume);
```

```python
import pyrmatharchgeom as ag

corners = [(0, 0), (4, 0), (4, 3), (0, 3)]
floor = ag.polygon_props(corners)
volume = ag.polygon_volume_under_plane(corners, 2, 0, 0)
print(f"area {floor.area:.0f} m2; perimeter {floor.perimeter:.0f} m; volume {volume:.0f} m3")
```

```text
area 12 m2; perimeter 14 m; volume 24 m3
```

The room outline covers 12 square metres and contains 24 cubic metres below the level plane.

## Estimate earthwork between two sections

Two measured cross-sections have areas of 10 m2 and 16 m2. Their spacing is 20 m.

```rust
use ricemath_arch_geom::average_end_area_volume;

let volume = average_end_area_volume(10.0_f64, 16.0, 20.0).unwrap();
println!("estimated volume {:.0} m3", volume);
```

```python
import pyrmatharchgeom as ag

volume = ag.average_end_area_volume(10, 16, 20)
print(f"estimated volume {volume:.0f} m3")
```

```text
estimated volume 260 m3
```

The estimate is 260 cubic metres between the two section measurements.
