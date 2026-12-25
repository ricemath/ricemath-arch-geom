Plan: add missing function sections to js/csharp/fortran READMEs, strengthen tools/check_pages.py.
Finding: check_pages filters catalog by Availability line in functions.md (Rust, Go and Ada) so JS/C#/Fortran skip those fns. Plan: fix Availability, add sections.
check_pages edited+Availability fixed; now generating 13 sections per page via /tmp script
JS examples run on built wasm (target/jsx, ignored). Next: gen script target/gen.py to write sections
