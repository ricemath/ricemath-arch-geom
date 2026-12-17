Plan: deconflict X50-ADAPL against dev-002, then check why the gate is red ("gate timed out").
Found: dev-002 is already merged into HEAD; no conflict marker; the diff to dev-002 is the one X50-ADAPL doc line.
Next: run the full tools/gate.sh in the background to see whether it fails or is only slow.
- 2026-12-17T07:40:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/expansion/x49-stair-winders-headroom-landi.md, docs/expansion/x50-polygon-offsets-clipping-tri.md, docs/expansion/x51-rafter-backing-side-cuts-fra.md, docs/worker-notes/demand-aef79a06b0604c7b936c1298d4d8baab.md, r/.gitignore, r/DESCRIPTION, r/LICENSE, r/NAMESPACE, r/R/archgeom.R, r/README.md, r/man/archgeom.Rd, r/src/Makevars.
