# Release of the Python package pyrmatharchgeom

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

The version of the Python package follows the version of the crate. The first PyPI release is 0.1.1
and its tag is `py-v0.1.1`.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher to the project `pyrmatharchgeom` with these fields:

- PyPI project: `pyrmatharchgeom`
- Owner: `ricemath`
- Repository: `ricemath-arch-geom`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Set `version` in `python/pyproject.toml` to the `version` in the root `Cargo.toml`. The gate
   compares them.
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1`.

The publish job stops when the tag does not equal the `version` in `python/pyproject.toml`, or when
`dist` holds a file that does not start with `pyrmatharchgeom-`.
