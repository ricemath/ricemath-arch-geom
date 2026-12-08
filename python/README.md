# pyrmatharchgeom

Architectural geometry for Python: roof pitch and rafter length, stair and ramp layout, polygon
area, volumes and sun shading, in f64 and f32. The package calls the C library of the Rust crate
`ricemath-arch-geom` through ctypes; the wheel holds that library in `pyrmatharchgeom/_lib/`.

```sh
pip install pyrmatharchgeom
```

```python
import pyrmatharchgeom as ag

print(ag.rafter_length(4.0, 6.0 / 12.0))
```

The package holds no limit, factor or table of a building code or a design standard. See
`docs/python.md` of the repository for the API.
