Plan: add missing function sections to js/csharp/fortran READMEs, strengthen tools/check_pages.py.
Finding: check_pages filters catalog by Availability line in functions.md (Rust, Go and Ada) so JS/C#/Fortran skip those fns. Plan: fix Availability, add sections.
check_pages edited+Availability fixed; now generating 13 sections per page via /tmp script
JS examples run on built wasm (target/jsx, ignored). Next: gen script target/gen.py to write sections
- 2026-12-25T17:49:17Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/pages/functions.md, docs/worker-notes/demand-6a63c5cbf56044cea3c8aa0b87bf87e0.md, tools/check_pages.py.
gen.py written (target/gen.py); running it for js/cs/f
sections+index in place; next: page tests, claims about 'all functions', examples verify (C#, Fortran polygon), check_pages gate
fortran polygon example + tests/fortran_pages.rs written; running
C#, JS, Fortran examples verified; final commit
