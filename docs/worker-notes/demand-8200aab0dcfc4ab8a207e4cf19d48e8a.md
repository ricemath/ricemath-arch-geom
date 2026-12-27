Plan: add tools/third_party_notices.py (from row text), gate step --check, NOTICE libm MIT fix, copy NOTICE+licences into python/ for wheels, test npm/C NOTICE parity. Why: licence notice requirement for compiled crates.
- wrote tools/third_party_notices.py, fixed libm line in NOTICE; running --write
- gate step, wheels cp, gitignore done; next verify
- CHANGELOG done; committing
