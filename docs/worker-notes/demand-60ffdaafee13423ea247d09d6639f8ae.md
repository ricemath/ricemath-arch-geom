Plan: copy the three pinned template workflows into docs/sources/ci-template/ (evidence) and .github/workflows/.
Set the env block to the arch-geom values; keep the old publish job and the fixture replay in wheels.yml.
Fix tools/check_runners.py, python/tests/test_pyo3_wheel.py only where the old text is gone.
Put docs/ci-template.md in place with this library's values. Run tools/gate.sh.
