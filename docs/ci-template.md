# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` are the template for the other libraries.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Files |
| --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | all three |
| `LIB_CAPI_FILE` | File stem of the C library | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | Name of the C header | `c-release.yml` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `release-ci.yml`, `wheels.yml` |

## Values of this library

| Name | Value |
| --- | --- |
| `LIB_CRATE` | `ricemath-arch-geom` |
| `LIB_CAPI_PACKAGE` | `ricemath-arch-geom-capi` |
| `LIB_CAPI_FILE` | `ricemath_arch_geom_capi` |
| `LIB_HEADER` | `ricemath_archgeom.h` |
| `LIB_WASM_PACKAGE` | `ricemath-arch-geom-wasm` |
| `LIB_PYTHON_PACKAGE` | `pyrmatharchgeom` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` |

The wheel replay of this library runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py`.
The C library goes into the wheel before the build, for the ctypes layer.

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-roots`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.

## Test the unpacked package

`release-ci.yml` runs `cargo package`, checks that there is exactly one `.crate` file of `LIB_CRATE`, unpacks it and runs `cargo test` there (`cross test` in the emulated job, with `CROSS_CONFIG` set to `.github/cross.toml`). Tests that read files of the repository stay out of the package: list them as `!/tests/<name>.rs` in the `include` of `Cargo.toml`.
