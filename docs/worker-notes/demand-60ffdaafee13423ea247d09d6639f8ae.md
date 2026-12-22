Plan: copy the three pinned template workflows into docs/sources/ci-template/ (evidence) and .github/workflows/.
Set the env block to the arch-geom values; keep the old publish job and the fixture replay in wheels.yml.
Fix tools/check_runners.py, python/tests/test_pyo3_wheel.py only where the old text is gone.
Put docs/ci-template.md in place with this library's values. Run tools/gate.sh.
- 2026-12-22T17:34:55Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/sources/ci-template/c-release.yml, docs/sources/ci-template/release-ci.yml, docs/sources/ci-template/wheels.yml, docs/worker-notes/demand-60ffdaafee13423ea247d09d6639f8ae.md, python/tests/test_pyo3_wheel.py.
