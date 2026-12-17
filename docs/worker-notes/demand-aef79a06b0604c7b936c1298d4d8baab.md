Plan: deconflict X50-ADAPL against dev-002, then check why the gate is red ("gate timed out").
Found: dev-002 is already merged into HEAD; no conflict marker; the diff to dev-002 is the one X50-ADAPL doc line.
Next: run the full tools/gate.sh in the background to see whether it fails or is only slow.
