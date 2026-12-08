# Install pyrmatharchgeom

## Install from PyPI

Run this command:

```sh
pip install pyrmatharchgeom
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmatharchgeom
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmatharchgeom
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmatharchgeom as ag

# Rise 6 over run 12 gives a pitch (rise / run) of 0.5.
print(f"rafter: {ag.rafter_length(12.0, 0.5):.4f}")
```

It prints this line:

```text
rafter: 13.4164
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.
Run them in the root folder of the repository.

1. Install Rust.
   The file `rust-toolchain.toml` names the `stable` channel.
2. Install Python 3.11 or later.
3. Install `maturin` 1.9 or later and before 2.
4. Build the C library.
   Copy it to the folder `python/pyrmatharchgeom/_lib/`:

   ```sh
   cargo build --offline --locked --release -p ricemath-arch-geom-capi
   mkdir -p python/pyrmatharchgeom/_lib
   cp target/release/libricemath_arch_geom_capi.so python/pyrmatharchgeom/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   (cd python && maturin build --release --locked --offline --out ../target/wheels)
   ```

6. Install the wheel:

   ```sh
   pip install target/wheels/pyrmatharchgeom-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the commands.
To let Cargo download them, remove `--offline`.
On macOS, copy `libricemath_arch_geom_capi.dylib`.
On Windows, copy `ricemath_arch_geom_capi.dll`.
The wheel has the compiled module `pyrmatharchgeom._native_pyo3` and the C library.

## Use your own C library

A source checkout has no compiled module.
It uses the `ctypes` layer with a C library that you build.
Build the C library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-arch-geom-capi
```

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_ARCH_GEOM_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_ARCH_GEOM_LIB` is set, the package tries only that file.
The file name is `libricemath_arch_geom_capi.so` on Linux.
It is `libricemath_arch_geom_capi.dylib` on macOS and `ricemath_arch_geom_capi.dll` on Windows.

```sh
PYTHONPATH=python RICEMATH_ARCH_GEOM_LIB=target/release/libricemath_arch_geom_capi.so \
  python3 -c "import pyrmatharchgeom"
```

## Error when no library is found

When no library file exists, `import pyrmatharchgeom` raises `LibraryNotFoundError`.
The message names the variable `RICEMATH_ARCH_GEOM_LIB` and the two other places.
It has this form:

```text
C library not found: set RICEMATH_ARCH_GEOM_LIB (a path), install a wheel with <path> or build <path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmatharchgeom
```
