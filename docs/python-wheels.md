# pyrmatharchgeom wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action` with `manylinux: auto` or `musllinux_1_2`.
The Linux wheels and their C library are built inside manylinux or musllinux containers.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_2_17_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_2_17_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |
| Linux | x86_64 (musl) | `ubuntu-24.04` (cross build) | `musllinux_1_2_x86_64` |
| Linux | aarch64 (musl) | `ubuntu-24.04` (cross build) | `musllinux_1_2_aarch64` |
| Linux | i686 | `ubuntu-24.04` (cross build) | `manylinux_2_5_i686` |
| Linux | armv7 | `ubuntu-24.04` (cross build) | `manylinux_2_17_armv7l` |
| Linux | ppc64le | `ubuntu-24.04` (cross build) | `manylinux_2_17_ppc64le` |
| Linux | riscv64 | `ubuntu-24.04` (cross build) | `manylinux_2_31_riscv64` |

Cross-built wheels are not run on the runner, and the lab replays no fixtures for them.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`: the minimum macOS version is 11.0.
The tag `manylinux_2_17` (also named `manylinux2014`) means that the minimum glibc version is 2.17.
maturin selects the Linux tag during the build; the file name of the wheel shows it.
No wheel has the tag `py3-none`.

## What is inside a wheel

- The compiled pyo3 module `pyrmatharchgeom/_native_pyo3` (the file name has `abi3` on Linux).
- The `ctypes` layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The C library in the folder `pyrmatharchgeom/_lib/`.
  The file is `libricemath_arch_geom_capi.so` on Linux and `libricemath_arch_geom_capi.dylib` on macOS.
  It is `ricemath_arch_geom_capi.dll` on Windows.
- A software bill of materials of the compiled module.

The compiled module has the functions `pitch_angle`, `pitch_from_angle`, `slope_factor` and `rafter_length`.
It has the `_f32` form of each one.
The `ctypes` layer supplies all other functions.
`import pyrmatharchgeom` loads the C library in all cases.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library and the reference results of the fixtures.
On Linux the `before-script-linux` script of the maturin step builds the C library.
On macOS and Windows a step on the runner builds it.
Each job builds the wheel with maturin.
Each native job installs the wheel in a new virtual environment.
It runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no upload step to a package index and uses no secret.
