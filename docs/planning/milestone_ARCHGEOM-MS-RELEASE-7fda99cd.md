# Milestone ARCHGEOM-MS-RELEASE-7fda99cd: Release: the next version

- ARCHGEOM-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/arch-geom: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 8537bdfd0fbf7a5e5398108e077650779a15d968
- ARCHGEOM-PYTHON-PYO3-PYRMATHARCHGEOM | Python pyrmatharchgeom by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - ARCHGEOM-PYTHON-PYO3-PYRMATHARCHGEOM-1 | pyo3 package python/pyo3 and exception classes for pyrmatharchgeom._native_pyo3 | b1438c7ec052c937ee8a9744ef7259e27d25eb69
    - ARCHGEOM-PYTHON-WHEEL-PYRMATHARCHGEOM | Python wheel pyrmatharchgeom: the Rust C library inside a platform wheel, import package pyrmatharchgeom, gate step, wheel workflow | 2a224b61a403d1f47cf1dfe5fb9f04bc7c9e3782
  - ARCHGEOM-PYTHON-PYO3-PYRMATHARCHGEOM-2 | pyo3 functions of pyrmatharchgeom by source module, with the same names, parameters and defaults as the ctypes package | f709f625eadb9192884552b4a7b98228f4369448
  - ARCHGEOM-PYTHON-PYO3-PYRMATHARCHGEOM-3 | pyrmatharchgeom replay through pyo3, maturin wheel switch, gate wheel step and docs | 666fc6e87eb825f90324fc18defda4eeaaaaa15c
