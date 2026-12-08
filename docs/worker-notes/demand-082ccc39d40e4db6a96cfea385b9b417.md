# Notes: ARCHGEOM-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE
Plan: set 0.1.1 in manifests, lock files (own entries only), language folders and the gate wheel name;
add tools/check_version.py (with --self-test) to the gate; update docs/python-release.md. Keep history.
- survey done: grep for the old version lists the places; next: edit.
- versions edited, check_version.py added to the gate; next: release doc, verify, run gate.
- release doc done, remaining old-version lines are history only; next: commit, locked metadata, gate.
